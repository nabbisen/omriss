//! RFC-085 §7 PR 5, level 2: the Writing Area beside a file whose structure cannot
//! be shown says what the Document Map says (one catalog key) and offers the text.

use dioxus::prelude::*;
use omriss_core::DocumentFormat;
use omriss_ui::i18n::{Locale, t, t_args};
use omriss_ui::{EditorSession, FileTextProfile};

use super::UnreadablePane;
use crate::test_texts::texts_of;

thread_local! {
    static CASE: std::cell::Cell<(&'static str, DocumentFormat, Locale)> =
        const { std::cell::Cell::new(("", DocumentFormat::Json, Locale::En)) };
}

fn host() -> Element {
    let (source, format, locale) = CASE.with(|c| c.get());
    let session = use_signal(|| {
        EditorSession::open_detected(
            source.to_string(),
            None,
            FileTextProfile::detect(source, false),
            format,
        )
        .unwrap()
    });
    rsx! {
        UnreadablePane {
            session,
            locale: use_signal(move || locale),
            draft: use_signal(String::new),
            status: use_signal(String::new),
        }
    }
}

fn pane(source: &'static str, format: DocumentFormat, locale: Locale) -> Vec<String> {
    CASE.with(|c| c.set((source, format, locale)));
    texts_of(host)
}

#[test]
fn unreadable_json_says_the_maps_sentence_and_offers_the_text() {
    for locale in [Locale::En, Locale::Ja] {
        let t_ = pane("{\"a\": ", DocumentFormat::Json, locale);
        let sentence = t_args(locale, "document_map.unreadable", &[("format", "JSON")]);
        assert!(t_.contains(&sentence), "{locale:?}: {t_:?}");
        assert!(
            t_.iter()
                .any(|x| x == t(locale, "document_map.action.show_plain_text")),
            "the button to the text: {t_:?}"
        );
        // Never an empty card or an empty view.
        assert!(
            !t_.iter().any(|x| x == t(locale, "breadcrumb.root")),
            "{t_:?}"
        );
    }
}

#[test]
fn other_formats_say_their_own_sentence() {
    let toml = pane("a = 1\n", DocumentFormat::Toml, Locale::En);
    assert!(toml.contains(&t_args(
        Locale::En,
        "document_map.unsupported_format",
        &[("format", "TOML")]
    )));
    let plain = pane("plain\n", DocumentFormat::PlainText, Locale::En);
    assert!(plain.contains(&t(Locale::En, "document_map.plain_text").to_string()));
}

#[test]
fn the_sentence_is_the_maps_not_a_copy() {
    // One function builds both, from one catalog key per format.
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/document_map_pane.rs"
    ))
    .unwrap();
    assert!(src.contains("unreadable_message("));
    assert!(!src.contains("fn unreadable_message"));
}

// ── RFC-088 §11, decision 087: no sentence promises an edit the view will refuse ───────────

use super::{unreadable_message, view_only_key, why_no_structure};

const PROMISES_EN: &str = "view and edit";
const PROMISES_JA: &str = "表示・編集";

/// The three sentences with a twin, and the format each is shown for.
const CASES: [(&str, DocumentFormat); 4] = [
    ("document_map.unreadable", DocumentFormat::Json),
    ("document_map.unsupported_format", DocumentFormat::Toml),
    (
        "document_map.unsupported_format",
        DocumentFormat::YamlExperimental,
    ),
    ("document_map.plain_text", DocumentFormat::PlainText),
];

#[test]
fn a_sentence_promises_an_edit_only_when_the_view_allows_one() {
    for locale in [Locale::En, Locale::Ja] {
        let promise = if locale == Locale::En {
            PROMISES_EN
        } else {
            PROMISES_JA
        };
        for (key, format) in CASES {
            let editable = unreadable_message(locale, format, true);
            let view_only = unreadable_message(locale, format, false);
            assert!(editable.contains(promise), "{locale:?} {key}: {editable}");
            assert!(
                !view_only.contains(promise),
                "{locale:?} {key} above the limit still promises an edit: {view_only}"
            );
            // It says what can be done instead, and why there is no edit.
            let reason = if locale == Locale::En {
                "too large to edit"
            } else {
                "編集はできません"
            };
            assert!(view_only.contains(reason), "{locale:?} {key}: {view_only}");
            // The twin is a catalog entry of its own, not a trimmed copy made in code.
            assert_ne!(
                t(locale, &view_only_key(key)),
                view_only_key(key),
                "{locale:?} {key}"
            );
            // Nothing is left as a placeholder.
            assert!(!view_only.contains('{'), "{view_only}");
        }
    }
}

