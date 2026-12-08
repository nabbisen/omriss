//! RFC-078 §7: a level change never changes how the document is read, a line end is any of the three,
//! the Document Map's capability is the operation's own preflight, and a heading in a list item or quote
//! is changed in place or refused, never taken out of its container.

use omriss_core::formats::structure::{
    Capability, CapabilityReason, markdown_exact_capabilities, markdown_node_capabilities,
};
use omriss_core::{Document, NodeId, StructuralEditError};

fn id_of(doc: &Document, title: &str) -> NodeId {
    doc.outline()
        .iter()
        .find(|n| n.title == title)
        .unwrap_or_else(|| panic!("no node titled {title:?}"))
        .id
}

fn change(src: &str, title: &str, delta: i8) -> (Document, Result<(), StructuralEditError>) {
    let id = id_of(&Document::parse(src.to_string()).unwrap(), title);
    change_at(src, id, delta)
}

/// By node, for documents whose titles repeat.
fn change_at(src: &str, id: NodeId, delta: i8) -> (Document, Result<(), StructuralEditError>) {
    let mut doc = Document::parse(src.to_string()).unwrap();
    let rev = doc.revision();
    let r = if delta < 0 {
        doc.promote_section(id, rev)
    } else {
        doc.demote_section(id, rev)
    };
    (doc, r.map(|_| ()))
}

/// The refusal leaves the text, the revision and the history as they were.
fn refused_and_unchanged(src: &str, title: &str, delta: i8, expected: StructuralEditError) {
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, title);
    let rev = doc.revision();
    let r = if delta < 0 {
        doc.promote_section(id, rev)
    } else {
        doc.demote_section(id, rev)
    };
    assert_eq!(r.err(), Some(expected), "{src:?}");
    assert_eq!(doc.source(), src, "a refusal writes nothing");
    assert_eq!(doc.revision(), rev, "and does not move the revision");
    assert!(!doc.can_undo(), "and records nothing to undo");
}

// ── 1. the postcondition ────────────────────────────────────────────────────────

/// The measured input: demoting `Title` writes a `---` under it, which closes the YAML metadata block
/// the earlier `---` opened, and `Title` leaves the outline.
#[test]
fn demoting_a_heading_into_a_yaml_metadata_block_is_refused_and_changes_nothing() {
    refused_and_unchanged(
        "# A\n\n---\nnote\n\nTitle\n===\n",
        "Title",
        1,
        StructuralEditError::ReadsDifferently,
    );
}

/// The same with CRLF and with the heading's own subtree underneath.
#[test]
fn the_same_in_crlf_and_with_a_subtree() {
    refused_and_unchanged(
        "# A\r\n\r\n---\r\nnote\r\n\r\nTitle\r\n===\r\n\r\n## Child\r\n",
        "Title",
        1,
        StructuralEditError::ReadsDifferently,
    );
}

/// Without the earlier `---` the same demotion is fine: the postcondition is not a blanket refusal.
#[test]
fn the_same_demotion_without_the_earlier_rule_is_made() {
    let (doc, r) = change("# A\n\nnote\n\nTitle\n===\n", "Title", 1);
    assert_eq!(r, Ok(()));
    assert_eq!(doc.source(), "# A\n\nnote\n\nTitle\n---\n");
}

/// Over every small document, demotions that would read differently exist and are all refused (as
/// `ReadsDifferently`: `every_level_change_reads_as_intended` holds that every one that is made reads
/// as intended). Without this the next test could pass over documents that never interact.
#[test]
fn small_documents_include_demotions_that_would_read_differently() {
    let mut found = 0;
    for src in documents() {
        let Ok(doc) = Document::parse(src.clone()) else {
            continue;
        };
        for node in doc.outline().iter().filter(|n| !n.is_root()) {
            let (_, r) = change_at(&src, node.id, 1);
            if r == Err(StructuralEditError::ReadsDifferently) {
                found += 1;
            }
        }
    }
    assert!(
        found > 0,
        "no small document makes a promote read differently: the test proves nothing"
    );
}

