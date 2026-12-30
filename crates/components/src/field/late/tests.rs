//! RFC-090 §8.1.4: late typing, deterministic. The test is the page: it answers each write,
//! so a key "lands between the decision and the write" every time it says so. What the
//! page's own script does with the compare is the GUI check
//! (`scripts/gui/regress-late-typing.sh`).

use dioxus::prelude::*;
use omriss_ui::{FileTextProfile, ViewMode};

use super::{AT_END, Before, NOT_MADE, NOT_RUN};
use crate::HistoryKey;
use crate::draft_sync::{open_node, open_overview, open_preview, sync, zoom_out};
use crate::field::page_stand_in::{Sent, take};
use crate::field::tests::{JSON, MARKDOWN, Page, SECTIONS};
use crate::field::{Answer, report_arrived};
use crate::input_ledger::digest_of;

fn changed(held: &str) -> Answer {
    Answer::Changed(held.to_string())
}

/// The one write sent since the last look.
fn one_write() -> Sent {
    let mut sent = take();
    assert_eq!(sent.len(), 1, "one thing sent to the page");
    let write = sent.remove(0);
    assert!(!write.is_settle());
    write
}

fn one_settle() -> Sent {
    let mut sent = take();
    assert_eq!(sent.len(), 1, "one thing sent to the page");
    let settle = sent.remove(0);
    assert!(settle.is_settle(), "a settle");
    settle
}

impl Page {
    /// The page's answer arrives, as it does in the app: inside the runtime.
    fn answer(&mut self, sent: &Sent, answer: Answer) {
        self.run(|_| sent.answer(answer));
    }

    fn source(&mut self) -> String {
        self.run(|s| s.session.peek().source().to_string())
    }

    fn status(&mut self) -> String {
        self.run(|s| s.status.peek().clone())
    }

    fn title(&mut self) -> String {
        self.run(|s| {
            s.session
                .peek()
                .focused_path()
                .last()
                .map(|item| item.title.clone())
                .unwrap_or_default()
        })
    }

    /// A page with `title` open and its field on screen.
    fn on(opening: crate::field::tests::Opening, title: &str) -> Self {
        let mut page = Page::open(opening);
        page.open_node(title);
        let _ = page.render();
        let _ = take();
        page
    }

    /// Goes to `title`, and renders as the app would before the page answers.
    fn go(&mut self, title: &str) {
        self.open_node(title);
        let _ = self.render();
    }
}

// ── The write itself ───────────────────────────────────────────────────────

/// §8.1.1: a write names the field, what omriss believes it holds, and its generations.
#[test]
fn a_write_names_the_field_what_it_holds_and_its_generations() {
    let mut page = Page::on(SECTIONS, "Two");
    let two = page.draft();
    page.go("Three");
    let first = one_write();
    assert_eq!(first.write().area, digest_of(&two).wire());
    assert!(!first.write().seal, "the same field shows the next section");
    let three = page.draft();
    page.go("Two");
    let second = one_write();
    assert_eq!(second.write().field, first.write().field);
    assert_eq!(second.write().from, first.write().to, "one after another");
    assert!(second.write().to > second.write().from);
    assert_eq!(second.write().area, digest_of(&three).wire());
}

/// §8.1.3: an input from before the field's generation never enters the draft.
#[test]
fn an_input_from_before_the_write_does_not_enter_the_new_draft() {
    let mut page = Page::on(SECTIONS, "Two");
    page.go("Three");
    let write = one_write();
    let three = page.draft();
    let (field, old, new) = (write.write().field, write.write().from, write.write().to);

    page.run(|_| assert!(!report_arrived(Some((field, old)))));
    page.type_text("alpha late");
    assert_eq!(page.draft(), three, "late typing for the section before");

    page.run(|_| assert!(report_arrived(Some((field, new)))));
    page.type_text("tail typed");
    assert_eq!(page.draft(), "tail typed");
}

