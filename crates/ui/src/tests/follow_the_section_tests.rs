//! RFC-090 §19: **after every operation, the view's section is found again by where its heading starts.**
//! A section's id is its ordinal path, so after a move, a level change, a delete, a split, a merge, or the
//! Undo or Redo of any of them, the id the view held may name another section. Only a section whose
//! heading the change removed loses the view, and it goes to the Outline.

use crate::{EditorSession, ViewMode};
use omriss_core::{EditResult, HeadingLevel, StructuralEditError};

const DOC: &str = "# Alpha\n\na\n\n# Beta\n\nb\n\n## Inner\n\ni\n\n# Gamma\n\ng\n\n## Deep\n\nd\n";
/// A middle section with a child, moved to the last place: the child's old id names nothing afterwards.
const SMALL: &str = "# A\n\na\n\n# B\n\nb\n\n## b1\n\nx\n\n# C\n\nc\n";

type Op = fn(&mut EditorSession) -> Result<EditResult, StructuralEditError>;

fn on(session: &mut EditorSession, title: &str) {
    let source = session.source().to_string();
    let at = source.find(&format!("# {title}\n")).expect("a heading");
    // A deeper heading's first byte is the first of its marks.
    let start = source[..at].trim_end_matches('#').len();
    let id = session.node_starting_at(start).expect("a section");
    session.focus(id).unwrap();
}

fn shown(session: &EditorSession) -> Option<String> {
    session.current_snapshot().map(|s| s.title)
}

fn titles(source: &str) -> Vec<String> {
    source
        .lines()
        .filter(|l| l.starts_with('#'))
        .map(|l| l.trim_start_matches('#').trim().to_string())
        .collect()
}

/// The four moves of RFC-090 §18, and a level change that leaves its place.
const OPS: [(&str, &str, Op); 6] = [
    ("up", "Beta", |s| s.move_focused_up()),
    ("down", "Beta", |s| s.move_focused_down()),
    ("inside", "Beta", |s| s.demote_focused()),
    ("out", "Inner", |s| s.promote_focused()),
    ("down, to the last place", "Beta", |s| s.move_focused_down()),
    ("out, to the end of its parent", "Deep", |s| {
        s.promote_focused()
    }),
];

/// Each operation, then Undo, then Redo, then Undo again, with the view on **every other section**: the
/// neighbour whose id changes, a child that goes with the moved section, and the ones that do not move.
#[test]
fn each_move_undone_and_redone_keeps_a_view_on_any_other_section_where_it_is() {
    for (name, mover, run) in OPS {
        for viewer in titles(DOC).into_iter().filter(|t| t != mover) {
            let mut session = EditorSession::open(DOC.into(), None).unwrap();
            on(&mut session, mover);
            run(&mut session).expect(name);
            on(&mut session, &viewer);
            for (step, text) in [("Undo", true), ("Redo", false), ("Undo again", true)] {
                if text {
                    session.undo().expect(name);
                } else {
                    session.redo().expect(name);
                }
                assert_eq!(
                    shown(&session).as_deref(),
                    Some(viewer.as_str()),
                    "{name} of {mover}, then {step}, with the view on {viewer}"
                );
            }
        }
    }
}

/// The same with the view on the moved section itself, and a child of it (§18 and §19 together).
#[test]
fn the_moved_section_and_its_child_stay_on_screen_through_undo_and_redo() {
    for (name, mover, run) in OPS {
        let mut session = EditorSession::open(DOC.into(), None).unwrap();
        on(&mut session, mover);
        run(&mut session).expect(name);
        session.undo().unwrap();
        assert_eq!(shown(&session).as_deref(), Some(mover), "{name}");
        session.redo().unwrap();
        assert_eq!(shown(&session).as_deref(), Some(mover), "{name}");
    }
}

/// The child of a section that is moved to the last place: its old id names nothing at all afterwards.
#[test]
fn a_child_of_a_section_moved_to_the_last_place_is_still_on_screen_after_undo_and_redo() {
    let mut session = EditorSession::open(SMALL.into(), None).unwrap();
    on(&mut session, "B");
    session.move_focused_down().unwrap(); // A, C, B(b1): b1's old id names nothing
    on(&mut session, "b1");
    session.undo().unwrap();
    assert_eq!(shown(&session).as_deref(), Some("b1"), "after Undo");
    session.redo().unwrap();
    assert_eq!(shown(&session).as_deref(), Some("b1"), "after Redo");
}

/// With the view on a section whose id changes: the neighbour that a move went past.
#[test]
fn the_neighbour_a_move_went_past_keeps_the_view_through_the_move_itself() {
    let mut session = EditorSession::open(DOC.into(), None).unwrap();
    on(&mut session, "Beta");
    session.move_focused_up().unwrap(); // Beta, Alpha, Gamma
    on(&mut session, "Alpha");
    // Another move, of the section the view is NOT on: Gamma up, past Alpha.
    on(&mut session, "Gamma");
    session.move_focused_up().unwrap();
    assert_eq!(shown(&session).as_deref(), Some("Gamma"));
    session.undo().unwrap();
    assert_eq!(shown(&session).as_deref(), Some("Gamma"));
}

/// The Undo of a delete, a split and a merge, with the view on a later section: its id was changed by the
/// change, and the Undo changes it back.
#[test]
fn undo_of_a_delete_a_split_and_a_merge_keeps_a_view_on_a_later_section() {
    let ops: [(&str, &str, Op); 3] = [
        ("delete", "Alpha", |s| s.delete_focused()),
        ("split", "Alpha", |s| {
            s.split_focused(0, "Half", HeadingLevel::H1)
        }),
        ("merge", "Beta", |s| s.merge_focused_up()),
    ];
    for (name, at, run) in ops {
        let mut session = EditorSession::open(DOC.into(), None).unwrap();
        on(&mut session, at);
        run(&mut session).expect(name);
        on(&mut session, "Gamma");
        session.undo().expect(name);
        assert_eq!(shown(&session).as_deref(), Some("Gamma"), "{name}: Undo");
        session.redo().expect(name);
        assert_eq!(shown(&session).as_deref(), Some("Gamma"), "{name}: Redo");
    }
}

/// Only a section whose heading the change removed loses the view, and it goes to the Outline.
#[test]
fn a_view_on_a_section_the_change_removed_goes_to_the_outline() {
    let mut session = EditorSession::open(DOC.into(), None).unwrap();
    on(&mut session, "Alpha");
    session.delete_focused().unwrap();
    assert_eq!(session.view_mode(), ViewMode::Outline);
    // The Undo of the split that added a section removes it: the view on it goes to the Outline.
    let mut session = EditorSession::open(DOC.into(), None).unwrap();
    on(&mut session, "Alpha");
    session.split_focused(0, "Half", HeadingLevel::H1).unwrap();
    on(&mut session, "Half");
    session.undo().unwrap();
    assert_eq!(session.view_mode(), ViewMode::Outline);
}

/// The plain file text underneath keeps the section it will give back, like the view itself.
#[test]
fn under_the_plain_file_text_the_section_to_come_back_to_is_found_too() {
    let mut session = EditorSession::open(DOC.into(), None).unwrap();
    on(&mut session, "Beta");
    session.move_focused_up().unwrap(); // Beta, Alpha, Gamma
    on(&mut session, "Alpha");
    session.show_raw();
    session.undo().unwrap();
    assert_eq!(session.view_mode(), ViewMode::RawSource);
    session.leave_raw();
    assert_eq!(shown(&session).as_deref(), Some("Alpha"));
}
