//! Level 2: the component in a `VirtualDom`, with a stand-in for the page that answers the narrow script as the page would.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::task::{Context, Poll};

use dioxus::dioxus_core::NoOpMutations;
use dioxus::document::{Document, Eval, EvalError, Evaluator};
use dioxus::prelude::*;
use dioxus::signals::{AnyStorage, Owner, UnsyncStorage};
use omriss_ui::NARROW_BELOW_REM;
use serde_json::{Value, json};

use super::{DocumentNarrow, MapPanel, NARROW_SCRIPT};

type Started = Rc<RefCell<Vec<String>>>;

struct Page {
    started: Started,
    owner: Owner,
}

struct Script {
    js: String,
}

thread_local! {
    /// What the page will say next, in order, to the narrow script.
    static ANSWERS: RefCell<VecDeque<bool>> = const { RefCell::new(VecDeque::new()) };
    static NARROW: Cell<Option<Signal<bool>>> = const { Cell::new(None) };
}

impl Document for Page {
    fn eval(&self, js: String) -> Eval {
        self.started.borrow_mut().push(js.clone());
        Eval::new(
            self.owner
                .insert(Box::new(Script { js }) as Box<dyn Evaluator>),
        )
    }
}

impl Evaluator for Script {
    fn send(&self, _: Value) -> Result<(), EvalError> {
        Ok(())
    }
    fn poll_recv(&mut self, _: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        if self.js == NARROW_SCRIPT
            && let Some(answer) = ANSWERS.with(|a| a.borrow_mut().pop_front())
        {
            return Poll::Ready(Ok(json!(answer)));
        }
        Poll::Pending
    }
    fn poll_join(&mut self, _: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        Poll::Pending
    }
}

fn window() -> Element {
    let narrow = use_signal(|| false);
    NARROW.set(Some(narrow));
    rsx! { DocumentNarrow { narrow } }
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..8 {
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

fn open(answers: &[bool]) -> (VirtualDom, Started) {
    ANSWERS.with(|a| *a.borrow_mut() = answers.iter().copied().collect());
    let started = Started::default();
    let page: Rc<dyn Document> = Rc::new(Page {
        started: started.clone(),
        owner: UnsyncStorage::owner(),
    });
    let mut dom = VirtualDom::new(window).with_root_context(page);
    dom.rebuild_in_place();
    settle(&mut dom);
    (dom, started)
}

fn narrow(dom: &mut VirtualDom) -> bool {
    dom.in_scope(ScopeId::ROOT, || *NARROW.get().expect("a window").peek())
}

/// The script's limit is the application's: `44.25` is written once in the rule and once in the script, and they are the same number.
#[test]
fn the_script_asks_the_same_limit_as_the_rule_in_rem() {
    assert!(
        NARROW_SCRIPT.contains(&format!("const limit = {NARROW_BELOW_REM};")),
        "{NARROW_SCRIPT}"
    );
    // In `rem`, so that the root's size moves it; watched when the window changes and when the text size does.
    assert!(NARROW_SCRIPT.contains("+ 'rem'"));
    assert!(NARROW_SCRIPT.contains("new ResizeObserver(say).observe(probe)"));
    assert!(NARROW_SCRIPT.contains("window.addEventListener('resize', say)"));
    // The width it compares is the window's, not the document's.
    assert!(NARROW_SCRIPT.contains("document.documentElement.clientWidth <"));
    // It says it only when the answer changes, so that a resize does not wake the application for nothing.
    assert!(NARROW_SCRIPT.contains("if (narrow !== last)"));
}

#[test]
fn a_window_is_not_narrow_until_the_page_says_so_and_then_is_what_the_page_says() {
    let (mut dom, started) = open(&[]);
    assert_eq!(started.borrow().as_slice(), [NARROW_SCRIPT.to_string()]);
    assert!(!narrow(&mut dom), "the page has not answered");

    let (mut dom, _) = open(&[true]);
    assert!(narrow(&mut dom));
}

#[test]
fn each_answer_replaces_the_last_one() {
    let (mut dom, _) = open(&[true, false, true]);
    assert!(narrow(&mut dom), "the last of the three");
    let (mut dom, _) = open(&[true, false]);
    assert!(!narrow(&mut dom));
}

#[test]
fn a_panel_is_closed_until_it_is_opened() {
    assert_eq!(MapPanel::default(), MapPanel::Closed);
    assert!(!MapPanel::Closed.is_open());
    assert!(MapPanel::OpenFromStrip.is_open());
    assert!(MapPanel::OpenByKey.is_open());
}
