//! RFC-092 §8 Level 1: `Document::move_section_to` over generated documents, for **every** (source section S, target
//! section T, position) of each one.
//!
//! The documents have ATX and setext headings (setext at levels 1 and 2 only), headings in a block quote and in a
//! list item, duplicate link reference definitions (the first one wins), and LF, CRLF and lone-CR line ends, with
//! and without a final line end.
//!
//! The model below is written from RFC-092 §3 and §4, not from the code: it works from the generator's own list of
//! headings (their levels and containers are known, not read back from the outline under test), says what the
//! outline must be after a drop, which drops are no change, and which are refused for a reason that is
//! decidable from levels alone. Then, for each drop:
//!
//! 1. the dry run and the operation agree, in every answer and every refusal;
//! 2. a refusal writes nothing: the text, the revision and the history are as they were;
//! 3. a drop that leaves S where it is, at its level, is `NoChange` and writes nothing, and no other drop is;
//! 4. a refusal that levels alone decide (a level beyond 1 or 6, a setext heading beyond two levels, S dropped on
//!    itself or inside its own subtree) is made with its reason, and in a document with no list, no quote and no
//!    duplicate definition no other refusal is made;
//! 5. a drop that is made reads as the intended outline (same headings, titles, containers, the intended order
//!    and levels), and every link reference label leads where it did;
//! 6. one undo restores the exact bytes and leaves nothing more to undo, and one redo makes the same text again.

use std::collections::BTreeMap;

use omriss_core::{
    Document, DropEffect, DropOutcome, DropPosition, NodeId, Outline, StructuralEditError,
    move_section_to_dry_run,
};
use proptest::prelude::*;
use pulldown_cmark::{Options, Parser};

// ── the documents ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Container {
    None,
    Quote,
    List,
}

#[derive(Debug, Clone)]
struct Heading {
    level: u8,
    setext: bool,
    container: Container,
    title: String,
    /// Lines of body after the heading.
    body: Vec<Body>,
    blank_before: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Body {
    Text,
    Blank,
    /// `[a]: /one` and its duplicate `[a]: /two`, and a `[b]: /b`.
    DefA1,
    DefA2,
    DefB,
    UseA,
}

#[derive(Debug, Clone)]
struct Doc {
    headings: Vec<Heading>,
    preamble: Vec<Body>,
    newline: &'static str,
    final_newline: bool,
}

fn body_strategy() -> impl Strategy<Value = Body> {
    prop_oneof![
        4 => Just(Body::Text),
        2 => Just(Body::Blank),
        2 => Just(Body::DefA1),
        2 => Just(Body::DefA2),
        1 => Just(Body::DefB),
        2 => Just(Body::UseA),
    ]
}

fn heading_strategy(index: usize, containers: bool, defs: bool) -> impl Strategy<Value = Heading> {
    let container = if containers {
        prop_oneof![
            6 => Just(Container::None),
            1 => Just(Container::Quote),
            1 => Just(Container::List),
        ]
        .boxed()
    } else {
        Just(Container::None).boxed()
    };
    let body = if defs {
        proptest::collection::vec(body_strategy(), 0..4).boxed()
    } else {
        proptest::collection::vec(prop_oneof![Just(Body::Text), Just(Body::Blank)], 0..3).boxed()
    };
    (1..=6u8, any::<bool>(), container, body, any::<bool>()).prop_map(
        move |(level, setext, container, body, blank_before)| Heading {
            level,
            // Setext has two levels, and no container here (its underline would need the prefix too).
            setext: setext && level <= 2 && container == Container::None,
            container,
            title: format!("T{index}"),
            body,
            blank_before,
        },
    )
}

fn doc_strategy(containers: bool, defs: bool) -> impl Strategy<Value = Doc> {
    (1..=6usize).prop_flat_map(move |n| {
        (
            (0..n)
                .map(|i| heading_strategy(i, containers, defs))
                .collect::<Vec<_>>(),
            prop_oneof![Just("\n"), Just("\r\n"), Just("\r")],
            any::<bool>(),
            proptest::collection::vec(body_strategy(), 0..2),
        )
            .prop_map(move |(headings, newline, final_newline, preamble)| Doc {
                headings,
                preamble: if defs { preamble } else { Vec::new() },
                newline,
                final_newline,
            })
    })
}

fn body_line(b: Body) -> &'static str {
    match b {
        Body::Text => "some text",
        Body::Blank => "",
        Body::DefA1 => "[a]: /one",
        Body::DefA2 => "[a]: /two",
        Body::DefB => "[b]: /b",
        Body::UseA => "see [a] and [b]",
    }
}

