//! Going back from an action that turns out not to have happened (RFC-090 §8.1.2).
//!
//! A key can be pressed after an action was started and before its text reaches the page.
//! The page then keeps what it holds, and omriss goes back: to the place the typing was
//! made in, and, for an action on the history or the structure, to the document as it was.
//! The document goes back through its own history (each such action is one step, and the
//! step's inverse is exact); everything an action may change beside the text is kept here.

use omriss_core::DocumentRevision;

use super::{EditorSession, SavedFingerprint, disk_sync::DiskState};
use crate::editor::structure_change::StructureChange;
use crate::editor::view_state::ViewState;
use crate::file::content_stamp::ContentStamp;
use crate::file::file_profile::FileTextProfile;

/// Where the user is: the view with its history, and whether the plain file text is being
/// edited.
#[derive(Debug, Clone)]
pub struct Place {
    view: ViewState,
    raw_editing: bool,
}

impl Place {
    /// For a document whose text at `to` is byte for byte what it was at `from` (an action that was
    /// taken back): what this place remembers of `from` is remembered of `to`. A place kept from
    /// before that action and returned to as it was would be looked for across the action and its
    /// undo, and what the action rewrote would be dropped from Back and Forward (RFC-090 §16.2).
    pub fn redate(&mut self, from: DocumentRevision, to: DocumentRevision) {
        self.view.change_places(|at| at.rebased(from, to));
    }
}

/// The step of the document's history that takes an action back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryStep {
    /// For an edit, a reload, or a redo.
    Undo,
    /// For an undo.
    Redo,
}

/// A session as it stood before an action, without the document's text and history.
#[derive(Debug, Clone)]
pub struct Checkpoint {
    place: Place,
    revision: DocumentRevision,
    raw_base: Option<DocumentRevision>,
    saved: SavedFingerprint,
    saves: u64,
    disk_stamp: Option<ContentStamp>,
    disk_states: Vec<DiskState>,
    profile: FileTextProfile,
    structure_change: Option<StructureChange>,
}

impl EditorSession {
    /// Where the user is now.
    pub fn place(&self) -> Place {
        Place {
            view: self.view.clone(),
            raw_editing: self.raw_editing,
        }
    }

    /// Goes back to a place, with the navigation history it had. A raw draft made there
    /// from now on is made from the document as it is now.
    pub fn return_to(&mut self, place: &Place) {
        self.view = place.view.clone();
        self.raw_editing = place.raw_editing;
        if self.raw_editing {
            self.raw_base = Some(self.document.revision());
        }
        self.prune_dead_history();
    }

    /// What [`revert`](Self::revert) needs, taken before an action.
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            place: self.place(),
            revision: self.document.revision(),
            raw_base: self.raw_base,
            saved: self.saved.clone(),
            saves: self.saves,
            disk_stamp: self.disk_stamp,
            disk_states: self.disk_states.clone(),
            profile: self.profile.clone(),
            structure_change: self.structure_change,
        }
    }

    /// Takes back the one action made since `checkpoint`. `step` is the history step it
    /// takes back, or `None` if the action made none (a reload of an unchanged file, a
    /// move). Returns `false`, and changes nothing, if the history refuses.
    ///
    /// If the document was saved since the checkpoint, what is on disk is what was saved
    /// then: the record of it is kept, not put back.
    pub fn revert(&mut self, checkpoint: &Checkpoint, step: Option<HistoryStep>) -> bool {
        let taken = match step {
            Some(HistoryStep::Undo) => self.undo().is_ok(),
            Some(HistoryStep::Redo) => self.redo().is_ok(),
            None => true,
        };
        if !taken {
            return false;
        }
        if self.saves == checkpoint.saves {
            self.saved = checkpoint.saved.clone();
            self.disk_stamp = checkpoint.disk_stamp;
            self.disk_states = checkpoint.disk_states.clone();
            self.profile = checkpoint.profile.clone();
        }
        self.raw_base = checkpoint.raw_base;
        self.structure_change = checkpoint.structure_change;
        // The text is byte for byte what it was at the checkpoint, so its places are still true.
        let mut place = checkpoint.place.clone();
        place.redate(checkpoint.revision, self.document.revision());
        self.return_to(&place);
        true
    }
}

impl Checkpoint {
    /// Whether the document has changed since the checkpoint was taken.
    pub fn document_changed(&self, session: &EditorSession) -> bool {
        session.document.revision() != self.revision
    }

    /// The revision of the document when the checkpoint was taken.
    pub fn revision(&self) -> DocumentRevision {
        self.revision
    }

    /// Where the user was.
    pub fn place(&self) -> &Place {
        &self.place
    }
}
