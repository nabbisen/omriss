//! Promote / Demote (RFC-023).

use std::collections::HashSet;

use crate::doc::edit::EditResult;
use crate::doc::history::Carried;
use crate::doc::revision::DocumentRevision;
use crate::index::builder::build_outline;
use crate::index::outline::SectionNode;
use crate::index::outline::{HeadingLevel, NodeId};
use crate::newline::line_start;
use crate::range::ByteRange;
use crate::{Document, Outline};

use super::definitions::keeps_link_destinations;
use super::error::StructuralEditError;
use super::preflight::{
    check_revision, document_newline, joining_separator, setext_underline_run,
    starts_with_atx_heading,
};
use super::{Rewritten, apply_rewritten};

/// Builds a new ATX marker string for `current_level ± delta`.
/// Returns `None` if the result would be outside H1..H6.
fn adjusted_marker(current_level: HeadingLevel, delta: i8) -> Option<String> {
    let new_depth = current_level.as_u8() as i8 + delta;
    if !(1..=6).contains(&new_depth) {
        return None;
    }
    Some("#".repeat(new_depth as usize))
}

/// What each heading of `subtree` changes when its level moves by `delta` (any number of levels): where, how
/// many bytes, and what they become. **The one rule for a level change and for a drop** (RFC-092 §4): an ATX
/// heading's `#` run is replaced by a longer or shorter one, within H1 to H6 (`InvalidLevel` beyond); a setext
/// heading's underline run (`===` or `---`) by the other character, the same length, within H1 and H2
/// (`SetextHasTwoLevels` beyond them, `InvalidLevel` outside H1 to H6), and refused behind a list or quote
/// prefix, where the underline is not found whole (`UnsupportedHeadingStyle`).
pub(super) fn marker_edits_for(
    outline: &Outline,
    source: &str,
    subtree: &[NodeId],
    delta: i8,
) -> Result<Vec<(usize, usize, String)>, StructuralEditError> {
    let first = subtree.first().ok_or(StructuralEditError::InvalidLevel)?;
    let node = outline
        .node(*first)
        .ok_or(StructuralEditError::StaleNode(*first))?;
    let level = node.level.ok_or(StructuralEditError::StaleNode(*first))?;
    adjusted_marker(level, delta).ok_or(StructuralEditError::InvalidLevel)?;
    // A setext heading that would leave H1/H2 is refused, and nothing else on its lines is touched.
    let mut marker_edits: Vec<(usize, usize, String)> = Vec::with_capacity(subtree.len());
    for &node_id in subtree {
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
            let prefix = &source[line_start(source, heading_start)..heading_start];
            if prefix.len() > 3 || prefix.bytes().any(|b| b != b' ') {
                return Err(StructuralEditError::UnsupportedHeadingStyle);
            }
            let (offset, run, ch) = setext_underline_run(heading)
                .ok_or(StructuralEditError::UnsupportedHeadingStyle)?;
            // `===` is H1, `---` is H2: there is no setext H3, and nothing above H1.
            let new_level = level.as_u8() as i8 + delta;
            if !(1..=6).contains(&new_level) {
                return Err(StructuralEditError::InvalidLevel);
            }
            let new_ch = match new_level {
                1 => b'=',
                2 => b'-',
                _ => return Err(StructuralEditError::SetextHasTwoLevels),
            };
            if new_ch != ch {
                marker_edits.push((
                    heading_start + offset,
                    run,
                    (new_ch as char).to_string().repeat(run),
                ));
            }
        }
    }
    Ok(marker_edits)
}

/// What a level change would do, worked out from the outline and the source alone, before anything is
/// written (RFC-078 §7.3): the one rule for the operation and for the Document Map's capability.
struct LevelPlan {
    /// The node and every heading under it, in document order.
    subtree: Vec<NodeId>,
    /// What each heading of the subtree changes: where, how many bytes, and what they become. An
    /// ATX heading's `#` run is replaced by a longer or shorter one; a setext heading's underline
    /// run (`===` or `---`) by the other character, the same length (RFC-078 §3.1).
    marker_edits: Vec<(usize, usize, String)>,
    /// Whether a promoted section moves to the end of its parent (RFC-065 §4.3).
    relocate: bool,
}

