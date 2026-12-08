//! RFC-090 §14.1: where a byte of an earlier revision is now. A node is found after a commit by where its
//! heading is, and this is the carrying.

use omriss_core::{ByteRange, Document};

const DOC: &str = "# One\n\nalpha\n\n# Two\n\nbeta\n";

fn heading_of(doc: &Document, title: &str) -> usize {
    doc.outline()
        .iter()
        .find(|n| n.title == title)
        .unwrap()
        .heading_range
        .start
}

fn replace(doc: &mut Document, start: usize, end: usize, with: &str) {
    let rev = doc.revision();
    doc.replace_range(ByteRange::new(start, end).unwrap(), with.to_string(), rev)
        .unwrap();
}

#[test]
fn no_edit_is_no_move() {
    let doc = Document::parse(DOC.to_string()).unwrap();
    let at = heading_of(&doc, "Two");
    assert_eq!(doc.map_offset_since(doc.revision(), at), Some(at));
}

#[test]
fn an_edit_before_moves_it_by_the_length_it_added_or_removed() {
    let mut doc = Document::parse(DOC.to_string()).unwrap();
    let (rev, two) = (doc.revision(), heading_of(&doc, "Two"));
    replace(&mut doc, 7, 7, "# Added\n\n");
    assert_eq!(doc.map_offset_since(rev, two), Some(two + 9));
    assert_eq!(heading_of(&doc, "Two"), two + 9);
    // And one that removes.
    let rev = doc.revision();
    let two = heading_of(&doc, "Two");
    replace(&mut doc, 7, 16, "");
    assert_eq!(doc.map_offset_since(rev, two), Some(two - 9));
}

/// Text inserted at the very byte: what was there is now after it.
#[test]
fn an_insertion_at_the_byte_moves_what_was_there_after_it() {
    let mut doc = Document::parse(DOC.to_string()).unwrap();
    let (rev, two) = (doc.revision(), heading_of(&doc, "Two"));
    replace(&mut doc, two, two, "# Typed\n\n");
    assert_eq!(doc.map_offset_since(rev, two), Some(two + 9));
    assert_eq!(heading_of(&doc, "Two"), two + 9);
}

#[test]
fn an_edit_after_does_not_move_it() {
    let mut doc = Document::parse(DOC.to_string()).unwrap();
    let (rev, two) = (doc.revision(), heading_of(&doc, "Two"));
    replace(&mut doc, DOC.len(), DOC.len(), "more\n");
    assert_eq!(doc.map_offset_since(rev, two), Some(two));
}

#[test]
fn an_edit_that_replaced_the_byte_cannot_say() {
    let mut doc = Document::parse(DOC.to_string()).unwrap();
    let (rev, two) = (doc.revision(), heading_of(&doc, "Two"));
    replace(&mut doc, two, two + 5, "```\n");
    assert_eq!(doc.map_offset_since(rev, two), None);
    // An edit that ends just before it does not replace it.
    let mut doc = Document::parse(DOC.to_string()).unwrap();
    let rev = doc.revision();
    replace(&mut doc, 7, two, "x\n");
    assert!(doc.map_offset_since(rev, two).is_some());
}

#[test]
fn edits_are_carried_one_after_another() {
    let mut doc = Document::parse(DOC.to_string()).unwrap();
    let (rev, two) = (doc.revision(), heading_of(&doc, "Two"));
    replace(&mut doc, 7, 7, "aaaa");
    replace(&mut doc, 0, 0, "bb");
    assert_eq!(doc.map_offset_since(rev, two), Some(two + 6));
}

/// An undo takes an edit away: the chain is broken, and the answer is "cannot say", never a wrong place.
#[test]
fn what_cannot_be_followed_is_not_guessed() {
    let mut doc = Document::parse(DOC.to_string()).unwrap();
    let (rev, two) = (doc.revision(), heading_of(&doc, "Two"));
    replace(&mut doc, 7, 7, "aaaa");
    doc.undo().unwrap();
    assert_eq!(doc.map_offset_since(rev, two), None);
    // A revision that is not this document's.
    let other = Document::parse("# x\n".to_string()).unwrap();
    assert_eq!(doc.map_offset_since(other.revision(), 0), None);
}
