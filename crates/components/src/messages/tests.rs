//! RFC-080 §15.1 item 4, §15.9: every message that waits stands in one region beside the work, newest first, each with its
//! Dismiss, its action, its role and its announcement; the status bar keeps the routine line.

use std::cell::{Cell, RefCell};

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::{Locale, Piece, t};

use super::{newest_first, remember, tell};
use crate::notice_banner::NoticeLine;
use crate::test_keys::click;
use crate::test_texts::{Rendered, elements_in};
use crate::{MessageProvider, MessageRegion, Spoken, StatusBar};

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

/// Renders until nothing is queued: the effects (the order the messages are remembered in, what the announcer says) run in between.
fn settle(dom: &mut VirtualDom) {
    use std::future::Future;
    use std::task::{Context, Poll, Waker};
    for _ in 0..12 {
        let ready = {
            let mut waiting = std::pin::pin!(dom.wait_for_work());
            matches!(
                waiting
                    .as_mut()
                    .poll(&mut Context::from_waker(Waker::noop())),
                Poll::Ready(())
            )
        };
        dom.render_immediate(&mut NoOpMutations);
        if !ready {
            return;
        }
    }
    panic!("the messages did not settle: an effect is re-triggering itself");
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

/// The announcer: how many words each of its two regions holds, and what it holds, in the order it stands (RFC-080 §15.10). It is after the
/// page's own content, so its texts are the last of the page's.
struct Announced {
    alerts: Vec<String>,
    statuses: Vec<String>,
    /// The two regions, as the page has them.
    regions: (Rendered, Rendered),
}

fn announced(dom: &VirtualDom) -> Announced {
    let all = elements_in(dom);
    let at = all
        .iter()
        .position(|e| e.attr("class") == Some("announcer"))
        .expect("the announcer is in the page");
    let alert = at + 1;
    assert_eq!(all[alert].attr("role"), Some("alert"));
    let status = all[alert + 1..]
        .iter()
        .position(|e| e.attr("role") == Some("status"))
        .map(|i| alert + 1 + i)
        .expect("its status region");
    let alerts = status - alert - 1;
    let statuses = all[status + 1..]
        .iter()
        .take_while(|e| e.tag == "p")
        .count();
    assert!(all[alert + 1..status].iter().all(|e| e.tag == "p"));
    let texts = crate::test_texts::texts_in(dom);
    let words = &texts[texts.len() - alerts - statuses..];
    Announced {
        alerts: words[..alerts].to_vec(),
        statuses: words[alerts..].to_vec(),
        regions: (all[alert].clone(), all[status].clone()),
    }
}

/// An element of the region (not of the announcer) is not a live region: a row comes and goes with the view.
fn assert_not_live(row: &Rendered) {
    for name in ["aria-live", "aria-atomic", "role"] {
        assert_eq!(row.attr(name), None, "{name} on {row:?}");
    }
}

/// The first element of the region with this class, and its text.
fn with_class(dom: &VirtualDom, class: &str) -> Option<Rendered> {
    elements_in(dom)
        .into_iter()
        .find(|e| e.attr("class") == Some(class))
}

#[test]
fn a_failed_save_stands_in_the_region_with_save_as_and_dismiss_and_is_announced_by_the_announcer_not_by_its_row()
 {
    let en = Locale::En;
    let dom = mount("error.save_failed", false);
    let region = texts_of_region(&dom);
    assert!(region.contains(t(en, "error.save_failed")), "{region}");
    // The row is plain: it comes and goes with the view, and says nothing by itself (RFC-080 §15.10).
    let row = with_class(&dom, "status-error").expect("the error");
    assert_not_live(&row);
    // The announcer says it once, as an alert (it interrupts), and says nothing polite.
    let said = announced(&dom);
    assert_eq!(said.alerts, vec![t(en, "error.save_failed").to_string()]);
    assert!(said.statuses.is_empty());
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
    let row = with_class(&dom, "status-attention").expect("the unconfirmed save");
    assert_not_live(&row);
    assert!(
        row.text.contains(t(en, "status.saved_unconfirmed")),
        "{}",
        row.text
    );
    assert_eq!(
        announced(&dom).alerts,
        vec![t(en, "status.saved_unconfirmed").to_string()],
        "it interrupts, as it did"
    );
    let buttons = buttons_in_region(&dom);
    assert_eq!(buttons.len(), 1);
    assert_eq!(buttons[0].text, t(en, "status.dismiss"));
    click(&mut dom, buttons[0].id.unwrap());
    settle(&mut dom);
    assert!(with_class(&dom, "status-attention").is_none());
    assert!(
        announced(&dom).alerts.is_empty(),
        "its words go with the message"
    );
}

#[test]
fn the_structure_notice_stands_in_the_region_with_dismiss_and_is_announced_politely_by_the_announcer()
 {
    let en = Locale::En;
    let mut dom = mount("status.ready", true);
    let all = elements_in(&dom);
    let row = all
        .iter()
        .find(|e| e.attr("class") == Some("structure-notice"))
        .expect("the structure notice");
    assert_not_live(row);
    let said = announced(&dom);
    assert!(
        said.alerts.is_empty(),
        "it waits its turn: it does not interrupt"
    );
    assert_eq!(said.statuses.len(), 1, "{:?}", said.statuses);
    assert!(!said.statuses[0].is_empty());
    let buttons = buttons_in_region(&dom);
    assert_eq!(buttons.len(), 1);
    assert_eq!(buttons[0].text, t(en, "status.dismiss"));
    click(&mut dom, buttons[0].id.unwrap());
    settle(&mut dom);
    assert!(!handles().session.peek().structure_change().is_some());
    assert!(buttons_in_region(&dom).is_empty());
    assert!(announced(&dom).statuses.is_empty());
}

#[test]
fn the_announcer_is_in_the_page_before_any_message_and_a_message_is_an_addition_to_it() {
    // A live region inserted already filled is not reliably announced (RFC-071): the two regions are there, empty, and a message is
    // one element added to one of them. They are the same two elements before and after.
    let mut dom = mount("status.ready", false);
    let before = announced(&dom);
    assert!(before.alerts.is_empty() && before.statuses.is_empty());
    assert_eq!(before.regions.0.attr("role"), Some("alert"));
    assert_eq!(before.regions.1.attr("role"), Some("status"));
    // Both say only what is added, so that one arrival is one announcement and the words already there are not read again.
    for region in [&before.regions.0, &before.regions.1] {
        assert_eq!(region.attr("aria-atomic"), Some("false"));
        assert_eq!(region.attr("aria-relevant"), Some("additions text"));
    }
    let mut session = handles().session;
    let snapshot = session.peek().current_snapshot().unwrap();
    session
        .write()
        .commit_focused_body(&snapshot, "<!--".to_string())
        .unwrap();
    settle(&mut dom);
    let after = announced(&dom);
    assert_eq!(after.statuses.len(), 1);
    assert_eq!(after.regions.0.attr("role"), Some("alert"));
    assert_eq!(after.regions.1.attr("role"), Some("status"));
}

#[test]
fn a_message_is_said_once_when_it_arrives_and_not_again_when_the_view_changes() {
    // The panes, and with them the region, come and go as the view changes. What is said does not: the announcer is not in a pane.
    fn changing() -> Element {
        let shown = use_signal(|| true);
        HOLD.with(|h| h.set(Some(shown)));
        let (key, _) = SETUP.with(|s| s.borrow().clone());
        let session = use_signal(EditorSession::new_empty);
        let status = use_signal(|| key.clone());
        let notices: Signal<Vec<NoticeLine>> = use_signal(|| vec![notice("n", "Settings words")]);
        let locale = Signal::new(Locale::En);
        rsx! {
            MessageProvider {
                session, locale, status, notices,
                on_dismiss_notice: move |_key: String| {},
                on_save_as: move |()| {},
                if shown() {
                    MessageRegion {}
                }
            }
        }
    }
    thread_local! { static HOLD: Cell<Option<Signal<bool>>> = const { Cell::new(None) }; }
    SETUP.with(|s| *s.borrow_mut() = ("error.save_failed".to_string(), false));
    let mut dom = VirtualDom::new(changing);
    dom.rebuild_in_place();
    settle(&mut dom);
    let first = announced(&dom);
    assert_eq!(
        first.alerts.len(),
        2,
        "the failed save and the settings notice: {:?}",
        first.alerts
    );
    // The view changes: the region goes, and comes back (the next pane has its own).
    let mut shown = HOLD.with(Cell::get).expect("the switch");
    shown.set(false);
    settle(&mut dom);
    let has_region = |dom: &VirtualDom| {
        elements_in(dom)
            .iter()
            .any(|e| e.attr("class") == Some("message-region"))
    };
    assert!(!has_region(&dom), "the region went with the view");
    assert_eq!(
        announced(&dom).alerts,
        first.alerts,
        "nothing was said or unsaid by the view going"
    );
    shown.set(true);
    settle(&mut dom);
    assert!(has_region(&dom), "the region is back");
    assert_eq!(
        announced(&dom).alerts,
        first.alerts,
        "nothing is said when the view comes back: the same two, once"
    );
}

#[test]
fn the_shell_is_told_once_for_each_arrival_and_not_when_the_view_changes() {
    // RFC-080 §15.11: what the shell says from outside the page is each arrival once, with its politeness, and nothing for a view that changes.
    thread_local! {
        static TOLD: RefCell<Vec<Spoken>> = const { RefCell::new(Vec::new()) };
        static SWITCH: Cell<Option<Signal<bool>>> = const { Cell::new(None) };
        static NOTICES: Cell<Option<Signal<Vec<NoticeLine>>>> = const { Cell::new(None) };
    }
    fn changing() -> Element {
        let shown = use_signal(|| true);
        SWITCH.with(|h| h.set(Some(shown)));
        let session = use_signal(EditorSession::new_empty);
        let status = use_signal(|| "error.save_failed".to_string());
        let notices: Signal<Vec<NoticeLine>> = use_signal(Vec::new);
        NOTICES.with(|h| h.set(Some(notices)));
        let locale = Signal::new(Locale::En);
        rsx! {
            MessageProvider {
                session, locale, status, notices,
                on_dismiss_notice: move |_key: String| {},
                on_save_as: move |()| {},
                on_said: move |spoken: Spoken| TOLD.with(|t| t.borrow_mut().push(spoken)),
                if shown() {
                    MessageRegion {}
                }
            }
        }
    }
    let mut dom = VirtualDom::new(changing);
    dom.rebuild_in_place();
    settle(&mut dom);
    let told = || TOLD.with(|t| t.borrow().clone());
    let first = told();
    assert_eq!(first.len(), 1, "the failed save, once: {first:?}");
    assert!(first[0].assertive, "a failed save interrupts");
    assert!(
        first[0].words.contains("couldn't save here"),
        "its words, as plain text: {:?}",
        first[0].words
    );
    // The view goes and comes back: nothing more is told.
    let mut shown = SWITCH.with(Cell::get).expect("the switch");
    shown.set(false);
    settle(&mut dom);
    shown.set(true);
    settle(&mut dom);
    assert_eq!(told(), first, "a view that changes tells nothing");
    // A message that arrives later is told, once, on its own; the one that was there is not told again.
    let mut notices = NOTICES.with(Cell::get).expect("the notices");
    notices.set(vec![notice("n", "Settings words")]);
    settle(&mut dom);
    settle(&mut dom);
    let after = told();
    assert_eq!(after.len(), 2, "the settings notice, once: {after:?}");
    assert_eq!(after[1].words, "Settings words");
    assert!(after[1].assertive);
}

// ── said when it can be heard (RFC-080 §15.12) ─────────────────────────────────

fn spoken(words: &str) -> Spoken {
    Spoken {
        words: words.to_string(),
        assertive: true,
    }
}

#[test]
fn what_arrives_while_the_window_is_not_active_waits_and_is_told_when_it_is_and_only_if_it_still_stands()
 {
    let (a, b) = (
        ("w:a".to_string(), spoken("A")),
        ("w:b".to_string(), spoken("B")),
    );
    // Not active: nothing is told, what arrives waits (in the order it came).
    let (told, waiting) = tell(false, &[], vec![a.clone()], &ids(&["w:a"]));
    assert!(told.is_empty());
    assert_eq!(waiting, vec![a.clone()]);
    let (told, waiting) = tell(false, &waiting, vec![b.clone()], &ids(&["w:a", "w:b"]));
    assert!(told.is_empty());
    assert_eq!(waiting, vec![a.clone(), b.clone()]);
    // Active: what waited and still stands is told, in order, once; nothing waits any more.
    let (told, waiting) = tell(true, &waiting, vec![], &ids(&["w:a", "w:b"]));
    assert_eq!(told, vec![spoken("A"), spoken("B")]);
    assert!(waiting.is_empty());
    // One that was dismissed before the window became active is never told.
    let (told, waiting) = tell(true, &[a.clone(), b.clone()], vec![], &ids(&["w:b"]));
    assert_eq!(told, vec![spoken("B")]);
    assert!(waiting.is_empty());
    // Active, a message that arrives is told at once and never waits.
    let (told, waiting) = tell(true, &[], vec![a], &ids(&["w:a"]));
    assert_eq!(told, vec![spoken("A")]);
    assert!(waiting.is_empty());
}

thread_local! {
    static HEARD: RefCell<Vec<Spoken>> = const { RefCell::new(Vec::new()) };
    static ACTIVE: Cell<Option<Signal<bool>>> = const { Cell::new(None) };
    static NOTICE_LIST: Cell<Option<Signal<Vec<NoticeLine>>>> = const { Cell::new(None) };
    static START_ACTIVE: Cell<bool> = const { Cell::new(true) };
    static START_STATUS: RefCell<String> = const { RefCell::new(String::new()) };
}

/// A page whose window can be active or not, that records what the shell is told.
fn windowed() -> Element {
    let active = use_signal(|| START_ACTIVE.with(Cell::get));
    ACTIVE.with(|c| c.set(Some(active)));
    let status = use_signal(|| START_STATUS.with(|s| s.borrow().clone()));
    let session = use_signal(EditorSession::new_empty);
    let notices: Signal<Vec<NoticeLine>> = use_signal(Vec::new);
    NOTICE_LIST.with(|c| c.set(Some(notices)));
    let locale = Signal::new(Locale::En);
    rsx! {
        MessageProvider {
            session, locale, status, notices,
            on_dismiss_notice: move |_key: String| {},
            on_save_as: move |()| {},
            on_said: move |s: Spoken| HEARD.with(|h| h.borrow_mut().push(s)),
            active: Some(ReadSignal::from(active)),
            MessageRegion {}
            StatusBar { session, locale, status, draft: Signal::new(String::new()) }
        }
    }
}

fn heard() -> Vec<Spoken> {
    HEARD.with(|h| h.borrow().clone())
}

fn windowed_dom(active_at_start: bool, status: &str) -> VirtualDom {
    HEARD.with(|h| h.borrow_mut().clear());
    START_ACTIVE.with(|c| c.set(active_at_start));
    START_STATUS.with(|s| *s.borrow_mut() = status.to_string());
    let mut dom = VirtualDom::new(windowed);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

#[test]
fn a_message_that_arrives_while_the_window_is_not_active_is_told_once_when_it_becomes_active() {
    // The start-up case and the away case are one rule: it is there when the window is first drawn, or arrives later, and nobody can hear it yet.
    let mut dom = windowed_dom(false, "error.save_failed");
    assert!(
        heard().is_empty(),
        "nothing is told to a window nobody is in"
    );
    let mut active = ACTIVE.with(Cell::get).expect("the window's activity");
    active.set(true);
    settle(&mut dom);
    assert_eq!(
        heard().len(),
        1,
        "told when the window becomes active: {:?}",
        heard()
    );
    assert!(heard()[0].words.contains("couldn't save here"));
    // The window goes away and comes back: it is not told again.
    active.set(false);
    settle(&mut dom);
    active.set(true);
    settle(&mut dom);
    assert_eq!(heard().len(), 1, "never told twice: {:?}", heard());
}

#[test]
fn a_message_dismissed_before_the_window_became_active_is_never_told() {
    let mut dom = windowed_dom(false, "error.save_failed");
    assert!(heard().is_empty());
    // Dismissed, as a person does it: it no longer stands.
    let buttons = buttons_in_region(&dom);
    click(&mut dom, buttons[1].id.expect("Dismiss has a listener"));
    settle(&mut dom);
    let mut active = ACTIVE.with(Cell::get).expect("the window's activity");
    active.set(true);
    settle(&mut dom);
    assert!(heard().is_empty(), "it was gone: {:?}", heard());
}

#[test]
fn a_message_that_arrives_while_the_window_is_active_is_told_at_once_and_not_again_when_it_next_becomes_active()
 {
    let mut dom = windowed_dom(true, "error.save_failed");
    assert_eq!(heard().len(), 1, "told at once: {:?}", heard());
    let mut active = ACTIVE.with(Cell::get).expect("the window's activity");
    active.set(false);
    settle(&mut dom);
    active.set(true);
    settle(&mut dom);
    assert_eq!(
        heard().len(),
        1,
        "said while the window was active, so never again: {:?}",
        heard()
    );
    // A notice that arrives while the window is away waits for its return, once, and the first is still not told again.
    active.set(false);
    settle(&mut dom);
    let mut notices = NOTICE_LIST.with(Cell::get).expect("the notices");
    notices.set(vec![notice("n", "Settings words")]);
    settle(&mut dom);
    assert_eq!(heard().len(), 1, "the notice waits: {:?}", heard());
    active.set(true);
    settle(&mut dom);
    let all = heard();
    assert_eq!(all.len(), 2, "the notice, once: {all:?}");
    assert_eq!(all[1].words, "Settings words");
}

#[test]
fn what_arrives_is_numbered_from_where_the_last_left_off_and_what_is_known_is_not_an_arrival() {
    use super::{Message, arrivals};
    let en = Locale::En;
    let a = Message::Waiting {
        key: "error.save_failed".into(),
    };
    let b = Message::Settings(notice("n", "Words"));
    // Two arrive together: the one the sources list first is first, numbered in that order.
    let said = arrivals(&[a.clone(), b.clone()], &[], en, 7);
    assert_eq!(said.iter().map(|s| s.n).collect::<Vec<_>>(), vec![7, 8]);
    assert!(said.iter().all(|s| s.assertive));
    // What was there is not an arrival; what is new is, and takes the next number.
    let said = arrivals(&[a.clone(), b.clone()], &[a.id()], en, 9);
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].id, b.id());
    assert_eq!(said[0].n, 9);
    // The same words arriving again are a new element (a new number), so that they are said again.
    let again = arrivals(std::slice::from_ref(&a), &[], en, 10);
    assert_eq!(again[0].n, 10);
    // The structure notice waits its turn; its sentences are one message.
    let s = Message::Structure {
        sentences: vec!["One.".into(), "Two.".into()],
    };
    let said = arrivals(&[s], &[], en, 1);
    assert!(!said[0].assertive);
    assert_eq!(said[0].pieces, vec![Piece::Words("One. Two.".into())]);
}

