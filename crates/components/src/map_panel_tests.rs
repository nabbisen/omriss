//! RFC-080 §15.1 item 3, level 2: the Document Map as a panel in a narrow window, as the component draws and wires it.
//!
//! The shell's rules (what opens and closes it, what is never saved, where the keyboard goes) are `dispatch/tests/map_panel.rs`; here is
//! what the panel itself does: it is a labelled `complementary` region, it has its own visible Close, Esc and opening a section tell the
//! shell to close it (and nothing a drag or a row menu is doing does), the strip tells the shell it was pressed and takes the keyboard back
//! after a close, and in a window that is not narrow it is the map it was.

use std::cell::{Cell, RefCell};

use dioxus::prelude::*;
use keyboard_types::{Code, Modifiers};
use omriss_core::DocumentFormat;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{EditorSession, FileTextProfile};

use crate::source_scan::source_of;
use crate::test_keys::{click, send, settle};
use crate::test_texts::{Rendered, elements_in};
use crate::{DocumentMapPane, DocumentSurfaces, PanelClose};

const DOCUMENT: &str = "# One\n\na\n\n# Two\n\nb\n\n## Inner\n\nd\n\n# Three\n\nc\n";

thread_local! {
    static CLOSED: RefCell<Vec<PanelClose>> = const { RefCell::new(Vec::new()) };
    static OPENED_FROM_STRIP: Cell<u32> = const { Cell::new(0) };
    static TOGGLED: Cell<u32> = const { Cell::new(0) };
    static SETUP: Cell<(bool, bool, u32, bool)> = const { Cell::new((true, true, 0, false)) };
    static LOCALE: Cell<Locale> = const { Cell::new(Locale::En) };
}

/// `narrow`, `visible`, `strip_take`, then whether the document is open (the page is the pane inside the body, as the shell draws it).
fn page() -> Element {
    let (narrow, visible, strip_take, _) = SETUP.with(Cell::get);
    let session = use_signal(|| {
        EditorSession::open_detected(
            DOCUMENT.to_string(),
            None,
            FileTextProfile::detect(DOCUMENT, false),
            DocumentFormat::Markdown,
        )
        .unwrap()
    });
    let locale = use_signal(|| LOCALE.get());
    let draft = use_signal(String::new);
    let status = use_signal(String::new);
    let request = use_signal(|| None);
    let focus_claim = use_signal(|| false);
    rsx! {
        div {
            class: "app",
            DocumentSurfaces {
                class: if narrow { "body map-hidden narrow" } else { "body" },
                session, draft, status,
                DocumentMapPane {
                    session, locale, draft, status, request,
                    visible, narrow, strip_take,
                    on_toggle: move |()| TOGGLED.with(|t| t.set(t.get() + 1)),
                    focus_claim,
                    on_open_from_strip: move |()| OPENED_FROM_STRIP.with(|t| t.set(t.get() + 1)),
                    on_close_panel: move |why| CLOSED.with(|c| c.borrow_mut().push(why)),
                }
            }
        }
    }
}

fn mounted(narrow: bool, visible: bool, strip_take: u32, locale: Locale) -> VirtualDom {
    CLOSED.with(|c| c.borrow_mut().clear());
    OPENED_FROM_STRIP.with(|t| t.set(0));
    TOGGLED.with(|t| t.set(0));
    SETUP.with(|s| s.set((narrow, visible, strip_take, false)));
    LOCALE.with(|l| l.set(locale));
    let mut dom = VirtualDom::new(page);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

fn with_class<'a>(all: &'a [Rendered], class: &str) -> Vec<&'a Rendered> {
    all.iter()
        .filter(|e| {
            e.attr("class")
                .is_some_and(|c| c.split_whitespace().any(|c| c == class))
        })
        .collect()
}

fn closed() -> Vec<PanelClose> {
    CLOSED.with(|c| c.borrow().clone())
}

