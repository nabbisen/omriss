//! RFC-080 §15.1 item 1, as rendered: the toolbar is the ten buttons of the table in the table's order, then Quick Actions'
//! own button, last and with no place in the order of leaving; each button carries the number the style sheet's thresholds are
//! written against, and a separator leaves with the last button of the group it closes.

use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{
    Command, EditorSession, TOOLBAR_COMMANDS, TOOLBAR_LEAVING_ORDER, toolbar_leaves_at,
};

use crate::test_texts::{Rendered, elements_of_settled};
use crate::toolbar::Toolbar;

fn toolbar_in(lang: Locale) -> Element {
    let session = use_signal(|| {
        let mut s = EditorSession::open("# One\nbody\n".to_string(), None).unwrap();
        s.settle_on_open();
        s
    });
    let locale = use_signal(move || lang);
    let draft = use_signal(String::new);
    let status = use_signal(String::new);
    rsx! {
        Toolbar {
            session, locale, draft, status,
            on_open: move |()| {},
            on_save: move |()| {},
            on_save_as: move |()| {},
            search_available: true,
            on_search: move |()| {},
            on_settings: move |()| {},
            on_open_recent: move |()| {},
            on_quick_actions: move |()| {},
        }
    }
}

fn english() -> Element {
    toolbar_in(Locale::En)
}

fn japanese() -> Element {
    toolbar_in(Locale::Ja)
}

fn buttons(found: &[Rendered]) -> Vec<&Rendered> {
    found.iter().filter(|e| e.tag == "button").collect()
}

/// The words a command's button has, in `lang`.
fn word(lang: Locale, command: Command) -> String {
    t(lang, command.spec().title_key).trim().to_string()
}

#[test]
fn the_buttons_are_the_tables_ten_in_its_order_and_quick_actions_is_last() {
    for (lang, app) in [
        (Locale::En, english as fn() -> Element),
        (Locale::Ja, japanese),
    ] {
        let found = elements_of_settled(app);
        let shown = buttons(&found);
        assert_eq!(shown.len(), TOOLBAR_COMMANDS.len() + 1, "{lang:?}");
        for (button, command) in shown.iter().zip(TOOLBAR_COMMANDS) {
            assert_eq!(
                button.text.trim(),
                word(lang, command),
                "{lang:?} {command:?}"
            );
        }
        let last = shown.last().expect("a button");
        assert_eq!(last.text.trim(), t(lang, "palette.title").trim());
        assert_eq!(last.attr("id"), Some("toolbar-quick-actions-btn"));
    }
}

#[test]
fn each_button_carries_its_place_in_the_order_of_leaving_and_quick_actions_has_none() {
    for app in [english as fn() -> Element, japanese] {
        let found = elements_of_settled(app);
        let shown = buttons(&found);
        for (button, command) in shown.iter().zip(TOOLBAR_COMMANDS) {
            let at = toolbar_leaves_at(command).expect("a place");
            assert_eq!(
                button.attr("data-leaves").map(str::to_string),
                Some(at.to_string()),
                "{command:?}"
            );
        }
        assert_eq!(shown.last().unwrap().attr("data-leaves"), None);
        // The order is a permutation of 1..=10: no two buttons leave at once and none is left out.
        let mut numbers: Vec<usize> = shown
            .iter()
            .filter_map(|b| b.attr("data-leaves").and_then(|n| n.parse().ok()))
            .collect();
        numbers.sort_unstable();
        assert_eq!(
            numbers,
            (1..=TOOLBAR_LEAVING_ORDER.len()).collect::<Vec<_>>()
        );
    }
}

/// A separator between groups goes with the last button of the group it closes: the one after the files with Undo, the
/// one after Redo with Back. A bar that has lost a group does not keep a line where it was.
#[test]
fn a_separator_leaves_with_the_last_button_of_the_group_it_closes() {
    let found = elements_of_settled(english);
    let seps: Vec<&Rendered> = found
        .iter()
        .filter(|e| e.attr("class") == Some("toolbar-sep"))
        .collect();
    assert_eq!(seps.len(), 2);
    let undo = toolbar_leaves_at(Command::Undo).unwrap().to_string();
    let back = toolbar_leaves_at(Command::Back).unwrap().to_string();
    assert_eq!(seps[0].attr("data-leaves"), Some(undo.as_str()));
    assert_eq!(seps[1].attr("data-leaves"), Some(back.as_str()));
}
