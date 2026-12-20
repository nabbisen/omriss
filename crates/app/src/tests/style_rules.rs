//! RFC-079 §3.2, §7.1, §8.2: the interface's own sizes and sides, read from the sources.
//!
//! A font size in px does not follow the reader's text size, and a physical side does not follow the
//! writing direction. Neither shows at the default size in a left-to-right language, so neither is
//! seen by looking or by the layout check. Nor is a width, a gap or a height in px: the text grows and
//! the box it is in does not (§8.2).

use std::path::Path;

/// Declarations that may break a rule, each as written, with the reason. None breaks the first two
/// rules today.
const ALLOWED: &[(&str, &str)] = &[];

/// Absolute-length declarations that stay, each **in its own rule** (the selector, as the sheet writes it) and as
/// written, with the reason (§8.2, RFC-079 §9 item 3). The same declaration in any other rule is found. Everything
/// else that is a length is in `rem`, or in `em`, which is relative to the text it sits in and so follows the
/// reader's size. Borders, outlines, radii and shadows are not here: they are named by their property in
/// [`THE_LINE_AND_THE_CORNER`], since a line is a pixel of the screen, not of the text.
const ABSOLUTE_ALLOWED: &[(&str, &str, &str)] = &[
    (
        ".toolbar-sep",
        "width: 1px",
        "the toolbar's separator: a hairline, one device pixel wide whatever the text size",
    ),
    (
        ".row-menu-sep",
        "height: 1px",
        "the row menu's separator: a hairline, one device pixel high whatever the text size",
    ),
];

/// Properties whose length is a line or a corner, which does not grow with the text.
const THE_LINE_AND_THE_CORNER: &[&str] = &[
    "border",
    "border-top",
    "border-bottom",
    "border-left",
    "border-right",
    "border-inline-start",
    "border-inline-end",
    "border-block-start",
    "border-block-end",
    "border-width",
    "border-radius",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-bottom-left-radius",
    "border-bottom-right-radius",
    "border-start-start-radius",
    "border-start-end-radius",
    "border-end-start-radius",
    "border-end-end-radius",
    "outline",
    "outline-width",
    "outline-offset",
    "box-shadow",
    "text-shadow",
];

/// The units that do not follow the reader's text size.
const ABSOLUTE_UNITS: &[&str] = &["px", "pt", "pc", "cm", "mm", "in", "q"];

/// Whether `value` has a length in an absolute unit (`12px`, `0.5pt`; not `px` in a name).
fn has_absolute_length(value: &str) -> bool {
    let chars: Vec<char> = value.to_ascii_lowercase().chars().collect();
    let mut at = 0;
    while at < chars.len() {
        if chars[at].is_ascii_digit()
            || (chars[at] == '.' && chars.get(at + 1).is_some_and(char::is_ascii_digit))
        {
            let mut end = at;
            while end < chars.len() && (chars[end].is_ascii_digit() || chars[end] == '.') {
                end += 1;
            }
            let unit: String = chars[end..]
                .iter()
                .take_while(|c| c.is_ascii_alphabetic())
                .collect();
            if ABSOLUTE_UNITS.contains(&unit.as_str()) {
                return true;
            }
            at = end + unit.len();
        } else if chars[at].is_ascii_alphabetic() || chars[at] == '-' || chars[at] == '_' {
            // A name (`--panel-2px`, `h2`): its digits are not a length.
            while at < chars.len()
                && (chars[at].is_ascii_alphanumeric() || chars[at] == '-' || chars[at] == '_')
            {
                at += 1;
            }
        } else {
            at += 1;
        }
    }
    false
}

