//! RFC-092 §3 and §4: what a drop does to a document, by example. The generated documents of
//! `structural_ops_drop_properties.rs` cover the combinations; these say each rule in a line a reader can check.

use omriss_core::{
    Document, DropEffect, DropOutcome, DropPosition, NodeId, StructuralEditError,
    move_section_to_dry_run,
};

fn id(doc: &Document, title: &str) -> NodeId {
    doc.outline()
        .iter()
        .find(|n| n.title == title)
        .unwrap_or_else(|| panic!("no section {title:?}"))
        .id
}

/// Drops `s` on `t` and returns the text it makes, or why it was refused.
fn drop_on(src: &str, s: &str, t: &str, pos: DropPosition) -> Result<String, StructuralEditError> {
    let mut doc = Document::parse(src.to_string()).unwrap();
    let (s, t) = (id(&doc, s), id(&doc, t));
    let rev = doc.revision();
    let dry = move_section_to_dry_run(doc.outline(), doc.source(), s, t, pos);
    match doc.move_section_to(s, t, pos, rev) {
        Ok(DropOutcome::Moved(_)) => {
            assert_eq!(dry, Ok(DropEffect::Moves), "the dry run says what is made");
            Ok(doc.source().to_string())
        }
        Ok(DropOutcome::NoChange) => {
            assert_eq!(dry, Ok(DropEffect::NoChange));
            assert_eq!(doc.source(), src, "no change writes nothing");
            assert_eq!(doc.revision(), rev);
            assert!(!doc.can_undo(), "and records nothing to undo");
            Ok(src.to_string())
        }
        Err(e) => {
            assert_eq!(dry, Err(e.clone()), "the dry run says what is refused");
            assert_eq!(doc.source(), src, "a refusal writes nothing");
            assert_eq!(doc.revision(), rev);
            assert!(!doc.can_undo());
            Err(e)
        }
    }
}

use DropPosition::{After, Before, Into};

const FOUR: &str = "# A\na\n# B\nb\n# C\nc\n# D\nd\n";

// ── places and levels (§3) ──────────────────────────────────────────────────────

#[test]
fn before_a_section_lands_immediately_before_its_heading_at_its_level() {
    assert_eq!(
        drop_on(FOUR, "D", "B", Before).unwrap(),
        "# A\na\n# D\nd\n# B\nb\n# C\nc\n"
    );
}

#[test]
fn after_a_section_lands_after_the_whole_section_at_its_level() {
    assert_eq!(
        drop_on(FOUR, "A", "C", After).unwrap(),
        "# B\nb\n# C\nc\n# A\na\n# D\nd\n"
    );
    // The target's subtree is part of its section.
    let src = "# A\na\n# B\nb\n## B1\nx\n# C\nc\n";
    assert_eq!(
        drop_on(src, "A", "B", After).unwrap(),
        "# B\nb\n## B1\nx\n# A\na\n# C\nc\n"
    );
}

#[test]
fn into_a_section_lands_after_its_whole_section_as_its_last_child_one_level_below() {
    let src = "# A\na\n# B\nb\n## B1\nx\n# C\nc\n";
    assert_eq!(
        drop_on(src, "C", "B", Into).unwrap(),
        "# A\na\n# B\nb\n## B1\nx\n## C\nc\n"
    );
    // Into a section with no child yet.
    assert_eq!(
        drop_on(FOUR, "D", "A", Into).unwrap(),
        "# A\na\n## D\nd\n# B\nb\n# C\nc\n"
    );
}

