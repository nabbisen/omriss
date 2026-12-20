//! The start screen's list of recent files: its title is in the interface's language (it was English in both).

use dioxus::prelude::*;
use omriss_ui::i18n::Locale;

use super::WelcomeScreen;
use crate::test_texts::elements_in;

thread_local! {
    static LOCALE: std::cell::Cell<Locale> = const { std::cell::Cell::new(Locale::En) };
}

fn host() -> Element {
    let locale = use_signal(|| LOCALE.get());
    let recent_files = use_signal(|| {
        vec![
            "/a/b.md".to_string(),
            "/run/user/1000/doc/ab12cd/c.md".to_string(),
        ]
    });
    rsx! {
        WelcomeScreen {
            locale,
            recent_files,
            on_open: |()| {},
            on_new: |()| {},
            on_open_recent: |_| {},
        }
    }
}

fn title_in(locale: Locale) -> String {
    LOCALE.set(locale);
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    elements_in(&dom)
        .into_iter()
        .find(|e| e.attr("class") == Some("recent-title"))
        .expect("the list's title")
        .text
}

#[test]
fn the_list_of_recent_files_is_titled_in_the_language_of_the_interface() {
    assert_eq!(title_in(Locale::En), "Recent files");
    assert_eq!(title_in(Locale::Ja), "最近使ったファイル");
}

/// RFC-081 §3.3a: the one key worth learning is on the start screen, in the user's language, and it is the one the
/// binding table has (not a key written by hand).
#[test]
fn the_start_screen_says_which_key_finds_any_action_in_each_language() {
    for (locale, words) in [
        (Locale::En, "press Ctrl+P to find any action"),
        (Locale::Ja, "Ctrl+P"),
    ] {
        LOCALE.set(locale);
        let mut dom = VirtualDom::new(host);
        dom.rebuild_in_place();
        let line = elements_in(&dom)
            .into_iter()
            .find(|e| {
                e.attr("class")
                    .is_some_and(|c| c.contains("welcome-quick-actions"))
            })
            .unwrap_or_else(|| panic!("{locale:?}: no line about Quick Actions"));
        assert!(line.text.contains(words), "{locale:?}: {}", line.text);
        assert!(!line.text.contains("{key}"), "{}", line.text);
    }
    let table = omriss_ui::shortcut_label(
        omriss_ui::Command::QuickActions,
        omriss_ui::Platform::current(),
    );
    assert_eq!(table.as_deref(), Some("Ctrl+P"));
}

/// RFC-074 §8.2: on the start screen too, a portal's folder is not shown, and any other folder is.
#[test]
fn the_start_screen_shows_a_portals_file_by_its_name_alone() {
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    let dirs: Vec<String> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.attr("class") == Some("recent-dir hint-text"))
        .map(|e| e.text)
        .collect();
    assert_eq!(dirs, vec!["/a".to_string(), String::new()]);
}
