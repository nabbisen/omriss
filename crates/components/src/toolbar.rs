//! Application toolbar: file actions, navigation controls, dirty marker (RFC-010 shell, RFC-014 keyboard contract).

use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{EditorSession, document_map_title_key};

use crate::draft_sync;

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
    /// Whether the Document Map is shown (RFC-087).
    map_visible: bool,
    /// False where there is no map to hide or show: no document is open.
    map_toggle_available: bool,
    on_toggle_map: EventHandler<()>,
) -> Element {
    let lang = *locale.read();
    let dirty = draft_sync::is_unsaved(&session, &draft);
    let can_undo = session.read().can_undo();
    let can_redo = session.read().can_redo();
    let can_back = session.read().can_go_back();
    let can_forward = session.read().can_go_forward();
    let mut settings_open = use_signal(|| false);
    let settings_expanded = *settings_open.read();
    let search_title = if search_available {
        t(lang, "search.title")
    } else {
        t(lang, "search.unavailable")
    };

    // Undo/Redo intentionally *block* on a pending draft rather than
    // committing it first (unlike Back/Forward/Save below) — undoing
    // while there's an uncommitted edit is ambiguous, so the user resolves
    // it first.
    let undo = move |_| {
        if draft_sync::is_pending(&session, &draft) {
            status.set("status.unsaved".into());
            return;
        }
        if session.write().undo().is_ok() {
            draft_sync::sync(&session, &mut draft);
        }
    };
    let redo = move |_| {
        if draft_sync::is_pending(&session, &draft) {
            status.set("status.unsaved".into());
            return;
        }
        if session.write().redo().is_ok() {
            draft_sync::sync(&session, &mut draft);
        }
    };
    let back = move |_| {
        if !draft_sync::commit_or_block(&mut session, &mut draft, &mut status) {
            return;
        }
        session.write().back();
        draft_sync::sync(&session, &mut draft);
    };
    let forward = move |_| {
        if !draft_sync::commit_or_block(&mut session, &mut draft, &mut status) {
            return;
        }
        session.write().forward();
        draft_sync::sync(&session, &mut draft);
    };

    rsx! {
        header { class: "toolbar", role: "toolbar", "aria-label": t(lang, "aria.toolbar"),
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
                // The button says what it will do, in words, and is never hidden itself
                // (RFC-087 §2.2). Both labels share one grid cell and only the current
                // one is visible, so the button is as wide as the longer one and does
                // not move when the words change (RFC-080 §5.4 rule 11).
                button {
                    class: "toolbar-map-toggle",
                    disabled: !map_toggle_available,
                    "aria-label": t(lang, document_map_title_key(map_visible)),
                    onclick: move |_| {
                        settings_open.set(false);
                        on_toggle_map.call(());
                    },
                    span {
                        class: if map_visible { "label" } else { "label label-spare" },
                        "aria-hidden": "{!map_visible}",
                        {t(lang, document_map_title_key(true))}
                    }
                    span {
                        class: if map_visible { "label label-spare" } else { "label" },
                        "aria-hidden": "{map_visible}",
                        {t(lang, document_map_title_key(false))}
                    }
                }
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
                        SettingsPopover { locale, on_close: move |()| settings_open.set(false) }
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
pub(crate) fn SettingsPopover(locale: Signal<Locale>, on_close: EventHandler<()>) -> Element {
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
                }
            },
            label { class: "toolbar-settings-label", {t(lang, "menu.language")} }
            select {
                class: "toolbar-locale",
                "aria-label": t(lang, "menu.language"),
                onchange: move |event| {
                    if let Some(picked) = Locale::from_tag(&event.value()) {
                        locale.set(picked);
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
