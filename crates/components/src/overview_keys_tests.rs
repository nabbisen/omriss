//! RFC-087 §9.4, level 2: the overview's Enter, Up and Down act on a card or on the
//! application root, and nowhere else.
//!
//! The page below is the shell's: a root with a `keydown` of its own, the wrapper, and
//! inside it the toolbar, the map, the Writing Area and the status bar. Keys are sent to
//! mounted elements and bubble as they do in the WebView. The root here does with the
//! overview's keys what the shell's does (`act_on_overview`), and writes down every key
//! that reached it.
//!
//! What is not run here is the WebView's own part: that Enter on a focused button clicks
//! it. What is checked is that nothing prevents it, and the GUI run presses it.

use std::cell::{Cell, RefCell};

use dioxus::dioxus_core::ElementId;
use dioxus::prelude::*;
use keyboard_types::{Code, Modifiers};
use omriss_core::DocumentFormat;
use omriss_ui::i18n::Locale;
use omriss_ui::{EditorSession, FileTextProfile, ViewMode};

use crate::overview_keys::overview_key_of;
use crate::source_scan::production_code;
use crate::test_keys::{press, send, settle};
use crate::test_texts::{Rendered, elements_in};
use crate::{
    DocumentMapPane, DocumentSurfaces, FocusedContentPane, OverviewKey, OverviewPane,
    RootKeysEndHere, StatusBar, Toolbar, act_on_overview, overview_key,
};

// ── The page ────────────────────────────────────────────────────────────────

thread_local! {
    static SESSION: Cell<Option<Signal<EditorSession>>> = const { Cell::new(None) };
    static SELECTED: Cell<Option<Signal<usize>>> = const { Cell::new(None) };
    static MAP: Cell<Option<Signal<bool>>> = const { Cell::new(None) };
    static PART: Cell<Option<Signal<Option<omriss_ui::Part>>>> = const { Cell::new(None) };
    static REACHED_ROOT: RefCell<Vec<Code>> = const { RefCell::new(Vec::new()) };
}

const THREE_SECTIONS: &str = "# One\n\na\n\n# Two\n\nb\n\n## Inner\n\nd\n\n# Three\n\nc\n";

fn page() -> Element {
    let session = use_signal(|| {
        EditorSession::open_detected(
            THREE_SECTIONS.to_string(),
            None,
            FileTextProfile::detect(THREE_SECTIONS, false),
            DocumentFormat::Markdown,
        )
        .unwrap()
    });
    let locale = use_signal(|| Locale::En);
    let draft = use_signal(String::new);
    let status = use_signal(String::new);
    let text_size = use_signal(|| omriss_ui::TextSize::NORMAL);
    let selected_card = use_signal(|| 0usize);
    let preview_open = use_signal(|| false);
    let request = use_signal(|| None);
    let mut map_visible = use_signal(|| true);
    let focus_claim = use_signal(|| false);
    let focus_part = use_signal(|| None::<omriss_ui::Part>);
    use_context_provider(|| crate::PartFocusLog(focus_part));
    PART.with(|p| p.set(Some(focus_part)));
    SESSION.with(|s| s.set(Some(session)));
    SELECTED.with(|s| s.set(Some(selected_card)));
    MAP.with(|s| s.set(Some(map_visible)));
    let overview = matches!(session.read().view_mode(), ViewMode::Outline);

    rsx! {
        div {
            class: "app",
            tabindex: 0,
            onkeydown: move |event| {
                REACHED_ROOT.with(|r| r.borrow_mut().push(event.code()));
                if let Some(key) = overview_key_of(&event.data()) {
                    act_on_overview(key, session, draft, status, selected_card);
                }
            },
            RootKeysEndHere {
                Toolbar {
                    session, locale, text_size, draft, status,
                    on_open: move |()| {},
                    on_save: move |()| {},
                    on_save_as: move |()| {},
                    search_available: true,
                    on_search: move |()| {},
                    on_settings: move |()| {},
                    on_open_recent: move |()| {},
                    on_quick_actions: move |()| {},
                }
                DocumentSurfaces {
                    class: "body", session, draft, status,
                    DocumentMapPane {
                        session, locale, draft, status, request,
                        visible: *map_visible.read(),
                        on_toggle: move |()| map_visible.toggle(),
                        focus_claim,
                    }
                    if overview {
                        OverviewPane { session, locale, draft, status, selected_card }
                    } else {
                        FocusedContentPane { session, locale, draft, status, preview_open }
                    }
                }
                StatusBar { session, locale, status, draft, on_save_as: move |()| {} }
            }
        }
    }
}