/// Declarations in `css` with a length in an absolute unit that neither a line nor a corner nor the
/// allow-list covers, and media queries in an absolute unit (they would not follow the text size either).
fn absolute(css: &str) -> Vec<String> {
    let mut found: Vec<String> = each_declaration(css)
        .into_iter()
        .filter(|(_, p, v)| {
            has_absolute_length(v) && !THE_LINE_AND_THE_CORNER.contains(&p.as_str())
        })
        .filter(|(selector, p, v)| {
            let written = format!("{p}: {v}");
            !ABSOLUTE_ALLOWED
                .iter()
                .any(|(allowed_in, allowed, _)| allowed_in == selector && *allowed == written)
        })
        .map(|(_, p, v)| format!("{p}: {v}"))
        .collect();
    let mut rest = css;
    while let Some((_, after)) = rest.split_once("@media") {
        let (query, next) = after.split_once('{').unwrap_or((after, ""));
        if has_absolute_length(query) {
            found.push(format!("@media{query}"));
        }
        rest = next;
    }
    found
}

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

#[test]
fn every_length_follows_the_readers_text_size() {
    assert_eq!(absolute(CSS), Vec::<String>::new());
}

/// Each kind of break is noticed, and what is allowed is not.
#[test]
fn each_kind_of_absolute_length_is_noticed() {
    let css = "a { width: 12px; padding: 0 4px 0.5rem; margin: 1pt; gap: 0.25cm; height: 1px; top: 2in;\
               border: 1px solid red; border-radius: 6px; outline-offset: -3px; box-shadow: 0 1px 2px #000;\
               line-height: 1.4; max-width: 40rem; margin-top: 0.5em; color: var(--a-2px); width: calc(100% - 3px) }\
               @media (min-width: 600px) { b { width: 1rem } } @media (prefers-reduced-motion: reduce) { c { top: 0 } }\
               .toolbar-sep { width: 1px } .row-menu-sep { height: 1px } .other { width: 1px } .toolbar-sep { height: 1px }";
    assert_eq!(
        absolute(css),
        [
            "width: 12px",
            "padding: 0 4px 0.5rem",
            "margin: 1pt",
            "gap: 0.25cm",
            "height: 1px",
            "top: 2in",
            "width: calc(100% - 3px)",
            // A hairline is allowed in the rule that names it, and nowhere else.
            "width: 1px",
            "height: 1px",
            "@media (min-width: 600px) ",
        ]
    );
}

/// The reader's own size at the root, and the interface a fixed part of it.
#[test]
fn the_root_is_the_readers_size() {
    let css = CSS.replace("\r\n", "\n");
    assert!(css.contains("\nhtml { font-size: var(--root-size, 100%); }\n"));
    assert!(css.contains("\nbody, #main { font-size: 0.875rem; }\n"));
}

/// RFC-080 §11.1.2: "text, controls and spacing scale together". A button has a size of its own from the
/// browser (13.333px), which no text size moves: said in `rem` in the sheet, it follows. Found by the GUI check
/// of the text size (a button did not grow), which the layout check cannot see: a button that does not grow
/// still fits.
#[test]
fn a_button_says_its_size_in_rem_so_that_it_follows_the_text_size() {
    let css = CSS.replace("\r\n", "\n");
    let rule = css
        .split("\nbutton {")
        .nth(1)
        .and_then(|rest| rest.split_once('}'))
        .map(|(rule, _)| rule)
        .expect("the base rule for a button");
    let size = declarations(rule)
        .into_iter()
        .find(|(property, _)| property == "font-size")
        .expect("a button has no font-size of its own, and so has the browser's (13.333px)")
        .1;
    assert!(size.ends_with("rem"), "{size}");
    // The browser's own, so that the look at 100 % is what it was in WebView2 and in the layout check.
    let rem: f64 = size.trim_end_matches("rem").parse().expect("a number");
    assert!((rem * 16.0 - 40.0 / 3.0).abs() < 0.001, "{size}");
}

