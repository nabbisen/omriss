//! Editor session: one open document plus everything the GUI needs around it.
//!
//! `EditorSession` glues `omriss_core::Document` to the view state: it owns
//! dirty tracking (content-based, so undoing back to the saved bytes clears
//! the flag), routes focused-body edits through the core command API, and
//! prunes navigation history when sections disappear after structural edits.
//! It also stores the `FileTextProfile` detected when the file was opened
//! (line endings, BOM, trailing newline — RFC-018).

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use omriss_core::{
    Document, DocumentError, DocumentFormat, DocumentRevision, EditError, EditResult,
    FocusSnapshot, NodeId, RemoteImages, ReplaceSectionBody, document_newline,
};

use self::structure_bridge::StructureCache;

use crate::editor::raw_text::{apply_text_area_draft_after, text_area_edit};
use crate::editor::search::DocumentIdentity;
use crate::editor::structure_change::{
    ExpectedChange, Operation, OutlineSummary, StructureChange, detect, expected_change,
};
use crate::editor::view_state::{ViewMode, ViewState};
use crate::file::content_stamp::ContentStamp;
use crate::file::file_profile::FileTextProfile;
use crate::i18n::{Locale, t};

/// The next opening's number ([`EditorSession::opening`]).
static NEXT_OPENING: AtomicU64 = AtomicU64::new(1);

/// The next document's number ([`DocumentIdentity::document`]). Revisions start again
/// at zero in every document, so they alone do not tell two documents apart.
static NEXT_DOCUMENT: AtomicU64 = AtomicU64::new(1);

/// The text at the last save, kept whole. Undo and redo mint fresh revisions
/// (RFC-044), so "back to the saved bytes" must be detected by content, not by
/// revision number -- and by *exact* content: a length-plus-digest comparison
/// can report a modified document as clean on a collision and skip the
/// unsaved-changes prompt (RFC-069 §2.3). The document is already in memory;
/// one more copy of it costs nothing, and the comparison only runs once the
/// revision has moved.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SavedFingerprint {
    revision: DocumentRevision,
    text: Arc<str>,
}

impl SavedFingerprint {
    fn of(text: &str, revision: DocumentRevision) -> Self {
        Self {
            revision,
            text: text.into(),
        }
    }

    fn matches(&self, text: &str, revision: DocumentRevision) -> bool {
        if revision == self.revision {
            return true; // fast path: nothing committed since the save
        }
        *self.text == *text
    }
}

