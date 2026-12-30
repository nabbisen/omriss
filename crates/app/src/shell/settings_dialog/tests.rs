//! RFC-083 §15, level 2: each choice in the Settings dialog does what it says, is used and saved at once,
//! and can be undone from the dialog until another choice is made or the dialog closes.
//!
//! Each is run through [`handle_settings_event`] against a mounted context whose settings store holds a
//! known state; what the user would see (the language, the wrapping, the lists) and what is saved (the
//! store) are read back.

use std::cell::Cell;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_components::{Disclosure, LanguageChoice, SettingsDone, SettingsEvent, SettingsView};
use omriss_ui::EditorSession;
use omriss_ui::i18n::Locale;
use omriss_ui::{Colors, LineSpacing, Palette, TextSize, WritingFont};

use super::{SettingsUndo, close_settings, handle_settings_event, open_settings, settings_view};
use crate::shell::app_ctx::{AppCtx, Modal, change_settings};
use crate::storage::settings::{AppSettings, SettingChange, SettingsStore};

thread_local! {
    static CTX: Cell<Option<AppCtx>> = const { Cell::new(None) };
    static START: Cell<Option<(Locale, bool)>> = const { Cell::new(None) };
}

/// Files that exist: the list the screen shows leaves out those that do not, so a test of what Undo shows
/// needs files that are there (RFC-083 §16 item 7). A test that put back paths that are gone would pass
/// whether or not the screen's list were refreshed.
fn recent() -> Vec<String> {
    let here = env!("CARGO_MANIFEST_DIR");
    ["Cargo.toml", "src/main.rs", "src/shell.rs"]
        .iter()
        .map(|file| format!("{here}/{file}"))
        .collect()
}

fn host() -> Element {
    let (locale, wrap) = START.with(Cell::get).expect("a start");
    let settings = AppSettings {
        recent_files: recent(),
        line_wrap: wrap,
        language: (locale == Locale::Ja).then(|| "ja".to_string()),
        ..AppSettings::default()
    };
    let store = SettingsStore::holding(settings);
    let ctx = AppCtx {
        session: use_signal(EditorSession::new_empty),
        draft: use_signal(String::new),
        status: use_signal(String::new),
        selected_card: use_signal(|| 0),
        modal: use_signal(Modal::default),
        recent_files: use_signal(recent),
        locale: use_signal(|| locale),
        language_choice: use_signal(|| {
            if locale == Locale::Ja {
                omriss_components::LanguageChoice::Chosen(Locale::Ja)
            } else {
                omriss_components::LanguageChoice::Computer
            }
        }),
        map_visible: use_signal(|| true),
        narrow: use_signal(|| false),
        map_panel: use_signal(crate::shell::app_ctx::MapPanel::default),
        strip_take: use_signal(|| 0),
        search_open: use_signal(|| false),
        search_epoch: use_signal(|| 0),
        palette_open: use_signal(|| false),
        palette_start: use_signal(omriss_components::PaletteStart::default),
        area_request: use_signal(omriss_components::AreaRequest::default),
        preview_open: use_signal(|| false),
        settings: use_signal(|| store),
        notices: use_signal(Vec::new),
        wrap: use_signal(|| wrap),
        text_size: use_signal(omriss_ui::TextSize::default),
        colors: use_signal(omriss_ui::Colors::default),
        writing_font: use_signal(omriss_ui::WritingFont::default),
        line_spacing: use_signal(omriss_ui::LineSpacing::default),
        system_palette: use_signal(|| omriss_ui::Palette::Dark),
        settings_undo: use_signal(|| None),
        saving: use_signal(Default::default),
    };
    CTX.with(|c| c.set(Some(ctx)));
    rsx! {}
}

/// Runs `body` with a mounted context that starts in `locale`, with wrapping `wrap`.
fn with_ctx(locale: Locale, wrap: bool, body: impl FnOnce(AppCtx)) {
    START.with(|s| s.set(Some((locale, wrap))));
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    let ctx = CTX.with(Cell::get).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || body(ctx));
}

fn list(ctx: AppCtx) -> Vec<String> {
    ctx.settings.peek().settings().recent_files.clone()
}

fn view(ctx: AppCtx) -> SettingsView {
    settings_view(ctx)
}

