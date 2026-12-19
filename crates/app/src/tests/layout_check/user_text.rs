//! RFC-079 §8.1: the user's own text says it is of no known language. omriss does not guess a document's
//! language, so the engine must not take the interface's: `lang=""` is "unknown", and it is the one
//! thing a screen reader and a font choice can be told that is true.
//!
//! The check reads the markup of every view (the layout check's own, in both languages) for the text the
//! views are made of, and asks of each place it appears: what language does the nearest `lang` above it say?
//! `""` is the answer wanted. The page's own `lang` is on `<html>`, outside the markup, and a place with
//! no `lang` of its own above it therefore takes the interface's. Without Chromium.

use omriss_ui::i18n::Locale;

use super::each_view;
use super::views::views;

/// Text the views take from the user's files, and nothing else on a page says: a file's name and path,
/// section titles, body text, a JSON key and its values. Each is taken as written in `views.rs`.
const THE_USERS: &[&str] = &[
    "Release notes for the quarter",
    "The first paragraph, long enough",
    "A section inside with a rather long heading",
    "let a_line_of_code",
    "a name long enough that it does not fit the map",
    "https://example.invalid",
    "release-notes.md",
    "settings.json",
    "value.json",
    "broken.json",
    "a-folder-name-that-is-long-enough",
    "8080",
];

/// Places where the user's text is **not** alone in its element: it stands inside a sentence the
/// interface wrote, and the sentence has the interface's language, with no way to say another for the
/// part (an attribute cannot carry markup). `(view, the text, why)`. A sentence that can be built in two
/// parts is built so, and is not here.
const IN_AN_INTERFACE_SENTENCE: &[(&str, &str, &str)] = &[(
    "dialog-open-error",
    "a-folder-name-that-is-long-enough",
    "the open-failure message is one sentence the interface wrote with the file's path inside it, and it \
     is the dialog's one description for a screen reader (`aria-describedby`): in two parts it would be \
     read as two",
)];

/// Elements that take no end tag.
const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// Attributes whose value a screen reader speaks or a pointer shows, with the language of their element.
const SPOKEN: &[&str] = &[
    "title",
    "aria-label",
    "aria-description",
    "value",
    "alt",
    "placeholder",
];

struct Open {
    tag: String,
    class: String,
    lang: Option<String>,
}

fn language_of(stack: &[Open]) -> Option<&str> {
    stack.iter().rev().find_map(|o| o.lang.as_deref())
}

fn named(stack: &[Open]) -> String {
    stack
        .last()
        .map_or_else(String::new, |o| format!("{}.{}", o.tag, o.class))
}

/// Every place in `markup` where one of `needles` stands in a language that is not `""`, as
/// `element: needle` (and the attribute, for one).
pub(super) fn not_unknown(markup: &str, needles: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack: Vec<Open> = Vec::new();
    let mut rest = markup;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = after.split_once("-->").map_or("", |(_, r)| r);
        } else if let Some(after) = rest.strip_prefix("</") {
            let (name, r) = after.split_once('>').unwrap_or((after, ""));
            if let Some(at) = stack.iter().rposition(|o| o.tag == name.trim()) {
                stack.truncate(at);
            }
            rest = r;
        } else if let Some(after) = rest.strip_prefix('<') {
            let name_end = after
                .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
                .unwrap_or(after.len());
            let tag = after[..name_end].to_ascii_lowercase();
            let mut attrs: Vec<(String, String)> = Vec::new();
            let mut r = &after[name_end..];
            let mut closed_itself = false;
            loop {
                r = r.trim_start();
                if let Some(next) = r.strip_prefix("/>") {
                    closed_itself = true;
                    r = next;
                    break;
                }
                if let Some(next) = r.strip_prefix('>') {
                    r = next;
                    break;
                }
                if r.is_empty() {
                    break;
                }
                let end = r
                    .find(|c: char| c == '=' || c == '>' || c == '/' || c.is_whitespace())
                    .unwrap_or(r.len())
                    .max(1);
                let (name, after_name) = r.split_at(end);
                let after_name = after_name.trim_start();
                if let Some(value) = after_name.strip_prefix('=') {
                    let value = value.trim_start();
                    let (text, next) = match value.chars().next() {
                        Some(q @ ('"' | '\'')) => {
                            let inner = &value[1..];
                            inner.split_once(q).unwrap_or((inner, ""))
                        }
                        _ => {
                            let end = value
                                .find(|c: char| c.is_whitespace() || c == '>')
                                .unwrap_or(value.len());
                            (&value[..end], &value[end..])
                        }
                    };
                    attrs.push((name.to_ascii_lowercase(), text.to_string()));
                    r = next;
                } else {
                    attrs.push((name.to_ascii_lowercase(), String::new()));
                    r = after_name;
                }
            }
            let attr = |n: &str| attrs.iter().find(|(a, _)| a == n).map(|(_, v)| v.clone());
            stack.push(Open {
                tag: tag.clone(),
                class: attr("class").unwrap_or_default(),
                lang: attr("lang"),
            });
            for (name, value) in &attrs {
                if SPOKEN.contains(&name.as_str()) {
                    for needle in needles {
                        if value.contains(needle) && language_of(&stack) != Some("") {
                            found.push(format!("{} {name}=: {needle}", named(&stack)));
                        }
                    }
                }
            }
            rest = r;
            if closed_itself || VOID.contains(&tag.as_str()) {
                stack.pop();
            } else if tag == "script" || tag == "style" {
                // Code and style are not text on the page.
                let close = format!("</{tag}>");
                rest = rest.split_once(close.as_str()).map_or("", |(_, r)| r);
                stack.pop();
            }
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            let (text, r) = rest.split_at(end);
            for needle in needles {
                if text.contains(needle) && language_of(&stack) != Some("") {
                    found.push(format!("{}: {needle}", named(&stack)));
                }
            }
            rest = r;
        }
    }
    found
}

