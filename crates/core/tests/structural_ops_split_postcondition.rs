//! 0.18.0 E.2: an insertion that would not produce exactly its section is refused with
//! `UnsafePreservation`, and nothing changes: not the text, the revision or the history.

use omriss_core::{Document, HeadingLevel, NodeId, StructuralEditError};

fn doc(md: &str) -> Document {
    Document::parse(md.to_string()).unwrap()
}

/// What the add commands do: append at the end of the whole document.
fn append(d: &mut Document, title: &str) -> Result<(), StructuralEditError> {
    let root = d.outline().root_id();
    let node = d.outline().node(root).unwrap();
    let at = node.full_range.end - node.body_range.start;
    let rev = d.revision();
    d.split_section(root, at, title, HeadingLevel::H1, rev)
        .map(|_| ())
}

fn titled(d: &Document, title: &str) -> NodeId {
    d.outline().iter().find(|n| n.title == title).unwrap().id
}

fn titles(d: &Document) -> Vec<String> {
    d.outline()
        .iter()
        .filter(|n| !n.is_root())
        .map(|n| n.title.clone())
        .collect()
}

/// Runs `act` on `d`, requiring the refusal and that it left the document as it was,
/// the redo history included.
fn refused(source: &str, act: impl FnOnce(&mut Document) -> Result<(), StructuralEditError>) {
    let mut d = doc(source);
    // A step to redo, which a refusal must not throw away.
    let rev = d.revision();
    let root = d.outline().root_id();
    d.split_section(root, 0, "Redone", HeadingLevel::H1, rev)
        .expect("an insertion at the top is safe");
    d.undo().unwrap();
    let (before, rev) = (d.source().to_string(), d.revision());
    let (outline, can_undo) = (d.outline().clone(), d.can_undo());

    assert_eq!(
        act(&mut d),
        Err(StructuralEditError::UnsafePreservation),
        "{source:?}"
    );
    assert_eq!(d.source(), before, "{source:?}: the text");
    assert_eq!(d.revision(), rev, "{source:?}: no new revision");
    assert_eq!(d.outline(), &outline, "{source:?}");
    assert_eq!(d.can_undo(), can_undo, "{source:?}");
    assert!(d.can_redo(), "{source:?}: the redo is still there");
}

/// 0.17.0 wrote the heading into each of these and reported success; no section appeared.
#[test]
fn a_heading_that_would_fall_inside_a_block_is_refused() {
    for source in [
        "# A\n\n```\nunclosed fence\n",
        "# A\n\n~~~\nunclosed fence\n",
        "# A\n\n<!-- unclosed comment\n",
        "# A\n\n<?unclosed\n",
        "# A\n\n<!DOCTYPE unclosed\n",
        "# A\n\n<![CDATA[ unclosed\n",
        "# A\n\n<pre>\nunclosed\n",
        "# A\n\n<script>\nunclosed\n",
        // No final line break, so no blank line ends the HTML block before the heading.
        "# A\n\n<div>x</div>",
        // CRLF.
        "# A\r\n\r\n```\r\nunclosed\r\n",
    ] {
        refused(source, |d| append(d, "New"));
    }
}

/// The same at the end of a section, which is what "Add section inside" and "after" ask.
#[test]
fn the_end_of_a_section_that_ends_in_a_block_is_refused_too() {
    refused("# A\n\n## B\n\n```\nunclosed\n", |d| {
        let b = titled(d, "B");
        let node = d.outline().node(b).unwrap();
        let at = node.full_range.end - node.body_range.start;
        let rev = d.revision();
        d.split_section(b, at, "New", HeadingLevel::H2, rev)
            .map(|_| ())
    });
}

/// A split in the middle of a line, where the rest of the line would then open a block
/// and take the headings after it: they were lost from the outline.
#[test]
fn a_split_that_would_hide_later_headings_is_refused() {
    for rest in ["<?x", "<!-- x", "```"] {
        let source = format!("# A\n\ntext {rest}\n\n## B\n\nb\n");
        refused(&source, |d| {
            let a = titled(d, "A");
            let body = d.outline().node(a).unwrap().body_range.start;
            let at = d.source().find(rest).unwrap() - body;
            let rev = d.revision();
            d.split_section(a, at, "New", HeadingLevel::H2, rev)
                .map(|_| ())
        });
    }
}

/// What is not refused: blocks that are closed, and the ones a new heading ends by
/// itself.
#[test]
fn a_heading_that_appears_is_inserted() {
    for source in [
        "",
        "# A\n",
        "# A",
        "# A\n\n```\nclosed\n```\n",
        "# A\n\n```\nclosed\n```",
        "# A\n\n<!-- closed -->\n",
        "# A\n\n<?closed?>\n",
        "# A\n\n<div>x</div>\n",
        "# A\n\n- a list item",
        "# A\n\n> a quote",
        "# A\n\n    indented code",
        "# A\n\n| a |\n|---|\n| b |",
        "# A\r\n\r\ntext\r\n",
        "Setext\n===\n\ntext\n",
    ] {
        let mut d = doc(source);
        let before = titles(&d);
        append(&mut d, "New").unwrap_or_else(|e| panic!("{source:?}: {e:?}"));
        let mut want = before;
        want.push("New".to_string());
        assert_eq!(titles(&d), want, "{source:?}");
    }
}

/// The title is written as asked and compared as the bytes of the heading line: markup in
/// it, which the outline's title leaves out, is no reason to refuse.
#[test]
fn a_title_with_markup_is_not_refused() {
    for title in [
        "**bold** words",
        "`code`",
        "[a link](u)",
        "C #",
        "# looks like a marker",
        "<!-- x",
        "a <?b",
    ] {
        let mut d = doc("# A\n\ntext\n");
        append(&mut d, title).unwrap_or_else(|e| panic!("{title:?}: {e:?}"));
        assert_eq!(titles(&d).len(), 2, "{title:?}");
        assert!(
            d.source().contains(&format!("\n# {title}\n")),
            "{title:?}: {:?}",
            d.source()
        );
    }
}
