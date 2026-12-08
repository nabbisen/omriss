//! RFC-059 §12.1, level 2: the Document Map row menu declares itself a
//! containing scope that takes the arrow keys. Mounted in a bare `VirtualDom`;
//! see `focus/tests.rs` for how the template is read.

use dioxus::dioxus_core::{TemplateAttribute, TemplateNode};
use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::Locale;

use super::NodeRowMenu;
use crate::focus::tests::first_element_root;

#[test]
fn the_row_menu_contains_focus_and_takes_arrows() {
    fn host() -> Element {
        let session = use_signal(|| EditorSession::open("# One\nbody\n".into(), None).unwrap());
        let node = session.read().document_map_nodes().children[0].clone();
        rsx! {
            NodeRowMenu {
                node,
                session,
                locale: use_signal(Locale::default),
                draft: use_signal(String::new),
                status: use_signal(String::new),
                request: use_signal(|| None),
                menu_open_for: use_signal(|| None),
                moved: use_signal(|| None),
            }
        }
    }
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    let menu = first_element_root(&dom, dom.base_scope().root_node())
        .expect("the menu renders an element");
    let Some(TemplateNode::Element { attrs, .. }) = menu.template.roots.first() else {
        unreachable!()
    };
    let has = |wanted: &str, value: &str| {
        attrs.iter().any(|a| {
            matches!(a, TemplateAttribute::Static { name, value: v, .. }
                if *name == wanted && *v == value)
        })
    };
    assert!(has("data-focus-scope", "contain"));
    assert!(has("data-focus-arrows", "true"));
    assert!(has("role", "menu"));
}

// ── RFC-090 §13.2: Rename and Delete take the same first half as the other actions ───────────────

mod rename_and_delete {
    use std::cell::Cell;

    use dioxus::dioxus_core::{ElementId, ScopeId};
    use dioxus::prelude::*;
    use omriss_core::NodeId;
    use omriss_ui::i18n::Locale;
    use omriss_ui::{DocumentMapNode, EditorSession, node_id_from_raw};

    use super::super::NodeRowMenu;
    use crate::structure_request::StructureRequest;
    use crate::test_keys::{click, click_without_rendering, settle};
    use crate::test_texts::elements_in;

    /// The session, the status, the request and the open menu the menu was mounted with.
    type Mounted = (
        Signal<EditorSession>,
        Signal<String>,
        Signal<Option<StructureRequest>>,
        Signal<Option<u64>>,
    );

    thread_local! {
        static SIGNALS: Cell<Option<Mounted>> = const { Cell::new(None) };
        static GONE: Cell<bool> = const { Cell::new(false) };
    }

    const DOC: &str = "# One\nbody one\n\n# Two\nbody two\n";

    /// The menu of the section "Two", open, or of one that is not in the document (`GONE`), while the
    /// user reads "One".
    fn host() -> Element {
        let session = use_signal(|| {
            let mut s = EditorSession::open(DOC.to_string(), None).unwrap();
            let one = s.document_map_nodes().children[0].id;
            s.focus(node_id_from_raw(one)).unwrap();
            s
        });
        let status = use_signal(String::new);
        let request: Signal<Option<StructureRequest>> = use_signal(|| None);
        // The row as it was when the menu opened: the Map's tree, not the document of this instant.
        let node = use_hook(|| {
            let mut node: DocumentMapNode = session.peek().document_map_nodes().children[1].clone();
            if GONE.with(Cell::get) {
                node.id = NodeId(0xdead_beef).0;
            }
            node
        });
        let menu_open_for = use_signal(|| Some(node.id));
        SIGNALS.with(|c| c.set(Some((session, status, request, menu_open_for))));
        rsx! {
            NodeRowMenu {
                node,
                session,
                locale: use_signal(Locale::default),
                draft: use_signal(String::new),
                status,
                request,
                menu_open_for,
                moved: use_signal(|| None),
            }
        }
    }

    fn mounted(gone: bool) -> VirtualDom {
        GONE.with(|g| g.set(gone));
        let mut dom = VirtualDom::new(host);
        dom.rebuild_in_place();
        settle(&mut dom);
        dom
    }

    fn button(dom: &VirtualDom, label: &str) -> Option<ElementId> {
        elements_in(dom)
            .into_iter()
            .find(|e| e.tag == "button" && e.text == label)
            .and_then(|e| e.id)
    }

