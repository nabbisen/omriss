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
            // The user reads Two; the row menu of Two joins it into One, so the session is on
            // One, which now holds both bodies.
            let (text_before, session, draft, status) = run("Two", "Two", |s| s.merge_focused_up());
            assert_ne!(session.read().source(), DOC, "the join was done");
            let (title, body) = shown(&session);
            // What the field holds is the text of the node the session is on, which is not what
            // the user was reading.
            assert_eq!(*draft.read(), body, "on {title:?}");
            assert_ne!(
                *draft.read(),
                text_before,
                "the field followed the document: {title:?}"
            );
            assert!(!status.read().starts_with("error."), "{:?}", status.read());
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
