//! Shared application context bundled as a `Copy` struct for clean
//! handoff between the `App` component and free-function action/dispatch
//! handlers in `actions.rs` and `dispatch.rs`.

use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::{Locale, t};

use crate::file::failure::OpenFailure;
use crate::file::file_dialog::DialogLabels;
use crate::storage::settings::{
    Found, SettingChange, SettingsNotice, SettingsStore, SettingsUpdate,
};

use omriss_components::SectionTitleAction;
use omriss_components::draft_sync::{self, Before};

// ── Modal state ──────────────────────────────────────────────────────────────

/// Which blocking dialog (if any) is currently visible.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) enum Modal {
    #[default]
    None,
    /// Unsaved-changes guard — pending action runs after the user decides.
    UnsavedBeforeOpen,
    UnsavedBeforeNew,
    /// A recent file was chosen while there are unsaved changes: the same question as before Open, and the
    /// file waits for the answer (RFC-083 §15 item 6).
    UnsavedBeforeOpenRecent {
        path: String,
    },
    /// The Open recent list (RFC-083 §15 item 6).
    OpenRecent,
    /// External file modification detected before overwriting the disk file.
    ExternalModified,
    /// Confirm deletion of a section and its subtree (RFC-025).
    ConfirmDelete {
        title: String,
        child_count: usize,
    },
    /// Collect a title for a Document Map structure action.
    SectionTitle {
        action: SectionTitleAction,
        initial_title: String,
    },
    /// File open failed — surface cause and recovery options (RFC-039).
    OpenError {
        failure: OpenFailure,
    },
    /// The Settings dialog (RFC-083 §15). Nothing is pending in it: every choice is used and saved at once.
    Settings,
}

// ── AppCtx ───────────────────────────────────────────────────────────────────

/// All signals that action handlers and the keyboard dispatcher need.
/// `Signal<T>: Copy`, so this struct is `Copy` and threads cleanly into
/// free functions without reference lifetimes.
#[derive(Clone, Copy)]
pub(crate) struct AppCtx {
    pub session: Signal<EditorSession>,
    pub draft: Signal<String>,
    pub status: Signal<String>,
    pub selected_card: Signal<usize>,
    pub modal: Signal<Modal>,
    pub recent_files: Signal<Vec<String>>,
    pub locale: Signal<Locale>,
    /// What this window's user chose for the language: a language, or "the same as my computer". It is the
    /// choice the dialog shows and Reset lists (RFC-083 §16 item 2); the file may hold another window's.
    pub language_choice: Signal<omriss_components::LanguageChoice>,
    /// Whether the Document Map is shown **in a window that is not narrow** (RFC-087): the choice, which is saved. In a narrow
    /// window the choice is not what is shown (`map_shown`).
    pub map_visible: Signal<bool>,
    /// Whether the window is narrower than 44.25 rem (RFC-080 §15.1 item 3), as the page says it.
    pub narrow: Signal<bool>,
    /// The Map as a panel over the Writing Area, in a narrow window: closed, or open and from where (so that closing gives
    /// the focus back to where it was). **Never written to the settings.**
    pub map_panel: Signal<MapPanel>,
    /// Counts the times the strip is to take the keyboard back (a panel opened from it was closed by its Close, F9 or Esc).
    pub strip_take: Signal<u32>,
    /// Whether the search panel is open: it closes when the document is replaced.
    pub search_open: Signal<bool>,
    /// Counts the times Search was asked for while the panel was open: the panel is keyed by it, so it
    /// is shown again and its field takes focus (RFC-081 §9.2). Search opens and focuses; it never closes.
    pub search_epoch: Signal<u32>,
    /// Whether Quick Actions is open.
    pub palette_open: Signal<bool>,
    /// What Quick Actions opens at (RFC-081 §3.3).
    pub palette_start: Signal<omriss_components::PaletteStart>,
    /// Where the keyboard is sent next (RFC-081 §12.1): the root says it, the focus script acts.
    pub area_request: Signal<omriss_components::AreaRequest>,
    /// Whether the Markdown preview is shown.
    pub preview_open: Signal<bool>,
    /// The one in-memory copy of the settings, loaded at start (RFC-083 §10.5).
    pub settings: Signal<SettingsStore>,
    /// What the user has been told about their settings and has not dismissed (§10.6).
    pub notices: Signal<Vec<SettingsNotice>>,
    /// Whether long lines wrap (RFC-083 §15 item 2). Read from the settings at start and changed only by the
    /// dialog, like the map's state: the screen does not follow a file read later (§13.2).
    pub wrap: Signal<bool>,
    /// The size of the text (RFC-080 §11.1.2). Read from the settings at start and changed only by the dialog.
    pub text_size: Signal<omriss_ui::TextSize>,
    /// The colors (RFC-080 §11.1.4). Read from the settings at start and changed only by the dialog.
    pub colors: Signal<omriss_ui::Colors>,
    /// The font for writing and the line spacing (RFC-080 §5.1). Changed only by the dialog.
    pub writing_font: Signal<omriss_ui::WritingFont>,
    pub line_spacing: Signal<omriss_ui::LineSpacing>,
    /// The palette the computer asks for now, as the page tells it: what "the same as my computer" is.
    pub system_palette: Signal<omriss_ui::Palette>,
    /// What the Settings dialog's Undo would put back; empty when it is closed (RFC-083 §15 items 2, 5).
    pub settings_undo: Signal<Option<crate::shell::settings_dialog::SettingsUndo>>,
    /// The save that is running, and what waits for it (RFC-093 §4.3).
    pub saving: Signal<crate::shell::save_flow::Saving>,
}