/// One open document and its surrounding editor state.
#[derive(Debug, Clone)]
pub struct EditorSession {
    /// Which document this is, for [`EditorSession::identity`].
    number: u64,
    /// What the last opening focused, for [`EditorSession::opening`].
    opening: Option<(u64, NodeId)>,
    document: Document,
    view: ViewState,
    saved: SavedFingerprint,
    /// How often the document has been saved: going back from an action
    /// ([`EditorSession::revert`]) never forgets a save made since.
    saves: u64,
    /// The backing file, if any: its own path, byte for byte (RFC-068 §7.5). It is what
    /// a save writes to, so it is never converted to text; what is shown comes from
    /// it, lossily, at the point of showing.
    file_path: Option<PathBuf>,
    /// File-level text characteristics detected at open time (RFC-018).
    profile: FileTextProfile,
    /// True once the user has explicitly opened or created a document.
    /// False only for the initial startup state — used to decide whether
    /// to show the welcome screen.
    document_open: bool,
    /// Whether the reader asked for this document's remote images (RFC-064 §9e.4). For this
    /// session of this document only: a new opening starts with images waiting, and the choice is
    /// never written anywhere (a list of trusted documents would be a record of what is read).
    remote_images_loaded: bool,
    /// Which format's structure this session should project (RFC-054 J3).
    /// `document` itself is always a parsed Markdown `Document` regardless
    /// of `format` (RFC-054 §0.1: a non-Markdown document "rides on
    /// `Document`" and simply ignores the heading outline it builds) — this
    /// field is what tells `document_map_nodes()` which adapter's structure
    /// to project instead of that outline.
    format: DocumentFormat,
    /// The active format adapter's last-built structure, keyed on the
    /// revision it was built from (RFC-067 §3.1). `RefCell` because most
    /// readers of structure (`document_map_nodes`, `focused_structured_content`,
    /// `structured_draft_state`, ...) take `&self` — a Dioxus render pass
    /// only ever borrows the session immutably. Cloning a session clones the
    /// cache's *contents*, not a handle to the same cell, so two sessions
    /// never see each other's cached structure.
    structure_cache: RefCell<Option<StructureCache>>,
    /// The exact capabilities of the one node whose menu was asked for last, keyed on the revision and
    /// the node (RFC-078 §8.3): the operation is run once per revision for an open menu, not on every
    /// render. Cloned like the structure cache.
    exact_cache: RefCell<Option<document_map_bridge::ExactCapabilities>>,
    /// How many times the operation was run for an exact capability (a test counts them).
    #[cfg(test)]
    exact_runs: std::cell::Cell<u32>,
    /// An outline change the last mutation did not intend (RFC-071), or `None`.
    /// Set or cleared by every operation that rewrites the source; see
    /// [`EditorSession::structure_change`].
    structure_change: Option<StructureChange>,
    /// Whether the raw view is in edit mode (RFC-076 §4.5): the view always
    /// opens read-only, and only an explicit choice makes it editable. Only
    /// meaningful while the raw view is active; see [`EditorSession::raw_editing`].
    raw_editing: bool,
    /// The revision the raw draft was composed against, for the strict-equality
    /// check every other edit also makes.
    raw_base: Option<DocumentRevision>,
    /// The stamp of the file's bytes as the document's history last knew them
    /// (RFC-068 §7.6): what was read when it was opened or reloaded, or written when
    /// it was saved. A save compares the file on disk with it. `None` for a document
    /// that has no file yet. It follows undo and redo across a reload; see
    /// [`EditorSession::disk_stamp`].
    disk_stamp: Option<ContentStamp>,
    /// The states a reload moved between, so that undoing or redoing it puts the
    /// right [`disk_stamp`](Self::disk_stamp) and profile back. Emptied by a save,
    /// which makes the disk what the document says.
    disk_states: Vec<disk_sync::DiskState>,
    /// The last Back or Forward passed over a place that is gone (RFC-019), not yet reported.
    skipped_a_gone_place: bool,
}

mod disk_sync;
mod document_map_bridge;
mod late_keys;
mod node_track;
pub use late_keys::{CommittedText, LateKeys};
pub use node_track::NodeTrack;
mod focus_bridge;
mod pane_structure;
pub use pane_structure::EmptyMap;
pub use raw_edit::MAX_EDITABLE_PLAIN_TEXT_BYTES;
mod raw_edit;
mod revert;
pub use revert::{Checkpoint, HistoryStep, Place};
mod structural;
mod structure_bridge;
mod structured_edit;
pub use raw_edit::RawCommit;

impl EditorSession {
    /// Opens a session over Markdown text (e.g. file contents just read).
    pub fn open(markdown: String, file_path: Option<PathBuf>) -> Result<Self, DocumentError> {
        let profile = FileTextProfile::detect(&markdown, false);
        Self::open_detected(markdown, file_path, profile, DocumentFormat::Markdown)
    }

    /// Opens a session with a pre-computed file text profile (RFC-018). Use
    /// this when the desktop crate has already stripped a BOM or detected
    /// line endings before passing the text here.
    pub fn open_with_profile(
        markdown: String,
        file_path: Option<PathBuf>,
        profile: FileTextProfile,
    ) -> Result<Self, DocumentError> {
        Self::open_detected(markdown, file_path, profile, DocumentFormat::Markdown)
    }

