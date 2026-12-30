//! The one dispatcher (RFC-081 §8.2).
//!
//! Keys, Quick Actions and the toolbar all reach [`dispatch`] with a [`Command`]. Its `match`
//! has an arm for every command and no wildcard: a new variant without a handler does not
//! compile, and `the_dispatcher_has_no_wildcard_and_no_empty_arm` holds the rest.
//!
//! Free functions called from `use_callback` wrappers in [`super::app`].
//! Separated here to keep `app.rs` under the 500-ELOC guideline.

use dioxus::prelude::*;
use omriss_components::{AreaWanted, PanelClose};
use omriss_ui::i18n::t_args;
use omriss_ui::{Command, Situation, StatsUnit, TextSize, ViewMode, refusal};

use crate::shell::settings_dialog::set_text_size;

use crate::shell::actions::{handle_new_guarded, handle_open_guarded, handle_save};
use crate::shell::app_ctx::{
    AppCtx, MapPanel, change_settings, commit_pending, leave_raw_guarded, sync_draft,
};
use crate::shell::open_recent::open_recent;
use crate::shell::settings_dialog::open_settings;
use crate::storage::settings::SettingChange;
use omriss_components::PaletteStart;
use omriss_components::draft_sync::{self, Before};
use omriss_components::{Direction, HistoryKey, OverviewKey, act_on_history, act_on_overview, go};

fn open_search_if_available(ctx: AppCtx) {
    let mut search_open = ctx.search_open;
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
    // In a narrow window the Map is a panel, opened and closed, and **never remembered** (RFC-080 §15.1 item 3): the choice in the
    // settings is for a wide window and is not touched here.
    if *ctx.narrow.read() {
        if ctx.map_panel.read().is_open() {
            close_map_panel(ctx, PanelClose::Dismissed);
        } else {
            ctx.map_panel.set(MapPanel::OpenByKey);
        }
        return;
    }
    let visible = !*ctx.map_visible.read();
    ctx.map_visible.set(visible);
    // Through the one writer (RFC-083 §10.5): the map still does what was asked if this cannot be
    // saved, and the user is told, once.
    change_settings(ctx, SettingChange::DocumentMap(visible));
}

/// Closes the panel, and puts the keyboard where `why` says: back where the panel was opened from, in the Writing Area when a section
/// was opened from it, or nowhere (the click that closed it has put it).
pub(crate) fn close_map_panel(mut ctx: AppCtx, why: PanelClose) {
    let from = *ctx.map_panel.peek();
    if !from.is_open() {
        return;
    }
    ctx.map_panel.set(MapPanel::Closed);
    match (why, from) {
        (PanelClose::ClickedOutside, _) => {}
        (PanelClose::Dismissed, MapPanel::OpenFromStrip) => {
            let n = *ctx.strip_take.peek();
            ctx.strip_take.set(n + 1);
        }
        (PanelClose::Dismissed, _) | (PanelClose::SectionOpened, _) => {
            go_to(ctx, AreaWanted::Writing)
        }
    }
}

// ── The dispatcher ────────────────────────────────────────────────────────────

/// Which command a key press asks for, given where the keys are acting (RFC-081 §8.3). Esc
/// is "up one level", where Esc does that; with the search panel open it closes it, and in
/// the plain file text it leaves it. Every other key is the command it is bound to.
pub(crate) fn command_for_key(command: Command, search_open: bool, raw: bool) -> Command {
    match command {
        Command::UpOneLevel if search_open => Command::CloseSearch,
        Command::UpOneLevel if raw => Command::ToggleRaw,
        other => other,
    }
}

/// Does what `command` asks. The one dispatcher: a key, a Quick Actions row and a toolbar
/// button all end here.
pub(crate) fn dispatch(command: Command, mut ctx: AppCtx) {
    // The one check (RFC-081 §11.1.6): Quick Actions shows a command disabled with the sentence this gives, so the
    // list and the dispatcher cannot disagree. A refused command says why on the status line, as it always did for
    // "Up one level" in the overview, and does nothing else.
    let situation = Situation::of(
        &ctx.session.read(),
        draft_sync::is_pending(&ctx.session, &ctx.draft),
    )
    .with_text_size(*ctx.text_size.read());
    if let Some(why) = refusal(command, &situation) {
        ctx.status.set(why.into());
        return;
    }
    match command {
        Command::Open => handle_open_guarded(ctx),
        Command::New => handle_new_guarded(ctx),
        Command::Save => handle_save(ctx, false),
        Command::SaveAs => handle_save(ctx, true),
        // The same functions as the keys, the toolbar and Quick Actions (0.18.0 E.1). Like the
        // overview's keys below, the keys reach the root only when it has focus itself; the
        // document's surfaces handle theirs the same way.
        Command::Undo => history(ctx, HistoryKey::Undo),
        Command::Redo => history(ctx, HistoryKey::Redo),
        Command::Back => go(Direction::Back, ctx.session, ctx.draft, ctx.status),
        Command::Forward => go(Direction::Forward, ctx.session, ctx.draft, ctx.status),
        Command::UpOneLevel => up_one_level(ctx),
        Command::ToggleRaw => toggle_raw(ctx),
        Command::TogglePreview => toggle_preview(ctx),
        Command::ToggleDocumentMap => toggle_document_map(ctx),
        Command::Search => search(ctx),
        Command::DocumentStatistics => show_statistics(ctx),
        Command::Settings => open_settings(ctx),
        Command::OpenRecent => open_recent(ctx),
        Command::QuickActions => {
            let mut palette_open = ctx.palette_open;
            let open = !*palette_open.read();
            if open {
                ctx.palette_start.set(PaletteStart::Actions);
            }
            palette_open.set(open);
        }
        // F1: the same list, at the keys that work where the user is (RFC-081 §12.1).
        Command::Help => {
            ctx.palette_start.set(PaletteStart::KeysHere);
            let mut palette_open = ctx.palette_open;
            palette_open.set(true);
        }
        // Moving between the parts of the window. The focus script does it: Rust only says where (§11.1.4).
        Command::GoToToolbar => go_to(ctx, AreaWanted::Toolbar),
        Command::GoToWriting => go_to(ctx, AreaWanted::Writing),
        Command::NextArea => go_to(ctx, AreaWanted::Next),
        Command::PreviousArea => go_to(ctx, AreaWanted::Previous),
        // A hidden map is shown first, and stays shown: choosing "Go to" never hides anything.
        Command::GoToMap => {
            if !ctx.map_shown() {
                toggle_document_map(ctx);
            }
            go_to(ctx, AreaWanted::Map);
        }
        Command::LargerText => step_text_size(ctx, TextSize::larger),
        Command::SmallerText => step_text_size(ctx, TextSize::smaller),
        Command::NormalText => step_text_size(ctx, |_| Some(TextSize::NORMAL)),
        // Every key, grouped by where it works: Quick Actions, opened at that list (RFC-081 §3.3a).
        Command::KeyboardShortcuts => {
            ctx.palette_start.set(PaletteStart::AllKeys);
            let mut palette_open = ctx.palette_open;
            palette_open.set(true);
        }
        Command::CloseSearch => {
            let mut search_open = ctx.search_open;
            search_open.set(false);
        }
        // The overview's keys. They reach the root only when it has focus itself (RFC-087
        // §9.4); on a card, the overview handles them the same way.
        Command::OpenCard => overview(ctx, OverviewKey::Open),
        Command::PreviousCard => overview(ctx, OverviewKey::Previous),
        Command::NextCard => overview(ctx, OverviewKey::Next),
    }
}