/// RFC-080 §5.1, §5.5: the writing takes its font and its line height from the root's two properties, so that
/// the font and the line spacing chosen reach the Writing Area, the plain file text and the raw editors; and the
/// defaults are what was always drawn (the monospace stack, 1.6 and 1.65).
#[test]
fn the_writing_follows_the_font_and_the_line_spacing_the_root_names() {
    let css = CSS.replace("\r\n", "\n");
    for (selector, base) in [
        ("textarea.body-editor {", "1.6"),
        ("textarea.raw-editor {", "1.65"),
        (".raw-code {", "1.65"),
    ] {
        let rule = css
            .split(&format!("\n{selector}"))
            .nth(1)
            .and_then(|rest| rest.split_once('}'))
            .map(|(rule, _)| rule)
            .unwrap_or_else(|| panic!("{selector}"));
        assert!(
            rule.contains(&format!(
                "/calc({base} * var(--line-scale)) var(--writing-font);"
            )),
            "{selector}: {rule}"
        );
    }
    let raw = css
        .split("\n.structured-raw-editor {")
        .nth(1)
        .and_then(|rest| rest.split_once('}'))
        .map(|(rule, _)| rule)
        .expect("the structured raw editor");
    assert!(raw.contains("font-family: var(--writing-font);") && raw.contains("var(--line-scale)"));
    // The root's defaults, and one rule for each choice.
    assert!(css.contains(":root, [data-writing-font=\"mono\"] { --writing-font: ui-monospace,"));
    assert!(css.contains(":root, [data-line-spacing=\"normal\"] { --line-scale: 1; }"));
    for font in omriss_ui::WritingFont::ALL {
        assert!(
            css.contains(&format!("[data-writing-font=\"{}\"]", font.attr())),
            "{font:?}"
        );
    }
    for spacing in omriss_ui::LineSpacing::ALL {
        assert!(
            css.contains(&format!("[data-line-spacing=\"{}\"]", spacing.attr())),
            "{spacing:?}"
        );
    }
    // More room is more: the factors rise.
    let scale = |name: &str| -> f64 {
        let at = css
            .find(&format!("[data-line-spacing=\"{name}\"] {{ --line-scale: "))
            .expect(name);
        let rest = &css[at..];
        let value = rest
            .split("--line-scale: ")
            .nth(1)
            .unwrap()
            .split(';')
            .next()
            .unwrap();
        value.parse().unwrap()
    };
    assert!(scale("normal") < scale("relaxed") && scale("relaxed") < scale("loose"));
}

/// RFC-080 §13 item 2: every place where a document's text is written or shown as the document's own takes the
/// font and the line spacing chosen: the Writing Area, the plain file text, the raw editors, **and the JSON value
/// field** (its input, the text area that grows with it and the hidden copy that sizes it, and the two read-only
/// displays). The text size reaches all of them through `rem`. Named one by one, so that a new editor has to be
/// named here, and a literal `monospace` is found where it is not an interface's own.
#[test]
fn every_editor_follows_the_font_the_line_spacing_and_the_text_size() {
    let css = CSS.replace("\r\n", "\n");
    let rule_of = |selector: &str| -> String {
        let at = css
            .find(&format!("\n{selector} {{"))
            .unwrap_or_else(|| panic!("no rule for {selector}"));
        let rest = &css[at..];
        rest[..rest.find('}').expect("its end")].to_string()
    };
    for selector in [
        "textarea.body-editor",
        "textarea.raw-editor",
        ".raw-code",
        ".structured-raw-editor",
        ".structured-value-input",
        ".structured-value-display",
        ".structured-group-summary",
    ] {
        let rule = rule_of(selector);
        assert!(
            rule.contains("var(--writing-font)"),
            "{selector}: the font: {rule}"
        );
        assert!(
            rule.contains("var(--line-scale)"),
            "{selector}: the line spacing: {rule}"
        );
    }
    // The field that grows: its box, the copy that sizes it and the text area share the one line height.
    assert!(
        rule_of(".structured-value-grow").contains("calc(1.4 * var(--line-scale))"),
        "the grow box's line height"
    );
    let both = {
        let at = css
            .find("\n.structured-value-grow::after,\n.structured-value-grow > .structured-value-input {")
            .expect("the copy and the text area share a rule");
        let rest = &css[at..];
        rest[..rest.find('}').expect("its end")].to_string()
    };
    assert!(both.contains("font-family: var(--writing-font);"), "{both}");
    assert!(both.contains("line-height: inherit;"), "{both}");
    // A literal monospace is the interface's own (a shortcut's glyphs), never a place for writing.
    let literal: Vec<&str> = css
        .lines()
        .filter(|l| l.contains("monospace") && !l.contains("--writing-font:"))
        .map(str::trim)
        .collect();
    assert!(
        literal.iter().all(|l| l.contains("shortcut")
            || l.contains("remote-image-url")
            || l.starts_with("flex: 0 0 6rem")
            || l.starts_with("font-family: ui-monospace, monospace; font-size: 0.88em")),
        "a font written as monospace where the font is a choice: {literal:?}"
    );
}

