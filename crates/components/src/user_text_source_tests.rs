//! RFC-079 §8.1: the user's own text says it is of no known language (`lang=""`). The app crate's
//! `layout_check::user_text` reads the markup of every view for it; this names the elements the views
//! do not show, so that none is left out: a search result's path and preview, the search field, the
//! welcome page's recent files. Each is a place in the sources where the element's own lines carry `lang:`.

use std::path::PathBuf;

use crate::source_scan::{read_source, ui_layer_roots};

/// `(file in this crate's src, the element's class)`: elements that show the user's text.
const ELEMENTS: &[(&str, &str)] = &[
    ("search_panel.rs", "search-input"),
    ("search_panel.rs", "result-preview"),
    ("welcome.rs", "recent-name"),
    ("welcome.rs", "recent-dir hint-text"),
    // The copy of a text area's text that gives it its height: it must wrap as the field does, so it
    // says the same language (the layout check found it: a Japanese interface, a long web address).
    (
        "focused_content_pane/structured.rs",
        "structured-value-grow",
    ),
    // The fields of the user's text, and the displays of it.
    ("focused_content_pane.rs", "body-editor"),
    ("raw_source.rs", "raw-editor"),
    (
        "focused_content_pane/structured.rs",
        "structured-value-input",
    ),
    (
        "focused_content_pane/structured.rs",
        "structured-group-summary",
    ),
    ("preview_pane.rs", "preview-body"),
    ("preview_pane.rs", "preview-title"),
    ("search_panel.rs", "search-input"),
    ("split_dialog.rs", "search-input split-dialog-input"),
    ("sentence.rs", "users-text"),
];

/// `(file, text)`: an element with no class of its own, which says its language in the line given.
const WRITTEN: &[(&str, &str)] = &[
    // Each title of a result's path, in its own language: the user's, or "Item 3".
    ("search_panel.rs", "span { lang: *label_lang, \"{label}\" }"),
];

/// The text of every `{ … }` group of `source`, as written, **without the groups inside it**: for an element of
/// `rsx!` that is its own attributes (and its text), and none of its children's. Strings are read as strings, so a
/// brace in one (`"{name}"`) opens nothing.
fn own_text_of_groups(source: &str) -> Vec<String> {
    let mut done = Vec::new();
    let mut open: Vec<String> = Vec::new();
    let mut in_string = false;
    let mut chars = source.chars();
    while let Some(c) = chars.next() {
        if in_string {
            if let Some(top) = open.last_mut() {
                top.push(c);
            }
            if c == '\\' {
                if let Some(next) = chars.next() {
                    if let Some(top) = open.last_mut() {
                        top.push(next);
                    }
                }
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_string = true;
                if let Some(top) = open.last_mut() {
                    top.push(c);
                }
            }
            '{' => {
                if let Some(top) = open.last_mut() {
                    top.push_str("{}");
                }
                open.push(String::new());
            }
            '}' => {
                if let Some(text) = open.pop() {
                    done.push(text);
                }
            }
            _ => {
                if let Some(top) = open.last_mut() {
                    top.push(c);
                }
            }
        }
    }
    done
}

/// Whether an element's own text says `lang: ""`: the attribute `lang`, on the element itself, with the value
/// exactly the empty string (not `lang: "en"`, not `lang: label_lang`), and not a longer name that ends in it.
fn says_no_language(own: &str) -> bool {
    let mut from = 0;
    while let Some(at) = own[from..].find("lang:") {
        let at = from + at;
        let named_alone =
            at == 0 || !own[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '-');
        let value = own[at + 5..].trim_start();
        let exactly_empty = value.starts_with("\"\"") && {
            let after = value[2..].trim_start();
            after.is_empty() || after.starts_with([',', '}'])
        };
        if named_alone && exactly_empty {
            return true;
        }
        from = at + 5;
    }
    false
}

/// Every element of `source` with the class `class` says `lang: ""` **itself** (RFC-079 §9 item 3): the attribute is
/// on the element, not on one near it; its value is exactly `""`; and each element with the class is held to it, not
/// the first. `None` when there is no such element at all.
fn every_element_says_its_language(source: &str, class: &str) -> Option<bool> {
    let mark = format!("class: \"{class}\"");
    let owners: Vec<String> = own_text_of_groups(source)
        .into_iter()
        .filter(|own| {
            own.match_indices(&mark).any(|(at, _)| {
                let after = own[at + mark.len()..].trim_start();
                // The whole class, and not the start of a longer list.
                after.is_empty() || after.starts_with([',', '}', '\n'])
            })
        })
        .collect();
    (!owners.is_empty()).then(|| owners.iter().all(|own| says_no_language(own)))
}

#[test]
fn the_elements_the_views_do_not_show_say_their_text_is_of_no_known_language() {
    let src: PathBuf = ui_layer_roots().remove(0);
    let mut missing: Vec<String> = ELEMENTS
        .iter()
        .filter(|(file, class)| {
            every_element_says_its_language(&read_source(src.join(file)), class) != Some(true)
        })
        .map(|(file, class)| format!("{file}: .{class}"))
        .collect();
    missing.extend(
        WRITTEN
            .iter()
            .filter(|(file, text)| !read_source(src.join(file)).contains(text))
            .map(|(file, text)| format!("{file}: {text}")),
    );
    assert_eq!(missing, Vec::<String>::new());
}

#[test]
fn the_scan_notices_an_element_without_lang() {
    let says = |source: &str, class: &str| every_element_says_its_language(source, class);
    let with = "span { class: \"a\", lang: \"\", \"x\" }";
    assert_eq!(says(with, "a"), Some(true));
    assert_eq!(says(with, "c"), None, "no such element");
    // On the lines of its own, as an element with many attributes is written.
    let spread = "input {\n    class: \"a\",\n    lang: \"\",\n    r#type: \"text\",\n}";
    assert_eq!(says(spread, "a"), Some(true));
    // A neighbor's `lang:` is not the element's own, however near it is.
    let neighbors = "span { class: \"a\", \"x\" }\nspan { class: \"b\", lang: \"\", \"y\" }";
    assert_eq!(says(neighbors, "a"), Some(false));
    assert_eq!(says(neighbors, "b"), Some(true));
    let far = "span { lang: \"\", class: \"b\" }\n\n\n\nspan { class: \"a\" }";
    assert_eq!(says(far, "a"), Some(false));
    // The value is exactly `""`: another language, or a name, is not "no known language".
    for wrong in [
        "lang: \"en\"",
        "lang: label_lang",
        "lang: \" \"",
        "lang: *label_lang",
        "xlang: \"\"",
    ] {
        let source = format!("span {{ class: \"a\", {wrong}, \"x\" }}");
        assert_eq!(says(&source, "a"), Some(false), "{wrong}");
    }
    // The attribute is on the element itself, not on a child.
    let child = "div { class: \"a\", span { lang: \"\", \"x\" } }";
    assert_eq!(says(child, "a"), Some(false));
    // Every element with the class is held to it, not the first.
    let two = "span { class: \"a\", lang: \"\" }\nspan { class: \"a\", \"x\" }";
    assert_eq!(says(two, "a"), Some(false));
    // A longer class list is another class.
    let longer = "span { class: \"a b\", \"x\" }";
    assert_eq!(says(longer, "a"), None);
    // A brace in a string opens no element.
    let braces = "span { class: \"a\", title: \"{x}\", lang: \"\" }";
    assert_eq!(says(braces, "a"), Some(true));
}
