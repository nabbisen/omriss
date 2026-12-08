//! RFC-090 §15 (§14.3 decided): late keys after a commit that left the field apart from the document
//! are written where they were typed, and nothing already committed is written again.

use dioxus::prelude::*;

use super::{AT_END, NOT_RUN, changed, one_write};
use crate::HistoryKey;
use crate::field::Answer;
use crate::field::page_stand_in::take;
use crate::field::tests::{Opening, Page, SECTIONS, opening};

/// Types a heading into Two and commits: Two's body is now "head" only, and the page still holds all.
const TYPED: &str = "\nhead\n# Split\ntail";

fn split(page: &mut Page) {
    page.type_text(TYPED);
    page.commit();
}

fn expected(split_section: &str) -> String {
    format!(
        "# One\n\nalpha\n\n## Inner\n\ndeep\n\n# Two\n\nhead\n{split_section}\n# Three\n\ntail\n"
    )
}

/// The page answers the one write with `held`, and the write that follows is applied.
fn refuse_once(page: &mut Page, held: &str) -> String {
    let write = one_write();
    page.answer(&write, changed(held));
    let next = one_write();
    page.answer(&next, Answer::Applied);
    next.write().text.clone()
}

#[test]
fn a_key_at_the_end_is_written_at_the_end_of_what_was_typed() {
    let mut page = Page::on(SECTIONS, "Two");
    split(&mut page);
    let shown = refuse_once(&mut page, "\nhead\n# Split\ntail!");
    assert_eq!(page.source(), expected("# Split\ntail!"));
    assert_eq!(shown, "\nhead\n", "the field shows Two as it is");
    assert_eq!(page.draft(), shown);
    assert_eq!(page.status(), "");
    assert!(take().is_empty());
}

#[test]
fn a_key_in_the_middle_and_a_deleted_character_go_where_they_were() {
    for (held, section) in [
        ("\nhead\n# Split\ntaXil", "# Split\ntaXil"),
        ("\nhead\n# Split\ntai", "# Split\ntai"),
        ("\nhead!\n# Split\ntail", "# Split\ntail"),
    ] {
        let mut page = Page::on(SECTIONS, "Two");
        split(&mut page);
        refuse_once(&mut page, held);
        let source = page.source();
        if held.contains("head!") {
            assert!(
                source.contains("# Two\n\nhead!\n# Split\ntail\n"),
                "{source:?}"
            );
        } else {
            assert_eq!(source, expected(section), "{held:?}");
        }
    }
}

#[test]
fn the_late_keys_are_one_edit_of_their_own() {
    let mut page = Page::on(SECTIONS, "Two");
    split(&mut page);
    let committed = page.source();
    refuse_once(&mut page, "\nhead\n# Split\ntail!");
    page.run(|mut s| s.session.write().undo().unwrap());
    assert_eq!(page.source(), committed, "one undo takes the late key only");
}

#[test]
fn keys_that_arrive_again_are_placed_after_the_first() {
    let mut page = Page::on(SECTIONS, "Two");
    split(&mut page);
    let first = one_write();
    page.answer(&first, changed("\nhead\n# Split\ntail!"));
    let second = one_write();
    // The page had not taken the write: it holds still more.
    page.answer(&second, changed("\nhead\n# Split\ntail!?"));
    assert_eq!(page.source(), expected("# Split\ntail!?"));
}

#[test]
fn a_crlf_document_keeps_its_line_ends_and_gets_the_key_in_its_place() {
    const CRLF: Opening = opening("# Two\r\n\r\nbeta\r\n\r\n# Three\r\n\r\ntail\r\n");
    for (held, expected) in [
        (
            "\nhead\n# Split\ntail!",
            "# Two\r\n\r\nhead\r\n# Split\r\ntail!\r\n# Three\r\n\r\ntail\r\n",
        ),
        (
            "\nhead\n# Split\ntail\n\nmore",
            "# Two\r\n\r\nhead\r\n# Split\r\ntail\r\n\r\nmore\r\n# Three\r\n\r\ntail\r\n",
        ),
    ] {
        let mut page = Page::on(CRLF, "Two");
        split(&mut page);
        refuse_once(&mut page, held);
        assert_eq!(page.source(), expected, "{held:?}");
    }
}

