//! Delete, split, and merge section operations (RFC-025).

use crate::doc::edit::EditResult;
use crate::doc::history::EditRecord;
use crate::doc::revision::DocumentRevision;
use crate::index::builder::build_outline;
use crate::index::outline::{HeadingLevel, NodeId, SectionNode};
use crate::newline::split_first_line;
use crate::range::ByteRange;
use crate::{Document, Outline};

use super::error::StructuralEditError;
use super::preflight::{
    atx_title_range, check_revision, document_newline, joining_separator, starts_with_atx_heading,
    validate_title,
};

pub(crate) fn delete_section(
    doc: &mut Document,
    id: NodeId,
    base_rev: DocumentRevision,
) -> Result<EditResult, StructuralEditError> {
    check_revision(doc, base_rev)?;
    let node = doc
        .outline()
        .node(id)
        .ok_or(StructuralEditError::StaleNode(id))?;
    if node.is_root() {
        return Err(StructuralEditError::CannotDeleteRoot);
    }
    let range = node.full_range;
    let source = doc.source();
    // RFC-065 §2.6/§4.1: removing `range` entirely makes whatever was on
    // either side of it directly adjacent — a *removal* seam, not an
    // insertion one, so the question is what becomes adjacent once the
    // range is gone, not what is being inserted (`joining_separator` takes
    // both sides regardless of which case created the boundary).
    let newline = document_newline(source);
    let left = &source[..range.start];
    let right = &source[range.end..];
    let replacement = joining_separator(left, right, newline).to_string();
    let old_text = source[range.as_range()].to_string();
    let result = doc.apply_replacement(range, &replacement)?;
    doc.record_history(EditRecord {
        replaced_range: result.replaced_range,
        old_text,
        new_range: result.new_range,
        new_text: replacement,
        revision_before: result.old_revision,
        revision_after: result.new_revision,
        section: None,
    });
    Ok(result)
}

/// Inserts a new heading of `new_level` with `new_title` at `offset` bytes from
/// the start of the section's body (RFC-070). The text before the offset stays
/// where it is; the text after follows the new heading.
///
/// `offset` may be anywhere in the section: its body and its subsections, up to the
/// end of the last of them (the Add commands pass that end, to append after the
/// children). It is refused with `InvalidSplitOffset` when it is outside the
/// section, strictly inside any heading line (which covers a setext title and its
/// underline), inside a character, or between the CR and the LF of one line ending.
/// An insertion never cuts through existing heading syntax.
///
/// It is refused with `UnsafePreservation`, changing nothing, when it would not
/// produce exactly its section ([`adds_exactly_its_section`]).
pub(crate) fn split_section(
    doc: &mut Document,
    id: NodeId,
    offset: usize,
    new_title: &str,
    new_level: HeadingLevel,
    base_rev: DocumentRevision,
) -> Result<EditResult, StructuralEditError> {
    check_revision(doc, base_rev)?;
    let new_title = validate_title(new_title)?;
    let node = doc
        .outline()
        .node(id)
        .ok_or(StructuralEditError::StaleNode(id))?;
    let body = node.body_range;
    let full = node.full_range;

    // `offset` counts from body_range.start. full.end - body.start is the offset
    // that appends after every existing child.
    if offset > full.end - body.start {
        return Err(StructuralEditError::InvalidSplitOffset);
    }
    let insert_pos = body.start + offset;
    let source = doc.source();
    if !source.is_char_boundary(insert_pos) {
        return Err(StructuralEditError::InvalidSplitOffset);
    }
    // Between the CR and the LF of one CRLF: the insertion would cut a line ending
    // in two (RFC-084).
    if source[..insert_pos].ends_with('\r') && source[insert_pos..].starts_with('\n') {
        return Err(StructuralEditError::InvalidSplitOffset);
    }
    // Strictly inside a heading line. Headings do not overlap and `insert_pos` is at
    // or after this section's own heading, so any heading that holds it is a
    // descendant's. (A setext heading's range spans its title and its underline.)
    if doc.outline().iter().any(|n| {
        !n.is_root() && insert_pos > n.heading_range.start && insert_pos < n.heading_range.end
    }) {
        return Err(StructuralEditError::InvalidSplitOffset);
    }

    // RFC-065 §2.5/§4.4: use the document's own newline sequence for the
    // inserted heading, rather than a hardcoded `\n` that would leave a
    // CRLF file with one LF-terminated line among its CRLF ones.
    let newline = document_newline(doc.source());
    let marker = "#".repeat(new_level.as_u8() as usize);
    let heading_line = format!("{marker} {new_title}");
    let heading_text = format!("{newline}{heading_line}{newline}{newline}");
    // The post-condition is asked of the text this would produce, before anything is
    // changed, so that a refusal leaves the text, the revision and the history as they are.
    let source = doc.source();
    let after = [&source[..insert_pos], &heading_text, &source[insert_pos..]].concat();
    let expected = Inserted {
        at: insert_pos + newline.len(),
        line: &heading_line,
        level: new_level,
    };
    if !adds_exactly_its_section(doc.outline(), &after, &expected)? {
        return Err(StructuralEditError::UnsafePreservation);
    }
    let insertion = ByteRange::empty_at(insert_pos);
    let result = doc.apply_replacement(insertion, &heading_text)?;
    doc.record_history(EditRecord {
        replaced_range: result.replaced_range,
        old_text: String::new(),
        new_range: result.new_range,
        new_text: heading_text,
        revision_before: result.old_revision,
        revision_after: result.new_revision,
        section: None,
    });
    Ok(result)
}