/// Every catalog sentence that promises an edit is on a list, and each has a view-only twin. A new
/// sentence that says "view and edit" fails here until someone decides what it says above the limit.
#[test]
fn every_sentence_that_promises_an_edit_has_a_view_only_twin() {
    let catalog = include_str!("../../../ui/src/i18n/en.rs").replace("\r\n", "\n");
    let mut promising: Vec<String> = Vec::new();
    let mut lines = catalog.lines().peekable();
    while let Some(line) = lines.next() {
        let key = line
            .trim()
            .trim_matches(|c| c == '"' || c == ',' || c == '(');
        let in_scope = key.starts_with("document_map.")
            || key.starts_with("raw.")
            || key.starts_with("focused_content.");
        if in_scope
            && let Some(text) = lines.peek()
            && text.contains(PROMISES_EN)
        {
            promising.push(key.to_string());
        }
    }
    promising.sort();
    assert_eq!(
        promising,
        [
            "document_map.plain_text",
            "document_map.too_large_editable",
            "document_map.unreadable",
            "document_map.unsupported_format",
        ],
        "the sentences that say \"view and edit\"; each needs a twin for a text above the editing limit"
    );
    for key in &promising {
        let twin = match key.strip_suffix("_editable") {
            Some(stem) => format!("{stem}_view_only"),
            None => view_only_key(key),
        };
        for locale in [Locale::En, Locale::Ja] {
            assert_ne!(t(locale, &twin), twin, "{locale:?}: {twin} is missing");
            let promise = if locale == Locale::En {
                PROMISES_EN
            } else {
                PROMISES_JA
            };
            assert!(!t(locale, &twin).contains(promise), "{locale:?} {twin}");
        }
    }
}

fn session_over_the_limit(source: String, format: DocumentFormat) -> EditorSession {
    let profile = FileTextProfile::detect(&source, false);
    let mut s = EditorSession::open_detected(source, Some("x".into()), profile, format).unwrap();
    s.settle_on_open();
    s
}

#[test]
fn a_real_file_above_the_limit_is_told_it_can_only_be_viewed() {
    let big = |head: &str| {
        let mut s = head.to_string();
        s.push_str(&" ".repeat(omriss_ui::MAX_EDITABLE_PLAIN_TEXT_BYTES + 1 - s.len()));
        s
    };
    for (source, format) in [
        (big("{\"a\": "), DocumentFormat::Json),
        (big("a = 1\n"), DocumentFormat::Toml),
        (big("plain\n"), DocumentFormat::PlainText),
    ] {
        let s = session_over_the_limit(source, format);
        assert!(!s.raw_editable());
        let says = why_no_structure(Locale::En, &s);
        assert!(!says.contains(PROMISES_EN), "{format:?}: {says}");
        assert!(says.contains("too large to edit"), "{format:?}: {says}");
    }
    // And a small one still gets the sentence it always had.
    let small = session_over_the_limit("{\"a\": ".to_string(), DocumentFormat::Json);
    assert!(small.raw_editable());
    assert!(why_no_structure(Locale::En, &small).contains(PROMISES_EN));
}

/// The Document Map and the Writing Area give the same sentence from the same inputs: both ask the
/// session whether the text can be edited, and neither passes a constant.
#[test]
fn both_places_that_show_the_sentence_ask_whether_the_text_can_be_edited() {
    let map = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/document_map_pane.rs"
    ))
    .unwrap()
    .replace("\r\n", "\n");
    let call = map
        .split("unreadable_message(")
        .nth(1)
        .expect("the map calls it");
    let args = &call[..call.find(");").unwrap()];
    assert!(
        args.contains("raw_editable()"),
        "the Document Map's call: {args}"
    );
    let own = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/unreadable.rs"))
        .unwrap()
        .replace("\r\n", "\n");
    assert!(
        own.contains("unreadable_message(lang, session.format(), session.raw_editable())"),
        "the Writing Area's call"
    );
}
