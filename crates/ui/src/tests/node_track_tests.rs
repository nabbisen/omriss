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

fn open_as(source: &str, format: DocumentFormat) -> EditorSession {
    EditorSession::open_detected(
        source.to_string(),
        None,
        crate::FileTextProfile::default(),
        format,
    )
    .unwrap()
}

#[test]
fn an_id_that_was_not_a_node_is_not_found_and_the_whole_document_keeps_its_own() {
    for format in [
        DocumentFormat::Markdown,
        DocumentFormat::PlainText,
        DocumentFormat::Json,
    ] {
        let source = if format == DocumentFormat::Json {
            "{\"a\": 1}\n"
        } else {
            DOC
        };
        let session = open_as(source, format);
        let gone = node_id_from_raw(0xdead_beef);
        assert_eq!(
            session.tracked_node(session.track_node(gone), gone),
            None,
            "{format:?}"
        );
        let root = node_id_from_raw(session.document_map_nodes().id);
        assert_eq!(
            session.tracked_node(session.track_node(root), root),
            Some(root),
            "{format:?}"
        );
    }
}

// ── §15.4: JSON values are tracked too ──────────────────────────────────────

/// The title of the Map's node for a path of titles, from the root.
fn node_at(session: &EditorSession, path: &[&str]) -> omriss_core::NodeId {
    let mut node = session.document_map_nodes();
    for title in path {
        node = node
            .children
            .iter()
            .find(|c| c.title == *title)
            .unwrap_or_else(|| panic!("no {title}"))
            .clone();
    }
    node_id_from_raw(node.id)
}

fn commit_value(session: &mut EditorSession, path: &[&str], text: &str) {
    let id = node_at(session, path);
    session.focus(id).unwrap();
    session.commit_structured_draft(text).unwrap();
}

#[test]
fn a_json_value_is_found_after_its_own_edit_and_after_an_edit_before_it() {
    for source in [
        "{\"a\": 1, \"b\": [10, 20], \"c\": {\"d\": true}}\n",
        "{\"a\":1,\"b\":[10,20],\"c\":{\"d\":true}}",
    ] {
        let mut session = open_as(source, DocumentFormat::Json);
        for path in [&["a"][..], &["b"], &["b", "2"], &["c"], &["c", "d"]] {
            let id = node_at(&session, path);
            let track = session.track_node(id);
            // An edit before every node but `a`, which is the edited one itself.
            commit_value(&mut session, &["a"], "123456");
            assert_eq!(
                session.tracked_node(track, id),
                Some(id),
                "{path:?} in {source:?}"
            );
            commit_value(&mut session, &["a"], "1");
        }
    }
}

/// A group's text, edited, can put another member before: the id of a later value then names another,
/// and the track does not follow it to the wrong one.
#[test]
fn a_json_value_that_cannot_be_followed_is_not_found() {
    let mut session = open_as("{\"a\": [1], \"b\": 2}\n", DocumentFormat::Json);
    let inner = node_at(&session, &["a", "1"]);
    let after = node_at(&session, &["b"]);
    let (inner_track, after_track) = (session.track_node(inner), session.track_node(after));
    commit_value(&mut session, &["a"], "[7, 8, 9]");
    assert_eq!(
        session.tracked_node(inner_track, inner),
        None,
        "its text was replaced"
    );
    assert_eq!(session.tracked_node(after_track, after), Some(after));
}

/// RFC-090 §16.3: an element put in at a value's start moves the value; it does not become it.
#[test]
fn a_json_element_inserted_before_another_does_not_take_its_place() {
    for (source, draft) in [
        ("[1, 2]\n", "[0, 1, 2]\n"),
        ("{\"a\": [1, 2]}\n", "{\"a\": [0, 1, 2]}\n"),
        ("[1,2]", "[0,1,2]"),
    ] {
        let mut session = open_as(source, DocumentFormat::Json);
        let path: &[&str] = if source.starts_with('{') {
            &["a", "1"]
        } else {
            &["1"]
        };
        let second: &[&str] = if source.starts_with('{') {
            &["a", "2"]
        } else {
            &["2"]
        };
        let one = node_at(&session, path);
        let track = session.track_node(one);
        session.show_raw();
        session.commit_raw_draft(draft).unwrap();
        assert_eq!(
            session.tracked_node(track, one),
            Some(node_at(&session, second)),
            "{source:?}"
        );
    }
}

/// A value taken out is not found in the one that moves up into its place.
#[test]
fn a_removed_json_element_is_not_found_in_the_next_one() {
    let mut session = open_as("[1, 2]\n", DocumentFormat::Json);
    let one = node_at(&session, &["1"]);
    let track = session.track_node(one);
    session.show_raw();
    session.commit_raw_draft("[2]\n").unwrap();
    assert_eq!(session.tracked_node(track, one), None);
}