/// Asks the focus script to send the keyboard to a part of the window.
fn go_to(mut ctx: AppCtx, wanted: AreaWanted) {
    let request = *ctx.area_request.peek();
    ctx.area_request.set(request.asking(wanted));
}

/// One step of the text sizes RFC-080 offers, and the status line says the size now (RFC-081 §12.1). The check
/// before the dispatcher has already refused a step past either end, with the sentence that says so.
fn step_text_size(mut ctx: AppCtx, step: fn(TextSize) -> Option<TextSize>) {
    let Some(size) = step(*ctx.text_size.read()) else {
        return;
    };
    set_text_size(ctx, size);
    let lang = *ctx.locale.read();
    let name = t_args(lang, size.name_key(), &[]);
    let message = t_args(
        lang,
        "status.text_size",
        &[("name", &name), ("percent", &size.percent().to_string())],
    );
    ctx.status.set(message);
}

/// Zooms out one level, from a section. In the plain file text it leaves it, as Esc does, so Quick
/// Actions and the key agree (RFC-081 §9.4). In the overview there is no level above, and the status
/// line says so: a listed command that cannot act says why. What is pending is applied first.
fn up_one_level(mut ctx: AppCtx) {
    if ctx.session.read().is_raw() {
        leave_raw_guarded(ctx);
        return;
    }
    if !matches!(ctx.session.read().view_mode(), ViewMode::Focus(_)) {
        if ctx.session.read().document_open() {
            ctx.status.set("status.no_level_above".into());
        }
        return;
    }
    if !commit_pending(ctx) {
        return;
    }
    let before = Before::moving(&ctx.session);
    ctx.session.write().zoom_out();
    sync_draft(ctx, before);
    ctx.selected_card.set(0);
}

/// Search opens the search panel and focuses its field, from the keys, Quick Actions and the toolbar
/// alike. **It never closes it** (RFC-081 §9.2): choosing "Search" and having the panel disappear
/// misleads, and Esc is what closes it. With the panel open, it is shown again, so its field takes focus
/// (the query is kept: it is the shell's).
fn search(ctx: AppCtx) {
    if *ctx.search_open.read() {
        let mut epoch = ctx.search_epoch;
        let next = epoch.peek().wrapping_add(1);
        epoch.set(next);
    } else {
        open_search_if_available(ctx);
    }
}

/// Opens the plain file text, or leaves it.
fn toggle_raw(ctx: AppCtx) {
    if ctx.session.read().is_raw() {
        leave_raw_guarded(ctx);
    } else {
        enter_raw(ctx);
    }
}

/// Opens the plain file text, committing what is pending first (RFC-076 §3.3).
fn enter_raw(mut ctx: AppCtx) {
    draft_sync::open_raw(&mut ctx.session, &mut ctx.draft, &mut ctx.status);
}

fn toggle_preview(mut ctx: AppCtx) {
    if !*ctx.preview_open.read() {
        draft_sync::open_preview(
            &mut ctx.session,
            &mut ctx.draft,
            &mut ctx.status,
            ctx.preview_open,
        );
    } else if commit_pending(ctx) {
        ctx.preview_open.set(false);
    }
}

fn history(ctx: AppCtx, key: HistoryKey) {
    act_on_history(key, ctx.session, ctx.draft, ctx.status);
}

fn overview(ctx: AppCtx, key: OverviewKey) {
    act_on_overview(key, ctx.session, ctx.draft, ctx.status, ctx.selected_card);
}

/// RFC-046: the document's statistics, as a status message.
fn show_statistics(mut ctx: AppCtx) {
    let stats = ctx.session.read().stats();
    let lang = *ctx.locale.read();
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
    ctx.status.set(msg);
}

#[cfg(test)]
mod tests;
