//! The postcondition on its own (RFC-078 §8.1): it compares the container of each heading, so that a
//! change the preflight did not foresee is still caught.

use super::*;

/// What `# P\n## C\ntext\n> ## D\n# Q\n` becomes if C is promoted without the seam refusal: D has lost its
/// quote. The preflight refuses this input (`a_promote_that_would_take_the_next_heading_out_of_its_quote_is_refused`);
/// this holds that the postcondition would catch it too, so that it does not depend on the preflight alone.
#[test]
fn the_postcondition_compares_the_container_of_every_heading() {
    let doc = Document::parse("# P\n## C\ntext\n> ## D\n# Q\n".to_string()).unwrap();
    let outline = doc.outline();
    let c = outline.iter().find(|n| n.title == "C").unwrap().id;
    let plan = LevelPlan {
        subtree: outline.section_ids(c),
        marker_edits: Vec::new(),
        relocate: true,
    };
    // What the splice makes: D is a plain `##` heading now, and C is an H1 after it.
    let broken = "# P\n## D\n# C\ntext\n> \n# Q\n";
    assert_eq!(keeps_the_outline(outline, broken, &plan, c, -1), Ok(false));
    // The same text with D still in its quote reads as intended: only the container differs.
    let kept = "# P\n> ## D\n# C\ntext\n# Q\n";
    assert_eq!(keeps_the_outline(outline, kept, &plan, c, -1), Ok(true));
}
