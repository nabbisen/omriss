//! Level 2: the component in a `VirtualDom`, with a stand-in for the page that records what each
//! script is told (the same stand-in as `document_language`'s).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::task::{Context, Poll};

use dioxus::dioxus_core::NoOpMutations;
use dioxus::document::{Document, Eval, EvalError, Evaluator};
use dioxus::prelude::*;
use dioxus::signals::{AnyStorage, Owner, UnsyncStorage};
use omriss_ui::{LineSpacing, WritingFont};
use serde_json::{Value, json};

use super::{DocumentWriting, WRITING_SCRIPT, writing_head};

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
        Poll::Pending
    }
    fn poll_join(&mut self, _: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        Poll::Pending
    }
}

thread_local! {
    static START: Cell<(WritingFont, LineSpacing)> = const { Cell::new((WritingFont::Mono, LineSpacing::Normal)) };
    static CHOICE: Cell<Option<(Signal<WritingFont>, Signal<LineSpacing>)>> = const { Cell::new(None) };
}

fn window() -> Element {
    let font = use_signal(|| START.get().0);
    let spacing = use_signal(|| START.get().1);
    CHOICE.set(Some((font, spacing)));
    rsx! { DocumentWriting { font, spacing } }
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..5 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

fn open(font: WritingFont, spacing: LineSpacing) -> (VirtualDom, Told) {
    START.set((font, spacing));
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

fn choose(dom: &mut VirtualDom, font: WritingFont, spacing: LineSpacing) {
    dom.in_scope(ScopeId::ROOT, || {
        let (mut f, mut s) = CHOICE.get().expect("a window");
        f.set(font);
        s.set(spacing);
    });
    settle(dom);
}

fn names(told: &Told) -> Vec<Value> {
    told.borrow()
        .iter()
        .filter(|(js, data)| js == WRITING_SCRIPT && !data.is_null())
        .map(|(_, data)| data.clone())
        .collect()
}

#[test]
fn the_two_are_said_when_the_window_opens_and_each_time_either_changes() {
    let (mut dom, told) = open(WritingFont::Mono, LineSpacing::Normal);
    assert_eq!(names(&told), [json!(["mono", "normal"])]);
    choose(&mut dom, WritingFont::Serif, LineSpacing::Normal);
    choose(&mut dom, WritingFont::Serif, LineSpacing::Loose);
    choose(&mut dom, WritingFont::Sans, LineSpacing::Relaxed);
    assert_eq!(
        names(&told),
        [
            json!(["mono", "normal"]),
            json!(["serif", "normal"]),
            json!(["serif", "loose"]),
            json!(["sans", "relaxed"]),
        ]
    );
}

#[test]
fn a_window_that_opens_with_a_choice_says_it_at_once() {
    for font in WritingFont::ALL {
        for spacing in LineSpacing::ALL {
            let (_dom, told) = open(font, spacing);
            assert_eq!(names(&told), [json!([font.attr(), spacing.attr()])]);
        }
    }
}

#[test]
fn the_script_sets_both_attributes_the_style_sheet_reads() {
    assert!(WRITING_SCRIPT.contains("await dioxus.recv()"));
    assert!(WRITING_SCRIPT.contains("dataset.writingFont = font"));
    assert!(WRITING_SCRIPT.contains("dataset.lineSpacing = spacing"));
    let css = include_str!("../../../app/assets/style.css");
    assert!(
        css.contains("[data-writing-font=\"serif\"]")
            && css.contains("[data-line-spacing=\"loose\"]")
    );
}

#[test]
fn the_head_names_both_and_each_pair_has_its_own() {
    let mut heads = std::collections::BTreeSet::new();
    for font in WritingFont::ALL {
        for spacing in LineSpacing::ALL {
            let head = writing_head(font, spacing);
            assert!(
                head.starts_with("<script>") && head.ends_with("</script>"),
                "{head}"
            );
            assert!(
                head.contains(&format!("writingFont = \"{}\"", font.attr())),
                "{head}"
            );
            assert!(
                head.contains(&format!("lineSpacing = \"{}\"", spacing.attr())),
                "{head}"
            );
            heads.insert(head);
        }
    }
    assert_eq!(heads.len(), 9);
}
