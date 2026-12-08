//! Markdown capability computation, ported from `omriss-ui`'s shipped
//! `compute_capabilities` (RFC-049) so it can be tested at the core level
//! ahead of `MarkdownAdapter` (RFC-053 S4).
//!
//! This duplicates, rather than moves,
//! `crates/ui/src/session/document_map_bridge.rs::compute_capabilities` (and
//! the sibling lookup it reads from
//! `crates/ui/src/editor/navigation.rs::sibling_info`): `omriss-ui` keeps its
//! own copy until RFC-053 S3 reconciles it onto these types. The duplication
//! is temporary and intentional (RFC-053 task-breakdown-pr-plan, S2).

use crate::doc::structural::{
    MoveTarget, StructuralEditError, level_change_dry_run, level_change_refusal, move_dry_run,
};
use crate::index::outline::HeadingLevel;
use crate::{NodeId, Outline};

use super::{Capability, CapabilityReason, NodeCapabilities};

/// Computes per-action capabilities for a Markdown section node.
///
/// `id` must be a non-root node that exists in `outline`; the document root
/// has no per-action capabilities of its own — callers use
/// [`NodeCapabilities::hidden`] for it, exactly as `omriss-ui` does today.
///
/// `source` is the text `outline` was built from: whether a heading is underlined (setext) or
/// marked with `#` is in it, and a setext heading has only two levels (RFC-078).
pub fn markdown_node_capabilities(outline: &Outline, source: &str, id: NodeId) -> NodeCapabilities {
    let node = outline
        .node(id)
        .expect("markdown_node_capabilities: id must exist in outline");
    let (prev_sibling, next_sibling) = sibling_neighbors(outline, id);

    // can_move_up: has a previous sibling.
    let can_move_up = if prev_sibling.is_some() {
        Capability::Allowed
    } else {
        Capability::Disabled {
            reason: CapabilityReason::NoSibling,
        }
    };

    // can_move_down: has a next sibling.
    let can_move_down = if next_sibling.is_some() {
        Capability::Allowed
    } else {
        Capability::Disabled {
            reason: CapabilityReason::NoSibling,
        }
    };

    // can_move_inside_previous (demote): needs a previous sibling to move
    // into, and must not already be at the maximum heading depth.
    let can_move_inside_previous = if prev_sibling.is_some() {
        // The operation's own preflight, over the node and everything under it (RFC-078 §7.3): a
        // level limit anywhere in the subtree, a setext H2 that would need an H3, a heading behind a
        // list or quote prefix. There is one rule, not a copy of it.
        capability_of(level_change_refusal(outline, source, id, 1))
    } else {
        Capability::Disabled {
            reason: CapabilityReason::NoSibling,
        }
    };

    // can_move_out_one_level (promote): needs a parent that is not the root,
    // and must not already be at the minimum heading depth.
    let can_move_out_one_level = {
        let is_root_child = node
            .parent_id
            .map(|pid| pid == outline.root_id())
            .unwrap_or(true);
        if is_root_child {
            Capability::Disabled {
                reason: CapabilityReason::NoParent,
            }
        } else {
            let at_min_depth = node.level.map(|l| l == HeadingLevel::H1).unwrap_or(false);
            if at_min_depth {
                Capability::Disabled {
                    reason: CapabilityReason::NoParent,
                }
            } else {
                capability_of(level_change_refusal(outline, source, id, -1))
            }
        }
    };

    // can_join_with_previous: needs a previous sibling without children.
    // Removing a heading after a sibling subtree can make the joined body
    // parse under the previous sibling's last child instead of the sibling.
    let can_join_with_previous = if let Some(prev_id) = prev_sibling {
        let prev = outline.node(prev_id).expect("sibling id is valid");
        if prev.children.is_empty() {
            Capability::Allowed
        } else {
            Capability::Disabled {
                reason: CapabilityReason::UnsafePreservation,
            }
        }
    } else {
        Capability::Disabled {
            reason: CapabilityReason::NoSibling,
        }
    };

    NodeCapabilities {
        can_select: Capability::Allowed,
        can_edit_content: Capability::Allowed,
        can_add_inside: Capability::Allowed,
        can_add_after: Capability::Allowed,
        can_rename: Capability::Allowed,
        can_move_up,
        can_move_down,
        can_move_inside_previous,
        can_move_out_one_level,
        can_join_with_previous,
        can_delete: Capability::Allowed,
        can_show_plain_text: Capability::Allowed,
    }
}