// ── A commit's own write ───────────────────────────────────────────────────

#[test]
fn a_commit_write_that_is_refused_is_skipped_and_the_typing_is_the_drafts() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text("\nno blank line");
    page.commit();
    let write = one_write();
    assert!(write.write().keep);
    let committed = page.source();

    page.answer(&write, changed("\nno blank line, and more"));
    assert_eq!(page.draft(), "\nno blank line, and more");
    assert_eq!(page.source(), committed, "the commit stands");
    assert_eq!(page.status(), "", "nothing to say");

    // The field is the draft's again: what it holds by then is the draft.
    page.answer(&one_settle(), changed("\nno blank line, and more!"));
    assert_eq!(page.draft(), "\nno blank line, and more!");

    // The next commit adds the separator again.
    page.commit();
    assert!(
        page.source()
            .contains("# Two\n\nno blank line, and more!\n# Three")
    );
}

/// RFC-090 §14.3: a commit that split the section (the user typed a heading) and whose write the page
/// refused because a key came in. What is put back in the field is never what was already committed
/// as the new section: the next commit would write it again.
#[test]
fn late_typing_after_a_commit_that_split_the_section_is_not_committed_twice() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text("\nhead\n# Split\ntail");
    page.commit();
    let write = one_write();
    assert_eq!(
        page.source().matches("# Split").count(),
        1,
        "the split is committed"
    );

    // A key arrived before the write: the page keeps what it holds and answers with it.
    page.answer(&write, changed("\nhead\n# Split\ntail!"));
    // The key is written where it was typed, and the field is written with the section as it is.
    page.answer(&one_write(), Answer::Applied);
    // The next commit (a click, a save) takes what the field holds.
    page.commit();
    let source = page.source();
    assert_eq!(
        source.matches("# Split").count(),
        1,
        "what was committed is written again: {source:?}"
    );
    assert!(
        source.contains("tail!"),
        "the late key is not lost: {source:?}"
    );
}

/// The same for a move: the click that commits the split also moves to another section, the page
/// refuses that write, and the late typing is committed into the section it was made in (§8.1.2).
#[test]
fn late_typing_after_a_move_that_committed_a_split_is_not_committed_twice() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text("\nhead\n# Split\ntail");
    page.go("Three");
    let write = one_write();
    assert_eq!(
        page.source().matches("# Split").count(),
        1,
        "the split is committed"
    );

    page.answer(&write, changed("\nhead\n# Split\ntail!"));
    let source = page.source();
    assert_eq!(
        source.matches("# Split").count(),
        1,
        "what was committed is written again: {source:?}"
    );
    assert!(
        source.contains("tail!"),
        "the late key is not lost: {source:?}"
    );
}

#[test]
fn a_settled_answer_does_not_undo_a_later_input() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text("x");
    page.commit();
    page.answer(&one_write(), changed("xy"));
    let settle = one_settle();
    page.type_text("xyz");
    page.answer(&settle, changed("xy"));
    assert_eq!(page.draft(), "xyz");
}

// ── Moving to other content ────────────────────────────────────────────────

/// The move stands, the typing is committed where it was made, and the new content is
/// shown with a fresh compare.
#[test]
fn a_move_stands_and_the_late_typing_is_committed_where_it_was_made() {
    let mut page = Page::on(SECTIONS, "Two");
    page.go("Three");
    let three = page.draft();
    let write = one_write();

    page.answer(&write, changed("\nalpha late\n\n"));
    assert!(page.source().contains("# Two\n\nalpha late\n\n# Three"));
    assert_eq!(page.title(), "Three");
    assert_eq!(page.draft(), three);
    let again = one_write();
    assert_eq!(again.write().text, three);
    assert_eq!(again.write().area, digest_of("\nalpha late\n\n").wire());
    assert_eq!(again.write().from, write.write().from, "never raised");

    // Typing goes on: it is committed too, and compared again.
    page.answer(&again, changed("\nalpha later\n\n"));
    assert!(page.source().contains("# Two\n\nalpha later\n\n# Three"));
    assert_eq!(page.title(), "Three");
    page.answer(&one_write(), Answer::Applied);
    assert!(take().is_empty());
    assert_eq!(page.draft(), three);

    // Each is an ordinary undoable edit.
    page.history(HistoryKey::Undo);
    assert!(page.source().contains("# Two\n\nalpha late\n\n# Three"));
}

