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

// One rule for a sentence that holds the user's text (RFC-079 §9 item 2): the user's part is an element of its own
// with `lang=""` (`SentenceText`), so no place is allowed to hold the user's text under the interface's language.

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
    /// For an element with an `id`: where its words are kept, as the page is read ([`interface_words_under_unknown`]).
    words_into: Option<usize>,
}

fn language_of(stack: &[Open]) -> Option<&str> {
    stack.iter().rev().find_map(|o| o.lang.as_deref())
}

fn named(stack: &[Open]) -> String {
    stack
        .last()
        .map_or_else(String::new, |o| format!("{}.{}", o.tag, o.class))
}

/// What a page is made of, as far as these checks read it.
enum Token {
    /// An element opens, with its attributes (names in lower case).
    Open(String, Vec<(String, String)>),
    /// An element closes: by its end tag, or at once when it takes none (a void element, `<x/>`, code and style,
    /// whose content is not text on the page and is left out).
    Close(String),
    Text(String),
}

fn tokens(markup: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut rest = markup;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = after.split_once("-->").map_or("", |(_, r)| r);
        } else if let Some(after) = rest.strip_prefix("</") {
            let (name, r) = after.split_once('>').unwrap_or((after, ""));
            out.push(Token::Close(name.trim().to_string()));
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
            out.push(Token::Open(tag.clone(), attrs));
            rest = r;
            if closed_itself || VOID.contains(&tag.as_str()) {
                out.push(Token::Close(tag));
            } else if tag == "script" || tag == "style" {
                // Code and style are not text on the page.
                let close = format!("</{tag}>");
                rest = rest.split_once(close.as_str()).map_or("", |(_, r)| r);
                out.push(Token::Close(tag));
            }
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            let (text, r) = rest.split_at(end);
            out.push(Token::Text(text.to_string()));
            rest = r;
        }
    }
    out
}

/// The elements open as `tokens` are read, in step with them.
fn push_open(stack: &mut Vec<Open>, tag: &str, attrs: &[(String, String)]) {
    let attr = |n: &str| attrs.iter().find(|(a, _)| a == n).map(|(_, v)| v.clone());
    stack.push(Open {
        tag: tag.to_string(),
        class: attr("class").unwrap_or_default(),
        lang: attr("lang"),
        words_into: None,
    });
}

fn pop_to(stack: &mut Vec<Open>, tag: &str) {
    if let Some(at) = stack.iter().rposition(|o| o.tag == tag) {
        stack.truncate(at);
    }
}

/// Every place in `markup` where one of `needles` stands in a language that is not `""`, as
/// `element: needle` (and the attribute, for one).
pub(super) fn not_unknown(markup: &str, needles: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack: Vec<Open> = Vec::new();
    for token in tokens(markup) {
        match token {
            Token::Close(tag) => pop_to(&mut stack, &tag),
            Token::Open(tag, attrs) => {
                push_open(&mut stack, &tag, &attrs);
                for (name, value) in &attrs {
                    if SPOKEN.contains(&name.as_str()) {
                        for needle in needles {
                            if value.contains(needle) && language_of(&stack) != Some("") {
                                found.push(format!("{} {name}=: {needle}", named(&stack)));
                            }
                        }
                    }
                }
            }
            Token::Text(text) => {
                for needle in needles {
                    if text.contains(needle) && language_of(&stack) != Some("") {
                        found.push(format!("{}: {needle}", named(&stack)));
                    }
                }
            }
        }
    }
    found
}

/// Attributes that hold words of the interface's, and are spoken in the language of their element.
const THE_INTERFACES_WORDS: &[&str] = &[
    "placeholder",
    "aria-label",
    "aria-description",
    "aria-placeholder",
    "aria-roledescription",
    "alt",
];

