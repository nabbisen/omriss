//! Level 2: the component in a `VirtualDom`, with a stand-in for the page that records what each
//! script is told (the same stand-in as `document_language`'s), and can answer the watch.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::task::{Context, Poll};

use dioxus::dioxus_core::NoOpMutations;
use dioxus::document::{Document, Eval, EvalError, Evaluator};
use dioxus::prelude::*;
use dioxus::signals::{AnyStorage, Owner, UnsyncStorage};
use omriss_ui::{Colors, Palette};
use serde_json::{Value, json};

use super::{COLORS_SCRIPT, DocumentColors, WATCH_SCRIPT, colors_head};

type Told = Rc<RefCell<Vec<(String, Value)>>>;

struct Page {
    told: Told,
    owner: Owner,
}

struct Script {
    js: String,
    told: Told,
}

impl Document for Page {
    fn eval(&self, js: String) -> Eval {
        // Every script that is started is noted (as null); what it is then told is noted as it is told.
        self.told.borrow_mut().push((js.clone(), Value::Null));
        let script = Script {
            js,
            told: self.told.clone(),
        };
        Eval::new(self.owner.insert(Box::new(script) as Box<dyn Evaluator>))
    }
}

impl Evaluator for Script {
    fn send(&self, data: Value) -> Result<(), EvalError> {
        self.told.borrow_mut().push((self.js.clone(), data));
        Ok(())
    }
    fn poll_recv(&mut self, _: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        // The watch is answered once, with what the test says the computer asks for; then it is quiet.
        if self.js == WATCH_SCRIPT {
            if let Some(name) = REPLY.take() {
                return Poll::Ready(Ok(json!(name)));
            }
        }
        Poll::Pending
    }
    fn poll_join(&mut self, _: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        Poll::Pending
    }
}

thread_local! {
    static REPLY: Cell<Option<&'static str>> = const { Cell::new(None) };
    static START: Cell<Colors> = const { Cell::new(Colors::Computer) };
    static CHOICE: Cell<Option<Signal<Colors>>> = const { Cell::new(None) };
    static SYSTEM: Cell<Option<Signal<Palette>>> = const { Cell::new(None) };
}

fn window() -> Element {
    let colors = use_signal(|| START.get());
    let system = use_signal(|| Palette::Dark);
    CHOICE.set(Some(colors));
    SYSTEM.set(Some(system));
    rsx! { DocumentColors { colors, system } }
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..5 {
        // Asks for work once: the queued effects and tasks run first (the same as `settle_tests`).
        {
            let mut waiting = std::pin::pin!(dom.wait_for_work());
            let _ = std::future::Future::poll(
                waiting.as_mut(),
                &mut Context::from_waker(std::task::Waker::noop()),
            );
        }
        dom.render_immediate(&mut NoOpMutations);
    }
}

fn open(start: Colors) -> (VirtualDom, Told) {
    START.set(start);
    let told = Told::default();
    let page: Rc<dyn Document> = Rc::new(Page {
        told: told.clone(),
        owner: UnsyncStorage::owner(),
    });
    let mut dom = VirtualDom::new(window).with_root_context(page);
    dom.rebuild_in_place();
    settle(&mut dom);
    (dom, told)
}

fn choose(dom: &mut VirtualDom, colors: Colors) {
    dom.in_scope(ScopeId::ROOT, || {
        CHOICE.get().expect("a window").set(colors)
    });
    settle(dom);
}

/// What the colors script was told, in order; every one of them went to that script.
fn names(told: &Told) -> Vec<Value> {
    told.borrow()
        .iter()
        .filter(|(js, data)| js == COLORS_SCRIPT && !data.is_null())
        .map(|(_, data)| data.clone())
        .collect()
}

#[test]
fn the_choice_is_said_when_the_window_opens_and_each_time_it_changes() {
    let (mut dom, told) = open(Colors::Computer);
    assert_eq!(names(&told), [json!("computer")]);
    choose(&mut dom, Colors::Chosen(Palette::DarkHigh));
    choose(&mut dom, Colors::Chosen(Palette::Light));
    choose(&mut dom, Colors::Computer);
    assert_eq!(
        names(&told),
        [
            json!("computer"),
            json!("dark-high"),
            json!("light"),
            json!("computer")
        ]
    );
}

