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
