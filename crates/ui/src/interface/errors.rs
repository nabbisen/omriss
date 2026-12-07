//! `StructureErrorKind` -> friendly message mapping (RFC-053 §11, RFC-054 J4).
//!
//! Closes RFC-053 acceptance criterion 10. `omriss-core` produces a typed
//! `StructureErrorKind` and never names a catalog key (RFC-001) — the same
//! split already established for `CapabilityReason`
//! (`crate::interface::document_map::CapabilityReasonCatalogKey`).
//! `omriss-ui` owns the mapping to a localized string, at render time.
//!
//! The `match` below has no wildcard arm: adding a `StructureErrorKind`
//! variant without updating it is a compile error, not a silent fallback to
//! the raw key (RFC-054 §7 J4: "make the mapping exhaustive so a later
//! variant without a message fails the build rather than falling back
//! silently").

use omriss_core::{StructuralEditError, StructureErrorKind};

/// Maps a core-owned [`StructureErrorKind`] to its i18n catalog key.
pub trait StructureErrorKindCatalogKey {
    /// Returns the i18n catalog key for this error kind.
    fn catalog_key(self) -> &'static str;
}

impl StructureErrorKindCatalogKey for StructureErrorKind {
    fn catalog_key(self) -> &'static str {
        match self {
            Self::InvalidSyntax => "structure_error.invalid_syntax",
            Self::UnsupportedFeature => "structure_error.unsupported_feature",
            Self::UnsafeRange => "structure_error.unsafe_range",
            Self::TooLarge => "structure_error.too_large",
            Self::InternalInvariantFailed => "structure_error.internal_invariant_failed",
        }
    }
}

/// The words for a structural operation the document refused (RFC-090 §10): what the status line
/// says when a row-menu move, level change or join is not done.
///
/// No wildcard arm: a new [`StructuralEditError`] without words is a compile error. The
/// operations the menu offers are disabled with a reason where the Document Map knows they would
/// be refused, so most of these are reached only when the document changed under the menu.
pub fn structural_refusal_key(error: &StructuralEditError) -> &'static str {
    match error {
        StructuralEditError::RevisionMismatch { .. } => "error.stale_edit",
        StructuralEditError::StaleNode(_)
        | StructuralEditError::StaleTarget(_)
        | StructuralEditError::NoFocusedSection => "error.struct.stale_node",
        StructuralEditError::UnsupportedHeadingStyle => "error.struct.unsupported_style",
        StructuralEditError::SetextHasTwoLevels => "capability.disabled.setext_two_levels",
        StructuralEditError::InvalidLevel => "error.struct.level_limit",
        StructuralEditError::CannotMoveIntoDescendant => "error.struct.cannot_move_into_descendant",
        // What a change would do to how the document is read (RFC-078 §7.1): said as it is.
        StructuralEditError::UnsafePreservation => "error.struct.reads_differently",
        StructuralEditError::CannotMoveSelf
        | StructuralEditError::CannotDeleteRoot
        | StructuralEditError::NoAdjacentSibling
        | StructuralEditError::InvalidSplitOffset
        | StructuralEditError::InvalidTitle
        | StructuralEditError::Edit(_) => "error.struct.not_done",
    }
}

#[cfg(test)]
mod refusal_tests {
    use super::structural_refusal_key;
    use omriss_core::{NodeId, StructuralEditError};

    /// Each refusal says what is true of it (RFC-090 §10): a level at its limit is not "stale",
    /// a setext heading's two levels is its own reason, a refusal with no more to say says the
    /// document is as it was.
    #[test]
    fn each_refusal_has_its_own_words() {
        let id = NodeId(1);
        for (error, key) in [
            (
                StructuralEditError::InvalidLevel,
                "error.struct.level_limit",
            ),
            (
                StructuralEditError::SetextHasTwoLevels,
                "capability.disabled.setext_two_levels",
            ),
            (
                StructuralEditError::UnsupportedHeadingStyle,
                "error.struct.unsupported_style",
            ),
            (
                StructuralEditError::StaleNode(id),
                "error.struct.stale_node",
            ),
            (
                StructuralEditError::StaleTarget(id),
                "error.struct.stale_node",
            ),
            (
                StructuralEditError::NoFocusedSection,
                "error.struct.stale_node",
            ),
            (
                StructuralEditError::CannotMoveIntoDescendant,
                "error.struct.cannot_move_into_descendant",
            ),
            (
                StructuralEditError::NoAdjacentSibling,
                "error.struct.not_done",
            ),
            (
                StructuralEditError::UnsafePreservation,
                "error.struct.reads_differently",
            ),
        ] {
            assert_eq!(structural_refusal_key(&error), key, "{error:?}");
        }
    }
}
