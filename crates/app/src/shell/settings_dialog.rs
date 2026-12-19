//! The Settings dialog's side of the shell (RFC-083 §15; 0.19.0 item 9): opening and closing it, what it
//! shows, and what each choice does. Every choice goes through [`change_settings`], the one writer, so it is
//! used at once, saved, and told about in words if it cannot be saved (§10.6).
//!
//! What the dialog can **undo** is kept here, in the context, and goes when the dialog closes. It is the
//! *last* thing done: another choice takes it away, so that Undo never puts back what a later choice changed.

use dioxus::prelude::*;
use omriss_components::{Disclosure, LanguageChoice, SettingsDone, SettingsEvent, SettingsView};
use omriss_ui::i18n::Locale;
use omriss_ui::{Colors, LineSpacing, TextSize, WritingFont};

use crate::shell::app_ctx::{AppCtx, Modal, change_settings};
use crate::storage::settings::SettingChange;

/// What Undo puts back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SettingsUndo {
    /// A clear: the list as it was.
    Cleared(Vec<String>),
    /// Remembering turned off, which cleared the list: both come back.
    TurnedOff(Vec<String>),
    /// A reset: the settings it changed, as they were.
    Reset {
        language: Option<String>,
        text_size: TextSize,
        colors: Colors,
        writing_font: WritingFont,
        line_spacing: LineSpacing,
        wrap: bool,
        remember: bool,
    },
}

impl SettingsUndo {
    fn done(&self) -> SettingsDone {
        match self {
            SettingsUndo::Cleared(_) => SettingsDone::Cleared,
            SettingsUndo::TurnedOff(_) => SettingsDone::TurnedOff,
            SettingsUndo::Reset { .. } => SettingsDone::Reset,
        }
    }
}

/// Opens the dialog. Nothing is undone from a dialog that was closed.
pub(crate) fn open_settings(mut ctx: AppCtx) {
    ctx.settings_undo.set(None);
    ctx.modal.set(Modal::Settings);
}

/// Closes it, and with it the way back.
pub(crate) fn close_settings(mut ctx: AppCtx) {
    ctx.settings_undo.set(None);
    if matches!(*ctx.modal.peek(), Modal::Settings) {
        ctx.modal.set(Modal::None);
    }
}

/// What the dialog shows now, from the settings as they are.
pub(crate) fn settings_view(ctx: AppCtx) -> SettingsView {
    let store = ctx.settings.read();
    let settings = store.settings();
    SettingsView {
        // The language on the screen, which is what this window's user chose; never what another window wrote
        // to the file since (RFC-083 §16 item 2).
        language: *ctx.language_choice.read(),
        // What is on the screen, which is what the user sees change.
        text_size: *ctx.text_size.read(),
        colors: *ctx.colors.read(),
        writing_font: *ctx.writing_font.read(),
        line_spacing: *ctx.line_spacing.read(),
        system_palette: *ctx.system_palette.read(),
        detected: crate::locale::detect_locale(),
        // What is on the screen, which is what the user sees change.
        wrap: *ctx.wrap.read(),
        remember: settings.remember_recent,
        recent_count: settings.recent_files.len(),
        open: settings
            .open_disclosures
            .iter()
            .filter_map(|name| Disclosure::from_name(name))
            .collect(),
        done: ctx.settings_undo.read().as_ref().map(SettingsUndo::done),
    }
}

/// What the language is set to: the choice, used now, and remembered.
fn set_language(mut ctx: AppCtx, choice: LanguageChoice) {
    ctx.language_choice.set(choice);
    match choice {
        LanguageChoice::Chosen(language) => {
            ctx.locale.set(language);
            change_settings(ctx, SettingChange::Language(language.tag().to_string()));
        }
        LanguageChoice::Computer => {
            ctx.locale.set(crate::locale::detect_locale());
            change_settings(ctx, SettingChange::FollowComputer);
        }
    }
}

/// The size of the text: used now (the page follows the signal), and remembered.
pub(crate) fn set_text_size(mut ctx: AppCtx, size: TextSize) {
    ctx.text_size.set(size);
    change_settings(ctx, SettingChange::TextSize(size));
}

/// The colors: used now (the page follows the signal), and remembered.
fn set_colors(mut ctx: AppCtx, colors: Colors) {
    ctx.colors.set(colors);
    change_settings(ctx, SettingChange::Colors(colors));
}

/// The font for writing: used now (the page follows the signal), and remembered.
fn set_writing_font(mut ctx: AppCtx, font: WritingFont) {
    ctx.writing_font.set(font);
    change_settings(ctx, SettingChange::WritingFont(font));
}

/// The line spacing: used now, and remembered.
fn set_line_spacing(mut ctx: AppCtx, spacing: LineSpacing) {
    ctx.line_spacing.set(spacing);
    change_settings(ctx, SettingChange::LineSpacing(spacing));
}

/// Keeps the list the Welcome screen shows in step with the settings (it shows none while remembering is off).
fn refresh_recent(mut ctx: AppCtx) {
    let list = ctx.settings.read().settings().valid_recent_files();
    ctx.recent_files.set(list);
}

