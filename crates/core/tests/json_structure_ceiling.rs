//! RFC-068 §11: a JSON document with more than `MAX_STRUCTURE_NODES` values is not built into a
//! structure. The scanner stops counting at the limit, and the adapter says `TooLarge` (not a
//! syntax error: the file may be valid). A file at the limit is still built.

use omriss_core::{
    DocumentFormatAdapter, DocumentRevision, JsonAdapter, MAX_STRUCTURE_NODES, StructureErrorKind,
};

/// `[1,1,1,…]` with `items` items: `items + 1` values.
fn tiny_array(items: usize) -> String {
    let mut s = String::with_capacity(items * 2 + 2);
    s.push('[');
    for i in 0..items {
        if i > 0 {
            s.push(',');
        }
        s.push('1');
    }
    s.push(']');
    s
}

fn build(source: &str) -> Result<usize, StructureErrorKind> {
    JsonAdapter
        .build_structure(source, DocumentRevision::INITIAL)
        .map(|s| s.nodes.len())
        .map_err(|e| e.kind)
}

#[test]
fn the_limit_is_a_million() {
    assert_eq!(MAX_STRUCTURE_NODES, 1_000_000);
}

#[test]
fn a_document_over_the_limit_is_too_large_not_invalid() {
    // 1,000,001 tiny values: the array and 1,000,000 numbers.
    let over = tiny_array(MAX_STRUCTURE_NODES);
    assert_eq!(build(&over), Err(StructureErrorKind::TooLarge));
}

#[test]
fn a_document_at_the_limit_is_still_built() {
    // The array and 999,999 numbers: exactly the limit.
    let at = tiny_array(MAX_STRUCTURE_NODES - 1);
    assert!(build(&at).is_ok(), "the limit itself is allowed");
}

#[test]
fn an_invalid_document_is_still_a_syntax_error_however_large() {
    let mut broken = tiny_array(10);
    broken.pop();
    assert_eq!(build(&broken), Err(StructureErrorKind::InvalidSyntax));
    // A syntax error before the limit is reached is reported as one.
    let early = format!("[1,,{}", "1,".repeat(MAX_STRUCTURE_NODES));
    assert_eq!(build(&early), Err(StructureErrorKind::InvalidSyntax));
}

#[test]
fn an_object_counts_its_values_and_not_its_keys() {
    // 1,000,000 members, each with a value: 1,000,001 values with the object. A key is not a
    // value of its own: it is part of its member's node.
    let mut obj = String::from("{");
    for i in 0..MAX_STRUCTURE_NODES {
        if i > 0 {
            obj.push(',');
        }
        obj.push_str(&format!("\"k{i}\":1"));
    }
    obj.push('}');
    assert_eq!(build(&obj), Err(StructureErrorKind::TooLarge));
}
