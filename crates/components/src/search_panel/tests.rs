//! RFC-077 §8.2, level 2: a title result carries the word for what matched — "Heading"
//! for a Markdown heading, "Key" for a JSON key — in both locales; a text result
//! carries none; and a key and its value, which start at the same place, are two
//! rows.

use dioxus::prelude::*;
use omriss_core::DocumentFormat;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{EditorSession, FileTextProfile};

use super::SearchResultList;
use crate::test_texts::texts_of;

thread_local! {
    static CASE: std::cell::Cell<(&'static str, DocumentFormat, &'static str, Locale)> =
        const { std::cell::Cell::new(("", DocumentFormat::Markdown, "", Locale::En)) };
}

fn host() -> Element {
    let (source, format, query, locale) = CASE.with(|c| c.get());
    let session = use_signal(|| {
        EditorSession::open_detected(
            source.to_string(),
            None,
            FileTextProfile::detect(source, false),
            format,
        )
        .unwrap()
    });
    let results = session.read().search_document(query);
    rsx! {
        SearchResultList {
            results,
            session,
            locale: use_signal(move || locale),
            on_navigate: move |_| {},
            on_close: move |_| {},
        }
    }
}

fn rows(
    source: &'static str,
    format: DocumentFormat,
    query: &'static str,
    locale: Locale,
) -> Vec<String> {
    CASE.with(|c| c.set((source, format, query, locale)));
    texts_of(host)
}

fn count(texts: &[String], word: &str) -> usize {
    texts.iter().filter(|t| t.as_str() == word).count()
}

#[test]
fn a_markdown_heading_result_says_heading_and_a_body_result_says_nothing() {
    for locale in [Locale::En, Locale::Ja] {
        let t_ = rows(
            "# Fox\nthe fox runs\n",
            DocumentFormat::Markdown,
            "fox",
            locale,
        );
        assert_eq!(
            count(&t_, t(locale, "search.kind.heading")),
            1,
            "{locale:?}: {t_:?}"
        );
        assert_eq!(count(&t_, t(locale, "search.kind.key")), 0, "{t_:?}");
    }
}

#[test]
fn a_json_key_result_says_key_and_a_key_and_its_value_are_two_rows() {
    for locale in [Locale::En, Locale::Ja] {
        let t_ = rows(
            "{\"name\": \"name of it\"}\n",
            DocumentFormat::Json,
            "name",
            locale,
        );
        assert_eq!(
            count(&t_, t(locale, "search.kind.key")),
            1,
            "{locale:?}: {t_:?}"
        );
        assert_eq!(count(&t_, t(locale, "search.kind.heading")), 0);
        // Both rows are there: the preview of the key and of the value.
        assert!(t_.iter().any(|x| x == "name"), "{t_:?}");
        assert!(t_.iter().any(|x| x == "name of it"), "{t_:?}");
    }
}

#[test]
fn the_words_differ_in_the_two_locales_and_exist() {
    assert_eq!(t(Locale::En, "search.kind.heading"), "Heading");
    assert_eq!(t(Locale::En, "search.kind.key"), "Key");
    assert_ne!(t(Locale::Ja, "search.kind.heading"), "search.kind.heading");
    assert_ne!(t(Locale::Ja, "search.kind.key"), "search.kind.key");
}

#[test]
fn a_search_path_through_a_list_names_its_member_in_the_users_language() {
    // Each title of the path is an element of its own (it says its own language, RFC-079 §8.1), so
    // the path is the pieces read in order.
    let en = rows(
        "{\"tags\": [\"alpha\"]}\n",
        DocumentFormat::Json,
        "alpha",
        Locale::En,
    )
    .concat();
    assert!(en.contains("tags › Item 1"), "{en:?}");
    let ja = rows(
        "{\"tags\": [\"alpha\"]}\n",
        DocumentFormat::Json,
        "alpha",
        Locale::Ja,
    )
    .concat();
    assert!(ja.contains("tags › 項目 1"), "{ja:?}");
    assert!(!ja.contains("Item"), "{ja:?}");
}

// ── 0.18.0 D.2: a result belongs to the text it was made from ───────────────

mod stale {
    use std::cell::{Cell, RefCell};

    use dioxus::prelude::*;
    use omriss_core::DocumentFormat;
    use omriss_ui::i18n::Locale;
    use omriss_ui::{EditorSession, FileTextProfile};