#[test]
fn a_move_between_json_fields_of_each_kind_commits_the_late_typing() {
    for (first, second, late, expected) in [
        ("name", "other", "alpha!", "\"name\": \"alpha!\""),
        ("count", "more", "125", "\"count\": 125"),
        ("box", "bag", "{\"a\": 9}", "\"box\": {\"a\": 9}"),
    ] {
        let mut page = Page::on(JSON, first);
        if first == "box" {
            page.press("btn-show-raw");
            let _ = page.render();
        }
        page.go(second);
        let now = page.draft();
        let write = one_write();
        assert!(!write.write().seal, "{first}: the same kind of field");
        page.answer(&write, changed(late));
        assert!(
            page.source().contains(expected),
            "{first}: {}",
            page.source()
        );
        assert_eq!(page.title(), second);
        assert_eq!(page.draft(), now, "{second}");
        page.answer(&one_write(), Answer::Applied);
    }
}

/// A field that is about to leave the page is sealed, and what it held is final.
#[test]
fn a_move_that_takes_the_field_away_commits_what_it_held() {
    // Up and out to the overview.
    let mut page = Page::on(SECTIONS, "Two");
    assert!(page.run(|mut s| zoom_out(&mut s.session, &mut s.draft, &mut s.status)));
    let _ = page.render();
    let write = one_write();
    assert!(write.write().seal);
    page.answer(&write, changed("\nalpha late\n\n"));
    assert!(page.source().contains("# Two\n\nalpha late\n\n# Three"));
    assert!(matches!(
        page.run(|s| s.session.peek().view_mode()),
        ViewMode::Outline
    ));
    assert_eq!(page.draft(), "");
    assert!(take().is_empty(), "no field is left to write");

    // The preview.
    drop(page);
    let mut page = Page::on(SECTIONS, "Two");
    assert!(page.run(|mut s| open_preview(
        &mut s.session,
        &mut s.draft,
        &mut s.status,
        s.preview_open
    )));
    let _ = page.render();
    let write = one_write();
    assert!(write.write().seal);
    page.answer(&write, changed("\nalpha seen\n\n"));
    assert!(page.source().contains("# Two\n\nalpha seen\n\n# Three"));
    assert!(page.run(|s| *s.preview_open.peek()));
}

#[test]
fn leaving_the_plain_file_text_commits_the_late_typing_into_the_file() {
    let mut page = Page::open(SECTIONS);
    page.run(|mut s| s.session.write().show_raw());
    let _ = page.render();
    page.press("raw-edit-toggle");
    let _ = page.render();
    let _ = take();
    let late = MARKDOWN.replace("tail", "tail late");

    page.press("raw-edit-toggle");
    let _ = page.render();
    let write = one_write();
    assert!(write.write().seal);
    page.answer(&write, changed(&late));
    assert_eq!(page.source(), late);
    assert!(
        !page.run(|s| s.session.peek().raw_editing()),
        "the move stands"
    );
}

#[test]
fn late_typing_that_cannot_be_committed_keeps_the_view_where_it_was_typed() {
    let mut page = Page::on(JSON, "count");
    let before = page.source();
    page.go("more");
    page.answer(&one_write(), changed("12-"));
    assert_eq!(page.source(), before);
    assert_eq!(page.title(), "count");
    assert_eq!(page.draft(), "12-");
    assert!(page.status().starts_with("focused_content.json.error"));
    one_settle();
}