/// Does what the user chose in the dialog.
pub(crate) fn handle_settings_event(event: SettingsEvent, mut ctx: AppCtx) {
    // Another choice takes the way back away (see the module's words). Opening or closing a disclosure
    // is not a choice about a setting.
    if !matches!(event, SettingsEvent::Disclosure(..) | SettingsEvent::Undo) {
        ctx.settings_undo.set(None);
    }
    let wrap_before = *ctx.wrap.peek();
    let text_size_before = *ctx.text_size.peek();
    let colors_before = *ctx.colors.peek();
    let font_before = *ctx.writing_font.peek();
    let spacing_before = *ctx.line_spacing.peek();
    let (list_before, remember_before) = {
        let store = ctx.settings.read();
        let s = store.settings();
        (s.recent_files.clone(), s.remember_recent)
    };
    // What Reset lists and Undo puts back is the language on the screen, by the same rule as the dialog.
    let language_before = match *ctx.language_choice.peek() {
        LanguageChoice::Chosen(l) => Some(l.tag().to_string()),
        LanguageChoice::Computer => None,
    };
    match event {
        SettingsEvent::Language(choice) => set_language(ctx, choice),
        SettingsEvent::TextSize(size) => set_text_size(ctx, size),
        SettingsEvent::Colors(colors) => set_colors(ctx, colors),
        SettingsEvent::WritingFont(font) => set_writing_font(ctx, font),
        SettingsEvent::LineSpacing(spacing) => set_line_spacing(ctx, spacing),
        SettingsEvent::Wrap(on) => {
            ctx.wrap.set(on);
            change_settings(ctx, SettingChange::LineWrap(on));
        }
        SettingsEvent::RememberOn => {
            change_settings(ctx, SettingChange::RememberRecent(true));
            refresh_recent(ctx);
        }
        SettingsEvent::RememberOff => {
            // Off clears the list with it, **in the same write** (RFC-083 §16 item 1): what the question said.
            // Nothing is recorded while it is off.
            change_settings(ctx, SettingChange::RememberRecent(false));
            ctx.settings_undo
                .set(Some(SettingsUndo::TurnedOff(list_before)));
            refresh_recent(ctx);
        }
        SettingsEvent::ClearRecent => {
            change_settings(ctx, SettingChange::ClearRecent);
            ctx.settings_undo
                .set(Some(SettingsUndo::Cleared(list_before)));
            refresh_recent(ctx);
        }
        SettingsEvent::Reset => {
            // Only what differs is written. The recent list is never cleared by a reset.
            if language_before.is_some() {
                set_language(ctx, LanguageChoice::Computer);
            }
            if text_size_before != TextSize::NORMAL {
                set_text_size(ctx, TextSize::NORMAL);
            }
            if colors_before != Colors::Computer {
                set_colors(ctx, Colors::Computer);
            }
            if font_before != WritingFont::Mono {
                set_writing_font(ctx, WritingFont::Mono);
            }
            if spacing_before != LineSpacing::Normal {
                set_line_spacing(ctx, LineSpacing::Normal);
            }
            if !wrap_before {
                ctx.wrap.set(true);
                change_settings(ctx, SettingChange::LineWrap(true));
            }
            if !remember_before {
                change_settings(ctx, SettingChange::RememberRecent(true));
            }
            ctx.settings_undo.set(Some(SettingsUndo::Reset {
                language: language_before,
                text_size: text_size_before,
                colors: colors_before,
                writing_font: font_before,
                line_spacing: spacing_before,
                wrap: wrap_before,
                remember: remember_before,
            }));
            refresh_recent(ctx);
        }
        SettingsEvent::Undo => {
            let undo = ctx.settings_undo.peek().clone();
            ctx.settings_undo.set(None);
            match undo {
                Some(SettingsUndo::Cleared(list)) => {
                    change_settings(ctx, SettingChange::RestoreRecent(list));
                }
                Some(SettingsUndo::TurnedOff(list)) => {
                    change_settings(ctx, SettingChange::RememberRecent(true));
                    change_settings(ctx, SettingChange::RestoreRecent(list));
                }
                Some(SettingsUndo::Reset {
                    language,
                    text_size,
                    colors,
                    writing_font,
                    line_spacing,
                    wrap,
                    remember,
                }) => {
                    match language.as_deref().and_then(Locale::from_tag) {
                        Some(l) => set_language(ctx, LanguageChoice::Chosen(l)),
                        None => set_language(ctx, LanguageChoice::Computer),
                    }
                    set_text_size(ctx, text_size);
                    set_colors(ctx, colors);
                    set_writing_font(ctx, writing_font);
                    set_line_spacing(ctx, line_spacing);
                    ctx.wrap.set(wrap);
                    change_settings(ctx, SettingChange::LineWrap(wrap));
                    change_settings(ctx, SettingChange::RememberRecent(remember));
                }
                None => {}
            }
            refresh_recent(ctx);
        }
        SettingsEvent::Disclosure(disclosure, open) => change_settings(
            ctx,
            SettingChange::Disclosure {
                name: disclosure.name().to_string(),
                open,
            },
        ),
    }
}

#[cfg(test)]
mod tests;
