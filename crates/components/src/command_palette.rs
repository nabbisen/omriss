//! Quick Actions (RFC-022/RFC-048, RFC-081 §3.3, §3.3a, §11.1): the one place that lists every action, says what
//! each does, shows its keys, and says **why** one is not available now. Keyboard help and the actions are one list,
//! so they cannot disagree.
//!
//! * Each entry: its title, **a line saying what it does**, and its keys (from the binding table).
//! * An action that cannot run now is shown **disabled with the reason** the user can act on, from the same check
//!   that refuses it (`omriss_ui::refusal`); it is never silently absent (RFC-053).
//! * The search matches titles, descriptions and keys: typing "ctrl+s" finds Save.
//! * With nothing typed, entries are grouped by area, and **"Keys here"** lists the keys that work where the user
//!   was: a list under a heading, announced as information, with no option role.
//! * "All keyboard shortcuts" shows every key, grouped by where it works.
//! * Its own keys are written in a visible footer.

use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t, t_args};
use omriss_ui::{
    Area, Command, CommandSpec, Part, Platform, Situation, all_labels, areas_here, command_icon,
    document_map_title_key, filter_commands, listed_commands, palette_group_key, refusal,
    shortcut_label, toolbar_first,
};

use crate::icon::IconSlot;

/// What Quick Actions opens at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaletteStart {
    /// The list of actions, grouped, with "Keys here" under it.
    #[default]
    Actions,
    /// "Keys here" first (the help key, RFC-081 §12.1).
    KeysHere,
    /// Every keyboard shortcut, grouped by where it works.
    AllKeys,
}

