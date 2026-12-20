//! RFC-083 §15 item 6, level 2: the Open recent list shows each file with its name and its folder, says
//! so in words when it has nothing (and never disappears), and says which file was chosen. Both languages.

use std::cell::RefCell;

use dioxus::prelude::*;
use keyboard_types::{Code, Modifiers};
use omriss_ui::i18n::Locale;

use super::{OpenRecentDialog, OpenRecentEvent, RecentList, name_and_folder};
use crate::test_keys::{click, press, send_composing};
use crate::test_texts::{Rendered, elements_in};

thread_local! {
    static SHOWN: RefCell<Option<(Locale, RecentList)>> = const { RefCell::new(None) };
    static SENT: RefCell<Vec<OpenRecentEvent>> = const { RefCell::new(Vec::new()) };
    static CLOSED: RefCell<u32> = const { RefCell::new(0) };
}

fn host() -> Element {
    let (locale, list) = SHOWN.with(|s| s.borrow().clone()).expect("a list");
    let locale = use_signal(move || locale);
    rsx! {
        OpenRecentDialog {
            locale,
            list,
            on_event: move |event| SENT.with(|s| s.borrow_mut().push(event)),
            on_close: move |()| CLOSED.with(|c| *c.borrow_mut() += 1),
        }
    }
}

fn mounted(locale: Locale, list: RecentList) -> VirtualDom {
    SHOWN.with(|s| *s.borrow_mut() = Some((locale, list)));
    SENT.with(|s| s.borrow_mut().clear());
    CLOSED.with(|c| *c.borrow_mut() = 0);
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    crate::test_keys::settle(&mut dom);
    dom
}

fn files() -> RecentList {
    RecentList::Files(vec![
        "/home/me/notes/today.md".to_string(),
        "/work/a-folder/plan.json".to_string(),
    ])
}

fn text(dom: &VirtualDom) -> String {
    elements_in(dom)
        .iter()
        .map(|e| e.text.clone())
        .collect::<Vec<_>>()
        .join(" | ")
}

fn rows(dom: &VirtualDom) -> Vec<Rendered> {
    elements_in(dom)
        .into_iter()
        .filter(|e| e.tag == "button" && e.attr("class") == Some("recent-item"))
        .collect()
}

#[test]
fn the_name_and_the_folder_are_each_written_out() {
    assert_eq!(
        name_and_folder("/home/me/notes/today.md"),
        ("today.md".to_string(), "/home/me/notes".to_string())
    );
    assert_eq!(
        name_and_folder("today.md"),
        ("today.md".to_string(), String::new())
    );
}

/// RFC-074 §8.2: the folder of a path the document portal made means nothing and is not shown, in the list and on the start screen.
#[test]
fn a_portals_folder_is_not_shown() {
    assert_eq!(
        name_and_folder("/run/user/1000/doc/ab12cd/today.md"),
        ("today.md".to_string(), String::new())
    );
    assert_eq!(
        name_and_folder("/run/user/1000/today.md"),
        ("today.md".to_string(), "/run/user/1000".to_string())
    );
}

#[test]
fn the_list_is_by_what_remembering_and_the_files_say() {
    assert_eq!(
        RecentList::of(false, vec!["/a".into()]),
        RecentList::NotRemembered
    );
    assert_eq!(RecentList::of(true, Vec::new()), RecentList::Empty);
    assert_eq!(
        RecentList::of(true, vec!["/a".into()]),
        RecentList::Files(vec!["/a".into()])
    );
}

