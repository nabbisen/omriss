//! RFC-090 §8.1.2: an action that typing overtook is taken back exactly — the text, the
//! place, whether the document is saved, and what is known of the file on disk.

use std::path::PathBuf;

use omriss_core::{HeadingLevel, MoveTarget, NodeId};

use crate::editor::view_state::ViewMode;
use crate::{ContentStamp, EditorSession, FileTextProfile, HistoryStep};

const DOC: &str = "# One\n\nalpha\n\n## Inner\n\ndeep\n\n# Two\n\nbeta\n\n# Three\n\ngamma\n";

fn id_of(s: &EditorSession, title: &str) -> NodeId {
    fn find(node: &crate::interface::document_map::DocumentMapNode, title: &str) -> Option<NodeId> {
        if node.title == title {
            return Some(crate::interface::document_map::node_id_from_raw(node.id));
        }
        node.children.iter().find_map(|c| find(c, title))
    }
    find(&s.document_map_nodes(), title).unwrap_or_else(|| panic!("no section {title:?}"))
}

/// A saved file with the section `title` open.
fn on(title: &str) -> EditorSession {
    let mut s = EditorSession::open(DOC.to_string(), Some(PathBuf::from("a.md"))).unwrap();
    s.set_disk_stamp(Some(ContentStamp::of(DOC.as_bytes())));
    let id = id_of(&s, title);
    s.focus(id).unwrap();
    s
}

/// What the user can see of a session.
#[derive(Debug, PartialEq)]
struct Seen {
    source: String,
    view: ViewMode,
    title: Option<String>,
    dirty: bool,
    back: bool,
    forward: bool,
    raw: (bool, bool),
    stamp: Option<ContentStamp>,
}

fn seen(s: &EditorSession) -> Seen {
    Seen {
        source: s.source().to_string(),
        view: s.view_mode(),
        title: s.current_snapshot().map(|snap| snap.title),
        dirty: s.is_dirty(),
        back: s.can_go_back(),
        forward: s.can_go_forward(),
        raw: (s.is_raw(), s.raw_editing()),
        stamp: s.disk_stamp(),
    }
}

type Op = fn(&mut EditorSession);

/// The operation was not refused.
fn ok<T: std::fmt::Debug, E: std::fmt::Debug>(result: Result<T, E>) {
    result.unwrap();
}

#[test]
fn every_structural_edit_is_taken_back_exactly() {
    let ops: [(&str, &str, Op); 11] = [
        ("promote", "Inner", |s| ok(s.promote_focused())),
        ("demote", "Two", |s| ok(s.demote_focused())),
        ("move up", "Two", |s| ok(s.move_focused_up())),
        ("move down", "Two", |s| ok(s.move_focused_down())),
        ("move to", "Three", |s| {
            let one = id_of(s, "One");
            ok(s.move_focused(MoveTarget::Before(one)));
        }),
        ("add inside", "Two", |s| {
            ok(s.append_child_to_focused("New", HeadingLevel::H2));
        }),
        ("add after", "Two", |s| ok(s.add_after_focused("New"))),
        ("add at the top level", "Two", |s| {
            ok(s.add_top_level_section("New"));
        }),
        ("rename", "Two", |s| ok(s.rename_focused("Second"))),
        ("delete", "Two", |s| ok(s.delete_focused())),
        ("merge up", "Three", |s| ok(s.merge_focused_up())),
    ];
    for (name, title, op) in ops {
        let mut s = on(title);
        let before = seen(&s);
        let checkpoint = s.checkpoint();
        op(&mut s);
        assert_ne!(s.source(), before.source, "{name}: it changes the text");
        assert!(checkpoint.document_changed(&s), "{name}");
        assert!(s.revert(&checkpoint, Some(HistoryStep::Undo)), "{name}");
        assert_eq!(seen(&s), before, "{name}");
    }
}

