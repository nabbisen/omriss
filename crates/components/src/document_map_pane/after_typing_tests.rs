//! RFC-090 §14.1, §14.2: **a node is found after a commit by where its heading is.** The states here are
//! the ones the app reaches: the Document Map and the Writing Area on screen together, a key typed into
//! the field (a heading among it), and then a click, on a row, on a row's menu, on a card. Nothing renders
//! between the typing and the click, as with a click that beats the next frame, so the handler that runs
//! is the one made for the document before the typing: its ids are the old ones.

use std::cell::Cell;

use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::Locale;

use super::DocumentMapPane;
use crate::FocusedContentPane;
use crate::test_keys::{click, click_without_rendering, settle};
use crate::test_texts::{Rendered, elements_in};

const DOC: &str = "# One\n\nalpha\n\n## Inner\n\ndeep\n\n# Two\n\nbeta\n\n# Three\n\ngamma\n";

/// A heading typed at the end of One's own text: Inner and every id after One's are renamed by it.
const TYPED_HEADING: &str = "# Added by typing\nx\n\n";

#[derive(Clone, Copy)]
struct Signals {
    session: Signal<EditorSession>,
    draft: Signal<String>,
    status: Signal<String>,
}

thread_local! {
    static SIGNALS: Cell<Option<Signals>> = const { Cell::new(None) };
    static OPENING: Cell<&'static str> = const { Cell::new(DOC) };
}

