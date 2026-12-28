//! Move a section to a place named by a drop: before a section, after it, or inside it (RFC-092 §3, §4).
//!
//! A pure text function, like [`super::level`]'s `level_change_text` and [`super::move_ops`]'s `moved_text`: it works
//! out the whole text a drop would write, asks every refusal of it, and the operation writes exactly that, as
//! **one** change and **one** undo step. It is not a sequence of the existing operations: each of those would be its
//! own undo entry, and a middle state could be refused when the result is not (RFC-092 §4).
//!
//! What a drop means (RFC-092 §3). S is the section dragged, with its subtree; T the section dropped on.
//!
//! | Drop | S lands | S's new level |
//! |---|---|---|
//! | `Before` T | immediately before T's heading | T's level |
//! | `After` T | immediately after T's whole section | T's level |
//! | `Into` T | after T's whole section, as its last child | T's level + 1 |
//!
//! Every heading of S shifts by the same number of levels. A drop that leaves S where it is, at the level it has,
//! is [`DropEffect::NoChange`]: nothing is written, nothing is recorded.

use std::collections::HashSet;

use crate::Document;
use crate::doc::edit::EditResult;
use crate::doc::revision::DocumentRevision;
use crate::index::builder::build_outline;
use crate::index::outline::{NodeId, Outline, SectionNode};
use crate::range::ByteRange;

use super::definitions::keeps_link_destinations;
use super::error::StructuralEditError;
use super::level::{carried_between_marker_edits, marker_edits_for};
use super::move_ops::splice_moved;
use super::preflight::{check_revision, is_descendant};
use super::{Rewritten, apply_rewritten};

/// Where a dropped section lands relative to the section it is dropped on (RFC-092 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropPosition {
    /// Immediately before the target's heading, at the target's level.
    Before,
    /// Immediately after the target's whole section, at the target's level.
    After,
    /// After the target's whole section, as its last child: one level below the target.
    Into,
}

/// What a drop would do, from the dry run: the operation does exactly this ([`DropOutcome`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropEffect {
    /// The section is already there, at that level: nothing is written and nothing is recorded.
    NoChange,
    /// The text changes, in one step.
    Moves,
}

/// What a drop did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropOutcome {
    /// The section was already there, at that level: the text, the revision and the history are as they were.
    NoChange,
    /// The section was moved, in one change and one undo step.
    Moved(EditResult),
}

/// What the drop makes of the text, or that it makes nothing.
enum Planned {
    NoChange,
    Rewrite(Rewritten),
}

/// The drop's whole text, **once every refusal is asked of it**: the preflight from the outline and the source
/// (the section and the target are there, the target is not inside the section, the levels fit, no heading is in a
/// list or a quote, no seam is) and the postcondition of the text it would make (RFC-092 §4, RFC-078 §8.1, §9.1).
/// The operation writes this text; the Document Map's drop zone asks the very same function, as a dry run.
fn dropped_text(
    outline: &Outline,
    source: &str,
    id: NodeId,
    target: NodeId,
    position: DropPosition,
) -> Result<Planned, StructuralEditError> {
    let node = outline.node(id).ok_or(StructuralEditError::StaleNode(id))?;
    let level = node.level.ok_or(StructuralEditError::CannotDeleteRoot)?;
    if target == id {
        return Err(StructuralEditError::CannotMoveSelf);
    }
    let target_node = outline
        .node(target)
        .ok_or(StructuralEditError::StaleTarget(target))?;
    // The document's own root is not a place a section is dropped on: there is no row for it, and no
    // sibling slot beside it.
    let target_level = target_node
        .level
        .ok_or(StructuralEditError::StaleTarget(target))?;
    if is_descendant(outline, id, target) {
        return Err(StructuralEditError::CannotMoveIntoDescendant);
    }

    let new_level = target_level.as_u8() as i8
        + match position {
            DropPosition::Into => 1,
            DropPosition::Before | DropPosition::After => 0,
        };
    let delta = new_level - level.as_u8() as i8;

    // Where it goes, in document order among the headings that stay: the index before which S is put.
    let subtree = outline.section_ids(id);
    let in_subtree: HashSet<NodeId> = subtree.iter().copied().collect();
    let rest: Vec<&SectionNode> = outline
        .iter()
        .filter(|n| !n.is_root() && !in_subtree.contains(&n.id))
        .collect();
    let at = match position {
        DropPosition::Before => rest.iter().position(|n| n.id == target),
        DropPosition::After | DropPosition::Into => {
            // After the last heading of the target's section that stays.
            let last = outline
                .section_ids(target)
                .into_iter()
                .rev()
                .find(|n| !in_subtree.contains(n));
            last.and_then(|last| rest.iter().position(|n| n.id == last))
                .map(|i| i + 1)
        }
    }
    .ok_or(StructuralEditError::StaleTarget(target))?;
    let now = outline
        .iter()
        .filter(|n| !n.is_root())
        .position(|n| n.id == id)
        .ok_or(StructuralEditError::StaleNode(id))?;
    if at == now && delta == 0 {
        return Ok(Planned::NoChange);
    }

    // A heading in a list item or quote cannot be taken out of it (RFC-078 §7.4): refused, with the list-or-quote
    // words, as a section moved to the end of its parent is.
    if subtree
        .iter()
        .any(|n| outline.node(*n).is_some_and(|n| n.in_container))
    {
        return Err(StructuralEditError::UnsupportedHeadingStyle);
    }
    // A section's range ends where the next heading's `#` begins, after that heading's `> ` or `- `, so cutting a
    // section carries that prefix along, and so does putting it down after another: the heading that follows S
    // and the one that follows the section it is put after must not be in a container. A drop before a heading in
    // a container would go into the middle of its line.
    let seams_in_a_container = |section: NodeId| {
        outline
            .last_in_section(section)
            .and_then(|last| outline.following(last.id))
            .is_some_and(|n| n.in_container)
    };
    if seams_in_a_container(id) {
        return Err(StructuralEditError::UnsupportedHeadingStyle);
    }
    match position {
        DropPosition::Before => {
            if target_node.in_container {
                return Err(StructuralEditError::UnsupportedHeadingStyle);
            }
        }
        DropPosition::After | DropPosition::Into => {
            if seams_in_a_container(target) {
                return Err(StructuralEditError::UnsupportedHeadingStyle);
            }
        }
    }

    // The levels: every heading of S by the same number, the ones the level change has, and nothing else.
    let marker_edits = marker_edits_for(outline, source, &subtree, delta)?;

    let src_range = node.full_range;
    let mut shifted = source[src_range.as_range()].to_string();
    for (start, old_len, new_marker) in marker_edits.iter().rev() {
        let local = start - src_range.start;
        shifted.replace_range(local..local + old_len, new_marker);
    }
    let insert_pos = match position {
        DropPosition::Before => target_node.heading_range.start,
        DropPosition::After | DropPosition::Into => target_node.full_range.end,
    };
    let (new_source, section_start, carried) =
        splice_moved(source, src_range, insert_pos, &shifted, |to| {
            carried_between_marker_edits(src_range, to, &marker_edits)
        })
        .ok_or(StructuralEditError::CannotMoveIntoDescendant)?;

    // The postcondition is asked of the text this would produce, before anything is changed, so that a refusal
    // leaves the text, the revision and the history as they are (RFC-078 §7.1).
    if !keeps_the_drop(outline, &new_source, &subtree, &rest, at, delta)?
        || !keeps_link_destinations(source, &new_source)
    {
        return Err(StructuralEditError::ReadsDifferently);
    }
    Ok(Planned::Rewrite(Rewritten {
        section_start,
        section_from: src_range.start,
        new_source,
        span: ByteRange {
            start: src_range.start.min(insert_pos),
            end: src_range.end.max(insert_pos),
        },
        carried,
    }))
}