fn mounted() -> VirtualDom {
    REACHED_ROOT.with(|r| r.borrow_mut().clear());
    let mut dom = VirtualDom::new(page);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

fn with_class(dom: &VirtualDom, class: &str) -> Vec<Rendered> {
    elements_in(dom)
        .into_iter()
        .filter(|e| {
            e.attr("class")
                .is_some_and(|c| c.split_whitespace().any(|c| c == class))
        })
        .collect()
}

fn one(dom: &VirtualDom, class: &str) -> ElementId {
    let found = with_class(dom, class);
    assert_eq!(found.len(), 1, "{class}");
    found[0].id.unwrap_or_else(|| panic!("{class} has no id"))
}

fn cards(dom: &VirtualDom) -> Vec<ElementId> {
    with_class(dom, "overview-card")
        .iter()
        .map(|c| c.id.expect("a card has an id"))
        .collect()
}

fn in_overview(dom: &mut VirtualDom) -> bool {
    let session = SESSION.with(|s| s.get()).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || {
        matches!(session.peek().view_mode(), ViewMode::Outline)
    })
}

fn selected(dom: &mut VirtualDom) -> usize {
    let signal = SELECTED.with(|s| s.get()).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || *signal.peek())
}

/// The heading of the open section, if one is open.
fn open_title(dom: &VirtualDom) -> Option<String> {
    elements_in(dom)
        .into_iter()
        .find(|e| e.tag == "h1")
        .map(|e| e.text)
}

fn reached_root() -> Vec<Code> {
    REACHED_ROOT.with(|r| r.borrow().clone())
}

const KEYS: [Code; 3] = [Code::Enter, Code::ArrowUp, Code::ArrowDown];

// ── The tests ───────────────────────────────────────────────────────────────

/// Enter, Up and Down on every button of the page — each toolbar button, "« Hide", the
/// map's other buttons — and then on the strip: no card opens, the selection stays, the
/// root never hears of it, and the button's own action is not prevented. (A map row's
/// "⋯" has keys of its own: the test after this one.)
#[test]
fn the_overviews_keys_on_a_button_do_nothing_to_the_overview() {
    let mut dom = mounted();
    // Start from a selection that Up and Down would both move.
    let first = cards(&dom)[0];
    press(&mut dom, first, Code::ArrowDown);
    assert_eq!(selected(&mut dom), 1);

    let check = |dom: &mut VirtualDom, button: &Rendered| {
        let name = format!("{:?} {:?}", button.attr("class"), button.text);
        let id = button.id.unwrap_or_else(|| panic!("{name}: no id"));
        for code in KEYS {
            assert!(press(dom, id, code), "{name}: {code:?} was prevented");
            assert!(in_overview(dom), "{name}: {code:?} opened a card");
            assert_eq!(selected(dom), 1, "{name}: {code:?} moved the selection");
        }
    };

    let buttons: Vec<Rendered> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.tag == "button")
        .collect();
    // The toolbar's, which come first, by what they say.
    for words in [
        "Open…",
        "Save",
        "Save As…",
        "Undo",
        "Redo",
        "Back",
        "Forward",
    ] {
        assert!(buttons.iter().any(|b| b.text == words), "{words}");
    }
    for class in [
        "toolbar-icon-btn",
        "document-map-hide",
        "document-map-create-action",
    ] {
        assert!(
            buttons
                .iter()
                .any(|b| b.attr("class").is_some_and(|c| c.contains(class))),
            "{class}"
        );
    }
    for button in &buttons {
        if button.attr("class") != Some("row-menu-btn") {
            check(&mut dom, button);
        }
    }

    // The map hidden: the strip.
    let mut map = MAP.with(|s| s.get()).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || map.set(false));
    settle(&mut dom);
    let strip = with_class(&dom, "map-strip");
    assert_eq!(strip.len(), 1);
    check(&mut dom, &strip[0]);

    assert_eq!(reached_root(), [], "none of it reached the application");
}

