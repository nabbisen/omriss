//! RFC-044: operation-based undo/redo — byte-exact round trips, redo
//! clearing, empty-history errors, and revision semantics.

use crate::{Document, EditError, ReplaceSectionBody};

fn doc(source: &str) -> Document {
    Document::parse(source.to_string()).expect("parse")
}

fn edit(document: &mut Document, child: usize, new_body: &str) {
    let id = document.outline().root().children[child];
    document
        .replace_section_body(ReplaceSectionBody {
            node_id: id,
            base_revision: document.revision(),
            new_body: new_body.to_string(),
        })
        .unwrap();
}

#[test]
fn undo_restores_pre_edit_source_byte_exactly() {
    let original = "# A\nbody a\n\n# B\nbody b\n";
    let mut document = doc(original);
    edit(&mut document, 0, "changed\n\n");
    assert_ne!(document.source(), original);
    document.undo().unwrap();
    assert_eq!(document.source(), original);
}

#[test]
fn redo_restores_post_edit_source_byte_exactly() {
    let mut document = doc("# A\nbody\n");
    edit(&mut document, 0, "changed\n");
    let edited = document.source().to_string();
    document.undo().unwrap();
    document.redo().unwrap();
    assert_eq!(document.source(), edited);
}

#[test]
fn multiple_edits_unwind_in_reverse_order() {
    let original = "# A\none\n# B\ntwo\n";
    let mut document = doc(original);
    edit(&mut document, 0, "ONE\n");
    edit(&mut document, 1, "TWO\n");
    assert_eq!(document.source(), "# A\nONE\n# B\nTWO\n");
    document.undo().unwrap();
    assert_eq!(document.source(), "# A\nONE\n# B\ntwo\n");
    document.undo().unwrap();
    assert_eq!(document.source(), original);
}

#[test]
fn new_edit_after_undo_clears_redo_stack() {
    let mut document = doc("# A\nbody\n");
    edit(&mut document, 0, "first\n");
    document.undo().unwrap();
    assert!(document.can_redo());
    edit(&mut document, 0, "second\n");
    assert!(!document.can_redo());
    assert_eq!(document.redo().unwrap_err(), EditError::NothingToRedo);
}

#[test]
fn empty_history_returns_errors_not_panics() {
    let mut document = doc("# A\nbody\n");
    assert!(!document.can_undo());
    assert!(!document.can_redo());
    assert_eq!(document.undo().unwrap_err(), EditError::NothingToUndo);
    assert_eq!(document.redo().unwrap_err(), EditError::NothingToRedo);
}

#[test]
fn undo_and_redo_produce_fresh_revisions() {
    let mut document = doc("# A\nbody\n");
    edit(&mut document, 0, "changed\n"); // rev 1
    let undo_result = document.undo().unwrap(); // rev 2
    assert_eq!(undo_result.new_revision, document.revision());
    let redo_result = document.redo().unwrap(); // rev 3
    assert!(redo_result.new_revision > undo_result.new_revision);
}

#[test]
fn undo_across_reindex_keeps_unrelated_sections_intact() {
    let original = "# A\nplain\n\n# B\nuntouched\n";
    let mut document = doc(original);
    // This edit introduces a new heading, changing the outline shape.
    edit(&mut document, 0, "intro\n\n## Inserted\nnew\n\n");
    document.undo().unwrap();
    assert_eq!(document.source(), original);
    let b = document.outline().root().children[1];
    assert_eq!(document.section_body(b).unwrap(), "untouched\n");
}

#[test]
fn history_capacity_drops_oldest_entries() {
    let mut document = doc("# A\n0\n");
    for i in 1..=(crate::DEFAULT_HISTORY_CAPACITY + 10) {
        edit(&mut document, 0, &format!("{i}\n"));
    }
    let mut undone = 0;
    while document.undo().is_ok() {
        undone += 1;
    }
    assert_eq!(undone, crate::DEFAULT_HISTORY_CAPACITY);
}

// RFC-090 §18: a move's history record keeps where the section started before and after, and Undo and
// Redo say both, in the coordinates of the text each leaves.

use crate::MoveTarget;

/// "# A", "# B", "# C"; B moved before A.
fn b_moved_before_a() -> (Document, String, usize, usize) {
    let original = "# A\na\n\n# B\nb\n\n# C\nc\n".to_string();
    let mut document = doc(&original);
    let (a, b) = (
        document.outline().root().children[0],
        document.outline().root().children[1],
    );
    let was = original.find("# B").unwrap();
    let rev = document.revision();
    let moved = document
        .move_section(b, MoveTarget::Before(a), rev)
        .unwrap();
    assert_eq!(moved.section_from, Some(was));
    assert_eq!(moved.section_start, Some(0));
    (document, original, was, 0)
}

#[test]
fn undo_of_a_move_says_where_the_section_is_again_and_where_it_was() {
    let (mut document, original, was, now) = b_moved_before_a();
    let undone = document.undo().unwrap();
    assert_eq!(document.source(), original);
    assert_eq!(
        undone.section_start,
        Some(was),
        "where it starts in the text Undo leaves"
    );
    assert_eq!(
        undone.section_from,
        Some(now),
        "where it started in the text Undo found"
    );
    assert!(document.source()[was..].starts_with("# B"));
}

#[test]
fn redo_of_a_move_says_it_the_other_way() {
    let (mut document, _, was, now) = b_moved_before_a();
    document.undo().unwrap();
    let redone = document.redo().unwrap();
    assert_eq!(redone.section_start, Some(now));
    assert_eq!(redone.section_from, Some(was));
    assert!(document.source()[now..].starts_with("# B"));
}

#[test]
fn undo_and_redo_of_an_edit_that_moved_nothing_say_nothing_of_a_section() {
    let mut document = doc("# A\nbody\n");
    edit(&mut document, 0, "changed\n");
    for result in [document.undo().unwrap(), document.redo().unwrap()] {
        assert_eq!((result.section_start, result.section_from), (None, None));
    }
}

#[test]
fn a_level_change_undone_and_redone_says_its_section() {
    let original = "# A\na\n\n## B\nb\n";
    let mut document = doc(original);
    let b = document.outline().root().children[0];
    let b = document.outline().node(b).unwrap().children[0];
    let rev = document.revision();
    let done = document.promote_section(b, rev).unwrap();
    let at = original.find("## B").unwrap();
    assert_eq!(done.section_from, Some(at));
    let undone = document.undo().unwrap();
    assert_eq!(undone.section_start, Some(at));
    assert_eq!(undone.section_from, done.section_start);
    let redone = document.redo().unwrap();
    assert_eq!(redone.section_start, done.section_start);
    assert_eq!(redone.section_from, Some(at));
}