#[test]
fn the_levels_follow_the_place_and_the_whole_subtree_shifts_by_the_same_amount() {
    let src = "# A\na\n## A1\nx\n### A2\ny\n# B\nb\n## B1\nz\n";
    // A and its two levels under it go below B1's sibling level: Into B makes A level 2, A1 level 3, A2 level 4.
    assert_eq!(
        drop_on(src, "A", "B", Into).unwrap(),
        "# B\nb\n## B1\nz\n## A\na\n### A1\nx\n#### A2\ny\n"
    );
    // Before B1 (level 2): the same shift.
    assert_eq!(
        drop_on(src, "A", "B1", Before).unwrap(),
        "# B\nb\n## A\na\n### A1\nx\n#### A2\ny\n## B1\nz\n"
    );
    // Out of a parent, up to its level: B1 after A is level 1, and takes nothing else along.
    assert_eq!(
        drop_on(src, "B1", "A", After).unwrap(),
        "# A\na\n## A1\nx\n### A2\ny\n# B1\nz\n# B\nb\n"
    );
}

#[test]
fn a_setext_heading_swaps_its_underline_within_its_two_levels() {
    // Level 1 Into a level-1 section: level 2, the `---` underline.
    assert_eq!(
        drop_on("# Top\nx\n\nOne\n===\ntext\n", "One", "Top", Into).unwrap(),
        "# Top\nx\n\nOne\n---\ntext\n"
    );
    // Level 2 after a level-1 section: level 1, `===`.
    assert_eq!(
        drop_on(
            "# Top\nx\n\nSub\n---\ntext\n\n# Other\ny\n",
            "Sub",
            "Other",
            After
        )
        .unwrap(),
        "# Top\nx\n\n# Other\ny\n\nSub\n===\ntext\n\n"
    );
    // The underline keeps its length.
    assert_eq!(
        drop_on("# Top\nx\n\nOne\n=======\ntext\n", "One", "Top", Into).unwrap(),
        "# Top\nx\n\nOne\n-------\ntext\n"
    );
}

#[test]
fn a_setext_heading_beyond_two_levels_is_refused_and_never_rewritten_in_hash_style() {
    assert_eq!(
        drop_on("## Mid\nx\n\nOne\n===\ntext\n", "One", "Mid", Into).unwrap_err(),
        StructuralEditError::SetextHasTwoLevels
    );
    // …also when it is under the section dragged.
    assert_eq!(
        drop_on("## Mid\nx\n\n# Top\nt\n\nSub\n---\nu\n", "Top", "Mid", Into).unwrap_err(),
        StructuralEditError::SetextHasTwoLevels
    );
}

#[test]
fn a_level_beyond_six_is_refused_for_the_section_or_for_one_under_it() {
    assert_eq!(
        drop_on("###### Six\nx\n# One\ny\n", "One", "Six", Into).unwrap_err(),
        StructuralEditError::InvalidLevel
    );
    // A (level 1) with a level-5 child, dropped into a level-2 section: the child would be level 7.
    assert_eq!(
        drop_on("## B\nb\n# A\na\n##### A5\nz\n", "A", "B", Into).unwrap_err(),
        StructuralEditError::InvalidLevel
    );
    // One level less is the limit, and is made.
    assert_eq!(
        drop_on("# B\nb\n# A\na\n##### A5\nz\n", "A", "B", Into).unwrap(),
        "# B\nb\n## A\na\n###### A5\nz\n"
    );
}

// ── no change (§3) ──────────────────────────────────────────────────────────────

#[test]
fn a_drop_where_the_section_already_is_changes_nothing() {
    for (s, t, pos) in [
        ("B", "C", Before),
        ("B", "A", After),
        ("A", "B", Before),
        ("D", "C", After),
    ] {
        assert_eq!(drop_on(FOUR, s, t, pos).unwrap(), FOUR, "{s} {pos:?} {t}");
    }
    // Into its parent as the last child, when it already is the last child at that level.
    let src = "# P\np\n## K1\nx\n## K2\ny\n";
    assert_eq!(drop_on(src, "K2", "P", Into).unwrap(), src);
    // Not when it is not the last child: that is a move.
    assert_ne!(drop_on(src, "K1", "P", Into).unwrap(), src);
}

