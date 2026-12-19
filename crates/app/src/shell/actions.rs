//! Action handlers — stateless free functions that act on [`AppCtx`] signals.
//!
//! Each function corresponds to one `use_callback` in [`super::app`].
//! Extracting them here keeps `app.rs` to signal wiring and the render tree.

use std::path::Path;

use dioxus::prelude::*;
use omriss_ui::{EditorSession, StructuralEditError};

use crate::file::failure::OpenFailure;
use crate::file::file_dialog::{self, DialogKind, OpenOutcome, SaveOutcome};
use crate::shell::app_ctx::{
    AppCtx, Modal, change_settings, commit_pending, has_unsaved, sync_draft,
};
use crate::shell::failure_text::dialog_did_not_open_key;
use crate::shell::save_outcome::apply_save_outcome;
use crate::storage::settings::SettingChange;
use omriss_components::draft_sync::Before;
use omriss_components::{
    ConfirmDeleteChoice, ExtModifiedChoice, SectionTitleAction, SectionTitleChoice, UnsavedChoice,
};

// ── File operations ──────────────────────────────────────────────────────────

/// What belonged to the document that was just replaced, by Open, New, Reload or a
/// recent file. What the old text area held is moot (RFC-088; the user chose to discard
/// it, or it was saved), and the search panel's results were made from it, so the panel
/// closes (0.18.0 D.2).
fn document_replaced(mut ctx: AppCtx) {
    omriss_components::input_ledger::forget();
    ctx.search_open.set(false);
}

/// Handle the result of an open-file operation.
pub(crate) fn handle_load(outcome: OpenOutcome, mut ctx: AppCtx) {
    match outcome {
        OpenOutcome::Cancelled => {}
        // The dialog never opened (RFC-089 §9.8): said in the status line, never a silent nothing.
        OpenOutcome::DialogDidNotOpen => ctx
            .status
            .set(dialog_did_not_open_key(DialogKind::Open).into()),
        OpenOutcome::Failed { failure } => {
            ctx.modal.set(Modal::OpenError { failure });
        }
        OpenOutcome::Loaded {
            text,
            path,
            profile,
            stamp,
        } => {
            // RFC-054 J3: the format governs which adapter's structure
            // document_map_nodes() projects. detect_format is extension-only
            // (RFC-052 §5.1); a real path is available here (unlike inside
            // omriss-ui, which only ever sees `file_name: Option<String>`),
            // so detection happens at this boundary and the result is
            // supplied to the session, matching how `profile` already flows
            // in "detected upstream, passed in".
            let format = omriss_core::formats::detection::detect_format(Some(&path), &text);
            match EditorSession::open_detected(text, Some(path.clone()), profile, format) {
                Ok(opened) => {
                    let before = Before::replacing(&ctx.session);
                    ctx.session.set(opened);
                    ctx.selected_card.set(0);
                    // One opening rule for every format (RFC-085 §3.3): a file
                    // whose structure cannot be read opens in plain file text;
                    // otherwise the first top-level node is focused, so the
                    // editor is ready and the Document Map's highlighted row is
                    // the node the Writing Area shows.
                    ctx.session.write().settle_on_open();
                    document_replaced(ctx);
                    sync_draft(ctx, before);
                    // What a later save compares the file with (RFC-068 §7.6).
                    ctx.session.write().set_disk_stamp(Some(stamp));
                    ctx.status.set("status.ready".into());
                    // RFC-036: persist the path to the recent-files list. A settings
                    // file is TOML, so only a path that is text can be kept in it
                    // (RFC-068 §7.5): any other still opens and saves, and is not listed.
                    if let Some(change) = SettingChange::opened(&path) {
                        change_settings(ctx, change);
                    }
                    ctx.recent_files
                        .set(ctx.settings.read().settings().valid_recent_files());
                }
                // `open_detected` fails only on an internal outline invariant (a bug in
                // omriss, never in the user's text: any text is valid Markdown, and a
                // JSON syntax error is not an error here, RFC-085). The honest thing
                // is to say so, not to panic.
                Err(_) => ctx.modal.set(Modal::OpenError {
                    failure: OpenFailure::Internal,
                }),
            }
        }
    }
}

/// Open a file, guarded by an unsaved-changes check.
pub(crate) fn handle_open_guarded(mut ctx: AppCtx) {
    if has_unsaved(ctx) {
        ctx.modal.set(Modal::UnsavedBeforeOpen);
    } else {
        handle_load(file_dialog::open_markdown(&ctx.dialog_labels()), ctx);
    }
}

/// RFC-088: `true` when the draft is what the text area holds. Otherwise the read-back has
/// started and will run this save again once the draft is whole; this one stops.
fn draft_sync_gate(ctx: AppCtx, force_new_path: bool) -> bool {
    omriss_components::input_ledger::gate(
        ctx.draft,
        ctx.status,
        Some(Box::new(move || handle_save(ctx, force_new_path))),
    )
}

