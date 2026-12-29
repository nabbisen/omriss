//! RFC-092 §8, level 2: a drag over the mounted Map, with the field mounted as far as a bare `VirtualDom` has one.
//!
//! The pointer is sent as the page sends it: `mousedown` on a row, `mouseenter` on a zone, `mouseup` on a zone, then the
//! `click` the page makes of a press and a release on one row. What is read is what a person sees: the text of the
//! document, the row that is selected, the words of the caption and the status line, and where focus is asked to go.

use std::cell::Cell;

use dioxus::dioxus_core::ElementId;
use dioxus::prelude::*;
use omriss_core::DocumentFormat;
use omriss_ui::i18n::Locale;
use omriss_ui::{EditorSession, FileTextProfile, ViewMode};

use super::super::DocumentMapPane;
use super::super::row_menu::Moved;
use crate::test_keys::{click, mouse, settle};
use crate::test_texts::{Rendered, elements_in};

thread_local! {
    static CASE: Cell<(&'static str, DocumentFormat)> = const { Cell::new(("", DocumentFormat::Markdown)) };
    static SIGNALS: Cell<Option<Signals>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
struct Signals {
    session: Signal<EditorSession>,
    draft: Signal<String>,
    status: Signal<String>,
}

/// The Map's own drag signal.
fn drag() -> Signal<Option<super::Drag>> {
    super::MOUNTED.with(Cell::get).expect("mounted")
}

fn opened(source: &str, format: DocumentFormat) -> EditorSession {
    let mut session = EditorSession::open_detected(
        source.to_string(),
        None,
        FileTextProfile::detect(source, false),
        format,
    )
    .unwrap();
    session.settle_on_open();
    session
}

fn page() -> Element {
    let (source, format) = CASE.with(Cell::get);
    let session = use_signal(|| opened(source, format));
    // The field shows the section the session is on, as it does in the page: a draft that differed would be committed.
    let draft = use_signal(|| {
        session
            .peek()
            .current_snapshot()
            .map(|s| s.body)
            .unwrap_or_default()
    });
    let status = use_signal(String::new);
    SIGNALS.with(|s| {
        s.set(Some(Signals {
            session,
            draft,
            status,
        }))
    });
    rsx! {
        DocumentMapPane {
            visible: true,
            on_toggle: move |()| {},
            focus_claim: use_signal(|| false),
            session,
            locale: use_signal(|| Locale::En),
            draft,
            status,
            request: use_signal(|| None),
        }
    }
}

fn mounted(source: &'static str) -> VirtualDom {
    CASE.with(|c| c.set((source, DocumentFormat::Markdown)));
    SIGNALS.with(|s| s.set(None));
    let mut dom = VirtualDom::new(page);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

fn signals() -> Signals {
    SIGNALS.with(Cell::get).expect("mounted")
}

/// The source of the document, as the session has it.
fn source() -> String {
    signals().session.peek().source().to_string()
}

fn status() -> String {
    signals().status.peek().clone()
}

/// The row of the section titled `title`: its element, and where it is among the elements of the page.
fn row(dom: &VirtualDom, title: &str) -> (usize, ElementId) {
    let all = elements_in(dom);
    let at = all
        .iter()
        .position(|e| {
            e.attr("class")
                .is_some_and(|c| c.starts_with("dx-swdir-row"))
                && e.text.contains(title)
        })
        .unwrap_or_else(|| panic!("no row {title}"));
    (at, all[at].id.expect("a row has handlers"))
}

/// A zone of row `title`: the first zone of that kind after the row in the page's order.
fn zone(dom: &VirtualDom, title: &str, kind: &str) -> ElementId {
    let all = elements_in(dom);
    let (at, _) = row(dom, title);
    all[at..]
        .iter()
        .take_while(|e| {
            // Up to the next row.
            std::ptr::eq(*e, &all[at])
                || !e
                    .attr("class")
                    .is_some_and(|c| c.starts_with("dx-swdir-row"))
        })
        .find(|e| {
            e.attr("class")
                .is_some_and(|c| c.contains(&format!("map-drop-zone--{kind}")))
        })
        .and_then(|e| e.id)
        .unwrap_or_else(|| panic!("no {kind} zone of {title}"))
}

fn zones_on_screen(dom: &VirtualDom) -> usize {
    elements_in(dom)
        .iter()
        .filter(|e| {
            e.attr("class")
                .is_some_and(|c| c.contains("map-drop-zone "))
        })
        .count()
}

/// What the caption (the live region of the drag) says now: its `title` holds the sentence as a whole (its element
/// of the user's own text is a component of its own, which the test's reading does not enter).
fn caption(dom: &VirtualDom) -> String {
    elements_in(dom)
        .into_iter()
        .find(|e| e.attr("class") == Some("map-drop-caption"))
        .and_then(|e: Rendered| e.attr("title").map(str::to_string))
        .expect("the caption is always there")
}

fn tree_class(dom: &VirtualDom) -> String {
    elements_in(dom)
        .into_iter()
        .find(|e| {
            e.attr("class")
                .is_some_and(|c| c.starts_with("document-map-tree"))
        })
        .and_then(|e| e.attr("class").map(str::to_string))
        .expect("the tree")
}

fn press(dom: &mut VirtualDom, title: &str) {
    let (_, id) = row(dom, title);
    mouse(dom, id, "mousedown");
}

fn enter(dom: &mut VirtualDom, title: &str, kind: &str) {
    let id = zone(dom, title, kind);
    mouse(dom, id, "mouseenter");
}

fn release(dom: &mut VirtualDom, title: &str, kind: &str) {
    let id = zone(dom, title, kind);
    mouse(dom, id, "mouseup");
}

fn focused_title() -> Option<String> {
    let session = signals().session;
    let session = session.peek();
    match session.view_mode() {
        ViewMode::Focus(id) => session
            .document_map_nodes()
            .children
            .iter()
            .find(|n| n.id == id.0)
            .map(|n| n.title.clone()),
        _ => None,
    }
}

const THREE: &str = "# One\n\nbody one\n\n# Two\n\nbody two\n\n# Three\n\nbody three\n";

// ── nothing changes while no drag is on ─────────────────────────────────────

#[test]
fn a_map_that_is_not_dragged_has_no_zones_and_an_empty_caption() {
    let dom = mounted(THREE);
    assert_eq!(zones_on_screen(&dom), 0);
    assert_eq!(caption(&dom), "");
    assert_eq!(tree_class(&dom), "document-map-tree");
}

// ── a click that is not a drag still opens the row (§5, D1) ─────────────────

#[test]
fn a_press_and_a_release_on_one_row_is_a_click_that_opens_it() {
    let mut dom = mounted(THREE);
    press(&mut dom, "Two");
    assert!(zones_on_screen(&dom) > 0, "a press may begin a drag");
    release(&mut dom, "Two", "into");
    assert!(drag().peek().is_none(), "the release ends the drag");
    assert_eq!(zones_on_screen(&dom), 0);
    assert_eq!(source(), THREE, "nothing was moved");
    // The click the page makes of the press and the release.
    let (_, id) = row(&dom, "Two");
    click(&mut dom, id);
    assert_eq!(focused_title().as_deref(), Some("Two"));
}

#[test]
fn a_press_moved_to_another_row_and_back_is_still_a_click() {
    let mut dom = mounted(THREE);
    press(&mut dom, "Two");
    enter(&mut dom, "Three", "before");
    enter(&mut dom, "Two", "into");
    release(&mut dom, "Two", "into");
    assert_eq!(source(), THREE);
    assert_eq!(status(), "", "a click says nothing");
    let (_, id) = row(&dom, "Two");
    click(&mut dom, id);
    assert_eq!(focused_title().as_deref(), Some("Two"));
}

// ── the zone says what a drop would do (§5, D5) ─────────────────────────────

#[test]
fn a_zone_that_would_be_made_says_so_and_one_that_would_not_says_why() {
    let mut dom = mounted("# A\n\n## B\n\n# C\n");
    press(&mut dom, "A");
    enter(&mut dom, "C", "after");
    assert_eq!(
        caption(&dom),
        "Drop here to move \u{201c}A\u{201d} after \u{201c}C\u{201d}."
    );
    assert!(tree_class(&dom).contains("drop-ok"));
    // A section inside its own subtree is no place to drop it.
    enter(&mut dom, "B", "into");
    let said = caption(&dom);
    assert!(
        said.starts_with("Not a place to drop \u{201c}A\u{201d}: "),
        "{said}"
    );
    assert!(
        tree_class(&dom).contains("drop-refused"),
        "{}",
        tree_class(&dom)
    );
    let hot: Vec<String> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.attr("class").is_some_and(|c| c.contains("is-hot")))
        .filter_map(|e| e.attr("aria-disabled").map(str::to_string))
        .collect();
    assert_eq!(hot, vec!["true".to_string()], "the refused zone says so");
}

#[test]
fn a_zone_where_nothing_would_change_says_that() {
    let mut dom = mounted(THREE);
    press(&mut dom, "One");
    // One is before Two already.
    enter(&mut dom, "Two", "before");
    assert_eq!(
        caption(&dom),
        "\u{201c}One\u{201d} is already there: dropping here changes nothing."
    );
    assert!(tree_class(&dom).contains("drop-same"));
}

#[test]
fn leaving_a_zone_empties_the_caption() {
    let mut dom = mounted(THREE);
    press(&mut dom, "One");
    enter(&mut dom, "Three", "after");
    assert!(!caption(&dom).is_empty());
    let id = zone(&dom, "Three", "after");
    mouse(&mut dom, id, "mouseleave");
    assert_eq!(caption(&dom), "");
}

#[test]
fn the_document_is_asked_once_for_each_zone() {
    let mut dom = mounted(THREE);
    super::ASKED.with(|n| n.set(0));
    press(&mut dom, "One");
    enter(&mut dom, "Three", "after");
    enter(&mut dom, "Three", "after");
    enter(&mut dom, "Two", "into");
    enter(&mut dom, "Three", "after");
    assert_eq!(
        super::ASKED.with(Cell::get),
        2,
        "two zones, however often they were entered"
    );
    // Letting go over a zone that was asked about asks nothing more.
    release(&mut dom, "Three", "after");
    assert_eq!(super::ASKED.with(Cell::get), 2);
}

// ── the drop (§6) ───────────────────────────────────────────────────────────

#[test]
fn a_drop_moves_the_section_and_the_session_the_row_and_focus_are_on_it() {
    let mut dom = mounted(THREE);
    press(&mut dom, "One");
    enter(&mut dom, "Three", "before");
    release(&mut dom, "Three", "before");
    assert_eq!(
        source(),
        "# Two\n\nbody two\n\n# One\n\nbody one\n\n# Three\n\nbody three\n"
    );
    assert_eq!(focused_title().as_deref(), Some("One"), "the moved section");
    assert_eq!(
        status(),
        "Moved \u{201c}One\u{201d} before \u{201c}Three\u{201d}."
    );
    assert!(drag().peek().is_none());
    assert_eq!(zones_on_screen(&dom), 0, "the zones are gone");
    assert_eq!(tree_class(&dom), "document-map-tree");
    // The row is selected, and its ⋯ is asked to take focus.
    let selected = elements_in(&dom)
        .into_iter()
        .find(|e| {
            e.attr("class")
                .is_some_and(|c| c.contains("dx-swdir-row--selected"))
        })
        .expect("a selected row");
    assert!(selected.text.contains("One"), "{}", selected.text);
    let takes_focus = elements_in(&dom)
        .into_iter()
        .any(|e| e.attr("data-focus-take").is_some_and(|v| v == "1"));
    assert!(takes_focus, "the moved row's ⋯ takes focus once");
}

#[test]
fn a_drop_after_says_after_and_the_field_shows_the_moved_section() {
    let mut dom = mounted(THREE);
    press(&mut dom, "Two");
    enter(&mut dom, "Three", "after");
    release(&mut dom, "Three", "after");
    assert_eq!(
        source(),
        "# One\n\nbody one\n\n# Three\n\nbody three\n# Two\n\nbody two\n\n"
    );
    assert_eq!(
        status(),
        "Moved \u{201c}Two\u{201d} after \u{201c}Three\u{201d}."
    );
    // The field shows the moved section's own text, as any move to a section does.
    let body = signals()
        .session
        .peek()
        .current_snapshot()
        .map(|s| s.body)
        .unwrap();
    assert_eq!(signals().draft.peek().as_str(), body);
    assert!(body.contains("body two"), "{body:?}");
}

#[test]
fn a_drop_into_a_section_makes_it_a_child_in_one_undo_step() {
    let mut dom = mounted(THREE);
    press(&mut dom, "Three");
    enter(&mut dom, "One", "into");
    release(&mut dom, "One", "into");
    assert_eq!(
        source(),
        "# One\n\nbody one\n\n## Three\n\nbody three\n# Two\n\nbody two\n\n"
    );
    assert_eq!(
        status(),
        "Moved \u{201c}Three\u{201d} inside \u{201c}One\u{201d}."
    );
    // One undo restores every byte.
    let mut session = signals().session;
    dom.in_scope(ScopeId::ROOT, || {
        session.write().undo().unwrap();
    });
    assert_eq!(source(), THREE);
}

#[test]
fn a_drop_after_typing_a_new_heading_moves_the_sections_pointed_at() {
    let mut dom = mounted(THREE);
    // The user is in One and has typed a heading above Two: Two and Three are one place further on once it is committed.
    let Signals {
        mut session,
        mut draft,
        ..
    } = signals();
    dom.in_scope(ScopeId::ROOT, || {
        let one = session.peek().document_map_nodes().children[0].id;
        session
            .write()
            .focus(omriss_ui::node_id_from_raw(one))
            .unwrap();
        draft.set("\nbody one\n\n# Zero\n\n".to_string());
    });
    settle(&mut dom);
    press(&mut dom, "Three");
    enter(&mut dom, "Two", "before");
    release(&mut dom, "Two", "before");
    let text = source();
    let order: Vec<&str> = text.lines().filter(|l| l.starts_with("# ")).collect();
    assert_eq!(
        order,
        vec!["# One", "# Zero", "# Three", "# Two"],
        "{text:?}"
    );
    assert_eq!(focused_title().as_deref(), Some("Three"));
}

// ── a refused release, and the ways a drag ends without one (§5) ────────────

#[test]
fn a_release_over_a_refused_zone_changes_nothing_and_says_why() {
    let mut dom = mounted("# A\n\n## B\n\n# C\n");
    press(&mut dom, "A");
    enter(&mut dom, "B", "into");
    release(&mut dom, "B", "into");
    assert_eq!(source(), "# A\n\n## B\n\n# C\n");
    assert_eq!(status(), "error.struct.cannot_move_into_descendant");
    assert!(drag().peek().is_none());
}

#[test]
fn a_release_where_nothing_would_change_says_so() {
    let mut dom = mounted(THREE);
    press(&mut dom, "One");
    enter(&mut dom, "Two", "before");
    release(&mut dom, "Two", "before");
    assert_eq!(source(), THREE);
    assert_eq!(
        status(),
        "\u{201c}One\u{201d} is already there. Nothing was changed."
    );
}

#[test]
fn cancel_ends_the_drag_and_says_so_and_a_release_over_the_tree_quietly_ends_it() {
    let mut dom = mounted(THREE);
    press(&mut dom, "One");
    enter(&mut dom, "Three", "after");
    let status = signals().status;
    let mine = drag();
    dom.in_scope(ScopeId::ROOT, || super::cancel(mine, status));
    settle(&mut dom);
    assert!(drag().peek().is_none());
    assert_eq!(self::status(), "status.drop_cancelled");
    assert_eq!(source(), THREE);
    assert_eq!(zones_on_screen(&dom), 0);

    // A release in the tree on no zone: nothing is dropped, and nothing is said.
    let mut status = signals().status;
    dom.in_scope(ScopeId::ROOT, || status.set(String::new()));
    press(&mut dom, "One");
    let tree = elements_in(&dom)
        .into_iter()
        .find(|e| {
            e.attr("class")
                .is_some_and(|c| c.starts_with("document-map-tree"))
        })
        .and_then(|e| e.id)
        .expect("the tree has a handler");
    mouse(&mut dom, tree, "mouseup");
    assert!(drag().peek().is_none());
    assert_eq!(self::status(), "");
}

#[test]
fn a_drag_whose_document_changed_under_it_is_over() {
    let mut dom = mounted(THREE);
    press(&mut dom, "One");
    let mut session = signals().session;
    dom.in_scope(ScopeId::ROOT, || {
        let id = session.peek().document_map_nodes().children[1].id;
        let id = omriss_ui::node_id_from_raw(id);
        session.write().focus(id).unwrap();
        session.write().rename_focused("Deux").unwrap();
    });
    settle(&mut dom);
    enter(&mut dom, "Three", "after");
    assert!(
        drag().peek().is_none(),
        "the ids may name other sections now"
    );
    assert_eq!(zones_on_screen(&dom), 0);
}

// ── a menu press is not a drag; a JSON document has nothing to drag (§9) ────

#[test]
fn a_press_on_a_json_row_starts_nothing() {
    CASE.with(|c| c.set(("{\"a\": 1, \"b\": 2}", DocumentFormat::Json)));
    SIGNALS.with(|s| s.set(None));
    let mut dom = VirtualDom::new(page);
    dom.rebuild_in_place();
    settle(&mut dom);
    let id = elements_in(&dom)
        .into_iter()
        .find(|e| {
            e.attr("class")
                .is_some_and(|c| c.starts_with("dx-swdir-row"))
        })
        .and_then(|e| e.id)
        .expect("a JSON document's keys are rows");
    mouse(&mut dom, id, "mousedown");
    assert!(drag().peek().is_none());
    assert_eq!(zones_on_screen(&dom), 0);
}

#[test]
fn the_move_is_recorded_for_the_focus_return_only_when_it_was_made() {
    // `Moved` counts moves: a refused release leaves it alone.
    let mut dom = mounted("# A\n\n## B\n\n# C\n");
    press(&mut dom, "A");
    enter(&mut dom, "B", "into");
    release(&mut dom, "B", "into");
    let taken = elements_in(&dom)
        .into_iter()
        .any(|e| e.attr("data-focus-take").is_some());
    assert!(!taken);
    let _ = std::mem::size_of::<Moved>();
}