#[test]
fn a_drop_in_the_same_place_at_another_level_is_a_change_of_level_and_is_made() {
    // After its previous sibling, the same place, one level deeper: Into the previous sibling.
    assert_eq!(
        drop_on(FOUR, "B", "A", Into).unwrap(),
        "# A\na\n## B\nb\n# C\nc\n# D\nd\n"
    );
}

// ── refusals (§4) ───────────────────────────────────────────────────────────────

#[test]
fn a_section_is_not_dropped_on_itself_or_into_its_own_subtree() {
    let src = "# A\na\n## A1\nx\n### A2\ny\n# B\nb\n";
    for pos in [Before, After, Into] {
        assert_eq!(
            drop_on(src, "A", "A", pos).unwrap_err(),
            StructuralEditError::CannotMoveSelf
        );
        assert_eq!(
            drop_on(src, "A", "A1", pos).unwrap_err(),
            StructuralEditError::CannotMoveIntoDescendant
        );
        assert_eq!(
            drop_on(src, "A", "A2", pos).unwrap_err(),
            StructuralEditError::CannotMoveIntoDescendant
        );
    }
    // Its parent is another matter: out of it, after it, is made.
    assert_eq!(
        drop_on(src, "A2", "A", After).unwrap(),
        "# A\na\n## A1\nx\n# A2\ny\n# B\nb\n"
    );
}

#[test]
fn a_heading_in_a_list_or_a_quote_is_not_taken_out_of_it() {
    let quote = "# A\na\n\n> ## Q\n\n# B\nb\n";
    assert_eq!(
        drop_on(quote, "Q", "B", After).unwrap_err(),
        StructuralEditError::UnsupportedHeadingStyle
    );
    // A drop before it would go into the middle of its line.
    assert_eq!(
        drop_on(quote, "B", "Q", Before).unwrap_err(),
        StructuralEditError::UnsupportedHeadingStyle
    );
    // A section that ends where a quoted heading begins carries its prefix along.
    assert_eq!(
        drop_on(quote, "A", "B", After).unwrap_err(),
        StructuralEditError::UnsupportedHeadingStyle
    );
    let list = "# A\na\n\n- ## Item\n\n# B\nb\n";
    assert_eq!(
        drop_on(list, "Item", "B", Before).unwrap_err(),
        StructuralEditError::UnsupportedHeadingStyle
    );
}

/// A section's range ends where the next heading's `#` begins, after that heading's `> `: cutting the section, or
/// putting another after it, takes that prefix along. Said with the list-or-quote words, before the text is made.
#[test]
fn a_seam_at_a_quoted_heading_is_refused_where_the_section_is_cut_and_where_it_is_put_down() {
    // The heading that follows the section dragged is quoted (it is not under it: it is level 1, the section is 2).
    assert_eq!(
        drop_on("# P\n## A\na\n\n> # Q\n\n# B\nb\n", "A", "B", After).unwrap_err(),
        StructuralEditError::UnsupportedHeadingStyle
    );
    // The heading that follows the section it is put after is quoted.
    assert_eq!(
        drop_on("## T\nt\n\n> # Q\n\n# S\ns\n", "S", "T", After).unwrap_err(),
        StructuralEditError::UnsupportedHeadingStyle
    );
    assert_eq!(
        drop_on("## T\nt\n\n> # Q\n\n# S\ns\n", "S", "T", Into).unwrap_err(),
        StructuralEditError::UnsupportedHeadingStyle
    );
}

#[test]
fn a_drop_that_would_make_the_document_read_differently_is_refused() {
    // Demoting `Title` writes a `---` under it, which closes the metadata block the earlier `---` opens (RFC-078 §7.1).
    assert_eq!(
        drop_on("# A\n\n---\nnote\n\nTitle\n===\n", "Title", "A", Into).unwrap_err(),
        StructuralEditError::ReadsDifferently
    );
    // A link label that leads elsewhere because its second definition came first (RFC-078 §9.1).
    let src = "# X\n[a]: /one\n\n# Y\n[a]: /two\n\nsee [a]\n";
    assert_eq!(
        drop_on(src, "Y", "X", Before).unwrap_err(),
        StructuralEditError::ReadsDifferently
    );
    // The same two definitions, not reordered, are fine: the sections swap places with the labels in order.
    assert!(
        drop_on(src, "X", "Y", After).is_err(),
        "X after Y puts the second definition first too"
    );
    assert!(drop_on("# X\n[a]: /one\n# Y\nsee [a]\n# Z\n", "Z", "X", Before).is_ok());
}

