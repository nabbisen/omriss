//! RFC-090 §13.4: a row menu closes when the session's focus leaves where it was. Left open on B while
//! the user goes to A by Back, a breadcrumb, a card or a search result, its actions would run
//! with a stale idea of where they are.

use std::cell::Cell;

use dioxus::prelude::*;
use omriss_core::NodeId;
use omriss_ui::EditorSession;
use omriss_ui::i18n::Locale;

use super::DocumentMapPane;
use crate::test_keys::{click, settle};
use crate::test_texts::{Rendered, elements_in};

thread_local! {
    static SESSION: Cell<Option<Signal<EditorSession>>> = const { Cell::new(None) };
}

fn host() -> Element {
    let session = use_signal(|| {
        EditorSession::open("# One\nbody\n\n# Two\ny\n\n# Three\nz\n".to_string(), None).unwrap()
    });
    SESSION.with(|c| c.set(Some(session)));
    rsx! {
        DocumentMapPane {
            visible: true,
            on_toggle: move |()| {},
            focus_claim: use_signal(|| false),
            session,
            locale: use_signal(|| Locale::En),
            draft: use_signal(String::new),
            status: use_signal(String::new),
            request: use_signal(|| None),
        }
    }
}

fn mounted() -> VirtualDom {
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

/// A row's menu is open when its button says so (the menu itself is a component's, which the reader of
/// the render does not enter).
fn menu_is_open(dom: &VirtualDom) -> bool {
    elements_in(dom).iter().any(is_open_button)
}

fn is_open_button(e: &Rendered) -> bool {
    e.attr("class") == Some("row-menu-btn") && e.attr("aria-expanded") == Some("true")
}

/// The id of the section titled `title`, and a way to change the session as the app does.
fn node(dom: &mut VirtualDom, title: &str) -> NodeId {
    dom.in_scope(ScopeId::ROOT, || {
        SESSION
            .with(Cell::get)
            .unwrap()
            .peek()
            .outline_items()
            .into_iter()
            .find(|i| i.title == title)
            .unwrap()
            .id
    })
}

fn focus(dom: &mut VirtualDom, id: NodeId) {
    dom.in_scope(ScopeId::ROOT, || {
        let mut session = SESSION.with(Cell::get).unwrap();
        session.write().focus(id).unwrap();
    });
    settle(dom);
}

/// Opens the row menu of the `index`th row.
fn open_menu(dom: &mut VirtualDom, index: usize) {
    let buttons: Vec<_> = elements_in(dom)
        .into_iter()
        .filter(|e| e.attr("class") == Some("row-menu-btn"))
        .collect();
    let button = buttons
        .get(index)
        .and_then(|b| b.id)
        .expect("a row's menu button");
    click(dom, button);
}

#[test]
fn an_open_row_menu_closes_when_the_session_goes_to_another_section() {
    let mut dom = mounted();
    let (one, three) = (node(&mut dom, "One"), node(&mut dom, "Three"));
    focus(&mut dom, one);
    assert!(!menu_is_open(&dom));
    // The menu of Two: opening it moves the session to Two.
    open_menu(&mut dom, 1);
    assert!(menu_is_open(&dom), "the menu of another row opens");
    // Back, a breadcrumb, a card or a search result: the session goes to Three.
    focus(&mut dom, three);
    assert!(
        !menu_is_open(&dom),
        "the menu stayed open after the session left its section"
    );
}

#[test]
fn it_closes_when_the_session_goes_to_the_overview_too() {
    let mut dom = mounted();
    let one = node(&mut dom, "One");
    focus(&mut dom, one);
    open_menu(&mut dom, 1);
    assert!(menu_is_open(&dom));
    dom.in_scope(ScopeId::ROOT, || {
        let mut session = SESSION.with(Cell::get).unwrap();
        session.write().show_outline();
    });
    settle(&mut dom);
    assert!(!menu_is_open(&dom));
}

/// And does not close for what is not a move: the session stays on the section it was on.
#[test]
fn it_stays_open_while_the_session_stays_where_it_is() {
    let mut dom = mounted();
    let (one, two) = (node(&mut dom, "One"), node(&mut dom, "Two"));
    focus(&mut dom, one);
    open_menu(&mut dom, 1);
    assert!(menu_is_open(&dom));
    focus(&mut dom, two);
    assert!(menu_is_open(&dom), "the same section again is not a move");
}