fn render(doc: &Doc) -> String {
    let nl = doc.newline;
    let mut lines: Vec<String> = Vec::new();
    for b in &doc.preamble {
        lines.push(body_line(*b).to_string());
    }
    for (i, h) in doc.headings.iter().enumerate() {
        // A setext title must not join the paragraph before it, and a quote or a list item ends at a blank line.
        let needs_blank = h.setext || (i > 0 && doc.headings[i - 1].container != Container::None);
        if (h.blank_before || needs_blank) && lines.last().is_some_and(|l| !l.is_empty()) {
            lines.push(String::new());
        }
        if h.setext {
            lines.push(h.title.clone());
            lines.push(if h.level == 1 { "===" } else { "---" }.to_string());
        } else {
            let hashes = "#".repeat(h.level as usize);
            lines.push(match h.container {
                Container::None => format!("{hashes} {}", h.title),
                Container::Quote => format!("> {hashes} {}", h.title),
                Container::List => format!("- {hashes} {}", h.title),
            });
        }
        if h.container != Container::None {
            lines.push(String::new());
        }
        for b in &h.body {
            lines.push(body_line(*b).to_string());
        }
    }
    let mut out = lines.join(nl);
    if doc.final_newline && !out.is_empty() {
        out.push_str(nl);
    }
    out
}

// ── the model, from RFC-092 §3 and §4 ──────────────────────────────────────────────

/// What the model says of one drop: from the generator's headings alone.
#[derive(Debug, PartialEq, Eq)]
enum Model {
    /// Refused for a reason the levels decide.
    Refused(StructuralEditError),
    NoChange,
    /// The intended outline: (level, title, container) in order.
    Moves(Vec<(u8, String, Container)>),
}

fn subtree_len(rows: &[(u8, Container)], from: usize) -> usize {
    1 + rows[from + 1..]
        .iter()
        .take_while(|r| r.0 > rows[from].0)
        .count()
}

fn model(doc: &Doc, s: usize, t: usize, pos: DropPosition) -> Model {
    let rows: Vec<(u8, Container)> = doc
        .headings
        .iter()
        .map(|h| (h.level, h.container))
        .collect();
    if s == t {
        return Model::Refused(StructuralEditError::CannotMoveSelf);
    }
    let s_len = subtree_len(&rows, s);
    if t > s && t < s + s_len {
        return Model::Refused(StructuralEditError::CannotMoveIntoDescendant);
    }
    let t_level = rows[t].0 as i8;
    let new_level = t_level + i8::from(pos == DropPosition::Into);
    let delta = new_level - rows[s].0 as i8;
    // The headings that stay, in order, and where S goes among them.
    let rest: Vec<usize> = (0..rows.len())
        .filter(|i| *i < s || *i >= s + s_len)
        .collect();
    let at = match pos {
        DropPosition::Before => rest.iter().position(|i| *i == t).unwrap(),
        DropPosition::After | DropPosition::Into => {
            let end = t + subtree_len(&rows, t);
            // After the last heading of T's section that stays.
            rest.iter().filter(|i| **i < end).count()
        }
    };
    if at == s && delta == 0 {
        return Model::NoChange;
    }
    let sub: Vec<usize> = (s..s + s_len).collect();
    for i in &sub {
        let l = doc.headings[*i].level as i8 + delta;
        if !(1..=6).contains(&l) {
            return Model::Refused(StructuralEditError::InvalidLevel);
        }
        if doc.headings[*i].setext && l > 2 {
            return Model::Refused(StructuralEditError::SetextHasTwoLevels);
        }
    }
    let row = |i: usize, shift: i8| {
        (
            (doc.headings[i].level as i8 + shift) as u8,
            doc.headings[i].title.clone(),
            doc.headings[i].container,
        )
    };
    let mut out: Vec<(u8, String, Container)> = rest[..at].iter().map(|i| row(*i, 0)).collect();
    out.extend(sub.iter().map(|i| row(*i, delta)));
    out.extend(rest[at..].iter().map(|i| row(*i, 0)));
    Model::Moves(out)
}

// ── reading the result ──────────────────────────────────────────────────────────────

fn rows_of(outline: &Outline) -> Vec<(u8, String, Container)> {
    outline
        .iter()
        .filter(|n| !n.is_root())
        .map(|n| {
            // Only the quote/list distinction is lost: the outline knows "in a container".
            (
                n.level.unwrap().as_u8(),
                n.title.clone(),
                if n.in_container {
                    Container::Quote
                } else {
                    Container::None
                },
            )
        })
        .collect()
}