/// One row of what the list shows, with nothing typed or with a query.
enum Row {
    Heading(&'static str),
    Entry(usize, CommandSpec),
}

#[component]
pub fn CommandPalette(
    locale: Signal<Locale>,
    /// Whether the Document Map is shown: the map command says what it will do.
    map_visible: bool,
    /// Where the application is: what can run now, and which keys are "here".
    situation: Situation,
    /// Whether the search panel is open (its keys are "here").
    search_open: bool,
    /// The part of the window focus was in as Quick Actions opened (RFC-081 §13 item 4): the page keeps it as it was
    /// at that moment, whatever happens after. `None` when focus had not been in any part.
    #[props(default)]
    part: Option<Part>,
    /// What it opens at.
    #[props(default)]
    start: PaletteStart,
    on_close: EventHandler<()>,
    /// The command chosen: the shell's one dispatcher runs it, as it does for a key.
    on_execute: EventHandler<Command>,
) -> Element {
    let lang = *locale.read();
    let mut query = use_signal(String::new);
    let mut active_index = use_signal(|| 0usize);
    let mut all_keys = use_signal(move || start == PaletteStart::AllKeys);
    let platform = Platform::current();
    // Taken once, as it opens: the keys "here" are those of where the user was, not of where focus is now.
    let part = use_hook(move || part);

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
    let keys_of = |command: Command| all_labels(command, platform).join(" ");
    let listed = listed_commands();
    let typed = query.read().clone();
    let filtered = filter_commands(&listed, &typed, &t_fn, &keys_of);
    // With nothing typed, the toolbar's commands are the first group, in the toolbar's order, whichever buttons have left
    // it for want of room (RFC-080 §15.1 item 2). The arrow keys walk this same list.
    let filtered = if typed.trim().is_empty() {
        toolbar_first(&filtered)
    } else {
        filtered
    };
    let active_index_value = (*active_index.read()).min(filtered.len().saturating_sub(1));

    // With nothing typed the entries sit under the name of their area; with a query they are a plain list.
    let grouped = typed.trim().is_empty();
    let mut rows: Vec<Row> = Vec::new();
    let mut last_group = "";
    for (idx, spec) in filtered.iter().enumerate() {
        let group = palette_group_key(spec);
        if grouped && group != last_group {
            rows.push(Row::Heading(group));
            last_group = group;
        }
        rows.push(Row::Entry(idx, *spec));
    }
    let here = areas_here(&situation, search_open, part);
    let quick_actions_key = shortcut_label(Command::QuickActions, platform).unwrap_or_default();
    let keys_first = start == PaletteStart::KeysHere;

    // Run the entry at `idx`, or stay where it is when it cannot run now (its reason is on the screen).
    let mut choose = move |command: Command| {
        if refusal(command, &situation).is_some() {
            return;
        }
        // "All keyboard shortcuts" is a view of this list, not something the page does.
        if command == Command::KeyboardShortcuts {
            all_keys.set(true);
            return;
        }
        on_execute.call(command);
        on_close.call(());
    };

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
                        if !*all_keys.read()
                            && let Some(cmd) = filtered.get(active_index_value)
                        {
                            choose(cmd.command);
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
                    if *all_keys.read() {
                        AllKeys { locale, platform }
                    } else {
                        if keys_first && grouped {
                            KeysHere { locale, areas: here.clone() }
                        }
                        if filtered.is_empty() {
                            p { class: "palette-empty hint-text",
                                {t(lang, "palette.no_results")}
                            }
                        } else {
                            for row in rows {
                                match row {
                                    Row::Heading(key) => rsx! {
                                        h3 { key: "{key}", class: "palette-group", {t(lang, key)} }
                                    },
                                    Row::Entry(idx, cmd) => {
                                        let id = cmd.id;
                                        let command = cmd.command;
                                        let title = t_fn(cmd.title_key);
                                        let description = t_fn(cmd.description_key);
                                        let why = refusal(command, &situation).map(|key| t(lang, key));
                                        // Derived from the binding table: what is shown is what works.
                                        let shortcut = all_labels(command, platform).join("  /  ");
                                        let mut class = String::from("palette-item");
                                        if idx == active_index_value {
                                            class.push_str(" palette-item--active");
                                        }
                                        if why.is_some() {
                                            class.push_str(" palette-item--disabled");
                                        }
                                        rsx! {
                                            button {
                                                key: "{id}",
                                                class,
                                                "aria-disabled": why.is_some().then_some("true"),
                                                onclick: move |_| choose(command),
                                                // The same picture as the button (RFC-080 §5.4a.2), in room kept for it so the
                                                // titles of rows without one stand where the others do.
                                                IconSlot { icon: command_icon(command, map_visible) }
                                                span { class: "palette-text",
                                                    span { class: "palette-title", "{title}" }
                                                    span { class: "palette-desc", "{description}" }
                                                    if let Some(why) = why {
                                                        span { class: "palette-why", "{why}" }
                                                    }
                                                }
                                                if !shortcut.is_empty() {
                                                    span { class: "palette-shortcut", "{shortcut}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if !keys_first && grouped {
                            KeysHere { locale, areas: here.clone() }
                        }
                    }
                }
                p { class: "palette-footer",
                    {t_args(lang, "palette.footer", &[("key", &quick_actions_key)])}
                }
            }
        }
    }
}

/// "Keys here" (RFC-081 §11.1.7): information, not actions. A heading and a list, announced as a list, with no
/// option role; the keys of the areas the user was in.
#[component]
fn KeysHere(locale: Signal<Locale>, areas: Vec<Area>) -> Element {
    let lang = *locale.read();
    rsx! {
        section { class: "palette-keys-here", "aria-labelledby": "palette-keys-here-title",
            h3 { id: "palette-keys-here-title", class: "palette-group", {t(lang, "palette.keys_here")} }
            for area in areas {
                div { key: "{area.name_key()}", class: "palette-area",
                    h4 { class: "palette-area-name", {t(lang, area.name_key())} }
                    ul { class: "palette-keys", role: "list",
                        for (key , does) in area.keys() {
                            li { key: "{key}", span { class: "palette-keycap", "{key}" } span { {t(lang, does)} } }
                        }
                    }
                }
            }
        }
    }
}

/// "All keyboard shortcuts": every key the table binds, with its command, then the keys of each area (§3.3a).
#[component]
fn AllKeys(locale: Signal<Locale>, platform: Platform) -> Element {
    let lang = *locale.read();
    let bound: Vec<(String, &'static str)> = listed_commands()
        .iter()
        .chain([Command::QuickActions.spec()].iter())
        .filter_map(|spec| {
            let keys = all_labels(spec.command, platform).join("  /  ");
            (!keys.is_empty()).then(|| {
                let title_key = if spec.title_key.is_empty() {
                    "palette.title"
                } else {
                    spec.title_key
                };
                (keys, title_key)
            })
        })
        .collect();
    rsx! {
        section { class: "palette-keys-here", "aria-labelledby": "palette-all-keys-title",
            h3 { id: "palette-all-keys-title", class: "palette-group", {t(lang, "palette.keys.title")} }
            p { class: "palette-desc", {t(lang, "palette.keys.intro")} }
            div { class: "palette-area",
                h4 { class: "palette-area-name", {t(lang, "palette.group.app")} }
                ul { class: "palette-keys", role: "list",
                    for (keys , title_key) in bound {
                        li { key: "{keys}", span { class: "palette-keycap", "{keys}" } span { {t(lang, title_key)} } }
                    }
                }
            }
            for area in Area::ALL.iter().copied() {
                div { key: "{area.name_key()}", class: "palette-area",
                    h4 { class: "palette-area-name", {t(lang, area.name_key())} }
                    ul { class: "palette-keys", role: "list",
                        for (key , does) in area.keys() {
                            li { key: "{key}", span { class: "palette-keycap", "{key}" } span { {t(lang, does)} } }
                        }
                    }
                }
            }
        }
    }
}
