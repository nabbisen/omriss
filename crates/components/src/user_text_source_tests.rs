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
];

/// `(file, text)`: an element with no class of its own, which says its language in the line given.
const WRITTEN: &[(&str, &str)] = &[
    // Each title of a result's path, in its own language: the user's, or "Item 3".
    ("search_panel.rs", "span { lang: *label_lang, \"{label}\" }"),
];

/// Whether `class` is on an element of `source` with a `lang:` among its own attribute lines: the ones
/// around the class's, up to the next element's `class:` (so that a neighbor's does not count).
fn says_its_language(source: &str, class: &str) -> bool {
    let lines: Vec<&str> = source.lines().collect();
    let mark = format!("class: \"{class}\"");
    let Some(at) = lines.iter().position(|l| l.contains(&mark)) else {
        return false;
    };
    let before = lines[..at]
        .iter()
        .rev()
        .take(3)
        .take_while(|l| !l.contains("class:"));
    let after = lines[at + 1..]
        .iter()
        .take(3)
        .take_while(|l| !l.contains("class:"));
    std::iter::once(&lines[at])
        .chain(before)
        .chain(after)
        .any(|l| l.contains("lang:"))
}

#[test]
fn the_elements_the_views_do_not_show_say_their_text_is_of_no_known_language() {
    let src: PathBuf = ui_layer_roots().remove(0);
    let mut missing: Vec<String> = ELEMENTS
        .iter()
        .filter(|(file, class)| !says_its_language(&read_source(src.join(file)), class))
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
    let with = "span { class: \"a\", lang: \"\", \"x\" }";
    assert!(says_its_language(with, "a"));
    assert!(!says_its_language(with, "c"), "no such element");
    // On the lines of its own, as an element with many attributes is written.
    let spread = "input {\n    class: \"a\",\n    lang: \"\",\n    r#type: \"text\",\n}";
    assert!(says_its_language(spread, "a"));
    // A neighbor's `lang:` is not the element's own.
    let neighbors = "span { class: \"a\", \"x\" }\nspan { class: \"b\", lang: \"\", \"y\" }";
    assert!(!says_its_language(neighbors, "a"));
    assert!(says_its_language(neighbors, "b"));
    let far = "span { lang: \"\", class: \"b\" }\n\n\n\nspan { class: \"a\" }";
    assert!(!says_its_language(far, "a"));
}