/// The container column as the outline can tell it: in one, or not.
fn flat(rows: Vec<(u8, String, Container)>) -> Vec<(u8, String, bool)> {
    rows.into_iter()
        .map(|(l, t, c)| (l, t, c != Container::None))
        .collect()
}

fn destinations(source: &str) -> BTreeMap<String, String> {
    let options = Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS
        | Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS;
    Parser::new_ext(source, options)
        .reference_definitions()
        .iter()
        .map(|(l, d)| (l.to_lowercase(), d.dest.to_string()))
        .collect()
}

/// The id of the n-th heading (document order) of a fresh parse.
fn ids(doc: &Document) -> Vec<NodeId> {
    doc.outline()
        .iter()
        .filter(|n| !n.is_root())
        .map(|n| n.id)
        .collect()
}

// ── the property ──────────────────────────────────────────────────────────────────

/// What the drops of the documents were, so that a green run says what it covered (a property that has only ever been
/// green is no better than one that is wrong, RFC-066).
#[derive(Debug, Default)]
struct Stats {
    moved: usize,
    moved_setext_source: usize,
    moved_setext_made_atx_neighbors: usize,
    moved_into: usize,
    moved_deeper: usize,
    moved_shallower: usize,
    moved_crlf: usize,
    moved_lone_cr: usize,
    moved_no_final_newline: usize,
    moved_with_a_subtree: usize,
    moved_in_a_document_with_definitions: usize,
    moved_in_a_document_with_containers: usize,
    no_change: usize,
    refused_self: usize,
    refused_descendant: usize,
    refused_level: usize,
    refused_setext: usize,
    refused_unsupported: usize,
    refused_reads_differently: usize,
}