#[test]
fn a_window_that_opens_in_a_palette_says_so_at_once() {
    for palette in Palette::ALL {
        let (_dom, told) = open(Colors::Chosen(palette));
        assert_eq!(names(&told), [json!(palette.attr())]);
    }
}

/// The watch is started once, with the window, and not again when the choice changes: a script left running
/// for each change would answer many times over.
#[test]
fn the_computers_palette_is_watched_from_the_start_and_only_once() {
    let (mut dom, told) = open(Colors::Computer);
    choose(&mut dom, Colors::Chosen(Palette::Dark));
    choose(&mut dom, Colors::Computer);
    let started = |script: &str| {
        told.borrow()
            .iter()
            .filter(|(js, data)| js == script && data.is_null())
            .count()
    };
    assert_eq!(started(WATCH_SCRIPT), 1);
    assert_eq!(
        started(COLORS_SCRIPT),
        3,
        "the colors script runs for each change"
    );
}

/// The scripts: the first sets one attribute from what it is sent; the second asks the style sheet's own two
/// questions, in the style sheet's own words, and answers with a name.
#[test]
fn the_scripts_ask_what_the_style_sheet_asks_and_set_what_it_reads() {
    assert!(COLORS_SCRIPT.contains("await dioxus.recv()"));
    assert!(COLORS_SCRIPT.contains("document.documentElement.dataset.colors ="));
    assert!(WATCH_SCRIPT.contains("(prefers-color-scheme: light)"));
    assert!(WATCH_SCRIPT.contains("(prefers-contrast: more)"));
    // Both are watched, so that a change of the computer's settings is followed while the window is open.
    assert_eq!(
        WATCH_SCRIPT
            .matches("addEventListener('change', say)")
            .count(),
        2
    );
    // The names it answers with are the palettes' own.
    assert!(WATCH_SCRIPT.contains("? 'light' : 'dark'"));
    assert!(WATCH_SCRIPT.contains("? '-high' : ''"));
    for palette in Palette::ALL {
        let base = palette.attr().trim_end_matches("-high");
        assert!(["light", "dark"].contains(&base), "{}", palette.attr());
    }
}

#[test]
fn the_head_names_the_choice_in_one_attribute_and_each_choice_has_its_own() {
    let heads: Vec<String> = Colors::ALL.into_iter().map(colors_head).collect();
    assert_eq!(
        heads[0],
        "<script>document.documentElement.dataset.colors = \"computer\";</script>"
    );
    for (head, choice) in heads.iter().zip(Colors::ALL) {
        assert!(head.contains(&format!("\"{}\"", choice.attr())), "{head}");
    }
    let distinct: std::collections::BTreeSet<_> = heads.iter().collect();
    assert_eq!(distinct.len(), Colors::ALL.len());
}

/// The file is let by the one-way guard for its one channel (see `NOT_A_FIELDS_ANSWER`), so it may hold only
/// that one: one script that sends, one place that receives.
#[test]
fn the_file_holds_one_channel_from_the_page_and_no_other() {
    let code = crate::source_scan::source_of(include_str!("../document_colors.rs"));
    let code: String = code
        .lines()
        .take_while(|l| !l.starts_with("#[cfg(test)]"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(code.matches("dioxus.send(").count(), 1, "one script sends");
    assert_eq!(code.matches(".recv::<").count(), 1, "one place receives");
    assert_eq!(
        code.matches("document::eval(").count(),
        2,
        "two scripts: set, watch"
    );
}

fn system_now(dom: &mut VirtualDom) -> Palette {
    dom.in_scope(ScopeId::ROOT, || *SYSTEM.get().expect("a window").peek())
}

/// What the page says the computer asks for is what the application then knows (the dialog says it).
#[test]
fn the_palette_the_page_says_the_computer_asks_for_is_kept() {
    for (said, want) in [
        ("light", Palette::Light),
        ("dark-high", Palette::DarkHigh),
        ("light-high", Palette::LightHigh),
    ] {
        REPLY.set(Some(said));
        let (mut dom, _told) = open(Colors::Computer);
        assert_eq!(system_now(&mut dom), want, "{said}");
    }
}

/// A word that is no palette (a choice, a newer page's palette, nothing) changes nothing.
#[test]
fn a_word_that_is_no_palette_is_not_kept() {
    for said in ["computer", "sepia", ""] {
        REPLY.set(Some(said));
        let (mut dom, _told) = open(Colors::Computer);
        assert_eq!(system_now(&mut dom), Palette::Dark, "{said:?}");
    }
}