/// An unclosed code block takes the following sections into this one's text. The field's text with
/// the late key, committed as the section's text, would delete them.
#[test]
fn a_commit_that_took_in_the_next_sections_does_not_lose_them() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text("\n```\ncode");
    page.commit();
    let write = one_write();
    page.answer(&write, changed("\n```\ncode!"));
    let source = page.source();
    assert!(
        source.contains("```\ncode!\n# Three\n\ntail\n"),
        "{source:?}"
    );
}

#[test]
fn a_move_that_committed_the_split_still_goes_there() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text(TYPED);
    page.go("Three");
    let shown = refuse_once(&mut page, "\nhead\n# Split\ntail!");
    assert_eq!(page.title(), "Three");
    assert_eq!(shown, page.draft());
    assert_eq!(page.source(), expected("# Split\ntail!"));
    assert_eq!(page.status(), "");
}

#[test]
fn an_action_after_the_split_is_taken_back_and_the_key_is_still_placed() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text(TYPED);
    // Undo, with typing pending: the commit splits, then the undo is refused with its write.
    page.history(HistoryKey::Undo);
    let mut writes = take();
    assert_eq!(writes.len(), 1);
    page.answer(&writes.remove(0), changed("\nhead\n# Split\ntail!"));
    assert_eq!(page.source(), expected("# Split\ntail!"));
    assert_eq!(page.status(), NOT_RUN);
}

/// §15 "C": the place of the keys changed under them (here by an edit that cannot be taken back as an
/// action), and they are added at the end of the section on screen, and said.
#[test]
fn keys_whose_place_changed_are_added_at_the_end_of_the_section_on_screen() {
    let mut page = Page::on(SECTIONS, "Two");
    split(&mut page);
    let write = one_write();
    page.run(|mut s| {
        let mut session = s.session.write();
        let at = session.source().find("# Split").unwrap();
        let source = session.source().to_string();
        // The bytes on both sides of where the key was typed are rewritten.
        let rewritten = source.replace("tail\n# Three", "taXQ# Three");
        assert_eq!(rewritten[..at], source[..at]);
        let two = session.current_snapshot().unwrap().node_id;
        session.focus(two).unwrap();
        session.show_raw();
        session.commit_raw_draft(&rewritten).unwrap();
        session.leave_raw();
        let two = session
            .outline_items()
            .into_iter()
            .find(|i| i.title == "Two")
            .unwrap()
            .id;
        session.focus(two).unwrap();
    });
    page.answer(&write, changed("\nhead\n# Split\ntail!"));
    let source = page.source();
    assert!(source.contains("# Two\n\nhead\n!"), "{source:?}");
    assert_eq!(source.matches("# Split").count(), 1, "{source:?}");
    assert_eq!(page.status(), AT_END);
}

/// The same when the click that saved the split also went elsewhere: the keys go to the end of the
/// section that is on screen, which is the one the words speak of.
#[test]
fn after_a_move_the_keys_whose_place_changed_go_to_the_section_on_screen() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text(TYPED);
    page.go("One");
    let write = one_write();
    page.run(|mut s| {
        let mut session = s.session.write();
        // The bytes on both sides of where the key was typed are rewritten.
        let rewritten = session.source().replace("tail\n# Three", "taXQ\n# Three");
        let rewritten = rewritten.replace("taXQ\n# Three", "taXQ# Three");
        session.show_raw();
        session.commit_raw_draft(&rewritten).unwrap();
        session.leave_raw();
        let one = session
            .outline_items()
            .into_iter()
            .find(|i| i.title == "One")
            .unwrap()
            .id;
        session.focus(one).unwrap();
    });
    page.answer(&write, changed("\nhead\n# Split\ntail!"));
    let source = page.source();
    assert!(
        source.starts_with("# One\n\nalpha\n\n!\n## Inner"),
        "{source:?}"
    );
    assert_eq!(page.status(), AT_END);
}