/// Checks every drop of every section of `doc` on every other, in the three places.
fn check_every_drop(doc: &Doc, stats: &mut Stats) -> Result<(), TestCaseError> {
    let source = render(doc);
    let parsed = Document::parse(source.clone()).unwrap();
    let node_ids = ids(&parsed);
    prop_assert_eq!(
        node_ids.len(),
        doc.headings.len(),
        "the generator and the parser disagree on the headings of {:?}",
        source
    );
    // The generator's own headings are what the outline reads: levels, titles and containers.
    let read = flat(rows_of(parsed.outline()));
    let made: Vec<(u8, String, bool)> = doc
        .headings
        .iter()
        .map(|h| (h.level, h.title.clone(), h.container != Container::None))
        .collect();
    prop_assert_eq!(&read, &made, "{:?}", source);

    let has_containers = doc.headings.iter().any(|h| h.container != Container::None);
    let has_duplicate_definitions = doc
        .preamble
        .iter()
        .chain(doc.headings.iter().flat_map(|h| h.body.iter()))
        .filter(|b| matches!(b, Body::DefA1 | Body::DefA2))
        .count()
        >= 2;

    for s in 0..node_ids.len() {
        for t in 0..node_ids.len() {
            for pos in [
                DropPosition::Before,
                DropPosition::After,
                DropPosition::Into,
            ] {
                let ctx = format!(
                    "{source:?}: {} → {} {pos:?}",
                    doc.headings[s].title, doc.headings[t].title
                );
                let mut d = Document::parse(source.clone()).unwrap();
                let rev = d.revision();
                let dry =
                    move_section_to_dry_run(d.outline(), d.source(), node_ids[s], node_ids[t], pos);
                let done = d.move_section_to(node_ids[s], node_ids[t], pos, rev);
                let expect = model(doc, s, t, pos);

                // 1. the dry run and the operation agree
                match (&dry, &done) {
                    (Ok(DropEffect::NoChange), Ok(DropOutcome::NoChange))
                    | (Ok(DropEffect::Moves), Ok(DropOutcome::Moved(_))) => {}
                    (Err(a), Err(b)) => prop_assert_eq!(a, b, "{}", ctx),
                    _ => prop_assert!(
                        false,
                        "the dry run says {:?}, the operation {:?}: {}",
                        dry,
                        done,
                        ctx
                    ),
                }

                match &done {
                    Err(error) => {
                        match error {
                            StructuralEditError::CannotMoveSelf => stats.refused_self += 1,
                            StructuralEditError::CannotMoveIntoDescendant => {
                                stats.refused_descendant += 1
                            }
                            StructuralEditError::InvalidLevel => stats.refused_level += 1,
                            StructuralEditError::SetextHasTwoLevels => stats.refused_setext += 1,
                            StructuralEditError::UnsupportedHeadingStyle => {
                                stats.refused_unsupported += 1
                            }
                            StructuralEditError::ReadsDifferently => {
                                stats.refused_reads_differently += 1
                            }
                            _ => {}
                        }
                        // 2. a refusal writes nothing
                        prop_assert_eq!(d.source(), source.as_str(), "{}", ctx);
                        prop_assert_eq!(d.revision(), rev, "{}", ctx);
                        prop_assert!(!d.can_undo(), "{}", ctx);
                        // 4. the reasons the levels decide are made; no other without a list, a quote or a duplicate
                        match &expect {
                            Model::Refused(want) => {
                                // What is decided before a list or a quote is looked at is made as it is; in a
                                // document with one, the preflight may say so first.
                                let in_a_container = has_containers
                                    && error == &StructuralEditError::UnsupportedHeadingStyle
                                    && !matches!(
                                        want,
                                        StructuralEditError::CannotMoveSelf
                                            | StructuralEditError::CannotMoveIntoDescendant
                                    );
                                prop_assert!(
                                    error == want || in_a_container,
                                    "{:?}, wanted {:?}: {}",
                                    error,
                                    want,
                                    ctx
                                );
                            }
                            _ => {
                                let allowed = match error {
                                    StructuralEditError::UnsupportedHeadingStyle => has_containers,
                                    StructuralEditError::ReadsDifferently => {
                                        has_containers || has_duplicate_definitions
                                    }
                                    _ => false,
                                };
                                prop_assert!(
                                    allowed,
                                    "{:?} is refused without a reason in the document: {}",
                                    error,
                                    ctx
                                );
                            }
                        }
                    }
                    Ok(DropOutcome::NoChange) => {
                        stats.no_change += 1;
                        // 3. no change writes nothing
                        prop_assert_eq!(&expect, &Model::NoChange, "{}", ctx);
                        prop_assert_eq!(d.source(), source.as_str(), "{}", ctx);
                        prop_assert_eq!(d.revision(), rev, "{}", ctx);
                        prop_assert!(!d.can_undo(), "{}", ctx);
                    }
                    Ok(DropOutcome::Moved(_)) => {
                        let Model::Moves(intended) = &expect else {
                            prop_assert!(false, "made, but the model says {:?}: {}", expect, ctx);
                            unreachable!()
                        };
                        stats.moved += 1;
                        let (hs, ht) = (&doc.headings[s], &doc.headings[t]);
                        let new_level = ht.level as i8 + i8::from(pos == DropPosition::Into);
                        stats.moved_setext_source += usize::from(hs.setext);
                        stats.moved_setext_made_atx_neighbors +=
                            usize::from(hs.setext && new_level != hs.level as i8);
                        stats.moved_into += usize::from(pos == DropPosition::Into);
                        stats.moved_deeper += usize::from(new_level > hs.level as i8);
                        stats.moved_shallower += usize::from(new_level < hs.level as i8);
                        stats.moved_crlf += usize::from(doc.newline == "\r\n");
                        stats.moved_lone_cr += usize::from(doc.newline == "\r");
                        stats.moved_no_final_newline += usize::from(!doc.final_newline);
                        stats.moved_with_a_subtree += usize::from(
                            doc.headings[s + 1..]
                                .first()
                                .is_some_and(|n| n.level > hs.level),
                        );
                        stats.moved_in_a_document_with_definitions +=
                            usize::from(has_duplicate_definitions);
                        stats.moved_in_a_document_with_containers += usize::from(has_containers);
                        // 5. it reads as intended; every link label leads where it did
                        let after = flat(rows_of(d.outline()));
                        prop_assert_eq!(&after, &flat(intended.clone()), "{}", ctx);
                        prop_assert_eq!(destinations(d.source()), destinations(&source), "{}", ctx);
                        // …and the bytes that are not a heading's marker are the ones there were.
                        prop_assert_eq!(
                            lines_but_markers(d.source()),
                            lines_but_markers(&source),
                            "{}",
                            ctx
                        );
                        // …and a view on any section is found again: where its heading was, carried across the drop,
                        // is where that heading is now (RFC-090 §14.1, §19; the late typing and the Map's selection).
                        for (i, h) in doc.headings.iter().enumerate() {
                            let was = parsed
                                .outline()
                                .node(node_ids[i])
                                .unwrap()
                                .heading_range
                                .start;
                            let now = d
                                .outline()
                                .iter()
                                .find(|n| n.title == h.title)
                                .unwrap()
                                .heading_range
                                .start;
                            prop_assert_eq!(
                                d.map_heading_since(rev, was, false),
                                Some(now),
                                "{} carried: {}",
                                h.title,
                                ctx
                            );
                        }
                        let moved_text = d.source().to_string();
                        // 6. one undo, exactly; one redo
                        d.undo().unwrap();
                        prop_assert_eq!(d.source(), source.as_str(), "{}", ctx);
                        prop_assert!(!d.can_undo(), "one undo step, and no more: {}", ctx);
                        d.redo().unwrap();
                        prop_assert_eq!(d.source(), moved_text.as_str(), "{}", ctx);
                    }
                }
            }
        }
    }
    Ok(())
}

