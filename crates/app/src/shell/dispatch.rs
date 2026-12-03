//! Keyboard-command and command-palette dispatch (RFC-014, RFC-022).
//!
//! Free functions called from `use_callback` wrappers in [`super::app`].
//! Separated here to keep `app.rs` under the 500-ELOC guideline.

use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t_args};
use omriss_ui::{StatsUnit, TOGGLE_DOCUMENT_MAP, ViewMode};

use crate::input::keyboard::AppCommand;
use crate::shell::actions::{handle_new_guarded, handle_open_guarded, handle_save};
use crate::shell::app_ctx::{
    AppCtx, commit_pending, has_pending_draft, leave_raw_guarded, sync_draft,
};
use crate::storage::settings::AppSettings;
use omriss_components::{CommandId, draft_sync};

pub(crate) fn open_search_if_available(ctx: AppCtx, mut search_open: Signal<bool>) {
    if !ctx.session.read().document_open() {
        return;
    }
    if !commit_pending(ctx) {
        return;
    }
    search_open.set(true);
}

/// Hides or shows the Document Map and remembers the choice (RFC-087). The one way
/// the map's own "« Hide" button, the strip it leaves behind and Quick Actions do
/// it. With no document open there is no map, and nothing changes.
pub(crate) fn toggle_document_map(mut ctx: AppCtx) {
    if !ctx.session.read().document_open() {
        return;
    }
    let visible = !*ctx.map_visible.read();
    ctx.map_visible.set(visible);
    // Settings errors are silent (RFC-036): the map still does what was asked.
    if let Some(path) = AppSettings::settings_path() {
        let _ = AppSettings::remember_document_map_in(&path, visible);
    }
}

// ── Keyboard dispatch ─────────────────────────────────────────────────────────

/// Handle one decoded [`AppCommand`] against the current view mode.
/// Called inside the root `onkeydown` handler.
pub(crate) fn dispatch_command(
    cmd: AppCommand,
    mode: ViewMode,
    ctx: AppCtx,
    mut search_open: Signal<bool>,
    mut palette_open: Signal<bool>,
    mut preview_open: Signal<bool>,
) {
    let AppCtx {
        mut session,
        draft: _,
        mut selected_card,
        mut status,
        ..
    } = ctx;

    match cmd {
        AppCommand::Open => handle_open_guarded(ctx),
        AppCommand::Save => handle_save(ctx, false),
        AppCommand::SaveAs => handle_save(ctx, true),
        AppCommand::ToggleRaw => {
            if session.read().is_raw() {
                leave_raw_guarded(ctx);
            } else if commit_pending(ctx) {
                session.write().show_raw();
            }
        }
        AppCommand::OpenSearch => {
            let v = !*search_open.read();
            if v {
                open_search_if_available(ctx, search_open);
            } else {
                search_open.set(false);
            }
        }
        AppCommand::OpenPalette => {
            let v = !*palette_open.read();
            palette_open.set(v);
        }
        AppCommand::TogglePreview => {
            if !commit_pending(ctx) {
                return;
            }
            let v = !*preview_open.read();
            preview_open.set(v);
        }
        AppCommand::Undo => {
            if has_pending_draft(ctx) {
                status.set("status.unsaved".into());
            } else if session.write().undo().is_ok() {
                sync_draft(ctx);
            }
        }
        AppCommand::Redo => {
            if has_pending_draft(ctx) {
                status.set("status.unsaved".into());
            } else if session.write().redo().is_ok() {
                sync_draft(ctx);
            }
        }
        AppCommand::Back => {
            if !commit_pending(ctx) {
                return;
            }
            session.write().back();
            let stale = session.write().prune_and_report();
            sync_draft(ctx);
            if stale {
                status.set("nav.stale_section".into());
            }
        }
        AppCommand::Forward => {
            if !commit_pending(ctx) {
                return;
            }
            session.write().forward();
            let stale = session.write().prune_and_report();
            sync_draft(ctx);
            if stale {
                status.set("nav.stale_section".into());
            }
        }
        AppCommand::Escape => {
            if *search_open.read() {
                search_open.set(false);
            } else if *palette_open.read() {
                palette_open.set(false);
            } else if session.read().is_raw() {
                leave_raw_guarded(ctx);
            } else if matches!(mode, ViewMode::Focus(_)) {
                if !commit_pending(ctx) {
                    return;
                }
                session.write().zoom_out();
                sync_draft(ctx);
                selected_card.set(0);
            }
        }
        AppCommand::Enter => {
            if matches!(mode, ViewMode::Outline) {
                let items = session.read().current_children();
                let idx = *selected_card.read();
                if let Some(item) = items.get(idx) {
                    let id = item.id;
                    let mut ctx = ctx;
                    draft_sync::open_node(&mut ctx.session, &mut ctx.draft, &mut ctx.status, id);
                }
            }
        }
        AppCommand::SelectUp => {
            if matches!(mode, ViewMode::Outline) {
                let len = session.read().current_children().len();
                if len > 0 {
                    let cur = *selected_card.read();
                    selected_card.set(if cur == 0 { len - 1 } else { cur - 1 });
                }
            }
        }
        AppCommand::SelectDown => {
            if matches!(mode, ViewMode::Outline) {
                let len = session.read().current_children().len();
                if len > 0 {
                    let next = (*selected_card.read() + 1) % len;
                    selected_card.set(next);
                }
            }
        }
    }
}

// ── Palette dispatch ──────────────────────────────────────────────────────────

/// Handle a command selected from Quick Actions.
pub(crate) fn dispatch_palette(
    id: CommandId,
    ctx: AppCtx,
    locale: Signal<Locale>,
    search_open: Signal<bool>,
    mut preview_open: Signal<bool>,
) {
    let AppCtx { mut session, .. } = ctx;
    match id {
        "file.open" => handle_open_guarded(ctx),
        "file.new" => handle_new_guarded(ctx),
        "file.save" => handle_save(ctx, false),
        "file.save_as" => handle_save(ctx, true),
        "view.raw" => {
            if session.read().is_raw() {
                leave_raw_guarded(ctx);
            } else if commit_pending(ctx) {
                session.write().show_raw();
            }
        }
        "view.preview" => {
            if commit_pending(ctx) {
                let v = !*preview_open.read();
                preview_open.set(v);
            }
        }
        "search.open" => open_search_if_available(ctx, search_open),
        TOGGLE_DOCUMENT_MAP => toggle_document_map(ctx),
        "view.stats" => {
            // RFC-046: show document statistics as a status message.
            let stats = session.read().stats();
            let lang = *locale.read();
            let key = match (stats.unit, stats.focused_words > 0) {
                (StatsUnit::Sections, false) => "stats.message.sections",
                (StatsUnit::Sections, true) => "stats.message.sections_focused",
                (StatsUnit::Values, false) => "stats.message.values",
                (StatsUnit::Values, true) => "stats.message.values_focused",
            };
            let msg = t_args(
                lang,
                key,
                &[
                    ("focused", &stats.focused_words.to_string()),
                    ("words", &stats.total_words.to_string()),
                    ("count", &stats.section_count.to_string()),
                ],
            );
            ctx.status.clone().set(msg);
        }
        _ => {}
    }
}