/// The section an insertion is meant to produce.
struct Inserted<'a> {
    /// Where its heading line starts.
    at: usize,
    /// The line as written: marker, space, title.
    line: &'a str,
    level: HeadingLevel,
}

/// Whether the outline of `after` is `before` plus exactly one section: the heading
/// written, at its level, at the place written, with every other heading's level and
/// title as they were, in their order.
///
/// It is not so where the new line would be read as part of something else (an unclosed
/// code fence, comment or HTML block), and where the text after it would then open such a
/// thing and swallow the headings that follow. The title is compared as the bytes of the
/// line, since the outline's title has its markup removed.
fn adds_exactly_its_section(
    before: &Outline,
    after: &str,
    new: &Inserted<'_>,
) -> Result<bool, StructuralEditError> {
    let outline = build_outline(after)?;
    let (added, others): (Vec<&SectionNode>, Vec<&SectionNode>) = outline
        .iter()
        .filter(|n| !n.is_root())
        .partition(|n| n.heading_range.start == new.at);
    let [added] = added[..] else {
        return Ok(false);
    };
    let (line, _, _) = split_first_line(&after[added.heading_range.as_range()]);
    Ok(added.level == Some(new.level)
        && line == new.line
        && others.iter().map(|n| (n.level, &n.title)).eq(before
            .iter()
            .filter(|n| !n.is_root())
            .map(|n| (n.level, &n.title))))
}

/// Removes the heading marker of `id`, preserving its title as plain leading
/// text and merging its body into the preceding sibling's body. Both sections
/// must share the same parent.
pub(crate) fn merge_with_prev_sibling(
    doc: &mut Document,
    id: NodeId,
    base_rev: DocumentRevision,
) -> Result<EditResult, StructuralEditError> {
    check_revision(doc, base_rev)?;
    let node = doc
        .outline()
        .node(id)
        .ok_or(StructuralEditError::StaleNode(id))?;
    if node.is_root() {
        return Err(StructuralEditError::NoAdjacentSibling);
    }
    // Find the previous sibling.
    let parent = doc
        .outline()
        .node(node.parent_id.unwrap())
        .ok_or(StructuralEditError::StaleNode(id))?;
    let siblings = &parent.children;
    let pos = siblings
        .iter()
        .position(|&c| c == id)
        .ok_or(StructuralEditError::StaleNode(id))?;
    if pos == 0 {
        return Err(StructuralEditError::NoAdjacentSibling);
    }
    let prev = doc
        .outline()
        .node(siblings[pos - 1])
        .ok_or(StructuralEditError::StaleNode(id))?;
    if !prev.children.is_empty() {
        return Err(StructuralEditError::UnsafePreservation);
    }
    // RFC-065 §2.4/§4.2: strip only the heading marker, keeping every other
    // source byte of the line verbatim — inline markup, link URLs, code
    // spans, inline HTML. `node.title` (used previously) is the indexer's
    // *flattened* plain-text title, which is exactly what destroyed a
    // link's URL and any emphasis/code-span markers: merge must operate on
    // the source line, not the derived title string.
    let heading_range = node.heading_range;
    let heading_source = &doc.source()[heading_range.as_range()];
    let replacement =
        strip_heading_marker(heading_source).ok_or(StructuralEditError::UnsafePreservation)?;
    let old_text = heading_source.to_string();
    let result = doc.apply_replacement(heading_range, &replacement)?;
    doc.record_history(EditRecord {
        replaced_range: result.replaced_range,
        old_text,
        new_range: result.new_range,
        new_text: replacement,
        revision_before: result.old_revision,
        revision_after: result.new_revision,
        section: None,
    });
    Ok(result)
}

