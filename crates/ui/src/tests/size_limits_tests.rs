//! RFC-068 §11–§12: what a session does with a file that is too large to show as a structure,
//! and with a plain file text too large to edit.

use omriss_core::{DocumentFormat, MAX_STRUCTURE_NODES};

use crate::session::{EmptyMap, MAX_EDITABLE_PLAIN_TEXT_BYTES};
use crate::{EditorSession, FileTextProfile};

fn open(source: String, format: DocumentFormat) -> EditorSession {
    let profile = FileTextProfile::detect(&source, false);
    let mut s = EditorSession::open_detected(source, Some("x".into()), profile, format).unwrap();
    s.settle_on_open();
    s
}

/// `[1,1,…]` with `items` items.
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
fn a_json_over_the_node_ceiling_opens_in_plain_file_text_with_its_own_reason() {
    let s = open(tiny_array(MAX_STRUCTURE_NODES), DocumentFormat::Json);
    assert!(
        s.is_raw(),
        "it opens in plain file text, as an unreadable file does"
    );
    assert!(!s.structure_readable());
    assert_eq!(s.empty_map(), Some(EmptyMap::TooLarge));
}

#[test]
fn an_invalid_json_is_still_unreadable_not_too_large() {
    let s = open("[1,,2]".to_string(), DocumentFormat::Json);
    assert_eq!(s.empty_map(), Some(EmptyMap::Unreadable));
}

#[test]
fn a_json_at_the_ceiling_still_has_its_structure() {
    let s = open(tiny_array(MAX_STRUCTURE_NODES - 1), DocumentFormat::Json);
    assert!(s.structure_readable());
    assert_ne!(s.empty_map(), Some(EmptyMap::TooLarge));
}

#[test]
fn markdown_is_not_subject_to_the_node_ceiling() {
    // Many headings, far fewer than the ceiling: unaffected, and never TooLarge.
    let mut text = String::new();
    for i in 0..2_000 {
        text.push_str(&format!("# Heading {i}\n\nbody\n\n"));
    }
    let s = open(text, DocumentFormat::Markdown);
    assert!(s.structure_readable());
    assert_ne!(s.empty_map(), Some(EmptyMap::TooLarge));
}

#[test]
fn the_plain_file_text_is_editable_up_to_the_limit_and_not_above() {
    assert_eq!(MAX_EDITABLE_PLAIN_TEXT_BYTES, 1_000_000);
    let line = "lorem ipsum dolor sit amet\n";
    let mut at = String::from("# T\n\n");
    while at.len() + line.len() <= MAX_EDITABLE_PLAIN_TEXT_BYTES {
        at.push_str(line);
    }
    let pad = MAX_EDITABLE_PLAIN_TEXT_BYTES - at.len();
    at.push_str(&"x".repeat(pad));
    assert_eq!(at.len(), MAX_EDITABLE_PLAIN_TEXT_BYTES);
    let mut over = at.clone();
    over.push('y');

    let mut s = open(at, DocumentFormat::Markdown);
    s.show_raw();
    assert!(s.raw_editable(), "exactly at the limit is editable");
    assert!(!s.begin_raw_edit().is_empty());
    assert!(s.raw_editing());

    let mut s = open(over, DocumentFormat::Markdown);
    s.show_raw();
    assert!(!s.raw_editable(), "one byte over is read-only");
    assert_eq!(s.begin_raw_edit(), "", "no draft is started");
    assert!(!s.raw_editing(), "and the view stays read-only");
}