    /// Opens a session for a file whose format has already been classified
    /// (RFC-054 J3; `omriss_core::formats::detection::detect_format`). The
    /// desktop crate is where a real file path is available, so it detects
    /// the format and passes it in here — the same "detected upstream,
    /// supplied here" shape `profile` already uses.
    ///
    /// `Document::parse` is called regardless of `format`: for Markdown it
    /// is the real parse; for every other format it still succeeds (RFC-002's
    /// heading parser accepts arbitrary text) but its outline is simply
    /// never read again once `format` is not `Markdown` (RFC-054 §0.1).
    pub fn open_detected(
        text: String,
        file_path: Option<PathBuf>,
        profile: FileTextProfile,
        format: DocumentFormat,
    ) -> Result<Self, DocumentError> {
        let document = Document::parse(text)?;
        let saved = SavedFingerprint::of(document.source(), document.revision());
        Ok(Self {
            number: NEXT_DOCUMENT.fetch_add(1, Ordering::Relaxed),
            opening: None,
            document,
            view: ViewState::new(),
            saved,
            saves: 0,
            file_path,
            profile,
            document_open: true,
            remote_images_loaded: false,
            format,
            structure_cache: RefCell::new(None),
            exact_cache: RefCell::new(None),
            #[cfg(test)]
            exact_runs: std::cell::Cell::new(0),
            structure_change: None,
            raw_editing: false,
            raw_base: None,
            disk_stamp: None,
            disk_states: Vec::new(),
            skipped_a_gone_place: false,
        })
    }

    /// Which text of which document this session holds now.
    pub fn identity(&self) -> DocumentIdentity {
        DocumentIdentity {
            document: self.number,
            revision: self.document.revision(),
        }
    }

    /// The format this session's structure is projected as (RFC-054 J3).
    pub fn format(&self) -> DocumentFormat {
        self.format
    }

    /// Starts an empty, unsaved document.
    ///
    /// `document_open` is `false` — this is the initial startup placeholder.
    /// Use [`new_document`][Self::new_document] when the user explicitly
    /// chooses *New* so the welcome screen is dismissed.
    pub fn new_empty() -> Self {
        let mut s = Self::open(String::new(), None).expect("empty text always parses");
        s.document_open = false;
        s
    }

    /// Creates a blank document as if the user chose *New*.
    ///
    /// Identical to `new_empty` except `document_open` is `true`, which
    /// dismisses the welcome screen and shows the editor.
    pub fn new_document() -> Self {
        Self::open(String::new(), None).expect("empty text always parses")
    }

    /// True once the user has explicitly opened or created a document.
    /// False only at startup (initial empty state).
    pub fn document_open(&self) -> bool {
        self.document_open
    }

    /// The canonical source text — exactly what `save` must write.
    pub fn source(&self) -> &str {
        self.document.source()
    }

    /// The backing file's path, exactly as it was opened or saved to, if any. A save
    /// writes here. To show it, use `Path::display` or `to_string_lossy`; do not turn it
    /// into a `String` to keep.
    pub fn file_path(&self) -> Option<&Path> {
        self.file_path.as_deref()
    }

    /// File text profile detected at open time (line endings, BOM — RFC-018).
    pub fn profile(&self) -> &FileTextProfile {
        &self.profile
    }

    /// True when the text differs byte-wise from the last saved text.
    pub fn is_dirty(&self) -> bool {
        !self
            .saved
            .matches(self.document.source(), self.document.revision())
    }

    /// Records that the current text was written out successfully.
    pub fn mark_saved(&mut self, file_path: Option<PathBuf>) {
        let (revision, text) = self.text_to_write();
        self.mark_written(file_path, revision, text);
    }

    /// The text a save is given, and the revision it is of (RFC-093 §4.2). A save that runs off the window's thread
    /// carries this pair with it and hands it back to [`EditorSession::mark_written`].
    pub fn text_to_write(&self) -> (DocumentRevision, Arc<str>) {
        (self.document.revision(), self.document.source().into())
    }

    /// Records that `text`, the document's text at `revision`, was written out successfully: **what was written, not
    /// what the document holds now** (RFC-093 §4.2). Text typed, committed or undone while the write ran leaves the
    /// document unsaved, as it must.
    pub fn mark_written(
        &mut self,
        file_path: Option<PathBuf>,
        revision: DocumentRevision,
        text: Arc<str>,
    ) {
        self.saved = SavedFingerprint { revision, text };
        self.saves += 1;
        if file_path.is_some() {
            self.file_path = file_path;
        }
    }

