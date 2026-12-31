//! Root Dioxus component — signal wiring and render tree.
//!
//! Action logic lives in [`actions`]. Keyboard/palette dispatch lives in
//! [`dispatch`]. Modal enum and signal helpers live in [`app_ctx`].

use dioxus::prelude::*;
use omriss_ui::i18n::Locale;
use omriss_ui::{Command, EditorSession, EmptyMap, Situation, ViewMode};

use crate::file::failure::OpenFailure;
use crate::file::file_dialog;
use crate::input::keyboard;
use crate::shell::actions::{
    handle_confirm_delete, handle_ext_modified_choice, handle_load, handle_section_title_choice,
    handle_unsaved_choice,
};
use crate::shell::app_ctx::{AppCtx, MapPanel, Modal, dismiss_notice};
use crate::shell::dispatch::{command_for_key, dispatch};
use crate::shell::open_error::OpenErrorDialog;
use crate::shell::open_recent::{close_recent, handle_open_recent_event, recent_list};
use crate::shell::settings_dialog::{close_settings, handle_settings_event, settings_view};
use crate::shell::settings_notice::{StartupNotices, settings_notice_pieces};
use crate::shell::speak;
use crate::storage::settings::SettingsStore;
use omriss_components::draft_sync;
use omriss_components::{
    CommandPalette, ConfirmDeleteChoice, ConfirmDeleteDialog, DocumentLanguage, DocumentMapPane,
    DocumentSurfaces, DocumentTitle, ExtModifiedChoice, ExtModifiedDialog, FocusedContentPane,
    MessageProvider, MessageRegion, NoticeLine, OpenRecentDialog, OverviewPane, RawSourceView,
    RootKeysEndHere, SearchPanel, SectionTitleAction, SectionTitleChoice, SectionTitleDialog,
    SettingsDialog, Spoken, StatusBar, StructureDialog, StructureRequest, Toolbar, UnreadablePane,
    UnsavedChoice, UnsavedDialog, WelcomeScreen, is_history_key, use_field_script,
    use_focus_script, use_structure_requests,
};

const STYLE: &str = include_str!("../../assets/style.css");

