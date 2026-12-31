//! RFC-083 §11.4: a notice is dismissed by what it is, never by its row.

use dioxus::prelude::*;

use super::{NoticeLine, NoticeRow};
use crate::test_keys::click;
use crate::test_texts::elements_in;

thread_local! {
    static DISMISSED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn host() -> Element {
    let lines = [
        NoticeLine {
            key: "first".into(),
            text: vec![omriss_ui::i18n::Piece::Words("One".into())],
        },
        NoticeLine {
            key: "second".into(),
            text: vec![omriss_ui::i18n::Piece::Words("Two".into())],
        },
    ];
    rsx! {
        for line in lines {
            NoticeRow {
                key: "{line.key}",
                line: line.clone(),
                dismiss_label: "Dismiss".to_string(),
                on_dismiss: |key: String| DISMISSED.with(|d| d.borrow_mut().push(key)),
            }
        }
    }
}

#[test]
fn a_click_dismisses_the_notice_it_is_on_by_its_key() {
    DISMISSED.with(|d| d.borrow_mut().clear());
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    let buttons: Vec<_> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.tag == "button")
        .collect();
    assert_eq!(buttons.len(), 2);
    click(&mut dom, buttons[1].id.expect("a listener"));
    click(&mut dom, buttons[0].id.expect("a listener"));
    assert_eq!(
        DISMISSED.with(|d| d.borrow().clone()),
        vec!["second".to_string(), "first".to_string()]
    );
}

#[test]
fn a_notice_row_is_plain_and_the_announcer_says_it() {
    // A row comes and goes with the view, so it says nothing by itself (RFC-080 §15.10): `messages.rs` announces a notice when it arrives.
    let dom = {
        let mut dom = VirtualDom::new(host);
        dom.rebuild_in_place();
        dom
    };
    let rows: Vec<_> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.attr("class") == Some("settings-notice"))
        .collect();
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(row.attr("role"), None);
        assert_eq!(row.attr("aria-live"), None);
    }
}