    /// "Two" is deleted, and the user is back on "One"; nothing is rendered yet.
    fn two_goes(dom: &mut VirtualDom) {
        let (mut session, ..) = SIGNALS.with(Cell::get).unwrap();
        dom.in_scope(ScopeId::ROOT, || {
            let mut s = session.write();
            let nodes = s.document_map_nodes();
            let (one, two) = (nodes.children[0].id, nodes.children[1].id);
            s.focus(node_id_from_raw(two)).unwrap();
            s.delete_focused().unwrap();
            s.focus(node_id_from_raw(one)).unwrap();
        });
    }

    fn outcome(dom: &mut VirtualDom) -> (Option<StructureRequest>, String, String, Option<u64>) {
        let (session, status, request, open) = SIGNALS.with(Cell::get).unwrap();
        dom.in_scope(ScopeId::ROOT, || {
            let title = session
                .peek()
                .current_snapshot()
                .map(|s| s.title)
                .unwrap_or_default();
            (*request.peek(), status.peek().clone(), title, *open.peek())
        })
    }

    #[test]
    fn rename_and_delete_of_a_section_that_is_there_ask_for_their_dialog() {
        for (label, expected) in [
            ("Rename", StructureRequest::Rename),
            ("Delete", StructureRequest::Delete),
        ] {
            let mut dom = mounted(false);
            let at = button(&dom, label).unwrap();
            click(&mut dom, at);
            let (request, status, title, _) = outcome(&mut dom);
            assert_eq!(request, Some(expected), "{label}");
            assert_eq!(status, "", "{label}");
            assert_eq!(title, "Two", "the session moved to the section pointed at");
        }
    }

    /// The section went between the last render and the click: no dialog about the section the user
    /// is reading.
    #[test]
    fn rename_and_delete_of_a_section_that_is_gone_ask_for_nothing_and_say_so() {
        for label in ["Rename", "Delete"] {
            let mut dom = mounted(false);
            let at = button(&dom, label).unwrap();
            two_goes(&mut dom);
            click_without_rendering(&mut dom, at);
            let (request, status, title, _) = outcome(&mut dom);
            assert_eq!(request, None, "{label}: a dialog about the wrong section");
            assert_eq!(status, "error.struct.stale_node", "{label}");
            assert_eq!(title, "One", "{label}: the session did not move");
        }
    }

    // ── RFC-078 §9.3: a menu whose node is gone closes ───────────────────────────────────────────

    #[test]
    fn a_menu_whose_node_goes_while_it_is_open_closes_and_shows_nothing() {
        let mut dom = mounted(false);
        assert!(button(&dom, "Rename").is_some());
        assert!(outcome(&mut dom).3.is_some(), "open");
        two_goes(&mut dom);
        settle(&mut dom);
        assert_eq!(outcome(&mut dom).3, None, "closed");
        assert!(
            !elements_in(&dom).iter().any(|e| e.tag == "button"),
            "nothing of what was so when it opened"
        );
    }

    #[test]
    fn a_menu_for_a_node_that_is_not_there_shows_nothing_and_closes() {
        let mut dom = mounted(true);
        assert!(!elements_in(&dom).iter().any(|e| e.tag == "button"));
        assert_eq!(outcome(&mut dom).3, None);
    }

    /// A change that leaves the node where it is leaves its menu open.
    #[test]
    fn a_menu_whose_node_is_still_there_stays_open() {
        let mut dom = mounted(false);
        let (mut session, ..) = SIGNALS.with(Cell::get).unwrap();
        dom.in_scope(ScopeId::ROOT, || {
            session.write().rename_focused("Uno").unwrap();
        });
        settle(&mut dom);
        assert!(outcome(&mut dom).3.is_some());
        assert!(button(&dom, "Rename").is_some());
    }
}

// ── RFC-090 §9, §10: after a row-menu operation, the view is where the document is ───────────────

mod after_an_operation {
    use std::cell::RefCell;

    use dioxus::prelude::*;
    use omriss_core::{EditResult, NodeId, StructuralEditError};
    use omriss_ui::{DocumentMapNode, EditorSession, node_id_from_raw};

    use super::super::run_on_node;
    use crate::draft_sync::{Before, sync};