/// A pluses (`+++`) block cannot be made by a level change (a level change writes `=`, `-` and `#`
/// only): measured over every small document, no change that touches `+++` is refused, and every one
/// that is made reads as intended.
#[test]
fn a_pluses_block_is_never_the_cause() {
    for src in documents().filter(|s| s.contains("+++") && !s.contains("---")) {
        let Ok(doc) = Document::parse(src.clone()) else {
            continue;
        };
        for node in doc.outline().iter().filter(|n| !n.is_root()) {
            for delta in [-1i8, 1] {
                let (_, r) = change_at(&src, node.id, delta);
                assert_ne!(
                    r,
                    Err(StructuralEditError::ReadsDifferently),
                    "{src:?} {delta} {:?}",
                    node.title
                );
            }
        }
    }
}

/// Every small document, from a few lines of Markdown that interact: headings, rules, underlines,
/// metadata fences, a blank line and a word.
fn documents() -> impl Iterator<Item = String> {
    // Headings in a quote and in a list item are in the alphabet: the section range of the heading before
    // them ends after their `> ` or `- ` (RFC-078 §8.1).
    const LINES: [&str; 11] = [
        "# A", "## B", "T", "---", "===", "+++", "", "> T", "> ---", "> ## D", "- ## E",
    ];
    (1..=5usize).flat_map(|len| {
        let total = LINES.len().pow(len as u32);
        (0..total).map(move |mut n| {
            let mut s = String::new();
            for _ in 0..len {
                s.push_str(LINES[n % LINES.len()]);
                s.push('\n');
                n /= LINES.len();
            }
            s
        })
    })
}

/// The oracle, independent of the implementation: a level change that is made leaves the document
/// with the same headings in the same order (a promote with a following sibling sends the section to
/// the end of its parent, so the order is taken from the old outline with that move made), the same
/// titles, and every level of the section and what is under it moved by exactly one.
#[test]
fn every_level_change_reads_as_intended() {
    let mut made = 0;
    let mut refused = 0;
    for src in documents() {
        let Ok(before) = Document::parse(src.clone()) else {
            continue;
        };
        let old: Vec<(u8, String)> = before
            .outline()
            .iter()
            .filter(|n| !n.is_root())
            .map(|n| (n.level.unwrap().as_u8(), n.title.clone()))
            .collect();
        for node in before.outline().iter().filter(|n| !n.is_root()) {
            for delta in [-1i8, 1] {
                let (doc, r) = change_at(&src, node.id, delta);
                match r {
                    Err(_) => refused += 1,
                    Ok(()) => {
                        made += 1;
                        let new: Vec<(u8, String)> = doc
                            .outline()
                            .iter()
                            .filter(|n| !n.is_root())
                            .map(|n| (n.level.unwrap().as_u8(), n.title.clone()))
                            .collect();
                        let mut a: Vec<_> = old.clone();
                        let mut b: Vec<_> = new.clone();
                        // Same headings, whatever the order: the levels of the moved ones differ by
                        // exactly `delta`, so compare the multiset of titles and the sum of levels.
                        a.sort_by(|x, y| x.1.cmp(&y.1));
                        b.sort_by(|x, y| x.1.cmp(&y.1));
                        assert_eq!(
                            a.iter().map(|x| &x.1).collect::<Vec<_>>(),
                            b.iter().map(|x| &x.1).collect::<Vec<_>>(),
                            "the headings are not the same after {delta:+} of {:?} in {src:?}",
                            node.title
                        );
                        // And the levels moved by exactly one for the section and what is under it, no more.
                        let under = before
                            .outline()
                            .iter()
                            .filter(|n| {
                                before
                                    .outline()
                                    .path(n.id)
                                    .is_some_and(|p| p.iter().any(|a| a.id == node.id))
                            })
                            .count() as i32;
                        let sum = |v: &Vec<(u8, String)>| v.iter().map(|x| x.0 as i32).sum::<i32>();
                        assert_eq!(
                            sum(&new) - sum(&old),
                            delta as i32 * under,
                            "levels moved by more or less than one: {src:?} {delta:+} {:?}",
                            node.title
                        );
                        assert_eq!(
                            old.len(),
                            new.len(),
                            "a heading was lost or made: {src:?} {delta:+} {:?}",
                            node.title
                        );
                        // And no heading went into or out of a quote or a list item (§8.1).
                        let containers = |d: &Document| {
                            let mut v: Vec<(String, bool)> = d
                                .outline()
                                .iter()
                                .filter(|n| !n.is_root())
                                .map(|n| (n.title.clone(), n.in_container))
                                .collect();
                            v.sort();
                            v
                        };
                        assert_eq!(
                            containers(&before),
                            containers(&doc),
                            "a heading changed container: {src:?} {delta:+} {:?}",
                            node.title
                        );
                    }
                }
            }
        }
    }
    assert!(
        made > 1000 && refused > 1000,
        "made {made}, refused {refused}"
    );
}

