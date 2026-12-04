//! 0.18.0 D.3, level 2: when a document opens, the opened section's branch is expanded,
//! so the map shows the level the Writing Area shows; a branch the user then closes
//! stays closed.

use std::cell::Cell;

use dioxus::prelude::*;
use omriss_core::DocumentFormat;
use omriss_ui::i18n::Locale;
use omriss_ui::{ContentStamp, EditorSession, FileTextProfile};

use super::DocumentMapPane;
use crate::test_keys::{click, settle};
use crate::test_texts::elements_in;

const PAPER: &str = include_str!("../../../core/tests/fixtures/academic-paper.md");

thread_local! {
    static SESSION: Cell<Option<Signal<EditorSession>>> = const { Cell::new(None) };
    static CASE: Cell<(&'static str, DocumentFormat)> =
        const { Cell::new(("", DocumentFormat::Markdown)) };
}

fn opened(source: &str, format: DocumentFormat) -> EditorSession {
    let mut session = EditorSession::open_detected(
        source.to_string(),
        None,
        FileTextProfile::detect(source, false),
        format,
    )
    .unwrap();
    session.settle_on_open();
    session
}

fn page() -> Element {
    let (source, format) = CASE.with(Cell::get);
    let session = use_signal(|| opened(source, format));
    SESSION.with(|s| s.set(Some(session)));
    rsx! {
        DocumentMapPane {
            visible: true,
            on_toggle: move |()| {},
            focus_claim: use_signal(|| false),
            session,
            locale: use_signal(|| Locale::En),
            draft: use_signal(String::new),
            status: use_signal(String::new),
            request: use_signal(|| None),
        }
    }
}

fn mounted(source: &'static str, format: DocumentFormat) -> VirtualDom {
    CASE.with(|c| c.set((source, format)));
    let mut dom = VirtualDom::new(page);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

/// The names of the rows the map shows.
fn rows(dom: &VirtualDom) -> Vec<String> {
    elements_in(dom)
        .into_iter()
        .filter(|e| e.attr("class") == Some("dx-swdir-label"))
        .map(|e| e.text)
        .collect()
}

fn change(dom: &mut VirtualDom, with: impl FnOnce(&mut EditorSession)) {
    let mut session = SESSION.with(Cell::get).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || with(&mut session.write()));
    settle(dom);
}

/// The first caret that opens or closes something.
fn close_the_first_branch(dom: &mut VirtualDom) {
    let caret = elements_in(dom)
        .into_iter()
        .find(|e| e.attr("class") == Some("dx-swdir-caret") && !e.text.is_empty())
        .expect("a branch")
        .id
        .expect("its caret has a handler");
    click(dom, caret);
}

#[test]
fn the_opened_sections_children_are_listed() {
    let dom = mounted(PAPER, DocumentFormat::Markdown);
    let shown = rows(&dom);
    assert_eq!(
        shown[0],
        "On Source Preservation in Structured Text Editors"
    );
    for title in ["Abstract", "1 Introduction", "2 Background"] {
        assert!(shown.iter().any(|r| r == title), "{title}: {shown:?}");
    }
    // One level, the one the Writing Area shows: its children stay closed.
    assert!(!shown.iter().any(|r| r == "1.1 Motivation"), "{shown:?}");
}

#[test]
fn a_json_files_opened_member_is_expanded_too() {
    let dom = mounted("{\"first\": {\"inside\": 1}}", DocumentFormat::Json);
    assert_eq!(rows(&dom), ["first", "inside"]);
}

/// The user closes it: it stays closed while they move about and edit, and through a
/// change of the structure.
#[test]
fn a_branch_the_user_closes_stays_closed() {
    let mut dom = mounted(PAPER, DocumentFormat::Markdown);
    close_the_first_branch(&mut dom);
    assert_eq!(rows(&dom).len(), 1, "{:?}", rows(&dom));

    change(&mut dom, |s| s.show_outline());
    assert_eq!(rows(&dom).len(), 1, "the overview");
    change(&mut dom, |s| {
        let first = s.outline_items()[0].id;
        s.focus(first).unwrap();
    });
    assert_eq!(rows(&dom).len(), 1, "the section again");
    change(&mut dom, |s| {
        let snapshot = s.current_snapshot().unwrap();
        s.commit_focused_body(&snapshot, "new words\n\n## Added\n\nx\n".to_string())
            .unwrap();
    });
    assert_eq!(rows(&dom).len(), 1, "an edit that changes the structure");
}

/// Another document, or the same file reloaded, is an opening again: also when the ids
/// are the ones the user had closed.
#[test]
fn each_opening_expands_again() {
    let mut dom = mounted(PAPER, DocumentFormat::Markdown);
    close_the_first_branch(&mut dom);
    change(&mut dom, |s| *s = opened(PAPER, DocumentFormat::Markdown));
    assert!(rows(&dom).iter().any(|r| r == "Abstract"), "opened again");

    close_the_first_branch(&mut dom);
    change(&mut dom, |s| {
        let text = format!("{PAPER}\nmore\n");
        let stamp = ContentStamp::of(text.as_bytes());
        s.reload_from_disk(text, FileTextProfile::detect(PAPER, false), stamp)
            .unwrap();
        s.settle_on_open();
    });
    assert!(rows(&dom).iter().any(|r| r == "Abstract"), "reloaded");
}