/// The capabilities of `id` with its two level changes and its two moves **exact** (RFC-078 §8.3,
/// §9.1): each one the cheap preflight allows is run as the whole operation, postcondition included,
/// on the text, and is offered only if it would be made.
///
/// [`markdown_node_capabilities`] is asked for every row on every revision and runs the preflight only
/// (a change is then refused in the same words as the operation refuses it, but one that only the edited
/// text can tell is still offered). This one costs the operation's own cost, indexing the edited text
/// once for each change, so the Document Map asks it for the one row whose menu is open,
/// once per revision. `cheap` is that row's capabilities as the first function gave them.
pub fn markdown_exact_capabilities(
    outline: &Outline,
    source: &str,
    id: NodeId,
    cheap: &NodeCapabilities,
) -> NodeCapabilities {
    let mut caps = cheap.clone();
    let (prev_sibling, next_sibling) = sibling_neighbors(outline, id);
    let moved = |target: Option<MoveTarget>, row: &Capability| match target {
        Some(target) if row.is_allowed() => {
            capability_of(move_dry_run(outline, source, id, target))
        }
        _ => row.clone(),
    };
    caps.can_move_up = moved(prev_sibling.map(MoveTarget::Before), &cheap.can_move_up);
    caps.can_move_down = moved(next_sibling.map(MoveTarget::After), &cheap.can_move_down);
    if caps.can_move_inside_previous.is_allowed() {
        caps.can_move_inside_previous = capability_of(level_change_dry_run(outline, source, id, 1));
    }
    if caps.can_move_out_one_level.is_allowed() {
        caps.can_move_out_one_level = capability_of(level_change_dry_run(outline, source, id, -1));
    }
    caps
}

/// The capability a level change has, given what the operation's preflight says of it.
fn capability_of(refusal: Option<StructuralEditError>) -> Capability {
    let Some(error) = refusal else {
        return Capability::Allowed;
    };
    let reason = match error {
        StructuralEditError::SetextHasTwoLevels => CapabilityReason::SetextTwoLevels,
        StructuralEditError::InvalidLevel => CapabilityReason::LevelLimit,
        StructuralEditError::UnsupportedHeadingStyle => CapabilityReason::ListOrQuote,
        StructuralEditError::ReadsDifferently => CapabilityReason::ReadsDifferently,
        _ => CapabilityReason::UnsafePreservation,
    };
    Capability::Disabled { reason }
}

/// Returns `(previous sibling, next sibling)` of `id` within its parent's
/// children, or `(None, None)` if `id` has no entry in `outline`.
///
/// A scoped port of `omriss_ui::editor::navigation::sibling_info`: that
/// function also reports `parent` and `first_child` for zoom/back-forward
/// navigation, neither of which capability computation reads (the shipped
/// `compute_capabilities` re-derives its own parent check directly from
/// `node.parent_id`), so only the two fields capability computation actually
/// uses are ported here.
///
/// `pub(crate)` because `MarkdownAdapter::structure_command` (RFC-053 S4b)
/// also needs sibling lookup for `MoveDirection::Up`/`Down`, mirroring the
/// shipped `move_focused_up`/`move_focused_down` in
/// `omriss_ui::session::structural`.
pub(crate) fn sibling_neighbors(outline: &Outline, id: NodeId) -> (Option<NodeId>, Option<NodeId>) {
    let Some(node) = outline.node(id) else {
        return (None, None);
    };
    let siblings = node
        .parent_id
        .and_then(|pid| outline.node(pid))
        .map(|p| p.children.as_slice())
        .unwrap_or(&[]);

    // A node's `ordinal` is its place among its parent's children, so nothing is searched: the Map asks
    // this for every row (RFC-078 §9.2), and a heading may have thousands of children.
    let at = node.ordinal;
    let prev = at.checked_sub(1).and_then(|i| siblings.get(i).copied());
    let next = siblings.get(at + 1).copied();
    (prev, next)
}