/// A map row's "⋯" button sits in the map's tree: its Enter is its menu, and Up and Down
/// on it are the tree's. Neither is the overview's.
#[test]
fn the_rows_actions_button_keys_are_not_the_overviews() {
    for code in KEYS {
        let mut dom = mounted();
        let button = with_class(&dom, "row-menu-btn")[0].id.expect("an id");
        assert!(with_class(&dom, "row-menu").is_empty());
        press(&mut dom, button, code);
        assert_eq!(selected(&mut dom), 0, "{code:?}");
        assert_eq!(reached_root(), [], "{code:?}");
        if code == Code::Enter {
            assert_eq!(with_class(&dom, "row-menu").len(), 1, "its menu opened");
        }
    }
}

/// The cards' own keys: Down and Up move the selection by one, round the ends, and Enter
/// opens the selected card. Handled once, by the overview: the root does not hear them.
#[test]
fn on_a_card_the_keys_move_the_selection_and_enter_opens_it() {
    let mut dom = mounted();
    let card = cards(&dom)[0];
    for (code, now) in [
        (Code::ArrowDown, 1),
        (Code::ArrowDown, 2),
        (Code::ArrowDown, 0),
        (Code::ArrowUp, 2),
        (Code::ArrowUp, 1),
    ] {
        press(&mut dom, card, code);
        assert_eq!(selected(&mut dom), now, "{code:?}");
        assert!(in_overview(&mut dom));
    }
    let second = cards(&dom)[1];
    press(&mut dom, second, Code::Enter);
    assert!(!in_overview(&mut dom), "Enter on a card opens it");
    assert_eq!(open_title(&dom).as_deref(), Some("Two"));
    assert_eq!(reached_root(), []);
}

/// With focus on the root itself the keys reach it, and do the same.
#[test]
fn on_the_application_root_the_keys_act_too() {
    let mut dom = mounted();
    let root = one(&dom, "app");
    press(&mut dom, root, Code::ArrowDown);
    assert_eq!(selected(&mut dom), 1);
    press(&mut dom, root, Code::Enter);
    assert_eq!(open_title(&dom).as_deref(), Some("Two"));
    assert_eq!(reached_root(), [Code::ArrowDown, Code::Enter]);
    // A section is open now, and it has one inside it: the overview's keys are over.
    for code in KEYS {
        press(&mut dom, root, code);
        assert_eq!(open_title(&dom).as_deref(), Some("Two"), "{code:?}");
        assert_eq!(selected(&mut dom), 1, "{code:?}");
    }
}