#[test]
fn each_file_is_a_row_with_its_name_and_its_folder_in_the_order_given() {
    for locale in Locale::ALL {
        let dom = mounted(*locale, files());
        let all = elements_in(&dom);
        let rows = rows(&dom);
        assert_eq!(rows.len(), 2);
        assert!(rows[0].text.contains("today.md") && rows[0].text.contains("/home/me/notes"));
        assert!(rows[1].text.contains("plan.json") && rows[1].text.contains("/work/a-folder"));
        // The title, a labelled list, and each name and folder the user's own text.
        let dialog = all
            .iter()
            .find(|e| e.attr("role") == Some("dialog"))
            .unwrap();
        assert_eq!(dialog.attr("aria-modal"), Some("true"));
        assert!(all.iter().any(|e| e.attr("role") == Some("list")
            && e.attr("aria-label").is_some_and(|l| !l.is_empty())));
        let names: Vec<_> = all
            .iter()
            .filter(|e| {
                e.attr("class")
                    .is_some_and(|c| c.starts_with("recent-name") || c.starts_with("recent-dir"))
            })
            .collect();
        assert_eq!(names.len(), 4);
        assert!(names.iter().all(|e| e.attr("lang") == Some("")));
        // The newest has the focus.
        assert_eq!(rows[0].attr("autofocus"), Some("true"));
        assert_ne!(rows[1].attr("autofocus"), Some("true"));
    }
}

#[test]
fn choosing_a_row_says_which_file() {
    let mut dom = mounted(Locale::En, files());
    let rows = rows(&dom);
    click(&mut dom, rows[1].id.expect("a listener"));
    assert_eq!(
        SENT.with(|s| s.borrow().clone()),
        vec![OpenRecentEvent::Open(
            "/work/a-folder/plan.json".to_string()
        )]
    );
}

#[test]
fn an_empty_list_says_so_and_stays() {
    for (locale, words) in [
        (Locale::En, "No recent files."),
        (Locale::Ja, "最近使ったファイルはありません。"),
    ] {
        let dom = mounted(locale, RecentList::Empty);
        assert!(text(&dom).contains(words), "{}", text(&dom));
        assert!(rows(&dom).is_empty());
        assert!(
            elements_in(&dom)
                .iter()
                .any(|e| e.attr("role") == Some("dialog"))
        );
    }
}

#[test]
fn remembering_off_says_so_and_where_to_turn_it_on_with_a_way_there() {
    for (locale, words, go) in [
        (
            Locale::En,
            "Recent files are not remembered. You can turn this on in Settings, Recent files.",
            "Open Settings",
        ),
        (
            Locale::Ja,
            "最近使ったファイルは記憶されていません。設定の「最近使ったファイル」でオンにできます。",
            "設定を開く",
        ),
    ] {
        let mut dom = mounted(locale, RecentList::NotRemembered);
        assert!(text(&dom).contains(words), "{}", text(&dom));
        let all = elements_in(&dom);
        let button = all
            .iter()
            .find(|e| e.tag == "button" && e.text == go)
            .unwrap_or_else(|| panic!("no {go} in {}", text(&dom)));
        click(&mut dom, button.id.expect("a listener"));
        assert_eq!(
            SENT.with(|s| s.borrow().clone()),
            vec![OpenRecentEvent::Settings]
        );
    }
}

#[test]
fn escape_closes_it_but_not_while_an_input_method_composes_and_close_closes() {
    let mut dom = mounted(Locale::En, files());
    let root = elements_in(&dom)
        .into_iter()
        .find(|e| e.attr("role") == Some("dialog"))
        .unwrap()
        .id
        .expect("a listener");
    send_composing(&mut dom, root, Code::Escape, Modifiers::empty());
    assert_eq!(CLOSED.with(|c| *c.borrow()), 0);
    press(&mut dom, root, Code::Escape);
    assert_eq!(CLOSED.with(|c| *c.borrow()), 1);
    let all = elements_in(&dom);
    let close = all
        .iter()
        .find(|e| e.tag == "button" && e.text == "Close")
        .unwrap();
    click(&mut dom, close.id.expect("a listener"));
    assert_eq!(CLOSED.with(|c| *c.borrow()), 2);
    assert!(SENT.with(|s| s.borrow().is_empty()));
}