    use super::super::SearchPanel;
    use crate::test_keys::{click, settle};
    use crate::test_texts::elements_in;

    const FIRST: &str = "# One\n\nthe fox\n\n# Two\n\nmore\n";
    const OTHER: &str = "# Alpha\n\nno such animal\n\n# Beta\n\nthe fox\n";

    thread_local! {
        static SESSION: Cell<Option<Signal<EditorSession>>> = const { Cell::new(None) };
        static QUERY: Cell<Option<Signal<String>>> = const { Cell::new(None) };
        static CHOSEN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn open(source: &str) -> EditorSession {
        EditorSession::open_detected(
            source.to_string(),
            None,
            FileTextProfile::detect(source, false),
            DocumentFormat::Markdown,
        )
        .unwrap()
    }

    fn page() -> Element {
        let session = use_signal(|| open(FIRST));
        let query = use_signal(|| "fox".to_string());
        let locale = use_signal(|| Locale::En);
        SESSION.with(|s| s.set(Some(session)));
        QUERY.with(|q| q.set(Some(query)));
        rsx! {
            SearchPanel {
                session, locale, query,
                on_close: move |()| CHOSEN.with(|c| c.borrow_mut().push("closed".into())),
                on_navigate: move |id| {
                    let mut open_there = session.peek().clone();
                    open_there.focus(id).unwrap();
                    let title = open_there.current_snapshot().unwrap().title;
                    CHOSEN.with(|c| c.borrow_mut().push(title));
                },
            }
        }
    }

    fn mounted() -> VirtualDom {
        CHOSEN.with(|c| c.borrow_mut().clear());
        let mut dom = VirtualDom::new(page);
        dom.rebuild_in_place();
        settle(&mut dom);
        dom
    }

    fn results(dom: &VirtualDom) -> Vec<crate::test_texts::Rendered> {
        elements_in(dom)
            .into_iter()
            .filter(|e| e.attr("class") == Some("search-result"))
            .collect()
    }

    fn replace(dom: &mut VirtualDom, with: impl FnOnce(&mut EditorSession)) {
        let mut session = SESSION.with(Cell::get).expect("mounted");
        dom.in_scope(ScopeId::ROOT, || with(&mut session.write()));
    }

    fn chosen() -> Vec<String> {
        CHOSEN.with(|c| c.borrow().clone())
    }

    #[test]
    fn a_result_of_the_open_text_opens_its_node_and_closes_the_panel() {
        let mut dom = mounted();
        let first = results(&dom)[0].id.expect("an id");
        click(&mut dom, first);
        assert_eq!(chosen(), ["One", "closed"]);
    }

    /// The result is on screen, and the document under it has become another one, or
    /// another text of the same one: choosing it does nothing, not even close.
    #[test]
    fn a_result_of_another_document_or_an_older_text_does_nothing() {
        type Change = fn(&mut EditorSession);
        let changes: [Change; 3] = [
            |s| *s = open(OTHER),
            // The same bytes opened again: the same ids, another document.
            |s| *s = open(FIRST),
            |s| {
                let id = s.outline_items()[1].id;
                s.focus(id).unwrap();
                let snapshot = s.current_snapshot().unwrap();
                s.commit_focused_body(&snapshot, "changed\n".to_string())
                    .unwrap();
            },
        ];
        for change in changes {
            let mut dom = mounted();
            let stale = results(&dom)[0].id.expect("an id");
            replace(&mut dom, change);
            click(&mut dom, stale);
            assert_eq!(chosen(), Vec::<String>::new());
        }
    }

    /// The query is the host's: a panel made afresh shows the results of that query in
    /// the document that is open then.
    #[test]
    fn the_panel_searches_the_open_document_for_the_hosts_query() {
        let mut dom = mounted();
        replace(&mut dom, |s| *s = open(OTHER));
        settle(&mut dom);
        let shown = results(&dom);
        assert_eq!(shown.len(), 1);
        click(&mut dom, shown[0].id.expect("an id"));
        assert_eq!(chosen(), ["Beta", "closed"]);
        let query = QUERY.with(Cell::get).expect("mounted");
        assert_eq!(dom.in_scope(ScopeId::ROOT, || query.peek().clone()), "fox");
    }
}