/// RFC-080 §13 item 5: the root's size is set **in one place**, `--root-size`. The page's head sets it as the page is
/// parsed and the script changes it; the sheet, which comes later in the page than the head, has one rule for
/// `html`'s `font-size`, and it reads the property. A rule that wrote a size of its own would beat the head's, and
/// a window that opens at 150 % would show 100 % until a script ran.
#[test]
fn the_root_size_is_one_custom_property_that_the_sheet_reads() {
    let css = CSS.replace("\r\n", "\n");
    assert!(css.contains("\nhtml { font-size: var(--root-size, 100%); }"));
    // No other rule on the root writes a font size.
    let mut writers = Vec::new();
    for rule in css.split('}') {
        let Some((selector, body)) = rule.split_once('{') else {
            continue;
        };
        let selector = selector.trim().rsplit('\n').next().unwrap_or("").trim();
        if (selector == "html" || selector == ":root") && body.contains("font-size") {
            writers.push(format!("{selector} {{{body}}}"));
        }
    }
    assert_eq!(writers.len(), 1, "{writers:?}");
    assert!(writers[0].contains("var(--root-size"), "{writers:?}");
}

/// What a `:hover` rule says that shows something that was not shown: `display`, `visibility`, `content`, or an
/// `opacity` that is not 0 (the value that hides is not the fault; showing is). The rules named `hover` here are
/// the ones that give the pointer something to find.
fn hover_shows(css: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (selector, body) in rules(css) {
        if !selector.contains(":hover") {
            continue;
        }
        for declaration in body.split(';') {
            let Some((property, value)) = declaration.split_once(':') else {
                continue;
            };
            let (property, value) = (property.trim(), value.trim());
            let shows = match property {
                "display" => value != "none",
                "visibility" => value != "hidden" && value != "collapse",
                "content" => value != "none" && value != "normal" && value != "\"\"",
                "opacity" => value.parse::<f64>().is_ok_and(|n| n > 0.0),
                _ => false,
            };
            if shows {
                found.push(format!("{selector} {{ {property}: {value} }}"));
            }
        }
    }
    found
}

/// RFC-080 R3, §13 item 9: **nothing is behind hover.** What a control or a row shows is shown without the pointer:
/// a keyboard user, a touch user and a screen reader never hover. A `:hover` rule may change a color, an edge or a
/// background (the pointer is told it is on something); it never shows content (`display`, `visibility`, `content`,
/// or an `opacity` that was 0).
#[test]
fn no_hover_rule_shows_content() {
    let css = CSS.replace("\r\n", "\n");
    assert_eq!(hover_shows(&css), Vec::<String>::new());
    // The sheet has hover rules, so the scan sees something.
    assert!(
        rules(&css)
            .iter()
            .filter(|(s, _)| s.contains(":hover"))
            .count()
            >= 20,
        "the scan looks wrong"
    );
}