/// RFC-079 §9 item 1, the other direction: **the interface's own words do not stand in a place that says
/// `lang=""`.** An element that says it, or is under one that does, has none of [`THE_INTERFACES_WORDS`]; its
/// `title` holds only the user's own text (one of `users`); and a field of the user's text (an `input` or a
/// `textarea` that says `lang=""`) is named by `aria-labelledby`, pointing at an element of the page that is
/// **not** under a `lang=""` and holds words. Its `aria-describedby`, if it has one, the same.
pub(super) fn interface_words_under_unknown(markup: &str, users: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack: Vec<Open> = Vec::new();
    // The id of each element, and whether it is under a `lang=""`; and the words each element holds.
    let mut ids: Vec<(String, bool, String)> = Vec::new();
    let mut pointers: Vec<(String, String, String)> = Vec::new();
    for token in tokens(markup) {
        match token {
            Token::Close(tag) => pop_to(&mut stack, &tag),
            Token::Open(tag, attrs) => {
                push_open(&mut stack, &tag, &attrs);
                let unknown = language_of(&stack) == Some("");
                let here = named(&stack);
                let attr = |n: &str| attrs.iter().find(|(a, _)| a == n).map(|(_, v)| v.as_str());
                if let Some(id) = attr("id") {
                    ids.push((id.to_string(), unknown, String::new()));
                    if let Some(open) = stack.last_mut() {
                        open.words_into = Some(ids.len() - 1);
                    }
                }
                if unknown {
                    for (name, value) in &attrs {
                        if THE_INTERFACES_WORDS.contains(&name.as_str()) && !value.is_empty() {
                            found.push(format!(
                                "{here} {name}= holds interface words under lang=\"\": {value}"
                            ));
                        }
                        if name == "title"
                            && !value.is_empty()
                            && !users.iter().any(|u| value.contains(u))
                        {
                            found.push(format!(
                                "{here} title= is not the user's text under lang=\"\": {value}"
                            ));
                        }
                    }
                    let own = attrs.iter().any(|(n, v)| n == "lang" && v.is_empty());
                    if own && (tag == "input" || tag == "textarea") {
                        match attr("aria-labelledby") {
                            Some(id) if !id.is_empty() => {
                                pointers.push((
                                    here.clone(),
                                    "aria-labelledby".into(),
                                    id.to_string(),
                                ));
                            }
                            _ => found
                                .push(format!("{here} says lang=\"\" and has no aria-labelledby")),
                        }
                        if let Some(id) = attr("aria-describedby") {
                            pointers.push((
                                here.clone(),
                                "aria-describedby".into(),
                                id.to_string(),
                            ));
                        }
                    }
                }
            }
            Token::Text(text) => {
                for open in &stack {
                    if let Some(i) = open.words_into {
                        ids[i].2.push_str(text.trim());
                    }
                }
            }
        }
    }
    for (field, how, id) in pointers {
        match ids.iter().find(|(i, _, _)| *i == id) {
            None => found.push(format!("{field} {how}=\"{id}\" points at nothing")),
            Some((_, true, _)) => found.push(format!(
                "{field} {how}=\"{id}\" points at an element that is under lang=\"\""
            )),
            Some((_, false, words)) if words.is_empty() => {
                found.push(format!(
                    "{field} {how}=\"{id}\" points at an element with no words"
                ));
            }
            Some(_) => {}
        }
    }
    found
}

/// RFC-079 §10, **a field never loses the words a sighted reader had**: a field of the user's text (an `input` or a
/// `textarea` that says `lang=""`) whose name is hidden (`.visually-hidden`) and that is **empty** has words in sight,
/// an element that says `data-words-for="<the name's id>"`: in the interface's language (not under a `lang=""`) and
/// `aria-hidden`, because the name already says it. A field that holds text has the user's words to show, and a
/// field whose name is in sight needs nothing more.
pub(super) fn fields_with_no_words_in_sight(markup: &str) -> Vec<String> {
    struct Field {
        here: String,
        name: String,
        empty: bool,
    }
    let mut found = Vec::new();
    let mut stack: Vec<Open> = Vec::new();
    let mut hidden: Vec<String> = Vec::new();
    let mut in_sight: Vec<String> = Vec::new();
    let mut fields: Vec<Field> = Vec::new();
    let mut open_area: Option<usize> = None;
    for token in tokens(markup) {
        match token {
            Token::Close(tag) => {
                if tag == "textarea" {
                    open_area = None;
                }
                pop_to(&mut stack, &tag);
            }
            Token::Open(tag, attrs) => {
                push_open(&mut stack, &tag, &attrs);
                let unknown = language_of(&stack) == Some("");
                let attr = |n: &str| attrs.iter().find(|(a, _)| a == n).map(|(_, v)| v.as_str());
                let here = named(&stack);
                if let Some(id) = attr("id")
                    && attr("class")
                        .is_some_and(|c| c.split_whitespace().any(|c| c == "visually-hidden"))
                {
                    hidden.push(id.to_string());
                }
                if let Some(name) = attr("data-words-for") {
                    if unknown {
                        found.push(format!("{here} stands for {name} under lang=\"\""));
                    }
                    if attr("aria-hidden") != Some("true") {
                        found.push(format!("{here} stands for {name} and is not aria-hidden"));
                    }
                    in_sight.push(name.to_string());
                }
                let own = attrs.iter().any(|(n, v)| n == "lang" && v.is_empty());
                let is_field = (tag == "textarea"
                    || (tag == "input" && matches!(attr("type"), None | Some("text" | "search"))))
                    && own;
                if is_field && let Some(name) = attr("aria-labelledby") {
                    fields.push(Field {
                        here,
                        name: name.to_string(),
                        empty: tag == "textarea" || attr("value").unwrap_or("").is_empty(),
                    });
                    if tag == "textarea" {
                        open_area = Some(fields.len() - 1);
                    }
                }
            }
            Token::Text(text) => {
                if let Some(i) = open_area
                    && !text.trim().is_empty()
                {
                    fields[i].empty = false;
                }
            }
        }
    }
    for f in fields {
        if f.empty && hidden.contains(&f.name) && !in_sight.contains(&f.name) {
            found.push(format!(
                "{} is empty, its name {} is hidden, and no words are in sight",
                f.here, f.name
            ));
        }
    }
    found
}

