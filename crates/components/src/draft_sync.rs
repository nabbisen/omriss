//! The single format-aware "is there a pending draft, commit it before
//! navigating, sync it after focus changes" implementation (RFC-054 J7b).
//!
//! Before this file, the same three-function shape existed independently
//! in `app_ctx.rs` (bundled `AppCtx`), `document_map_pane/draft.rs`
//! (bare signals, no `AppCtx` available there), and `toolbar.rs`'s own
//! inline `undo`/`redo`/`back`/`forward` closures — three copies of one
//! rule is one too many; this is the single implementation all three now
//! call. Markdown's half is the pre-existing logic, byte-identical;
//! non-Markdown routes to `EditorSession`'s RFC-054 J7b structured-draft
//! methods instead.

use dioxus::prelude::*;
use omriss_core::{DocumentFormat, FocusedContent};
use omriss_ui::{EditorSession, StructureErrorKindCatalogKey};

pub use crate::field::late::Before;
use crate::field::late::Change;
use crate::field::{Caret, leave, show_committed, show_text};

/// RFC-054 §10's context-specific message for a JSON edit failure, chosen
/// generically — without value-kind context, since every caller here is a
/// "commit whatever's pending before navigating" safety net, not the
/// editor widget itself. The more specific per-kind message (e.g. "This
/// number is not valid yet.") is shown inline by
/// `focused_content_pane/structured.rs`'s editor, live, as the user
/// types — the signal this generic fallback rarely needs to improve on.
pub fn json_edit_error_key(kind: omriss_core::StructureErrorKind) -> &'static str {
    use omriss_core::StructureErrorKind;
    match kind {
        StructureErrorKind::InvalidSyntax => "focused_content.json.error.invalid_raw_value",
        StructureErrorKind::UnsafeRange => "focused_content.json.error.unsafe_change",
        StructureErrorKind::UnsupportedFeature => "focused_content.json.error.unsupported_change",
        // RFC-054 §10 has no row for these; falling back to J4's generic
        // RFC-053 §11 table is exactly what that table's own note
        // describes as correct ("used wherever only the kind is known"),
        // not a shortcut around a §10 row that exists.
        StructureErrorKind::TooLarge | StructureErrorKind::InternalInvariantFailed => {
            kind.catalog_key()
        }
    }
}

/// True when `draft` differs from the focused node's currently committed
/// content — Markdown's section body, or a JSON node's editable/raw text.
pub fn is_pending(session: &Signal<EditorSession>, draft: &Signal<String>) -> bool {
    // Typing the page reported and Rust never received is pending text too (RFC-088): the
    // dirty marker and the unsaved-changes dialogs must see it, and Undo must not run over it.
    if !crate::input_ledger::agrees() {
        return true;
    }
    let s = session.read();
    // In raw edit mode the one live draft is the raw text (RFC-076 §3.3): the
    // section draft is committed before the raw view opens, so the two can
    // never both be pending.
    if s.raw_editing() {
        return s.raw_draft_differs(&draft.read());
    }
    if s.format() == DocumentFormat::Markdown {
        // In the text-area view: a text area delivers `\n` whatever the file
        // uses, so comparing bytes would call every untouched CRLF section
        // "pending" (RFC-084 §4.2).
        s.body_draft_differs(&draft.read())
    } else {
        s.structured_draft_differs(&draft.read())
    }
}

/// RFC-088 §10: **the one rule for "unsaved".** True when anything is not in the file: the
/// document differs from what was last saved or read, or the text area holds typing that is not
/// in the document yet (a draft not committed, or an input that never arrived). Every indicator
/// — the toolbar's dot, the status line and its "Unsaved changes", the Writing Area's footer —
/// asks this and nothing else, and none says "Saved" while it is true (`saved_rule_tests`).
pub fn is_unsaved(session: &Signal<EditorSession>, draft: &Signal<String>) -> bool {
    session.read().is_dirty() || is_pending(session, draft)
}

/// Commits `draft` into the session if it differs from the committed
/// content; returns `false` (and sets `status`) if the commit fails, so
/// the caller can block whatever navigation it was about to do.
pub fn commit_or_block(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
) -> bool {
    // RFC-088: first, whether the draft is what the text area holds. A lost `input` event
    // leaves a draft that looks unchanged; committing it, or resetting the box from it,
    // would lose what was typed. A disagreement refuses the commit and starts the read-back.
    if !crate::input_ledger::gate(*draft, *status, None) {
        return false;
    }
    let d = draft.read().clone();
    match commit_text(session, &d, *status) {
        Ok(()) => true,
        Err(key) => {
            status.set(key.into());
            false
        }
    }
}