/// The lines of `s` that are not a heading's own marker, whatever their line end: a heading line without its
/// container prefix and `#` run, a setext underline dropped, blank lines dropped, sorted. A drop changes these
/// marks and moves lines; it never changes, adds or loses any other line (RFC-092 §3: the bytes are preserved).
fn lines_but_markers(s: &str) -> Vec<String> {
    let mut lines: Vec<String> = s
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
        .map(|l| {
            let l = l
                .strip_prefix("> ")
                .or_else(|| l.strip_prefix("- "))
                .unwrap_or(l);
            let hashes = l.chars().take_while(|c| *c == '#').count();
            match (hashes, l[hashes..].strip_prefix(' ')) {
                (1..=6, Some(rest)) => rest.to_string(),
                _ => l.to_string(),
            }
        })
        .filter(|l| !l.is_empty() && !l.chars().all(|c| c == '=' || c == '-'))
        .collect();
    lines.sort();
    lines
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 300, ..ProptestConfig::default() })]

    /// Plain documents: ATX and setext headings, all levels, no list, no quote, no definition. Nothing is refused
    /// but what the levels decide.
    #[test]
    fn every_drop_of_a_plain_document(doc in doc_strategy(false, false)) {
        check_every_drop(&doc, &mut Stats::default())?;
    }

    /// Documents with duplicate link reference definitions: a drop that would make `[a]` lead elsewhere is refused.
    #[test]
    fn every_drop_with_duplicate_definitions(doc in doc_strategy(false, true)) {
        check_every_drop(&doc, &mut Stats::default())?;
    }

    /// Documents with headings in a quote and in a list item.
    #[test]
    fn every_drop_with_containers(doc in doc_strategy(true, true)) {
        check_every_drop(&doc, &mut Stats::default())?;
    }
}

/// The generators reach every outcome the properties claim to check: a made drop of every kind (setext, `Into`,
/// deeper, shallower, CRLF, lone CR, no final line end, a subtree, with definitions, with containers), a drop that is
/// no change, and every refusal.
#[test]
fn the_generated_documents_reach_every_kind_of_drop() {
    use proptest::strategy::ValueTree;
    use proptest::test_runner::{Config, TestRunner};
    let mut runner = TestRunner::new(Config::default());
    let mut stats = Stats::default();
    for (containers, defs) in [(false, false), (false, true), (true, true)] {
        let strategy = doc_strategy(containers, defs);
        for _ in 0..400 {
            let doc = strategy.new_tree(&mut runner).unwrap().current();
            check_every_drop(&doc, &mut stats).unwrap();
        }
    }
    eprintln!("{stats:#?}");
    for (what, n) in [
        ("made", stats.moved),
        ("made, a setext heading dragged", stats.moved_setext_source),
        (
            "made, a setext heading at another level",
            stats.moved_setext_made_atx_neighbors,
        ),
        ("made, Into", stats.moved_into),
        ("made, deeper", stats.moved_deeper),
        ("made, shallower", stats.moved_shallower),
        ("made, CRLF", stats.moved_crlf),
        ("made, lone CR", stats.moved_lone_cr),
        ("made, no final line end", stats.moved_no_final_newline),
        (
            "made, with a subtree under the section",
            stats.moved_with_a_subtree,
        ),
        (
            "made, with duplicate definitions",
            stats.moved_in_a_document_with_definitions,
        ),
        (
            "made, with a list or a quote",
            stats.moved_in_a_document_with_containers,
        ),
        ("no change", stats.no_change),
        ("refused, itself", stats.refused_self),
        ("refused, inside its own subtree", stats.refused_descendant),
        ("refused, a level limit", stats.refused_level),
        ("refused, setext beyond two levels", stats.refused_setext),
        ("refused, a list or quote", stats.refused_unsupported),
        (
            "refused, reads differently",
            stats.refused_reads_differently,
        ),
    ] {
        assert!(n >= 20, "the generators reached {what} only {n} times");
    }
}