/// Save the current document (`force_new_path = true` triggers Save As).
pub(crate) fn handle_save(mut ctx: AppCtx, force_new_path: bool) {
    // RFC-088: a save never writes a draft that is older than the text area. On a
    // disagreement the value is read back, and this save goes on by itself when it has it.
    if !draft_sync_gate(ctx, force_new_path) {
        return;
    }
    if !commit_pending(ctx) {
        return;
    }
    let existing = if force_new_path {
        None
    } else {
        ctx.session.read().file_path().map(Path::to_path_buf)
    };
    // External modification check (RFC-015, RFC-068 §7.6): by what the file holds, not
    // by its timestamp.
    if let Some(path) = existing.as_deref()
        && file_dialog::changed_on_disk(path, ctx.session.read().disk_stamp())
    {
        ctx.modal.set(Modal::ExternalModified);
        return;
    }
    let profile = ctx.session.read().profile().clone();
    let outcome = file_dialog::save_markdown(
        existing.as_deref(),
        ctx.session.read().source(),
        &profile,
        &ctx.dialog_labels(),
    );
    finish_save(outcome, &mut ctx);
}

/// Shows a finished save: marks the document saved when the file was written, and sets
/// the status ([`apply_save_outcome`] decides both).
fn finish_save(outcome: SaveOutcome, ctx: &mut AppCtx) {
    let key = apply_save_outcome(&mut ctx.session.write(), outcome);
    if let Some(key) = key {
        ctx.status.set(key.into());
    }
}

/// Create a blank document, resetting all transient state.
pub(crate) fn handle_new(mut ctx: AppCtx) {
    let before = Before::replacing(&ctx.session);
    ctx.session.set(EditorSession::new_document());
    ctx.selected_card.set(0);
    document_replaced(ctx);
    sync_draft(ctx, before);
    ctx.status.set("status.ready".into());
}

/// Create a blank document, guarded by an unsaved-changes check.
pub(crate) fn handle_new_guarded(mut ctx: AppCtx) {
    if has_unsaved(ctx) {
        ctx.modal.set(Modal::UnsavedBeforeNew);
    } else {
        handle_new(ctx);
    }
}

// ── Modal handlers ────────────────────────────────────────────────────────────

/// Handle the user's response to the "unsaved changes" dialog.
pub(crate) fn handle_unsaved_choice(choice: UnsavedChoice, mut ctx: AppCtx) {
    let pending = ctx.modal.read().clone();
    match choice {
        UnsavedChoice::Save => {
            handle_save(ctx, false);
            // The one rule for "unsaved" (RFC-088 §10): a save that was refused, or is waiting
            // for lost typing to be read back, leaves typing that is not in the file, and the
            // open or new that was waiting must not go on over it.
            if !has_unsaved(ctx) {
                ctx.modal.set(Modal::None);
                match pending {
                    Modal::UnsavedBeforeOpen => {
                        handle_load(file_dialog::open_markdown(&ctx.dialog_labels()), ctx);
                    }
                    Modal::UnsavedBeforeNew => handle_new(ctx),
                    Modal::UnsavedBeforeOpenRecent { path } => handle_load(
                        file_dialog::open_markdown_path(std::path::Path::new(&path)),
                        ctx,
                    ),
                    _ => {}
                }
            }
        }
        UnsavedChoice::Discard => {
            ctx.modal.set(Modal::None);
            match pending {
                Modal::UnsavedBeforeOpen => {
                    handle_load(file_dialog::open_markdown(&ctx.dialog_labels()), ctx)
                }
                Modal::UnsavedBeforeNew => handle_new(ctx),
                Modal::UnsavedBeforeOpenRecent { path } => handle_load(
                    file_dialog::open_markdown_path(std::path::Path::new(&path)),
                    ctx,
                ),
                _ => {}
            }
        }
        UnsavedChoice::Cancel => ctx.modal.set(Modal::None),
    }
}

/// Handle the user's response to the "external modification" dialog.
pub(crate) fn handle_ext_modified_choice(choice: ExtModifiedChoice, mut ctx: AppCtx) {
    ctx.modal.set(Modal::None);
    match choice {
        ExtModifiedChoice::Overwrite => {
            if !commit_pending(ctx) {
                return;
            }
            let existing = ctx.session.read().file_path().map(Path::to_path_buf);
            let profile = ctx.session.read().profile().clone();
            let outcome = file_dialog::save_markdown(
                existing.as_deref(),
                ctx.session.read().source(),
                &profile,
                &ctx.dialog_labels(),
            );
            finish_save(outcome, &mut ctx);
        }
        ExtModifiedChoice::Reload => handle_reload(ctx),
        ExtModifiedChoice::SaveAs => handle_save(ctx, true),
        ExtModifiedChoice::Cancel => {}
    }
}

