//! The postcondition on its own (RFC-092 §4, RFC-078 §8.1): it compares the titles and the containers of every heading,
//! so that a change the preflight did not foresee is still caught, and does not depend on the preflight alone.

use super::*;

/// The section `title` of `doc`'s outline, and what a drop of it after the last section would leave of the others.
fn run(source: &str, title: &str, after_text: &str) -> bool {
    let doc = Document::parse(source.to_string()).unwrap();
    let outline = doc.outline();
    let id = outline.iter().find(|n| n.title == title).unwrap().id;
    let subtree = outline.section_ids(id);
    let in_subtree: HashSet<NodeId> = subtree.iter().copied().collect();
    let rest: Vec<&SectionNode> = outline
        .iter()
        .filter(|n| !n.is_root() && !in_subtree.contains(&n.id))
        .collect();
    // Put at the very end, at the level it has.
    keeps_the_drop(outline, after_text, &subtree, &rest, rest.len(), 0).unwrap()
}

#[test]
fn the_postcondition_compares_the_titles_of_every_heading() {
    let src = "# A\n# B\n";
    // A put after B, as it is: reads as intended.
    assert!(run(src, "A", "# B\n# A\n"));
    // The same headings with another title: it does not.
    assert!(!run(src, "A", "# B\n# Changed\n"));
    assert!(!run(src, "A", "# Other\n# A\n"));
}

#[test]
fn the_postcondition_compares_the_container_of_every_heading() {
    let src = "# A\n\n> ## Q\n\n# B\n";
    // A, with the quoted heading under it, put after B: Q is still in its quote.
    assert!(run(src, "A", "# B\n# A\n\n> ## Q\n"));
    // Q has lost its quote: the same titles and levels, and another reading.
    assert!(!run(src, "A", "# B\n# A\n\n## Q\n"));
}

#[test]
fn the_postcondition_compares_the_level_of_every_heading_and_their_order() {
    let src = "# A\n## A1\n# B\n";
    assert!(run(src, "A", "# B\n# A\n## A1\n"));
    // The child at another level, or the sections in another order.
    assert!(!run(src, "A", "# B\n# A\n### A1\n"));
    assert!(!run(src, "A", "# A\n## A1\n# B\n"));
}