/// An open panel is the map's own landmark (an `aside`, labelled), a `complementary` region and not a dialog: nothing in it traps the keyboard
/// or says it is modal. It has the class that lets it overlay the Writing Area, and its own Close with its word, in both languages.
#[test]
fn an_open_panel_is_a_labelled_complementary_region_with_its_own_visible_close() {
    for locale in [Locale::En, Locale::Ja] {
        let dom = mounted(true, true, 0, locale);
        let all = elements_in(&dom);
        let panel = with_class(&all, "as-panel");
        assert_eq!(panel.len(), 1, "{locale:?}");
        let panel = panel[0];
        assert_eq!(
            panel.tag, "aside",
            "{locale:?}: the landmark that is complementary"
        );
        assert_eq!(
            panel.attr("aria-label"),
            Some(t(locale, "aria.document_map")),
            "{locale:?}"
        );
        for not in ["role", "aria-modal"] {
            assert_eq!(
                panel.attr(not),
                None,
                "{locale:?}: a side panel, not a dialog ({not})"
            );
        }
        // The Close: its word is shown (not only its label), and it is named for what it does.
        let close = with_class(&all, "document-map-hide");
        assert_eq!(close.len(), 1, "{locale:?}");
        assert_eq!(
            close[0].attr("aria-label"),
            Some(t(locale, "document_map.close")),
            "{locale:?}"
        );
        assert!(
            close[0]
                .text
                .contains(t(locale, "document_map.close_short")),
            "{locale:?}: the word Close is on the button: {:?}",
            close[0].text
        );
        assert!(
            !close[0].text.contains(t(locale, "document_map.hide_short")),
            "{locale:?}: and not the word Hide, which is what a column says"
        );
    }
}

/// A panel that opens takes the keyboard, onto the current row, however it was opened: the claim is on the element when it is added to the
/// page (the page's script takes it then; a claim made after the render is a frame too late). A column does not claim: only its strip does.
#[test]
fn a_panel_that_opens_claims_the_keyboard_as_it_is_added_and_a_column_does_not() {
    for (narrow, claims) in [(true, Some("true")), (false, None)] {
        let dom = mounted(narrow, true, 0, Locale::En);
        let all = elements_in(&dom);
        let pane = with_class(&all, "document-map-pane");
        assert_eq!(pane.len(), 1, "narrow {narrow}");
        assert_eq!(pane[0].attr("data-focus-claim"), claims, "narrow {narrow}");
    }
}

/// In a window that is not narrow the map is the column it was, with its Hide.
#[test]
fn in_a_wide_window_the_map_is_the_column_it_was() {
    let dom = mounted(false, true, 0, Locale::En);
    let all = elements_in(&dom);
    assert!(with_class(&all, "as-panel").is_empty());
    assert_eq!(with_class(&all, "document-map-pane").len(), 1);
    let hide = with_class(&all, "document-map-hide");
    assert!(
        hide[0]
            .text
            .contains(t(Locale::En, "document_map.hide_short")),
        "{:?}",
        hide[0].text
    );
}

/// A press on the strip of a narrow window opens the panel from it (and is not a toggle, which would be remembered); in a wide one it is
/// the toggle it was.
#[test]
fn the_strip_opens_the_panel_in_a_narrow_window_and_toggles_in_a_wide_one() {
    for (narrow, from_strip, toggled) in [(true, 1, 0), (false, 0, 1)] {
        let mut dom = mounted(narrow, false, 0, Locale::En);
        let all = elements_in(&dom);
        let strip = with_class(&all, "map-strip");
        assert_eq!(strip.len(), 1, "narrow {narrow}");
        click(&mut dom, strip[0].id.expect("the strip"));
        assert_eq!(
            OPENED_FROM_STRIP.with(Cell::get),
            from_strip,
            "narrow {narrow}"
        );
        assert_eq!(TOGGLED.with(Cell::get), toggled, "narrow {narrow}");
    }
}

/// The strip takes the keyboard back after a panel opened from it is closed: it says so once the count is more than none, and not before.
#[test]
fn the_strip_takes_the_keyboard_back_only_after_a_close() {
    for (count, said) in [(0u32, None), (1, Some("1")), (4, Some("4"))] {
        let dom = mounted(true, false, count, Locale::En);
        let all = elements_in(&dom);
        let strip = with_class(&all, "map-strip");
        assert_eq!(strip[0].attr("data-focus-take"), said, "count {count}");
    }
}

/// Close tells the shell the panel was dismissed; the application's toggle is not what it calls (a toggle in a narrow window is the shell's
/// own and is held in `dispatch/tests/map_panel.rs`).
#[test]
fn its_close_dismisses_it() {
    let mut dom = mounted(true, true, 0, Locale::En);
    let all = elements_in(&dom);
    let close = with_class(&all, "document-map-hide")[0]
        .id
        .expect("the button");
    click(&mut dom, close);
    assert_eq!(closed(), [PanelClose::Dismissed]);
    assert_eq!(TOGGLED.with(Cell::get), 0);
}

