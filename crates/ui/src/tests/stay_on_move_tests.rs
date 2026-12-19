//! RFC-090 §17.1: after a move, the view is on the section that was moved. A section's id is its
//! ordinal path, so the id from before the move names another section after it, or none.

use crate::{EditorSession, ViewMode};
use omriss_core::{EditResult, StructuralEditError};

const DOC: &str = "# Alpha\n\na\n\n# Beta\n\nb\n\n## Inner\n\ni\n\n# Gamma\n\ng\n\n## Deep\n\nd\n";

type Move = fn(&mut EditorSession) -> Result<EditResult, StructuralEditError>;

fn on(session: &mut EditorSession, source: &str, title: &str) {
    let start = source.find(&format!("# {title}\n")).expect("a heading");
    // A deeper heading's first byte is the first of its marks.
    let start = source[..start].trim_end_matches('#').len();
    let id = session.node_starting_at(start).expect("a section");
    session.focus(id).unwrap();
}

fn shown(session: &EditorSession) -> Option<String> {
    session.current_snapshot().map(|s| s.title)
}

#[test]
fn each_of_the_four_moves_keeps_the_moved_section_on_screen() {
    let moves: [(&str, &str, Move); 6] = [
        ("up", "Beta", |s| s.move_focused_up()),
        ("down", "Beta", |s| s.move_focused_down()),
        ("inside", "Beta", |s| s.demote_focused()),
        ("out", "Inner", |s| s.promote_focused()),
        // Its old id names no section at all afterwards.
        ("down, last", "Beta", |s| s.move_focused_down()),
        ("out, last", "Deep", |s| s.promote_focused()),
    ];
    for (name, title, run) in moves {
        let mut session = EditorSession::open(DOC.into(), None).unwrap();
        on(&mut session, DOC, title);
        run(&mut session).expect(name);
        assert_eq!(shown(&session).as_deref(), Some(title), "{name}");
    }
}

#[test]
fn back_still_goes_to_the_section_opened_before() {
    let mut session = EditorSession::open(DOC.into(), None).unwrap();
    on(&mut session, DOC, "Gamma");
    on(&mut session, DOC, "Alpha");
    session.move_focused_down().unwrap();
    assert_eq!(shown(&session).as_deref(), Some("Alpha"));
    // The move itself adds nothing to the history.
    session.back();
    assert_eq!(shown(&session).as_deref(), Some("Gamma"));
    session.forward();
    assert_eq!(shown(&session).as_deref(), Some("Alpha"));
}

#[test]
fn a_refused_move_leaves_the_view_alone() {
    let mut session = EditorSession::open(DOC.into(), None).unwrap();
    on(&mut session, DOC, "Alpha");
    let before = session.view_mode();
    assert!(session.move_focused_up().is_err());
    assert_eq!(session.view_mode(), before);
    assert_ne!(before, ViewMode::Outline);
}

/// In the plain file text the section underneath is the one to come back to.
#[test]
fn a_move_under_the_plain_file_text_is_followed_too() {
    let mut session = EditorSession::open(DOC.into(), None).unwrap();
    on(&mut session, DOC, "Beta");
    session.show_raw();
    session.move_focused_up().unwrap();
    assert_eq!(session.view_mode(), ViewMode::RawSource);
    session.leave_raw();
    assert_eq!(shown(&session).as_deref(), Some("Beta"));
}

// RFC-090 §18: Undo and Redo of a move are moves too, and follow the one rule: a view on the section stays
// on it. Before this, Undo after "Move up" on Beta showed Alpha, whose id Beta's old id had become.

const MOVES: [(&str, &str, Move); 6] = [
    ("up", "Beta", |s| s.move_focused_up()),
    ("down", "Beta", |s| s.move_focused_down()),
    ("inside", "Beta", |s| s.demote_focused()),
    ("out", "Inner", |s| s.promote_focused()),
    ("down, last", "Beta", |s| s.move_focused_down()),
    ("out, last", "Deep", |s| s.promote_focused()),
];

#[test]
fn each_of_the_four_moves_undone_and_redone_keeps_the_moved_section_on_screen() {
    for (name, title, run) in MOVES {
        let mut session = EditorSession::open(DOC.into(), None).unwrap();
        on(&mut session, DOC, title);
        run(&mut session).expect(name);
        session.undo().expect(name);
        assert_eq!(session.source(), DOC, "{name}: undone to the text it was");
        assert_eq!(
            shown(&session).as_deref(),
            Some(title),
            "{name}: after Undo"
        );
        session.redo().expect(name);
        assert_ne!(session.source(), DOC, "{name}: redone");
        assert_eq!(
            shown(&session).as_deref(),
            Some(title),
            "{name}: after Redo"
        );
        // And again, down the stack and up: the rule does not wear off.
        session.undo().expect(name);
        assert_eq!(
            shown(&session).as_deref(),
            Some(title),
            "{name}: Undo twice"
        );
    }
}

#[test]
fn undo_after_a_move_up_shows_the_moved_section_not_its_neighbor() {
    let mut session = EditorSession::open(DOC.into(), None).unwrap();
    on(&mut session, DOC, "Beta");
    session.move_focused_up().unwrap();
    session.undo().unwrap();
    assert_eq!(shown(&session).as_deref(), Some("Beta"));
}

/// The plain file text underneath: the section to come back to is the moved one.
#[test]
fn undo_and_redo_under_the_plain_file_text_are_followed_too() {
    let mut session = EditorSession::open(DOC.into(), None).unwrap();
    on(&mut session, DOC, "Beta");
    session.move_focused_up().unwrap();
    session.show_raw();
    session.undo().unwrap();
    assert_eq!(session.view_mode(), ViewMode::RawSource);
    session.leave_raw();
    assert_eq!(shown(&session).as_deref(), Some("Beta"));
    session.show_raw();
    session.redo().unwrap();
    session.leave_raw();
    assert_eq!(shown(&session).as_deref(), Some("Beta"));
}

/// A view on another section is not taken to the moved one: the rule is "stays on it", not "goes to it". The
/// section is one whose id **does** change (RFC-090 §19): Alpha is the first before the move, the second after.
#[test]
fn undo_of_a_move_does_not_take_a_view_on_another_section_to_it() {
    let mut session = EditorSession::open(DOC.into(), None).unwrap();
    on(&mut session, DOC, "Beta");
    session.move_focused_up().unwrap(); // Beta, Alpha, Gamma
    let after_move = session.source().to_string();
    on(&mut session, &after_move, "Alpha");
    session.undo().unwrap(); // Alpha, Beta, Gamma: Alpha's id is what Beta's was
    assert_eq!(shown(&session).as_deref(), Some("Alpha"));
    assert_ne!(shown(&session).as_deref(), Some("Beta"));
}