// ── Actions on history or structure ────────────────────────────────────────

/// Undo and redo are taken back exactly, with the message; the typing stays.
#[test]
fn a_refused_undo_or_redo_is_taken_back() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text("one\n\n");
    page.commit();
    let with_one = page.source();

    page.history(HistoryKey::Undo);
    let _ = page.render();
    page.answer(&one_write(), changed("\none, typed on\n\n"));
    assert_eq!(page.source(), with_one);
    assert_eq!(page.title(), "Two");
    assert_eq!(page.draft(), "\none, typed on\n\n");
    assert_eq!(page.status(), NOT_RUN);
    assert!(!page.run(|s| s.session.peek().can_redo()), "as before");
    page.answer(&one_settle(), changed("\none, typed on\n\n"));

    // Redo.
    drop(page);
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text("one\n\n");
    page.commit();
    page.history(HistoryKey::Undo);
    let undone = page.source();
    page.answer(&one_write(), Answer::Applied);
    page.history(HistoryKey::Redo);
    page.answer(&one_write(), changed("\nalpha typed on\n\n"));
    assert_eq!(page.source(), undone);
    assert!(page.run(|s| s.session.peek().can_redo()), "still to redo");
    assert_eq!(page.draft(), "\nalpha typed on\n\n");
    assert_eq!(page.status(), NOT_RUN);
}

#[test]
fn a_refused_undo_in_a_json_field_of_each_kind_is_taken_back() {
    for (node, typed, late) in [
        ("name", "beta", "beta!"),
        ("count", "13", "134"),
        ("box", "{\"a\": 2}", "{\"a\": 23}"),
    ] {
        let mut page = Page::on(JSON, node);
        if node == "box" {
            page.press("btn-show-raw");
            let _ = page.render();
        }
        page.type_text(typed);
        page.commit();
        let committed = page.source();
        let _ = take();
        page.history(HistoryKey::Undo);
        let _ = page.render();
        page.answer(&one_write(), changed(late));
        assert_eq!(page.source(), committed, "{node}");
        assert_eq!(page.draft(), late, "{node}");
        assert_eq!(page.status(), NOT_RUN, "{node}");
        one_settle();
    }
}

#[test]
fn a_refused_undo_in_the_plain_file_text_is_taken_back() {
    let mut page = Page::open(SECTIONS);
    page.run(|mut s| s.session.write().show_raw());
    let _ = page.render();
    page.press("raw-edit-toggle");
    let _ = page.render();
    let typed = MARKDOWN.replace("tail", "tail 1");
    page.type_text(&typed);
    page.commit();
    let _ = take();
    page.history(HistoryKey::Undo);
    let _ = page.render();
    let late = MARKDOWN.replace("tail", "tail 12");
    page.answer(&one_write(), changed(&late));
    assert_eq!(page.source(), typed);
    assert_eq!(page.draft(), late);
    // The raw draft can still be committed.
    page.commit();
    assert_eq!(page.source(), late);
}

/// A structural edit that takes the section away, and with it the field's content.
#[test]
fn a_refused_structure_edit_is_taken_back_with_the_place_it_was_made_in() {
    let mut page = Page::on(SECTIONS, "Two");
    page.run(|mut s| {
        let before = Before::editing(&s.session);
        assert!(s.session.write().delete_focused().is_ok());
        sync(&s.session, &mut s.draft, s.status, before);
    });
    let _ = page.render();
    page.answer(&one_write(), changed("\nalpha kept\n\n"));
    assert_eq!(page.source(), MARKDOWN);
    assert_eq!(page.title(), "Two");
    assert_eq!(page.draft(), "\nalpha kept\n\n");
    assert_eq!(page.status(), NOT_RUN);
    let _ = page.render();
    page.commit();
    assert!(page.source().contains("# Two\n\nalpha kept\n\n# Three"));
}