/// Esc closes it when nothing inside has a use for the key, from the tree and from the panel's own header; and the key does not also reach
/// the application (Esc there is "up one level").
#[test]
fn esc_in_the_panel_closes_it_and_goes_no_further() {
    let mut dom = mounted(true, true, 0, Locale::En);
    let all = elements_in(&dom);
    let tree = with_class(&all, "document-map-tree")[0]
        .id
        .expect("the tree");
    let header = with_class(&all, "document-map-hide")[0]
        .id
        .expect("the button");
    for at in [tree, header] {
        CLOSED.with(|c| c.borrow_mut().clear());
        let default_still_to_happen = send(&mut dom, at, Code::Escape, Modifiers::empty());
        assert_eq!(closed(), [PanelClose::Dismissed], "Esc at {at:?}");
        assert!(
            !default_still_to_happen,
            "Esc at {at:?}: it is the panel's, not the browser's"
        );
    }
}

/// With a row's menu open, Esc is the menu's (it closes it), not the panel's: the panel stays. Then, with the menu gone, Esc closes the panel.
#[test]
fn esc_with_a_row_menu_open_does_not_close_the_panel() {
    let mut dom = mounted(true, true, 0, Locale::En);
    let all = elements_in(&dom);
    let button = with_class(&all, "row-menu-btn");
    assert!(!button.is_empty(), "the rows have their menu buttons");
    click(&mut dom, button[0].id.expect("a menu button"));
    let all = elements_in(&dom);
    assert!(!with_class(&all, "row-menu").is_empty(), "the menu is open");
    let tree = with_class(&all, "document-map-tree")[0]
        .id
        .expect("the tree");
    CLOSED.with(|c| c.borrow_mut().clear());
    send(&mut dom, tree, Code::Escape, Modifiers::empty());
    assert!(
        closed().is_empty(),
        "Esc with the menu open: {:?}",
        closed()
    );
}

/// And in a window that is not narrow it is not the panel's: the map keeps the keys it had.
#[test]
fn esc_in_a_wide_windows_map_closes_nothing() {
    let mut dom = mounted(false, true, 0, Locale::En);
    let all = elements_in(&dom);
    let header = with_class(&all, "document-map-hide")[0]
        .id
        .expect("the button");
    send(&mut dom, header, Code::Escape, Modifiers::empty());
    assert!(closed().is_empty());
}

/// Opening a section from the panel (a row's Enter) tells the shell that a section was opened, so that the panel gives way.
#[test]
fn opening_a_section_from_the_panel_closes_it() {
    let mut dom = mounted(true, true, 0, Locale::En);
    let all = elements_in(&dom);
    let tree = with_class(&all, "document-map-tree")[0]
        .id
        .expect("the tree");
    for code in [Code::ArrowDown, Code::Enter] {
        send(&mut dom, tree, code, Modifiers::empty());
    }
    assert!(
        closed().contains(&PanelClose::SectionOpened),
        "{:?}",
        closed()
    );
    // A wide window's map stays: opening a section there closes nothing.
    let mut dom = mounted(false, true, 0, Locale::En);
    let all = elements_in(&dom);
    let tree = with_class(&all, "document-map-tree")[0]
        .id
        .expect("the tree");
    for code in [Code::ArrowDown, Code::Enter] {
        send(&mut dom, tree, code, Modifiers::empty());
    }
    assert!(closed().is_empty(), "{:?}", closed());
}

/// A click on a row (the pointer's way to Enter) opens that section and closes the panel; in a wide window it closes nothing.
#[test]
fn a_click_on_a_row_opens_the_section_and_closes_the_panel() {
    for (narrow, want) in [(true, vec![PanelClose::SectionOpened]), (false, vec![])] {
        let mut dom = mounted(narrow, true, 0, Locale::En);
        let all = elements_in(&dom);
        let rows = with_class(&all, "dx-swdir-row");
        assert!(rows.len() >= 3, "{} rows", rows.len());
        click(&mut dom, rows[2].id.expect("a row"));
        assert_eq!(closed(), want, "narrow {narrow}");
    }
}

/// The page script that tells of a press outside is one constant, installed once, which names the panel and the strip as "inside" and
/// sends nothing when the panel is not on the screen. (What the shell does with it is in `dispatch/tests/map_panel.rs`.)
#[test]
fn the_script_that_hears_a_press_outside_is_the_panels_and_the_strips_own() {
    let source = source_of(include_str!("document_map_pane/outside_press.rs"));
    assert!(source.contains("const OUTSIDE_SCRIPT"));
    for needle in [
        "addEventListener('pointerdown'",
        "document.querySelector('.document-map-pane.as-panel')",
        "closest('.document-map-pane, .map-strip')",
        "dioxus.send('outside')",
    ] {
        assert!(source.contains(needle), "{needle}");
    }
    // Pressing outside never tells the shell while a drag is on (the drag's release is not a press, but its start is inside).
    assert!(source.contains("if drag.peek().is_none() {"));
}
