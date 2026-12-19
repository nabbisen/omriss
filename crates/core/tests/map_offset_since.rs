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

/// An undo and a redo are changes like any other: what is outside them is still carried.
#[test]
fn undo_and_redo_are_followed() {
    let mut doc = Document::parse(DOC.to_string()).unwrap();
    let (rev, two) = (doc.revision(), heading_of(&doc, "Two"));
    replace(&mut doc, 7, 7, "aaaa");
    doc.undo().unwrap();
    assert_eq!(doc.map_offset_since(rev, two), Some(two));
    doc.redo().unwrap();
    assert_eq!(doc.map_offset_since(rev, two), Some(two + 4));
    // What an undo takes away cannot be placed.
    let mut doc = Document::parse(DOC.to_string()).unwrap();
    replace(&mut doc, 7, 7, "aaaa");
    let rev = doc.revision();
    doc.undo().unwrap();
    assert_eq!(doc.map_offset_since(rev, 8), None);
}

/// Only the latest changes are kept, and a revision the document never had is in none of them.
#[test]
fn what_is_no_longer_kept_cannot_say() {
    let mut doc = Document::parse(DOC.to_string()).unwrap();
    let rev = doc.revision();
    for _ in 0..100 {
        replace(&mut doc, 0, 0, "x");
    }
    assert_eq!(doc.map_offset_since(rev, 7), Some(107));
    replace(&mut doc, 0, 0, "x");
    assert_eq!(doc.map_offset_since(rev, 7), None);
    let never = omriss_core::DocumentRevision(doc.revision().0 + 5);
    assert_eq!(doc.map_offset_since(never, 0), None);
}

const FOUR: &str = "# A\n\n1\n\n# B\n\n2\n\n# C\n\n3\n\n# D\n\n4\n";

/// A move rewrites the two places and nothing else, and so does its undo (RFC-090 §15.3).
#[test]
fn what_a_move_did_not_rewrite_is_carried_across_it_and_its_undo() {
    let mut doc = Document::parse(FOUR.to_string()).unwrap();
    let rev = doc.revision();
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|t| heading_of(&doc, t));
    let id = |doc: &Document, t: &str| doc.outline().iter().find(|n| n.title == t).unwrap().id;
    let (moving, over) = (id(&doc, "C"), id(&doc, "B"));
    doc.move_section(moving, omriss_core::MoveTarget::Before(over), rev)
        .unwrap();
    assert_eq!(doc.map_offset_since(rev, a), Some(a));
    assert_eq!(doc.map_offset_since(rev, d), Some(d));
    assert_eq!(doc.map_offset_since(rev, b), None);
    assert_eq!(doc.map_offset_since(rev, c), None);
    let moved = doc.revision();
    doc.undo().unwrap();
    assert_eq!(doc.source(), FOUR);
    assert_eq!(doc.map_offset_since(moved, heading_of(&doc, "D")), Some(d));
}

/// A level change in place rewrites its section; one that sends the section on, up to the parent's end.
#[test]
fn what_a_level_change_did_not_rewrite_is_carried_across_it() {
    let src = "# P\n\n## C\n\n1\n\n## D\n\n2\n\n# Q\n\n3\n";
    let id = |doc: &Document, t: &str| doc.outline().iter().find(|n| n.title == t).unwrap().id;
    // `D` is the last child: it changes where it stands.
    let mut doc = Document::parse(src.to_string()).unwrap();
    let rev = doc.revision();
    let [c, d, q] = ["C", "D", "Q"].map(|t| heading_of(&doc, t));
    let at = id(&doc, "D");
    doc.promote_section(at, rev).unwrap();
    assert_eq!(doc.map_offset_since(rev, c), Some(c));
    assert_eq!(doc.map_offset_since(rev, d), None);
    assert_eq!(doc.map_offset_since(rev, q), Some(heading_of(&doc, "Q")));
    // `C` is sent past `D`, to the end of `P`.
    let mut doc = Document::parse(src.to_string()).unwrap();
    let rev = doc.revision();
    let at = id(&doc, "C");
    doc.promote_section(at, rev).unwrap();
    assert_eq!(doc.map_offset_since(rev, 0), Some(0));
    assert_eq!(doc.map_offset_since(rev, d), None);
    assert_eq!(doc.map_offset_since(rev, q), Some(heading_of(&doc, "Q")));
}