#[test]
fn a_refused_reload_keeps_the_document_and_what_is_known_of_the_disk() {
    let mut page = Page::on(SECTIONS, "Two");
    let stamp = page.run(|s| s.session.peek().disk_stamp());
    page.run(|mut s| {
        let before = Before::editing(&s.session);
        let other = MARKDOWN.replace("tail", "from disk");
        let profile = FileTextProfile::detect(&other, false);
        assert!(
            s.session
                .write()
                .reload_from_disk(other, profile, omriss_ui::ContentStamp::of(b"read"))
                .is_ok()
        );
        sync(&s.session, &mut s.draft, s.status, before);
    });
    let _ = page.render();
    page.answer(&one_write(), changed("\nalpha kept\n\n"));
    assert_eq!(page.source(), MARKDOWN);
    assert_eq!(page.run(|s| s.session.peek().disk_stamp()), stamp);
    assert!(!page.run(|s| s.session.peek().is_dirty()), "as before");
    assert_eq!(page.title(), "Two");
    assert_eq!(page.status(), NOT_RUN);
}

#[test]
fn a_refused_new_document_brings_the_old_one_back() {
    let mut page = Page::on(SECTIONS, "Two");
    page.run(|mut s| {
        let before = Before::replacing(&s.session);
        s.session.set(omriss_ui::EditorSession::new_document());
        sync(&s.session, &mut s.draft, s.status, before);
    });
    let _ = page.render();
    page.answer(&one_write(), changed("\nalpha kept\n\n"));
    assert_eq!(page.source(), MARKDOWN);
    assert_eq!(page.draft(), "\nalpha kept\n\n");
    assert_eq!(page.status(), NOT_RUN);
}

// ── Writes that follow one another ─────────────────────────────────────────

/// Two undos before the page answers: both are taken back, once the last has answered.
#[test]
fn two_refused_actions_are_taken_back_together() {
    let mut page = Page::on(SECTIONS, "Two");
    for text in ["one\n\n", "two\n\n"] {
        page.type_text(text);
        page.commit();
    }
    let with_two = page.source();
    page.history(HistoryKey::Undo);
    page.history(HistoryKey::Undo);
    let sent = take();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].write().from, sent[0].write().to);

    page.answer(&sent[0], changed("\ntwo!\n\n"));
    assert_eq!(page.source(), MARKDOWN, "waiting for the second answer");
    page.answer(&sent[1], changed("\ntwo!!\n\n"));
    assert_eq!(page.source(), with_two);
    assert_eq!(page.draft(), "\ntwo!!\n\n", "the latest the field held");
    assert_eq!(page.status(), NOT_RUN);
}

/// A move, then an undo, before the page answers: the move stands, the undo does not.
#[test]
fn a_refused_move_and_undo_keep_the_move_only() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text("one\n\n");
    page.commit();
    page.go("Three");
    page.history(HistoryKey::Undo);
    let sent = take();
    assert_eq!(sent.len(), 2);
    page.answer(&sent[0], changed("\none more\n\n"));
    page.answer(&sent[1], changed("\none more\n\n"));
    assert!(page.source().contains("# Two\n\none more\n\n# Three"));
    assert_eq!(page.title(), "Three");
    assert_eq!(page.status(), NOT_RUN);
}