/// Whether `after`, the text a drop would produce, is read as the outline it was meant to make (RFC-092 §4,
/// RFC-078 §8.1): the same headings with the same titles, **in the container each was in**, the section and what is
/// under it at its new place and `delta` levels away, and every other heading at the level it had.
fn keeps_the_drop(
    before: &Outline,
    after: &str,
    subtree: &[NodeId],
    rest: &[&SectionNode],
    at: usize,
    delta: i8,
) -> Result<bool, StructuralEditError> {
    let after = build_outline(after)?;
    fn row(n: &SectionNode, shift: i8) -> (i8, &str, bool) {
        let level = n.level.map_or(0, |l| l.as_u8() as i8) + shift;
        (level, n.title.as_str(), n.in_container)
    }
    let moved: Vec<_> = subtree
        .iter()
        .filter_map(|id| before.node(*id))
        .map(|n| row(n, delta))
        .collect();
    let mut expected: Vec<(i8, &str, bool)> = Vec::with_capacity(rest.len() + moved.len());
    expected.extend(rest[..at].iter().map(|n| row(n, 0)));
    expected.extend(moved);
    expected.extend(rest[at..].iter().map(|n| row(n, 0)));
    let got: Vec<(i8, &str, bool)> = after
        .iter()
        .filter(|n| !n.is_root())
        .map(|n| row(n, 0))
        .collect();
    Ok(expected == got)
}

/// Why a drop would be refused, or what it would do: the whole operation's answer, the postcondition included,
/// without changing anything (RFC-092 §5). It costs the operation's own cost (the edited text is indexed once), so
/// the Map asks it once per (source, target, position, revision) and keeps the answer.
pub fn move_section_to_dry_run(
    outline: &Outline,
    source: &str,
    id: NodeId,
    target: NodeId,
    position: DropPosition,
) -> Result<DropEffect, StructuralEditError> {
    Ok(match dropped_text(outline, source, id, target, position)? {
        Planned::NoChange => DropEffect::NoChange,
        Planned::Rewrite(_) => DropEffect::Moves,
    })
}

/// Moves the full section subtree of `id` to the place `position` names at `target`, shifting every heading of the
/// subtree by the same number of levels, in one change (RFC-092 §3, §4). The bytes of everything else are as they
/// were.
pub(crate) fn move_section_to(
    doc: &mut Document,
    id: NodeId,
    target: NodeId,
    position: DropPosition,
    base_rev: DocumentRevision,
) -> Result<DropOutcome, StructuralEditError> {
    check_revision(doc, base_rev)?;
    match dropped_text(doc.outline(), doc.source(), id, target, position)? {
        Planned::NoChange => Ok(DropOutcome::NoChange),
        Planned::Rewrite(rewritten) => apply_rewritten(doc, rewritten).map(DropOutcome::Moved),
    }
}

#[cfg(test)]
mod tests;