/// Where the user's text is not marked, in every view and language.
fn unmarked() -> Vec<String> {
    let work = super::browser::Work::new();
    let mut all = Vec::new();
    each_view(&work, &super::WINDOWS[..1], |view, locale, _, markup| {
        let page = super::browser::page(markup, locale, "");
        // The page's own `<html lang>` is the interface's; what is under `<body>` is what is read.
        let body = &page[page.find("<body>").expect("a body")..];
        for place in not_unknown(body, THE_USERS) {
            all.push(format!("{} {}: {place}", view.name, locale.tag()));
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

/// The interface's words under a `lang=""`, in every view and language (RFC-079 §9 item 1).
fn interface_words_under_unknown_in_the_views() -> Vec<String> {
    let work = super::browser::Work::new();
    let mut all = Vec::new();
    let mut fields = 0;
    each_view(&work, &super::WINDOWS[..1], |view, locale, _, markup| {
        let page = super::browser::page(markup, locale, "");
        let body = &page[page.find("<body>").expect("a body")..];
        fields += body.matches("lang=\"\"").count();
        // The user's text in a `title` also includes the JSON key of the value view, too short to be looked for
        // everywhere on a page (`url`).
        let users: Vec<&str> = THE_USERS.iter().copied().chain(["url"]).collect();
        for place in interface_words_under_unknown(body, &users) {
            all.push(format!("{} {}: {place}", view.name, locale.tag()));
        }
    });
    assert!(
        fields > 20,
        "the views show few places of the user's text ({fields})"
    );
    all.sort();
    all.dedup();
    all
}

/// Every view, in both languages: an empty field has words in sight (RFC-079 §10).
#[test]
fn an_empty_field_of_the_users_text_has_words_in_sight_in_every_view() {
    let work = super::browser::Work::new();
    let mut all = Vec::new();
    let mut empty_body = false;
    each_view(&work, &super::WINDOWS[..1], |view, locale, _, markup| {
        let page = super::browser::page(markup, locale, "");
        let body = &page[page.find("<body>").expect("a body")..];
        for place in fields_with_no_words_in_sight(body) {
            all.push(format!("{} {}: {place}", view.name, locale.tag()));
        }
        empty_body |=
            view.name == "writing-empty" && body.contains("data-words-for=\"name-body-editor\"");
    });
    assert!(empty_body, "the empty section's view shows its hint");
    all.sort();
    all.dedup();
    assert_eq!(all, Vec::<String>::new());
}

/// The check can fail: an empty field with a hidden name and nothing in sight; and it lets through a name in sight,
/// a field with text, and a hint that is `aria-hidden` and in the interface's language.
#[test]
fn the_scan_for_words_in_sight_finds_each_fault() {
    let hidden = "<span id=\"n\" class=\"visually-hidden\">Name</span>";
    let faults = |m: &str| fields_with_no_words_in_sight(m);
    assert_eq!(
        faults(&format!(
            "{hidden}<textarea lang=\"\" aria-labelledby=\"n\"></textarea>"
        ))
        .len(),
        1,
        "nothing in sight"
    );
    assert_eq!(
        faults(&format!(
            "{hidden}<input lang=\"\" type=\"text\" aria-labelledby=\"n\" value=\"\"/>"
        ))
        .len(),
        1,
        "an input"
    );
    assert!(
        faults(&format!(
            "{hidden}<textarea lang=\"\" aria-labelledby=\"n\">Alpha</textarea>"
        ))
        .is_empty(),
        "holds text"
    );
    assert!(
        faults(&format!(
            "{hidden}<input lang=\"\" aria-labelledby=\"n\" value=\"Alpha\"/>"
        ))
        .is_empty(),
        "holds text"
    );
    assert!(
        faults("<span id=\"n\">Name</span><input lang=\"\" aria-labelledby=\"n\" value=\"\"/>")
            .is_empty(),
        "a label in sight"
    );
    assert!(
        faults("<h2 id=\"n\">Search</h2><input lang=\"\" aria-labelledby=\"n\" value=\"\"/>")
            .is_empty(),
        "a heading in sight names it"
    );
    assert!(
        faults(&format!("{hidden}<span data-words-for=\"n\" aria-hidden=\"true\">Hint</span><textarea lang=\"\" aria-labelledby=\"n\"></textarea>")).is_empty(),
        "a hint in sight"
    );
    assert_eq!(
        faults(&format!("{hidden}<span data-words-for=\"n\">Hint</span><textarea lang=\"\" aria-labelledby=\"n\"></textarea>")).len(),
        1,
        "a hint that a screen reader would read twice"
    );
    assert_eq!(
        faults(&format!("{hidden}<p lang=\"\"><span data-words-for=\"n\" aria-hidden=\"true\">Hint</span></p><textarea lang=\"\" aria-labelledby=\"n\"></textarea>")).len(),
        1,
        "a hint under a language unknown"
    );
}

#[test]
fn the_interfaces_own_words_never_stand_under_a_language_unknown() {
    assert_eq!(
        interface_words_under_unknown_in_the_views(),
        Vec::<String>::new()
    );
}

/// The check can fail: an attribute with words, a `title` that is not the user's, a field with no name, a name
/// that is itself under `lang=""`, and a pointer at nothing; and it lets the right way through.
#[test]
fn the_scan_for_interface_words_finds_each_fault() {
    let users = ["Alpha"];
    let faults = |m: &str| interface_words_under_unknown(m, &users);
    assert!(
        faults("<input lang=\"\" aria-labelledby=\"n\"/><span id=\"n\">Name</span>").is_empty()
    );
    assert!(
        faults("<p lang=\"\" title=\"Alpha one\">x</p>").is_empty(),
        "a title that holds the user's text"
    );
    assert_eq!(
        faults("<p lang=\"\" aria-label=\"Name\">x</p>").len(),
        1,
        "aria-label"
    );
    assert_eq!(
        faults("<p lang=\"\" placeholder=\"Name\">x</p>").len(),
        1,
        "placeholder"
    );
    assert_eq!(
        faults("<div lang=\"\"><p title=\"Name\">x</p></div>").len(),
        1,
        "title, under one"
    );
    assert!(
        faults("<p title=\"Name\" aria-label=\"Name\">x</p>").is_empty(),
        "the interface's own language: nothing to say"
    );
    assert_eq!(
        faults("<textarea lang=\"\"></textarea>").len(),
        1,
        "a field with no name"
    );
    assert_eq!(
        faults("<textarea lang=\"\" aria-labelledby=\"n\"></textarea>").len(),
        1,
        "a name that is not there"
    );
    assert_eq!(
        faults("<div lang=\"\"><span id=\"n\">Name</span></div><input lang=\"\" aria-labelledby=\"n\"/>").len(),
        1,
        "a name under lang=\"\"" 
    );
    assert_eq!(
        faults("<span id=\"n\"></span><input lang=\"\" aria-labelledby=\"n\"/>").len(),
        1,
        "a name with no words"
    );
    assert_eq!(
        faults("<span id=\"n\">Name</span><span id=\"h\"></span><input lang=\"\" aria-labelledby=\"n\" aria-describedby=\"h\"/>").len(),
        1,
        "a hint with no words"
    );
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