/// A move (a Document Map press writes the section it is already on), then a structural
/// edit made from a dialog, before the page answers: the edit is taken back, and the view is
/// where the move went, not where the edit that did not happen would have gone.
#[test]
fn a_refused_edit_after_a_pending_move_leaves_the_view_where_the_move_went() {
    let mut page = Page::on(SECTIONS, "Two");
    page.go("Two"); // the same section again
    page.run(|mut s| {
        let before = Before::editing(&s.session);
        assert!(s.session.write().add_after_focused("New").is_ok());
        // The view goes to the new section, as the title dialog's handler does.
        let next = s.session.peek().sibling_info().next_sibling;
        assert!(s.session.write().focus(next.unwrap()).is_ok());
        sync(&s.session, &mut s.draft, s.status, before);
    });
    let _ = page.render();
    let sent = take();
    assert_eq!(sent.len(), 2);
    page.answer(&sent[0], changed("\nalpha kept\n\n"));
    page.answer(&sent[1], changed("\nalpha kept\n\n"));
    assert!(page.source().contains("# Two\n\nalpha kept\n\n# Three"));
    assert!(!page.source().contains("# New"));
    assert_eq!(page.title(), "Two");
    assert_eq!(page.status(), NOT_RUN);
}

// ── The Document Map's row menu (RFC-090 §13.7) ────────────────────────────────

use crate::document_map_pane::row_menu::run_on_node;

/// A row menu's structural edit, done while the page holds typing omriss has not received, is
/// taken back exactly: it is an edit of the structure (`Before::editing`), not a move. Swapped with
/// `moving`, the typing would be committed to the section it was made in and the edit would stand.
#[test]
fn a_row_menu_edit_that_is_done_is_taken_back_when_typing_was_late() {
    let mut page = Page::on(SECTIONS, "Two");
    let three = page.node("Three");
    page.run(|s| {
        run_on_node(s.session, s.draft, s.status, three, |session| {
            session.move_focused_up()
        })
    });
    let _ = page.render();
    let moved = page.source();
    assert_ne!(moved, MARKDOWN, "the move was done");
    let sent = take();
    assert!(!sent.is_empty(), "the field was written to");
    for write in &sent {
        page.answer(write, changed("\nalpha late\n\n"));
    }
    assert_eq!(page.source(), MARKDOWN, "the move is taken back exactly");
    assert_eq!(page.status(), NOT_RUN);
    assert!(
        page.draft().contains("alpha late"),
        "and the typing stays in the field"
    );
}

/// A row menu's action that is refused is a move to the section pointed at: the typing is committed
/// to the section it was made in, as any move does, and the new section is shown.
#[test]
fn a_row_menu_edit_that_is_refused_is_a_move_and_the_late_typing_is_committed_where_it_was_made() {
    let mut page = Page::on(SECTIONS, "Two");
    let one = page.node("One");
    page.run(|s| {
        // The first section cannot go further up.
        run_on_node(s.session, s.draft, s.status, one, |session| {
            session.move_focused_up()
        })
    });
    let _ = page.render();
    assert_eq!(page.source(), MARKDOWN, "a refusal changes nothing");
    let sent = take();
    assert!(!sent.is_empty(), "the field was written to");
    for write in &sent {
        page.answer(write, changed("\nalpha late\n\n"));
    }
    assert!(
        page.source().contains("alpha late"),
        "the late typing was committed: {:?}",
        page.source()
    );
    assert_eq!(page.title(), "One", "and the view is where the move went");
}

/// Applied writes are done with: a later refusal does not reach back past them.
#[test]
fn an_applied_write_is_not_taken_back_by_a_later_refusal() {
    let mut page = Page::on(SECTIONS, "Two");
    page.type_text("one\n\n");
    page.commit();
    page.history(HistoryKey::Undo);
    page.go("Three");
    let sent = take();
    let after_undo = page.source();
    page.answer(&sent[0], Answer::Applied);
    page.answer(&sent[1], changed("\nalpha late\n\n"));
    assert_ne!(page.source(), after_undo);
    assert!(page.source().contains("# Two\n\nalpha late\n\n# Three"));
    assert_eq!(page.title(), "Three");
}

#[test]
fn a_field_that_is_not_in_the_page_yet_is_written_again() {
    let mut page = Page::on(SECTIONS, "Two");
    page.go("Three");
    page.answer(&one_write(), Answer::Absent);
    let again = one_write();
    assert_eq!(again.write().text, page.draft());
    page.answer(&again, Answer::Applied);
    assert!(take().is_empty());
}

