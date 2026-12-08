//! RFC-090 §15 (§14.3 decided): late keys after a commit that left the field apart from the document
//! are written where they were typed, and nothing already committed is written again.

use dioxus::prelude::*;

use super::{AT_END, Before, NOT_MADE, NOT_RUN, changed, one_write, sync};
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

// ── §16.1: when the committed text has no place ────────────────────────────

/// Two's heading is the file's last line and has no line end: the Enter typed first becomes that line
/// end, so the committed text begins before the section's body and cannot be said to be anywhere.
const NO_LINE_END: Opening = opening("# One\n\nalpha\n\n# Two");
const COMMITTED: &str = "# One\n\nalpha\n\n# Two\nhead\n# Split\ntail";

fn unplaceable(held: &str) -> Page {
    let mut page = Page::on(NO_LINE_END, "Two");
    split(&mut page);
    assert_eq!(page.source(), COMMITTED);
    refuse_once(&mut page, held);
    page
}

/// One run of new text, wherever in the field it was typed (here at the end, and on the `# Split`
/// line): that run and nothing else is added at the end of the section on screen.
#[test]
fn one_run_with_no_place_is_added_at_the_end_of_the_section_on_screen() {
    for held in ["\nhead\n# Split\ntail!", "\nhead\n# Split!\ntail"] {
        let mut page = unplaceable(held);
        assert_eq!(
            page.source(),
            "# One\n\nalpha\n\n# Two\nhead\n!\n# Split\ntail",
            "{held:?}"
        );
        assert_eq!(page.status(), AT_END);
    }
}

/// Typing in two places, a replacement, and a Backspace across the split are not one run: writing
/// them at the end would write the committed text a second time, or take out bytes nobody can find.
#[test]
fn anything_else_with_no_place_is_not_written_and_said() {
    for held in [
        "X\nhead\n# Split\ntail!",
        "\nhead\n# Split\ntaXl",
        "\nhead# Split\ntail",
        "\nhea\n# Split\ntail",
    ] {
        let mut page = unplaceable(held);
        assert_eq!(page.source(), COMMITTED, "{held:?}");
        assert_eq!(page.status(), NOT_MADE, "{held:?}");
        assert!(take().is_empty());
    }
}

/// The same typing where the committed text does have a place is simply made there.
#[test]
fn the_same_typing_is_made_where_the_text_has_a_place() {
    for (held, section) in [
        ("X\nhead\n# Split\ntail!", "X\nhead\n# Split\ntail!"),
        ("\nhead\n# Split\ntaXl", "\nhead\n# Split\ntaXl"),
        ("\nhead# Split\ntail", "\nhead# Split\ntail"),
        ("\nhead\n# Split!\ntail", "\nhead\n# Split!\ntail"),
    ] {
        let mut page = Page::on(SECTIONS, "Two");
        split(&mut page);
        refuse_once(&mut page, held);
        let source = page.source();
        let expected =
            format!("# One\n\nalpha\n\n## Inner\n\ndeep\n\n# Two\n{section}\n# Three\n\ntail\n");
        assert_eq!(source, expected, "{held:?}");
        assert_eq!(page.status(), "", "{held:?}");
    }
}

/// It is said instead of "not done" when an action was taken back too.
#[test]
fn not_made_is_said_rather_than_not_done() {
    let mut page = Page::on(NO_LINE_END, "Two");
    page.type_text(TYPED);
    page.history(HistoryKey::Undo);
    let mut writes = take();
    assert_eq!(writes.len(), 1);
    page.answer(&writes.remove(0), changed("\nhead\n# Split\ntaXl"));
    assert_eq!(page.source(), COMMITTED, "the undo is taken back");
    assert_eq!(page.status(), NOT_MADE);
}

/// When the click that saved the split also went elsewhere, the run goes to the end of the section
/// that is on screen, which is the one the words speak of.
#[test]
fn after_a_move_a_run_with_no_place_goes_to_the_section_on_screen() {
    let mut page = Page::on(NO_LINE_END, "Two");
    page.type_text(TYPED);
    page.go("One");
    refuse_once(&mut page, "\nhead\n# Split\ntail!");
    assert_eq!(page.title(), "One");
    assert_eq!(
        page.source(),
        "# One\n\nalpha\n\n!\n# Two\nhead\n# Split\ntail"
    );
    assert_eq!(page.status(), AT_END);
}

// ── §16.2: Back and Forward after an action is taken back ──────────────────

/// The section the moved one changes places with, opened before it, is still where Back goes once the
/// move is taken back, whether or not the commit before the move left the field apart.
#[test]
fn back_survives_a_move_up_that_is_taken_back() {
    for (typed, late) in [(TYPED, "\nhead\n# Split\ntail!"), ("\nplain", "\nplain!")] {
        let mut page = Page::on(SECTIONS, "One");
        page.go("Two");
        page.answer(&one_write(), Answer::Applied);
        page.type_text(typed);
        page.run(|mut s| {
            crate::draft_sync::commit_and_resync(&mut s.session, &mut s.draft, &mut s.status);
            let before = Before::editing(&s.session);
            assert!(s.session.write().move_focused_up().is_ok());
            sync(&s.session, &mut s.draft, s.status, before);
        });
        let _ = page.render();
        for write in &take() {
            page.answer(write, changed(late));
        }
        assert_eq!(page.status(), NOT_RUN, "{typed:?}");
        let back = page.run(|mut s| {
            s.session.write().back();
            s.session
                .peek()
                .focused_path()
                .last()
                .map(|item| item.title.clone())
        });
        assert_eq!(back.as_deref(), Some("One"), "{typed:?}");
        // No write is left unanswered for the next page.
        for write in &take() {
            page.answer(write, Answer::Applied);
        }
    }
}

/// And when a move was made before the action: the view returns to where the typing was made, and
/// then goes where the move went, with the history it had.
#[test]
fn back_survives_a_move_to_another_section_and_a_taken_back_action() {
    let mut page = Page::on(SECTIONS, "Three");
    page.go("Two");
    page.answer(&one_write(), Answer::Applied);
    page.type_text("\nplain");
    page.go("One");
    page.run(|mut s| {
        let before = Before::editing(&s.session);
        assert!(s.session.write().move_focused_down().is_ok());
        sync(&s.session, &mut s.draft, s.status, before);
    });
    let _ = page.render();
    for write in &take() {
        page.answer(write, changed("\nplain!"));
    }
    assert!(
        page.source().contains("# Two\n\nplain!"),
        "{:?}",
        page.source()
    );
    let back = |page: &mut Page| {
        page.run(|mut s| {
            s.session.write().back();
            s.session
                .peek()
                .focused_path()
                .last()
                .map(|item| item.title.clone())
        })
    };
    assert_eq!(back(&mut page).as_deref(), Some("Two"));
    assert_eq!(back(&mut page).as_deref(), Some("Three"));
}