    type Panic = Box<dyn std::any::Any + Send>;
    type Operation = fn(&mut EditorSession) -> Result<EditResult, StructuralEditError>;

    thread_local! {
        static BODY: RefCell<Option<fn()>> = const { RefCell::new(None) };
        static FAILURE: RefCell<Option<Panic>> = const { RefCell::new(None) };
    }

    /// Runs `body` once inside a Dioxus runtime (the signals need one) and re-raises its panic.
    fn in_runtime(body: fn()) {
        fn root() -> Element {
            use_hook(|| {
                let body = BODY.with(|b| b.borrow().expect("body set"));
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
                FAILURE.with(|f| *f.borrow_mut() = outcome.err());
            });
            rsx! {}
        }
        BODY.with(|b| *b.borrow_mut() = Some(body));
        FAILURE.with(|f| *f.borrow_mut() = None);
        let mut dom = VirtualDom::new(root);
        dom.rebuild_in_place();
        if let Some(panic) = FAILURE.with(|f| f.borrow_mut().take()) {
            std::panic::resume_unwind(panic);
        }
    }

    const DOC: &str = "# One\nbody one\n\n# Two\nbody two\n\n###### Deep\ndeep body\n";

    fn find(node: &DocumentMapNode, title: &str) -> Option<NodeId> {
        if node.title == title {
            return Some(node_id_from_raw(node.id));
        }
        node.children.iter().find_map(|c| find(c, title))
    }

    /// The user is reading `viewing`; the row menu of `target` runs `operation`. Returns what is
    /// on the screen afterwards: the field's text, the node the session shows, the status.
    fn run(
        viewing: &str,
        target: &str,
        operation: Operation,
    ) -> (
        String,
        Signal<EditorSession>,
        Signal<String>,
        Signal<String>,
    ) {
        let mut session = Signal::new(EditorSession::open(DOC.to_string(), None).unwrap());
        let view_id = find(&session.read().document_map_nodes(), viewing).unwrap();
        session.write().focus(view_id).unwrap();
        let mut draft = Signal::new(String::new());
        let status = Signal::new(String::new());
        sync(&session, &mut draft, status, Before::moving(&session));
        let text_before = draft.read().clone();
        assert!(
            !text_before.is_empty(),
            "precondition: the field shows {viewing}"
        );
        let target_id = find(&session.read().document_map_nodes(), target).unwrap();
        run_on_node(session, draft, status, target_id, operation);
        (text_before, session, draft, status)
    }

    /// The node the session shows, and the text of it: what the field must hold. A join leaves
    /// the session on no section; the field then holds nothing.
    fn shown(session: &Signal<EditorSession>) -> (String, String) {
        session
            .read()
            .current_snapshot()
            .map(|snapshot| (snapshot.title, snapshot.body))
            .unwrap_or_default()
    }

    /// One refused operation, by name: the document did not change, the session is on the node
    /// that was pointed at, the field holds *that* node's text, and the status says it was not
    /// done. Before the re-sync the field kept the text of the section the user was reading.
    fn refused(name: &str, viewing: &str, target: &str, operation: Operation) {
        let (text_before, session, draft, status) = run(viewing, target, operation);
        assert_eq!(
            session.read().source(),
            DOC,
            "{name}: a refused operation changes nothing"
        );
        let (title, body) = shown(&session);
        assert_eq!(
            title, target,
            "{name}: the session is on the node it was pointed at"
        );
        assert_eq!(
            *draft.read(),
            body,
            "{name}: the field holds the text of {title:?}, not of {viewing:?} ({text_before:?})"
        );
        assert_ne!(
            *draft.read(),
            text_before,
            "{name}: the field changed with the view"
        );
        assert!(
            status.read().starts_with("error."),
            "{name}: the status says it was not done, got {:?}",
            status.read()
        );
    }

    #[test]
    fn a_refused_move_up_leaves_the_field_on_the_node_the_session_shows() {
        in_runtime(|| refused("move up", "Two", "One", |s| s.move_focused_up()));
    }

    #[test]
    fn a_refused_move_down_leaves_the_field_on_the_node_the_session_shows() {
        in_runtime(|| refused("move down", "One", "Two", |s| s.move_focused_down()));
    }

    #[test]
    fn a_refused_move_in_leaves_the_field_on_the_node_the_session_shows() {
        // H6 cannot go deeper.
        in_runtime(|| refused("move in", "One", "Deep", |s| s.demote_focused()));
    }

