//! RFC-079 §3.2, §7.1: the interface's own sizes and sides, read from the sources.
//!
//! A font size in px does not follow the reader's text size, and a physical side does not follow the
//! writing direction. Neither shows at the default size in a left-to-right language, so neither is
//! seen by looking or by the layout check.

use std::path::Path;

/// Declarations that may break a rule, each as written, with the reason. None does today.
const ALLOWED: &[(&str, &str)] = &[];

/// `property: value` of every declaration in `css`, comments left out.
fn declarations(css: &str) -> Vec<(String, String)> {
    let mut text = String::new();
    let mut rest = css;
    while let Some((before, comment)) = rest.split_once("/*") {
        text.push_str(before);
        rest = comment.split_once("*/").map_or("", |(_, after)| after);
    }
    text.push_str(rest);
    text.split([';', '{', '}'])
        .filter_map(|part| part.split_once(':'))
        // A selector's pseudo-class is not a declaration.
        .filter(|(property, _)| {
            let property = property.trim();
            !property.is_empty() && property.chars().all(|c| c.is_ascii_lowercase() || c == '-')
        })
        .map(|(property, value)| (property.trim().into(), value.trim().into()))
        .collect()
}

fn font_size_in_px(property: &str, value: &str) -> bool {
    let sets_a_size = property == "font-size" || property == "font";
    let px = value
        .as_bytes()
        .windows(3)
        .any(|w| w[0].is_ascii_digit() && &w[1..] == b"px");
    sets_a_size && px
}

fn physical_side(property: &str, value: &str) -> bool {
    let named = property.split('-').any(|p| p == "left" || p == "right");
    let valued = matches!(property, "text-align" | "float" | "clear")
        && (value.starts_with("left") || value.starts_with("right"));
    // `margin: a b c d` is top, right, bottom, left.
    let sides: Vec<&str> = value.split_whitespace().collect();
    let lopsided = matches!(property, "margin" | "padding" | "inset" | "border-width")
        && sides.len() == 4
        && sides[1] != sides[3];
    named || valued || lopsided
}

fn broken(css: &str) -> Vec<String> {
    declarations(css)
        .into_iter()
        .filter(|(p, v)| font_size_in_px(p, v) || physical_side(p, v))
        .map(|(p, v)| format!("{p}: {v}"))
        .filter(|written| !ALLOWED.iter().any(|(allowed, _)| allowed == written))
        .collect()
}

const CSS: &str = include_str!("../../assets/style.css");

#[test]
fn the_style_sheet_has_no_font_size_in_px_and_no_physical_side() {
    assert_eq!(broken(CSS), Vec::<String>::new());
}

#[test]
fn each_kind_of_break_is_noticed() {
    let css = "/* was { margin-left: 1px; } */ a:hover { color: red; font-size: 12px; font: 600 11px/1 serif;\
               margin-left: 1rem; right: 0; text-align: left; border-top-right-radius: 4px;\
               padding: 0 1rem 0 2rem } b { padding: 0 1rem 0 1rem; font-size: 0.75rem }";
    assert_eq!(
        broken(css),
        [
            "font-size: 12px",
            "font: 600 11px/1 serif",
            "margin-left: 1rem",
            "right: 0",
            "text-align: left",
            "border-top-right-radius: 4px",
            "padding: 0 1rem 0 2rem",
        ]
    );
}

/// The reader's own size at the root, and the interface a fixed part of it.
#[test]
fn the_root_is_the_readers_size() {
    let css = CSS.replace("\r\n", "\n");
    assert!(css.contains("\nhtml { font-size: 100%; }\n"));
    assert!(css.contains("\nbody, #main { font-size: 0.875rem; }\n"));
}

/// Styles written in the code, such as the Map's indentation, follow the same rule for sides.
#[test]
fn no_style_in_the_code_names_a_physical_side() {
    let mut found = Vec::new();
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in ["src", "../components/src"] {
        look(&manifest.join(dir), &mut found);
    }
    assert_eq!(found, Vec::<String>::new());
}

fn look(dir: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("sources") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().expect("a name").to_string_lossy();
        if path.is_dir() {
            if name != "tests" {
                look(&path, found);
            }
        } else if name.ends_with(".rs") && !name.ends_with("tests.rs") {
            let source = std::fs::read_to_string(&path).expect("a source");
            for side in [
                "padding-left",
                "padding-right",
                "margin-left",
                "margin-right",
            ] {
                if source.contains(&format!("{side}:")) {
                    found.push(format!("{}: {side}", path.display()));
                }
            }
        }
    }
}
