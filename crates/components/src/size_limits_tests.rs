//! RFC-068 §11–§12: what the user is told about a file that is too large to show as a structure,
//! and about a plain file text that is too large to edit. The sentences are in both locales, state
//! the constants (read from the code, not copied), and are true for every file they are shown for.

use std::cell::Cell;

use dioxus::prelude::*;
use omriss_core::{DocumentFormat, MAX_STRUCTURE_NODES};
use omriss_ui::i18n::{Locale, t, t_args};
use omriss_ui::{EditorSession, FileTextProfile, MAX_EDITABLE_PLAIN_TEXT_BYTES};

use crate::raw_source::{RawSourceView, editing_limit_text};
use crate::test_texts::{elements_of_settled, texts_of};
use crate::unreadable::{thousands, too_large_message, why_no_structure};

fn session_of(source: String, format: DocumentFormat) -> EditorSession {
    let profile = FileTextProfile::detect(&source, false);
    let mut s = EditorSession::open_detected(source, Some("x".into()), profile, format).unwrap();
    s.settle_on_open();
    s
}

fn tiny_array(items: usize) -> String {
    let mut s = String::with_capacity(items * 2 + 2);
    s.push('[');
    for i in 0..items {
        if i > 0 {
            s.push(',');
        }
        s.push('1');
    }
    s.push(']');
    s
}

#[test]
fn the_sentence_states_the_constant_and_what_can_be_done_in_both_locales() {
    assert_eq!(thousands(MAX_STRUCTURE_NODES), "1,000,000");
    assert_eq!(thousands(0), "0");
    assert_eq!(thousands(999), "999");
    assert_eq!(thousands(1_234_567), "1,234,567");
    for lang in [Locale::En, Locale::Ja] {
        for editable in [true, false] {
            let text = too_large_message(lang, editable);
            assert!(text.contains("1,000,000"), "{lang:?} {editable}: {text}");
            assert!(!text.contains("{limit}"), "{text}");
        }
    }
    // English, in the architect's words: view, and edit only when it is allowed (§12.3).
    let editable = too_large_message(Locale::En, true);
    assert_eq!(
        editable,
        "This file has more than 1,000,000 items, too many to show as a structure. You can view and edit its text in Plain file text."
    );
    let view_only = too_large_message(Locale::En, false);
    assert!(view_only.contains("view its text"), "{view_only}");
    assert!(
        !view_only.contains("view and edit"),
        "never promises an edit the view will not allow: {view_only}"
    );
    assert!(view_only.contains("too large to edit"), "{view_only}");
    // Japanese says the same two things.
    assert!(too_large_message(Locale::Ja, true).contains("表示・編集できます"));
    assert!(!too_large_message(Locale::Ja, false).contains("表示・編集"));
}

#[test]
fn which_sentence_a_file_gets_follows_why_its_structure_is_not_shown() {
    let too_large = session_of(tiny_array(MAX_STRUCTURE_NODES), DocumentFormat::Json);
    // A file over the node ceiling is at least 2 MB, above the editing limit: view-only words.
    assert!(!too_large.raw_editable());
    assert_eq!(
        why_no_structure(Locale::En, &too_large),
        too_large_message(Locale::En, false)
    );
    let broken = session_of("[1,,2]".to_string(), DocumentFormat::Json);
    let says = why_no_structure(Locale::En, &broken);
    assert!(says.contains("could not be read as JSON"), "{says}");
    assert!(!says.contains("1,000,000"));
}

thread_local! {
    static SOURCE_LEN: Cell<usize> = const { Cell::new(0) };
}

/// A plain file text view of a Markdown file of `SOURCE_LEN` bytes.
fn raw_view_app() -> Element {
    let n = SOURCE_LEN.with(Cell::get);
    let mut source = String::from("# T\n\n");
    source.push_str(&"x".repeat(n - source.len()));
    let mut s = session_of(source, DocumentFormat::Markdown);
    s.show_raw();
    let session = Signal::new(s);
    let (locale, draft, status) = (
        Signal::new(Locale::En),
        Signal::new(String::new()),
        Signal::new(String::new()),
    );
    let map_visible = Signal::new(true);
    rsx! { RawSourceView { session, locale, draft, status, map_visible } }
}

fn raw_view(len: usize) -> (Vec<String>, bool) {
    SOURCE_LEN.with(|c| c.set(len));
    let has_edit_button = elements_of_settled(raw_view_app)
        .iter()
        .any(|e| e.attr("class") == Some("raw-edit-toggle"));
    (texts_of(raw_view_app), has_edit_button)
}

#[test]
fn at_the_editing_limit_the_view_offers_edit() {
    let (texts, has_button) = raw_view(MAX_EDITABLE_PLAIN_TEXT_BYTES);
    assert!(has_button);
    let shown = texts.join(" | ");
    assert!(
        shown.contains(t(Locale::En, "raw.readonly_notice")),
        "{shown}"
    );
    assert!(!shown.contains("too large to edit"), "{shown}");
}

#[test]
fn above_the_editing_limit_edit_gives_way_to_the_reason() {
    let (texts, has_button) = raw_view(MAX_EDITABLE_PLAIN_TEXT_BYTES + 1);
    assert!(!has_button, "no Edit button above the limit");
    let shown = texts.join(" | ");
    let reason = t_args(
        Locale::En,
        "raw.too_large_to_edit",
        &[("limit", &editing_limit_text())],
    );
    assert!(shown.contains(&reason), "{shown}");
    // It says why, that the text is read-only, and that the file is not changed.
    assert_eq!(
        reason,
        "This text is larger than 1 MB, too large to edit here. It is shown read-only, and the file is not changed."
    );
    // The reading is not limited: the view still shows the text.
    assert!(
        !shown.contains(t(Locale::En, "raw.readonly_notice")),
        "{shown}"
    );
}

#[test]
fn the_reason_exists_in_both_locales_with_the_limit_in_it() {
    for lang in [Locale::En, Locale::Ja] {
        let text = t_args(
            lang,
            "raw.too_large_to_edit",
            &[("limit", &editing_limit_text())],
        );
        assert!(text.contains("1 MB"), "{lang:?}: {text}");
        assert_ne!(text, "raw.too_large_to_edit");
    }
    assert!(t(Locale::Ja, "raw.too_large_to_edit").contains("読み取り専用"));
}