    #[test]
    fn a_refused_move_out_leaves_the_field_on_the_node_the_session_shows() {
        // H1 cannot go further out.
        in_runtime(|| refused("move out", "Two", "One", |s| s.promote_focused()));
    }

    #[test]
    fn a_refused_join_leaves_the_field_on_the_node_the_session_shows() {
        in_runtime(|| refused("join", "Two", "One", |s| s.merge_focused_up()));
    }

    #[test]
    fn a_done_operation_leaves_the_field_on_the_node_the_session_shows_too() {
        in_runtime(|| {
            // The user reads Two; the row menu of Two joins it into One. The join removes Two, and
            // the session is left on no section: the view is the outline, and the field holds nothing
            // (One's text, with Two's added, is in the document, not in the field).
            let (text_before, session, draft, status) = run("Two", "Two", |s| s.merge_focused_up());
            assert_ne!(session.read().source(), DOC, "the join was done");
            let (title, body) = shown(&session);
            assert_eq!(title, "", "no section is open after the join");
            assert_eq!(
                *draft.read(),
                body,
                "the field holds what the view shows: nothing"
            );
            assert_ne!(
                *draft.read(),
                text_before,
                "the field followed the document: {title:?}"
            );
            assert!(!status.read().starts_with("error."), "{:?}", status.read());
        });
    }

    // ── RFC-090 §13.2, §13.3, §13.6: when the action does not run, and what the status says ──────

    use std::cell::Cell;

    /// Runs an operation that says whether it ran.
    fn run_noting(
        viewing: &str,
        target: NodeId,
        typed: Option<&str>,
        words: &str,
    ) -> (bool, Signal<EditorSession>, Signal<String>, Signal<String>) {
        let mut session = Signal::new(EditorSession::open(DOC.to_string(), None).unwrap());
        let view_id = find(&session.read().document_map_nodes(), viewing).unwrap();
        session.write().focus(view_id).unwrap();
        let mut draft = Signal::new(String::new());
        let status = Signal::new(words.to_string());
        sync(&session, &mut draft, status, Before::moving(&session));
        if let Some(text) = typed {
            draft.set(text.to_string());
        }
        let ran = Cell::new(false);
        run_on_node(session, draft, status, target, |s| {
            ran.set(true);
            s.move_focused_up()
        });
        (ran.get(), session, draft, status)
    }

    /// §13.2: the focus is refused (the section is gone): nothing runs on the section the user
    /// was reading, the field shows where the session is, and the status says it is gone.
    #[test]
    fn a_menu_for_a_section_that_is_gone_does_nothing_to_the_one_being_read() {
        in_runtime(|| {
            let gone = NodeId(0xdead_beef);
            let (ran, session, draft, status) = run_noting("Two", gone, None, "");
            assert!(
                !ran,
                "the operation ran on the section the user was reading"
            );
            assert_eq!(session.read().source(), DOC, "nothing changed");
            let (title, body) = shown(&session);
            assert_eq!(title, "Two", "the session did not move");
            assert_eq!(*draft.read(), body, "the field shows the section it is on");
            assert_eq!(*status.read(), "error.struct.stale_node");
        });
    }

    /// §14.1: the commit of what was pending adds a heading before the section, so the menu's id names
    /// another section by then. The section is found by where its heading is: the operation runs on it.
    /// (The states the app reaches, with the map and the field on screen, are in `after_typing_tests`.)
    #[test]
    fn a_commit_that_adds_a_heading_before_the_section_does_not_change_which_section_it_is() {
        in_runtime(|| {
            let target = {
                let s = EditorSession::open(DOC.to_string(), None).unwrap();
                find(&s.document_map_nodes(), "Two").unwrap()
            };
            let (ran, session, draft, status) = run_noting(
                "One",
                target,
                Some("body one\n\n# Added by typing\nmore\n"),
                "",
            );
            assert!(ran, "the operation did not run on a section that is there");
            let source = session.read().source().to_string();
            assert!(
                source.find("# Two") < source.find("# Added by typing"),
                "Two moved up, not the section the id names now: {source:?}"
            );
            assert_eq!(*status.read(), "");
            // A move leaves the session on the same place in the list (as it always has), and the field
            // shows what is there.
            let (_, body) = shown(&session);
            assert_eq!(
                *draft.read(),
                body,
                "the field shows what the session shows"
            );
        });
    }

