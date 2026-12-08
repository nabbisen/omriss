//! RFC-090 §14.1: a node is found after a commit by where its heading is, not by its id.

use omriss_core::DocumentFormat;

use crate::{EditorSession, node_id_from_raw};

const DOC: &str = "# One\n\nalpha\n\n# Two\n\nbeta\n";

fn id_of(session: &EditorSession, title: &str) -> omriss_core::NodeId {
    session
        .outline_items()
        .into_iter()
        .find(|i| i.title == title)
        .unwrap()
        .id
}

/// Typing a heading before Two renames Two's id; the track still finds Two.
#[test]
fn a_section_is_found_by_its_heading_after_a_heading_is_typed_before_it() {
    let mut session = EditorSession::open(DOC.to_string(), None).unwrap();
    let (one, two) = (id_of(&session, "One"), id_of(&session, "Two"));
    let track = session.track_node(two);
    session.focus(one).unwrap();
    let snapshot = session.current_snapshot().unwrap();
    session
        .commit_focused_body(&snapshot, "\nalpha\n\n# Added\nx\n\n".to_string())
        .unwrap();
    let now = session.tracked_node(track, two).unwrap();
    assert_ne!(now, two, "the id Two had names another section now");
    assert_eq!(id_of(&session, "Two"), now);
    assert_eq!(session.focus(now).unwrap().title, "Two");
}

#[test]
fn a_section_whose_heading_was_replaced_is_not_found() {
    let mut session = EditorSession::open(DOC.to_string(), None).unwrap();
    let (one, two) = (id_of(&session, "One"), id_of(&session, "Two"));
    let track = session.track_node(two);
    session.focus(one).unwrap();
    let snapshot = session.current_snapshot().unwrap();
    session
        .commit_focused_body(&snapshot, "\nalpha\n\n```\n".to_string())
        .unwrap();
    assert_eq!(session.tracked_node(track, two), None);
}

#[test]
fn an_id_that_was_not_a_section_is_not_found_and_the_root_and_other_formats_keep_theirs() {
    let session = EditorSession::open(DOC.to_string(), None).unwrap();
    let gone = node_id_from_raw(0xdead_beef);
    assert_eq!(session.tracked_node(session.track_node(gone), gone), None);
    let root = node_id_from_raw(session.document_map_nodes().id);
    assert_eq!(
        session.tracked_node(session.track_node(root), root),
        Some(root)
    );
    let plain = EditorSession::open_detected(
        DOC.to_string(),
        None,
        crate::FileTextProfile::default(),
        DocumentFormat::PlainText,
    )
    .unwrap();
    let id = node_id_from_raw(7);
    assert_eq!(plain.tracked_node(plain.track_node(id), id), Some(id));
}