#[test]
fn opening_shows_the_dialog_with_nothing_to_undo_and_closing_takes_the_way_back() {
    with_ctx(Locale::En, true, |ctx| {
        open_settings(ctx);
        assert_eq!(*ctx.modal.peek(), Modal::Settings);
        assert_eq!(view(ctx).done, None);
        handle_settings_event(SettingsEvent::ClearRecent, ctx);
        assert_eq!(view(ctx).done, Some(SettingsDone::Cleared));
        close_settings(ctx);
        assert_eq!(*ctx.modal.peek(), Modal::None);
        open_settings(ctx);
        assert_eq!(
            view(ctx).done,
            None,
            "a dialog that was closed undoes nothing"
        );
        // And a dialog that is not open is not closed over another one.
        let mut modal = ctx.modal;
        modal.set(Modal::UnsavedBeforeNew);
        close_settings(ctx);
        assert_eq!(*ctx.modal.peek(), Modal::UnsavedBeforeNew);
    });
}

#[test]
fn closing_alone_and_opening_alone_each_take_the_way_back() {
    with_ctx(Locale::En, true, |ctx| {
        open_settings(ctx);
        handle_settings_event(SettingsEvent::ClearRecent, ctx);
        close_settings(ctx);
        assert_eq!(view(ctx).done, None, "closing takes it");
        // Opened by something that left an undo behind (the slot is the context's, not the dialog's).
        let mut slot = ctx.settings_undo;
        slot.set(Some(super::SettingsUndo::Cleared(recent())));
        open_settings(ctx);
        assert_eq!(view(ctx).done, None, "opening takes it too");
    });
}

#[test]
fn the_view_says_what_is_in_effect() {
    with_ctx(Locale::Ja, false, |ctx| {
        let v = view(ctx);
        assert_eq!(v.language, LanguageChoice::Chosen(Locale::Ja));
        assert!(!v.wrap && v.remember);
        assert_eq!(v.recent_count, 3);
        assert!(v.open.is_empty());
        assert_eq!(v.changed_in(Disclosure::LineWrapping), 1);
        assert_eq!(v.changed_in(Disclosure::RecentFiles), 0);
    });
    with_ctx(Locale::En, true, |ctx| {
        assert_eq!(view(ctx).language, LanguageChoice::Computer);
    });
}

#[test]
fn a_language_is_used_at_once_and_saved_and_the_computers_is_a_choice_too() {
    with_ctx(Locale::En, true, |ctx| {
        handle_settings_event(
            SettingsEvent::Language(LanguageChoice::Chosen(Locale::Ja)),
            ctx,
        );
        assert_eq!(*ctx.locale.peek(), Locale::Ja);
        assert_eq!(
            ctx.settings.peek().settings().language.as_deref(),
            Some("ja")
        );
        handle_settings_event(SettingsEvent::Language(LanguageChoice::Computer), ctx);
        assert_eq!(*ctx.locale.peek(), crate::locale::detect_locale());
        assert_eq!(ctx.settings.peek().settings().language, None);
        assert_eq!(view(ctx).language, LanguageChoice::Computer);
    });
}

#[test]
fn wrapping_is_used_at_once_and_saved() {
    with_ctx(Locale::En, true, |ctx| {
        handle_settings_event(SettingsEvent::Wrap(false), ctx);
        assert!(!*ctx.wrap.peek());
        assert!(!ctx.settings.peek().settings().line_wrap);
        assert!(!view(ctx).wrap);
        handle_settings_event(SettingsEvent::Wrap(true), ctx);
        assert!(*ctx.wrap.peek());
        assert!(ctx.settings.peek().settings().line_wrap);
    });
}

#[test]
fn clearing_the_list_forgets_the_files_and_undo_puts_them_back() {
    with_ctx(Locale::En, true, |ctx| {
        handle_settings_event(SettingsEvent::ClearRecent, ctx);
        assert!(list(ctx).is_empty());
        assert!(
            ctx.recent_files.peek().is_empty(),
            "the Welcome list follows"
        );
        assert!(
            ctx.settings.peek().settings().remember_recent,
            "still remembering"
        );
        assert_eq!(view(ctx).done, Some(SettingsDone::Cleared));
        handle_settings_event(SettingsEvent::Undo, ctx);
        assert_eq!(list(ctx), recent());
        assert_eq!(
            *ctx.recent_files.peek(),
            recent(),
            "the Welcome list follows the Undo (the files exist, so they are shown)"
        );
        assert_eq!(view(ctx).done, None, "undone once");
        handle_settings_event(SettingsEvent::Undo, ctx);
        assert_eq!(list(ctx), recent(), "nothing more to undo");
    });
}

