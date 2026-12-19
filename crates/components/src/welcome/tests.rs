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
    let recent_files = use_signal(|| vec!["/a/b.md".to_string()]);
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
