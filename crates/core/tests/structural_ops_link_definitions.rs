//! RFC-078 §9.1: a change that moves text never changes where a link reference label leads. The first
//! definition of a label wins, so moving the second one before it would send every `[x]` elsewhere.

use omriss_core::formats::structure::{
    Capability, CapabilityReason, NodeCapabilities, markdown_exact_capabilities,
    markdown_node_capabilities,
};
use omriss_core::{Document, MoveTarget, NodeId, StructuralEditError};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Up,
    Down,
    Out,
    In,
}

fn id_of(doc: &Document, title: &str) -> NodeId {
    doc.outline()
        .iter()
        .find(|n| n.title == title)
        .unwrap_or_else(|| panic!("no node titled {title:?}"))
        .id
}

fn sibling(doc: &Document, id: NodeId, by: isize) -> NodeId {
    let node = doc.outline().node(id).unwrap();
    let parent = doc.outline().node(node.parent_id.unwrap()).unwrap();
    parent.children[node.ordinal.checked_add_signed(by).unwrap()]
}

fn run(src: &str, title: &str, op: Op) -> (Document, Result<(), StructuralEditError>) {
    let mut doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, title);
    let rev = doc.revision();
    let r = match op {
        Op::Up => {
            let target = MoveTarget::Before(sibling(&doc, id, -1));
            doc.move_section(id, target, rev).map(|_| ())
        }
        Op::Down => {
            let target = MoveTarget::After(sibling(&doc, id, 1));
            doc.move_section(id, target, rev).map(|_| ())
        }
        Op::Out => doc.promote_section(id, rev).map(|_| ()),
        Op::In => doc.demote_section(id, rev).map(|_| ()),
    };
    (doc, r)
}

fn row_and_menu(src: &str, title: &str, op: Op) -> (Capability, Capability) {
    let doc = Document::parse(src.to_string()).unwrap();
    let id = id_of(&doc, title);
    let row = markdown_node_capabilities(doc.outline(), doc.source(), id);
    let menu = markdown_exact_capabilities(doc.outline(), doc.source(), id, &row);
    let pick = |c: &NodeCapabilities| match op {
        Op::Up => c.can_move_up.clone(),
        Op::Down => c.can_move_down.clone(),
        Op::Out => c.can_move_out_one_level.clone(),
        Op::In => c.can_move_inside_previous.clone(),
    };
    (pick(&row), pick(&menu))
}

const REFUSED: Capability = Capability::Disabled {
    reason: CapabilityReason::ReadsDifferently,
};

/// Refused, with nothing written; and the open menu does not offer it, though the row (which cannot
/// tell) does.
#[track_caller]
fn refused(src: &str, title: &str, op: Op) {
    let (doc, r) = run(src, title, op);
    assert_eq!(
        r,
        Err(StructuralEditError::ReadsDifferently),
        "{op:?} {src:?}"
    );
    assert_eq!(doc.source(), src, "a refusal writes nothing");
    assert!(!doc.can_undo());
    let (row, menu) = row_and_menu(src, title, op);
    assert_eq!(row, Capability::Allowed, "{op:?} {src:?}");
    assert_eq!(menu, REFUSED, "{op:?} {src:?}");
}

#[track_caller]
fn made(src: &str, title: &str, op: Op) {
    let (doc, r) = run(src, title, op);
    assert_eq!(r, Ok(()), "{op:?} {src:?}");
    assert_ne!(doc.source(), src);
    let (_, menu) = row_and_menu(src, title, op);
    assert_eq!(menu, Capability::Allowed, "{op:?} {src:?}");
}

/// The case of the decision: promoting `C` sends it after `D`, so `D`'s definition comes first.
#[test]
fn moving_a_section_out_past_a_second_definition_is_refused() {
    refused(
        "# P\n## C\n[x]: /c\n## D\n[x]: /d\nsee [x]\n# Q\n",
        "C",
        Op::Out,
    );
}

const TWO: &str = "# P\n\n## C\n\n[x]: /c\n\n## D\n\n[x]: /d\n\nsee [x]\n";

#[test]
fn moving_up_and_moving_down_are_refused_the_same_way() {
    refused(TWO, "D", Op::Up);
    refused(TWO, "C", Op::Down);
}

#[test]
fn the_same_with_crlf_line_ends() {
    refused(&TWO.replace('\n', "\r\n"), "D", Op::Up);
}

/// A definition behind a quote is a definition, and a label is the same one in any case.
#[test]
fn a_definition_in_a_quote_and_a_label_in_another_case_count() {
    refused(
        "# P\n\n## C\n\n> [Name]: /c\n\n## D\n\n[name]: /d\n\nsee [NAME]\n",
        "D",
        Op::Up,
    );
}

#[test]
fn a_move_that_changes_no_destination_is_made() {
    // The same destination twice: whichever comes first, `[x]` leads to the same place.
    made(
        "# P\n\n## C\n\n[x]: /same\n\n## D\n\n[X]: /same\n\nsee [x]\n",
        "D",
        Op::Up,
    );
    // Different labels may be put in any order.
    made(
        "# P\n\n## C\n\n[a]: /a\n\n## D\n\n[b]: /b\n\nsee [a] [b]\n",
        "D",
        Op::Up,
    );
    // A definition written once goes where its section goes.
    made("# P\n\n## C\n\n[x]: /c\n\n## D\n\nsee [x]\n", "D", Op::Up);
}

/// What only looks like a definition is not one: in code it is text.
#[test]
fn a_definition_written_in_code_does_not_count() {
    made(
        "# P\n\n## C\n\n```\n[x]: /c\n```\n\n## D\n\n[x]: /d\n\nsee [x]\n",
        "D",
        Op::Up,
    );
}

/// A level change in place moves no text.
#[test]
fn a_level_change_in_place_keeps_every_destination() {
    made(TWO, "D", Op::In);
    made(TWO, "D", Op::Out);
}
