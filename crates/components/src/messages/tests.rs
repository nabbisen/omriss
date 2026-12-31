//! RFC-080 §15.1 item 4, §15.9: every message that waits stands in one region beside the work, newest first, each with its
//! Dismiss, its action, its role and its announcement; the status bar keeps the routine line.

use std::cell::{Cell, RefCell};

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::{Locale, Piece, t};

use super::{newest_first, remember};
use crate::notice_banner::NoticeLine;
use crate::test_keys::click;
use crate::test_texts::{Rendered, elements_in};
use crate::{MessageProvider, MessageRegion, StatusBar};

// ── the order, without a page ──────────────────────────────────────────────────

fn ids(of: &[&str]) -> Vec<String> {
    of.iter().map(|s| s.to_string()).collect()
}

#[test]
fn what_comes_later_is_shown_first_and_what_is_dismissed_leaves_the_rest_where_they_were() {
    let mut log = Vec::new();
    log = remember(&ids(&["n:a"]), &log);
    log = remember(&ids(&["n:a", "w:error.save_failed"]), &log);
    log = remember(&ids(&["n:a", "w:error.save_failed", "n:b"]), &log);
    // The sources list them in their own order; the region shows them newest first.
    let live = ids(&["w:error.save_failed", "n:a", "n:b"]);
    assert_eq!(newest_first(&live, &log), vec![2, 0, 1]);
    // One goes: the others keep their places.
    let log = remember(&ids(&["n:a", "n:b"]), &log);
    assert_eq!(newest_first(&ids(&["n:a", "n:b"]), &log), vec![1, 0]);
}

#[test]
fn a_message_the_log_has_not_seen_yet_is_newer_than_all_it_has() {
    // The page is drawn before the effect that remembers has run: a new message is first from its first frame.
    let log = remember(&ids(&["n:a", "n:b"]), &[]);
    let live = ids(&["w:error.stale_edit", "n:a", "n:b"]);
    assert_eq!(newest_first(&live, &log)[0], 0);
    // Two that are new together: the earlier in the sources' list is the newer.
    assert_eq!(newest_first(&ids(&["x", "y"]), &[]), vec![0, 1]);
}

#[test]
fn a_message_that_goes_and_comes_back_is_new_again() {
    // a is older than b; a goes; a comes back: it is newer than b now.
    let mut log = remember(&ids(&["n:a"]), &[]);
    log = remember(&ids(&["n:a", "n:b"]), &log);
    assert_eq!(newest_first(&ids(&["n:a", "n:b"]), &log), vec![1, 0]);
    log = remember(&ids(&["n:b"]), &log);
    log = remember(&ids(&["n:b", "n:a"]), &log);
    assert_eq!(newest_first(&ids(&["n:b", "n:a"]), &log), vec![1, 0]);
}

#[test]
fn of_several_that_are_new_together_the_one_the_source_lists_first_is_the_newest() {
    let log = remember(&ids(&["x", "y", "z"]), &[]);
    assert_eq!(newest_first(&ids(&["x", "y", "z"]), &log), vec![0, 1, 2]);
}

// ── the region, mounted ────────────────────────────────────────────────────────

thread_local! {
    static SETUP: RefCell<(String, bool)> = const { RefCell::new((String::new(), false)) };
    static HANDLES: Cell<Option<Handles>> = const { Cell::new(None) };
    static DISMISSED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static SAVE_AS: Cell<usize> = const { Cell::new(0) };
}

#[derive(Clone, Copy)]
struct Handles {
    session: Signal<EditorSession>,
    status: Signal<String>,
    notices: Signal<Vec<NoticeLine>>,
}

fn notice(key: &str, words: &str) -> NoticeLine {
    NoticeLine {
        key: key.into(),
        text: vec![Piece::Words(words.into())],
    }
}

/// The region and the bar over one session, the way the window has them. What the status line says at first is
/// `SETUP.0`; `SETUP.1` opens with a structure change already there.
fn host() -> Element {
    let (key, with_structure) = SETUP.with(|s| s.borrow().clone());
    let mut session =
        EditorSession::open("# One\nbody\n\n# Two\nmore\n".to_string(), None).unwrap();
    session.settle_on_open();
    if with_structure {
        let snapshot = session.current_snapshot().expect("a section is focused");
        session
            .commit_focused_body(&snapshot, "<!--".to_string())
            .unwrap();
        assert!(
            session.structure_change().is_some(),
            "the edit swallows a heading"
        );
    }
    let session = use_signal(|| session);
    let status = use_signal(|| key.clone());
    let notices: Signal<Vec<NoticeLine>> = use_signal(Vec::new);
    HANDLES.with(|h| {
        h.set(Some(Handles {
            session,
            status,
            notices,
        }))
    });
    let locale = Signal::new(Locale::En);
    rsx! {
        MessageProvider {
            session,
            locale,
            status,
            notices,
            on_dismiss_notice: move |key: String| {
                DISMISSED.with(|d| d.borrow_mut().push(key.clone()));
                let mut notices = notices;
                notices.write().retain(|n| n.key != key);
            },
            on_save_as: move |()| SAVE_AS.with(|c| c.set(c.get() + 1)),
            MessageRegion {}
            StatusBar { session, locale, status, draft: Signal::new(String::new()) }
        }
    }
}