/// `map_start_since` (RFC-090 §16.3): text put in place of text that began at the byte starts there;
/// an insertion at the byte moves it, a removal from it or a replacement from before it cannot say.
#[test]
fn a_start_survives_what_begins_at_it_being_replaced() {
    let at = |edit: (usize, usize, &str)| {
        let mut doc = Document::parse("abcdef".to_string()).unwrap();
        let rev = doc.revision();
        replace(&mut doc, edit.0, edit.1, edit.2);
        (doc.map_start_since(rev, 2), doc.map_offset_since(rev, 2))
    };
    assert_eq!(at((2, 4, "xyz")), (Some(2), None), "replaced from the byte");
    assert_eq!(at((2, 2, "xy")), (Some(4), Some(4)), "inserted at it");
    assert_eq!(at((2, 4, "")), (None, None), "removed from it");
    assert_eq!(at((1, 4, "xy")), (None, None), "replaced from before it");
    assert_eq!(at((0, 2, "")), (Some(0), Some(0)), "removed before it");
    assert_eq!(at((3, 4, "xy")), (Some(2), Some(2)), "after it");
}

/// A move or a level change says where the heading it acted on starts afterwards.
#[test]
fn a_structural_edit_says_where_its_section_went() {
    use omriss_core::MoveTarget;
    let source = "# A\n\n## A1\n\nx\n\n## A2\n\ny\n\n# B\n\nb";
    let starts = |doc: &Document, title: &str| heading_of(doc, title);
    for (title, op) in [
        ("A", "down"),
        ("B", "up"),
        ("A1", "down"),
        ("A2", "up"),
        ("A1", "out"),
        ("A2", "in"),
    ] {
        let mut doc = Document::parse(source.to_string()).unwrap();
        let find = |doc: &Document, title: &str| {
            doc.outline().iter().find(|n| n.title == title).unwrap().id
        };
        let (id, rev) = (find(&doc, title), doc.revision());
        let other = match title {
            "A" => "B",
            "B" => "A",
            "A1" => "A2",
            _ => "A1",
        };
        let other = find(&doc, other);
        let result = match op {
            "down" => doc.move_section(id, MoveTarget::After(other), rev),
            "up" => doc.move_section(id, MoveTarget::Before(other), rev),
            "out" => doc.promote_section(id, rev),
            _ => doc.demote_section(id, rev),
        }
        .unwrap();
        assert_eq!(
            result.section_start,
            Some(starts(&doc, title)),
            "{title} {op}: {:?}",
            doc.source()
        );
    }
}

// RFC-090 §19: a move and a level change rewrite a span and keep most of it. `map_heading_since` follows what
// they kept, and its undo and its redo; `map_offset_since` still says nothing about a byte they rewrote.

/// The headings of `FOUR`, where each is now, by title.
fn all(doc: &Document, titles: [&str; 4]) -> [usize; 4] {
    titles.map(|t| heading_of(doc, t))
}

#[test]
fn a_move_keeps_every_section_it_went_past_and_every_one_it_moved_through_its_undo_and_redo() {
    let mut doc = Document::parse(FOUR.to_string()).unwrap();
    let rev = doc.revision();
    let before = all(&doc, ["A", "B", "C", "D"]);
    let id = |doc: &Document, t: &str| doc.outline().iter().find(|n| n.title == t).unwrap().id;
    let (moving, over) = (id(&doc, "C"), id(&doc, "B"));
    doc.move_section(moving, omriss_core::MoveTarget::Before(over), rev)
        .unwrap(); // A, C, B, D
    let after = all(&doc, ["A", "B", "C", "D"]);
    for (i, now) in after.iter().enumerate() {
        assert_eq!(
            doc.map_heading_since(rev, before[i], false),
            Some(*now),
            "heading {i}"
        );
    }
    // Back: the undone text is the original, and the headings of the moved text map to the originals.
    let moved = doc.revision();
    doc.undo().unwrap();
    assert_eq!(doc.source(), FOUR);
    for (i, was) in before.iter().enumerate() {
        assert_eq!(
            doc.map_heading_since(moved, after[i], false),
            Some(*was),
            "undo, heading {i}"
        );
        assert_eq!(
            doc.map_heading_since(rev, before[i], false),
            Some(*was),
            "both, heading {i}"
        );
    }
    let undone = doc.revision();
    doc.redo().unwrap();
    for (i, now) in after.iter().enumerate() {
        assert_eq!(
            doc.map_heading_since(undone, before[i], false),
            Some(*now),
            "redo, heading {i}"
        );
    }
    // The plain mapping is as it was: the rewritten places are not carried.
    assert_eq!(doc.map_offset_since(rev, before[1]), None);
    assert_eq!(doc.map_offset_since(rev, before[2]), None);
}

