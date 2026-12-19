//! RFC-081 §3.6, §12.1, level 2: a key the Document Map's tree acts on stops there, by one rule in one place. The
//! application's root, which gives every key its own meaning (Esc is "up one level", Alt+Left is Back), does not hear it.
//!
//! The page below is a root with a `keydown` of its own that writes down every key that reached it, and the map
//! inside. Each key the tree handles is sent to it; a key it handled and that the root also heard is a double handling.

use std::cell::{Cell, RefCell};

use dioxus::dioxus_core::ElementId;
use dioxus::prelude::*;
use keyboard_types::{Code, Modifiers};
use omriss_core::DocumentFormat;
use omriss_ui::i18n::Locale;
use omriss_ui::{EditorSession, FileTextProfile};

use crate::source_scan::production_code;
use crate::test_keys::{send, settle};
use crate::test_texts::elements_in;
use crate::{DocumentMapPane, DocumentSurfaces};

const DOCUMENT: &str = "# One\n\na\n\n# Two\n\nb\n\n## Inner\n\nd\n\n# Three\n\nc\n";

thread_local! {
    static REACHED_ROOT: RefCell<Vec<(Code, bool)>> = const { RefCell::new(Vec::new()) };
    static SESSION: Cell<Option<Signal<EditorSession>>> = const { Cell::new(None) };
}

fn page() -> Element {
    let session = use_signal(|| {
        EditorSession::open_detected(
            DOCUMENT.to_string(),
            None,
            FileTextProfile::detect(DOCUMENT, false),
            DocumentFormat::Markdown,
        )
        .unwrap()
    });
    SESSION.with(|s| s.set(Some(session)));
    let locale = use_signal(|| Locale::En);
    let draft = use_signal(String::new);
    let status = use_signal(String::new);
    let request = use_signal(|| None);
    let focus_claim = use_signal(|| false);
    rsx! {
        div {
            class: "app",
            tabindex: 0,
            onkeydown: move |event| {
                REACHED_ROOT.with(|r| r.borrow_mut().push((event.code(), event.modifiers().alt())));
            },
            DocumentSurfaces {
                class: "body", session, draft, status,
                DocumentMapPane {
                    session, locale, draft, status, request,
                    visible: true,
                    on_toggle: move |()| {},
                    focus_claim,
                }
            }
        }
    }
}

fn mounted() -> (VirtualDom, ElementId) {
    REACHED_ROOT.with(|r| r.borrow_mut().clear());
    let mut dom = VirtualDom::new(page);
    dom.rebuild_in_place();
    settle(&mut dom);
    let tree = elements_in(&dom)
        .into_iter()
        .find(|e| e.attr("class") == Some("document-map-tree"))
        .and_then(|e| e.id)
        .expect("the map's tree");
    (dom, tree)
}

/// What a key did: whether the tree acted on it (it prevented the default), and whether the root heard it.
fn pressed(
    dom: &mut VirtualDom,
    tree: ElementId,
    code: Code,
    modifiers: Modifiers,
) -> (bool, bool) {
    REACHED_ROOT.with(|r| r.borrow_mut().clear());
    let default_still_to_happen = send(dom, tree, code, modifiers);
    let reached = REACHED_ROOT.with(|r| r.borrow().iter().any(|(c, _)| *c == code));
    (!default_still_to_happen, reached)
}

const TREE_KEYS: [Code; 9] = [
    Code::ArrowUp,
    Code::ArrowDown,
    Code::ArrowLeft,
    Code::ArrowRight,
    Code::Home,
    Code::End,
    Code::Enter,
    Code::Escape,
    Code::Space,
];

/// The rule: whatever the tree acted on, the root did not also hear. Sent in a row, so the tree is in different
/// states (a row selected, a branch open or closed).
#[test]
fn a_key_the_tree_acts_on_does_not_also_reach_the_application() {
    let (mut dom, tree) = mounted();
    let mut acted = std::collections::BTreeSet::new();
    for round in 0..3 {
        for code in TREE_KEYS {
            let (handled, reached) = pressed(&mut dom, tree, code, Modifiers::empty());
            if handled {
                acted.insert(format!("{code:?}"));
            }
            assert!(
                !(handled && reached),
                "round {round}: {code:?} was acted on by the tree and also reached the application"
            );
            // The other half: a key the tree did not act on is the application's, and arrives.
            assert!(handled || reached, "round {round}: {code:?} went nowhere");
        }
    }
    // Not vacuous: the tree does act on the arrows, Home and End.
    for want in ["ArrowDown", "ArrowUp", "Home", "End"] {
        assert!(
            acted.contains(want),
            "the tree never acted on {want}: {acted:?}"
        );
    }
}

