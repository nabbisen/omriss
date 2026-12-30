//! Application toolbar: file actions, navigation controls, dirty marker (RFC-010 shell, RFC-014 keyboard contract).

use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{
    Command, EditorSession, Platform, Spot, TextSize, aria_keyshortcuts, icon_of, toolbar_leaves_at,
};

use crate::draft_sync;
use crate::history_keys::{HistoryKey, act_on_history, surface_keydown};
use crate::icon::IconMark;
use crate::navigation::{Direction, go};

#[component]
pub fn Toolbar(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    // The text size: the toolbar draws it as `data-text-size` on itself, the gate the style sheet's leaving rules wait for
    // (RFC-080 §15.3). The first render has it, so no frame shows the wrong toolbar.
    text_size: Signal<TextSize>,
    draft: Signal<String>,
    status: Signal<String>,
    on_open: EventHandler<()>,
    // Opens the list of recent files (RFC-083 §15 item 6): beside Open, with its word.
    on_open_recent: EventHandler<()>,
    on_save: EventHandler<()>,
    on_save_as: EventHandler<()>,
    search_available: bool,
    on_search: EventHandler<()>,
    // Opens the Settings dialog (RFC-083 §15 item 1). The button says its word beside its icon.
    on_settings: EventHandler<()>,
    // Opens Quick Actions (RFC-081 §3.3a): always visible, with its word, beside Settings.
    on_quick_actions: EventHandler<()>,
) -> Element {
    let lang = *locale.read();
    let size_gate = text_size.read().percent().to_string();
    // Every control with a key carries it, from the table, so a screen reader says it and nothing is added to the
    // look (RFC-081 §3.3a).
    let keys = |command: Command| aria_keyshortcuts(command, Platform::current());
    // The picture before the word, from the one table (RFC-080 §5.4a): none where the table says none.
    let icon = |command: Command| icon_of(Spot::Command(command));
    let dirty = draft_sync::is_unsaved(&session, &draft);
    // Typing not yet applied is a step Undo can take back, and ends the redo history
    // (0.18.0 E.1): the buttons say so.
    let pending = draft_sync::is_pending(&session, &draft);
    let can_undo = session.read().can_undo() || pending;
    let can_redo = session.read().can_redo() && !pending;
    let can_back = session.read().can_go_back();
    let can_forward = session.read().can_go_forward();
    let search_title = if search_available {
        t(lang, "search.title")
    } else {
        t(lang, "search.unavailable")
    };

    let undo = move |_| act_on_history(HistoryKey::Undo, session, draft, status);
    let redo = move |_| act_on_history(HistoryKey::Redo, session, draft, status);
    let back = move |_| go(Direction::Back, session, draft, status);
    let forward = move |_| go(Direction::Forward, session, draft, status);

    // Where each button stands in the order of leaving when there is not room (RFC-080 §15.1 item 1): the style sheet hides
    // `[data-leaves="N"]` below a width in `rem`. The two separators leave with the last button of the group they close.
    let leaves = |command: Command| toolbar_leaves_at(command).unwrap_or_default().to_string();
    let focus_in = crate::focus::use_focus_in(omriss_ui::Part::Toolbar);
    rsx! {
        header { class: "toolbar", role: "toolbar", "aria-label": t(lang, "aria.toolbar"), "data-focus-area": "toolbar", "data-text-size": size_gate,
            onfocusin: focus_in,
            // One of the document's surfaces: Ctrl+Z and Ctrl+Y act from its buttons.
            onkeydown: move |event| surface_keydown(&event, session, draft, status),
            button { "data-leaves": leaves(Command::Open), "aria-keyshortcuts": keys(Command::Open), onclick: move |_| on_open.call(()), IconMark { icon: icon(Command::Open) } {t(lang, "menu.file.open")} }
            button { id: "toolbar-open-recent-btn", "data-leaves": leaves(Command::OpenRecent), "data-focus-return": "toolbar-open-recent-btn", onclick: move |_| on_open_recent.call(()), {t(lang, "menu.file.open_recent")} }
            button { "data-leaves": leaves(Command::Save), "aria-keyshortcuts": keys(Command::Save), onclick: move |_| on_save.call(()), IconMark { icon: icon(Command::Save) } {t(lang, "menu.file.save")} }
            button { "data-leaves": leaves(Command::SaveAs), "aria-keyshortcuts": keys(Command::SaveAs), onclick: move |_| on_save_as.call(()), {t(lang, "menu.file.save_as")} }
            div { class: "toolbar-sep", "data-leaves": leaves(Command::Undo) }
            button { "data-leaves": leaves(Command::Undo), "aria-keyshortcuts": keys(Command::Undo), disabled: !can_undo, onclick: undo, IconMark { icon: icon(Command::Undo) } {t(lang, "toolbar.undo")} }
            button { "data-leaves": leaves(Command::Redo), "aria-keyshortcuts": keys(Command::Redo), disabled: !can_redo, onclick: redo, IconMark { icon: icon(Command::Redo) } {t(lang, "toolbar.redo")} }
            div { class: "toolbar-sep", "data-leaves": leaves(Command::Back) }
            button { "data-leaves": leaves(Command::Back), "aria-keyshortcuts": keys(Command::Back), disabled: !can_back, onclick: back, {t(lang, "nav.back")} }
            button { "data-leaves": leaves(Command::Forward), "aria-keyshortcuts": keys(Command::Forward), disabled: !can_forward, onclick: forward, {t(lang, "nav.forward")} }
            div { class: "spacer" }
            if dirty {
                // The marker carries a word (RFC-080 §5.4.1): the dot is for the eye, the word is the marker.
                span { class: "dirty-indicator",
                    span { "aria-hidden": "true", "● " }
                    {t(lang, "marker.unsaved")}
                }
            }
            div {
                class: "toolbar-actions",
                onclick: move |event| event.stop_propagation(),
                button {
                    class: "toolbar-icon-btn",
                    "data-leaves": leaves(Command::Search),
                    disabled: !search_available,
                    "aria-keyshortcuts": keys(Command::Search),
                    title: "{search_title}",
                    "aria-label": "{search_title}",
                    onclick: move |_| {
                        if search_available {
                            on_search.call(());
                        }
                    },
                    // The word beside the icon (RFC-080 §5.4.2): a tooltip is never the only place a name appears.
                    IconMark { icon: icon(Command::Search) }
                    {t(lang, "search.title")}
                }
                // The word, beside the icon (RFC-083 §4.1): older users are the least likely to go looking.
                button {
                    class: "toolbar-settings-btn",
                    id: "toolbar-settings-btn",
                    "data-leaves": leaves(Command::Settings),
                    "aria-keyshortcuts": keys(Command::Settings),
                    // Esc closes the dialog and focus returns here, even where a click does not focus a
                    // button (RFC-059 §12.2 step 2).
                    "data-focus-return": "toolbar-settings-btn",
                    onclick: move |_| on_settings.call(()),
                    IconMark { icon: icon(Command::Settings) }
                    {t(lang, "menu.settings")}
                }
                // The door to every action and every key (RFC-081 §3.3a): a door must be visible. Last in the row,
                // so it is the last to wrap away.
                button {
                    class: "toolbar-quick-actions-btn",
                    id: "toolbar-quick-actions-btn",
                    "aria-keyshortcuts": keys(Command::QuickActions),
                    "data-focus-return": "toolbar-quick-actions-btn",
                    onclick: move |_| on_quick_actions.call(()),
                    {t(lang, "palette.title")}
                }
            }
        }
    }
}