#[test]
fn a_settings_notice_stands_in_the_region_with_its_dismiss_by_key_and_is_an_alert_of_the_announcer()
{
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
        assert_not_live(r);
    }
    // Each arrival said once, in the order they came.
    assert_eq!(
        announced(&dom).alerts,
        vec!["First words".to_string(), "Second words".to_string()]
    );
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
    assert_eq!(
        announced(&dom).alerts,
        vec!["First words".to_string()],
        "a dismissed notice's words go with it"
    );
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
    // The routine line is a region of its own: a refused key is announced there, and the waiting message stays where it is, and the
    // announcer is not touched by it.
    let mut dom = mount("error.save_failed", false);
    let said = announced(&dom).alerts;
    let mut status = handles().status;
    status.set("palette.why.nowhere_back".into());
    settle(&mut dom);
    let routine = with_class(&dom, "status-routine").expect("the routine line");
    assert_eq!(routine.attr("aria-live"), Some("polite"));
    assert_eq!(routine.text, t(Locale::En, "palette.why.nowhere_back"));
    let waiting = with_class(&dom, "status-error").expect("still there");
    assert_not_live(&waiting);
    assert_eq!(announced(&dom).alerts, said, "once, when it arrived");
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

// ── the two things a render cannot see: the page's script, and the announcer being out of sight yet in the page ──────

