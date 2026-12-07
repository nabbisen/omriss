//! Promote / Demote (RFC-023).

use crate::doc::edit::EditResult;
use crate::doc::history::EditRecord;
use crate::doc::revision::DocumentRevision;
use crate::index::outline::{HeadingLevel, NodeId};
use crate::range::ByteRange;
use crate::{Document, Outline};

use super::error::StructuralEditError;
use super::preflight::{
    check_revision, document_newline, is_descendant, joining_separator, setext_underline_run,
    starts_with_atx_heading,
};

/// Builds a new ATX marker string for `current_level ± delta`.
/// Returns `None` if the result would be outside H1..H6.
fn adjusted_marker(current_level: HeadingLevel, delta: i8) -> Option<String> {
    let new_depth = current_level.as_u8() as i8 + delta;
    if !(1..=6).contains(&new_depth) {
        return None;
    }
    Some("#".repeat(new_depth as usize))
}

/// Core of promote/demote: shifts the selected section subtree one heading
/// level while preserving its internal parent/child relationships.
fn change_heading_level(
    doc: &mut Document,
    id: NodeId,
    base_rev: DocumentRevision,
    delta: i8, // -1 = promote, +1 = demote
) -> Result<EditResult, StructuralEditError> {
    check_revision(doc, base_rev)?;
    let node = doc
        .outline()
        .node(id)
        .ok_or(StructuralEditError::StaleNode(id))?;
    let level = node.level.ok_or(StructuralEditError::StaleNode(id))?;
    adjusted_marker(level, delta).ok_or(StructuralEditError::InvalidLevel)?;

    let source = doc.source();
    let outline = doc.outline();
    let subtree_ids: Vec<NodeId> = outline
        .iter()
        .filter(|candidate| is_descendant(outline, id, candidate.id))
        .map(|candidate| candidate.id)
        .collect();
    // What each heading of the subtree changes: where, how many bytes, and what they become. An
    // ATX heading's `#` run is replaced by a longer or shorter one; a setext heading's underline
    // run (`===` or `---`) by the other character, the same length (RFC-078 §3.1). A setext
    // heading that would leave H1/H2 is refused, and nothing else on its lines is touched.
    let mut marker_edits: Vec<(usize, usize, String)> = Vec::with_capacity(subtree_ids.len());
    for node_id in subtree_ids {
        let n = outline
            .node(node_id)
            .ok_or(StructuralEditError::StaleNode(node_id))?;
        let level = n.level.ok_or(StructuralEditError::StaleNode(node_id))?;
        let heading_start = n.heading_range.start;
        if starts_with_atx_heading(&source[heading_start..]) {
            let new_marker =
                adjusted_marker(level, delta).ok_or(StructuralEditError::InvalidLevel)?;
            marker_edits.push((heading_start, level.as_u8() as usize, new_marker));
        } else {
            let heading = &source[n.heading_range.as_range()];
            // The title line must start its line (up to three spaces) and the underline must be
            // found whole: behind `- ` or `> ` neither is, and the level change is refused as
            // it was before RFC-078, never guessed at.
            let line_start = source[..heading_start].rfind('\n').map_or(0, |i| i + 1);
            let prefix = &source[line_start..heading_start];
            if prefix.len() > 3 || prefix.bytes().any(|b| b != b' ') {
                return Err(StructuralEditError::UnsupportedHeadingStyle);
            }
            let (offset, run, ch) = setext_underline_run(heading)
                .ok_or(StructuralEditError::UnsupportedHeadingStyle)?;
            // `===` is H1, `---` is H2: there is no setext H3, and nothing above H1.
            let new_ch = match (ch, delta) {
                (b'-', -1) => b'=',
                (b'=', 1) => b'-',
                (b'=', -1) => return Err(StructuralEditError::InvalidLevel),
                _ => return Err(StructuralEditError::SetextHasTwoLevels),
            };
            marker_edits.push((
                heading_start + offset,
                run,
                (new_ch as char).to_string().repeat(run),
            ));
        }
    }

    let mut shifted_subtree = source[node.full_range.as_range()].to_string();
    for (start, old_marker_len, new_marker) in marker_edits.iter().rev() {
        let local_start = start - node.full_range.start;
        shifted_subtree.replace_range(local_start..local_start + old_marker_len, new_marker);
    }

    // RFC-065 §4.3: only relocate when the node has a *real* (non-root)
    // parent. A root-parented section promoted with a following sibling
    // used to relocate to `parent.full_range.end`, which for the root is
    // the end of the whole file — teleporting a top-level section to the
    // end of the document (RFC-065 §2.3) instead of leaving it in place.
    let relocate = delta < 0
        && has_following_sibling(outline, id)?
        && node.parent_id.is_some_and(|p| p != outline.root_id());
    let new_source = if relocate {
        let parent_id = node.parent_id.ok_or(StructuralEditError::InvalidLevel)?;
        let parent = outline
            .node(parent_id)
            .ok_or(StructuralEditError::StaleNode(parent_id))?;
        let range = node.full_range;
        let newline = document_newline(source);
        // Three seams (RFC-065 §4.1): the relocated subtree used to sit
        // where its following siblings now become directly adjacent to
        // what preceded it, and it is now spliced in at the parent's end,
        // next to whatever follows the parent there.
        let a = &source[..range.start];
        let b = &source[range.end..parent.full_range.end];
        let d = &source[parent.full_range.end..];
        let sep_ab = joining_separator(a, b, newline);
        let sep_bc = joining_separator(b, &shifted_subtree, newline);
        let sep_cd = joining_separator(&shifted_subtree, d, newline);
        let mut s = String::with_capacity(
            source.len() - range.len()
                + shifted_subtree.len()
                + sep_ab.len()
                + sep_bc.len()
                + sep_cd.len(),
        );
        s.push_str(a);
        s.push_str(sep_ab);
        s.push_str(b);
        s.push_str(sep_bc);
        s.push_str(&shifted_subtree);
        s.push_str(sep_cd);
        s.push_str(d);
        s
    } else {
        let range = node.full_range;
        let mut s = String::with_capacity(source.len() - range.len() + shifted_subtree.len());
        s.push_str(&source[..range.start]);
        s.push_str(&shifted_subtree);
        s.push_str(&source[range.end..]);
        s
    };

    let full_range = ByteRange {
        start: 0,
        end: source.len(),
    };
    let old_source = source.to_string();
    let result = doc.apply_replacement(full_range, &new_source)?;
    doc.record_history(EditRecord {
        replaced_range: result.replaced_range,
        old_text: old_source,
        new_range: result.new_range,
        new_text: new_source,
        revision_before: result.old_revision,
        revision_after: result.new_revision,
    });
    Ok(result)
}

fn has_following_sibling(outline: &Outline, id: NodeId) -> Result<bool, StructuralEditError> {
    let node = outline.node(id).ok_or(StructuralEditError::StaleNode(id))?;
    let Some(parent_id) = node.parent_id else {
        return Ok(false);
    };
    let parent = outline
        .node(parent_id)
        .ok_or(StructuralEditError::StaleNode(parent_id))?;
    let Some(position) = parent.children.iter().position(|child| *child == id) else {
        return Err(StructuralEditError::StaleNode(id));
    };
    Ok(position + 1 < parent.children.len())
}

pub(crate) fn promote_section(
    doc: &mut Document,
    id: NodeId,
    base_rev: DocumentRevision,
) -> Result<EditResult, StructuralEditError> {
    change_heading_level(doc, id, base_rev, -1)
}

pub(crate) fn demote_section(
    doc: &mut Document,
    id: NodeId,
    base_rev: DocumentRevision,
) -> Result<EditResult, StructuralEditError> {
    change_heading_level(doc, id, base_rev, 1)
}
