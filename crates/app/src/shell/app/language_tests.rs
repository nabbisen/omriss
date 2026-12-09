//! RFC-079 §3.1: the window that opens tells its page which language it is in.

use std::cell::RefCell;
use std::rc::Rc;
use std::task::{Context, Poll};

use dioxus::dioxus_core::NoOpMutations;
use dioxus::document::{Document, Eval, EvalError, Evaluator};
use dioxus::prelude::*;
use dioxus::signals::{AnyStorage, Owner, UnsyncStorage};
use omriss_ui::i18n::Locale;
use serde_json::{Value, json};

use super::App;
use crate::cli::StartupArg;

type Told = Rc<RefCell<Vec<(String, Value)>>>;

/// A page that records what each script is told.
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

#[test]
fn the_window_says_its_language_when_it_opens() {
    for (locale, tag) in [(Locale::En, "en"), (Locale::Ja, "ja")] {
        let told = Told::default();
        let page: Rc<dyn Document> = Rc::new(Page {
            told: told.clone(),
            owner: UnsyncStorage::owner(),
        });
        let mut dom = VirtualDom::new(App)
            .with_root_context(page)
            .with_root_context(StartupArg::None)
            .with_root_context(locale);
        dom.rebuild_in_place();
        for _ in 0..5 {
            dom.render_immediate(&mut NoOpMutations);
        }
        let said: Vec<Value> = told
            .borrow()
            .iter()
            .filter(|(js, _)| js.contains("document.documentElement.lang"))
            .map(|(_, data)| data.clone())
            .collect();
        assert_eq!(said, [json!([tag, "ltr"])]);
    }
}