// ── 2. every line ending ────────────────────────────────────────────────────────

/// A file whose line breaks are lone CRs (classic Mac OS, which `newline.rs` supports): a setext
/// heading at its own line is changed, not refused as "in a list or quote".
#[test]
fn a_file_with_lone_cr_line_ends_changes_a_setext_heading() {
    let src = "# A\r\rTitle\r===\rbody\r";
    let (doc, r) = change(src, "Title", 1);
    assert_eq!(r, Ok(()), "{:?}", doc.source());
    assert_eq!(doc.source(), "# A\r\rTitle\r---\rbody\r");
    let src = "# A\r\rTitle\r---\rbody\r\r## Sib\r";
    let (doc, r) = change(src, "Title", -1);
    assert_eq!(r, Ok(()));
    assert!(doc.source().contains("Title\r===\r"), "{:?}", doc.source());
}

/// Mixed endings in one file: each underline is found at its own line.
#[test]
fn mixed_line_ends_find_each_underline() {
    let src = "Top\r===\rbody\n\nSub\r\n---\n";
    let (doc, r) = change(src, "Sub", -1);
    assert_eq!(r, Ok(()), "{:?}", doc.source());
    assert_eq!(doc.source(), "Top\r===\rbody\n\nSub\r\n===\n");
}

// ── 3. one rule for the Document Map and the operation ────────────────────────────────

fn caps_of(src: &str, title: &str) -> (Capability, Capability) {
    let doc = Document::parse(src.to_string()).unwrap();
    let c = markdown_node_capabilities(doc.outline(), doc.source(), id_of(&doc, title));
    (c.can_move_inside_previous, c.can_move_out_one_level)
}

/// "Move in" on a node whose subtree has an H6 is refused by the operation, and the Map no longer offers it.
#[test]
fn move_in_is_not_offered_on_an_h3_with_an_h6_under_it() {
    let src = "## P\n\n### Prev\n\n### H3\n\n###### Deep\n";
    let (move_in, _) = caps_of(src, "H3");
    assert_eq!(
        move_in,
        Capability::Disabled {
            reason: CapabilityReason::LevelLimit
        }
    );
    assert_eq!(
        change(src, "H3", 1).1,
        Err(StructuralEditError::InvalidLevel)
    );
}

/// A child that refuses (`> C` over `> ---`) refuses its parent's demotion, and the Map says so.
#[test]
fn move_in_is_not_offered_when_a_child_would_be_refused() {
    let src = "# Prev\n\n# Node\n\n> C\n> ---\n";
    let (move_in, _) = caps_of(src, "Node");
    assert_eq!(
        move_in,
        Capability::Disabled {
            reason: CapabilityReason::ListOrQuote
        }
    );
    assert_eq!(
        change(src, "Node", 1).1,
        Err(StructuralEditError::UnsupportedHeadingStyle)
    );
}