/// The scan sees each way of showing something on hover, and not a change of color.
#[test]
fn each_way_of_showing_on_hover_is_noticed() {
    for (css, hit) in [
        (".row:hover .tip { display: block; }", true),
        (".row:hover .tip { visibility: visible; }", true),
        (".row:hover::after { content: \"x\"; }", true),
        (".row:hover .tip { opacity: 1; }", true),
        (".row:hover .tip { opacity: 0.6; }", true),
        (".row:hover .tip { display: none; }", false),
        (".row:hover .tip { opacity: 0; }", false),
        (
            ".row:hover { background: var(--accent-soft); border-color: var(--edge); }",
            false,
        ),
        (".row:focus .tip { display: block; }", false),
    ] {
        assert_eq!(!hover_shows(css).is_empty(), hit, "{css}");
    }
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

/// The scan of a style in the code reads a length in an absolute unit, and only that.
#[test]
fn a_length_in_an_absolute_unit_is_read_as_one() {
    assert!(has_absolute_length(" \"flex: 1; padding: 4px\","));
    assert!(has_absolute_length("margin: 0.5PT"));
    assert!(!has_absolute_length(" \"flex: 1; padding: {indent}rem\","));
    assert!(!has_absolute_length("font: 600 0.75rem/1.4 serif"));
    assert!(!has_absolute_length("var(--panel-2px)"));
}

/// Every `style:` attribute in `source`, as `(line, the value as written)`: the whole expression, over as many
/// lines as it takes (a string with line breaks in it, or a `format!` whose arguments are on lines of their own),
/// up to the `,` or the closing brace that ends the attribute.
fn style_attributes(source: &str) -> Vec<(usize, String)> {
    let bytes: Vec<char> = source.chars().collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at + 6 <= bytes.len() {
        let here: String = bytes[at..at + 6].iter().collect();
        let boundary = at == 0 || !(bytes[at - 1].is_alphanumeric() || bytes[at - 1] == '_');
        if here != "style:" || !boundary {
            at += 1;
            continue;
        }
        let line = bytes[..at].iter().filter(|c| **c == '\n').count() + 1;
        let (mut depth, mut in_string, mut end) = (0i32, false, at + 6);
        while end < bytes.len() {
            let c = bytes[end];
            if in_string {
                if c == '\\' {
                    end += 1;
                } else if c == '"' {
                    in_string = false;
                }
            } else {
                match c {
                    '"' => in_string = true,
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => {
                        if depth == 0 {
                            break;
                        }
                        depth -= 1;
                    }
                    ',' if depth == 0 => break,
                    _ => {}
                }
            }
            end += 1;
        }
        found.push((line, bytes[at + 6..end.min(bytes.len())].iter().collect()));
        at = end;
    }
    found
}

/// A style written over several lines is read whole, and each one is found; one that is not a style is not.
#[test]
fn a_style_written_over_several_lines_is_read_whole() {
    let source = "a { style: \"flex: 1\", b }\n\
        c { style: \"padding: 0.5rem;\n   margin-top: 4px\", d }\n\
        e { style: format!(\n   \"width: {}px; height: 2rem\",\n   n\n), f }\n\
        g { lifestyle: \"width: 9px\" }\n\
        h { style: if on { \"a: 1rem\" } else { \"b: 2px\" }, i }";
    let found = style_attributes(source);
    let lines: Vec<usize> = found.iter().map(|(l, _)| *l).collect();
    assert_eq!(lines, [1, 2, 4, 9]);
    let absolute: Vec<usize> = found
        .iter()
        .filter(|(_, s)| has_absolute_length(s))
        .map(|(l, _)| *l)
        .collect();
    // `4px` on the second line of the second one, `{}px` is not a length yet (a number is put in), `2px` in the last.
    assert_eq!(absolute, [2, 9]);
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
            // A style written in the code is a length like any other (§8.2), whether it is written on one line
            // or over several (RFC-079 §9 item 3).
            for (at, style) in style_attributes(&source) {
                if has_absolute_length(&style) {
                    found.push(format!("{}:{at}: {}", path.display(), style.trim()));
                }
            }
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

// ── RFC-080 §5.4 (item 10, PR 5): the clarity rules, read from the style sheet ──

/// The rules of the style sheet, each as `(selector, body)`, without comments.
fn rules(css: &str) -> Vec<(String, String)> {
    let mut text = String::new();
    let mut rest = css;
    while let Some((before, comment)) = rest.split_once("/*") {
        text.push_str(before);
        rest = comment.split_once("*/").map_or("", |(_, after)| after);
    }
    text.push_str(rest);
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(open) = text[at..].find('{') {
        let open = at + open;
        let selector = text[at..open].trim().to_string();
        let Some(close) = text[open..].find('}') else {
            break;
        };
        let body = &text[open + 1..open + close];
        // An at-rule holds rules: its own `{` is skipped, and the rules inside are read in turn.
        if body.contains('{') {
            at = open + 1;
            continue;
        }
        // The end of an at-rule's block is not part of the next rule's selector.
        let selector = selector.trim_start_matches(|c: char| c == '}' || c.is_whitespace());
        found.push((selector.replace('\n', " "), body.to_string()));
        at = open + close + 1;
    }
    found
}

fn each_declaration(css: &str) -> Vec<(String, String, String)> {
    rules(css)
        .into_iter()
        .flat_map(|(selector, body)| {
            body.split(';')
                .filter_map(|d| d.split_once(':'))
                .map(|(p, v)| (selector.clone(), p.trim().to_string(), v.trim().to_string()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// RFC-080 §5.4.4: no informational text in italic or all capitals; long text is never justified or centered.
/// What is left is what the *document* says for itself (an emphasized word is the author's, and is shown as written).
#[test]
fn no_informational_text_is_italic_capitalized_justified_or_centered() {
    let css = CSS.replace("\r\n", "\n");
    let mut found = Vec::new();
    for (selector, property, value) in each_declaration(&css) {
        let bad = match (property.as_str(), value.as_str()) {
            ("font-style", "italic") => selector != ".preview-body em",
            ("text-transform", "uppercase" | "capitalize") => true,
            ("text-align", "justify" | "center") => {
                // The caret's slot is a one-character cell, not text.
                selector != ".dx-swdir-caret"
            }
            _ => false,
        };
        if bad {
            found.push(format!("{selector} {{ {property}: {value} }}"));
        }
    }
    assert_eq!(found, Vec::<String>::new());
}

/// Nothing informational is smaller than 0.875 of the base size (RFC-080 §5.4.4). The base is the body's
/// `0.875rem` (RFC-079 §8.2), so the floor is 0.7656rem; a decoration is not informational, and is named here.
#[test]
fn nothing_informational_is_below_the_floor() {
    const FLOOR: f64 = 0.875 * 0.875;
    const DECORATION: &[(&str, &str)] = &[];
    let css = CSS.replace("\r\n", "\n");
    let mut found = Vec::new();
    for (selector, property, value) in each_declaration(&css) {
        let size = match property.as_str() {
            "font-size" => value.strip_suffix("rem"),
            "font" => value
                .split_whitespace()
                .find(|part| part.ends_with("rem") || part.contains("rem/"))
                .map(|part| {
                    part.split('/')
                        .next()
                        .unwrap_or(part)
                        .trim_end_matches("rem")
                }),
            _ => None,
        };
        let Some(size) = size.and_then(|s| s.parse::<f64>().ok()) else {
            continue;
        };
        if size < FLOOR && !DECORATION.iter().any(|(s, _)| *s == selector) {
            found.push(format!("{selector}: {size}rem"));
        }
    }
    assert_eq!(found, Vec::<String>::new());
}

/// RFC-080 §5.4.5: grey is for de-emphasis only. Every use of `--muted` is named here with its reason; status
/// text, labels, hints and every control's name use the full text color. The list is held to the style sheet both
/// ways: a use that is not on it fails, and an entry that is no longer used fails.
#[test]
fn grey_is_used_only_where_it_is_named_and_for_de_emphasis() {
    const GREY: &[(&str, &str)] = &[
        (
            ".toolbar-icon-btn:disabled",
            "a disabled control (WCAG 1.4.3 exempts it)",
        ),
        (".document-map-create-action:disabled", "a disabled control"),
        (".row-menu-item:disabled", "a disabled menu item"),
        (
            ".dx-swdir-icon::before",
            "a decorative glyph that carries no word",
        ),
        (
            ".ellipsis",
            "the breadcrumb's \u{2026}, a separator and not words",
        ),
        (
            ".preview-body blockquote",
            "the user's own document: a quotation is set back",
        ),
        (".preview-body del", "the user's own document: deleted text"),
        (
            ".preview-body .remote-image",
            "a dashed border around a placeholder, not text",
        ),
        (".document-map-show-raw:hover", "a border"),
        (
            ".field-hint",
            "the hint of an empty field: de-emphasis, and in the interface's font, so that it is not typed text (RFC-079 §11)",
        ),
    ];
    let css = CSS.replace("\r\n", "\n");
    let mut used: Vec<String> = each_declaration(&css)
        .into_iter()
        .filter(|(_, _, value)| value.contains("var(--muted)"))
        .map(|(selector, _, _)| selector)
        .collect();
    used.sort();
    used.dedup();
    let mut named: Vec<String> = GREY.iter().map(|(s, _)| (*s).to_string()).collect();
    named.sort();
    assert_eq!(
        used, named,
        "a use of --muted that is not named, or one that is named and gone"
    );
    assert!(GREY.iter().all(|(_, why)| !why.is_empty()));
}

/// RFC-079 §10, §11: the hint of an empty field takes no click and no key (the field under it does), is positioned
/// over the field and not in its flow, and **does not look like typed text**: the muted color (named in the grey list)
/// and **the interface's font**, never the writing font.
#[test]
fn the_hint_over_an_empty_field_takes_nothing_and_does_not_look_like_typed_text() {
    let css = CSS.replace("\r\n", "\n");
    let declared: Vec<(String, String)> = each_declaration(&css)
        .into_iter()
        .filter(|(selector, _, _)| selector == ".field-hint")
        .map(|(_, property, value)| (property.trim().to_string(), value.trim().to_string()))
        .collect();
    let has = |p: &str, v: &str| declared.iter().any(|(dp, dv)| dp == p && dv == v);
    assert!(has("pointer-events", "none"), "{declared:?}");
    assert!(has("position", "absolute"), "{declared:?}");
    assert!(has("color", "var(--muted)"), "{declared:?}");
    assert!(
        declared
            .iter()
            .all(|(p, v)| !(p.starts_with("font") && v.contains("--writing-font"))),
        "the hint is in the interface's font: {declared:?}"
    );
    assert!(
        declared
            .iter()
            .all(|(p, _)| p != "font-family" && p != "font"),
        "the font is the one it inherits: {declared:?}"
    );
}

/// The welcome text is read from the start of the line, never centered (RFC-080 §5.4.4).
#[test]
fn the_welcome_text_starts_at_the_start_of_the_line() {
    let css = CSS.replace("\r\n", "\n");
    assert!(css.contains(".welcome-inner { text-align: start;"));
}

/// RFC-080 §5.4a with RFC-013: the root crumb never shrinks, so on a short line the picture of the Up button is what
/// goes, and its word stays (found by the layout check, Japanese at 150 % in the 720x480 window). The rule is a
/// container query on the breadcrumb, in `rem` like every length; and a picture is drawn in the word's color, sized in
/// `em` (§5.4a.5).
#[test]
fn an_icon_is_sized_in_em_and_the_up_buttons_gives_way_on_a_short_line() {
    let css = CSS.replace("\r\n", "\n");
    let icon = css
        .split("\n.icon {")
        .nth(1)
        .and_then(|rest| rest.split_once('}'))
        .map(|(rule, _)| rule)
        .expect("the base rule for an icon");
    let said: std::collections::BTreeMap<_, _> = declarations(icon).into_iter().collect();
    assert_eq!(said.get("width").map(String::as_str), Some("1.25em"));
    assert_eq!(said.get("height").map(String::as_str), Some("1.25em"));
    assert_eq!(said.get("fill").map(String::as_str), Some("currentColor"));
    assert!(css.contains(".breadcrumb { container: breadcrumb / inline-size; }"));
    let query = css
        .split("@container breadcrumb (max-width: 12rem) {")
        .nth(1)
        .and_then(|rest| rest.split_once("\n}"))
        .map(|(body, _)| body)
        .expect("the Up button's picture gives way on a short line");
    assert!(
        query.contains(".breadcrumb-up .icon { display: none; }"),
        "{query}"
    );
    assert!(
        !query.contains(".breadcrumb-up {"),
        "only the picture goes, never the word: {query}"
    );
}