#[test]
fn turning_remembering_off_clears_the_list_with_it_and_undo_brings_both_back() {
    with_ctx(Locale::En, true, |ctx| {
        handle_settings_event(SettingsEvent::RememberOff, ctx);
        assert!(!ctx.settings.peek().settings().remember_recent);
        assert!(list(ctx).is_empty());
        assert!(ctx.recent_files.peek().is_empty());
        assert_eq!(view(ctx).done, Some(SettingsDone::TurnedOff));
        assert_eq!(view(ctx).changed_in(Disclosure::RecentFiles), 1);
        // Nothing is recorded while it is off.
        change_settings(ctx, SettingChange::Opened("/new.md".into()));
        assert!(list(ctx).is_empty());
        handle_settings_event(SettingsEvent::Undo, ctx);
        assert!(ctx.settings.peek().settings().remember_recent);
        assert_eq!(list(ctx), recent());
        assert_eq!(
            *ctx.recent_files.peek(),
            recent(),
            "the Welcome list shows what Undo brought back"
        );
    });
}

#[test]
fn turning_it_on_again_starts_an_empty_list_that_fills_as_files_open() {
    with_ctx(Locale::En, true, |ctx| {
        handle_settings_event(SettingsEvent::RememberOff, ctx);
        handle_settings_event(SettingsEvent::RememberOn, ctx);
        assert!(ctx.settings.peek().settings().remember_recent);
        assert!(list(ctx).is_empty());
        change_settings(ctx, SettingChange::Opened("/new.md".into()));
        assert_eq!(list(ctx), vec!["/new.md"]);
    });
}

#[test]
fn a_reset_changes_what_differs_names_nothing_else_and_never_clears_the_list() {
    with_ctx(Locale::Ja, false, |ctx| {
        handle_settings_event(SettingsEvent::RememberOff, ctx);
        // The list was cleared by that, which is not the reset's doing: put it back to see.
        handle_settings_event(SettingsEvent::Undo, ctx);
        handle_settings_event(SettingsEvent::Wrap(false), ctx);
        handle_settings_event(
            SettingsEvent::Disclosure(Disclosure::RecentFiles, true),
            ctx,
        );
        let before = list(ctx);
        assert_eq!(
            view(ctx).reset_would_change(),
            vec!["settings.reset.language", "settings.reset.wrap"]
        );
        handle_settings_event(SettingsEvent::Reset, ctx);
        let s = ctx.settings.peek().settings().clone();
        assert_eq!(s.language, None);
        assert!(s.line_wrap && s.remember_recent);
        assert_eq!(*ctx.locale.peek(), crate::locale::detect_locale());
        assert!(*ctx.wrap.peek());
        assert_eq!(list(ctx), before, "a reset does not clear the list");
        assert_eq!(
            s.open_disclosures,
            vec!["recent_files"],
            "nor close what is open"
        );
        assert!(view(ctx).reset_would_change().is_empty());
        assert_eq!(view(ctx).done, Some(SettingsDone::Reset));
    });
}

#[test]
fn a_text_size_is_used_at_once_and_saved_and_the_view_says_it() {
    with_ctx(Locale::En, true, |ctx| {
        assert_eq!(view(ctx).text_size, TextSize::NORMAL);
        for size in TextSize::OFFERED {
            handle_settings_event(SettingsEvent::TextSize(size), ctx);
            assert_eq!(*ctx.text_size.peek(), size, "used at once");
            assert_eq!(ctx.settings.peek().settings().text_size, size, "kept");
            assert_eq!(view(ctx).text_size, size);
        }
    });
}

#[test]
fn a_reset_puts_the_text_size_back_to_normal_and_undo_to_what_it_was() {
    with_ctx(Locale::En, true, |ctx| {
        handle_settings_event(SettingsEvent::TextSize(TextSize::OFFERED[2]), ctx);
        assert_eq!(
            view(ctx).reset_would_change(),
            vec!["settings.reset.text_size"]
        );
        handle_settings_event(SettingsEvent::Reset, ctx);
        assert_eq!(*ctx.text_size.peek(), TextSize::NORMAL);
        assert_eq!(ctx.settings.peek().settings().text_size, TextSize::NORMAL);
        handle_settings_event(SettingsEvent::Undo, ctx);
        assert_eq!(*ctx.text_size.peek(), TextSize::OFFERED[2]);
        assert_eq!(
            ctx.settings.peek().settings().text_size,
            TextSize::OFFERED[2]
        );
    });
}

