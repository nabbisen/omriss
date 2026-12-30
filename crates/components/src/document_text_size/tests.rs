//! Level 2: the component in a `VirtualDom`, with a stand-in for the page that records what each
//! script is told (the same stand-in as `document_language`'s).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::task::{Context, Poll};

use dioxus::dioxus_core::NoOpMutations;
use dioxus::document::{Document, Eval, EvalError, Evaluator};
use dioxus::prelude::*;
use dioxus::signals::{AnyStorage, Owner, UnsyncStorage};
use omriss_ui::TextSize;
use serde_json::{Value, json};

use super::{DocumentTextSize, TEXT_SIZE_SCRIPT, text_size_head};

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
    static START: Cell<TextSize> = const { Cell::new(TextSize::NORMAL) };
    static SIZE: Cell<Option<Signal<TextSize>>> = const { Cell::new(None) };
}

fn window() -> Element {
    let size = use_signal(|| START.get());
    SIZE.set(Some(size));
    rsx! { DocumentTextSize { size } }
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..5 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

fn open(start: TextSize) -> (VirtualDom, Told) {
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

fn choose(dom: &mut VirtualDom, size: TextSize) {
    dom.in_scope(ScopeId::ROOT, || SIZE.get().expect("a window").set(size));
    settle(dom);
}

fn percents(told: &Told) -> Vec<Value> {
    told.borrow()
        .iter()
        .map(|(js, data)| {
            assert_eq!(js, TEXT_SIZE_SCRIPT);
            data.clone()
        })
        .collect()
}

#[test]
fn the_size_is_said_when_the_window_opens_and_each_time_it_changes() {
    let (mut dom, told) = open(TextSize::NORMAL);
    assert_eq!(percents(&told), [json!(100)]);
    choose(&mut dom, TextSize::OFFERED[2]);
    choose(&mut dom, TextSize::OFFERED[1]);
    assert_eq!(percents(&told), [json!(100), json!(150), json!(125)]);
}

#[test]
fn a_window_that_opens_large_says_so_at_once() {
    let (_dom, told) = open(TextSize::OFFERED[2]);
    assert_eq!(percents(&told), [json!(150)]);
}

/// The script sets the root's size from what it is sent, and moves what is scrolled by the factor.
#[test]
fn the_script_sets_the_root_from_what_it_is_sent_and_keeps_the_place() {
    assert!(TEXT_SIZE_SCRIPT.contains("await dioxus.recv()"));
    assert!(TEXT_SIZE_SCRIPT.contains("root.style.setProperty('--root-size', percent + '%');"));
    // It does not write the toolbar's gate: that is drawn by the toolbar, from the signal (RFC-080 §15.3).
    assert!(!TEXT_SIZE_SCRIPT.contains("data-text-size"));
    assert!(!TEXT_SIZE_SCRIPT.contains("setAttribute"));
    // The factor is what the computed size did, and it multiplies each scrolled container.
    assert!(TEXT_SIZE_SCRIPT.contains("const factor = after / before;"));
    assert!(TEXT_SIZE_SCRIPT.contains("el.scrollTop = el.scrollTop * factor;"));
    // Nothing is set when nothing changed.
    assert!(TEXT_SIZE_SCRIPT.contains("before !== after"));
}

#[test]
fn the_head_sets_the_size_as_a_style_and_each_size_has_its_own() {
    let heads: Vec<String> = TextSize::OFFERED.into_iter().map(text_size_head).collect();
    assert_eq!(
        heads[0],
        "<style id=\"text-size\">:root { --root-size: 100%; }</style>"
    );
    assert!(heads[1].contains("--root-size: 125%;"));
    assert!(heads[2].contains("--root-size: 150%;"));
    assert!(heads.iter().all(|h| !h.contains("<script")));
}