/// Only these three, and only unmodified: every other key still goes from a button to
/// the application, which is where its shortcuts are.
#[test]
fn other_keys_still_reach_the_application_from_a_button() {
    let mut dom = mounted();
    let button = one(&dom, "document-map-hide");
    let others = [
        (Code::Escape, Modifiers::empty()),
        (Code::KeyS, Modifiers::CONTROL),
        (Code::Enter, Modifiers::CONTROL),
        (Code::ArrowUp, Modifiers::ALT),
        (Code::ArrowDown, Modifiers::SHIFT),
        (Code::Enter, Modifiers::META),
        (Code::ArrowLeft, Modifiers::ALT),
    ];
    for (code, held) in others {
        send(&mut dom, button, code, held);
    }
    assert_eq!(reached_root(), others.map(|(code, _)| code));
    for (code, held) in others {
        assert_eq!(
            overview_key(&crate::chord(code, "", held, false)),
            None,
            "{code:?}"
        );
    }
    let plain = |code| crate::chord(code, "", Modifiers::empty(), false);
    assert_eq!(overview_key(&plain(Code::Enter)), Some(OverviewKey::Open));
    assert_eq!(
        overview_key(&plain(Code::ArrowUp)),
        Some(OverviewKey::Previous)
    );
    assert_eq!(
        overview_key(&plain(Code::ArrowDown)),
        Some(OverviewKey::Next)
    );
}

/// The shell puts everything under its root inside the wrapper: nothing of it sits
/// beside the wrapper, where its keys would reach the application.
#[test]
fn the_shell_has_nothing_under_its_root_outside_the_wrapper() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/src/shell/app.rs");
    let text = crate::source_scan::read_source(path);
    let lines: Vec<String> = production_code(&text)
        .iter()
        .map(|(_, l)| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    let handler = lines
        .iter()
        .position(|l| l == "onkeydown: move |event| on_keydown.call(event),")
        .expect("the root's handler");
    assert_eq!(lines[handler + 1], "RootKeysEndHere {");
    let mut depth = 0i32;
    let close = (handler + 1..lines.len())
        .find(|&i| {
            depth += lines[i].matches('{').count() as i32 - lines[i].matches('}').count() as i32;
            depth == 0
        })
        .expect("the wrapper closes");
    assert_eq!(
        lines[close + 1],
        "}",
        "the root closes right after the wrapper"
    );
}

/// The wrapper is an ordinary box that lays out as the root does. `display: contents`
/// would look the same, and aborted WebKitGTK's web process when Search was closed (found
/// in the GUI; nothing at this level can see it), so no rule may use it.
#[test]
fn the_wrapper_is_an_ordinary_box() {
    let css = include_str!("../../app/assets/style.css").replace("\r\n", "\n");
    assert!(css.contains("\n.app { display: flex; flex-direction: column; height: 100vh; }\n"));
    assert!(css.contains(
        "\n.app-content { display: flex; flex-direction: column; flex: 1; min-height: 0; }\n"
    ));
    let rules: String = css
        .split("/*")
        .map(|part| part.split_once("*/").map_or(part, |(_, after)| after))
        .collect();
    assert!(!rules.replace(' ', "").contains("display:contents"));
}

// ── RFC-081 §3.6: the keyboard goes with the highlight, and Space on a card is Enter ──

/// The card that asks for the keyboard (`data-focus-take`, `focus.rs`), if one does.
fn card_taking_focus(dom: &VirtualDom) -> Option<(usize, String)> {
    with_class(dom, "overview-card")
        .iter()
        .enumerate()
        .find_map(|(i, c)| c.attr("data-focus-take").map(|n| (i, n.to_string())))
}

#[test]
fn after_up_or_down_the_keyboard_goes_to_the_card_now_selected() {
    let mut dom = mounted();
    // A card is not given the keyboard for being shown.
    assert_eq!(card_taking_focus(&dom), None);
    let mut asked = Vec::new();
    for (code, now) in [
        (Code::ArrowDown, 1),
        (Code::ArrowDown, 2),
        (Code::ArrowUp, 1),
        (Code::ArrowDown, 2),
    ] {
        let on = cards(&dom)[selected(&mut dom)];
        press(&mut dom, on, code);
        assert_eq!(selected(&mut dom), now);
        let (card, n) = card_taking_focus(&dom).expect("the selected card asks for the keyboard");
        assert_eq!(
            card, now,
            "{code:?}: the card that asks is the selected one"
        );
        assert!(
            !asked.contains(&n),
            "{code:?}: each move is a new request, {n} was asked"
        );
        asked.push(n);
    }
    // The page's script gives the keyboard once for each new request, and only to what asks.
    assert!(include_str!("focus.rs").contains("const take = (el) =>"));
}

