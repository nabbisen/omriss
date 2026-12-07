//! RFC-090 §10: a script that answers waits in the page for omriss to say it has the answer
//! (`field/answer.js`). If the component that waited leaves the screen first, its future is
//! dropped; the word must be sent all the same, or the script waits for ever.
//!
//! The page is a stand-in document that keeps every script it is given and what was sent to it.
//! The component is mounted in a bare `VirtualDom` and then removed, as the app does when the
//! Writing Area goes.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::dioxus_core::NoOpMutations;
use dioxus::document::{Document, Eval, EvalError, Evaluator};
use dioxus::prelude::*;
use dioxus::signals::{Owner, UnsyncStorage};
use serde_json::Value;

use crate::input_ledger::recover;

/// One script the stand-in page was given: its text, and what was said to it.
struct Script {
    text: String,
    said: Rc<RefCell<Vec<Value>>>,
}

thread_local! {
    static PAGE: RefCell<Vec<Script>> = const { RefCell::new(Vec::new()) };
    static SHOWN: Cell<bool> = const { Cell::new(true) };
}

struct Waiting {
    said: Rc<RefCell<Vec<Value>>>,
}

impl Evaluator for Waiting {
    fn send(&self, data: Value) -> Result<(), EvalError> {
        self.said.borrow_mut().push(data);
        Ok(())
    }
    fn poll_recv(&mut self, _: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        Poll::Pending
    }
    fn poll_join(&mut self, _: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        Poll::Pending
    }
}

/// The page: every script it is given is recorded and waits for its answer, which never comes
/// (the component leaves first).
struct Page;

impl Document for Page {
    fn eval(&self, js: String) -> Eval {
        let said = Rc::new(RefCell::new(Vec::new()));
        PAGE.with_borrow_mut(|page| {
            page.push(Script {
                text: js,
                said: said.clone(),
            })
        });
        // The box lives as long as the owner: the app's own is the page's query slot, which
        // outlives the component.
        let owner: Owner<UnsyncStorage> = UnsyncStorage::owner();
        let eval = Eval::new(owner.insert(Box::new(Waiting { said })));
        std::mem::forget(owner);
        eval
    }
}

fn host() -> Element {
    use_context_provider(|| Rc::new(Page) as Rc<dyn Document>);
    rsx! { if SHOWN.get() { Reader {} } }
}

/// The component that has a read-back pending: it asks for one the way a refused commit does.
#[component]
fn Reader() -> Element {
    use_hook(|| {
        let draft = Signal::new(String::new());
        let status = Signal::new(String::new());
        recover(draft, status, None);
    });
    rsx! {}
}

/// Runs what is ready in the `VirtualDom`, once: the two spawned tasks send their scripts.
fn run_ready(dom: &mut VirtualDom) {
    let mut work = pin!(dom.wait_for_work());
    let mut cx = Context::from_waker(Waker::noop());
    let _ = work.as_mut().poll(&mut cx);
}

fn said_to_any() -> Vec<Value> {
    PAGE.with_borrow(|page| page.iter().flat_map(|s| s.said.borrow().clone()).collect())
}

fn scripts() -> usize {
    PAGE.with_borrow(|page| page.len())
}

#[test]
fn a_read_back_whose_component_leaves_releases_its_scripts() {
    PAGE.with_borrow_mut(Vec::clear);
    SHOWN.set(true);
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    run_ready(&mut dom);

    // Both scripts of the read-back are in the page, waiting, and nobody has said anything.
    assert_eq!(scripts(), 2, "the read and its deadline");
    assert!(
        said_to_any().is_empty(),
        "still waiting: {:?}",
        said_to_any()
    );

    // The Writing Area goes.
    SHOWN.set(false);
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate(&mut NoOpMutations);

    assert_eq!(
        said_to_any(),
        vec![Value::Bool(true), Value::Bool(true)],
        "each of the two scripts was told the word"
    );
    // Each script, exactly once.
    PAGE.with_borrow(|page| {
        for script in page {
            assert_eq!(
                *script.said.borrow(),
                vec![Value::Bool(true)],
                "{}",
                script.text
            );
        }
    });
}

#[test]
fn a_read_back_that_stays_leaves_its_scripts_waiting_until_it_has_an_answer() {
    // The control: the word is not sent early. While the component is there and the page
    // has not answered, nothing is said.
    PAGE.with_borrow_mut(Vec::clear);
    SHOWN.set(true);
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    run_ready(&mut dom);
    run_ready(&mut dom);
    assert_eq!(scripts(), 2);
    PAGE.with_borrow(|page| {
        for script in page {
            assert!(script.said.borrow().is_empty(), "{}", script.text);
        }
    });
}
