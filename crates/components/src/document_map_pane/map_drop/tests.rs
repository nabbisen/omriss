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
use crate::StatusBar;
use crate::test_keys::{click, mouse, settle};
use crate::test_texts::elements_in;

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
    let locale = use_signal(|| Locale::En);
    rsx! {
        DocumentMapPane {
            visible: true,
            on_toggle: move |()| {},
            focus_claim: use_signal(|| false),
            session,
            locale,
            draft,
            status,
            request: use_signal(|| None),
        }
        StatusBar { session, locale, status, draft, on_save_as: move |()| {} }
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

/// The page as markup: what the engine is given, with the user's text as the elements it is in.
fn markup(dom: &VirtualDom) -> String {
    dioxus_ssr::render(dom)
}

/// The element of `tag` whose class is `class`, as markup: its opening tag, and what is inside it.
fn element(html: &str, tag: &str, class: &str) -> (String, String) {
    let at = html
        .find(&format!("class=\"{class}\""))
        .unwrap_or_else(|| panic!("no .{class} in {html}"));
    let start = html[..at].rfind(&format!("<{tag}")).expect("its opening");
    let open_end = start + html[start..].find('>').expect("its tag ends") + 1;
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let mut depth = 1;
    let mut i = open_end;
    while depth > 0 {
        let next_open = html[i..].find(&open).map(|n| i + n);
        let next_close = html[i..].find(&close).map(|n| i + n).expect("it closes");
        match next_open {
            Some(o) if o < next_close => {
                depth += 1;
                i = o + open.len();
            }
            _ => {
                depth -= 1;
                if depth == 0 {
                    return (
                        html[start..open_end].to_string(),
                        html[open_end..next_close].to_string(),
                    );
                }
                i = next_close + close.len();
            }
        }
    }
    unreachable!()
}

/// The text of some markup, as it reads.
fn read(inner: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in inner.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&#39;", "'")
        .replace("&#38;", "&")
        .replace("&#60;", "<")
        .replace("&#62;", ">")
}

/// The user's own text in some markup: what is in an element of its own with `lang=""`, in order.
fn theirs(inner: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = inner;
    let open = "<span class=\"users-text\" lang=\"\">";
    while let Some(at) = rest.find(open) {
        let after = &rest[at + open.len()..];
        let end = after.find("</span>").expect("it closes");
        out.push(read(&after[..end]));
        rest = &after[end..];
    }
    out
}

/// The words around the user's text: the markup with its elements taken out.
fn around(inner: &str) -> String {
    let mut out = String::new();
    let mut rest = inner;
    let open = "<span class=\"users-text\" lang=\"\">";
    while let Some(at) = rest.find(open) {
        out.push_str(&rest[..at]);
        let after = &rest[at..];
        rest = &after[after.find("</span>").expect("it closes") + "</span>".len()..];
    }
    out.push_str(rest);
    out
}

/// What the caption (the live region of the drag) says now, as it reads.
fn caption(dom: &VirtualDom) -> String {
    read(&element(&markup(dom), "div", "map-drop-caption").1)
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

// ── no ending of a drag leaves the next one unable to cancel (§12.4) ───────

const UNDER: &str = "# A\n\n## B\n\n# C\n\n# D\n";

/// The state a drag ends with, at every ending there is: the next drag starts clean, and one that is cancelled changes
/// nothing. The ending that began RFC-092 §12.4 is the release outside the Map (`cancel`).
#[test]
fn after_every_ending_of_a_drag_the_next_drag_is_cancelled_by_cancel() {
    type Ending = fn(&mut VirtualDom);
    let endings: [(&str, &str, Ending); 6] = [
        ("a drop", THREE, |dom| {
            press(dom, "One");
            enter(dom, "Three", "after");
            release(dom, "Three", "after");
        }),
        (
            "a cancel (Esc, a release outside, a button no longer held)",
            THREE,
            |dom| {
                press(dom, "One");
                enter(dom, "Three", "after");
                let (mine, status) = (drag(), signals().status);
                dom.in_scope(ScopeId::ROOT, || super::cancel(mine, status));
            },
        ),
        ("a release over the tree on no zone", THREE, |dom| {
            press(dom, "One");
            let tree = elements_in(dom)
                .into_iter()
                .find(|e| {
                    e.attr("class")
                        .is_some_and(|c| c.starts_with("document-map-tree"))
                })
                .and_then(|e| e.id)
                .expect("the tree has a handler");
            mouse(dom, tree, "mouseup");
        }),
        ("a release where nothing would change", THREE, |dom| {
            press(dom, "One");
            enter(dom, "Two", "before");
            release(dom, "Two", "before");
        }),
        ("a release over a zone that is refused", UNDER, |dom| {
            press(dom, "A");
            enter(dom, "B", "into");
            release(dom, "B", "into");
        }),
        ("a document that changed under the drag", THREE, |dom| {
            press(dom, "One");
            let mut session = signals().session;
            dom.in_scope(ScopeId::ROOT, || {
                let id = session.peek().document_map_nodes().children[1].id;
                session
                    .write()
                    .focus(omriss_ui::node_id_from_raw(id))
                    .unwrap();
                session.write().rename_focused("Deux").unwrap();
            });
            settle(dom);
            enter(dom, "Three", "after");
        }),
    ];
    for (name, text, ending) in endings {
        let mut dom = mounted(text);
        ending(&mut dom);
        settle(&mut dom);
        assert!(drag().peek().is_none(), "after {name}: a drag is still on");
        assert_eq!(zones_on_screen(&dom), 0, "after {name}");
        assert_eq!(tree_class(&dom), "document-map-tree", "after {name}");

        // The next drag: a fresh one, which a cancel ends and which changes nothing.
        let before = source();
        let rows = signals().session.peek().document_map_nodes().children.len();
        assert!(rows >= 3, "after {name}");
        let titles: Vec<String> = signals()
            .session
            .peek()
            .document_map_nodes()
            .children
            .iter()
            .map(|n| n.title.clone())
            .collect();
        press(&mut dom, &titles[2]);
        assert!(
            drag().peek().as_ref().is_some_and(super::Drag::is_fresh),
            "after {name}: the next drag does not begin empty"
        );
        enter(&mut dom, &titles[0], "after");
        assert!(drag().peek().is_some(), "after {name}");
        let (mine, status) = (drag(), signals().status);
        dom.in_scope(ScopeId::ROOT, || super::cancel(mine, status));
        settle(&mut dom);
        assert!(
            drag().peek().is_none(),
            "after {name}: the cancel did not end it"
        );
        assert_eq!(self::status(), "status.drop_cancelled", "after {name}");
        assert_eq!(
            source(),
            before,
            "after {name}: a cancelled drag moved a section"
        );
        assert_eq!(zones_on_screen(&dom), 0, "after {name}");
    }
}

/// The cause of RFC-092 §12.4 is in the page, not in the drag's state: a press in the Map that is moved into the Writing
/// Area selects text there, and the page then swallows the next drag's Esc. The page script says no to a selection that a
/// press in the Map starts, and stops saying it when the button is up. (The page itself is checked with the real pointer:
/// `scripts/gui/regress-map-drop.sh`, case 7.)
#[test]
fn the_pages_script_does_not_let_a_press_in_the_map_select_text() {
    let script = include_str!("../drag_window.rs");
    for needed in [
        "const onDown = (e) => { const t = tree(); pressed = e.button === 0 && !!t && t.contains(e.target); };",
        "const onSelect = (e) => { if (pressed) e.preventDefault(); };",
        "window.addEventListener('mousedown', onDown, true);",
        "document.addEventListener('selectstart', onSelect, true);",
        "document.removeEventListener('selectstart', onSelect, true);",
        "const onUp = (e) => { pressed = false;",
        "const onMove = (e) => { if (e.buttons === 0) pressed = false;",
    ] {
        assert!(script.contains(needed), "the page script lacks: {needed}");
    }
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

// ── the user's titles keep their own language in the drop's words (RFC-092 §12 item 4, RFC-079 §9) ──────────────────

/// The caption, and the live region it is: each title is an element of its own with `lang=""`; the words around them are
/// the interface's, in no element that says otherwise.
#[test]
fn the_captions_titles_are_their_own_language_and_its_words_are_not() {
    let mut dom = mounted("# A\n\n## B\n\n# C\n");
    press(&mut dom, "A");
    enter(&mut dom, "C", "after");
    let (open, inner) = element(&markup(&dom), "div", "map-drop-caption");
    assert_eq!(theirs(&inner), vec!["A", "C"], "{inner}");
    assert!(
        !open.contains("lang="),
        "the live region itself has no language of its own: {open}"
    );
    assert!(open.contains("aria-live=\"polite\""), "{open}");
    let words = around(&inner);
    assert_eq!(
        words, "Drop here to move \u{201c}\u{201d} after \u{201c}\u{201d}.",
        "{inner}"
    );
    assert!(!words.contains("lang="), "{words}");
    // A refusal: the dragged title is theirs; the reason is the interface's words.
    enter(&mut dom, "B", "into");
    let (_, inner) = element(&markup(&dom), "div", "map-drop-caption");
    assert_eq!(theirs(&inner), vec!["A"], "{inner}");
    assert!(!around(&inner).contains("lang="), "{inner}");
    // And where nothing would change.
    enter(&mut dom, "C", "before");
    let (_, inner) = element(&markup(&dom), "div", "map-drop-caption");
    assert!(read(&inner).contains("already there"), "{inner}");
    assert!(!inner.is_empty());
}

/// The status line after a drop: the same, and a message that came after it is the line's, whole.
#[test]
fn the_status_lines_titles_are_their_own_language_and_its_words_are_not() {
    let mut dom = mounted(THREE);
    press(&mut dom, "One");
    enter(&mut dom, "Three", "before");
    release(&mut dom, "Three", "before");
    let (open, inner) = element(&markup(&dom), "span", "status-routine");
    assert_eq!(theirs(&inner), vec!["One", "Three"], "{inner}");
    assert!(!open.contains("lang="), "{open}");
    assert_eq!(
        around(&inner),
        "Moved \u{201c}\u{201d} before \u{201c}\u{201d}.",
        "{inner}"
    );
    assert_eq!(read(&inner), status());
    // The line says something else, as any writer may: the pieces are not used for it.
    let mut status = signals().status;
    dom.in_scope(ScopeId::ROOT, || status.set("status.ready".into()));
    settle(&mut dom);
    let (_, inner) = element(&markup(&dom), "span", "status-routine");
    assert!(theirs(&inner).is_empty(), "{inner}");
    assert_eq!(read(&inner), "Ready");
}

/// A title that is not plain (markup characters, a brace, a name that looks like a placeholder) is the user's text,
/// whole, in its element, and the words around it are unchanged.
#[test]
fn a_title_with_markup_or_braces_in_it_is_theirs_whole() {
    let mut dom = mounted("# Fish & chips < {target}\n\nx\n\n# Two\n\ny\n");
    press(&mut dom, "Fish & chips < {target}");
    enter(&mut dom, "Two", "after");
    release(&mut dom, "Two", "after");
    let (_, inner) = element(&markup(&dom), "span", "status-routine");
    assert_eq!(
        theirs(&inner),
        vec!["Fish & chips < {target}", "Two"],
        "{inner}"
    );
    assert_eq!(
        around(&inner),
        "Moved \u{201c}\u{201d} after \u{201c}\u{201d}."
    );
    assert!(
        !inner.contains("<b>"),
        "the markup of a title is not the page's: {inner}"
    );
}
