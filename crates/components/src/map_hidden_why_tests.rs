//! RFC-087 §7, level 2: while the Document Map is hidden, plain file text says why there is no
//! structure — the map's own sentence, in both locales — and the two are never on screen together.
//!
//! Mounted as the shell composes it: the map beside the plain file text view, with the one
//! signal that hides the map. The map fills itself in an effect, so the tree is read settled.

use std::cell::Cell;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_core::{DocumentFormat, MAX_STRUCTURE_NODES};
use omriss_ui::i18n::{Locale, t, t_args};
use omriss_ui::{EditorSession, FileTextProfile, MAX_EDITABLE_PLAIN_TEXT_BYTES};

use crate::test_texts::{Rendered, elements_in};
use crate::unreadable::{thousands, too_large_message};
use crate::{DocumentMapPane, RawSourceView};

const LOCALES: [Locale; 2] = [Locale::En, Locale::Ja];

/// A file whose structure cannot be shown, and the catalog sentence that says why.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Why {
    UnreadableJson,
    UnreadableJsonAboveTheEditingLimit,
    Toml,
    Yaml,
    PlainText,
    PlainTextAboveTheEditingLimit,
    TooManyValues,
}

const WHYS: [Why; 7] = [
    Why::UnreadableJson,
    Why::UnreadableJsonAboveTheEditingLimit,
    Why::Toml,
    Why::Yaml,
    Why::PlainText,
    Why::PlainTextAboveTheEditingLimit,
    Why::TooManyValues,
];

/// Files that have a structure, or nothing to list: no sentence about why.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fine {
    Markdown,
    MarkdownWithoutHeadings,
    Json,
    EmptyJson,
}

const FINE: [Fine; 4] = [
    Fine::Markdown,
    Fine::MarkdownWithoutHeadings,
    Fine::Json,
    Fine::EmptyJson,
];

#[derive(Clone, Copy, PartialEq)]
enum Case {
    Why(Why),
    Fine(Fine),
}

fn long(head: &str) -> String {
    let mut s = head.to_string();
    s.push_str(&" ".repeat(MAX_EDITABLE_PLAIN_TEXT_BYTES + 1 - s.len()));
    s
}

fn source_of(case: Case) -> (String, DocumentFormat) {
    use DocumentFormat as F;
    match case {
        Case::Why(Why::UnreadableJson) => ("{\"a\": ".into(), F::Json),
        Case::Why(Why::UnreadableJsonAboveTheEditingLimit) => (long("{\"a\": "), F::Json),
        Case::Why(Why::Toml) => ("a = 1\n".into(), F::Toml),
        Case::Why(Why::Yaml) => ("a: 1\n".into(), F::YamlExperimental),
        Case::Why(Why::PlainText) => ("plain\n".into(), F::PlainText),
        Case::Why(Why::PlainTextAboveTheEditingLimit) => (long("plain\n"), F::PlainText),
        Case::Why(Why::TooManyValues) => {
            let mut s = "1,".repeat(MAX_STRUCTURE_NODES);
            s.insert(0, '[');
            s.pop();
            s.push(']');
            (s, F::Json)
        }
        Case::Fine(Fine::Markdown) => ("# One\nbody\n".into(), F::Markdown),
        Case::Fine(Fine::MarkdownWithoutHeadings) => ("just text\n".into(), F::Markdown),
        Case::Fine(Fine::Json) => ("{\"a\": 1}\n".into(), F::Json),
        Case::Fine(Fine::EmptyJson) => ("{}\n".into(), F::Json),
    }
}

/// The sentence the map says for `why`, built from the catalog here, not by the code under test.
fn sentence(why: Why, locale: Locale) -> String {
    let named = |key: &str, name: &str| t_args(locale, key, &[("format", name)]);
    match why {
        Why::UnreadableJson => named("document_map.unreadable", "JSON"),
        Why::UnreadableJsonAboveTheEditingLimit => {
            named("document_map.unreadable_view_only", "JSON")
        }
        Why::Toml => named("document_map.unsupported_format", "TOML"),
        Why::Yaml => named("document_map.unsupported_format", "YAML"),
        Why::PlainText => t(locale, "document_map.plain_text").to_string(),
        Why::PlainTextAboveTheEditingLimit => {
            t(locale, "document_map.plain_text_view_only").to_string()
        }
        // More than a million values is at least 2 MB, so always above the editing limit.
        Why::TooManyValues => {
            let said = too_large_message(locale, false);
            assert!(said.contains(&thousands(MAX_STRUCTURE_NODES)), "{said}");
            said
        }
    }
}

thread_local! {
    static NOW: Cell<Option<(Case, Locale, bool)>> = const { Cell::new(None) };
    static SHOWN: Cell<Option<Signal<bool>>> = const { Cell::new(None) };
    static SESSION: Cell<Option<Signal<EditorSession>>> = const { Cell::new(None) };
}