    /// Current view (outline, focused section, or raw-source overlay).
    pub fn view_mode(&self) -> ViewMode {
        self.view.mode()
    }

    /// Whether the raw-source overlay is currently active (RFC-017).
    pub fn is_raw(&self) -> bool {
        self.view.is_raw()
    }

    /// Enters the read-only raw-source overlay; returns to structured view via
    /// `leave_raw()`. Does not push a navigation history entry.
    pub fn show_raw(&mut self) {
        // The raw view always opens read-only: someone who opens it to look is
        // not one keystroke from changing the file (RFC-076 §4.5).
        self.raw_editing = false;
        self.view.show_raw();
    }

    /// Leaves the raw-source overlay, returning to the mode that was active.
    pub fn leave_raw(&mut self) {
        self.raw_editing = false;
        self.view.leave_raw();
    }

    /// Read-only navigation state for toolbar enablement.
    pub fn can_go_back(&self) -> bool {
        self.view.can_go_back()
    }

    pub fn can_go_forward(&self) -> bool {
        self.view.can_go_forward()
    }

    pub fn can_undo(&self) -> bool {
        self.document.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.document.can_redo()
    }

    /// Returns to the whole-document outline view.
    pub fn show_outline(&mut self) {
        self.view.show_outline();
    }

    /// Browser-style back; returns the snapshot if a section is now focused.
    pub fn back(&mut self) -> Option<FocusSnapshot> {
        // The document may have changed since an entry was made: each is found again first.
        let (_, [gone, _]) = self.carry_history();
        self.skipped_a_gone_place = gone;
        self.view.back()?;
        self.current_snapshot()
    }

    /// Browser-style forward; returns the snapshot if a section is now focused.
    pub fn forward(&mut self) -> Option<FocusSnapshot> {
        let (_, [_, gone]) = self.carry_history();
        self.skipped_a_gone_place = gone;
        self.view.forward()?;
        self.current_snapshot()
    }

    /// Snapshot of the focused section, if the view is in focus mode.
    pub fn current_snapshot(&self) -> Option<FocusSnapshot> {
        let id = self.view.focused()?;
        self.document.focus_snapshot(id).ok()
    }

    /// Whether `draft`, as the section's text area delivers it, would change the
    /// focused section's body. Compared in the text-area view (RFC-084 §4.2): a
    /// CRLF section the user has not touched is never pending.
    pub fn body_draft_differs(&self, draft: &str) -> bool {
        self.current_snapshot().is_some_and(|snapshot| {
            text_area_edit(
                &snapshot.body,
                draft,
                document_newline(self.document.source()),
            )
            .is_some()
        })
    }

    /// Replaces the body of the currently focused section. The snapshot the
    /// edit was composed against supplies the revision check (RFC-008).
    ///
    /// `draft` is what the section's text area delivered, so it uses `\n`
    /// whatever the file uses. It is never the new body: the body is the
    /// original with only the user's change applied and inserted newlines in
    /// the document's style (RFC-084), so line endings the user did not touch
    /// survive.
    pub fn commit_focused_body(
        &mut self,
        base: &FocusSnapshot,
        draft: String,
    ) -> Result<EditResult, EditError> {
        // Computed against the document, not the body alone: the edit has to see
        // the heading's line ending that precedes the body (RFC-084 §10.3).
        let source = self.document.source();
        let before = self
            .document
            .outline()
            .node(base.node_id)
            .and_then(|node| source.get(..node.body_range.start))
            .unwrap_or("");
        let new_body =
            apply_text_area_draft_after(before, &base.body, &draft, document_newline(source))
                .unwrap_or_else(|| base.body.clone());
        // No separator is added here. Keeping the next heading on its own line
        // is core's `joining_separator` (RFC-065) and nothing else's: it writes
        // the document's own newline, and only when one is missing (RFC-084 §4.3).
        let pending = self.begin_change(Operation::BodyCommit);
        let result = self.document.replace_section_body(ReplaceSectionBody {
            node_id: base.node_id,
            base_revision: base.revision,
            new_body,
        })?;
        self.finish_change(pending);
        self.prune_dead_history();
        Ok(result)
    }