/// Where the user's text is not marked, in every view and language.
fn unmarked() -> Vec<String> {
    let work = super::browser::Work::new();
    let mut all = Vec::new();
    each_view(&work, |view, locale, markup| {
        let page = super::browser::page(markup, locale, "");
        // The page's own `<html lang>` is the interface's; what is under `<body>` is what is read.
        let body = &page[page.find("<body>").expect("a body")..];
        for place in not_unknown(body, THE_USERS) {
            let allowed = IN_AN_INTERFACE_SENTENCE
                .iter()
                .any(|(v, text, _)| *v == view.name && place.ends_with(text));
            if !allowed {
                all.push(format!("{} {}: {place}", view.name, locale.tag()));
            }
        }
    });
    all.sort();
    all.dedup();
    all
}

#[test]
fn every_place_that_shows_the_users_text_says_it_is_of_no_known_language() {
    assert_eq!(unmarked(), Vec::<String>::new());
}

/// The check can fail, and tells a marked place from an unmarked one: by the element's own `lang`, by an
/// ancestor's, and in an attribute that is spoken.
#[test]
fn the_scan_tells_marked_from_unmarked() {
    let needle = ["Alpha"];
    assert_eq!(
        not_unknown("<p>Alpha</p>", &needle),
        ["p.: Alpha"],
        "no lang at all"
    );
    assert_eq!(
        not_unknown("<p lang=\"en\" class=\"x\">Alpha</p>", &needle),
        ["p.x: Alpha"],
        "the interface's language"
    );
    assert!(not_unknown("<p lang=\"\">Alpha</p>", &needle).is_empty());
    assert!(
        not_unknown("<div lang=\"\"><p><b>Alpha</b> and more</p></div>", &needle).is_empty(),
        "an ancestor says it"
    );
    assert_eq!(
        not_unknown("<div lang=\"\"></div><p>Alpha</p>", &needle),
        ["p.: Alpha"],
        "a closed element's language ends with it"
    );
    assert_eq!(
        not_unknown("<button title=\"Alpha\">go</button>", &needle),
        ["button. title=: Alpha"],
        "a spoken attribute"
    );
    assert!(not_unknown("<button lang=\"\" title=\"Alpha\">go</button>", &needle).is_empty());
    assert!(
        not_unknown(
            "<input value=\"Alpha\" lang=\"\"/><p lang=\"\">Alpha</p>",
            &needle
        )
        .is_empty(),
        "a void element does not hold the ones after it"
    );
    assert!(not_unknown("<style>.Alpha{}</style><script>Alpha</script>", &needle).is_empty());
}

/// The views are the ones the layout check has, in both languages: the test is not about a language.
#[test]
fn the_check_reads_every_view_in_both_languages() {
    assert!(views().len() >= 20);
    assert_eq!(Locale::ALL.len(), 2);
}