/// Commits `d` as the text of what the session shows, if it differs; `Err` is the message
/// for a refused commit. [`commit_or_block`] without the draft and its gate, for late
/// typing the page answered with (RFC-090 §8.1.2).
pub(crate) fn commit_text(
    session: &mut Signal<EditorSession>,
    d: &str,
    status: Signal<String>,
) -> Result<(), &'static str> {
    let result = commit_into_document(session, d);
    if result.is_ok() {
        // A write that follows may find keys the field got meanwhile (RFC-090 §14.3).
        crate::field::late::committed(*session, status, d);
    }
    result
}

fn commit_into_document(session: &mut Signal<EditorSession>, d: &str) -> Result<(), &'static str> {
    if session.read().raw_editing() {
        if !session.read().raw_draft_differs(d) {
            return Ok(());
        }
        let result = session.write().commit_raw_draft(d);
        return result.map(drop).map_err(|_| "error.stale_edit");
    }
    if session.read().format() != DocumentFormat::Markdown {
        if !session.read().structured_draft_differs(d) {
            return Ok(());
        }
        let result = session.write().commit_structured_draft(d);
        return result.map(drop).map_err(json_edit_error_key);
    }
    let snap = session.read().current_snapshot();
    let Some(s) = snap else { return Ok(()) };
    if session.read().body_draft_differs(d)
        && session
            .write()
            .commit_focused_body(&s, d.to_string())
            .is_err()
    {
        return Err("error.stale_edit");
    }
    Ok(())
}

/// [`commit_or_block`], then — on success — set the draft to what was actually
/// committed (RFC-069 §2.1).
///
/// The resync is the point. A commit stores the body the *session* decided on —
/// a non-last section's body gets the separator that keeps the next heading on its own line — while the draft signal
/// still holds what the user typed. Without the resync `is_pending` stays true
/// forever, so the dirty dot stays lit after a byte-correct save, and every
/// later navigation, preview toggle or search re-commits an identical body: a
/// no-op that still bumps the revision and pushes an undo record, so the next
/// Ctrl+Z appears to do nothing. Every caller that commits and then carries on
/// must therefore go through this, not through `commit_or_block` alone.
pub fn commit_and_resync(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
) -> bool {
    if !commit_or_block(session, draft, status) {
        return false;
    }
    // The field is written only if the commit changed its text, and the caret stays
    // (RFC-084 §4.4, RFC-090 §3.2).
    if crate::input_ledger::agrees() {
        let committed = document_text(session);
        show_committed(draft, committed);
    }
    true
}

/// What the status line says when the section a user pointed at is not there any more.
pub(crate) const STALE_SECTION: &str = "error.struct.stale_node";

/// Commits what is pending, and finds **the section the user pointed at** in the document the commit
/// made (RFC-090 §14.1). Ids are ordinal paths, and the typing being committed can add or remove a
/// heading before the section, so the id can name another section by then: the section is found by
/// where its heading starts, carried across the commit's edit.
///
/// `None`, with the status saying why, and the field showing the document as it is, when the commit is
/// refused, or the section is not there any more (its heading was replaced, or the edits cannot be
/// followed). Nothing is done to any section then.
pub(crate) fn commit_and_find(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
    id: omriss_core::NodeId,
) -> Option<omriss_core::NodeId> {
    commit_and_find_both(session, draft, status, id, id).map(|(found, _)| found)
}

/// [`commit_and_find`] for **two** sections, found across the same commit: a drop names the section dragged and
/// the section it is dropped on (RFC-092 §6.1), and the commit can move both. Either one gone stops it, with the
/// words and the field as [`commit_and_find`] leaves them: nothing is done to any section.
pub(crate) fn commit_and_find_both(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
    first: omriss_core::NodeId,
    second: omriss_core::NodeId,
) -> Option<(omriss_core::NodeId, omriss_core::NodeId)> {
    let tracks = {
        let s = session.peek();
        (s.track_node(first), s.track_node(second))
    };
    if !commit_or_block(session, draft, status) {
        return None;
    }
    let found = {
        let s = session.peek();
        s.tracked_node(tracks.0, first)
            .zip(s.tracked_node(tracks.1, second))
    };
    if found.is_none() {
        sync(session, draft, *status, Before::moving(session));
        status.set(STALE_SECTION.into());
    }
    found
}