fn host() -> Element {
    let (case, locale, shown) = NOW.with(|n| n.get()).expect("a case");
    let session = use_signal(|| {
        let (source, format) = source_of(case);
        let profile = FileTextProfile::detect(&source, false);
        let mut s =
            EditorSession::open_detected(source, Some("x".into()), profile, format).unwrap();
        s.show_raw();
        s
    });
    let locale = use_signal(move || locale);
    let draft = use_signal(String::new);
    let status = use_signal(String::new);
    let request = use_signal(|| None);
    let map_visible = use_signal(move || shown);
    SHOWN.with(|s| s.set(Some(map_visible)));
    SESSION.with(|s| s.set(Some(session)));
    rsx! {
        div {
            DocumentMapPane {
                session, locale, draft, status, request,
                visible: *map_visible.read(),
                on_toggle: move |()| {},
                focus_claim: use_signal(|| false),
            }
            RawSourceView { session, locale, draft, status, map_visible }
        }
    }
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..5 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

fn mounted(case: Case, locale: Locale, shown: bool) -> VirtualDom {
    NOW.with(|n| n.set(Some((case, locale, shown))));
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

fn press(dom: &mut VirtualDom) {
    let mut signal = SHOWN.with(|s| s.get()).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || {
        let shown = *signal.peek();
        signal.set(!shown);
    });
    settle(dom);
}

/// The classes of the elements whose own text is `said`.
fn places(all: &[Rendered], said: &str) -> Vec<String> {
    all.iter()
        .filter(|e| e.tag == "p" && e.text == said)
        .map(|e| e.attr("class").unwrap_or_default().to_string())
        .collect()
}

const IN_THE_MAP: &str = "document-map-empty";
const IN_PLAIN_TEXT: &str = "unreadable-sentence raw-why";

#[test]
fn the_why_sentence_is_on_screen_once_wherever_the_map_is() {
    for why in WHYS {
        for locale in LOCALES {
            let said = sentence(why, locale);
            for start_shown in [true, false] {
                let mut dom = mounted(Case::Why(why), locale, start_shown);
                let mut shown = start_shown;
                // As mounted, then after pressing the button, and pressing it back.
                for step in 0..3 {
                    if step > 0 {
                        press(&mut dom);
                        shown = !shown;
                    }
                    let all = elements_in(&dom);
                    let expected = if shown { IN_THE_MAP } else { IN_PLAIN_TEXT };
                    assert_eq!(
                        places(&all, &said),
                        [expected],
                        "{why:?}/{locale:?} shown={shown} step {step}: once, and there"
                    );
                }
            }
        }
    }
}

#[test]
fn a_file_with_a_structure_or_nothing_to_list_gets_no_why_sentence() {
    for fine in FINE {
        for locale in LOCALES {
            for shown in [true, false] {
                let dom = mounted(Case::Fine(fine), locale, shown);
                let all = elements_in(&dom);
                assert!(
                    !all.iter().any(|e| e.attr("class") == Some(IN_PLAIN_TEXT)),
                    "{fine:?}/{locale:?} shown={shown}"
                );
            }
        }
    }
}

/// The sentence follows the document: once a broken file is made valid, it goes.
#[test]
fn the_sentence_goes_when_the_file_can_be_read_again() {
    let said = sentence(Why::UnreadableJson, Locale::En);
    let mut dom = mounted(Case::Why(Why::UnreadableJson), Locale::En, false);
    assert_eq!(places(&elements_in(&dom), &said), [IN_PLAIN_TEXT]);
    // What a commit of a corrected text does to the session the views read.
    let mut session = SESSION.with(|s| s.get()).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || {
        let mut s = session.write();
        s.begin_raw_edit();
        s.commit_raw_draft("{\"a\": 1}\n").unwrap();
        s.show_raw();
    });
    settle(&mut dom);
    assert!(places(&elements_in(&dom), &said).is_empty());
}

/// The view that holds the text area never reads whether the map is shown: a press of the
/// map's button must not render it (RFC-088: a render re-applies the box's value).
#[test]
fn the_view_with_the_text_area_never_reads_the_maps_state() {
    let text = crate::source_scan::source_of(include_str!("raw_source.rs"));
    assert!(text.contains("map_visible: ReadSignal<bool>,"));
    assert!(
        text.contains("WhyNoStructureWhileMapHidden { session, locale, map_visible }"),
        "handed to the component that reads it"
    );
    assert!(
        !text.contains("map_visible.read") && !text.contains("*map_visible"),
        "raw_source.rs reads the map's state: pressing the button would render the text area"
    );
}