/// A write that changed nothing in the page leaves the field's inputs the draft's: they
/// are not taken for late typing from then on.
#[test]
fn a_write_the_page_never_took_does_not_deafen_the_field() {
    for answer in [Answer::Failed, Answer::Absent] {
        let mut page = Page::on(SECTIONS, "Two");
        page.go("Three");
        let mut write = one_write();
        for _ in 0..3 {
            if answer == Answer::Absent {
                page.answer(&write, Answer::Absent);
                write = one_write();
            }
        }
        page.answer(&write, answer.clone());
        let has = if answer == Answer::Absent {
            0
        } else {
            write.write().from
        };
        let field = write.write().field;
        page.run(|_| assert!(report_arrived(Some((field, has))), "{answer:?}"));
    }
}

#[test]
fn opening_from_the_overview_sends_nothing() {
    let mut page = Page::on(SECTIONS, "Two");
    assert!(page.run(|mut s| open_overview(&mut s.session, &mut s.draft, &mut s.status)));
    let _ = page.render();
    let _ = take();
    let id = page.node("Three");
    assert!(page.run(|mut s| open_node(&mut s.session, &mut s.draft, &mut s.status, id)));
    assert!(take().is_empty(), "the field is made with the draft");
}

// ── What the page is given ─────────────────────────────────────────────────

/// The delay is for the build that proves §8.1.4, and for no other.
#[test]
fn the_write_script_is_not_delayed() {
    assert_eq!(crate::field::WRITE_DELAY_MS, 0);
}

/// The compare stands in front of the write, in one script with nothing awaited between
/// them: no key can come between the two.
#[test]
fn the_write_script_compares_before_it_writes_without_waiting() {
    let script = crate::field::WRITE_SCRIPT;
    let compare = script
        .find("generation !== from || omrissDigest(held)")
        .expect("the compare");
    let held = script.find("const held = field.value").expect("the read");
    let write = script.find("field.value = text").expect("the write");
    assert!(held < compare && compare < write);
    assert!(!script[held..write].contains("await"));
    assert!(script[compare..write].contains("return answer('changed', held);"));
    // A field that is leaving takes no key after the compare; one that stays after a
    // refusal takes them again.
    assert!(script[held..write].contains("if (seal) field.readOnly = true;"));
    assert!(crate::field::SETTLE_SCRIPT.contains("field.readOnly = false;"));
    // One field, by its identity (§8.1.3).
    for script in [script, crate::field::SETTLE_SCRIPT] {
        assert!(script.contains("getAttribute('data-draft-field') === String(id)"));
        assert!(!script.contains("data-draft-area"));
    }
}

/// A script that has ended can be collected, with its channel and the unread answer: every
/// way out of a script that answers goes through `answer`, which waits for the word that
/// omriss has it, and the word is sent. (Without it, writes the page made were taken for
/// failed, and typing after them never reached the draft; a read-back that had succeeded
/// told the user their typing had not arrived.) The proof in the running application is the
/// `--answers-collected` build of `scripts/gui/build-lost-events.sh`.
#[test]
fn a_script_stays_until_its_answer_is_read() {
    const ANSWER: &str = include_str!("../answer.js");
    // Each script that answers, and the number of ways out of it.
    for (script, exits) in [
        (crate::field::WRITE_SCRIPT, 3),
        (crate::field::SETTLE_SCRIPT, 2),
        (crate::input_ledger::READ_SCRIPT, 3),
        (crate::input_ledger::DEADLINE_SCRIPT, 1),
    ] {
        assert!(script.contains(ANSWER));
        let body = &script[script.find(ANSWER).unwrap() + ANSWER.len()..];
        assert!(!body.contains("dioxus.send("), "send through answer()");
        assert_eq!(body.matches("return answer(").count(), exits, "{body}");
        // No other way out: no other `return`, and the last thing said is an answer.
        assert_eq!(body.matches("return").count(), exits, "{body}");
        let last = body
            .lines()
            .rev()
            .map(str::trim)
            .find(|l| !l.is_empty() && *l != "}")
            .unwrap();
        assert!(last.starts_with("return answer("), "{body}");
    }
    // A checkout on Windows has CRLF line endings, and `include_str!` keeps them.
    let lf = |source: &str| source.replace("\r\n", "\n");
    assert!(lf(ANSWER).contains("dioxus.send(message);\n  return dioxus.recv();"));
    // The word is sent by the one guard's `Drop`, so every end of the wait sends it (RFC-090 §10).
    let field = lf(&crate::source_scan::source_of(include_str!(
        "../../field.rs"
    )));
    assert!(field.contains("let mut waiting = Waiting(eval);\n    waiting.0.recv::<T>().await"));
    assert!(field.contains(
        "impl Drop for Waiting {\n    fn drop(&mut self) {\n        let _ = self.0.send(true);"
    ));
}

