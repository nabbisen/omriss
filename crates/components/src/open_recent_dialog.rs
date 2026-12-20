//! The "Open recent" list (RFC-083 §15 item 6; 0.19.0 item 9, PR 3).
//!
//! Where the recent files are reachable while a document is open: the Welcome screen shows them only
//! before one is. One list, the files newest first, each with its name and the folder it is in, written
//! out. It opens a file through the ordinary Open (the shell asks about unsaved changes first), so the
//! dialog only says which file was chosen.
//!
//! When there is nothing to show it says so in words and **stays** (RFC-080 §5.4 rule 11): "No recent
//! files.", or, when the user turned remembering off, that recent files are not remembered and where to turn
//! it on, with a button that goes there.

use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};

/// Why there is no list, or the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecentList {
    /// Remembering is off: nothing is kept, so nothing is shown (§15 item 2).
    NotRemembered,
    /// Remembering is on and there is nothing in the list.
    Empty,
    /// The files, newest first.
    Files(Vec<String>),
}

impl RecentList {
    /// What to show for the files the settings hold: `files` are the ones that exist, newest first.
    pub fn of(remembering: bool, files: Vec<String>) -> Self {
        if !remembering {
            RecentList::NotRemembered
        } else if files.is_empty() {
            RecentList::Empty
        } else {
            RecentList::Files(files)
        }
    }
}

/// What the user chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenRecentEvent {
    /// Open this file.
    Open(String),
    /// Go to Settings (from the words that say remembering is off).
    Settings,
}

/// The name of a file and the folder it is in, as the list shows them.
pub fn name_and_folder(path: &str) -> (String, String) {
    let p = std::path::Path::new(path);
    let name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
        .to_string();
    // The folder of a portal's path (Flatpak) is machine-made and means nothing: the name stands alone (RFC-074 §8.2).
    let folder = if omriss_ui::is_portal_path(path) {
        String::new()
    } else {
        p.parent()
            .and_then(|d| d.to_str())
            .unwrap_or("")
            .to_string()
    };
    (name, folder)
}

#[component]
pub fn OpenRecentDialog(
    locale: Signal<Locale>,
    list: RecentList,
    on_event: EventHandler<OpenRecentEvent>,
    on_close: EventHandler<()>,
) -> Element {
    let lang = *locale.read();
    rsx! {
        div {
            class: "modal-overlay",
            "data-focus-scope": "contain",
            role: "dialog",
            "aria-modal": "true",
            "aria-labelledby": "open-recent-title",
            tabindex: "-1",
            onkeydown: move |event| {
                // While an input method composes, Esc is its key (RFC-081 §9.3).
                if crate::input_method_has_the_key(&event.data()) {
                    return;
                }
                // Drawn over the page, like any dialog: the document's own undo is not behind it.
                if crate::history_keys::history_key_of(&event.data()).is_some() {
                    event.stop_propagation();
                    event.prevent_default();
                } else if event.data().key() == Key::Escape {
                    event.stop_propagation();
                    event.prevent_default();
                    on_close.call(());
                }
            },
            div { class: "modal open-recent-modal",
                h2 { id: "open-recent-title", {t(lang, "dialog.open_recent.title")} }
                match list {
                    RecentList::Files(files) => rsx! {
                        div { class: "recent-files", role: "list", "aria-label": t(lang, "dialog.open_recent.list"),
                            for (at, path) in files.iter().enumerate() {
                                {
                                    let chosen = path.clone();
                                    let (name, folder) = name_and_folder(path);
                                    rsx! {
                                        div { role: "listitem", key: "{path}",
                                            button {
                                                class: "recent-item",
                                                // The newest has the focus: Enter opens it.
                                                autofocus: at == 0,
                                                onclick: move |_| on_event.call(OpenRecentEvent::Open(chosen.clone())),
                                                // The user's own text (RFC-079 §8).
                                                span { class: "recent-name", lang: "", "{name}" }
                                                span { class: "recent-dir hint-text", lang: "", "{folder}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                    RecentList::Empty => rsx! {
                        p { class: "hint-text open-recent-none", {t(lang, "dialog.open_recent.empty")} }
                    },
                    RecentList::NotRemembered => rsx! {
                        p { class: "hint-text open-recent-none", {t(lang, "dialog.open_recent.off")} }
                        div { class: "modal-actions",
                            button {
                                autofocus: true,
                                onclick: move |_| on_event.call(OpenRecentEvent::Settings),
                                {t(lang, "dialog.open_recent.settings")}
                            }
                        }
                    },
                }
                div { class: "modal-actions",
                    button { onclick: move |_| on_close.call(()), {t(lang, "dialog.close")} }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