fn mount(status: &str, with_structure: bool) -> VirtualDom {
    SETUP.with(|s| *s.borrow_mut() = (status.to_string(), with_structure));
    DISMISSED.with(|d| d.borrow_mut().clear());
    SAVE_AS.with(|c| c.set(0));
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..4 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

fn handles() -> Handles {
    HANDLES.with(Cell::get).expect("mounted")
}

/// The region's rows, in the order they stand in the page (= the order they are read and tabbed).
fn rows(dom: &VirtualDom) -> Vec<Rendered> {
    let all = elements_in(dom);
    let region = all
        .iter()
        .position(|e| e.attr("class") == Some("message-region"))
        .expect("the region");
    let bar = all
        .iter()
        .position(|e| e.tag == "footer")
        .expect("the status bar");
    assert!(region < bar, "the region is not in the status bar");
    all[region + 1..bar]
        .iter()
        .filter(|e| {
            let class = e.attr("class").unwrap_or("");
            class.contains("structure-notice")
                || class.split(' ').any(|c| c == "message")
                || class == "settings-notice"
        })
        .cloned()
        .collect()
}

fn kind(row: &Rendered) -> &'static str {
    let class = row.attr("class").unwrap_or("");
    if class.contains("structure-notice") {
        "structure"
    } else if class == "settings-notice" {
        "settings"
    } else {
        "waiting"
    }
}

/// What each row of the region is, in the order they stand.
fn kinds(dom: &VirtualDom) -> Vec<&'static str> {
    rows(dom).iter().map(kind).collect()
}

fn buttons_in_region(dom: &VirtualDom) -> Vec<Rendered> {
    let all = elements_in(dom);
    let region = all
        .iter()
        .position(|e| e.attr("class") == Some("message-region"))
        .unwrap();
    let bar = all.iter().position(|e| e.tag == "footer").unwrap();
    all[region..bar]
        .iter()
        .filter(|e| e.tag == "button")
        .cloned()
        .collect()
}

/// Every text the page shows, in the order it stands (the region is above the bar, which holds the routine line only).
fn texts_of_region(dom: &VirtualDom) -> String {
    crate::test_texts::texts_in(dom).join("|")
}

/// The first element of the region with this class, and its text.
fn with_class(dom: &VirtualDom, class: &str) -> Option<Rendered> {
    elements_in(dom)
        .into_iter()
        .find(|e| e.attr("class") == Some(class))
}

#[test]
fn a_failed_save_stands_in_the_region_as_an_assertive_message_with_save_as_and_dismiss_and_not_in_the_bar()
 {
    let en = Locale::En;
    let dom = mount("error.save_failed", false);
    let region = texts_of_region(&dom);
    assert!(region.contains(t(en, "error.save_failed")), "{region}");
    let announced = with_class(&dom, "status-error").expect("the error");
    assert_eq!(announced.attr("aria-live"), Some("assertive"));
    assert_eq!(announced.attr("aria-atomic"), Some("true"));
    let labels: Vec<String> = buttons_in_region(&dom)
        .into_iter()
        .map(|b| b.text)
        .collect();
    assert_eq!(
        labels,
        vec![t(en, "menu.file.save_as"), t(en, "status.dismiss")],
        "Save As, then Dismiss"
    );
    // The bar keeps the routine line only: no message, no button.
    let all = elements_in(&dom);
    let bar = all.iter().position(|e| e.tag == "footer").unwrap();
    assert!(
        all[bar..].iter().all(|e| e.tag != "button"),
        "no button in the bar"
    );
    assert!(
        !all[bar..]
            .iter()
            .any(|e| e.text.contains(t(en, "error.save_failed"))),
        "the failed save is not said in the bar"
    );
}

