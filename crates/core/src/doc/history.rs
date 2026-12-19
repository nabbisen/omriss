//! Operation-based undo/redo for committed body edits (RFC-044).
//!
//! Every successful mutation records both directions explicitly: the text it
//! removed and the text it inserted, with their ranges in the respective
//! coordinate spaces. Undo and redo are ordinary revision-incrementing
//! mutations applied by [`crate::Document`]; this module only owns the stacks.

use crate::doc::revision::DocumentRevision;
use crate::range::ByteRange;

/// Default bound on retained history entries; oldest entries drop first.
pub const DEFAULT_HISTORY_CAPACITY: usize = 100;

/// A reversible record of one committed edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditRecord {
    /// Range that was replaced, in pre-edit coordinates.
    pub replaced_range: ByteRange,
    /// Text that the edit removed.
    pub old_text: String,
    /// Range the replacement occupies, in post-edit coordinates.
    pub new_range: ByteRange,
    /// Text that the edit inserted.
    pub new_text: String,
    pub revision_before: DocumentRevision,
    pub revision_after: DocumentRevision,
    /// For a move or a level change: where the heading of the section acted on started before the
    /// edit and starts after it (RFC-090 §18), so that undoing and redoing it can say where the
    /// section is. `None` for every other edit.
    pub section: Option<SectionMoved>,
}

/// Where the heading of a section started, before an edit and after it, each in the coordinates of
/// its own text (RFC-090 §18).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionMoved {
    pub before: usize,
    pub after: usize,
    /// What the edit carried over unchanged, so that **any** section whose heading it did not remove can be
    /// found after it, and after its undo and redo (RFC-090 §19).
    pub carried: Vec<Carried>,
}

/// A run of `len` bytes that an edit moved without changing: from `from` in the text before it to `to` in
/// the text after it (both whole-text offsets). An edit that rewrites a span of the text (a move, a level
/// change) lists what it kept of the span, so that the sections in it are not lost with it (RFC-090 §19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carried {
    pub from: usize,
    pub len: usize,
    pub to: usize,
}

impl Carried {
    /// The same run, seen from the text after the edit: what undoing the edit carries back.
    pub const fn inverse(self) -> Self {
        Self {
            from: self.to,
            len: self.len,
            to: self.from,
        }
    }
}

/// Undo/redo stacks over [`EditRecord`]s.
#[derive(Debug, Clone, Default)]
pub struct EditHistory {
    undo_stack: Vec<EditRecord>,
    redo_stack: Vec<EditRecord>,
}

impl EditHistory {
    /// Records a freshly applied edit; clears the redo stack and enforces
    /// the capacity bound.
    pub(crate) fn record(&mut self, record: EditRecord) {
        self.redo_stack.clear();
        self.undo_stack.push(record);
        if self.undo_stack.len() > DEFAULT_HISTORY_CAPACITY {
            self.undo_stack.remove(0);
        }
    }

    /// Pops the most recent edit for undoing.
    pub(crate) fn pop_undo(&mut self) -> Option<EditRecord> {
        self.undo_stack.pop()
    }

    /// Pops the most recently undone edit for redoing.
    pub(crate) fn pop_redo(&mut self) -> Option<EditRecord> {
        self.redo_stack.pop()
    }

    /// Pushes an undone edit onto the redo stack.
    pub(crate) fn push_redo(&mut self, record: EditRecord) {
        self.redo_stack.push(record);
    }

    /// Pushes a redone edit back onto the undo stack (no redo clearing).
    pub(crate) fn push_undo(&mut self, record: EditRecord) {
        self.undo_stack.push(record);
    }

    /// Whether an undo is available.
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Whether a redo is available.
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}
