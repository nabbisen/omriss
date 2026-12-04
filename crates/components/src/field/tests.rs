//! RFC-090: no render writes a field's text, and every external change does so through
//! `show_text`.
//!
//! The page is a bare `VirtualDom`: what the WebView is told is the mutation stream, and
//! what `show_text` was asked to write is recorded for the test. What the page does with
//! the write (the caret, a key pressed before it) is the GUI check.

use std::cell::Cell;

use dioxus::dioxus_core::{Mutation, Mutations};
use dioxus::prelude::*;
use omriss_core::{DocumentFormat, NodeId};
use omriss_ui::i18n::Locale;
use omriss_ui::{EditorSession, FileTextProfile};

use super::{Caret, shown};
use crate::draft_sync::{commit_and_resync, open_node, open_overview, zoom_out};
use crate::{FocusedContentPane, HistoryKey, RawSourceView, act_on_history};

const MARKDOWN: &str = "# One\n\nalpha\n\n## Inner\n\ndeep\n\n# Two\n\nalpha\n\n# Three\n\ntail\n";

#[derive(Clone, Copy)]
struct Opening {
    format: DocumentFormat,
    source: &'static str,
}

const SECTIONS: Opening = Opening {
    format: DocumentFormat::Markdown,
    source: MARKDOWN,
};

#[derive(Clone, Copy)]
struct Signals {
    session: Signal<EditorSession>,
    draft: Signal<String>,
    status: Signal<String>,
    preview_open: Signal<bool>,
}

thread_local! {
    static OPENING: Cell<Opening> = const { Cell::new(SECTIONS) };
    static SIGNALS: Cell<Option<Signals>> = const { Cell::new(None) };
}

fn page() -> Element {
    let session = use_signal(|| {
        let opening = OPENING.with(Cell::get);
        EditorSession::open_detected(
            opening.source.to_string(),
            None,
            FileTextProfile::detect(opening.source, false),
            opening.format,
        )
        .unwrap()
    });
    let draft = use_signal(String::new);
    let locale = use_signal(|| Locale::En);
    let status = use_signal(String::new);
    let preview_open = use_signal(|| false);
    let map_visible = use_signal(|| true);
    SIGNALS.with(|s| {
        s.set(Some(Signals {
            session,
            draft,
            status,
            preview_open,
        }))
    });
    if session.read().is_raw() {
        rsx! { RawSourceView { session, locale, draft, status, map_visible } }
    } else if session.read().current_snapshot().is_some()
        || session.read().focused_structured_content().is_some()
    {
        rsx! { FocusedContentPane { session, locale, draft, status, preview_open } }
    } else {
        rsx! { div {} }
    }
}

/// A mounted page, and what it was told to build.
struct Page {
    dom: VirtualDom,
    signals: Signals,
}

impl Page {
    fn open(opening: Opening) -> Self {
        OPENING.with(|o| o.set(opening));
        let mut dom = VirtualDom::new(page);
        let _ = dom.rebuild_to_vec();
        let signals = SIGNALS.with(Cell::get).expect("mounted");
        let _ = shown::take();
        let mut page = Self { dom, signals };
        page.render();
        page
    }

    /// Renders what is waiting, and returns the texts written into elements by it.
    fn render(&mut self) -> Vec<(&'static str, String)> {
        let mut written = Vec::new();
        for _ in 0..5 {
            let mut edits = Mutations::default();
            self.dom.render_immediate(&mut edits);
            written.extend(text_writes(&edits));
        }
        written
    }

    fn run<T>(&mut self, act: impl FnOnce(Signals) -> T) -> T {
        let signals = self.signals;
        self.dom.in_scope(ScopeId::ROOT, || act(signals))
    }

    fn node(&mut self, title: &str) -> NodeId {
        self.run(|s| {
            s.session
                .peek()
                .outline_items()
                .into_iter()
                .find(|i| i.title == title)
                .unwrap_or_else(|| panic!("no {title}"))
                .id
        })
    }

    fn open_node(&mut self, title: &str) {
        let id = self.node(title);
        assert!(self.run(|mut s| open_node(&mut s.session, &mut s.draft, &mut s.status, id)));
    }

    /// What typing does: the field's `oninput`.
    fn type_text(&mut self, text: &str) {
        let text = text.to_string();
        self.run(|s| crate::input_ledger::received(s.draft, text));
    }

    fn commit(&mut self) {
        assert!(
            self.run(|mut s| { commit_and_resync(&mut s.session, &mut s.draft, &mut s.status) })
        );
    }

    fn history(&mut self, key: HistoryKey) {
        self.run(|s| act_on_history(key, s.session, s.draft, s.status));
    }

    fn draft(&mut self) -> String {
        self.run(|s| s.draft.peek().clone())
    }
}

/// Every write of a field's text in `edits`.
fn text_writes(edits: &Mutations) -> Vec<(&'static str, String)> {
    edits
        .edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute { name, value, .. }
                if *name == "value" || *name == "initial_value" =>
            {
                Some((*name, format!("{value:?}")))
            }
            _ => None,
        })
        .collect()
}

fn moved(text: &str) -> (String, Caret) {
    (text.to_string(), Caret::Moved)
}

// ── No render writes ────────────────────────────────────────────────────────

