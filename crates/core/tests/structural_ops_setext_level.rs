//! RFC-078: a setext heading changes level within H1 and H2 by swapping its underline; beyond two
//! levels it is refused, for the real reason; the title is never touched and no style is converted.

use omriss_core::{Document, NodeId, StructuralEditError};

fn id_of(doc: &Document, title: &str) -> NodeId {
    doc.outline()
        .iter()
        .find(|n| n.title == title)
        .unwrap_or_else(|| panic!("no node titled {title:?}"))
        .id
}

fn promote(src: &str, title: &str) -> Result<String, StructuralEditError> {
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, title);
    let rev = doc.revision();
    doc.promote_section(id, rev)?;
    Ok(doc.source().to_string())
}

fn demote(src: &str, title: &str) -> Result<String, StructuralEditError> {
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, title);
    let rev = doc.revision();
    doc.demote_section(id, rev)?;
    Ok(doc.source().to_string())
}

/// Every byte outside the underline run is as it was: the lines before the underline are equal, and
/// so is whatever follows the run on its line and after it.
fn only_the_run_changed(before: &str, after: &str, from: &str, to: &str) {
    assert_eq!(before.len(), after.len(), "a swap keeps every length");
    let differing: Vec<usize> = before
        .bytes()
        .zip(after.bytes())
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, _)| i)
        .collect();
    assert!(!differing.is_empty());
    for i in &differing {
        assert!(from.as_bytes().contains(&before.as_bytes()[*i]));
        assert!(to.as_bytes().contains(&after.as_bytes()[*i]));
    }
}

#[test]
fn h2_to_h1_and_h1_to_h2_swap_the_underline_and_nothing_else() {
    let h2 = "# One\n\nTitle line\n---\nbody\n";
    let up = promote(h2, "Title line").unwrap();
    assert_eq!(up, "# One\n\nTitle line\n===\nbody\n");
    only_the_run_changed(h2, &up, "-", "=");
    let h1 = "Title line\n===\nbody\n\n# Two\n";
    let down = demote(h1, "Title line").unwrap();
    assert_eq!(down, "Title line\n---\nbody\n\n# Two\n");
    only_the_run_changed(h1, &down, "=", "-");
}

#[test]
fn the_underlines_length_is_kept() {
    let src = "# One\n\nTitle\n------------\nbody\n";
    assert_eq!(
        promote(src, "Title").unwrap(),
        "# One\n\nTitle\n============\nbody\n"
    );
    let src = "Title\n=\nbody\n";
    assert_eq!(demote(src, "Title").unwrap(), "Title\n-\nbody\n");
}

#[test]
fn trailing_spaces_and_up_to_three_spaces_of_indent_are_kept() {
    assert_eq!(
        promote("# One\n\nTitle\n---   \nbody\n", "Title").unwrap(),
        "# One\n\nTitle\n===   \nbody\n"
    );
    assert_eq!(
        promote("# One\n\nTitle\n---\t \nbody\n", "Title").unwrap(),
        "# One\n\nTitle\n===\t \nbody\n"
    );
    for indent in ["", " ", "  ", "   "] {
        let src = format!("# One\n\nTitle\n{indent}---\nbody\n");
        assert_eq!(
            promote(&src, "Title").unwrap(),
            format!("# One\n\nTitle\n{indent}===\nbody\n"),
            "indent {indent:?}"
        );
        let src = format!("Title\n{indent}===  \nbody\n");
        assert_eq!(
            demote(&src, "Title").unwrap(),
            format!("Title\n{indent}---  \nbody\n"),
            "indent {indent:?}"
        );
    }
}

#[test]
fn a_crlf_underline_stays_crlf() {
    let src = "# One\r\n\r\nTitle\r\n---\r\nbody\r\n";
    assert_eq!(
        promote(src, "Title").unwrap(),
        "# One\r\n\r\nTitle\r\n===\r\nbody\r\n"
    );
    let src = "Title\r\n===\r\nbody\r\n\r\n# Two\r\n";
    assert_eq!(
        demote(src, "Title").unwrap(),
        "Title\r\n---\r\nbody\r\n\r\n# Two\r\n"
    );
    // Mixed endings, as found.
    let src = "# One\n\nTitle\r\n---\nbody\r\n";
    assert_eq!(
        promote(src, "Title").unwrap(),
        "# One\n\nTitle\r\n===\nbody\r\n"
    );
}

#[test]
fn a_setext_heading_that_is_the_last_line_without_a_newline() {
    assert_eq!(
        promote("# One\n\nTitle\n---", "Title").unwrap(),
        "# One\n\nTitle\n==="
    );
    assert_eq!(demote("Title\n===", "Title").unwrap(), "Title\n---");
    assert_eq!(
        promote("# One\r\n\r\nTitle\r\n---", "Title").unwrap(),
        "# One\r\n\r\nTitle\r\n==="
    );
}

#[test]
fn a_title_of_several_lines_is_not_touched() {
    let src = "# One\n\nfirst line\nsecond - line\nthird = line\n---\nbody\n";
    let up = promote(src, "first line second - line third = line").unwrap();
    assert_eq!(
        up,
        "# One\n\nfirst line\nsecond - line\nthird = line\n===\nbody\n"
    );
}