/// Files that tell the application something that is not the answer to a field, each with its reason. The
/// guard below is about a field's answers (RFC-090); these are other channels, one script each.
const NOT_A_FIELDS_ANSWER: &[(&str, &str)] = &[
    (
        "document_colors.rs",
        "the page tells the application which palette the computer asks for (RFC-080 §11.1.4): one watch, started with the window",
    ),
    (
        "document_narrow.rs",
        "the page tells the application whether the window is narrower than 44.25 rem (RFC-080 §15.1 item 3): one watch, started with the window",
    ),
    (
        "outside_press.rs",
        "the page tells the application that the pointer was pressed outside the Document Map's panel (RFC-080 §15.1 item 3): one watch, started with the Map",
    ),
    (
        "drag_window.rs",
        "the page tells the application that a drag in the Document Map is over without a drop (RFC-092 §11 D2, D3): one watch, started with the Map",
    ),
];

/// One mechanism: no script written in the UI layer's sources sends for itself, and no
/// answer is received but in `answer_of`, so a new script cannot answer another way.
#[test]
fn every_answer_is_sent_and_read_one_way() {
    let mut received = Vec::new();
    let files = crate::source_scan::ui_layer_files();
    assert!(files.len() > 30, "scan looks wrong: {} files", files.len());
    for path in files {
        if NOT_A_FIELDS_ANSWER
            .iter()
            .any(|(name, _)| path.ends_with(name))
        {
            continue;
        }
        let text = crate::source_scan::read_source(&path);
        for (line, code) in crate::source_scan::production_code(&text) {
            let at = format!("{}:{line}", path.display());
            assert!(
                !code.contains("dioxus.send("),
                "{at}: send through answer()"
            );
            let rust = code.replace("dioxus.recv(", "");
            if [".recv(", ".recv::<", ".join::<"]
                .iter()
                .any(|call| rust.contains(call))
            {
                received.push(at);
            }
        }
    }
    assert_eq!(received.len(), 1, "only in answer_of: {received:?}");
    assert!(received[0].contains("field.rs:"), "{received:?}");
}

#[test]
fn the_pages_answers_are_read() {
    let read = |kind: &str, held: &str| Answer::from_page((kind.into(), held.into()));
    assert_eq!(read("applied", ""), Answer::Applied);
    assert_eq!(read("changed", "x"), changed("x"));
    assert_eq!(read("absent", ""), Answer::Absent);
}

/// A one-line field holds no line breaks: what it is compared with has none either.
#[test]
fn each_kind_of_field_is_compared_with_what_it_would_hold() {
    let mut page = Page::on(JSON, "name");
    page.type_text("a\r\nb\rc");
    page.go("other");
    let write = one_write();
    assert_eq!(write.write().area, digest_of("a\nb\nc").wire());
    assert_eq!(write.write().line, digest_of("abc").wire());
}

mod apart;
