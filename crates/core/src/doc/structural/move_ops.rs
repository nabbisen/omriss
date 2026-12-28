//! Move section (RFC-024).

use crate::Document;
use crate::doc::edit::EditResult;
use crate::doc::revision::DocumentRevision;
use crate::index::outline::{NodeId, Outline};
use crate::range::ByteRange;

use super::definitions::keeps_link_destinations;
use super::error::StructuralEditError;
use super::preflight::{check_revision, document_newline, is_descendant, joining_separator};
use super::{Rewritten, apply_rewritten};
use crate::doc::history::Carried;

/// Where to place a moved section relative to another node (RFC-024).
///
/// `AsFirstChildOf`/`AsLastChildOf` were withdrawn in RFC-065 §4/B7
/// (breaking change, owner-decided 2026-09-01, recorded in RFC-024's
/// Status field): neither ever adjusted heading levels, so neither ever
/// actually created a child — `AsLastChildOf` was a duplicate of `After`,
/// and `AsFirstChildOf` split the target's own body instead of nesting
/// under it. The GUI never called either. Real child-placement semantics
/// are re-proposed by RFC-058, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveTarget {
    /// Place the moved section immediately before `node` (same parent level).
    Before(NodeId),
    /// Place the moved section immediately after `node` (same parent level).
    After(NodeId),
}

/// `source` with the text of `src_range` cut out and `moved` (the same text, or the same text with its
/// headings' levels changed) put at `insert_pos`, with the seams between the four pieces made safe
/// (RFC-065 §4.1). Returns the new text, where the moved section starts in it, and what the splice leaves
/// as it was (RFC-090 §19): `carry_moved(to)` says what of the moved section is kept, from where it now
/// stands. `None` when `insert_pos` is inside the cut range.
///
/// The one splice of a move (RFC-024) and of a drop (RFC-092 §4).
pub(super) fn splice_moved(
    source: &str,
    src_range: ByteRange,
    insert_pos: usize,
    moved: &str,
    carry_moved: impl FnOnce(usize) -> Vec<Carried>,
) -> Option<(String, usize, Vec<Carried>)> {
    let newline = document_newline(source);
    // Each branch concatenates four pieces and therefore has three seams
    // (RFC-065 §4.1): every one of them used to be protected by a real
    // document boundary (the moved node's own heading newline, or the gap
    // it used to occupy) that the move removes, so each is checked with
    // `joining_separator` rather than assumed safe.
    let section_start;
    // What the move leaves as it was, and where that stands now (RFC-090 §19): the section moved, and the
    // sections it went past.
    let mut carried: Vec<Carried> = Vec::with_capacity(2);
    let new_source = if insert_pos <= src_range.start {
        // Inserting before the source range: A | moved | C | D.
        let a = &source[..insert_pos];
        let c = &source[insert_pos..src_range.start];
        let d = &source[src_range.end..];
        let sep_ab = joining_separator(a, moved, newline);
        let sep_bc = joining_separator(moved, c, newline);
        let sep_cd = joining_separator(c, d, newline);
        let mut s =
            String::with_capacity(source.len() + sep_ab.len() + sep_bc.len() + sep_cd.len());
        s.push_str(a);
        s.push_str(sep_ab);
        section_start = s.len();
        carried.extend(carry_moved(section_start));
        s.push_str(moved);
        s.push_str(sep_bc);
        carried.push(Carried {
            from: insert_pos,
            len: c.len(),
            to: s.len(),
        });
        s.push_str(c);
        s.push_str(sep_cd);
        s.push_str(d);
        s
    } else if insert_pos >= src_range.end {
        // Inserting after the source range: A | B | moved | D.
        let a = &source[..src_range.start];
        let b = &source[src_range.end..insert_pos];
        let d = &source[insert_pos..];
        let sep_ab = joining_separator(a, b, newline);
        let sep_bc = joining_separator(b, moved, newline);
        let sep_cd = joining_separator(moved, d, newline);
        let mut s =
            String::with_capacity(source.len() + sep_ab.len() + sep_bc.len() + sep_cd.len());
        s.push_str(a);
        s.push_str(sep_ab);
        carried.push(Carried {
            from: src_range.end,
            len: b.len(),
            to: s.len(),
        });
        s.push_str(b);
        s.push_str(sep_bc);
        section_start = s.len();
        carried.extend(carry_moved(section_start));
        s.push_str(moved);
        s.push_str(sep_cd);
        s.push_str(d);
        s
    } else {
        // The insertion point is inside the cut range.
        return None;
    };
    Some((new_source, section_start, carried))
}

/// What a move of `id` to `target` writes, once every refusal is asked of it: the operation
/// writes this text, and the Document Map's open row menu runs this very function to know whether the
/// move it offers will be made.
fn moved_text(
    outline: &Outline,
    source: &str,
    id: NodeId,
    target: MoveTarget,
) -> Result<Rewritten, StructuralEditError> {
    let src_node = outline.node(id).ok_or(StructuralEditError::StaleNode(id))?;
    if src_node.is_root() {
        return Err(StructuralEditError::CannotDeleteRoot);
    }
    let src_range = src_node.full_range;

    // Resolve insertion point and validate.
    let target_id = match target {
        MoveTarget::Before(t) | MoveTarget::After(t) => t,
    };
    if target_id == id {
        return Err(StructuralEditError::CannotMoveSelf);
    }
    let target_node = outline
        .node(target_id)
        .ok_or(StructuralEditError::StaleTarget(target_id))?;

    // Prevent moving into a descendant.
    if is_descendant(outline, id, target_id) {
        return Err(StructuralEditError::CannotMoveIntoDescendant);
    }

    let insert_pos = match target {
        MoveTarget::Before(_) => target_node.heading_range.start,
        MoveTarget::After(_) => target_node.full_range.end,
    };

    // Build the new source string without any offset arithmetic.
    let moved = source[src_range.as_range()].to_string();
    let (new_source, section_start, carried) =
        splice_moved(source, src_range, insert_pos, &moved, |to| {
            vec![Carried {
                from: src_range.start,
                len: moved.len(),
                to,
            }]
        })
        .ok_or(StructuralEditError::CannotMoveIntoDescendant)?;

    // A move can put a second `[x]: …` definition before the first (RFC-078 §9.1).
    if !keeps_link_destinations(source, &new_source) {
        return Err(StructuralEditError::ReadsDifferently);
    }
    // What was rewritten: from the first of the two places to the last.
    Ok(Rewritten {
        section_start,
        section_from: src_range.start,
        new_source,
        span: ByteRange {
            start: src_range.start.min(insert_pos),
            end: src_range.end.max(insert_pos),
        },
        carried,
    })
}

/// Why a move would be refused, or `None`: it is then made if it is chosen.
pub(crate) fn move_dry_run(
    outline: &Outline,
    source: &str,
    id: NodeId,
    target: MoveTarget,
) -> Option<StructuralEditError> {
    moved_text(outline, source, id, target).err()
}

/// Moves the full section subtree of `id` to `target`.
/// The exact source bytes are preserved; no blank-line normalization occurs.
pub(crate) fn move_section(
    doc: &mut Document,
    id: NodeId,
    target: MoveTarget,
    base_rev: DocumentRevision,
) -> Result<EditResult, StructuralEditError> {
    check_revision(doc, base_rev)?;
    let rewritten = moved_text(doc.outline(), doc.source(), id, target)?;
    apply_rewritten(doc, rewritten)
}
