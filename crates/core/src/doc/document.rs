//! The canonical document model (RFC-002) and its public API (RFC-005).
//!
//! The raw Markdown source text is the only canonical representation. The
//! outline is a derived index rebuilt after every committed mutation, and the
//! saved file is always the canonical text written back verbatim — never an
//! AST serialization.

use std::collections::VecDeque;

use crate::doc::edit::{EditResult, ReplaceSectionBody};
use crate::doc::history::{Carried, DEFAULT_HISTORY_CAPACITY, EditHistory, EditRecord};
use crate::doc::revision::DocumentRevision;
use crate::error::{DocumentError, EditError};
use crate::index::builder::build_outline;
use crate::index::outline::{HeadingLevel, NodeId, Outline};
use crate::range::{ByteRange, RangeError};

/// Backing storage for the canonical text (RFC-002).
///
/// M0/M1 use a `String`; the enum keeps room for a rope-backed variant once
/// measurements justify it, without changing the public `Document` API.
#[derive(Debug, Clone)]
enum TextBuffer {
    String(String),
}

impl TextBuffer {
    fn from_string(text: String) -> Self {
        TextBuffer::String(text)
    }

    fn as_str(&self) -> &str {
        match self {
            TextBuffer::String(s) => s,
        }
    }

    fn slice(&self, range: ByteRange) -> Result<&str, RangeError> {
        let source = self.as_str();
        range.validate_in(source)?;
        Ok(&source[range.as_range()])
    }

    fn replace(&mut self, range: ByteRange, replacement: &str) -> Result<(), RangeError> {
        range.validate_in(self.as_str())?;
        match self {
            TextBuffer::String(s) => s.replace_range(range.as_range(), replacement),
        }
        Ok(())
    }
}

/// A lightweight projection of one outline node for UI lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineItem {
    pub id: NodeId,
    pub title: String,
    /// `None` for the synthetic root.
    pub level: Option<HeadingLevel>,
    pub child_count: usize,
}

/// A stable projection of one focused section (RFC-005): everything the UI
/// needs for breadcrumbs, the focus editor, and direct child cards, without
/// traversing core internals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusSnapshot {
    pub node_id: NodeId,
    pub title: String,
    /// `None` when the root (pre-heading content) is focused.
    pub level: Option<HeadingLevel>,
    /// Exact body text of the focused section.
    pub body: String,
    /// Immediate children in source order.
    pub children: Vec<OutlineItem>,
    /// Breadcrumb path from the root to this node, inclusive.
    pub path: Vec<OutlineItem>,
    /// Revision this snapshot was taken from; commits carry it back.
    pub revision: DocumentRevision,
}

/// The canonical Markdown document and its derived state.
#[derive(Debug, Clone)]
pub struct Document {
    text: TextBuffer,
    outline: Outline,
    revision: DocumentRevision,
    history: EditHistory,
    /// What each of the latest changes replaced, undo and redo included, oldest first: how an offset of
    /// an earlier revision is carried to this one ([`Document::map_offset_since`]). No text is kept.
    journal: VecDeque<Replaced>,
}

/// One change of the text: the revision it was made to, the range it replaced and the length it put there.
#[derive(Debug, Clone)]
struct Replaced {
    from: DocumentRevision,
    range: ByteRange,
    new_len: usize,
    /// What the change kept of `range`, moved (RFC-090 §19). Empty for a change that kept nothing of it.
    carried: Vec<Carried>,
}

impl Document {
    /// Parses Markdown text into a document. The text is stored verbatim as
    /// the canonical source; only the outline is derived from it.
    pub fn parse(markdown: String) -> Result<Self, DocumentError> {
        let outline = build_outline(&markdown)?;
        Ok(Self {
            text: TextBuffer::from_string(markdown),
            outline,
            revision: DocumentRevision::INITIAL,
            history: EditHistory::default(),
            journal: VecDeque::new(),
        })
    }

    /// Decodes bytes as UTF-8 and parses them. Non-UTF-8 input is rejected
    /// without modification (load boundary used by the desktop crate).
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, DocumentError> {
        let text = String::from_utf8(bytes).map_err(|_| DocumentError::InvalidUtf8)?;
        Self::parse(text)
    }