#[component]
pub fn App() -> Element {
    let initial_locale = try_consume_context::<Locale>().unwrap_or_default();
    let initial_store = try_consume_context::<SettingsStore>().unwrap_or_default();
    let initial_notices = try_consume_context::<StartupNotices>()
        .unwrap_or_default()
        .0;
    let startup_arg =
        try_consume_context::<crate::cli::StartupArg>().unwrap_or(crate::cli::StartupArg::None);

    // RFC-059 §12: the one script that owns focus (scopes, containment).
    use_focus_script();
    use_field_script();
    // RFC-088: the page reports every input in a draft text area, in order with the event.
    omriss_components::input_ledger::use_input_ledger();

    // ── signals ───────────────────────────────────────────────────────────────

    let session: Signal<EditorSession> = use_signal(EditorSession::new_empty);
    let locale = use_signal(move || initial_locale);
    let language_at_start = initial_store
        .settings()
        .language
        .as_deref()
        .and_then(Locale::from_tag)
        .map_or(
            omriss_components::LanguageChoice::Computer,
            omriss_components::LanguageChoice::Chosen,
        );
    let language_choice = use_signal(move || language_at_start);
    let draft = use_signal(String::new);
    let status = use_signal(|| "status.ready".to_string());
    let selected_card = use_signal(|| 0usize);
    // RFC-087: whether the Document Map is shown, as it was left last time.
    let map_was_visible = initial_store.settings().document_map_visible;
    let map_visible = use_signal(move || map_was_visible);
    // RFC-080 §15.1 item 3: narrower than 44.25 rem the Map is a panel, closed until asked for, and never remembered. The page says
    // whether the window is narrow (the layout check, whose page runs no script, says it through `NarrowAtStart`).
    // The first frame is the rule's answer for the size the window is asked for and the text size (§15.8 item 3), not "wide until the page
    // says"; the page's first answer corrects it if the shell could not see something (Windows' own text size).
    let narrow_at_start = match try_use_context::<omriss_components::NarrowAtStart>() {
        Some(start) => start.0,
        None => crate::shell::window_state::narrow_at_start(
            initial_store.settings(),
            crate::shell::window_state::monitor_now(),
        ),
    };
    let narrow = use_signal(move || narrow_at_start);
    let map_panel = use_signal(MapPanel::default);
    let strip_take = use_signal(|| 0u32);
    // What is on the screen, for the parts that only read it.
    let map_shown = use_memo(move || {
        if *narrow.read() {
            map_panel.read().is_open()
        } else {
            *map_visible.read()
        }
    });
    // RFC-083 §15 item 2: read at start, and changed only by the dialog (like the map): a file read later
    // does not move the screen (§13.2).
    let wrap_at_start = initial_store.settings().line_wrap;
    let wrap = use_signal(move || wrap_at_start);
    let text_size_at_start = initial_store.settings().text_size;
    let text_size = use_signal(move || text_size_at_start);
    let colors_at_start = initial_store.settings().colors;
    let colors = use_signal(move || colors_at_start);
    let font_at_start = initial_store.settings().writing_font;
    let writing_font = use_signal(move || font_at_start);
    let spacing_at_start = initial_store.settings().line_spacing;
    let line_spacing = use_signal(move || spacing_at_start);
    // Until the page says otherwise: today's default look.
    let system_palette = use_signal(|| omriss_ui::Palette::Dark);
    // RFC-087 §8.5: set by the map's strip, read by the map.
    let map_focus_claim = use_signal(|| false);
    let modal: Signal<Modal> = use_signal(Modal::default);
    let recent_at_start = initial_store.settings().valid_recent_files();
    let recent_files = use_signal(move || recent_at_start);
    // RFC-083 §10: the one copy of the settings, and what the user has not yet dismissed.
    let settings = use_signal(move || initial_store);
    let notices = use_signal(move || initial_notices);
    // The notices as lines of the region: their words in the language they are read in.
    let notice_lines = use_memo(move || {
        notices
            .read()
            .iter()
            .map(|n| NoticeLine {
                key: n.key(),
                text: settings_notice_pieces(*locale.read(), n),
            })
            .collect::<Vec<_>>()
    });
    let search_open = use_signal(|| false);
    let search_epoch = use_signal(|| 0u32);
    // Kept while the panel is closed (RFC-080 §5.4 rule 9).
    let search_query = use_signal(String::new);
    let palette_open = use_signal(|| false);
    // The part of the window focus was last in; each part notes itself, Quick Actions reads it as it opens (RFC-081 §13
    // item 4).
    let focus_part = use_signal(|| None::<omriss_ui::Part>);
    use_context_provider(|| omriss_components::PartFocusLog(focus_part));
    // Without a network (a Flatpak that shares none) the preview cannot load a remote image and does not offer to
    // (RFC-074 §8.3). Read once: the permissions of a running sandbox do not change.
    use_hook(|| provide_sandbox_context(crate::sandbox::has_no_network()));
    // What Quick Actions opens at: its list, "Keys here", or every key (RFC-081 §3.3, §12.1).
    let palette_start = use_signal(omriss_components::PaletteStart::default);
    let area_request = use_signal(omriss_components::AreaRequest::default);
    let preview_open = use_signal(|| false);
    let structure_request: Signal<Option<StructureRequest>> = use_signal(|| None);

    let ctx = AppCtx {
        session,
        draft,
        status,
        selected_card,
        modal,
        recent_files,
        locale,
        language_choice,
        map_visible,
        narrow,
        map_panel,
        strip_take,
        search_open,
        search_epoch,
        palette_open,
        palette_start,
        area_request,
        preview_open,
        settings,
        notices,
        wrap,
        text_size,
        colors,
        writing_font,
        line_spacing,
        system_palette,
        settings_undo: use_signal(|| None),
        saving: use_signal(Default::default),
    };

    // A panel is for the window it was opened in: when the window becomes narrow or stops being so, the Map is where its state says (a
    // narrow window starts with it closed, whatever was saved; a wide one shows the saved choice again).
    use_panel_for_this_window(narrow, map_panel);

    // RFC-083 §15 item 7: the window's size and maximized state are kept, and held to the monitor.
    let (window_started, window_maximized) =
        crate::shell::window_state::start_window(ctx.settings.peek().settings());
    crate::shell::window_state::use_window_state(ctx, window_started, window_maximized);
    let window_active = speak::use_window_active();

    // ── callbacks — thin wrappers around free functions ───────────────────────

    let do_load = use_callback(move |outcome| handle_load(outcome, ctx));

    // RFC-063: open the file named on the command line, if any, through the
    // identical `open_markdown_path` -> `handle_load` route the Recent
    // Files entry already takes.
    //
    // RFC063-IMPL-001 (Minor, `.git-exclude/reviewed/009-rfc-063-command-line-file-argument-implementation-review.md`):
    // "runs exactly once" used to be emergent from the closure reading no
    // signal, not structural -- a future edit adding any signal read,
    // directly or through a helper, would have silently turned a one-time
    // startup load into a repeated one, discarding unsaved edits on
    // regression. `startup_load_done` makes the once-ness structural
    // instead: the guard is checked *before* the match, so no matter what
    // the match arms come to read later, they still execute at most once.
    // (This self-triggers one extra, harmless re-run -- the `set(true)`
    // is itself a read `use_effect` subscribes to -- which the guard exits
    // from immediately.)
    let mut startup_load_done = use_signal(|| false);
    use_effect(move || {
        if *startup_load_done.read() {
            return;
        }
        startup_load_done.set(true);
        match &startup_arg {
            crate::cli::StartupArg::None => {}
            crate::cli::StartupArg::Path(path) => {
                do_load.call(file_dialog::open_markdown_path(path));
            }
            crate::cli::StartupArg::RejectedOption(_) => {
                let mut modal = modal;
                modal.set(Modal::OpenError {
                    failure: OpenFailure::CommandLineOption,
                });
            }
        }
    });

    let on_unsaved_choice =
        use_callback(move |choice: UnsavedChoice| handle_unsaved_choice(choice, ctx));
    let on_ext_modified_choice =
        use_callback(move |choice: ExtModifiedChoice| handle_ext_modified_choice(choice, ctx));
    let on_confirm_delete_choice =
        use_callback(move |choice: ConfirmDeleteChoice| handle_confirm_delete(choice, ctx));
    let on_section_title_choice = use_callback(
        move |(action, choice): (SectionTitleAction, SectionTitleChoice)| {
            handle_section_title_choice(action, choice, ctx)
        },
    );

    let on_keydown = use_callback(move |event: Event<KeyboardData>| {
        // Undo and redo are the application's: the engine's own never runs (0.18.0 D.1).
        if is_history_key(&event.data()) {
            event.prevent_default();
        }
        // While an input method composes, every key is its own (RFC-081 §8.7): Esc cancels the
        // conversion rather than closing a dialog, and no shortcut fires.
        if omriss_components::input_method_has_the_key(&event.data()) {
            return;
        }
        let active_modal = modal.read().clone();
        if !matches!(active_modal, Modal::None) {
            if matches!(event.key(), Key::Escape) {
                event.stop_propagation();
                event.prevent_default();
                match active_modal {
                    Modal::UnsavedBeforeOpen
                    | Modal::UnsavedBeforeNew
                    | Modal::UnsavedBeforeOpenRecent { .. } => {
                        on_unsaved_choice.call(UnsavedChoice::Cancel);
                    }
                    Modal::ExternalModified => {
                        on_ext_modified_choice.call(ExtModifiedChoice::Cancel);
                    }
                    Modal::ConfirmDelete { .. } => {
                        on_confirm_delete_choice.call(ConfirmDeleteChoice::Cancel);
                    }
                    Modal::SectionTitle { action, .. } => {
                        on_section_title_choice.call((action, SectionTitleChoice::Cancel));
                    }
                    Modal::OpenError { .. } => {
                        let mut modal = modal;
                        modal.set(Modal::None);
                    }
                    Modal::Settings => close_settings(ctx),
                    Modal::OpenRecent => close_recent(ctx),
                    Modal::None => {}
                }
            }
            return;
        }

        if *palette_open.read() {
            if keyboard::interpret(&event.data()) == Some(Command::QuickActions) {
                event.stop_propagation();
                event.prevent_default();
                let mut po = palette_open;
                po.set(false);
                return;
            }
            if matches!(event.key(), Key::Escape) {
                event.stop_propagation();
                event.prevent_default();
                let mut po = palette_open;
                po.set(false);
                return;
            }
            // F1 inside Quick Actions shows the keys that work where the user is.
            if keyboard::interpret(&event.data()) == Some(Command::Help) {
                event.stop_propagation();
                event.prevent_default();
                dispatch(Command::Help, ctx);
            }
            return;
        }

        let Some(cmd) = keyboard::interpret(&event.data()) else {
            return;
        };
        // The browser's own meaning of these keys (help, a page zoom the interface does not have) is not wanted.
        if omriss_ui::is_taken_from_the_page(cmd) {
            event.prevent_default();
        }
        let cmd = command_for_key(cmd, *search_open.read(), session.read().is_raw());
        dispatch(cmd, ctx);
    });

    // Quick Actions, the toolbar and the keys all end in the one dispatcher (RFC-081 §8.2).
    let run = use_callback(move |command: Command| dispatch(command, ctx));

    // ── Document Map structure requests (RFC-069 §2.5) ────────────────────────
    // The Document Map posts a typed `StructureRequest`; it is resolved to a
    // dialog in an effect, never during render, and `status` stays display-only.
    let on_structure_dialog = use_callback(move |dialog: StructureDialog| {
        let mut modal = modal;
        match dialog {
            StructureDialog::ConfirmDelete { title, child_count } => {
                modal.set(Modal::ConfirmDelete { title, child_count });
            }
            StructureDialog::SectionTitle {
                action,
                initial_title,
            } => {
                modal.set(Modal::SectionTitle {
                    action,
                    initial_title,
                });
            }
        }
    });
    use_structure_requests(session, structure_request, status, on_structure_dialog);
    // The layout check brings the app to a view by real commands (RFC-079 §3.3).
    #[cfg(test)]
    crate::tests::layout_check::use_steps(ctx);

    let is_welcome = !session.read().document_open();
    let is_raw = session.read().is_raw();
    // A structure that cannot be shown, for either reason: not readable, or too large (RFC-068 §11).
    let unreadable = matches!(
        session.read().empty_map(),
        Some(EmptyMap::Unreadable | EmptyMap::TooLarge)
    );
    let mode = session.read().view_mode();
    // RFC-083 §15 item 2: long lines wrap, or stay on one line and scroll sideways, as the setting says.
    let wrap = *wrap.read();

    // ── render tree ───────────────────────────────────────────────────────────

    rsx! {
        DocumentTitle { session }
        DocumentLanguage { locale }
        omriss_components::DocumentTextSize { size: text_size }
        omriss_components::DocumentNarrow { narrow }
        omriss_components::DocumentColors { colors, system: system_palette }
        omriss_components::DocumentWriting { font: writing_font, spacing: line_spacing }
        omriss_components::input_ledger::InputReportSink { draft, status }
        style { {STYLE} }
        div {
            class: if wrap { "app" } else { "app no-wrap" },
            tabindex: 0,
            // The focus script sends the keyboard where this says, once for each new request.
            "data-focus-go": area_request.read().attribute(),
            onkeydown: move |event| on_keydown.call(event),

            // Everything under the root goes in here: the overview's Enter and arrow keys
            // (RFC-087 §9.4), and undo and redo (0.18.0 D.1), reach the handler above
            // only when the root itself has focus.
            RootKeysEndHere {
                Toolbar {
                    session, locale, text_size, draft, status,
                    on_open: move |()| run.call(Command::Open),
                    on_save: move |()| run.call(Command::Save),
                    on_save_as: move |()| run.call(Command::SaveAs),
                    search_available: !is_welcome,
                    on_search: move |()| run.call(Command::Search),
                    on_settings: move |()| run.call(Command::Settings),
                    on_open_recent: move |()| run.call(Command::OpenRecent),
                    on_quick_actions: move |()| run.call(Command::QuickActions),
                }
                // RFC-080 §15.1 item 4: every message that waits stands beside the work, in the Writing Area's column.
                // RFC-083 §10.6: a settings notice is told once, in words, until dismissed.
                MessageProvider {
                    session, locale, status,
                    notices: notice_lines,
                    // By the notice itself, never by its row (RFC-083 §11.4): one added or removed
                    // between the click and now cannot make it dismiss another.
                    on_dismiss_notice: move |key: String| {
                        let mut notices = notices;
                        dismiss_notice(&mut notices.write(), &key);
                    },
                    on_save_as: move |()| run.call(Command::SaveAs),
                    // RFC-080 §15.11: on Linux the engine says nothing of a live region, so the window says each message once, when it arrives.
                    on_said: move |spoken: Spoken| speak::say(&spoken),
                    // RFC-080 §15.12: it is told when the window can be heard in.
                    active: window_active,
                    if is_welcome {
                        MessageRegion {}
                        WelcomeScreen {
                            locale,
                            recent_files,
                            on_open: move |()| run.call(Command::Open),
                            on_new: move |()| run.call(Command::New),
                            on_open_recent: move |path: String| {
                                do_load.call(file_dialog::open_markdown_path(std::path::Path::new(&path)));
                            },
                        }
                    } else {
                        // RFC-087: hidden, the map renders nothing and the Writing Area takes the
                        // width, up to a readable column (`.map-hidden` in the style sheet).
                        DocumentSurfaces {
                            class: body_class(*narrow.read(), *map_panel.read(), *map_visible.read()),
                            session, draft, status,
                            // RFC-049: Document Map is the single structure-organization surface.
                            DocumentMapPane {
                                session, locale, draft, status,
                                request: structure_request,
                                visible: *map_shown.read(),
                                narrow: *narrow.read(),
                                strip_take: *strip_take.read(),
                                on_open_from_strip: move |()| {
                                    let mut panel = map_panel;
                                    panel.set(MapPanel::OpenFromStrip);
                                },
                                on_close_panel: move |why| crate::shell::dispatch::close_map_panel(ctx, why),
                                on_toggle: move |()| run.call(Command::ToggleDocumentMap),
                                focus_claim: map_focus_claim,
                            }
                            if is_raw {
                                RawSourceView {
                                    session,
                                    locale,
                                    draft,
                                    status,
                                    map_visible: map_shown,
                                }
                            } else if unreadable {
                                // A file whose structure cannot be shown has no card and no view
                                // to open: the map's sentence, and the way to the text (RFC-085 §7).
                                UnreadablePane { session, locale, draft, status }
                            } else {
                                match mode {
                                    ViewMode::Outline | ViewMode::RawSource => rsx! {
                                        OverviewPane { session, locale, draft, status, selected_card }
                                    },
                                    // RFC-050: FocusedContentPane has no structure controls.
                                    ViewMode::Focus(_) => rsx! {
                                        FocusedContentPane { session, locale, draft, status, preview_open }
                                    },
                                }
                            }
                        }
                    }
                }

                StatusBar { session, locale, status, draft }

                if *search_open.read() {
                    SearchPanel {
                        key: "{search_epoch}",
                        session, locale,
                        query: search_query,
                        on_close: move |()| { let mut so = search_open; so.set(false); },
                        on_navigate: move |id| {
                            let mut session = session;
                            let mut draft = draft;
                            let mut status = status;
                            draft_sync::open_node(&mut session, &mut draft, &mut status, id);
                        },
                    }
                }

                if *palette_open.read() {
                    CommandPalette {
                        // A new start is a new list: opened at the keys, closed, and opened at the actions.
                        key: "{*palette_start.read():?}",
                        locale,
                        map_visible: *map_shown.read(),
                        situation: Situation::of(
                            &session.read(),
                            draft_sync::is_pending(&session, &draft),
                        )
                        .with_text_size(*text_size.read()),
                        search_open: *search_open.read(),
                        part: *focus_part.peek(),
                        start: *palette_start.read(),
                        on_close: move |()| { let mut po = palette_open; po.set(false); },
                        on_execute: move |command| run.call(command),
                    }
                }

                match *modal.read() {
                    Modal::None => rsx! {},
                    Modal::UnsavedBeforeOpen
                    | Modal::UnsavedBeforeNew
                    | Modal::UnsavedBeforeOpenRecent { .. } => rsx! {
                        UnsavedDialog {
                            locale,
                            on_choice: move |choice| on_unsaved_choice.call(choice),
                        }
                    },
                    Modal::ExternalModified => rsx! {
                        ExtModifiedDialog {
                            locale,
                            on_choice: move |choice| on_ext_modified_choice.call(choice),
                        }
                    },
                    Modal::ConfirmDelete { ref title, child_count } => rsx! {
                        ConfirmDeleteDialog {
                            locale,
                            section_title: title.clone(),
                            child_count,
                            on_choice: move |c| on_confirm_delete_choice.call(c),
                        }
                    },
                    Modal::SectionTitle { action, ref initial_title } => rsx! {
                        SectionTitleDialog {
                            locale,
                            action,
                            initial_title: initial_title.clone(),
                            on_choice: move |c| on_section_title_choice.call((action, c)),
                        }
                    },
                    Modal::Settings => rsx! {
                        SettingsDialog {
                            locale,
                            view: settings_view(ctx),
                            on_event: move |event| handle_settings_event(event, ctx),
                            on_close: move |()| close_settings(ctx),
                        }
                    },
                    Modal::OpenRecent => rsx! {
                        OpenRecentDialog {
                            locale,
                            list: recent_list(ctx),
                            on_event: move |event| handle_open_recent_event(event, ctx),
                            on_close: move |()| close_recent(ctx),
                        }
                    },
                    Modal::OpenError { ref failure } => rsx! {
                        OpenErrorDialog {
                            locale,
                            failure: failure.clone(),
                            on_dismiss: move |()| { let mut m = modal; m.set(Modal::None); },
                        }
                    },
                }
            }
        }
    }
}