/// Strips a heading's marker — ATX `#`s, or the setext underline line —
/// while preserving every other byte of the title line verbatim (RFC-065
/// §4.2). Returns `None` for a heading shape this does not recognise: any
/// ATX line `atx_title_range` itself rejects (more than 6 `#`s, or none),
/// or anything other than a title line followed by a line of only `=` or
/// only `-` for setext. The caller refuses with `UnsafePreservation` rather
/// than guess — that variant exists for exactly this (RFC-065 §4.2, §5).
fn strip_heading_marker(heading_source: &str) -> Option<String> {
    let (first_line, first_terminator, rest) = split_first_line(heading_source);

    if starts_with_atx_heading(first_line) {
        let title_range = atx_title_range(0, first_line)?;
        let title = &first_line[title_range.as_range()];
        return Some(format!("{title}{first_terminator}"));
    }

    // Setext: `first_line` is the title text (kept verbatim, markup and
    // all); `rest` must be exactly one underline line of only `=` or only
    // `-`, and nothing else — anything past it is not a shape this
    // function recognises as a single heading element.
    let (second_line, _second_terminator, tail) = split_first_line(rest);
    let is_underline = !second_line.is_empty()
        && (second_line.bytes().all(|b| b == b'=') || second_line.bytes().all(|b| b == b'-'));
    if tail.is_empty() && is_underline {
        return Some(format!("{first_line}{first_terminator}"));
    }

    None
}

#[cfg(test)]
mod strip_heading_marker_tests {
    use super::strip_heading_marker;

    #[test]
    fn atx_strips_marker_and_keeps_markup() {
        assert_eq!(
            strip_heading_marker("## **bold** and [link](http://x)\n"),
            Some("**bold** and [link](http://x)\n".to_string())
        );
    }

    #[test]
    fn atx_strips_optional_closing_hashes() {
        assert_eq!(
            strip_heading_marker("## Title ##\n"),
            Some("Title\n".to_string())
        );
    }

    #[test]
    fn atx_preserves_crlf_terminator() {
        assert_eq!(
            strip_heading_marker("## Title\r\n"),
            Some("Title\r\n".to_string())
        );
    }

    #[test]
    fn atx_with_no_trailing_newline() {
        assert_eq!(strip_heading_marker("## Title"), Some("Title".to_string()));
    }

    #[test]
    fn setext_strips_underline_and_keeps_markup() {
        assert_eq!(
            strip_heading_marker("**bold** and [link](http://x)\n===\n"),
            Some("**bold** and [link](http://x)\n".to_string())
        );
    }

    #[test]
    fn setext_h2_dash_underline() {
        assert_eq!(
            strip_heading_marker("Title\n---\n"),
            Some("Title\n".to_string())
        );
    }

    #[test]
    fn empty_title_keeps_only_the_terminator() {
        // "## \n" -> marker + one space, nothing else: the title span is
        // empty, so only the heading line's own terminator remains.
        assert_eq!(strip_heading_marker("## \n"), Some("\n".to_string()));
    }

    // The following are defensive: every heading `merge_with_prev_sibling`
    // is ever called on was already recognised as a heading by the
    // indexer's own pulldown-cmark-driven parse (RFC-006/007), so a
    // genuinely reachable "heading pulldown-cmark accepts but this
    // function refuses" input was not found within this slice's scope —
    // mirroring `atx_title_range`'s own `marker_len == 0 || > 6` checks in
    // `rename.rs`, which are equally unreachable through a real ATX
    // heading for the same reason. These document the *contract*
    // (`UnsafePreservation` over guessing) rather than a confirmed live
    // repro; a source of real end-to-end unrecognised shapes, if one
    // exists, is future work, not asserted here.
    #[test]
    fn more_than_six_hashes_is_not_recognised() {
        assert_eq!(strip_heading_marker("####### Title\n"), None);
    }

    #[test]
    fn a_lone_paragraph_line_with_no_underline_is_not_recognised() {
        assert_eq!(strip_heading_marker("just a paragraph\n"), None);
    }

    #[test]
    fn setext_title_followed_by_extra_content_is_not_recognised() {
        assert_eq!(strip_heading_marker("Title\n===\nextra\n"), None);
    }
}

#[cfg(test)]
mod adds_exactly_its_section_tests {
    use super::{Inserted, adds_exactly_its_section};
    use crate::index::builder::build_outline;
    use crate::index::outline::HeadingLevel::{self, H2, H3};

    /// `# A`, then `## T` written at byte 5: is that what was asked for?
    fn asked(before: &str, at: usize, line: &str, level: HeadingLevel) -> bool {
        let before = build_outline(before).unwrap();
        let inserted = Inserted { at, line, level };
        adds_exactly_its_section(&before, "# A\n\n## T\n\ntext\n", &inserted).unwrap()
    }

    #[test]
    fn it_is_the_heading_written_at_its_place_and_level_and_nothing_else_changed() {
        assert!(asked("# A\n\ntext\n", 5, "## T", H2));
        assert!(!asked("# A\n\ntext\n", 5, "## T", H3), "another level");
        assert!(!asked("# A\n\ntext\n", 5, "## U", H2), "another title");
        assert!(!asked("# A\n\ntext\n", 4, "## T", H2), "another place");
        assert!(
            !asked("# B\n\ntext\n", 5, "## T", H2),
            "another heading renamed"
        );
        assert!(
            !asked("## A\n\ntext\n", 5, "## T", H2),
            "another heading's level"
        );
        assert!(!asked("# A\n\n# C\n", 5, "## T", H2), "a heading lost");
        assert!(!asked("", 5, "## T", H2), "a second heading gained");
    }
}