    /// The full canonical source text. Saving writes exactly this.
    pub fn source(&self) -> &str {
        self.text.as_str()
    }

    /// Current document revision.
    pub fn revision(&self) -> DocumentRevision {
        self.revision
    }

    /// The derived outline index.
    pub fn outline(&self) -> &Outline {
        &self.outline
    }

    /// Exact body text of one section.
    pub fn section_body(&self, id: NodeId) -> Result<&str, DocumentError> {
        let node = self
            .outline
            .node(id)
            .ok_or(DocumentError::NodeNotFound(id))?;
        Ok(self.text.slice(node.body_range)?)
    }

    /// Builds the focus projection for one node (RFC-005).
    pub fn focus_snapshot(&self, id: NodeId) -> Result<FocusSnapshot, DocumentError> {
        let node = self
            .outline
            .node(id)
            .ok_or(DocumentError::NodeNotFound(id))?;
        let item = |id: NodeId| -> Option<OutlineItem> {
            self.outline.node(id).map(|n| OutlineItem {
                id: n.id,
                title: n.title.clone(),
                level: n.level,
                child_count: n.children.len(),
            })
        };
        let children = node.children.iter().filter_map(|c| item(*c)).collect();
        let path = self
            .outline
            .path(id)
            .unwrap_or_default()
            .iter()
            .filter_map(|n| item(n.id))
            .collect();
        Ok(FocusSnapshot {
            node_id: node.id,
            title: node.title.clone(),
            level: node.level,
            body: self.text.slice(node.body_range)?.to_string(),
            children,
            path,
            revision: self.revision,
        })
    }

    /// Replaces one section body (RFC-004 semantics): the heading line, child
    /// sections, siblings, ancestors, and every unrelated byte are preserved.
    /// The replacement is stored verbatim — no whitespace normalization,
    /// except for one structural insertion each edge may require (RFC-065
    /// §2.1, §4.1): if the byte immediately before the body doesn't already
    /// end the heading line (the section is the last line of the document,
    /// with no trailing newline of its own), or the byte immediately after
    /// the body doesn't already start a fresh line (a following heading
    /// would otherwise be welded onto the new body's last line), the
    /// document's own newline sequence is inserted at that edge — never
    /// more than one separator per edge, and never when there is nothing on
    /// the other side to protect (an empty body, or the section being the
    /// document's last).
    pub fn replace_section_body(
        &mut self,
        cmd: ReplaceSectionBody,
    ) -> Result<EditResult, EditError> {
        if cmd.base_revision != self.revision {
            return Err(EditError::RevisionMismatch {
                expected: self.revision,
                actual: cmd.base_revision,
            });
        }
        let node = self
            .outline
            .node(cmd.node_id)
            .ok_or(EditError::StaleNode(cmd.node_id))?;
        let range = node.body_range;
        let old_text = self.text.slice(range)?.to_string();

        let source = self.text.as_str();
        let newline = crate::doc::structural::document_newline(source);
        let left = &source[..range.start];
        let right = &source[range.end..];
        // Left edge: `right` here is the caller's brand-new body, so a
        // single break always suffices (`heading_line_terminator`). Right
        // edge: `right` here is whatever *existing* content followed the
        // old body (commonly a following heading), which needs the fuller
        // setext-aware check (`joining_separator`) — see both functions'
        // doc comments in `preflight.rs`.
        let sep_left =
            crate::doc::structural::heading_line_terminator(left, &cmd.new_body, newline);
        let sep_right = crate::doc::structural::joining_separator(&cmd.new_body, right, newline);
        let full_replacement = format!("{sep_left}{}{sep_right}", cmd.new_body);

        let result = self.apply_replacement(range, &full_replacement)?;
        self.history.record(EditRecord {
            replaced_range: result.replaced_range,
            old_text,
            new_range: result.new_range,
            new_text: full_replacement,
            revision_before: result.old_revision,
            revision_after: result.new_revision,
            section: None,
        });
        Ok(result)
    }