/// What the sandbox the program runs in says to the components (RFC-074 §8.3): with no network they know it.
fn provide_sandbox_context(no_network: bool) {
    if no_network {
        provide_context(omriss_components::NoNetwork);
    }
}

/// A panel is for the window it was opened in: when the window becomes narrow or stops being so, an open panel is closed. (The effect runs
/// once at the start too, when there is nothing to close.)
fn use_panel_for_this_window(narrow: Signal<bool>, map_panel: Signal<MapPanel>) {
    use_effect(move || {
        let _ = *narrow.read();
        let mut panel = map_panel;
        if panel.peek().is_open() {
            panel.set(MapPanel::Closed);
        }
    });
}

/// The body's classes. In a narrow window the strip is where the Map was, whether the panel is open or not, so the Writing Area has the
/// same place and the same column either way (a panel never squeezes it, §15.1 item 3): `map-hidden` and `narrow` stay, and `map-panel`
/// says that the panel is over it.
fn body_class(narrow: bool, panel: MapPanel, visible: bool) -> &'static str {
    match (narrow, panel.is_open(), visible) {
        (true, false, _) => "body map-hidden narrow",
        (true, true, _) => "body map-hidden narrow map-panel",
        (false, _, true) => "body",
        (false, _, false) => "body map-hidden",
    }
}

#[cfg(test)]
mod sandbox_context_tests {
    use super::provide_sandbox_context;
    use dioxus::prelude::*;

    fn knows(no_network: bool) -> bool {
        thread_local! { static SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
        fn child() -> Element {
            SEEN.set(try_use_context::<omriss_components::NoNetwork>().is_some());
            rsx! {}
        }
        thread_local! { static ASKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
        ASKED.set(no_network);
        fn host() -> Element {
            provide_sandbox_context(ASKED.get());
            rsx! { Child {} }
        }
        #[component]
        fn Child() -> Element {
            child()
        }
        let mut dom = VirtualDom::new(host);
        dom.rebuild_in_place();
        SEEN.get()
    }

    #[test]
    fn the_components_are_told_there_is_no_network_when_there_is_none_and_never_otherwise() {
        assert!(knows(true));
        assert!(!knows(false));
    }
}

#[cfg(test)]
mod language_tests;
#[cfg(test)]
mod map_panel_tests;