/// For every node of every small document: where the Map's row says a level change is refused for a
/// reason of the preflight, the operation refuses with exactly that reason; where it offers it, the
/// operation is made, or refused only by its postcondition. (The row's capability is the cheap half; the
/// open menu's is exact: the next test.)
#[test]
fn the_capability_is_the_operations_own_preflight_for_every_node() {
    let mut offered = 0;
    let mut disabled = 0;
    let mut postcondition_only = 0;
    for src in documents() {
        let Ok(doc) = Document::parse(src.clone()) else {
            continue;
        };
        for node in doc.outline().iter().filter(|n| !n.is_root()) {
            let c = markdown_node_capabilities(doc.outline(), doc.source(), node.id);
            for (delta, cap) in [
                (1i8, c.can_move_inside_previous),
                (-1, c.can_move_out_one_level),
            ] {
                let (_, r) = change_at(&src, node.id, delta);
                match cap {
                    Capability::Allowed => {
                        offered += 1;
                        match r {
                            Ok(()) => {}
                            Err(StructuralEditError::ReadsDifferently) => postcondition_only += 1,
                            Err(e) => panic!(
                                "offered, and refused by the preflight with {e:?}: {src:?} {delta:+} {:?}",
                                node.title
                            ),
                        }
                    }
                    Capability::Disabled { reason } => {
                        disabled += 1;
                        let expected = match reason {
                            CapabilityReason::SetextTwoLevels => {
                                Some(StructuralEditError::SetextHasTwoLevels)
                            }
                            CapabilityReason::LevelLimit => Some(StructuralEditError::InvalidLevel),
                            CapabilityReason::ListOrQuote => {
                                Some(StructuralEditError::UnsupportedHeadingStyle)
                            }
                            // No sibling to move into, no parent to move out of: not the preflight's.
                            CapabilityReason::NoSibling | CapabilityReason::NoParent => None,
                            other => panic!("a reason nothing here gives: {other:?}"),
                        };
                        if let Some(expected) = expected {
                            assert_eq!(
                                r.err(),
                                Some(expected),
                                "disabled for {reason:?}: {src:?} {delta:+} {:?}",
                                node.title
                            );
                        }
                    }
                    Capability::Hidden => panic!("hidden for a heading"),
                }
            }
        }
    }
    assert!(
        offered > 1000 && disabled > 1000,
        "offered {offered}, disabled {disabled}"
    );
    println!(
        "offered {offered}, disabled {disabled}, offered by the row but refused by the postcondition only: {postcondition_only}"
    );
}

/// RFC-078 §8.3: **the open menu's capability is exact.** For every node of every small document, a
/// level change the exact capabilities offer is made, and one they do not offer is refused: with the
/// reason the operation gives, and a `ReadsDifferently` where only the postcondition can say.
#[test]
fn the_open_menus_capability_is_exact_for_every_node() {
    let mut offered = 0;
    let mut by_postcondition = 0;
    let mut refused = 0;
    for src in documents() {
        let Ok(doc) = Document::parse(src.clone()) else {
            continue;
        };
        for node in doc.outline().iter().filter(|n| !n.is_root()) {
            let cheap = markdown_node_capabilities(doc.outline(), doc.source(), node.id);
            let exact = markdown_exact_capabilities(doc.outline(), doc.source(), node.id, &cheap);
            for (delta, cap, row) in [
                (
                    1i8,
                    &exact.can_move_inside_previous,
                    &cheap.can_move_inside_previous,
                ),
                (
                    -1,
                    &exact.can_move_out_one_level,
                    &cheap.can_move_out_one_level,
                ),
            ] {
                let (_, r) = change_at(&src, node.id, delta);
                let what = format!("{src:?} {delta:+} {:?}", node.title);
                match cap {
                    Capability::Allowed => {
                        offered += 1;
                        assert_eq!(r, Ok(()), "offered by the open menu, and not made: {what}");
                    }
                    Capability::Disabled { reason } => {
                        refused += 1;
                        let expected = match reason {
                            CapabilityReason::SetextTwoLevels => {
                                Some(StructuralEditError::SetextHasTwoLevels)
                            }
                            CapabilityReason::LevelLimit => Some(StructuralEditError::InvalidLevel),
                            CapabilityReason::ListOrQuote => {
                                Some(StructuralEditError::UnsupportedHeadingStyle)
                            }
                            CapabilityReason::ReadsDifferently => {
                                by_postcondition += 1;
                                assert!(
                                    row.is_allowed(),
                                    "only the cheap half's yes is made exact: {what}"
                                );
                                Some(StructuralEditError::ReadsDifferently)
                            }
                            CapabilityReason::NoSibling | CapabilityReason::NoParent => None,
                            other => panic!("a reason nothing here gives: {other:?}: {what}"),
                        };
                        // No sibling to move into and no parent to move out of are the Map's rules, not
                        // the operation's: it is not asked to agree with them.
                        if let Some(expected) = expected {
                            assert_eq!(r.err(), Some(expected), "{reason:?}: {what}");
                        }
                    }
                    Capability::Hidden => panic!("hidden for a heading"),
                }
            }
        }
    }
    assert!(
        offered > 1000 && refused > 1000 && by_postcondition > 100,
        "offered {offered}, refused {refused}, by the postcondition {by_postcondition}"
    );
}

