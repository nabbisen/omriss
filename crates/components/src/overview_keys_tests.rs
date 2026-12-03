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

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::dioxus_core::{ElementId, NoOpMutations};
use dioxus::html::{
    HasKeyboardData, HtmlEventConverter, ModifiersInteraction, PlatformEventData,
    set_event_converter,
};
use dioxus::prelude::*;
use keyboard_types::{Code, Location, Modifiers};
use omriss_core::DocumentFormat;
use omriss_ui::i18n::Locale;
use omriss_ui::{EditorSession, FileTextProfile, ViewMode};

use crate::overview_keys::overview_key_of;
use crate::source_scan::production_code;
use crate::test_texts::{Rendered, elements_in};
use crate::{
    DocumentMapPane, FocusedContentPane, OverviewKey, OverviewKeysEndHere, OverviewPane, StatusBar,
    Toolbar, act_on_overview, overview_key,
};

// ── Sending a key ───────────────────────────────────────────────────────────

#[derive(Clone)]
struct Pressed {
    code: Code,
    modifiers: Modifiers,
}

impl ModifiersInteraction for Pressed {
    fn modifiers(&self) -> Modifiers {
        self.modifiers
    }
}

impl HasKeyboardData for Pressed {
    fn key(&self) -> Key {
        match self.code {
            Code::Enter => Key::Enter,
            Code::ArrowUp => Key::ArrowUp,
            Code::ArrowDown => Key::ArrowDown,
            Code::Escape => Key::Escape,
            _ => Key::Unidentified,
        }
    }
    fn code(&self) -> Code {
        self.code
    }
    fn location(&self) -> Location {
        Location::Standard
    }
    fn is_auto_repeating(&self) -> bool {
        false
    }
    fn is_composing(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// The event converter a renderer supplies; these tests send key presses only.
struct KeysOnly;

macro_rules! not_sent {
    ($($method:ident => $data:ty),* $(,)?) => {
        $(fn $method(&self, _: &PlatformEventData) -> $data {
            unimplemented!("only key presses are sent")
        })*
    };
}

impl HtmlEventConverter for KeysOnly {
    fn convert_keyboard_data(&self, event: &PlatformEventData) -> KeyboardData {
        KeyboardData::new(event.downcast::<Pressed>().expect("a key press").clone())
    }
    not_sent!(
        convert_animation_data => AnimationData,
        convert_cancel_data => CancelData,
        convert_clipboard_data => ClipboardData,
        convert_composition_data => CompositionData,
        convert_drag_data => DragData,
        convert_focus_data => FocusData,
        convert_form_data => FormData,
        convert_image_data => ImageData,
        convert_media_data => MediaData,
        convert_mounted_data => MountedData,
        convert_mouse_data => MouseData,
        convert_pointer_data => PointerData,
        convert_resize_data => ResizeData,
        convert_scroll_data => ScrollData,
        convert_selection_data => SelectionData,
        convert_toggle_data => ToggleData,
        convert_touch_data => TouchData,
        convert_transition_data => TransitionData,
        convert_visible_data => VisibleData,
        convert_wheel_data => WheelData,
    );
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..5 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

/// Sends `keydown` to `element`, as with focus there. Returns whether the element's own
/// default (a button's click, for Enter) is still to happen.
fn send(dom: &mut VirtualDom, element: ElementId, code: Code, modifiers: Modifiers) -> bool {
    set_event_converter(Box::new(KeysOnly));
    let data = PlatformEventData::new(Box::new(Pressed { code, modifiers }));
    let event: Event<dyn Any> = Event::new(Rc::new(data), true);
    dom.runtime()
        .handle_event("keydown", event.clone(), element);
    settle(dom);
    event.default_action_enabled()
}

fn press(dom: &mut VirtualDom, element: ElementId, code: Code) -> bool {
    send(dom, element, code, Modifiers::empty())
}

// ── The page ────────────────────────────────────────────────────────────────

thread_local! {
    static SESSION: Cell<Option<Signal<EditorSession>>> = const { Cell::new(None) };
    static SELECTED: Cell<Option<Signal<usize>>> = const { Cell::new(None) };
    static MAP: Cell<Option<Signal<bool>>> = const { Cell::new(None) };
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
    let selected_card = use_signal(|| 0usize);
    let preview_open = use_signal(|| false);
    let request = use_signal(|| None);
    let mut map_visible = use_signal(|| true);
    let focus_claim = use_signal(|| false);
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
            OverviewKeysEndHere {
                Toolbar {
                    session, locale, draft, status,
                    on_open: move |()| {},
                    on_save: move |()| {},
                    on_save_as: move |()| {},
                    search_available: true,
                    on_search: move |()| {},
                }
                div { class: "body",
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
        assert_eq!(overview_key(code, !held.is_empty()), None, "{code:?}");
    }
    assert_eq!(overview_key(Code::Enter, false), Some(OverviewKey::Open));
    assert_eq!(
        overview_key(Code::ArrowUp, false),
        Some(OverviewKey::Previous)
    );
    assert_eq!(
        overview_key(Code::ArrowDown, false),
        Some(OverviewKey::Next)
    );
}

/// The shell puts everything under its root inside the wrapper: nothing of it sits
/// beside the wrapper, where its keys would reach the application.
#[test]
fn the_shell_has_nothing_under_its_root_outside_the_wrapper() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/src/shell/app.rs");
    let text = std::fs::read_to_string(path).unwrap();
    let lines: Vec<String> = production_code(&text)
        .iter()
        .map(|(_, l)| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    let handler = lines
        .iter()
        .position(|l| l == "onkeydown: move |event| on_keydown.call(event),")
        .expect("the root's handler");
    assert_eq!(lines[handler + 1], "OverviewKeysEndHere {");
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