#[test]
fn a_title_that_looks_like_an_underline_or_a_marker_is_not_touched() {
    for title in [
        "a --- b",
        "x === y",
        "*not a list",
        "a\\",
        "#x",
        "= x",
        "+x",
    ] {
        let src = format!("# One\n\n{title}\n---\nbody\n");
        let up = promote(&src, &outline_title(&src)).unwrap();
        assert_eq!(up, format!("# One\n\n{title}\n===\nbody\n"), "{title}");
    }
}

fn outline_title(src: &str) -> String {
    let doc = Document::parse(src.to_string()).unwrap();
    doc.outline().iter().last().unwrap().title.clone()
}

#[test]
fn the_subtree_moves_with_it_atx_children_by_prefix_and_the_setext_one_by_underline() {
    // Promote an H2 setext with ATX children: ### becomes ##.
    let src = "# One\n\nMid\n---\nbody\n\n### Deep\n\ntext\n";
    assert_eq!(
        promote(src, "Mid").unwrap(),
        "# One\n\nMid\n===\nbody\n\n## Deep\n\ntext\n"
    );
    // Demote an H1 setext with an ATX child: ## becomes ###.
    let src = "Top\n===\nbody\n\n## Child\n\ntext\n";
    assert_eq!(
        demote(src, "Top").unwrap(),
        "Top\n---\nbody\n\n### Child\n\ntext\n"
    );
}

#[test]
fn demoting_a_setext_h1_whose_subtree_has_a_setext_h2_is_refused_and_changes_nothing() {
    let src = "Top\n===\nbody\n\nChild\n---\ntext\n";
    let err = demote(src, "Top").unwrap_err();
    assert_eq!(err, StructuralEditError::SetextHasTwoLevels);
    // The message says why, and never offers a conversion by itself.
    assert!(err.to_string().contains("only two levels"), "{err}");
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, "Top");
    let rev = doc.revision();
    assert!(doc.demote_section(id, rev).is_err());
    assert_eq!(doc.source(), src);
}

#[test]
fn beyond_two_levels_is_refused_and_h1_cannot_go_above_h1() {
    let src = "# One\n\nTitle\n---\nbody\n";
    assert_eq!(
        demote(src, "Title").unwrap_err(),
        StructuralEditError::SetextHasTwoLevels
    );
    assert_eq!(
        promote("Title\n===\nbody\n", "Title").unwrap_err(),
        StructuralEditError::InvalidLevel
    );
}

#[test]
fn an_atx_heading_is_as_it_was() {
    assert_eq!(
        demote("# One\n\n## Two\n\ntext\n", "Two").unwrap(),
        "# One\n\n### Two\n\ntext\n"
    );
    assert_eq!(
        promote("# One\n\n  ## x\nbody\n", "x").unwrap(),
        "# One\n\n  # x\nbody\n"
    );
    // ...and an ATX heading in a subtree with a setext heading above it.
    assert_eq!(
        demote("Top\n===\n\n## A\n\n### B\n", "Top").unwrap(),
        "Top\n---\n\n### A\n\n#### B\n"
    );
}

#[test]
fn a_level_change_undoes_to_the_same_bytes() {
    let src = "# One\n\nTitle\r\n---\r\nbody\n\n### Deep\n";
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, "Title");
    let rev = doc.revision();
    doc.promote_section(id, rev).unwrap();
    assert_ne!(doc.source(), src);
    doc.undo().unwrap();
    assert_eq!(doc.source(), src);
    doc.redo().unwrap();
    assert_eq!(doc.source(), "# One\n\nTitle\r\n===\r\nbody\n\n## Deep\n");
}

#[test]
fn a_setext_heading_behind_a_list_or_quote_prefix_stays_refused_and_changes_nothing() {
    // Not offered before RFC-078 and not offered now: its title or underline is not found whole at
    // the start of its line, so nothing is guessed at. The error is its own, not "stale".
    for (src, title) in [
        ("# One\n\n- Inner\n  ---\n\nafter\n", "Inner"),
        ("# One\n\n> Quoted\n> ---\n\nafter\n", "Quoted"),
        ("# One\n\n1. Inner\n   ---\n\nafter\n", "Inner"),
        ("Top\n===\n\n> Quoted\n> ---\n", "Quoted"),
    ] {
        assert_eq!(
            promote(src, title).unwrap_err(),
            StructuralEditError::UnsupportedHeadingStyle,
            "{src:?}"
        );
    }
    // A quoted setext H1 is as before: nothing above H1.
    assert_eq!(
        promote("# One\n\n> Quoted\n> ===\n", "Quoted").unwrap_err(),
        StructuralEditError::InvalidLevel
    );
    // ATX in a list or quote is as before: the marker changes, the prefix stays.
    assert_eq!(
        promote("# One\n\n> ## atx in quote\n\nafter\n", "atx in quote").unwrap(),
        "# One\n\n> # atx in quote\n\nafter\n"
    );
    assert_eq!(
        promote("# One\n\n- ## atx in list\n\nafter\n", "atx in list").unwrap(),
        "# One\n\n- # atx in list\n\nafter\n"
    );
}