/// "Move out" is not offered when the operation would take the heading out of its list item or quote.
#[test]
fn move_out_is_not_offered_when_it_would_take_a_heading_out_of_its_list() {
    let src = "# P\n\n- item\n\n  Inner\n  ---\n  text\n\n## Sib\n";
    let (_, move_out) = caps_of(src, "Inner");
    assert_eq!(
        move_out,
        Capability::Disabled {
            reason: CapabilityReason::ListOrQuote
        }
    );
    assert_eq!(
        change(src, "Inner", -1).1,
        Err(StructuralEditError::UnsupportedHeadingStyle)
    );
    // Where it stays in place, it is offered, and made.
    let src = "# P\n\n- item\n\n  Inner\n  ---\n  text\n";
    assert_eq!(caps_of(src, "Inner").1, Capability::Allowed);
    assert_eq!(change(src, "Inner", -1).1, Ok(()));
}

// ── 4. a heading in a container ────────────────────────────────────────────────────────

/// Promoting `Inner` in a list item sends its section to the end of its parent, which would take `text`
/// out of the list: refused, with the list-or-quote words, and nothing is written.
#[test]
fn promoting_a_heading_in_a_list_item_that_would_be_moved_out_is_refused() {
    refused_and_unchanged(
        "# P\n\n- item\n\n  Inner\n  ---\n  text\n\n## Sib\n",
        "Inner",
        -1,
        StructuralEditError::UnsupportedHeadingStyle,
    );
}

/// The same for an ATX heading in a quote or a list: the flaw was the operation's, not setext's.
#[test]
fn the_same_for_an_atx_heading_in_a_quote_or_a_list() {
    refused_and_unchanged(
        "# P\n\n## Q\n\n> ### Inner\n> text\n\n### After\n\n## Sib\n",
        "Inner",
        -1,
        StructuralEditError::UnsupportedHeadingStyle,
    );
    refused_and_unchanged(
        "# P\n\n## Q\n\n- ### Inner\n  text\n\n### After\n\n## Sib\n",
        "Inner",
        -1,
        StructuralEditError::UnsupportedHeadingStyle,
    );
}

/// Where it does not move, it is changed in place, as before: the continuation case, and an ATX heading
/// in a list item that is the last of its parent.
#[test]
fn a_heading_in_a_container_that_stays_where_it_is_changes_in_place() {
    let src = "# P\n\n- item\n\n  Inner\n  ===\n  text\n";
    let (doc, r) = change(src, "Inner", 1);
    assert_eq!(r, Ok(()));
    assert_eq!(doc.source(), "# P\n\n- item\n\n  Inner\n  ---\n  text\n");
    let src = "# P\n\n## Q\n\n- ### Inner\n  text\n";
    let (doc, r) = change(src, "Inner", -1);
    assert_eq!(r, Ok(()), "{:?}", doc.source());
    assert_eq!(doc.source(), "# P\n\n## Q\n\n- ## Inner\n  text\n");
}

/// The index records it.
#[test]
fn the_index_records_whether_a_heading_is_inside_a_container() {
    let doc = Document::parse("# Top\n\n- ## In list\n\n> ## In quote\n\n## Plain\n".to_string())
        .unwrap();
    let flags: Vec<(String, bool)> = doc
        .outline()
        .iter()
        .map(|n| (n.title.clone(), n.in_container))
        .collect();
    assert_eq!(
        flags,
        vec![
            (String::new(), false),
            ("Top".into(), false),
            ("In list".into(), true),
            ("In quote".into(), true),
            ("Plain".into(), false),
        ]
    );
}

// ── 5. RFC-078 §8: the neighbouring heading's container, the cost, and the exact menu ───────────────