#[test]
fn a_stale_revision_a_stale_section_and_the_documents_root_are_refused_and_change_nothing() {
    let mut doc = Document::parse(FOUR.to_string()).unwrap();
    let (a, b) = (id(&doc, "A"), id(&doc, "B"));
    let rev = doc.revision();
    doc.replace_range(
        omriss_core::ByteRange { start: 0, end: 0 },
        "\n".to_string(),
        rev,
    )
    .unwrap();
    assert!(matches!(
        doc.move_section_to(a, b, After, rev),
        Err(StructuralEditError::RevisionMismatch { .. })
    ));
    let root = doc.outline().root_id();
    let rev = doc.revision();
    assert_eq!(
        doc.move_section_to(a, root, Into, rev),
        Err(StructuralEditError::StaleTarget(root))
    );
    assert_eq!(
        doc.move_section_to(root, b, After, rev),
        Err(StructuralEditError::CannotDeleteRoot)
    );
    assert_eq!(
        doc.move_section_to(NodeId(1), b, After, rev),
        Err(StructuralEditError::StaleNode(NodeId(1)))
    );
    assert_eq!(
        doc.move_section_to(a, NodeId(1), After, rev),
        Err(StructuralEditError::StaleTarget(NodeId(1)))
    );
}

// ── one undo, the exact bytes (§4) ────────────────────────────────────────────────

#[test]
fn one_undo_gives_back_the_exact_bytes_and_one_redo_makes_the_drop_again() {
    for nl in ["\n", "\r\n", "\r"] {
        let src = FOUR.replace('\n', nl) + "# E\ne\n## E1\nz".replace('\n', nl).as_str();
        let mut doc = Document::parse(src.clone()).unwrap();
        let (s, t) = (id(&doc, "A"), id(&doc, "E"));
        let rev = doc.revision();
        let outcome = doc.move_section_to(s, t, Into, rev).unwrap();
        assert!(matches!(outcome, DropOutcome::Moved(_)));
        let moved = doc.source().to_string();
        assert_ne!(moved, src);
        assert!(moved.contains(&format!("## A{nl}")), "{moved:?}");
        doc.undo().unwrap();
        assert_eq!(doc.source(), src, "the exact bytes, line end {nl:?}");
        assert!(!doc.can_undo(), "the whole drop was one undo step");
        doc.redo().unwrap();
        assert_eq!(doc.source(), moved);
    }
}

#[test]
fn the_section_is_found_where_it_landed() {
    let mut doc = Document::parse(FOUR.to_string()).unwrap();
    let (s, t) = (id(&doc, "A"), id(&doc, "C"));
    let rev = doc.revision();
    let DropOutcome::Moved(result) = doc.move_section_to(s, t, After, rev).unwrap() else {
        panic!("made")
    };
    let at = result.section_start.expect("the section's new place");
    assert!(
        doc.source()[at..].starts_with("# A\n"),
        "{:?}",
        &doc.source()[at..]
    );
}

#[test]
fn what_is_not_a_heading_marker_is_not_touched() {
    // The section's body, its code and its odd spacing are the same bytes where it lands; only its `#` run changes.
    let src = "# A\n\n```\n# not a heading\n```\n\n   text  with   spaces  \t\n# B\nb\n";
    assert_eq!(
        drop_on(src, "A", "B", Into).unwrap(),
        "# B\nb\n## A\n\n```\n# not a heading\n```\n\n   text  with   spaces  \t\n"
    );
}