/// Replaces the document with the file as it is on disk (RFC-068 §7.7), as one undo
/// step: Ctrl+Z brings back the unsaved text, and saving that text asks again, because
/// the session then holds the stamp of the file it was made from. The document is
/// untouched if the file cannot be read (a file that was removed, or one that is no
/// longer UTF-8 text): the user is told why, as when opening it.
pub(crate) fn handle_reload(mut ctx: AppCtx) {
    let Some(path) = ctx.session.read().file_path().map(Path::to_path_buf) else {
        return;
    };
    match file_dialog::open_markdown_path(&path) {
        OpenOutcome::Loaded {
            text,
            profile,
            stamp,
            ..
        } => {
            let before = Before::editing(&ctx.session);
            let reloaded = ctx.session.write().reload_from_disk(text, profile, stamp);
            match reloaded {
                Ok(()) => {
                    // The same opening rule as any open (RFC-085 §3.3).
                    ctx.session.write().settle_on_open();
                    ctx.selected_card.set(0);
                    document_replaced(ctx);
                    sync_draft(ctx, before);
                    ctx.status.set("status.reloaded".into());
                }
                Err(_) => ctx.modal.set(Modal::OpenError {
                    failure: OpenFailure::Internal,
                }),
            }
        }
        OpenOutcome::Failed { failure } => ctx.modal.set(Modal::OpenError { failure }),
        // `open_markdown_path` shows no dialog, so neither of these can come from it.
        OpenOutcome::Cancelled | OpenOutcome::DialogDidNotOpen => {}
    }
}

/// Handle the user's response to the section-delete confirmation.
pub(crate) fn handle_confirm_delete(choice: ConfirmDeleteChoice, mut ctx: AppCtx) {
    ctx.modal.set(Modal::None);
    if choice == ConfirmDeleteChoice::Delete {
        let before = Before::editing(&ctx.session);
        let del_result = ctx.session.write().delete_focused();
        match del_result {
            Ok(_) => {
                sync_draft(ctx, before);
                ctx.status.set("status.unsaved".into());
            }
            Err(_) => ctx.status.set("error.struct.stale_node".into()),
        }
    }
}

/// Handle the user's response to a Document Map title dialog.
pub(crate) fn handle_section_title_choice(
    action: SectionTitleAction,
    choice: SectionTitleChoice,
    mut ctx: AppCtx,
) {
    ctx.modal.set(Modal::None);
    if let SectionTitleChoice::Confirm(title) = choice {
        let has_focus = ctx.session.read().current_snapshot().is_some();
        let before = Before::editing(&ctx.session);

        let result = match action {
            SectionTitleAction::AddTopLevel => ctx.session.write().add_top_level_section(&title),
            SectionTitleAction::AddInside => {
                // Compute the child heading level from the focused snapshot.
                let level = ctx
                    .session
                    .read()
                    .current_snapshot()
                    .and_then(|s| s.level)
                    .map(|l| {
                        use omriss_core::HeadingLevel::*;
                        match l {
                            H1 => H2,
                            H2 => H3,
                            H3 => H4,
                            H4 => H5,
                            _ => H6,
                        }
                    })
                    .unwrap_or(omriss_core::HeadingLevel::H2);
                // append_child_to_focused inserts at full_range.end so the
                // new section always appears after all existing children.
                ctx.session.write().append_child_to_focused(&title, level)
            }
            SectionTitleAction::AddAfter => ctx.session.write().add_after_focused(&title),
            SectionTitleAction::Rename => ctx.session.write().rename_focused(&title),
        };

        match result {
            Ok(_) => {
                let new_focus = match action {
                    SectionTitleAction::AddTopLevel => ctx
                        .session
                        .read()
                        .outline_items()
                        .last()
                        .map(|item| item.id),
                    SectionTitleAction::AddInside if has_focus => ctx
                        .session
                        .read()
                        .current_snapshot()
                        .and_then(|s| s.children.last().map(|c| c.id)),
                    SectionTitleAction::AddInside => None,
                    SectionTitleAction::AddAfter if has_focus => {
                        ctx.session.read().sibling_info().next_sibling
                    }
                    SectionTitleAction::AddAfter => None,
                    SectionTitleAction::Rename => None,
                };
                if let Some(id) = new_focus {
                    let _ = ctx.session.write().focus(id);
                }
                // Sync draft to the new section's body (empty for a freshly
                // created section) so the textarea reflects reality.
                sync_draft(ctx, before);
                ctx.status.set("status.unsaved".into());
            }
            Err(error) => ctx.status.set(section_title_failure_key(&error).into()),
        }
    }
}

/// The words for a refused add or rename. An add that would not produce its section
/// (0.18.0 E.2: the place is inside a code block, a comment or an HTML block) says so.
fn section_title_failure_key(error: &StructuralEditError) -> &'static str {
    match error {
        StructuralEditError::UnsafePreservation => "error.struct.inside_block",
        _ => "error.struct.stale_node",
    }
}

#[cfg(test)]
mod tests;