/// The measured input: C's section ends where D's `##` begins, after the `> `, so promoting C (which
/// goes to the end of P) carried D's `> ` along, and D left its quote. Refused, nothing written.
#[test]
fn a_promote_that_would_take_the_next_heading_out_of_its_quote_is_refused() {
    let src = "# P
## C
text
> ## D
# Q
";
    refused_and_unchanged(src, "C", -1, StructuralEditError::UnsupportedHeadingStyle);
    assert_eq!(
        caps_of(src, "C").1,
        Capability::Disabled {
            reason: CapabilityReason::ListOrQuote
        },
        "the row says so too: it is the preflight's"
    );
    // The same for a list item.
    refused_and_unchanged(
        "# P
## C
text
- ## D
# Q
",
        "C",
        -1,
        StructuralEditError::UnsupportedHeadingStyle,
    );
    // D is not in the way where C stays in place (no following sibling), or where nothing follows.
    let (doc, r) = change(
        "# P
## C
text
> ## D
",
        "C",
        1,
    );
    assert_eq!(r, Ok(()), "{:?}", doc.source());
}

/// The other seam: the heading that follows the parent's section is where the section is spliced in.
#[test]
fn a_promote_that_would_be_spliced_in_before_a_heading_in_a_quote_is_refused() {
    let src = "# P
## C
### X
## S
> # Q
";
    refused_and_unchanged(src, "C", -1, StructuralEditError::UnsupportedHeadingStyle);
    // Without the quote it is a plain relocation, and is made.
    let (doc, r) = change(
        "# P
## C
### X
## S
# Q
",
        "C",
        -1,
    );
    assert_eq!(r, Ok(()), "{:?}", doc.source());
}

/// The capability costs the section and not the document: every row of a long document is asked, on every
/// revision. 20000 headings in one flat run, and in sections of ten; measured, with a bound that a
/// quadratic cost (a pass over the document for every row) would break by a wide margin.
#[test]
fn the_capability_of_every_row_is_linear_in_the_document() {
    let mut flat = String::new();
    let mut nested = String::new();
    for i in 0..20_000 {
        flat.push_str(&format!(
            "## S{i}

text

"
        ));
        if i % 10 == 0 {
            nested.push_str(&format!(
                "# T{i}

"
            ));
        }
        nested.push_str(&format!(
            "## S{i}

text

"
        ));
    }
    for (label, src) in [("flat", flat), ("nested", nested)] {
        let doc = Document::parse(src).unwrap();
        let started = std::time::Instant::now();
        let mut allowed = 0;
        for node in doc.outline().iter().filter(|n| !n.is_root()) {
            let c = markdown_node_capabilities(doc.outline(), doc.source(), node.id);
            allowed += usize::from(c.can_move_inside_previous.is_allowed())
                + usize::from(c.can_move_out_one_level.is_allowed());
        }
        let took = started.elapsed();
        assert!(allowed > 10_000, "{label}: {allowed}");
        assert!(
            took < std::time::Duration::from_secs(8),
            "{label}: the capability of {} rows took {took:?}",
            doc.outline().len()
        );
    }
}

/// One heading with `per` children, as many times as it takes to make 10 000 of them.
fn ten_thousand_children(per: usize) -> Document {
    let mut src = String::new();
    for i in 0..10_000 {
        if i % per == 0 {
            src.push_str("# T\n\n");
        }
        src.push_str("## S\n\ntext\n\n");
    }
    Document::parse(src).unwrap()
}

/// The time to ask every row, the best of three.
fn time_of_every_row(doc: &Document) -> std::time::Duration {
    (0..3)
        .map(|_| {
            let started = std::time::Instant::now();
            for node in doc.outline().iter().filter(|n| !n.is_root()) {
                std::hint::black_box(markdown_node_capabilities(
                    doc.outline(),
                    doc.source(),
                    node.id,
                ));
            }
            started.elapsed()
        })
        .min()
        .unwrap()
}

/// RFC-078 §9.2: a row's place among its siblings is known, not searched for. The same 10 000 rows
/// under one heading cost what they cost under a thousand headings; a search of the parent's children
/// for every row made the first about seven times the second.
#[test]
fn a_heading_with_ten_thousand_children_costs_what_its_rows_cost() {
    let wide = time_of_every_row(&ten_thousand_children(10_000));
    let grouped = time_of_every_row(&ten_thousand_children(10));
    assert!(
        wide < grouped * 3,
        "one heading with 10 000 children: {wide:?}; the same rows in tens: {grouped:?}"
    );
}