#[test]
fn a_reset_with_the_size_already_normal_does_not_write_it() {
    with_ctx(Locale::Ja, true, |ctx| {
        let before = ctx.settings.peek().settings().text_size;
        handle_settings_event(SettingsEvent::Reset, ctx);
        assert_eq!(ctx.settings.peek().settings().text_size, before);
        assert_eq!(*ctx.text_size.peek(), TextSize::NORMAL);
    });
}

#[test]
fn colors_are_used_at_once_and_saved_and_the_view_says_them() {
    with_ctx(Locale::En, true, |ctx| {
        assert_eq!(view(ctx).colors, Colors::Computer);
        for choice in Colors::ALL {
            handle_settings_event(SettingsEvent::Colors(choice), ctx);
            assert_eq!(*ctx.colors.peek(), choice, "used at once");
            assert_eq!(ctx.settings.peek().settings().colors, choice, "kept");
            assert_eq!(view(ctx).colors, choice);
        }
    });
}

#[test]
fn the_view_says_which_palette_the_computer_asks_for_as_the_page_told_it() {
    with_ctx(Locale::En, true, |ctx| {
        assert_eq!(view(ctx).system_palette, Palette::Dark);
        let mut system = ctx.system_palette;
        system.set(Palette::LightHigh);
        assert_eq!(view(ctx).system_palette, Palette::LightHigh);
    });
}

#[test]
fn a_reset_puts_the_colors_back_to_the_computers_and_undo_to_what_they_were() {
    with_ctx(Locale::En, true, |ctx| {
        handle_settings_event(
            SettingsEvent::Colors(Colors::Chosen(Palette::DarkHigh)),
            ctx,
        );
        assert_eq!(
            view(ctx).reset_would_change(),
            vec!["settings.reset.colors"]
        );
        handle_settings_event(SettingsEvent::Reset, ctx);
        assert_eq!(*ctx.colors.peek(), Colors::Computer);
        assert_eq!(ctx.settings.peek().settings().colors, Colors::Computer);
        handle_settings_event(SettingsEvent::Undo, ctx);
        assert_eq!(*ctx.colors.peek(), Colors::Chosen(Palette::DarkHigh));
        assert_eq!(
            ctx.settings.peek().settings().colors,
            Colors::Chosen(Palette::DarkHigh)
        );
    });
}

#[test]
fn the_font_and_the_spacing_are_used_at_once_and_saved_and_the_view_says_them() {
    with_ctx(Locale::En, true, |ctx| {
        for font in WritingFont::ALL {
            handle_settings_event(SettingsEvent::WritingFont(font), ctx);
            assert_eq!(*ctx.writing_font.peek(), font, "used at once");
            assert_eq!(ctx.settings.peek().settings().writing_font, font, "kept");
            assert_eq!(view(ctx).writing_font, font);
        }
        for spacing in LineSpacing::ALL {
            handle_settings_event(SettingsEvent::LineSpacing(spacing), ctx);
            assert_eq!(*ctx.line_spacing.peek(), spacing, "used at once");
            assert_eq!(ctx.settings.peek().settings().line_spacing, spacing, "kept");
            assert_eq!(view(ctx).line_spacing, spacing);
        }
    });
}

#[test]
fn a_reset_puts_the_font_and_the_spacing_back_and_undo_to_what_they_were() {
    with_ctx(Locale::En, true, |ctx| {
        handle_settings_event(SettingsEvent::WritingFont(WritingFont::Serif), ctx);
        handle_settings_event(SettingsEvent::LineSpacing(LineSpacing::Loose), ctx);
        assert_eq!(
            view(ctx).reset_would_change(),
            vec!["settings.reset.writing_font", "settings.reset.line_spacing"]
        );
        handle_settings_event(SettingsEvent::Reset, ctx);
        assert_eq!(*ctx.writing_font.peek(), WritingFont::Mono);
        assert_eq!(*ctx.line_spacing.peek(), LineSpacing::Normal);
        let kept = ctx.settings.peek().settings().clone();
        assert_eq!(
            (kept.writing_font, kept.line_spacing),
            (WritingFont::Mono, LineSpacing::Normal)
        );
        handle_settings_event(SettingsEvent::Undo, ctx);
        assert_eq!(*ctx.writing_font.peek(), WritingFont::Serif);
        assert_eq!(*ctx.line_spacing.peek(), LineSpacing::Loose);
        let kept = ctx.settings.peek().settings().clone();
        assert_eq!(
            (kept.writing_font, kept.line_spacing),
            (WritingFont::Serif, LineSpacing::Loose)
        );
    });
}