#[test]
fn a_move_down_keeps_the_sections_it_went_past_too() {
    let mut doc = Document::parse(FOUR.to_string()).unwrap();
    let rev = doc.revision();
    let before = all(&doc, ["A", "B", "C", "D"]);
    let id = |doc: &Document, t: &str| doc.outline().iter().find(|n| n.title == t).unwrap().id;
    let (moving, past) = (id(&doc, "B"), id(&doc, "C"));
    doc.move_section(moving, omriss_core::MoveTarget::After(past), rev)
        .unwrap(); // A, C, B, D
    let after = all(&doc, ["A", "B", "C", "D"]);
    for (i, now) in after.iter().enumerate() {
        assert_eq!(
            doc.map_heading_since(rev, before[i], false),
            Some(*now),
            "heading {i}"
        );
    }
}

#[test]
fn a_level_change_keeps_the_headings_of_its_section_and_its_children() {
    let src = "# P\n\n## C\n\n1\n\n### G\n\n2\n\n## D\n\n3\n\n# Q\n\n4\n";
    let id = |doc: &Document, t: &str| doc.outline().iter().find(|n| n.title == t).unwrap().id;
    for (title, delta_up) in [("C", true), ("D", true), ("C", false)] {
        let mut doc = Document::parse(src.to_string()).unwrap();
        let rev = doc.revision();
        let titles = ["P", "C", "G", "D", "Q"];
        let before = titles.map(|t| heading_of(&doc, t));
        let at = id(&doc, title);
        if delta_up {
            doc.promote_section(at, rev).unwrap();
        } else {
            doc.demote_section(at, rev)
                .unwrap_or_else(|_| panic!("demote {title}"));
        }
        let after = titles.map(|t| heading_of(&doc, t));
        for (i, t) in titles.iter().enumerate() {
            assert_eq!(
                doc.map_heading_since(rev, before[i], false),
                Some(after[i]),
                "{title} {}: heading {t}",
                if delta_up { "promoted" } else { "demoted" }
            );
        }
        let changed = doc.revision();
        doc.undo().unwrap();
        for (i, t) in titles.iter().enumerate() {
            assert_eq!(
                doc.map_heading_since(changed, after[i], false),
                Some(before[i]),
                "undo, heading {t}"
            );
        }
    }
}

/// A heading the change removed cannot be said, move or no move.
#[test]
fn a_heading_a_delete_removed_is_not_found_and_the_ones_after_it_are() {
    let mut doc = Document::parse(FOUR.to_string()).unwrap();
    let rev = doc.revision();
    let [_, b, c, d] = ["A", "B", "C", "D"].map(|t| heading_of(&doc, t));
    let id = doc.outline().iter().find(|n| n.title == "B").unwrap().id;
    doc.delete_section(id, rev).unwrap();
    assert_eq!(doc.map_heading_since(rev, b, false), None);
    assert_eq!(
        doc.map_heading_since(rev, c, false),
        Some(heading_of(&doc, "C"))
    );
    assert_eq!(
        doc.map_heading_since(rev, d, false),
        Some(heading_of(&doc, "D"))
    );
}

/// Not only the headings: every byte of what a level change kept, the text after its last edit included.
#[test]
fn every_byte_a_level_change_kept_is_carried_to_where_it_is() {
    let src =
        "# P\n\n## C\n\nbody of C\n\n### G\n\nbody of G\n\n## D\n\nbody of D\n\n# Q\n\nbody of Q\n";
    for (title, up) in [("C", true), ("D", true), ("C", false), ("G", true)] {
        let mut doc = Document::parse(src.to_string()).unwrap();
        let rev = doc.revision();
        let at = doc.outline().iter().find(|n| n.title == title).unwrap().id;
        if up {
            doc.promote_section(at, rev).unwrap();
        } else {
            doc.demote_section(at, rev).unwrap();
        }
        for word in ["body of C", "body of G", "body of D", "body of Q"] {
            let from = src.find(word).unwrap();
            let to = doc.source().find(word).unwrap();
            for k in 0..word.len() {
                assert_eq!(
                    doc.map_heading_since(rev, from + k, false),
                    Some(to + k),
                    "{title} {up}: byte {k} of {word:?}"
                );
            }
        }
    }
}
