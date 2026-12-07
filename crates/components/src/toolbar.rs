//! Application toolbar: file actions, navigation controls, dirty marker (RFC-010 shell, RFC-014 keyboard contract).

use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::{Locale, t};

use crate::draft_sync;
use crate::history_keys::{HistoryKey, act_on_history, history_key_of, surface_keydown};

#[component]
pub fn Toolbar(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    draft: Signal<String>,
    status: Signal<String>,
    on_open: EventHandler<()>,
    on_save: EventHandler<()>,
    on_save_as: EventHandler<()>,
    search_available: bool,
    on_search: EventHandler<()>,
    // The user chose a language: the shell remembers it (RFC-083 §10.7). Unset, nothing is.
    #[props(default)] on_language: EventHandler<Locale>,
) -> Element {
    let lang = *locale.read();
    let dirty = draft_sync::is_unsaved(&session, &draft);
    // Typing not yet applied is a step Undo can take back, and ends the redo history
    // (0.18.0 E.1): the buttons say so.
    let pending = draft_sync::is_pending(&session, &draft);
    let can_undo = session.read().can_undo() || pending;
    let can_redo = session.read().can_redo() && !pending;
    let can_back = session.read().can_go_back();
    let can_forward = session.read().can_go_forward();
    let mut settings_open = use_signal(|| false);
    let settings_expanded = *settings_open.read();
    let search_title = if search_available {
        t(lang, "search.title")
    } else {
        t(lang, "search.unavailable")
    };

    let undo = move |_| act_on_history(HistoryKey::Undo, session, draft, status);
    let redo = move |_| act_on_history(HistoryKey::Redo, session, draft, status);
    let back = move |_| {
        if !draft_sync::commit_or_block(&mut session, &mut draft, &mut status) {
            return;
        }
        let before = draft_sync::Before::moving(&session);
        session.write().back();
        draft_sync::sync(&session, &mut draft, status, before);
    };
    let forward = move |_| {
        if !draft_sync::commit_or_block(&mut session, &mut draft, &mut status) {
            return;
        }
        let before = draft_sync::Before::moving(&session);
        session.write().forward();
        draft_sync::sync(&session, &mut draft, status, before);
    };

    rsx! {
        header { class: "toolbar", role: "toolbar", "aria-label": t(lang, "aria.toolbar"),
            // One of the document's surfaces: Ctrl+Z and Ctrl+Y act from its buttons.
            onkeydown: move |event| surface_keydown(&event, session, draft, status),
            if settings_expanded {
                div {
                    class: "toolbar-menu-backdrop",
                    onclick: move |_| settings_open.set(false),
                }
            }
            button { onclick: move |_| on_open.call(()), {t(lang, "menu.file.open")} }
            button { onclick: move |_| on_save.call(()), {t(lang, "menu.file.save")} }
            button { onclick: move |_| on_save_as.call(()), {t(lang, "menu.file.save_as")} }
            div { class: "toolbar-sep" }
            button { disabled: !can_undo, onclick: undo, {t(lang, "toolbar.undo")} }
            button { disabled: !can_redo, onclick: redo, {t(lang, "toolbar.redo")} }
            div { class: "toolbar-sep" }
            button { disabled: !can_back, onclick: back, {t(lang, "nav.back")} }
            button { disabled: !can_forward, onclick: forward, {t(lang, "nav.forward")} }
            div { class: "spacer" }
            if dirty {
                span { class: "dirty-indicator", "aria-label": t(lang, "status.unsaved"), "●" }
            }
            div {
                class: "toolbar-actions",
                onclick: move |event| event.stop_propagation(),
                button {
                    class: "toolbar-icon-btn",
                    disabled: !search_available,
                    title: "{search_title}",
                    "aria-label": "{search_title}",
                    onclick: move |_| {
                        if search_available {
                            settings_open.set(false);
                            on_search.call(());
                        }
                    },
                    "\u{2315}"
                }
                div {
                    class: "toolbar-settings",
                    button {
                        class: "toolbar-icon-btn",
                        id: "toolbar-settings-btn",
                        // Esc closes the popover and focus returns here, even
                        // where a click does not focus a button (§12.2 step 2).
                        "data-focus-return": "toolbar-settings-btn",
                        title: t(lang, "menu.settings"),
                        "aria-label": t(lang, "menu.settings"),
                        "aria-expanded": "{settings_expanded}",
                        onclick: move |_| {
                            let open = *settings_open.read();
                            settings_open.set(!open);
                        },
                        "\u{2699}"
                    }
                    if settings_expanded {
                        SettingsPopover { locale, on_language, on_close: move |()| settings_open.set(false) }
                    }
                }
            }
        }
    }
}

/// The settings popover: language choice. Drawn over the toolbar and the page,
/// so it is a contained focus scope (RFC-059 §12.3a); Esc closes it.
///
/// Not a menu: it holds a label and a `select`, so it is a labelled group, not
/// `role="menu"`, and the button that opens it does not say `aria-haspopup`.
#[component]
pub(crate) fn SettingsPopover(
    locale: Signal<Locale>,
    on_close: EventHandler<()>,
    #[props(default)] on_language: EventHandler<Locale>,
) -> Element {
    let lang = *locale.read();
    rsx! {
        div {
            class: "toolbar-settings-menu",
            "data-focus-scope": "contain",
            role: "group",
            "aria-label": t(lang, "menu.settings"),
            onclick: move |event| event.stop_propagation(),
            onkeydown: move |event| {
                if event.data().key() == Key::Escape {
                    event.stop_propagation();
                    event.prevent_default();
                    on_close.call(());
                } else if history_key_of(&event.data()).is_some() {
                    // Drawn over the page, like a dialog: although it is the toolbar's, no
                    // undo of the document happens behind it.
                    event.stop_propagation();
                    event.prevent_default();
                }
            },
            label { class: "toolbar-settings-label", {t(lang, "menu.language")} }
            select {
                class: "toolbar-locale",
                "aria-label": t(lang, "menu.language"),
                onchange: move |event| {
                    if let Some(picked) = Locale::from_tag(&event.value()) {
                        locale.set(picked);
                        on_language.call(picked);
                    }
                },
                for entry in Locale::ALL {
                    option {
                        value: entry.tag(),
                        selected: *entry == lang,
                        {entry.native_name()}
                    }
                }
            }
        }
    }
}