/// Alt+Left and Alt+Right are Back and Forward, wherever the keyboard is: the tree does not take them.
#[test]
fn alt_with_an_arrow_is_the_applications_and_never_the_trees() {
    let (mut dom, tree) = mounted();
    for code in [Code::ArrowLeft, Code::ArrowRight] {
        let (handled, reached) = pressed(&mut dom, tree, code, Modifiers::ALT);
        assert!(!handled, "{code:?} with Alt was taken by the tree");
        assert!(reached, "{code:?} with Alt did not reach the application");
    }
}

/// The keys of RFC-081 §12.1 are not the tree's: they go on to the application from inside the map.
#[test]
fn the_function_keys_and_the_ctrl_keys_go_on_from_the_tree() {
    let (mut dom, tree) = mounted();
    for code in [Code::F1, Code::F6, Code::F9] {
        let (handled, reached) = pressed(&mut dom, tree, code, Modifiers::empty());
        assert!(!handled && reached, "{code:?}");
    }
    for code in [Code::Comma, Code::Minus, Code::Equal, Code::Digit0] {
        let (handled, reached) = pressed(&mut dom, tree, code, Modifiers::CONTROL);
        assert!(!handled && reached, "Ctrl+{code:?}");
    }
}

/// One rule in one place: the tree's handler stops what it handled once, and the production code says so.
#[test]
fn the_rule_is_written_once_in_the_trees_handler() {
    let code: String = production_code(include_str!("document_map_pane.rs"))
        .iter()
        .map(|(_, l)| format!("{}\n", l.trim()))
        .collect();
    let handler = code
        .split("if let Some(ev) = event {")
        .nth(1)
        .and_then(|rest| rest.split("on_event(ev);").next())
        .expect("the tree's handler");
    assert!(handler.contains("evt.stop_propagation();"), "{handler}");
}

/// RFC-081 §13 item 2: **no application key acts while a row menu is open.** The menu is a container with a few keys
/// of its own (Escape closes it; Enter and Space press an item); every other key stays inside it and the root does
/// not hear it. Today F9 would hide the map under the menu, and F1 and Ctrl+, would open over it.
#[test]
fn no_application_key_reaches_the_root_while_a_row_menu_is_open() {
    let (mut dom, _tree) = mounted();
    let opener = elements_in(&dom)
        .into_iter()
        .find(|e| {
            e.attr("id")
                .is_some_and(|id| id.starts_with("row-actions-"))
        })
        .and_then(|e| e.id)
        .expect("a row's ⋯ button");
    crate::test_keys::click(&mut dom, opener);
    let menu = elements_in(&dom)
        .into_iter()
        .find(|e| e.attr("class") == Some("row-menu"))
        .and_then(|e| e.id)
        .expect("the menu is open");
    let keys: [(Code, Modifiers); 24] = [
        (Code::F1, Modifiers::empty()),
        (Code::F6, Modifiers::empty()),
        (Code::F6, Modifiers::SHIFT),
        (Code::F9, Modifiers::empty()),
        (Code::KeyK, Modifiers::CONTROL),
        (Code::KeyS, Modifiers::CONTROL),
        (Code::KeyS, Modifiers::CONTROL | Modifiers::SHIFT),
        (Code::KeyO, Modifiers::CONTROL),
        (Code::KeyN, Modifiers::CONTROL),
        (Code::KeyZ, Modifiers::CONTROL),
        (Code::KeyY, Modifiers::CONTROL),
        (Code::KeyF, Modifiers::CONTROL),
        (Code::KeyR, Modifiers::CONTROL),
        (Code::Backquote, Modifiers::CONTROL),
        (Code::Comma, Modifiers::CONTROL),
        (Code::Minus, Modifiers::CONTROL),
        (Code::Equal, Modifiers::CONTROL),
        (Code::Digit0, Modifiers::CONTROL),
        (Code::ArrowLeft, Modifiers::ALT),
        (Code::ArrowRight, Modifiers::ALT),
        (Code::ArrowUp, Modifiers::ALT),
        (Code::KeyP, Modifiers::CONTROL | Modifiers::SHIFT),
        (Code::KeyD, Modifiers::CONTROL),
        (Code::KeyL, Modifiers::CONTROL),
    ];
    for (code, modifiers) in keys {
        let (_, reached) = pressed(&mut dom, menu, code, modifiers);
        assert!(
            !reached,
            "{modifiers:?}+{code:?} reached the application while the row menu was open"
        );
    }
    // Escape is the menu's: it closes it, and the application does not also hear it.
    let (_, reached) = pressed(&mut dom, menu, Code::Escape, Modifiers::empty());
    assert!(
        !reached,
        "Escape reached the application from the open menu"
    );
    assert!(
        !elements_in(&dom)
            .iter()
            .any(|e| e.attr("class") == Some("row-menu")),
        "Escape did not close the menu"
    );
}