/// Opens node `id` — the one way every surface does it (RFC-085 §3.2): a map
/// row, an overview card, a child card, a search result, a crumb. Commits what
/// is pending first (a refused commit keeps the user where they are), finds
/// the section by where its heading is (the commit may have moved it, RFC-090
/// §14.1), focuses it, then [`sync`]s the draft to that node's own committed content.
/// No caller sets the draft itself: a draft built from anything but the
/// focused node's content (the whole file, say, for a JSON root) reads as a
/// change the user never made, and the next navigation commits it (RFC-085 F2).
/// Returns `true` when the node is open.
pub fn open_node(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
    id: omriss_core::NodeId,
) -> bool {
    open_node_at(session, draft, status, id).is_some()
}

/// [`open_node`], returning the node that was opened: **not always `id`** (RFC-090 §14.1). A commit can
/// add a heading before the section, and the section's id (an ordinal path) then differs. A caller that
/// goes on to mark the node (a selected row, an open menu) uses this one, never the id it was given.
pub fn open_node_at(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
    id: omriss_core::NodeId,
) -> Option<omriss_core::NodeId> {
    let id = commit_and_find(session, draft, status, id)?;
    let before = Before::moving(session);
    if session.write().focus(id).is_err() {
        return None;
    }
    sync(session, draft, *status, before);
    Some(id)
}

/// Opens the whole-document view, by the same sequence as [`open_node`].
pub fn open_overview(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
) -> bool {
    if !commit_or_block(session, draft, status) {
        return false;
    }
    let before = Before::moving(session);
    session.write().show_outline();
    sync(session, draft, *status, before);
    true
}

/// Opens the plain file text view, committing a pending section draft first
/// (RFC-076 §3.3: two drafts are never live at once). The one way every button
/// that opens that view does it.
pub fn open_raw(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
) -> bool {
    if !commit_or_block(session, draft, status) {
        return false;
    }
    let before = Before::moving(session);
    session.write().show_raw();
    sync(session, draft, *status, before);
    true
}

/// Zooms out one level (Up, Esc), by the same sequence as [`open_node`].
pub fn zoom_out(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
) -> bool {
    if !commit_or_block(session, draft, status) {
        return false;
    }
    let before = Before::moving(session);
    session.write().zoom_out();
    sync(session, draft, *status, before);
    true
}

/// Shows the preview, which takes the Writing Area's field away: pending typing is
/// committed, and what arrives in the field meanwhile too (RFC-090 §8.1).
pub fn open_preview(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
    mut preview_open: Signal<bool>,
) -> bool {
    if !commit_and_resync(session, draft, status) {
        return false;
    }
    let before = Before::moving(session);
    leave(draft, before.into_change(*session, *status));
    preview_open.set(true);
    true
}

/// Shows the focused node's committed content: the draft, and its field, take
/// [`document_text`]. For a change the field did not make itself (RFC-090 §3.2).
/// `before` is what the action was, taken before it: it says what to do if typing that
/// omriss has not received is in the field (§8.1.2).
pub fn sync(
    session: &Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: Signal<String>,
    before: Before,
) {
    // RFC-088 §3.3: the draft is never reset over text the page holds and Rust never
    // received. Every path here commits first, which refuses on a disagreement; this is
    // the second line, for a caller that does not.
    if !crate::input_ledger::agrees() {
        return;
    }
    let text = document_text(session);
    let change: Change = before.into_change(*session, status);
    show_text(draft, text, Caret::Moved, change);
}

/// What the draft of the current view holds when nothing is pending: Markdown's section
/// body, (RFC-054 J7b) a JSON node's editable text (a value) or full raw text (a
/// container), or the plain file text.
fn document_text(session: &Signal<EditorSession>) -> String {
    if session.read().raw_editing() {
        // The raw text, and the revision the raw draft is now composed against.
        let mut session = *session;
        return session.write().reload_raw_draft();
    }
    let s = session.read();
    let text = if s.format() == DocumentFormat::Markdown {
        s.current_snapshot().map(|snap| snap.body)
    } else {
        match s.focused_structured_content() {
            Some(FocusedContent::StructuredValue { editable_text, .. }) => Some(editable_text),
            Some(FocusedContent::StructuredGroup { .. }) => s.focused_structured_raw_text(),
            _ => None,
        }
    };
    text.unwrap_or_default()
}

#[cfg(test)]
mod tests;