#[test]
fn undo_after_a_reset_puts_back_the_language_the_wrapping_and_the_remembering() {
    with_ctx(Locale::Ja, false, |ctx| {
        handle_settings_event(SettingsEvent::Reset, ctx);
        handle_settings_event(SettingsEvent::Undo, ctx);
        assert_eq!(*ctx.locale.peek(), Locale::Ja);
        assert_eq!(
            ctx.settings.peek().settings().language.as_deref(),
            Some("ja")
        );
        assert!(!*ctx.wrap.peek());
        assert!(!ctx.settings.peek().settings().line_wrap);
        assert_eq!(view(ctx).done, None);
    });
}

#[test]
fn another_choice_takes_the_undo_away_but_opening_a_disclosure_does_not() {
    with_ctx(Locale::En, true, |ctx| {
        handle_settings_event(SettingsEvent::ClearRecent, ctx);
        handle_settings_event(
            SettingsEvent::Disclosure(Disclosure::LineWrapping, true),
            ctx,
        );
        assert_eq!(
            view(ctx).done,
            Some(SettingsDone::Cleared),
            "a disclosure is not a choice about a setting"
        );
        handle_settings_event(SettingsEvent::Wrap(false), ctx);
        assert_eq!(
            view(ctx).done,
            None,
            "Undo would put back what a later choice changed"
        );
        handle_settings_event(SettingsEvent::Undo, ctx);
        assert!(list(ctx).is_empty(), "so Undo does nothing now");
    });
}

#[test]
fn a_disclosure_left_open_is_remembered_by_name_and_shown_open() {
    with_ctx(Locale::En, true, |ctx| {
        handle_settings_event(
            SettingsEvent::Disclosure(Disclosure::RecentFiles, true),
            ctx,
        );
        assert_eq!(view(ctx).open, vec![Disclosure::RecentFiles]);
        assert_eq!(
            ctx.settings.peek().settings().open_disclosures,
            vec!["recent_files"]
        );
        handle_settings_event(
            SettingsEvent::Disclosure(Disclosure::RecentFiles, false),
            ctx,
        );
        assert!(view(ctx).open.is_empty());
    });
}

/// §16 item 2: the dialog shows the language on the screen, never what another window wrote to the file.
#[test]
fn the_dialog_shows_the_language_on_the_screen_and_not_another_windows_choice_in_the_file() {
    with_ctx(Locale::Ja, true, |ctx| {
        assert_eq!(
            view(ctx).language,
            LanguageChoice::Chosen(Locale::Ja),
            "this window's"
        );
        // Another window chose English, and its write is what the file holds now.
        change_settings(ctx, SettingChange::Language("en".into()));
        assert_eq!(*ctx.locale.peek(), Locale::Ja, "the screen did not move");
        assert_eq!(
            view(ctx).language,
            LanguageChoice::Chosen(Locale::Ja),
            "the dialog says what the screen is"
        );
        // This window's own choice is what it shows after.
        handle_settings_event(SettingsEvent::Language(LanguageChoice::Computer), ctx);
        assert_eq!(view(ctx).language, LanguageChoice::Computer);
        handle_settings_event(
            SettingsEvent::Language(LanguageChoice::Chosen(Locale::En)),
            ctx,
        );
        assert_eq!(view(ctx).language, LanguageChoice::Chosen(Locale::En));
    });
}

/// Reset lists the language on the screen by the same rule, and Undo puts that one back.
#[test]
fn a_reset_lists_and_undo_restores_the_language_on_the_screen_not_the_one_in_the_file() {
    with_ctx(Locale::Ja, true, |ctx| {
        change_settings(ctx, SettingChange::Language("en".into()));
        handle_settings_event(SettingsEvent::Reset, ctx);
        assert_eq!(view(ctx).language, LanguageChoice::Computer);
        assert!(
            matches!(
                ctx.settings_undo.peek().as_ref(),
                Some(SettingsUndo::Reset { language: Some(tag), .. }) if tag == "ja"
            ),
            "the reset lists the window's language: {:?}",
            ctx.settings_undo.peek()
        );
        handle_settings_event(SettingsEvent::Undo, ctx);
        assert_eq!(view(ctx).language, LanguageChoice::Chosen(Locale::Ja));
        assert_eq!(*ctx.locale.peek(), Locale::Ja);
    });
}