#[test]
fn an_undo_and_a_redo_are_taken_back_exactly() {
    let mut s = on("Two");
    let snapshot = s.current_snapshot().unwrap();
    s.commit_focused_body(&snapshot, "\nchanged\n\n".to_string())
        .unwrap();

    let edited = seen(&s);
    let checkpoint = s.checkpoint();
    s.undo().unwrap();
    assert!(s.revert(&checkpoint, Some(HistoryStep::Redo)));
    assert_eq!(seen(&s), edited);

    s.undo().unwrap();
    let undone = seen(&s);
    let checkpoint = s.checkpoint();
    s.redo().unwrap();
    assert!(s.revert(&checkpoint, Some(HistoryStep::Undo)));
    assert_eq!(seen(&s), undone);
}

/// A reload also marks the document saved and records the file: both go back, so that a
/// later save compares the file with what the text was made from.
#[test]
fn a_reload_is_taken_back_with_what_it_recorded() {
    const NEW: &str = "# One\n\nfrom another program\n";
    let mut s = on("Two");
    let snapshot = s.current_snapshot().unwrap();
    s.commit_focused_body(&snapshot, "\nunsaved\n\n".to_string())
        .unwrap();
    let before = seen(&s);
    assert!(before.dirty);

    let checkpoint = s.checkpoint();
    s.reload_from_disk(
        NEW.to_string(),
        FileTextProfile::detect(NEW, false),
        ContentStamp::of(NEW.as_bytes()),
    )
    .unwrap();
    assert!(s.revert(&checkpoint, Some(HistoryStep::Undo)));
    assert_eq!(seen(&s), before);
}

/// A reload of the same text records the file and makes no history step.
#[test]
fn a_reload_that_changed_no_text_takes_no_history_step_back() {
    let mut s = on("Two");
    let snapshot = s.current_snapshot().unwrap();
    s.commit_focused_body(&snapshot, "\nchanged\n\n".to_string())
        .unwrap();
    let before = seen(&s);
    let checkpoint = s.checkpoint();
    let same = s.source().to_string();
    s.reload_from_disk(
        same.clone(),
        FileTextProfile::detect(&same, false),
        ContentStamp::of(same.as_bytes()),
    )
    .unwrap();
    assert!(!checkpoint.document_changed(&s));
    assert!(s.revert(&checkpoint, None));
    assert_eq!(seen(&s), before, "the earlier edit is still there");
}

/// What was saved after the action is what the disk holds: that record is kept.
#[test]
fn a_save_made_since_is_not_forgotten() {
    let mut s = on("Two");
    let checkpoint = s.checkpoint();
    s.rename_focused("Second").unwrap();
    s.mark_saved(None);
    let stamp = ContentStamp::of(s.source().as_bytes());
    s.set_disk_stamp(Some(stamp));

    assert!(s.revert(&checkpoint, Some(HistoryStep::Undo)));
    assert_eq!(s.source(), DOC);
    assert!(s.is_dirty(), "the disk holds the renamed text");
    assert_eq!(s.disk_stamp(), Some(stamp));
}

#[test]
fn a_step_the_history_refuses_changes_nothing() {
    let mut s = on("Two");
    let checkpoint = s.checkpoint();
    s.show_outline();
    let after = seen(&s);
    assert!(!s.revert(&checkpoint, Some(HistoryStep::Redo)));
    assert_eq!(seen(&s), after);
}

/// A place is the view, its Back and Forward, and whether the file text is being edited.
#[test]
fn returning_to_a_place_brings_its_history_back() {
    let mut s = on("Two");
    let three = id_of(&s, "Three");
    s.focus(three).unwrap();
    s.back();
    let here = s.place();
    let before = seen(&s);
    assert!(before.back || before.forward);

    s.show_raw();
    s.begin_raw_edit();
    let editing = s.place();
    let raw = seen(&s);
    s.return_to(&here);
    assert_eq!(seen(&s), before);
    s.return_to(&editing);
    assert_eq!(seen(&s), raw);
}