    /// Not only the count: a commit that leaves as many headings, but others (typing opens a code fence
    /// that swallows the rest, after two new headings), changes what the menu's ids name.
    #[test]
    fn a_commit_that_leaves_as_many_headings_but_other_ones_stops_the_operation() {
        in_runtime(|| {
            let target = {
                let s = EditorSession::open(DOC.to_string(), None).unwrap();
                find(&s.document_map_nodes(), "Two").unwrap()
            };
            let (ran, session, _, status) =
                run_noting("One", target, Some("body one\n\n# A\n# B\n```\n"), "");
            let titles: Vec<_> = session
                .read()
                .outline_items()
                .into_iter()
                .map(|i| i.title)
                .collect();
            assert_eq!(titles.len(), 3, "as many headings as before: {titles:?}");
            assert!(
                !ran,
                "the operation ran on whatever the id names now: {titles:?}"
            );
            assert_eq!(*status.read(), "error.struct.stale_node");
        });
    }

    /// The one refusal the Document Map still offers (RFC-078 §7.1: only the edited text can show it):
    /// demoting `Title` would close a YAML metadata block, so the status says the document would be
    /// read differently, and the document, the view and the field are as they were.
    #[test]
    fn the_refusal_the_map_cannot_foresee_is_said_in_its_own_words() {
        in_runtime(|| {
            let doc = "# A\n\n---\nnote\n\nTitle\n===\n\n# Last\nz\n";
            let mut session = Signal::new(EditorSession::open(doc.to_string(), None).unwrap());
            let title = find(&session.read().document_map_nodes(), "Title").unwrap();
            let last = find(&session.read().document_map_nodes(), "Last").unwrap();
            session.write().focus(last).unwrap();
            let mut draft = Signal::new(String::new());
            let status = Signal::new(String::new());
            sync(&session, &mut draft, status, Before::moving(&session));
            run_on_node(session, draft, status, title, |s| s.demote_focused());
            assert_eq!(*status.read(), "error.struct.reads_differently");
            assert_eq!(session.read().source(), doc, "nothing was written");
            let (shown_title, body) = shown(&session);
            assert_eq!(
                shown_title, "Title",
                "the session is on the section pointed at"
            );
            assert_eq!(*draft.read(), body);
        });
    }

    /// The same commit without a new heading does not stop it.
    #[test]
    fn a_commit_that_changes_only_the_body_does_not_stop_the_operation() {
        in_runtime(|| {
            let target = {
                let s = EditorSession::open(DOC.to_string(), None).unwrap();
                find(&s.document_map_nodes(), "Two").unwrap()
            };
            let (ran, session, _, _) =
                run_noting("One", target, Some("body one, typed on\n\n"), "");
            assert!(ran);
            assert!(session.read().source().contains("typed on"));
        });
    }

    /// §13.6: a done operation clears the words of an earlier refusal, and only those.
    #[test]
    fn a_done_operation_clears_a_refusals_words_and_only_those() {
        in_runtime(|| {
            let two = {
                let s = EditorSession::open(DOC.to_string(), None).unwrap();
                find(&s.document_map_nodes(), "Two").unwrap()
            };
            for words in ["error.struct.level_limit", "error.struct.reads_differently"] {
                let (ran, _, _, status) = run_noting("One", two, None, words);
                assert!(ran);
                assert_eq!(
                    *status.read(),
                    "",
                    "{words} was about something that did not happen"
                );
            }
            for words in ["status.saved", "error.save_failed"] {
                let (ran, _, _, status) = run_noting("One", two, None, words);
                assert!(ran);
                assert_eq!(*status.read(), words, "{words} is not a refusal's");
            }
        });
    }

    #[test]
    fn every_refusal_has_words_in_both_locales() {
        use omriss_ui::i18n::{Locale, t};
        for error in [
            StructuralEditError::InvalidLevel,
            StructuralEditError::NoAdjacentSibling,
            StructuralEditError::UnsupportedHeadingStyle,
            StructuralEditError::SetextHasTwoLevels,
            StructuralEditError::CannotMoveIntoDescendant,
            StructuralEditError::UnsafePreservation,
        ] {
            let key = omriss_ui::structural_refusal_key(&error);
            for locale in [Locale::En, Locale::Ja] {
                let words = t(locale, key);
                assert_ne!(words, key, "{error:?} has words in {locale:?}");
                assert!(!words.is_empty());
            }
        }
    }
}