#[test]
fn save_as_in_the_region_asks_for_save_as_and_dismiss_clears_the_line() {
    let mut dom = mount("error.save_failed", false);
    let buttons = buttons_in_region(&dom);
    click(&mut dom, buttons[0].id.expect("Save As has a listener"));
    assert_eq!(SAVE_AS.with(Cell::get), 1);
    assert_eq!(
        *handles().status.peek(),
        "error.save_failed",
        "Save As does not dismiss"
    );
    click(&mut dom, buttons[1].id.expect("Dismiss has a listener"));
    settle(&mut dom);
    assert_eq!(*handles().status.peek(), "status.ready");
    assert!(
        rows(&dom).iter().all(|r| kind(r) == "structure"),
        "{:?}",
        rows(&dom)
    );
}

#[test]
fn a_save_the_disk_did_not_confirm_waits_in_the_region_until_dismissed() {
    let en = Locale::En;
    let mut dom = mount("status.saved_unconfirmed", false);
    let said = with_class(&dom, "status-attention").expect("the unconfirmed save");
    assert_eq!(said.attr("aria-live"), Some("assertive"));
    assert!(
        said.text.contains(t(en, "status.saved_unconfirmed")),
        "{}",
        said.text
    );
    let buttons = buttons_in_region(&dom);
    assert_eq!(buttons.len(), 1);
    assert_eq!(buttons[0].text, t(en, "status.dismiss"));
    click(&mut dom, buttons[0].id.unwrap());
    settle(&mut dom);
    assert!(with_class(&dom, "status-attention").is_none());
}

#[test]
fn the_structure_notice_stands_in_the_region_as_a_polite_status_with_dismiss() {
    let en = Locale::En;
    let mut dom = mount("status.ready", true);
    let all = elements_in(&dom);
    let notice_el = all
        .iter()
        .find(|e| e.attr("class") == Some("structure-notice"))
        .expect("the structure notice");
    assert_eq!(notice_el.attr("role"), Some("status"));
    assert_eq!(notice_el.attr("aria-live"), Some("polite"));
    assert_eq!(notice_el.attr("aria-atomic"), Some("true"));
    let buttons = buttons_in_region(&dom);
    assert_eq!(buttons.len(), 1);
    assert_eq!(buttons[0].text, t(en, "status.dismiss"));
    click(&mut dom, buttons[0].id.unwrap());
    settle(&mut dom);
    assert!(!handles().session.peek().structure_change().is_some());
    assert!(buttons_in_region(&dom).is_empty());
}

#[test]
fn the_structure_notices_live_region_is_there_before_it_has_words() {
    // A live region inserted already filled is not reliably announced (RFC-071): it exists, empty, and is filled.
    let mut dom = mount("status.ready", false);
    let empty = with_class(&dom, "structure-notice").expect("the live region, empty");
    assert_eq!(empty.attr("role"), Some("status"));
    assert_eq!(empty.text, "");
    assert_eq!(rows(&dom).len(), 1);
    let mut session = handles().session;
    let snapshot = session.peek().current_snapshot().unwrap();
    session
        .write()
        .commit_focused_body(&snapshot, "<!--".to_string())
        .unwrap();
    settle(&mut dom);
    let filled = with_class(&dom, "structure-notice").expect("the same live region, filled");
    assert!(!filled.text.is_empty());
}

#[test]
fn a_settings_notice_stands_in_the_region_as_an_alert_with_its_dismiss_by_key() {
    let en = Locale::En;
    let mut dom = mount("status.ready", false);
    let mut notices = handles().notices;
    notices.write().push(notice("one", "First words"));
    settle(&mut dom);
    notices.write().push(notice("two", "Second words"));
    settle(&mut dom);
    let found: Vec<Rendered> = rows(&dom)
        .into_iter()
        .filter(|r| kind(r) == "settings")
        .collect();
    assert_eq!(found.len(), 2);
    for r in &found {
        assert_eq!(r.attr("role"), Some("alert"), "{r:?}");
    }
    let buttons = buttons_in_region(&dom);
    assert!(
        buttons
            .iter()
            .all(|b| b.text == t(en, "settings.notice.dismiss")),
        "{buttons:?}"
    );
    // The second row's button dismisses the second notice, whatever came or went meanwhile.
    let order_now = texts_of_region(&dom);
    let at_two = order_now.find("Second words").unwrap();
    let at_one = order_now.find("First words").unwrap();
    assert!(at_two < at_one, "newest first: {order_now}");
    click(&mut dom, buttons[0].id.unwrap());
    settle(&mut dom);
    assert_eq!(
        DISMISSED.with(|d| d.borrow().clone()),
        vec!["two".to_string()]
    );
    assert!(!texts_of_region(&dom).contains("Second words"));
    assert!(texts_of_region(&dom).contains("First words"));
}

