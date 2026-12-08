//! Structural edit error taxonomy (RFC-026 conflict taxonomy).

use crate::doc::revision::DocumentRevision;
use crate::error::{EditError, IndexError};
use crate::index::outline::NodeId;

/// Errors raised by structural editing operations (RFC-026 conflict taxonomy).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructuralEditError {
    /// The edit was based on a stale revision; caller must reload (RFC-002).
    RevisionMismatch {
        expected: DocumentRevision,
        actual: DocumentRevision,
    },
    /// Source node no longer exists in the current outline.
    StaleNode(NodeId),
    /// Target node no longer exists in the current outline (move ops).
    StaleTarget(NodeId),
    /// A setext heading whose lines sit behind a container prefix (`- `, `> `): its underline
    /// is not found whole at the start of its line, so a level change is not offered, as before
    /// RFC-078 (it is never guessed at).
    UnsupportedHeadingStyle,
    /// A setext heading would have to go beyond two levels. Setext has only `===` (H1) and
    /// `---` (H2); going further would rewrite the heading in `#` style, which a level change
    /// never does (RFC-078 §3.2, §3.3).
    SetextHasTwoLevels,
    /// Cannot promote an H1 or demote an H6.
    InvalidLevel,
    /// Cannot move a section into one of its own descendants.
    CannotMoveIntoDescendant,
    /// Cannot move a section before/after itself.
    CannotMoveSelf,
    /// The operation requires a focused section, but no section is focused.
    NoFocusedSection,
    /// Cannot delete the synthetic root node.
    CannotDeleteRoot,
    /// No adjacent sibling of the right kind to merge with.
    NoAdjacentSibling,
    /// Operation would risk moving content under the wrong section, or, for an
    /// insertion, would not produce exactly the section asked for.
    UnsafePreservation,
    /// A level change or a move would make the text read differently, found in the text it would make,
    /// before anything is written (RFC-078 §7.1, §8.1, §9.1): a level change, a heading lost or found,
    /// in another container or at another level; either, a link reference label leading somewhere else.
    /// Said only of that postcondition: the refusals of a merge or an insertion are
    /// [`StructuralEditError::UnsafePreservation`].
    ReadsDifferently,
    /// The split offset is not a legal insertion point: it is outside the section
    /// (past the end of its last subsection), strictly inside a heading line, inside
    /// a character, or between the CR and the LF of one line ending.
    InvalidSplitOffset,
    /// Section title is empty or cannot be represented safely.
    InvalidTitle,
    /// The underlying text replacement failed (re-index error or invalid range).
    Edit(EditError),
}

impl std::fmt::Display for StructuralEditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RevisionMismatch { expected, actual } => write!(
                f,
                "revision mismatch: document is at {expected:?}, edit based on {actual:?}"
            ),
            Self::StaleNode(id) => write!(f, "source node stale: {id:?}"),
            Self::StaleTarget(id) => write!(f, "target node stale: {id:?}"),
            Self::UnsupportedHeadingStyle => write!(
                f,
                "this heading sits inside a list or quote in a form omriss does not change the level of"
            ),
            Self::SetextHasTwoLevels => write!(
                f,
                "setext headings have only two levels: going further would rewrite this heading in # style"
            ),
            Self::InvalidLevel => write!(
                f,
                "heading level limit reached (H1 cannot be promoted; H6 cannot be demoted)"
            ),
            Self::CannotMoveIntoDescendant => {
                write!(f, "cannot move a section into its own descendant")
            }
            Self::CannotMoveSelf => write!(f, "source and target are the same section"),
            Self::NoFocusedSection => write!(f, "no focused section"),
            Self::CannotDeleteRoot => write!(f, "cannot delete the root node"),
            Self::NoAdjacentSibling => write!(f, "no adjacent sibling to merge with"),
            Self::UnsafePreservation => write!(f, "operation could change unrelated structure"),
            Self::ReadsDifferently => write!(
                f,
                "the change would make the document read as a different outline"
            ),
            Self::InvalidSplitOffset => write!(f, "split offset is not a legal insertion point"),
            Self::InvalidTitle => write!(f, "section title is empty or invalid"),
            Self::Edit(e) => write!(f, "underlying edit error: {e}"),
        }
    }
}

impl std::error::Error for StructuralEditError {}

impl From<EditError> for StructuralEditError {
    fn from(e: EditError) -> Self {
        Self::Edit(e)
    }
}

impl From<IndexError> for StructuralEditError {
    fn from(e: IndexError) -> Self {
        Self::Edit(EditError::IndexAfterEdit(e))
    }
}