/// RFC-081 §13 item 4: each part of the window notes itself when focus enters it, and the page reads the last one as
/// Quick Actions opens.
#[test]
fn each_part_notes_itself_when_focus_enters_it() {
    use omriss_ui::Part;
    let mut dom = mounted();
    let log = PART.with(|p| p.get()).expect("mounted");
    let at = |dom: &mut VirtualDom| dom.in_scope(ScopeId::ROOT, || *log.peek());
    assert_eq!(at(&mut dom), None, "focus has not been anywhere");
    for (class, part) in [
        ("toolbar", Part::Toolbar),
        ("document-map-pane", Part::Map),
        ("main-pane", Part::Writing),
    ] {
        let element = one(&dom, class);
        crate::test_keys::focus_in(&mut dom, element);
        assert_eq!(at(&mut dom), Some(part), "{class}");
    }
    // Focus entering a control inside a part (the event bubbles) is focus in the part.
    let card = cards(&dom)[0];
    let toolbar = one(&dom, "toolbar");
    crate::test_keys::focus_in(&mut dom, toolbar);
    assert_eq!(at(&mut dom), Some(Part::Toolbar));
    crate::test_keys::focus_in(&mut dom, card);
    assert_eq!(
        at(&mut dom),
        Some(Part::Writing),
        "a card is in the Writing Area"
    );
}

/// RFC-081 §13 item 3: the overview's moves restart with each pane. The script remembers the last request it served,
/// so a pane built again (back from a section) must never ask what an earlier pane asked: the first Down after
/// returning moves the keyboard.
#[test]
fn a_pane_built_again_never_repeats_a_request_an_earlier_pane_made() {
    let mut asked = Vec::new();
    for round in 0..3 {
        let mut dom = mounted();
        let on = cards(&dom)[selected(&mut dom)];
        press(&mut dom, on, Code::ArrowDown);
        let (_, n) = card_taking_focus(&dom).expect("the selected card asks for the keyboard");
        assert!(
            !asked.contains(&n),
            "round {round}: the pane built again asked {n} once more"
        );
        asked.push(n);
    }
}

#[test]
fn space_on_a_card_does_what_enter_does_and_does_not_scroll_the_page() {
    let mut dom = mounted();
    let second = cards(&dom)[1];
    press(&mut dom, second, Code::ArrowDown);
    let on = cards(&dom)[selected(&mut dom)];
    let page_may_scroll = press(&mut dom, on, Code::Space);
    assert!(!page_may_scroll, "the page's own Space is not wanted");
    assert!(
        !in_overview(&mut dom),
        "Space on a card opens it, as Enter does"
    );
    assert_eq!(
        open_title(&dom).as_deref(),
        Some("Two"),
        "the card Down selected"
    );
}

#[test]
fn space_with_another_key_held_is_not_enter() {
    let mut dom = mounted();
    let card = cards(&dom)[0];
    for held in [Modifiers::CONTROL, Modifiers::ALT, Modifiers::SHIFT] {
        send(&mut dom, card, Code::Space, held);
        assert!(in_overview(&mut dom), "{held:?}+Space opened a card");
    }
}

/// Space elsewhere in the overview (a button of the toolbar) is that button's, never a card's: the cards' handler is
/// the cards', and the root does not take it.
#[test]
fn space_on_a_button_opens_no_card() {
    let mut dom = mounted();
    let button = with_class(&dom, "toolbar-icon-btn")
        .first()
        .and_then(|b| b.id)
        .expect("a toolbar button");
    let page_may_act = press(&mut dom, button, Code::Space);
    assert!(page_may_act, "the button's own Space is left alone");
    assert!(in_overview(&mut dom));
}
