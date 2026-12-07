//! Quick Actions overlay (RFC-022/RFC-048): filter and execute any registered
//! command by title. Keyboard help and the palette share one source of truth.

use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{
    Command, Platform, document_map_title_key, filter_commands, listed_commands, shortcut_label,
};

#[component]
pub fn CommandPalette(
    locale: Signal<Locale>,
    /// Whether the Document Map is shown: the map command says what it will do.
    map_visible: bool,
    on_close: EventHandler<()>,
    /// The command chosen: the shell's one dispatcher runs it, as it does for a key.
    on_execute: EventHandler<Command>,
) -> Element {
    let lang = *locale.read();
    let mut query = use_signal(String::new);
    let mut active_index = use_signal(|| 0usize);

    // A command's words. The Document Map toggle's depend on the state (RFC-087), and
    // the filter matches the words that are shown.
    let t_fn = |key: &'static str| {
        let key = if key == document_map_title_key(true) {
            document_map_title_key(map_visible)
        } else {
            key
        };
        t(lang, key).to_string()
    };
    let listed = listed_commands();
    let filtered = filter_commands(&listed, &query.read(), &t_fn);
    let active_index_value = (*active_index.read()).min(filtered.len().saturating_sub(1));

    rsx! {
        div {
            class: "palette-overlay",
            "data-focus-scope": "contain",
            role: "dialog",
            "aria-modal": "true",
            "aria-label": t(lang, "palette.title"),
            onkeydown: move |evt| {
                // While an input method composes, Enter confirms the conversion and Esc cancels
                // it: they are the input method's, not Quick Actions' (RFC-081 §8.7).
                if crate::input_method_has_the_key(&evt.data()) {
                    return;
                }
                match evt.key() {
                    Key::Escape => {
                        evt.stop_propagation();
                        evt.prevent_default();
                        on_close.call(());
                    }
                    Key::ArrowDown => {
                        evt.stop_propagation();
                        evt.prevent_default();
                        if !filtered.is_empty() {
                            let next = (active_index_value + 1) % filtered.len();
                            active_index.set(next);
                        }
                    }
                    Key::ArrowUp => {
                        evt.stop_propagation();
                        evt.prevent_default();
                        if !filtered.is_empty() {
                            let next = if active_index_value == 0 {
                                filtered.len() - 1
                            } else {
                                active_index_value - 1
                            };
                            active_index.set(next);
                        }
                    }
                    Key::Home => {
                        evt.stop_propagation();
                        evt.prevent_default();
                        active_index.set(0);
                    }
                    Key::End => {
                        evt.stop_propagation();
                        evt.prevent_default();
                        if !filtered.is_empty() {
                            active_index.set(filtered.len() - 1);
                        }
                    }
                    Key::Enter => {
                        evt.stop_propagation();
                        evt.prevent_default();
                        if let Some(cmd) = filtered.get(active_index_value) {
                            on_execute.call(cmd.command);
                            on_close.call(());
                        }
                    }
                    _ => {}
                }
            },
            div { class: "palette-inner",
                input {
                    class: "palette-input",
                    r#type: "search",
                    placeholder: t(lang, "palette.placeholder"),
                    autofocus: true,
                    // No text of its own: it is created empty, and only typing changes
                    // it (RFC-090 §3.1).
                    oninput: move |evt| {
                        query.set(evt.value());
                        active_index.set(0);
                    },
                }
                div { class: "palette-list", "aria-live": "polite",
                    if filtered.is_empty() {
                        p { class: "palette-empty hint-text",
                            {t(lang, "palette.no_results")}
                        }
                    } else {
                        for (idx, cmd) in filtered.iter().enumerate() {
                            {
                                let id = cmd.id;
                                let command = cmd.command;
                                let title = t_fn(cmd.title_key);
                                // Derived from the binding table: what is shown is what works.
                                let shortcut = shortcut_label(command, Platform::current())
                                    .unwrap_or_default();
                                let class = if idx == active_index_value {
                                    "palette-item palette-item--active"
                                } else {
                                    "palette-item"
                                };
                                rsx! {
                                    button {
                                        key: "{id}",
                                        class,
                                        onclick: move |_| {
                                            on_execute.call(command);
                                            on_close.call(());
                                        },
                                        span { class: "palette-title", "{title}" }
                                        if !shortcut.is_empty() {
                                            span { class: "palette-shortcut hint-text", "{shortcut}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