    /// Replaces an arbitrary byte range with `text` (RFC-054 §0.1).
    /// Format-neutral, unlike [`Document::replace_section_body`]: it is not
    /// scoped to a section body, so a non-Markdown adapter (JSON's scalar
    /// and container value edits) can splice any byte range without a
    /// heading-shaped command. Routes through the same transactional path
    /// ([`Document::apply_replacement`]) every other mutation uses, so undo
    /// history and revision update as one unit (RFC-053 §7.1) — identically
    /// to `replace_section_body`, just without resolving the range from a
    /// `NodeId` first.
    pub fn replace_range(
        &mut self,
        range: ByteRange,
        text: String,
        base_revision: DocumentRevision,
    ) -> Result<EditResult, EditError> {
        if base_revision != self.revision {
            return Err(EditError::RevisionMismatch {
                expected: self.revision,
                actual: base_revision,
            });
        }
        let old_text = self.text.slice(range)?.to_string();
        let result = self.apply_replacement(range, &text)?;
        self.history.record(EditRecord {
            replaced_range: result.replaced_range,
            old_text,
            new_range: result.new_range,
            new_text: text,
            revision_before: result.old_revision,
            revision_after: result.new_revision,
            section: None,
        });
        Ok(result)
    }

    /// Reverses the most recent committed edit (RFC-044). Byte-exact: the
    /// pre-edit source is restored exactly. Produces a fresh revision.
    pub fn undo(&mut self) -> Result<EditResult, EditError> {
        let record = self.history.pop_undo().ok_or(EditError::NothingToUndo)?;
        match self.apply_replacement(record.new_range, &record.old_text) {
            Ok(result) => {
                // What the edit moved is where it started before it (RFC-090 §18), and what it carried over
                // is carried back (§19).
                if let Some(section) = &record.section {
                    self.note_carried(section.carried.iter().map(|c| c.inverse()).collect());
                }
                let result = EditResult {
                    section_start: record.section.as_ref().map(|s| s.before),
                    ..result
                };
                self.history.push_redo(record);
                Ok(result)
            }
            Err(error) => {
                self.history.push_undo(record);
                Err(error)
            }
        }
    }

    /// Re-applies the most recently undone edit (RFC-044).
    pub fn redo(&mut self) -> Result<EditResult, EditError> {
        let record = self.history.pop_redo().ok_or(EditError::NothingToRedo)?;
        match self.apply_replacement(record.replaced_range, &record.new_text) {
            Ok(result) => {
                if let Some(section) = &record.section {
                    self.note_carried(section.carried.clone());
                }
                let result = EditResult {
                    section_start: record.section.as_ref().map(|s| s.after),
                    ..result
                };
                self.history.push_undo(record);
                Ok(result)
            }
            Err(error) => {
                self.history.push_redo(record);
                Err(error)
            }
        }
    }

    /// Where byte `offset` of the text as it was at revision `from` is in the text now (RFC-090 §14.1),
    /// or `None` when it cannot be said: a change since replaced the byte (the offset is inside what it
    /// replaced), or the changes since `from` are no longer all kept (the latest
    /// [`DEFAULT_HISTORY_CAPACITY`] are). Undo and redo are changes like any other, and are followed.
    ///
    /// `from` must be a revision **of this document**: revisions are counted per document, and one taken
    /// from another document cannot be told apart from this one's own.
    ///
    /// An offset at or after the end of what a change replaced moves with it, including a change that
    /// only inserted text at the offset: what is *at* that byte is now after the inserted text.
    pub fn map_offset_since(&self, from: DocumentRevision, offset: usize) -> Option<usize> {
        self.map_since(from, offset, false, false)
    }

    /// Where the thing that started at `offset` of revision `from` starts now: like
    /// [`map_offset_since`](Self::map_offset_since), except that an edit that replaced text
    /// **beginning at** that byte with other text leaves the start where it is. That is a value
    /// edited whole: the new one stands where the old one stood. Text inserted at the byte still
    /// moves it, and an edit that only removes from there, or that replaced the byte from before
    /// it, still cannot say.
    pub fn map_start_since(&self, from: DocumentRevision, offset: usize) -> Option<usize> {
        self.map_since(from, offset, true, false)
    }