/// Every refusal that is known from the outline and the source: the level limits, a setext heading's
/// two levels, a heading behind a list or quote prefix, and a relocation that would take a heading
/// out of its container. `delta` is -1 to promote and +1 to demote.
///
/// The operation runs it and then asks its postcondition of the edited text; the Document Map runs
/// only it, over the same node and subtree, so that it offers exactly what the operation does not
/// refuse for these reasons. What only the edited text can tell is [`keeps_the_outline`]'s.
fn plan_level_change(
    outline: &Outline,
    source: &str,
    id: NodeId,
    delta: i8,
) -> Result<LevelPlan, StructuralEditError> {
    let node = outline.node(id).ok_or(StructuralEditError::StaleNode(id))?;
    let level = node.level.ok_or(StructuralEditError::StaleNode(id))?;
    adjusted_marker(level, delta).ok_or(StructuralEditError::InvalidLevel)?;

    // From the children, so a row costs its own section and not the document (the Map asks for every
    // row on every revision, RFC-078 §8.2).
    let subtree = outline.section_ids(id);
    let marker_edits = marker_edits_for(outline, source, &subtree, delta)?;

    // RFC-065 §4.3: only relocate when the node has a *real* (non-root)
    // parent. A root-parented section promoted with a following sibling
    // used to relocate to `parent.full_range.end`, which for the root is
    // the end of the whole file — teleporting a top-level section to the
    // end of the document (RFC-065 §2.3) instead of leaving it in place.
    let relocate = delta < 0
        && has_following_sibling(outline, id)?
        && node.parent_id.is_some_and(|p| p != outline.root_id());
    // A section moved to the end of its parent takes its text out of the list item or quote it is
    // in (RFC-078 §7.4): refused, as a heading behind a prefix is, with the list-or-quote words.
    // Where it stays in place, its level changes in place and the container is untouched.
    if relocate && node.in_container {
        return Err(StructuralEditError::UnsupportedHeadingStyle);
    }
    // A section's range ends where the next heading's `#` begins, after that heading's `> ` or `- `, so a
    // relocation carries that prefix along (RFC-078 §8.1): the heading that follows the section, and the
    // one that follows the parent's section (where this one is spliced in), must not be in a container.
    if relocate {
        let parent = node.parent_id.ok_or(StructuralEditError::InvalidLevel)?;
        let seams = [id, parent].map(|section| {
            outline
                .last_in_section(section)
                .and_then(|last| outline.following(last.id))
        });
        if seams.into_iter().flatten().any(|n| n.in_container) {
            return Err(StructuralEditError::UnsupportedHeadingStyle);
        }
    }
    Ok(LevelPlan {
        subtree,
        marker_edits,
        relocate,
    })
}

/// Why a promote (`delta` -1) or a demote (+1) of this section would be refused from the outline and
/// the source alone, or `None`: what the Document Map's capability asks (RFC-078 §7.3). The operation
/// is the same function, and then its postcondition.
pub(crate) fn level_change_refusal(
    outline: &Outline,
    source: &str,
    id: NodeId,
    delta: i8,
) -> Option<StructuralEditError> {
    plan_level_change(outline, source, id, delta).err()
}

/// Whether `after`, the text a level change would produce, is read as the outline it was meant to
/// make (RFC-078 §7.1, §8.1): the same headings, with the same titles, each at the level it had and
/// **in the container it was in**, the section and what is under it moved by exactly `delta`, and a
/// relocated section where it was sent.
///
/// A level change alters only a heading's marker, and the outline is the parser's reading of the
/// whole text, which a marker can change far from itself: a `---` underline written below an earlier
/// `---` closes a YAML metadata block between them, and what is inside it is no longer a heading; and
/// a section moved to the end of its parent carries the `> ` of the heading that followed it.
fn keeps_the_outline(
    before: &Outline,
    after: &str,
    plan: &LevelPlan,
    id: NodeId,
    delta: i8,
) -> Result<bool, StructuralEditError> {
    let after = build_outline(after)?;
    let all: Vec<&SectionNode> = before.iter().filter(|n| !n.is_root()).collect();
    let in_subtree: HashSet<NodeId> = plan.subtree.iter().copied().collect();
    let (moved, mut rest): (Vec<_>, Vec<_>) =
        all.into_iter().partition(|n| in_subtree.contains(&n.id));
    let at = if plan.relocate {
        // After the last heading of the parent's own section: the parent, and what is under it.
        let parent = before
            .node(id)
            .and_then(|n| n.parent_id)
            .ok_or(StructuralEditError::StaleNode(id))?;
        // The last heading of the parent's section is where the run goes after. A relocation happens
        // only when the section has a following sibling, so that last heading is not in the run.
        let last = before
            .section_ids(parent)
            .into_iter()
            .next_back()
            .ok_or(StructuralEditError::StaleNode(parent))?;
        rest.iter().position(|n| n.id == last).map_or(0, |i| i + 1)
    } else {
        // In place: the subtree is one run of the document order, and stays where it was.
        before
            .iter()
            .filter(|n| !n.is_root())
            .position(|n| n.id == id)
            .ok_or(StructuralEditError::StaleNode(id))?
    };
    for (offset, n) in moved.iter().enumerate() {
        rest.insert(at + offset, n);
    }
    let expected: Vec<(u8, &str, bool)> = rest
        .iter()
        .map(|n| {
            let level = n.level.map_or(0, |l| l.as_u8() as i8);
            let level = if in_subtree.contains(&n.id) {
                level + delta
            } else {
                level
            };
            (level as u8, n.title.as_str(), n.in_container)
        })
        .collect();
    let got: Vec<(u8, &str, bool)> = after
        .iter()
        .filter(|n| !n.is_root())
        .map(|n| {
            (
                n.level.map_or(0, |l| l.as_u8()),
                n.title.as_str(),
                n.in_container,
            )
        })
        .collect();
    Ok(expected == got)
}