#[test]
fn the_provider_starts_the_script_that_says_where_the_region_ends_and_keys_each_arrival_by_its_number()
 {
    let code = code_of("src/messages.rs");
    assert!(
        code.contains("document::eval(MESSAGE_ROOM_SCRIPT)"),
        "the panel starts where the region ends: the page is told how far down that is (RFC-080 §15.10)"
    );
    assert_eq!(
        code.matches("p { key: \"{s.n}\"").count(),
        2,
        "each arrival is its own element in the announcer, so the same words arriving again are said again"
    );
    // The page's script reads and writes the one name the style sheet reads.
    let script = source("src/message_room.js");
    let css = source("../app/assets/style.css");
    assert!(script.contains("'--message-room'"));
    assert!(css.contains("inset-block-start: var(--message-room, 0rem)"));
    assert!(
        script.contains("'.body > main .message-region'"),
        "the region it measures is the one the columns hold"
    );
}

#[test]
fn the_announcer_is_out_of_sight_and_not_out_of_the_page() {
    // A region that is not drawn is not announced: `display: none` and `visibility: hidden` take it out of the accessibility tree.
    let css = source("../app/assets/style.css");
    let at = css.find(".announcer {").expect("the announcer's rule");
    let rule = &css[at..at + css[at..].find('}').unwrap()];
    for forbidden in ["display: none", "visibility: hidden", "opacity: 0"] {
        assert!(
            !rule.contains(forbidden),
            "the announcer's rule has `{forbidden}`"
        );
    }
    for needed in [
        "position: absolute",
        "overflow: hidden",
        "clip-path: inset(50%)",
    ] {
        assert!(
            rule.contains(needed),
            "the announcer's rule lacks `{needed}`"
        );
    }
}
