//! Level 2: the component in a `VirtualDom`, with a stand-in for the page that records what each
//! script is told.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::task::{Context, Poll};

use dioxus::dioxus_core::NoOpMutations;
use dioxus::document::{Document, Eval, EvalError, Evaluator};
use dioxus::prelude::*;
use dioxus::signals::{AnyStorage, Owner, UnsyncStorage};
use omriss_ui::i18n::Locale;
use serde_json::{Value, json};

use super::{DocumentLanguage, LANGUAGE_SCRIPT};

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
    static START: Cell<Locale> = const { Cell::new(Locale::En) };
    static LOCALE: Cell<Option<Signal<Locale>>> = const { Cell::new(None) };
}

fn window() -> Element {
    let locale = use_signal(|| START.get());
    LOCALE.set(Some(locale));
    rsx! { DocumentLanguage { locale } }
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..5 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

/// A window opened in `start`, and what its page has been told since.
fn open(start: Locale) -> (VirtualDom, Told) {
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

fn switch(dom: &mut VirtualDom, to: Locale) {
    dom.in_scope(ScopeId::ROOT, || LOCALE.get().expect("a window").set(to));
    settle(dom);
}

/// The values the language script was told, in order; every one of them went to that script.
fn languages(told: &Told) -> Vec<Value> {
    told.borrow()
        .iter()
        .map(|(js, data)| {
            assert_eq!(js, LANGUAGE_SCRIPT);
            data.clone()
        })
        .collect()
}

#[test]
fn each_locale_is_said_when_the_window_opens() {
    for (locale, tag) in [(Locale::En, "en"), (Locale::Ja, "ja")] {
        let (_dom, told) = open(locale);
        assert_eq!(languages(&told), [json!([tag, "ltr"])]);
    }
}

#[test]
fn a_change_of_language_is_said_again_each_time() {
    let (mut dom, told) = open(Locale::En);
    switch(&mut dom, Locale::Ja);
    switch(&mut dom, Locale::En);
    assert_eq!(
        languages(&told),
        [
            json!(["en", "ltr"]),
            json!(["ja", "ltr"]),
            json!(["en", "ltr"])
        ]
    );
}

/// The script names the two attributes of the root element and holds no value of its own.
#[test]
fn the_script_sets_the_root_element_from_what_it_is_sent() {
    assert!(LANGUAGE_SCRIPT.contains("await dioxus.recv()"));
    assert!(LANGUAGE_SCRIPT.contains("document.documentElement.lang = lang;"));
    assert!(LANGUAGE_SCRIPT.contains("document.documentElement.dir = dir;"));
}