pub(crate) use omriss_components::MapPanel;

impl AppCtx {
    /// Whether the Document Map is on the screen: the saved choice in a window that is wide, the panel in one that is narrow.
    pub(crate) fn map_shown(&self) -> bool {
        if *self.narrow.read() {
            self.map_panel.read().is_open()
        } else {
            *self.map_visible.read()
        }
    }

    /// The dialog words that are not format names, in the current language: text
    /// enters the file layer, a locale does not (RFC-073 §4.4b).
    pub(crate) fn dialog_labels(&self) -> DialogLabels {
        DialogLabels {
            all_supported: t(*self.locale.read(), "dialog.filter.all_supported").to_string(),
        }
    }
}

/// Makes `change` to the settings. **The one writer** (RFC-083 §10.5, §11.1, §12): the store uses the
/// change at once, reads the file again, and writes the change (and any earlier one that could not be)
/// into what it read; if it cannot, it says so, once, and tries again at the next change. The write is
/// off the window's thread (`settings_writer`, RFC-093 §4.6).
pub(crate) fn change_settings(ctx: AppCtx, change: SettingChange) {
    crate::shell::settings_writer::change_settings(ctx, change);
}

/// What a change did, in what the user has been told (§12.2, §12.4, §13):
/// * "left as it is" goes when a read finds nothing to leave, whether or not the write works; and
///   "can read your settings file again" goes when the file is left once more;
/// * "could not be saved" goes when a write succeeds;
/// * a "repaired" notice loses each setting this write has written itself, and goes when none is left;
/// * a notice that is new is added, unless one of its kind and cause is there already.
pub(crate) fn apply_update(notices: &mut Vec<SettingsNotice>, update: SettingsUpdate) {
    match update.found {
        Found::Clear => notices.retain(|n| !n.says_a_file_was_left()),
        Found::Left => notices.retain(|n| *n != SettingsNotice::ReadAgain),
        Found::NotLooked => {}
    }
    if update.saved {
        notices.retain(|n| !matches!(n, SettingsNotice::CannotSave { .. }));
        for notice in notices.iter_mut() {
            if let SettingsNotice::Repaired { reset } = notice {
                reset.retain(|v| !update.written.iter().any(|w| w.key() == v.key()));
            }
        }
        notices.retain(|n| !matches!(n, SettingsNotice::Repaired { reset } if reset.is_empty()));
    }
    for notice in update.notices {
        if !notices.iter().any(|n| n.key() == notice.key()) {
            notices.push(notice);
        }
    }
}

/// Dismisses the notice named `key`: by what it is, never by the row it was in (§11.4).
pub(crate) fn dismiss_notice(notices: &mut Vec<SettingsNotice>, key: &str) {
    notices.retain(|n| n.key() != key);
}

#[cfg(test)]
mod tests;

// ── Shared helpers ───────────────────────────────────────────────────────────
//
// Thin wrappers over `draft_sync` (RFC-054 J7b), which owns the one
// format-aware implementation shared with `document_map_pane/draft.rs`
// and `toolbar.rs`.

/// Syncs the draft editor buffer to the committed content of the focused
/// node — Markdown's section body, or (RFC-054 J7b) a focused JSON node's
/// current editable/raw text.
pub(crate) fn sync_draft(mut ctx: AppCtx, before: Before) {
    draft_sync::sync(&ctx.session, &mut ctx.draft, ctx.status, before);
}

/// The one rule for "unsaved" (RFC-088 §10): anything that is not in the file.
pub(crate) fn has_unsaved(ctx: AppCtx) -> bool {
    draft_sync::is_unsaved(&ctx.session, &ctx.draft)
}

/// Commits any pending draft into `omriss` before a save or navigation, and
/// resyncs the draft to what was committed (RFC-069 §2.1). Returns `false` — and
/// sets `status` — if the commit was refused, so the caller can stop.
pub(crate) fn commit_pending(mut ctx: AppCtx) -> bool {
    draft_sync::commit_and_resync(&mut ctx.session, &mut ctx.draft, &mut ctx.status)
}

/// Leaves the raw view (RFC-076 §3.3). A raw draft that has not been committed
/// is committed first, or the leave is refused: the raw draft and the section
/// draft that comes back into view must never both be live. Returns `false` —
/// and sets `status` — when the commit was refused, so the caller stays put.
pub(crate) fn leave_raw_guarded(mut ctx: AppCtx) -> bool {
    if !commit_pending(ctx) {
        return false;
    }
    let before = Before::moving(&ctx.session);
    ctx.session.write().leave_raw();
    sync_draft(ctx, before);
    true
}