/// The region's order: what came last is first, in the page as it is to the eye.
#[test]
fn every_kind_together_stand_newest_first() {
    let mut dom = mount("status.ready", false);
    // 1. A settings notice (the oldest), 2. a structure change, 3. a failed save (the newest).
    let mut notices = handles().notices;
    notices.write().push(notice("old", "Old settings words"));
    settle(&mut dom);
    let mut session = handles().session;
    let snapshot = session.peek().current_snapshot().unwrap();
    session
        .write()
        .commit_focused_body(&snapshot, "<!--".to_string())
        .unwrap();
    settle(&mut dom);
    let mut status = handles().status;
    status.set("error.save_failed".into());
    settle(&mut dom);
    assert_eq!(kinds(&dom), vec!["waiting", "structure", "settings"]);
    // A newer settings notice goes above them all; the others do not move.
    notices.write().push(notice("new", "New settings words"));
    settle(&mut dom);
    assert_eq!(
        kinds(&dom),
        vec!["settings", "waiting", "structure", "settings"]
    );
    let text = texts_of_region(&dom);
    assert!(text.find("New settings words").unwrap() < text.find("Old settings words").unwrap());
    // A routine message does not move or replace any of them.
    status.set("status.ready".into());
    settle(&mut dom);
    assert_eq!(
        kinds(&dom),
        vec!["settings", "waiting", "structure", "settings"]
    );
}

#[test]
fn a_message_that_waits_is_not_announced_again_by_what_comes_after_it() {
    // The routine line is a region of its own: a refused key is announced there, and the waiting message stays where it is.
    let mut dom = mount("error.save_failed", false);
    let mut status = handles().status;
    status.set("palette.why.nowhere_back".into());
    settle(&mut dom);
    let routine = with_class(&dom, "status-routine").expect("the routine line");
    assert_eq!(routine.attr("aria-live"), Some("polite"));
    assert_eq!(routine.text, t(Locale::En, "palette.why.nowhere_back"));
    let waiting = with_class(&dom, "status-error").expect("still there");
    assert_eq!(waiting.attr("aria-live"), Some("assertive"));
}

#[test]
fn without_a_provider_a_region_shows_nothing_and_does_not_fail() {
    fn alone() -> Element {
        rsx! { MessageRegion {} }
    }
    let mut dom = VirtualDom::new(alone);
    dom.rebuild_in_place();
    assert!(elements_in(&dom).is_empty());
}

// ── the region is in every pane, once, and the old places are gone ──────────────

fn source(path: &str) -> String {
    let full = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    crate::source_scan::read_source(full)
}

fn code_of(path: &str) -> String {
    crate::source_scan::production_code(&source(path))
        .into_iter()
        .map(|(_, l)| l)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn every_page_of_the_writing_area_holds_the_region_once_in_each_of_its_columns() {
    // (file, how many columns the file draws, which is how many `main` elements it opens)
    for (path, columns) in [
        ("src/focused_content_pane.rs", 3),
        ("src/overview_pane.rs", 1),
        ("src/raw_source.rs", 1),
        ("src/unreadable.rs", 1),
    ] {
        let code = code_of(path);
        let mains = code.matches("main {").count();
        let regions = code.matches("MessageRegion {}").count();
        assert_eq!(mains, columns, "{path}: its columns");
        assert_eq!(regions, columns, "{path}: the region in each column");
    }
}

#[test]
fn the_region_is_under_the_breadcrumb_where_there_is_one() {
    let code = code_of("src/focused_content_pane.rs");
    for (at, _) in code.match_indices("Breadcrumb { session, locale, draft, status }") {
        let after = &code[at..];
        let region = after.find("MessageRegion {}").expect("a region after it");
        let title = after
            .find("StructuredFocusView")
            .unwrap_or(usize::MAX)
            .min(after.find("h1 {").unwrap_or(usize::MAX));
        assert!(
            region < title,
            "the region is before the page's own content"
        );
    }
}

#[test]
fn the_status_bar_does_not_hold_what_waits_and_the_old_places_are_gone() {
    let bar = code_of("src/status_bar.rs");
    for gone in [
        "structure-notice",
        "status-error",
        "status-attention",
        "status-action",
        "on_save_as",
        "structure_change",
    ] {
        assert!(!bar.contains(gone), "status_bar.rs still has `{gone}`");
    }
    let banner = code_of("src/notice_banner.rs");
    assert!(
        !banner.contains("NoticeBanner"),
        "the banner under the toolbar is gone"
    );
    let app = code_of("../app/src/shell/app.rs");
    assert!(!app.contains("NoticeBanner"));
    assert!(app.contains("MessageProvider {"));
    assert!(
        app.contains("MessageRegion {}"),
        "the welcome page has the region too"
    );
}