/// RFC-090 §6.1, on the section body: the field is created with its text, and no render
/// after that writes into it, not while typing and not when it shows another section.
#[test]
fn no_render_writes_the_section_body_after_creating_it() {
    let mut page = Page::open(SECTIONS);
    page.open_node("Two");
    let created = page.render();
    assert_eq!(created.len(), 1, "created once, with its text: {created:?}");
    assert_eq!(created[0].0, "initial_value");
    assert!(created[0].1.contains("alpha"), "{created:?}");

    for typed in ["alpha b\n\n", "alpha bc\n\n", "alpha bcd\n\n"] {
        page.type_text(typed);
        assert_eq!(page.render(), vec![], "while typing {typed:?}");
    }
    page.commit();
    assert_eq!(page.render(), vec![], "after a commit");

    page.open_node("Three");
    assert_eq!(
        page.render(),
        vec![],
        "another section in the same field: only show_text writes it"
    );
}

/// A field that is taken out of the page and put back (the preview) is a new one, and is
/// created with what the draft holds then.
#[test]
fn a_field_created_again_is_created_with_the_draft_of_that_moment() {
    let mut page = Page::open(SECTIONS);
    page.open_node("Two");
    let _ = page.render();
    page.type_text("typed since\n\n");
    page.commit();
    page.run(|mut s| s.preview_open.set(true));
    let _ = page.render();
    page.run(|mut s| s.preview_open.set(false));
    let created = page.render();
    assert_eq!(created.len(), 1, "{created:?}");
    assert_eq!(created[0].0, "initial_value");
    assert!(created[0].1.contains("typed since"), "{created:?}");
}

// ── Every external source goes through `show_text` ─────────────────────────

#[test]
fn opening_a_section_writes_its_text_even_when_it_is_the_same_text() {
    let mut page = Page::open(SECTIONS);
    page.open_node("Two");
    let two = page.draft();
    assert_eq!(shown::take(), vec![moved(&two)]);

    // The user types, and goes to a section whose committed text equals what this field
    // was created with: a comparison would skip the write, and show the typing.
    page.type_text("something else\n\n");
    page.open_node("One");
    assert_eq!(page.draft(), two, "the two sections hold the same text");
    assert_eq!(shown::take(), vec![moved(&two)]);
}

#[test]
fn leaving_a_section_upwards_and_to_the_overview_writes() {
    let mut page = Page::open(SECTIONS);
    page.open_node("One");
    let inner = page.run(|s| s.session.peek().current_snapshot().unwrap().children[0].id);
    assert!(page.run(|mut s| open_node(&mut s.session, &mut s.draft, &mut s.status, inner)));
    let _ = shown::take();
    assert!(page.run(|mut s| zoom_out(&mut s.session, &mut s.draft, &mut s.status)));
    let parent = page.draft();
    assert_eq!(shown::take(), vec![moved(&parent)]);
    assert!(page.run(|mut s| open_overview(&mut s.session, &mut s.draft, &mut s.status)));
    assert_eq!(shown::take(), vec![moved("")]);
}

#[test]
fn undo_and_redo_write_also_with_typing_not_yet_applied() {
    let mut page = Page::open(SECTIONS);
    page.open_node("Two");
    let before = page.draft();
    page.type_text("one\n\n");
    page.commit();
    let _ = shown::take();

    page.history(HistoryKey::Undo);
    assert_eq!(shown::take(), vec![moved(&before)]);
    page.history(HistoryKey::Redo);
    assert_eq!(shown::take(), vec![moved("one\n\n")]);

    // Typing not yet applied: Undo applies it as a step and takes it back (0.18.0 E.1).
    page.type_text("two\n\n");
    page.history(HistoryKey::Undo);
    assert_eq!(shown::take(), vec![moved("one\n\n")]);
    // Redo with typing not yet applied does nothing, and writes nothing.
    page.type_text("three\n\n");
    page.history(HistoryKey::Redo);
    assert_eq!(shown::take(), vec![]);
    assert_eq!(page.draft(), "three\n\n");
}

/// A commit that only stores the text leaves the field alone; one that adds the separator
/// before the next heading writes it, and keeps the caret.
#[test]
fn a_commit_writes_only_when_it_changes_the_text() {
    let mut page = Page::open(SECTIONS);
    page.open_node("Two");
    let _ = shown::take();
    page.type_text("stored as typed\n\n");
    page.commit();
    assert_eq!(shown::take(), vec![], "stored");

    page.type_text("no blank line");
    page.commit();
    let committed = page.draft();
    assert_ne!(committed, "no blank line", "the commit added a separator");
    assert_eq!(shown::take(), vec![(committed, Caret::Kept)]);
}

/// A reload after an external change, and a structural edit, both end in
/// `draft_sync::sync`: the new text is written.
#[test]
fn a_reload_writes_the_text_read_again() {
    let mut page = Page::open(SECTIONS);
    page.open_node("Two");
    let _ = shown::take();
    page.run(|mut s| {
        let other = MARKDOWN.replace("# Two\n\nalpha", "# Two\n\nfrom disk");
        let profile = FileTextProfile::detect(&other, false);
        assert!(
            s.session
                .write()
                .reload_from_disk(other, profile, omriss_ui::ContentStamp::of(b"read again"))
                .is_ok()
        );
        crate::draft_sync::sync(&s.session, &mut s.draft);
    });
    let now = page.draft();
    assert_eq!(shown::take(), vec![moved(&now)]);
}