fn host() -> Element {
    let session = use_signal(|| {
        let mut s = EditorSession::open(OPENING.with(Cell::get).to_string(), None).unwrap();
        let one = s.outline_items()[0].id;
        s.focus(one).unwrap();
        s
    });
    let draft = use_signal(|| session.peek().current_snapshot().unwrap().body);
    let status = use_signal(String::new);
    SIGNALS.with(|c| {
        c.set(Some(Signals {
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
        FocusedContentPane {
            session,
            locale: use_signal(|| Locale::En),
            draft,
            status,
            preview_open: use_signal(|| false),
        }
    }
}

fn mounted(doc: &'static str) -> VirtualDom {
    OPENING.with(|o| o.set(doc));
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    settle(&mut dom);
    let _ = crate::field::page_stand_in::take();
    dom
}

fn signals() -> Signals {
    SIGNALS.with(Cell::get).expect("mounted")
}

/// What the user typed into the field, which Rust has received but not committed.
fn type_into_the_field(dom: &mut VirtualDom, text: &str) {
    dom.in_scope(ScopeId::ROOT, || {
        let draft = signals().draft;
        let typed = format!("{}{text}", draft.peek());
        crate::input_ledger::received(draft, typed);
    });
}

fn text_of(f: impl FnOnce(Signals) -> String) -> String {
    f(signals())
}

fn source() -> String {
    text_of(|s| s.session.peek().source().to_string())
}

fn status() -> String {
    text_of(|s| s.status.peek().clone())
}

fn draft() -> String {
    text_of(|s| s.draft.peek().clone())
}

/// The title of the section the session shows.
fn shown_title() -> String {
    text_of(|s| {
        s.session
            .peek()
            .current_snapshot()
            .map(|snap| snap.title)
            .unwrap_or_default()
    })
}

/// The body of the section the session shows: what the field must hold.
fn shown_body() -> String {
    text_of(|s| {
        s.session
            .peek()
            .current_snapshot()
            .map(|snap| snap.body)
            .unwrap_or_default()
    })
}

fn find(dom: &VirtualDom, class: &str, text: &str) -> Rendered {
    elements_in(dom)
        .into_iter()
        .find(|e| {
            e.attr("class")
                .is_some_and(|c| c.split_whitespace().any(|c| c == class))
                && e.text.contains(text)
        })
        .unwrap_or_else(|| panic!("no .{class} with {text:?}"))
}

fn click_on(dom: &mut VirtualDom, class: &str, text: &str, render_first: bool) {
    let id = find(dom, class, text).id.expect("it listens");
    if render_first {
        click(dom, id);
    } else {
        click_without_rendering(dom, id);
    }
}

/// The ⋯ button of the row of the section titled `title`, as the document is now.
fn menu_button(dom: &VirtualDom, title: &str) -> dioxus::dioxus_core::ElementId {
    let raw = text_of(|s| {
        s.session
            .peek()
            .outline_items()
            .into_iter()
            .find(|i| i.title == title)
            .unwrap_or_else(|| panic!("no {title}"))
            .id
            .0
            .to_string()
    });
    let wanted = format!("row-actions-{raw}");
    elements_in(dom)
        .into_iter()
        .find(|e| e.attr("id") == Some(wanted.as_str()))
        .and_then(|e| e.id)
        .unwrap_or_else(|| panic!("no menu button for {title}"))
}

fn count(text: &str, of: &str) -> usize {
    text.matches(of).count()
}

fn position(text: &str, of: &str) -> usize {
    text.find(of)
        .unwrap_or_else(|| panic!("no {of:?} in {text:?}"))
}

/// A row, clicked after a heading was typed before it. The id that named Two now names the typed heading.
#[test]
fn a_row_clicked_after_typing_a_heading_opens_the_section_it_was() {
    let mut dom = mounted(DOC);
    type_into_the_field(&mut dom, TYPED_HEADING);
    click_on(&mut dom, "dx-swdir-row", "Two", false);
    settle(&mut dom);
    assert_eq!(
        count(&source(), "# Added by typing"),
        1,
        "what was typed is committed once"
    );
    assert_eq!(shown_title(), "Two", "the row that was clicked");
    // And the row marked as selected is Two's, not the one the old id names now.
    let _ = find(&dom, "dx-swdir-row--selected", "Two");
    assert!(
        !elements_in(&dom).iter().any(|e| e
            .attr("class")
            .is_some_and(|c| c.contains("dx-swdir-row--selected"))
            && e.text.contains("Added by typing")),
        "the typed heading's row is the selected one"
    );
    assert_eq!(
        draft(),
        shown_body(),
        "the field shows the section that is open"
    );
    assert_eq!(status(), "");
}

/// A card, the same: the child card of Inner, whose heading moves under the typed one.
#[test]
fn a_card_clicked_after_typing_a_heading_opens_the_section_it_was() {
    let mut dom = mounted(DOC);
    type_into_the_field(&mut dom, TYPED_HEADING);
    click_on(&mut dom, "child-card", "Inner", false);
    settle(&mut dom);
    assert_eq!(count(&source(), "# Added by typing"), 1);
    assert_eq!(shown_title(), "Inner");
    assert_eq!(draft(), shown_body());
    assert_eq!(status(), "");
}

/// A row's menu, opened after the same typing: it is the menu of Two, and its action is done to Two.
#[test]
fn a_menu_opened_after_typing_a_heading_is_the_menu_of_the_section_it_was_opened_on() {
    let mut dom = mounted(DOC);
    // Two's ⋯, as the page was drawn before the typing: its handler holds Two's old id.
    let two = menu_button(&dom, "Two");
    type_into_the_field(&mut dom, TYPED_HEADING);
    click_without_rendering(&mut dom, two);
    settle(&mut dom);
    assert_eq!(
        shown_title(),
        "Two",
        "the menu is of the section it was opened on"
    );
    let two_row = format!(
        "row-actions-{}",
        text_of(|s| {
            s.session
                .peek()
                .outline_items()
                .into_iter()
                .find(|i| i.title == "Two")
                .unwrap()
                .id
                .0
                .to_string()
        })
    );
    assert!(
        elements_in(&dom)
            .iter()
            .any(|e| e.attr("class") == Some("row-menu-btn")
                && e.attr("aria-expanded") == Some("true")
                && e.attr("id") == Some(two_row.as_str())),
        "the open menu is on Two's row"
    );
    let up: Vec<_> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.tag == "button" && e.text == "Move up")
        .collect();
    assert_eq!(up.len(), 1, "one menu is open");
    click(&mut dom, up[0].id.expect("it listens"));
    let source = source();
    assert!(
        position(&source, "# Two") < position(&source, "# Added by typing"),
        "Two moved up, over the typed heading: {source:?}"
    );
    assert_eq!(count(&source, "# Added by typing"), 1);
}

/// The labels of the Map's rows, as they are drawn.
fn rows(dom: &VirtualDom) -> Vec<String> {
    elements_in(dom)
        .into_iter()
        .filter(|e| e.attr("class") == Some("dx-swdir-label"))
        .map(|e| e.text)
        .collect()
}

/// RFC-090 §15.1: ⋯ commits what was typed, and the Map shows the outline that made.
#[test]
fn the_rows_are_the_new_outline_after_a_menu_commits_a_typed_heading() {
    let mut dom = mounted(DOC);
    assert_eq!(rows(&dom), ["One", "Two", "Three"]);
    let two = menu_button(&dom, "Two");
    type_into_the_field(&mut dom, TYPED_HEADING);
    click_without_rendering(&mut dom, two);
    settle(&mut dom);
    // Every row of the document as it is now (Inner, under the typed heading, is closed).
    assert_eq!(rows(&dom), ["One", "Added by typing", "Two", "Three"]);
}

/// §15.5: every ⋯ names the button focus returns to while the menu is open: the opened section's.
#[test]
fn focus_returns_to_the_button_of_the_section_that_was_opened() {
    let mut dom = mounted(DOC);
    let returns = |dom: &VirtualDom| -> Vec<Option<String>> {
        elements_in(dom)
            .into_iter()
            .filter(|e| e.attr("class") == Some("row-menu-btn"))
            .map(|e| e.attr("data-focus-return").map(str::to_string))
            .collect()
    };
    assert!(returns(&dom).iter().all(Option::is_none), "no menu is open");
    let pressed = menu_button(&dom, "Two");
    type_into_the_field(&mut dom, TYPED_HEADING);
    click_without_rendering(&mut dom, pressed);
    settle(&mut dom);
    let now = text_of(|s| {
        s.session
            .peek()
            .current_snapshot()
            .unwrap()
            .node_id
            .0
            .to_string()
    });
    let wanted = Some(format!("row-actions-{now}"));
    let all = returns(&dom);
    assert!(
        !all.is_empty() && all.iter().all(|r| *r == wanted),
        "{all:?}"
    );
    assert_eq!(shown_title(), "Two");
}

/// A menu on the focused node, typed into, then an action: the typing is in the menu's own section, after
/// its heading, so its id cannot change, and the action is done.
#[test]
fn a_menu_on_the_focused_node_runs_its_action_after_typing_in_that_node() {
    let mut dom = mounted(DOC);
    let one = menu_button(&dom, "One");
    click(&mut dom, one);
    assert_eq!(shown_title(), "One");
    type_into_the_field(&mut dom, TYPED_HEADING);
    let down: Vec<_> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.tag == "button" && e.text == "Move down")
        .collect();
    assert_eq!(down.len(), 1, "the menu is open");
    click_without_rendering(&mut dom, down[0].id.expect("it listens"));
    settle(&mut dom);
    let source = source();
    assert_eq!(count(&source, "# Added by typing"), 1);
    assert!(
        position(&source, "# Added by typing") < position(&source, "# One"),
        "One moved down, past the section its own typing made: {source:?}"
    );
    assert_ne!(status(), "error.struct.stale_node", "nothing stopped it");
}

// ── the two stops, with the field on screen ─────────────────────────────────────

/// Typing opens a code fence that swallows Two's heading: the section the row was is gone. Nothing is
/// opened, the status says so, and the field shows the document as it is.
#[test]
fn a_row_whose_heading_the_typing_swallowed_is_not_opened_and_the_field_shows_the_document() {
    let mut dom = mounted(DOC);
    type_into_the_field(&mut dom, "```\n");
    click_on(&mut dom, "dx-swdir-row", "Two", false);
    settle(&mut dom);
    assert_eq!(status(), "error.struct.stale_node");
    assert_eq!(shown_title(), "One", "nothing was opened");
    assert_eq!(
        draft(),
        shown_body(),
        "the field shows what the session shows"
    );
    // A field was on screen, so the document as it is was written into it.
    assert!(
        !crate::field::page_stand_in::take().is_empty(),
        "the field was shown the document as it is"
    );
}

/// The same for a menu being opened: the ⋯ of a row whose heading the typing swallowed opens no menu
/// and opens nothing.
#[test]
fn a_menu_opened_on_a_row_whose_heading_the_typing_swallowed_is_not_opened() {
    let mut dom = mounted(DOC);
    let two = menu_button(&dom, "Two");
    type_into_the_field(&mut dom, "```\n");
    click_without_rendering(&mut dom, two);
    settle(&mut dom);
    assert_eq!(status(), "error.struct.stale_node");
    assert_eq!(shown_title(), "One", "nothing was opened");
    assert_eq!(draft(), shown_body());
    assert!(
        elements_in(&dom)
            .iter()
            .all(|e| !(e.tag == "button" && e.text == "Move up")),
        "no menu is open"
    );
}

/// The sections whose ⋯ asks for focus, each with the number it asks by (RFC-090 §16.5).
fn asking_for_focus(dom: &VirtualDom) -> Vec<(String, String)> {
    let (structure_root, _) = (signals().session.peek().document_map_nodes(), ());
    fn title_of(node: &omriss_ui::DocumentMapNode, wanted: &str) -> Option<String> {
        if format!("row-actions-{}", node.id) == wanted {
            return Some(node.title.clone());
        }
        node.children.iter().find_map(|c| title_of(c, wanted))
    }
    elements_in(dom)
        .into_iter()
        .filter_map(|e| {
            let n = e.attr("data-focus-take")?.to_string();
            let title = title_of(&structure_root, e.attr("id")?)?;
            Some((title, n))
        })
        .collect()
}

/// Opens the ⋯ of `title` and chooses the action whose words are under `key`.
fn choose(dom: &mut VirtualDom, title: &str, key: &str) {
    let button = menu_button(dom, title);
    click(dom, button);
    click_on(
        dom,
        "row-menu-item",
        omriss_ui::i18n::t(Locale::En, key),
        true,
    );
    settle(dom);
}

/// §16.5: after a Move, the ⋯ that takes focus is the moved section's, not the one that now has the
/// id the menu was opened on; and each move asks anew.
#[test]
fn after_a_move_the_moved_sections_button_asks_for_focus() {
    let mut dom = mounted(DOC);
    assert!(asking_for_focus(&dom).is_empty());
    choose(&mut dom, "Two", "document_map.action.move_down");
    assert!(position(&source(), "# Three") < position(&source(), "# Two"));
    assert_eq!(asking_for_focus(&dom), [("Two".into(), "1".into())]);
    choose(&mut dom, "Two", "document_map.action.move_up");
    assert!(position(&source(), "# Two") < position(&source(), "# Three"));
    assert_eq!(asking_for_focus(&dom), [("Two".into(), "2".into())]);
}

/// Moved into the section before it, whose branch is closed: the branch is opened, so that the button
/// is there to take focus. And out again.
#[test]
fn a_section_moved_into_a_closed_branch_is_shown_and_asks_for_focus() {
    let mut dom = mounted(DOC);
    assert_eq!(rows(&dom), ["One", "Two", "Three"]);
    choose(
        &mut dom,
        "Three",
        "document_map.action.move_inside_previous",
    );
    assert!(source().contains("## Three"), "{:?}", source());
    assert!(
        rows(&dom).contains(&"Three".to_string()),
        "{:?}",
        rows(&dom)
    );
    assert_eq!(asking_for_focus(&dom), [("Three".into(), "1".into())]);
}