    /// Where the heading that started at `offset` of revision `from` starts now, **a rewritten span
    /// included** (RFC-090 §19): a move and a level change rewrite the span from the first of the places they
    /// touch to the last, and keep most of it (the sections between, the section moved); what they kept is
    /// followed, and so is its undo and its redo. Only a heading the change removed, or one it rewrote, cannot
    /// be said. `a_replaced_start_stays` is [`map_start_since`](Self::map_start_since)'s rule, for a value
    /// edited whole.
    pub fn map_heading_since(
        &self,
        from: DocumentRevision,
        offset: usize,
        a_replaced_start_stays: bool,
    ) -> Option<usize> {
        self.map_since(from, offset, a_replaced_start_stays, true)
    }

    /// The change just made kept `carried` of what it replaced (RFC-090 §19).
    pub(crate) fn note_carried(&mut self, carried: Vec<Carried>) {
        if let Some(last) = self.journal.back_mut() {
            last.carried = carried;
        }
    }

    fn map_since(
        &self,
        from: DocumentRevision,
        offset: usize,
        a_replaced_start_stays: bool,
        through_rewrites: bool,
    ) -> Option<usize> {
        if from == self.revision {
            return Some(offset);
        }
        let first = self.journal.iter().position(|change| change.from == from)?;
        let mut at = offset;
        for change in self.journal.range(first..) {
            if through_rewrites
                && at >= change.range.start
                && at < change.range.end
                && let Some(kept) = change
                    .carried
                    .iter()
                    .find(|c| at >= c.from && at - c.from < c.len)
            {
                at = kept.to + (at - kept.from);
                continue;
            }
            if at >= change.range.end {
                at = at - change.range.len() + change.new_len;
            } else if at >= change.range.start
                && !(a_replaced_start_stays && at == change.range.start && change.new_len > 0)
            {
                return None;
            }
        }
        Some(at)
    }

    /// Whether an undo is available.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Whether a redo is available.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// The RFC-008 transactional mutation path shared by edits, undo, and
    /// redo: validate → replace → re-index → increment revision; roll the
    /// text back unchanged if re-indexing fails.
    pub(crate) fn apply_replacement(
        &mut self,
        range: ByteRange,
        replacement: &str,
    ) -> Result<EditResult, EditError> {
        range.validate_in(self.text.as_str())?;
        let backup = self.text.as_str().to_string();
        self.text.replace(range, replacement)?;
        match build_outline(self.text.as_str()) {
            Ok(outline) => {
                let old_revision = self.revision;
                self.outline = outline;
                self.revision = self.revision.next();
                self.journal.push_back(Replaced {
                    from: old_revision,
                    range,
                    new_len: replacement.len(),
                    carried: Vec::new(),
                });
                if self.journal.len() > DEFAULT_HISTORY_CAPACITY {
                    self.journal.pop_front();
                }
                Ok(EditResult {
                    old_revision,
                    new_revision: self.revision,
                    replaced_range: range,
                    new_range: ByteRange {
                        start: range.start,
                        end: range.start + replacement.len(),
                    },
                    reindexed: true,
                    section_start: None,
                })
            }
            Err(error) => {
                self.text = TextBuffer::from_string(backup);
                Err(EditError::IndexAfterEdit(error))
            }
        }
    }

    /// Records a structural edit in the history for undo/redo support.
    /// Called by `structural.rs` after `apply_replacement` succeeds.
    pub(crate) fn record_history(&mut self, record: crate::doc::history::EditRecord) {
        self.history.record(record);
    }

    // ── Structural editing (RFC-023..026) ──────────────────────────────────────

    /// Promotes the section heading one level (e.g. H3→H2). Only ATX headings
    /// are supported; H1 cannot be promoted. Affects the heading line only.
    pub fn promote_section(
        &mut self,
        id: NodeId,
        base_revision: DocumentRevision,
    ) -> Result<EditResult, crate::doc::structural::StructuralEditError> {
        crate::doc::structural::promote_section(self, id, base_revision)
    }

    /// Demotes the section heading one level (e.g. H2→H3). Only ATX headings
    /// are supported; H6 cannot be demoted.
    pub fn demote_section(
        &mut self,
        id: NodeId,
        base_revision: DocumentRevision,
    ) -> Result<EditResult, crate::doc::structural::StructuralEditError> {
        crate::doc::structural::demote_section(self, id, base_revision)
    }

