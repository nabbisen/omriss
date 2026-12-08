//! RFC-078 §8.3, §9.3, RFC-090 §14.4: the open row menu's level changes and moves are the whole
//! operation, run on the document as it is, once per revision; a node that is gone has none.

use omriss_core::{Capability, CapabilityReason, DocumentFormat};

use crate::{EditorSession, node_id_from_raw};

/// The YAML case of RFC-078 §7.1: the row's capability says yes (only the edited text can tell), the
/// operation says no.
const YAML: &str = "# A\n\n---\nnote\n\nTitle\n===\n";

fn id_of(session: &EditorSession, title: &str) -> u64 {
    fn find(node: &crate::DocumentMapNode, title: &str) -> Option<u64> {
        if node.title == title {
            return Some(node.id);
        }
        node.children.iter().find_map(|c| find(c, title))
    }
    find(&session.document_map_nodes(), title).unwrap()
}

#[test]
fn the_rows_say_yes_and_the_open_menu_says_what_the_operation_says() {
    let session = EditorSession::open(YAML.to_string(), None).unwrap();
    let id = id_of(&session, "Title");
    let row = session
        .document_map_nodes()
        .children
        .iter()
        .find(|c| c.id == id)
        .unwrap()
        .capabilities
        .clone();
    assert_eq!(
        row.can_move_inside_previous,
        Capability::Allowed,
        "the cheap half cannot tell"
    );
    let exact = session.menu_capabilities(id).unwrap();
    assert_eq!(
        exact.can_move_inside_previous,
        Capability::Disabled {
            reason: CapabilityReason::ReadsDifferently
        }
    );
    // Every other capability is the row's own.
    assert_eq!(exact.can_rename, row.can_rename);
    assert_eq!(exact.can_move_up, row.can_move_up);
    // And the operation does say no (the menu is not telling a different story).
    let mut session = session;
    session.focus(node_id_from_raw(id)).unwrap();
    assert!(session.demote_focused().is_err());
}

#[test]
fn the_operation_is_run_once_per_revision_and_node_not_on_every_render() {
    let mut session = EditorSession::open("# A\n\n## B\n\n## C\n".to_string(), None).unwrap();
    let b = id_of(&session, "B");
    let c = id_of(&session, "C");
    for _ in 0..5 {
        session.menu_capabilities(b).unwrap();
    }
    assert_eq!(session.exact_runs(), 1, "five renders of one open menu");
    session.menu_capabilities(c).unwrap();
    assert_eq!(session.exact_runs(), 2, "another node is another menu");
    // The document moves on: the answer is made again, from the document as it is.
    session.focus(node_id_from_raw(b)).unwrap();
    session.rename_focused("B2").unwrap();
    let c = id_of(&session, "C");
    session.menu_capabilities(c).unwrap();
    session.menu_capabilities(c).unwrap();
    assert_eq!(session.exact_runs(), 3);
}

#[test]
fn only_a_node_that_is_there_has_a_menu() {
    let session = EditorSession::open("# A\n\n## B\n".to_string(), None).unwrap();
    assert!(
        session.menu_capabilities(9999).is_none(),
        "a node that is gone"
    );
    let root = session.document_map_nodes().id;
    assert!(
        session.menu_capabilities(root).is_none(),
        "the root has none"
    );
    // Another format's menu is its structure's own: a Markdown parse of the same text has a node `B`,
    // which a plain file's structure does not.
    let text = "# A\n\n## B\n";
    let markdown = EditorSession::open(text.to_string(), None).unwrap();
    let b = id_of(&markdown, "B");
    assert!(markdown.menu_capabilities(b).is_some());
    let plain = EditorSession::open_detected(
        text.to_string(),
        None,
        crate::FileTextProfile::default(),
        DocumentFormat::PlainText,
    )
    .unwrap();
    assert!(plain.menu_capabilities(b).is_none());
}

#[test]
fn another_formats_menu_is_the_rows_own() {
    let json = EditorSession::open_detected(
        "{\"a\": 1, \"b\": 2}\n".to_string(),
        None,
        crate::FileTextProfile::default(),
        DocumentFormat::Json,
    )
    .unwrap();
    let row = json.document_map_nodes().children[1].clone();
    assert_eq!(json.menu_capabilities(row.id), Some(row.capabilities));
    assert_eq!(json.exact_runs(), 0);
}