// ── RFC-078 §8.3, RFC-090 §14.4: the buttons are drawn from the document as it is, with the operation run ──

mod exact_buttons {
    use std::cell::Cell;

    use dioxus::prelude::*;
    use omriss_ui::i18n::Locale;
    use omriss_ui::{EditorSession, node_id_from_raw};

    use super::super::NodeRowMenu;
    use crate::test_keys::settle;
    use crate::test_texts::elements_in;

    thread_local! {
        static SESSION: Cell<Option<Signal<EditorSession>>> = const { Cell::new(None) };
        static DOC: Cell<&'static str> = const { Cell::new("") };
        static MENU_OF: Cell<&'static str> = const { Cell::new("") };
    }

    /// The menu of the section titled `MENU_OF`, over the document `DOC`. The `node` prop is what the
    /// map had when the menu opened and is never refreshed here: the session changes under it.
    fn host() -> Element {
        let session =
            use_signal(|| EditorSession::open(DOC.with(Cell::get).to_string(), None).unwrap());
        SESSION.with(|c| c.set(Some(session)));
        let title = MENU_OF.with(Cell::get);
        let node = use_hook(|| {
            fn find(
                n: &omriss_ui::DocumentMapNode,
                title: &str,
            ) -> Option<omriss_ui::DocumentMapNode> {
                if n.title == title {
                    return Some(n.clone());
                }
                n.children.iter().find_map(|c| find(c, title))
            }
            find(&session.peek().document_map_nodes(), title).unwrap()
        });
        rsx! {
            NodeRowMenu {
                node,
                session,
                locale: use_signal(|| Locale::En),
                draft: use_signal(String::new),
                status: use_signal(String::new),
                request: use_signal(|| None),
                menu_open_for: use_signal(|| None),
                moved: use_signal(|| None),
            }
        }
    }

    fn disabled(dom: &VirtualDom, label: &str) -> bool {
        let button = elements_in(dom)
            .into_iter()
            .find(|e| e.tag == "button" && e.text == label)
            .unwrap_or_else(|| panic!("no {label} button"));
        button.attr("disabled") == Some("true")
    }

    fn mounted(doc: &'static str, menu_of: &'static str) -> VirtualDom {
        DOC.with(|d| d.set(doc));
        MENU_OF.with(|m| m.set(menu_of));
        let mut dom = VirtualDom::new(host);
        dom.rebuild_in_place();
        settle(&mut dom);
        dom
    }

    const MOVE_IN: &str = "Move inside previous section";

    /// The row's capability says yes and only the edited text says no: the open menu says no.
    #[test]
    fn a_level_change_the_operation_would_refuse_is_not_offered_by_the_open_menu() {
        let dom = mounted("# A\n\n---\nnote\n\nTitle\n===\n", "Title");
        assert!(disabled(&dom, MOVE_IN));
        let ok = mounted("# A\n\nnote\n\nTitle\n===\n", "Title");
        assert!(
            !disabled(&ok, MOVE_IN),
            "the same demotion without the earlier rule is offered"
        );
    }

    /// The menu is drawn from the document as it is, not as the map was when it opened: `C` has an H6
    /// under it, so it cannot move inside `B`; the H6 is deleted, and the button is enabled.
    #[test]
    fn the_buttons_follow_the_document_under_an_open_menu() {
        let mut dom = mounted("# A\n\n## B\n\n## C\n\n###### Deep\n", "C");
        assert!(
            disabled(&dom, MOVE_IN),
            "an H6 under it: it cannot go a level down"
        );
        let session = SESSION.with(Cell::get).unwrap();
        dom.in_scope(ScopeId::ROOT, || {
            let deep = session.peek().document_map_nodes().children[0].children[1].children[0].id;
            let mut s = session.write_unchecked();
            s.focus(node_id_from_raw(deep)).unwrap();
            s.delete_focused().unwrap();
        });
        settle(&mut dom);
        assert!(
            !disabled(&dom, MOVE_IN),
            "the H6 is gone: the change can be made"
        );
    }
}