    /// Renames the section heading while preserving the body, children,
    /// siblings, and unrelated source bytes.
    pub fn rename_section(
        &mut self,
        id: NodeId,
        new_title: &str,
        base_revision: DocumentRevision,
    ) -> Result<EditResult, crate::doc::structural::StructuralEditError> {
        crate::doc::structural::rename_section(self, id, new_title, base_revision)
    }

    /// Moves the entire section subtree (heading + body + descendants) to
    /// the given target position. Preserves every byte in the moved range.
    pub fn move_section(
        &mut self,
        id: NodeId,
        target: crate::doc::structural::MoveTarget,
        base_revision: DocumentRevision,
    ) -> Result<EditResult, crate::doc::structural::StructuralEditError> {
        crate::doc::structural::move_section(self, id, target, base_revision)
    }

    /// Moves the section `id`, with everything under it, to a place named by a drop on `target`: before it, after
    /// its whole section, or inside it as its last child. Every heading of the moved section changes level by the
    /// same number, so that it lands at the target's level (one deeper for `Into`) (RFC-092 §3).
    ///
    /// One change and one undo step, made only if the document comes out as intended: otherwise it is refused, and
    /// nothing is written, the revision and the history stay as they were. A drop that leaves the section where it
    /// is, at its level, is [`DropOutcome::NoChange`]. The refusals are the level change's and the move's own
    /// (`InvalidLevel`, `SetextHasTwoLevels`, `UnsupportedHeadingStyle`, `CannotMoveSelf`,
    /// `CannotMoveIntoDescendant`, `ReadsDifferently`), and [`crate::move_section_to_dry_run`] asks the same
    /// function without changing anything.
    pub fn move_section_to(
        &mut self,
        id: NodeId,
        target: NodeId,
        position: crate::doc::structural::DropPosition,
        base_revision: DocumentRevision,
    ) -> Result<crate::doc::structural::DropOutcome, crate::doc::structural::StructuralEditError>
    {
        crate::doc::structural::move_section_to(self, id, target, position, base_revision)
    }

    /// Inserts a new heading at `offset` bytes from the start of the section's body,
    /// splitting the section at that point. `offset` may be anywhere in the section,
    /// its subsections included; `0` inserts at the top, and
    /// `full_range.end - body_range.start` appends after the last child.
    ///
    /// Refused with [`StructuralEditError::InvalidTitle`] when the title is empty or
    /// has a line break (the rule `rename_section` has), and with
    /// [`StructuralEditError::InvalidSplitOffset`] when the offset is outside the
    /// section, strictly inside a heading line, inside a character, or between the
    /// CR and the LF of one line ending.
    ///
    /// Refused with [`StructuralEditError::UnsafePreservation`], changing nothing, when
    /// the insertion would not produce exactly its section: inside an unclosed code
    /// fence, comment or HTML block, or where the text after it would then open one.
    pub fn split_section(
        &mut self,
        id: NodeId,
        offset: usize,
        new_title: &str,
        new_level: HeadingLevel,
        base_revision: DocumentRevision,
    ) -> Result<EditResult, crate::doc::structural::StructuralEditError> {
        crate::doc::structural::split_section(self, id, offset, new_title, new_level, base_revision)
    }

    /// Removes `id`'s full range from the source. Requires explicit
    /// confirmation in the UI before calling (the subtree is permanently gone
    /// until undo).
    pub fn delete_section(
        &mut self,
        id: NodeId,
        base_revision: DocumentRevision,
    ) -> Result<EditResult, crate::doc::structural::StructuralEditError> {
        crate::doc::structural::delete_section(self, id, base_revision)
    }

    /// Merges `id` into its previous sibling by removing `id`'s heading line,
    /// making its body a continuation of the previous sibling's body.
    pub fn merge_with_prev_sibling(
        &mut self,
        id: NodeId,
        base_revision: DocumentRevision,
    ) -> Result<EditResult, crate::doc::structural::StructuralEditError> {
        crate::doc::structural::merge_with_prev_sibling(self, id, base_revision)
    }
}