/// The text a promote (`delta` -1) or a demote (+1) of this section produces, **once every refusal is
/// asked of it**: the outline and source preflight ([`plan_level_change`]) and the postcondition of
/// the edited text ([`keeps_the_outline`]). The operation writes this text; the Document Map's open
/// row menu runs this very function to know whether the change it offers will be made (RFC-078 §8.3).
fn level_change_text(
    outline: &Outline,
    source: &str,
    id: NodeId,
    delta: i8,
) -> Result<Rewritten, StructuralEditError> {
    let plan = plan_level_change(outline, source, id, delta)?;
    let node = outline.node(id).ok_or(StructuralEditError::StaleNode(id))?;
    let relocate = plan.relocate;

    let mut shifted_subtree = source[node.full_range.as_range()].to_string();
    for (start, old_marker_len, new_marker) in plan.marker_edits.iter().rev() {
        let local_start = start - node.full_range.start;
        shifted_subtree.replace_range(local_start..local_start + old_marker_len, new_marker);
    }

    let mut section_start = node.full_range.start;
    let mut carried = Vec::new();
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
        // What follows the section in its parent stays as it was, and moves up by the section's length.
        carried.push(Carried {
            from: range.end,
            len: b.len(),
            to: s.len(),
        });
        s.push_str(b);
        s.push_str(sep_bc);
        section_start = s.len();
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

    // What the markers' edits left of the section's text: its headings' first bytes among it (RFC-090 §19).
    carried.extend(carried_between_marker_edits(
        node.full_range,
        section_start,
        &plan.marker_edits,
    ));

    // The postcondition is asked of the text this would produce, before anything is changed, so that a
    // refusal leaves the text, the revision and the history as they are (RFC-078 §7.1).
    if !keeps_the_outline(outline, &new_source, &plan, id, delta)?
        || !keeps_link_destinations(source, &new_source)
    {
        return Err(StructuralEditError::ReadsDifferently);
    }
    // What was rewritten: the section, and when it was sent on, everything up to its parent's end.
    let end = match node.parent_id.and_then(|p| outline.node(p)) {
        Some(parent) if relocate => parent.full_range.end,
        _ => node.full_range.end,
    };
    Ok(Rewritten {
        section_start,
        section_from: node.full_range.start,
        new_source,
        span: ByteRange {
            start: node.full_range.start,
            end,
        },
        carried,
    })
}

/// The runs of `old` (a section's text) that a level change leaves as they were, as they stand from
/// `new_start`: the text between the edited markers, and of each marker the bytes both the old and the new one
/// have, which includes the byte a heading starts at (RFC-090 §19). `edits` are in the order of the text.
pub(super) fn carried_between_marker_edits(
    old: ByteRange,
    new_start: usize,
    edits: &[(usize, usize, String)],
) -> Vec<Carried> {
    let mut carried = Vec::with_capacity(edits.len() + 1);
    let (mut from, mut to) = (old.start, new_start);
    for (start, old_len, new_marker) in edits {
        let kept = (*old_len).min(new_marker.len());
        let run = start - from + kept;
        if run > 0 {
            carried.push(Carried { from, len: run, to });
        }
        to += start - from + new_marker.len();
        from = start + old_len;
    }
    if old.end > from {
        carried.push(Carried {
            from,
            len: old.end - from,
            to,
        });
    }
    carried
}

/// Why a promote or a demote of this section would be refused **by the whole operation**, the
/// postcondition included, or `None`: the change is then made if it is chosen (RFC-078 §8.3). It costs
/// the operation's own cost (the edited text is indexed once), so the Map asks it for the one row whose
/// menu is open, once per revision, and not for every row ([`level_change_refusal`] is the cheap half).
pub(crate) fn level_change_dry_run(
    outline: &Outline,
    source: &str,
    id: NodeId,
    delta: i8,
) -> Option<StructuralEditError> {
    level_change_text(outline, source, id, delta).err()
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
    let rewritten = level_change_text(doc.outline(), doc.source(), id, delta)?;
    apply_rewritten(doc, rewritten)
}

fn has_following_sibling(outline: &Outline, id: NodeId) -> Result<bool, StructuralEditError> {
    let node = outline.node(id).ok_or(StructuralEditError::StaleNode(id))?;
    let Some(parent_id) = node.parent_id else {
        return Ok(false);
    };
    let parent = outline
        .node(parent_id)
        .ok_or(StructuralEditError::StaleNode(parent_id))?;
    // Its place among them is its `ordinal` (RFC-078 §9.2): not searched for.
    if parent.children.get(node.ordinal) != Some(&id) {
        return Err(StructuralEditError::StaleNode(id));
    }
    Ok(node.ordinal + 1 < parent.children.len())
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

#[cfg(test)]
mod tests;
