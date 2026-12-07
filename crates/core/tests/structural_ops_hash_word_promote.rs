//! RFC-065 §2.9: `promote`/`demote` must not mistake a setext heading whose
//! title starts with `#` for an ATX heading and overwrite its title text.
//!
//! The guard was `source[heading_start] == '#'`; for `#x\n---` the marker
//! edit then replaced the first `level` bytes of the user's title.
//!
//! **Re-aimed by RFC-078 §4.** Promoting a setext H2 no longer refuses: it swaps the underline
//! (`---` to `===`), and the invariant these tests were written for, *a level change must not
//! touch the title text*, is now the stronger assertion: the title line is byte-identical. The
//! refusal remains where setext cannot go (beyond two levels). The old assertions are in the
//! review request's table, beside the new ones.

use omriss_core::{Document, StructuralEditError};

fn id_of(doc: &Document, title: &str) -> omriss_core::NodeId {
    doc.outline()
        .iter()
        .find(|n| n.title == title)
        .unwrap_or_else(|| panic!("no node titled {title:?}"))
        .id
}

/// The error of a result that must be an error, or a failure that shows what
/// the operation wrongly did to the user's text.
fn refused<T>(
    result: Result<T, StructuralEditError>,
    doc: &Document,
    op: &str,
) -> StructuralEditError {
    match result {
        Err(e) => e,
        Ok(_) => panic!(
            "{op} must be refused here, but it succeeded and the source is now {:?}",
            doc.source()
        ),
    }
}

#[test]
fn promoting_a_hash_word_setext_h2_swaps_the_underline_and_the_title_is_byte_identical() {
    // Was: refused, nothing changed. Now: `#x` is an H2 and goes to H1; only `---` changes.
    let src = "# One\n\n#x\n---\nrest\n";
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, "#x");
    let rev = doc.revision();

    doc.promote_section(id, rev).unwrap();

    assert_eq!(doc.source(), "# One\n\n#x\n===\nrest\n");
    assert!(
        doc.source().contains("\n#x\n"),
        "the title line is untouched"
    );
}

#[test]
fn promoting_a_hash_word_with_a_longer_title_does_not_eat_a_letter() {
    // The worse shape: a character vanishes from the middle of a word and the
    // result still reads as a plausible title. Was: refused. Now: the underline swaps and
    // `#hashtag word` is whole.
    let src = "# One\n\n#hashtag word\n---\nrest\n";
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, "#hashtag word");
    let rev = doc.revision();

    doc.promote_section(id, rev).unwrap();

    assert_eq!(
        doc.source(),
        "# One\n\n#hashtag word\n===\nrest\n",
        "`#hashtag word` must not become `#ashtag word`"
    );
}

#[test]
fn demoting_a_hash_word_setext_h1_swaps_the_underline_and_the_title_is_byte_identical() {
    // Was: `demote` of a setext `#x` refused. The H1 is the case that now succeeds (§4).
    let src = "#x\n===\nrest\n\n# Two\n";
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, "#x");
    let rev = doc.revision();
    doc.demote_section(id, rev).unwrap();
    assert_eq!(doc.source(), "#x\n---\nrest\n\n# Two\n");
}

#[test]
fn demoting_a_hash_word_setext_h2_is_still_refused_for_the_real_reason() {
    // The refusal that remains: an H2 would become an H3, which setext does not have.
    let src = "# One\n\n#x\n---\nrest\n";
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, "#x");
    let rev = doc.revision();
    let err = refused(doc.demote_section(id, rev), &doc, "demote");
    assert!(
        matches!(err, StructuralEditError::SetextHasTwoLevels),
        "{err:?}"
    );
    assert_eq!(doc.source(), src, "a refused demote must not touch a byte");
}

#[test]
fn control_an_ordinary_setext_h2_promotes_and_its_demote_is_refused() {
    // Was: promote refused with `UnsupportedHeadingStyle`.
    let src = "# One\n\nplain\n---\nrest\n";
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, "plain");
    let rev = doc.revision();
    let err = refused(doc.demote_section(id, rev), &doc, "demote");
    assert!(
        matches!(err, StructuralEditError::SetextHasTwoLevels),
        "{err:?}"
    );
    assert_eq!(doc.source(), src);
    doc.promote_section(id, rev).unwrap();
    assert_eq!(doc.source(), "# One\n\nplain\n===\nrest\n");
}

#[test]
fn control_an_indented_atx_heading_still_promotes_and_demotes() {
    // `heading_range.start` points at the `#`, not at the indentation, so the
    // predicate's three-space allowance cannot misfire here (RFC-065 §2.9).
    let src = "# One\n\n  ## x\nbody\n";
    let doc = Document::parse(src.to_string()).unwrap();
    let node = doc.outline().iter().find(|n| n.title == "x").unwrap();
    assert_eq!(
        &src[node.heading_range.start..node.heading_range.start + 2],
        "##",
        "heading_range must start at the `#`, past the indentation"
    );

    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, "x");
    let rev = doc.revision();
    doc.promote_section(id, rev).unwrap();
    assert_eq!(doc.source(), "# One\n\n  # x\nbody\n");

    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, "x");
    let rev = doc.revision();
    doc.demote_section(id, rev).unwrap();
    assert_eq!(doc.source(), "# One\n\n  ### x\nbody\n");
}