    /// An outline change the most recent edit did not intend (RFC-071), or
    /// `None` — the common case.
    ///
    /// Set by a body commit or structural operation whose actual outline
    /// differs from what that operation means to leave, cleared by the next
    /// one that does not, and by undo and redo. Only Markdown documents are
    /// checked: the outline of any other format is not its structure.
    pub fn structure_change(&self) -> Option<StructureChange> {
        self.structure_change
    }

    /// The reader has read the notice and closed it (RFC-080 §5.4.8: a notice that needs action stays until it is
    /// dismissed or acted on). The document is not touched; Undo still brings the outline back.
    pub fn dismiss_structure_change(&mut self) {
        self.structure_change = None;
    }

    /// Snapshots the outline and what `op` intends, before it runs. `None` for
    /// a non-Markdown document, which has no heading outline to protect.
    fn begin_change(&self, op: Operation) -> Option<(OutlineSummary, ExpectedChange)> {
        (self.format == DocumentFormat::Markdown).then(|| {
            let outline = self.document.outline();
            (OutlineSummary::of(outline), expected_change(op, outline))
        })
    }

    /// Compares the outline after a successful operation with what it
    /// intended and records any surprise. Call only on the success path: a
    /// failed operation changed nothing and must not disturb the last result.
    fn finish_change(&mut self, pending: Option<(OutlineSummary, ExpectedChange)>) {
        self.structure_change = pending.and_then(|(before, expected)| {
            detect(
                &before,
                &OutlineSummary::of(self.document.outline()),
                &expected,
            )
        });
    }

    /// Undoes the most recent edit (RFC-044) and prunes dead focus targets.
    pub fn undo(&mut self) -> Result<EditResult, EditError> {
        let result = self.document.undo()?;
        // Undo restores the outline the user had; there is nothing to warn about.
        self.structure_change = None;
        self.prune_dead_history();
        self.resync_disk_state();
        Ok(result)
    }

    /// Re-applies the most recently undone edit.
    pub fn redo(&mut self) -> Result<EditResult, EditError> {
        let result = self.document.redo()?;
        // Redo re-applies an edit the user already chose to repeat.
        self.structure_change = None;
        self.prune_dead_history();
        self.resync_disk_state();
        Ok(result)
    }

    /// Prunes dead history and returns `true` if a stale focus target was
    /// encountered (the UI can then show a non-blocking status message per
    /// RFC-019).
    pub fn prune_and_report(&mut self) -> bool {
        let skipped = std::mem::take(&mut self.skipped_a_gone_place);
        self.prune_dead_history() || skipped
    }

    /// Navigation availability from the currently focused node (RFC-020).
    pub fn sibling_info(&self) -> crate::editor::navigation::SiblingInfo {
        match self.view.focused() {
            Some(id) => crate::editor::navigation::sibling_info(self.document.outline(), id),
            None => crate::editor::navigation::SiblingInfo::default(),
        }
    }

    /// Renders the focused section body as HTML for the preview pane (RFC-045), and says how
    /// many of its images are remote. Remote images wait for the reader unless they asked
    /// ([`load_remote_images`](Self::load_remote_images)). The placeholder's words are in `locale`.
    /// The HTML is empty when no section is focused or its body is empty.
    pub fn preview(&self, locale: Locale) -> omriss_core::Preview {
        let label = t(locale, "preview.remote.label");
        let images = if self.remote_images_loaded {
            RemoteImages::Load
        } else {
            RemoteImages::Wait { label }
        };
        self.view
            .focused()
            .and_then(|id| omriss_core::section_preview(&self.document, id, images))
            .unwrap_or_default()
    }

    /// Whether this document's remote images are loaded (RFC-064 §9e.4).
    pub fn remote_images_loaded(&self) -> bool {
        self.remote_images_loaded
    }

    /// The reader asked for this document's remote images. Held for as long as this session is,
    /// and not stored.
    pub fn load_remote_images(&mut self) {
        self.remote_images_loaded = true;
    }
}

impl Default for EditorSession {
    fn default() -> Self {
        Self::new_empty()
    }
}
