//! What a finished save does to the document and to the status line (RFC-068 §8.2).
//!
//! One function for both ways a save can end up here (Save, and Overwrite in the
//! external-change dialog), so they cannot disagree, and so the rule can be tested
//! without a window: **a file that was written is saved.** Whether the disk also
//! confirmed it is a warning on a save, never a reason to call it a failure.

use std::sync::Arc;

use omriss_core::DocumentRevision;
use omriss_ui::EditorSession;

use crate::file::durable_write::Durability;
use crate::file::file_dialog::{DialogKind, SaveOutcome};
use crate::shell::failure_text::{dialog_did_not_open_key, save_failure_key};

/// Applies `outcome` to the session, and returns the status key to show (`None` when
/// the user cancelled and nothing happened).
///
/// `written` is the document's text and revision **as the save was given them** (RFC-093 §4.2): what reached the
/// disk, and so what is marked saved, not whatever the document holds when the write is over. Text typed,
/// committed or undone meanwhile leaves the document unsaved.
///
/// - `Saved`, confirmed: the document is marked saved and the file's stamp recorded, so
///   the next save compares with what this one wrote; "Saved".
/// - `Saved`, not confirmed: the same; the status says the file was saved but the disk
///   did not confirm it.
/// - `Failed`: nothing changes; the status says why, from the typed reason.
pub(crate) fn apply_save_outcome(
    session: &mut EditorSession,
    outcome: SaveOutcome,
    written: &Written,
) -> Option<&'static str> {
    match outcome {
        SaveOutcome::Cancelled => None,
        // Nothing was written and nothing changed; the status says so (RFC-089 §9.8).
        SaveOutcome::DialogDidNotOpen => Some(dialog_did_not_open_key(DialogKind::Save)),
        SaveOutcome::Failed { kind } => Some(save_failure_key(kind)),
        SaveOutcome::Saved {
            path,
            stamp,
            durability,
        } => {
            session.mark_written(Some(path), written.revision, written.text.clone());
            session.set_disk_stamp(Some(stamp));
            Some(match durability {
                Durability::Confirmed => "status.saved",
                Durability::Unconfirmed { .. } => "status.saved_unconfirmed",
            })
        }
    }
}

/// The text a save was given, and the revision it is of: what [`apply_save_outcome`] marks saved.
#[derive(Debug, Clone)]
pub(crate) struct Written {
    pub revision: DocumentRevision,
    pub text: Arc<str>,
}

impl Written {
    /// The session's text as it is now.
    pub(crate) fn of(session: &EditorSession) -> Self {
        let (revision, text) = session.text_to_write();
        Self { revision, text }
    }
}

#[cfg(test)]
mod tests;
