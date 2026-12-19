//! RFC-030 acceptance, "text contrast meets target tokens", and RFC-080 §11.1.5: **palettes as data**.
//!
//! Contrast needs no renderer: it is arithmetic on the colors `style.css` declares. This reads the style
//! sheet (it lives in `crates/app`, which is not a default member; this crate is, so the guard runs in plain
//! `cargo test`), reads each of its four palettes as a set of tokens, and fails when
//!
//! * a `color:` declaration is anything but `var(--…)`: a text color written as a literal on a background
//!   that is a palette token is right for one palette and wrong for another, which is how the welcome
//!   screen's *Open…* button came to be 3.71:1; or
//! * a declared text/background pair falls below its palette's tier: **4.5:1** for Dark and Light
//!   (WCAG 1.4.3), **7:1** for the two high-contrast palettes (1.4.6), hover states included
//!   (`filter: brightness(1.1)` scales the whole element, text and background alike); or
//! * the focus ring, a field's edge or an icon falls below **3:1** (1.4.11), in any palette; or
//! * a palette that "the same as my computer" can be differs from the palette of that name; or
//! * the forced-colors block draws a color of its own.
//!
//! Run with `--nocapture` to see the table of every pair.

use std::collections::BTreeMap;
use std::path::PathBuf;

const AA: f64 = 4.5;
/// WCAG 1.4.6, the high-contrast palettes' tier.
const AAA: f64 = 7.0;
/// WCAG 1.4.11: the focus ring, a field's edge and an icon.
const NON_TEXT: f64 = 3.0;

/// A `color:` that is not a plain token, allowed with its reason. A disabled
/// control is exempt from WCAG 1.4.3 ("inactive user interface component").
const LITERAL_COLOR_EXEMPT: &[(&str, &str)] = &[(
    ".toolbar-icon-btn:disabled",
    "disabled control: exempt from WCAG 1.4.3",
)];

/// The stylesheet with its `/* … */` comments removed, so a comment can neither
/// hide a declaration nor be mistaken for one.
fn stylesheet() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/assets/style.css");
    strip_comments(&std::fs::read_to_string(path).expect("style.css is readable"))
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        match rest[start..].find("*/") {
            Some(end) => rest = &rest[start + end + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

// ── colors ─────────────────────────────────────────────────────────────────

type Rgb = [f64; 3];

fn parse_hex(value: &str) -> Rgb {
    let hex = value.trim().trim_start_matches('#');
    assert!(
        hex.len() == 6,
        "only #rrggbb tokens are expected: {value:?}"
    );
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap() as f64;
    [byte(0), byte(2), byte(4)]
}

fn luminance(rgb: Rgb) -> f64 {
    let lin = |c: f64| {
        let c = c / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2])
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// `filter: brightness(1.1)`: every channel × 1.1, clamped — applied to the
/// whole element, so to its text as well as its background.
fn brighten(rgb: Rgb) -> Rgb {
    rgb.map(|c| (c * 1.1).min(255.0))
}

// ── the stylesheet ──────────────────────────────────────────────────────────

/// The declarations of the first block that follows `marker`, as name → value.
fn custom_properties(block: &str) -> BTreeMap<String, String> {
    block
        .split(';')
        .filter_map(|decl| {
            let decl = decl.trim();
            let (name, value) = decl.split_once(':')?;
            let name = name.trim();
            name.starts_with("--")
                .then(|| (name.to_string(), value.trim().to_string()))
        })
        .collect()
}

/// The four palettes, by the name the style sheet knows them by, each as its tokens.
type Palettes = BTreeMap<&'static str, BTreeMap<String, String>>;

/// The block that follows `marker`: from its `{` to the matching `}`.
fn block_after<'a>(css: &'a str, marker: &str) -> &'a str {
    let at = css
        .find(marker)
        .unwrap_or_else(|| panic!("the style sheet has no {marker:?}"))
        + marker.len();
    // A marker that ends at the block's `{` names that block.
    let open = if marker.ends_with('{') {
        at - 1
    } else {
        at + css[at..].find('{').expect("a block")
    };
    let mut depth = 0;
    for (i, c) in css[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &css[open + 1..open + i];
                }
            }
            _ => {}
        }
    }
    panic!("a block that does not end after {marker:?}");
}

/// Each palette, written by name: `[data-colors="…"] { … }` (Dark is also the root's).
fn palettes(css: &str) -> Palettes {
    let mut found = Palettes::new();
    found.insert(
        "dark",
        custom_properties(block_after(css, ":root, [data-colors=\"dark\"]")),
    );
    for name in ["light", "dark-high", "light-high"] {
        found.insert(
            match name {
                "light" => "light",
                "dark-high" => "dark-high",
                _ => "light-high",
            },
            custom_properties(block_after(css, &format!("\n[data-colors=\"{name}\"]"))),
        );
    }
    found
}

/// The same three palettes as "the same as my computer" writes them under a media query.
fn computer_copies(css: &str) -> Palettes {
    let mut found = Palettes::new();
    for (name, media) in [
        ("light", "@media (prefers-color-scheme: light)"),
        ("dark-high", "@media (prefers-contrast: more) {"),
        (
            "light-high",
            "@media (prefers-contrast: more) and (prefers-color-scheme: light)",
        ),
    ] {
        let inside = block_after(css, media);
        found.insert(
            name,
            custom_properties(block_after(inside, "[data-colors=\"computer\"]")),
        );
    }
    found
}

/// Dark and Light are today's looks (4.5:1); the others are the high-contrast palettes (7:1).
fn tier(palette: &str) -> f64 {
    if palette.ends_with("-high") { AAA } else { AA }
}

fn token(theme: &BTreeMap<String, String>, name: &str) -> Rgb {
    let value = theme
        .get(name)
        .unwrap_or_else(|| panic!("token {name} is not declared"));
    parse_hex(value)
}

/// Every `color:` declaration (not `border-color`, `background-color`, …) as
/// `(selector, value)`.
fn color_declarations(css: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let bytes = css.as_bytes();
    let mut from = 0;
    while let Some(i) = css[from..].find("color:") {
        let at = from + i;
        from = at + "color:".len();
        let prev = if at == 0 { b' ' } else { bytes[at - 1] };
        if prev == b'-' || prev.is_ascii_alphabetic() {
            continue;
        }
        let end = css[from..].find([';', '}']).map_or(css.len(), |e| from + e);
        let value = css[from..end].trim().to_string();
        let selector_end = css[..at].rfind('{').unwrap_or(0);
        let selector_start = css[..selector_end].rfind(['}', ';']).map_or(0, |s| s + 1);
        let selector = css[selector_start..selector_end].trim().to_string();
        found.push((selector, value));
    }
    found
}

// ── the tests ───────────────────────────────────────────────────────────────

#[test]
fn every_text_color_is_a_theme_token() {
    let css = stylesheet();
    let decls = color_declarations(&css);
    assert!(
        decls.len() > 50,
        "the scan looks wrong: {} colors",
        decls.len()
    );
    let offenders: Vec<_> = decls
        .iter()
        .filter(|(selector, value)| {
            let plain_token =
                value.starts_with("var(--") && value.ends_with(')') && !value[6..].contains('(');
            !plain_token
                && !LITERAL_COLOR_EXEMPT
                    .iter()
                    .any(|(exempt, _)| selector.contains(exempt))
        })
        .map(|(selector, value)| format!("{selector} {{ color: {value} }}"))
        .collect();
    assert!(
        offenders.is_empty(),
        "text colors must be var(--…) so they follow the theme (RFC-030); use --on-accent \
         / --on-danger on a colored background:\n{}",
        offenders.join("\n")
    );
}

/// What a text sits on: a palette token, or the tint of a selected row over one (`--accent-soft` is
/// translucent: the page's color under it counts).
#[derive(Clone, Copy)]
enum On {
    Token(&'static str),
    /// A translucent tint token over a page token: `Tint(tint, under)`.
    Tint(&'static str, &'static str),
}

impl On {
    fn name(self) -> String {
        match self {
            On::Token(name) => name.to_string(),
            On::Tint(tint, under) => format!("{tint} over {under}"),
        }
    }
}

/// One declared pair: text token on a background, with `brightness(1.1)` applied when it is a hover state.
struct Pair {
    text: &'static str,
    background: On,
    hover: bool,
}

const fn pair(text: &'static str, background: On, hover: bool) -> Pair {
    Pair {
        text,
        background,
        hover,
    }
}

const PAIRS: &[Pair] = &[
    pair("--text", On::Token("--bg"), false),
    pair("--text", On::Token("--panel"), false),
    pair("--muted", On::Token("--bg"), false),
    pair("--muted", On::Token("--panel"), false),
    pair("--accent", On::Token("--bg"), false),
    pair("--accent", On::Token("--panel"), false),
    pair("--danger", On::Token("--bg"), false),
    pair("--danger", On::Token("--panel"), false),
    pair("--on-accent", On::Token("--accent"), false),
    pair("--on-accent", On::Token("--accent"), true),
    pair("--on-danger", On::Token("--danger"), false),
    pair("--on-danger", On::Token("--danger"), true),
    // The selected row, the notice and the hovered row are tinted: what is written on them.
    pair("--text", On::Tint("--accent-soft", "--bg"), false),
    pair("--text", On::Tint("--accent-soft", "--panel"), false),
    pair("--accent", On::Tint("--accent-soft", "--bg"), false),
    pair("--accent", On::Tint("--accent-soft", "--panel"), false),
    // The hover of a danger control and of a danger row (RFC-080 §13 item 3): the danger color on its own tint.
    pair("--danger", On::Tint("--danger-soft", "--bg"), false),
    pair("--danger", On::Tint("--danger-soft", "--panel"), false),
    // The hover of a toolbar button, which writes its word in `--text` (an undeclared token was here).
    pair("--text", On::Token("--panel-2"), false),
];

/// Pairs that are below their palette's tier **today**, each as `(palette, pair, reason)`. **None** (RFC-080 §13
/// items 3 and 4: §8 asks AA in every combination, today's look included). The test holds this list to what is
/// measured, both ways: a pair that is below its tier must be named here with its reason, and one that is fixed
/// must leave it. The high-contrast palettes may never have one.
const BELOW_ITS_TIER: &[(&str, &str, &str)] = &[];

/// The color of what is under `on`, in `theme`.
fn under(theme: &BTreeMap<String, String>, on: On) -> Rgb {
    match on {
        On::Token(name) => token(theme, name),
        On::Tint(tint, base) => {
            let (r, g, b, a) = parse_rgba(&theme[tint]);
            let page = token(theme, base);
            [
                r * a + page[0] * (1.0 - a),
                g * a + page[1] * (1.0 - a),
                b * a + page[2] * (1.0 - a),
            ]
        }
    }
}

fn parse_rgba(value: &str) -> (f64, f64, f64, f64) {
    let inner = value
        .trim()
        .strip_prefix("rgba(")
        .and_then(|v| v.strip_suffix(')'))
        .unwrap_or_else(|| panic!("an rgba() token: {value:?}"));
    let n: Vec<f64> = inner
        .split(',')
        .map(|p| p.trim().parse().unwrap())
        .collect();
    (n[0], n[1], n[2], n[3])
}

fn ratio(theme: &BTreeMap<String, String>, pair: &Pair) -> f64 {
    let (mut text, mut background) = (token(theme, pair.text), under(theme, pair.background));
    if pair.hover {
        text = brighten(text);
        background = brighten(background);
    }
    contrast(text, background)
}

fn name_of(pair: &Pair) -> String {
    format!("{} on {}", pair.text, pair.background.name())
}

/// What is below its tier, as `(palette, pair)`.
fn below(palettes: &Palettes) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (palette, theme) in palettes {
        for pair in PAIRS {
            if ratio(theme, pair) < tier(palette) {
                found.push((
                    palette.to_string(),
                    format!(
                        "{}{}",
                        name_of(pair),
                        if pair.hover { " (hover)" } else { "" }
                    ),
                ));
            }
        }
    }
    found
}

#[test]
fn every_declared_pair_meets_its_palettes_tier() {
    let palettes = palettes(&stylesheet());
    println!(
        "\n{:<40} {:>8} {:>8} {:>9} {:>11}",
        "pair", "dark", "light", "dark-high", "light-high"
    );
    for pair in PAIRS {
        println!(
            "{:<40} {:>8.2} {:>8.2} {:>9.2} {:>11.2}",
            format!(
                "{}{}",
                name_of(pair),
                if pair.hover { " (hover)" } else { "" }
            ),
            ratio(&palettes["dark"], pair),
            ratio(&palettes["light"], pair),
            ratio(&palettes["dark-high"], pair),
            ratio(&palettes["light-high"], pair),
        );
    }
    let mut measured = below(&palettes);
    measured.sort();
    let mut known: Vec<(String, String)> = BELOW_ITS_TIER
        .iter()
        .map(|(p, pair, _)| (p.to_string(), pair.to_string()))
        .collect();
    known.sort();
    assert_eq!(
        measured, known,
        "a pair is below its tier (4.5:1; 7:1 in the high-contrast palettes) and is not in BELOW_ITS_TIER, or is \
         in it and is not below any more"
    );
    assert!(
        BELOW_ITS_TIER.iter().all(|(p, _, _)| !p.ends_with("-high")),
        "the high-contrast palettes have no exception"
    );
    assert!(
        BELOW_ITS_TIER.is_empty(),
        "no pair is below its tier any more (RFC-080 §13 item 4)"
    );
}

#[test]
fn the_focus_ring_a_fields_edge_and_an_icon_are_three_to_one_in_every_palette() {
    let palettes = palettes(&stylesheet());
    let mut failures = Vec::new();
    for (name, theme) in &palettes {
        let mut check = |what: &str, a: &str, b: &str| {
            let r = contrast(token(theme, a), token(theme, b));
            if r < NON_TEXT {
                failures.push(format!("{name}: {what} ({a} on {b}): {r:.2}:1"));
            }
        };
        for page in ["--bg", "--panel"] {
            check("a field's edge", "--edge", page);
            check("the focus ring", "--focus", page);
            check("an icon", "--accent", page);
        }
        // The second line, in the gap, shows the ring on any background.
        check("the line inside the focus ring", "--focus-edge", "--focus");
        if name.ends_with("-high") {
            for page in ["--bg", "--panel"] {
                check("the edge between areas", "--panel-edge", page);
            }
        }
    }
    assert!(
        failures.is_empty(),
        "below 3:1 (WCAG 1.4.11):\n{}",
        failures.join("\n")
    );
}

#[test]
fn each_palette_has_every_token_and_only_those() {
    let palettes = palettes(&stylesheet());
    let want: Vec<&String> = palettes["dark"].keys().collect();
    assert!(want.len() >= 18, "{want:?}");
    for (name, theme) in &palettes {
        assert_eq!(theme.keys().collect::<Vec<_>>(), want, "{name}");
    }
}

/// "The same as my computer" writes each palette it can be a second time, under a media query. Two copies
/// that drift apart would make the choice look different from the palette it says it is.
#[test]
fn a_palette_is_the_same_wherever_it_is_written() {
    let css = stylesheet();
    let named = palettes(&css);
    let copies = computer_copies(&css);
    assert_eq!(copies.len(), 3);
    for (name, copy) in &copies {
        assert_eq!(
            copy, &named[name],
            "{name}: the copy under its media query differs from the palette"
        );
    }
}

/// Under a contrast theme the page draws no colors of its own (RFC-080 §11.1.6): what the forced-colors block
/// says is in system colors, and nothing else.
#[test]
fn the_forced_colors_block_names_only_system_colors() {
    const SYSTEM: &[&str] = &[
        "Canvas",
        "CanvasText",
        "ButtonFace",
        "ButtonText",
        "ButtonBorder",
        "Highlight",
        "HighlightText",
        "LinkText",
        "GrayText",
        "Field",
        "FieldText",
        "Mark",
        "MarkText",
    ];
    let css = stylesheet();
    let block = block_after(&css, "@media (forced-colors: active)");
    assert!(
        block.contains("Highlight") && block.contains("ButtonText"),
        "{block}"
    );
    assert!(
        !block.contains("var(--") && !block.contains('#') && !block.contains("rgb"),
        "{block}"
    );
    for decl in block.split(';') {
        let Some((_, value)) = decl.split_once(':') else {
            continue;
        };
        for word in value.split_whitespace() {
            let word = word.trim_end_matches('}').trim_start_matches('{');
            let is_color_word = word.chars().next().is_some_and(|c| c.is_ascii_uppercase());
            if is_color_word {
                assert!(SYSTEM.contains(&word), "{word:?} is not a system color");
            }
        }
    }
}

/// The tiers themselves: a test that held every palette to 4.5:1 would pass the high-contrast ones too easily.
#[test]
fn the_high_contrast_palettes_are_held_to_seven_to_one_and_the_others_to_four_and_a_half() {
    assert_eq!(tier("dark-high"), 7.0);
    assert_eq!(tier("light-high"), 7.0);
    assert_eq!(tier("dark"), 4.5);
    assert_eq!(tier("light"), 4.5);
    assert_eq!(NON_TEXT, 3.0);
}

#[test]
fn the_contrast_arithmetic_matches_known_values() {
    // The two extremes, and a pair computed independently (the owner's report:
    // #0b1320 on #1a6fcc was 3.71:1 before the fix).
    assert!((contrast([0.0; 3], [255.0; 3]) - 21.0).abs() < 1e-9);
    assert!((contrast([255.0; 3], [255.0; 3]) - 1.0).abs() < 1e-9);
    let old = contrast(parse_hex("#0b1320"), parse_hex("#1a6fcc"));
    assert!((old - 3.71).abs() < 0.01, "{old}");
}

#[test]
fn the_scanner_reads_the_palettes_and_skips_border_colors() {
    let css =
        ".a { border-color: #fff; color: var(--x); }\n.b { background-color: red; color: #fff }";
    let found = color_declarations(css);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0], (".a".to_string(), "var(--x)".to_string()));
    assert_eq!(found[1], (".b".to_string(), "#fff".to_string()));
    let palettes = palettes(&stylesheet());
    assert_eq!(palettes.len(), 4);
    assert_ne!(
        palettes["dark"]["--accent"], palettes["light"]["--accent"],
        "the palettes differ"
    );
    assert_eq!(palettes["dark"]["--on-accent"], "#0b1320");
    assert_eq!(palettes["light"]["--on-accent"], "#ffffff");
    assert_eq!(palettes["dark-high"]["--bg"], "#000000");
    assert_eq!(palettes["light-high"]["--bg"], "#ffffff");
}

/// The tint is the page's color with the accent over it, not the accent alone.
#[test]
fn a_tint_is_the_page_color_with_the_translucent_accent_over_it() {
    let palettes = palettes(&stylesheet());
    let dark = &palettes["dark"];
    let tinted = under(dark, On::Tint("--accent-soft", "--bg"));
    let page = token(dark, "--bg");
    assert_ne!(tinted, page);
    let accent = token(dark, "--accent");
    // Between the page and the accent, channel by channel, and nearer the page (it is 14 % of the accent).
    for c in 0..3 {
        let (lo, hi) = (page[c].min(accent[c]), page[c].max(accent[c]));
        assert!(tinted[c] >= lo && tinted[c] <= hi, "{tinted:?}");
        assert!(
            (tinted[c] - page[c]).abs() < (tinted[c] - accent[c]).abs(),
            "{tinted:?}"
        );
    }
}

/// RFC-080 §5.4a.5: an icon is at least **3:1** against its background (WCAG 1.4.11), **per palette**. An icon has
/// no color of its own: it is drawn in `currentColor`, the color of the word beside it, so it is on exactly the
/// pairs the text is on, and every one of them (the hovered and the tinted included) holds three to one.
#[test]
fn an_icon_is_three_to_one_on_every_pair_its_word_is_on_in_every_palette() {
    let palettes = palettes(&stylesheet());
    let mut failures = Vec::new();
    for (palette, theme) in &palettes {
        for pair in PAIRS {
            let r = ratio(theme, pair);
            if r < NON_TEXT {
                failures.push(format!(
                    "{palette}: an icon in {} ({r:.2}:1)",
                    name_of(pair)
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "an icon is below 3:1 (WCAG 1.4.11):\n{}",
        failures.join("\n")
    );
}

/// The other half: that the icon is the word's color is in the style sheet. The `.icon` rule says
/// `fill: currentColor` and nothing about a color, an opacity or a filter; no rule on a button's icon gives it a
/// color apart from its word's. (`forced-colors` then needs nothing: `currentColor` is a system color there.)
#[test]
fn an_icon_has_no_color_of_its_own() {
    let css = stylesheet();
    let mut seen = 0;
    for (selector, body) in rules(&css) {
        if !selector.split(',').any(|s| {
            let s = s.trim();
            s == ".icon"
                || s.starts_with(".icon ")
                || s.contains(" .icon")
                || s.ends_with(" svg")
                || s == "svg"
        }) {
            continue;
        }
        seen += 1;
        for (property, value) in declarations(&body) {
            assert!(
                !matches!(
                    property.as_str(),
                    "color" | "opacity" | "filter" | "stroke" | "background" | "background-color"
                ),
                "{selector} sets {property}: an icon takes its word's color"
            );
            if property == "fill" {
                assert_eq!(value, "currentColor", "{selector}");
            }
        }
    }
    assert!(seen >= 2, "the style sheet has a rule for .icon");
    assert!(
        css.contains("fill: currentColor"),
        "the .icon rule draws in currentColor"
    );
}

/// Whether `value` writes a color of its own: `rgb()`, `hsl()`, a hex, or a color's name. `transparent`,
/// `currentColor` and a `var(--…)` are not (a `color-mix()` of tokens is made of them).
fn writes_a_color(value: &str) -> bool {
    const NAMED: &[&str] = &[
        "white", "black", "red", "green", "blue", "yellow", "orange", "purple", "gray", "grey",
        "silver", "navy", "teal", "maroon", "olive", "lime", "aqua", "fuchsia", "pink", "brown",
        "gold", "cyan", "magenta", "indigo", "violet", "crimson", "coral", "salmon", "tomato",
    ];
    value.contains("rgb(")
        || value.contains("rgba(")
        || value.contains("hsl(")
        || value.contains("hsla(")
        || value
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '#'))
            .any(|word| {
                let hex = word.strip_prefix('#');
                hex.is_some_and(|h| {
                    matches!(h.len(), 3 | 4 | 6 | 8) && h.chars().all(|c| c.is_ascii_hexdigit())
                }) || NAMED.contains(&word.to_ascii_lowercase().as_str())
            })
}

/// RFC-080 §13 item 3: **no color outside a palette.** A color written in a rule is right for one palette and
/// wrong for another (the danger hover tints were 4.22:1 in Light, and no pair-test saw them). Every color a rule
/// uses is a token, and the tokens are the palettes'. What may be a literal: `transparent` and `currentColor`,
/// and the system colors of the `forced-colors` block.
#[test]
fn no_color_is_written_outside_a_palette() {
    let css = stylesheet();
    let forced = block_after(&css, "@media (forced-colors: active)").to_string();
    let rest = css.replace(&forced, "");
    let mut found = Vec::new();
    for (selector, body) in rules(&rest) {
        let palette = selector.contains("[data-colors=")
            && declarations(&body).iter().all(|(p, _)| p.starts_with("--"));
        if palette {
            continue;
        }
        for (property, value) in declarations(&body) {
            if writes_a_color(&value) {
                found.push(format!("{selector} {{ {property}: {value} }}"));
            }
        }
    }
    assert_eq!(
        found,
        Vec::<String>::new(),
        "a color outside a palette: make it a token in every palette"
    );
}

/// The scan above sees a literal where one is, and none where there is not.
#[test]
fn the_scan_for_literal_colors_sees_them() {
    for literal in [
        "rgba(255,122,122,.08)",
        "rgb(1 2 3)",
        "#fff",
        "#00000080",
        "1px solid red",
        "0 0 4px Black",
        "hsl(0 0% 0%)",
    ] {
        assert!(writes_a_color(literal), "{literal}");
    }
    for token in [
        "var(--danger-soft)",
        "transparent",
        "currentColor",
        "color-mix(in oklab, var(--muted), transparent 45%)",
        "0 8px 32px var(--shadow-deep)",
        "nowrap",
        "1px solid var(--edge)",
        "#main",
    ] {
        assert!(!writes_a_color(token), "{token}");
    }
}

/// RFC-080 §13 item 3: **every `var(--…)` the sheet uses is declared** (`--panel-2` was declared in none, so the
/// rule that used it drew nothing): in every palette when it is a palette's token, or by a rule of its own when it
/// is the sheet's (`--writing-font`, `--line-scale`).
#[test]
fn every_custom_property_the_sheet_uses_is_declared() {
    let css = stylesheet();
    let palettes = palettes(&css);
    // The names declared outside the palettes: any `--name:` in a rule that is not one of them.
    let mut global: Vec<String> = Vec::new();
    for (selector, body) in rules(&css) {
        let palette = selector.contains("[data-colors=")
            && declarations(&body).iter().all(|(p, _)| p.starts_with("--"));
        if palette {
            continue;
        }
        for (property, _) in declarations(&body) {
            if property.starts_with("--") {
                global.push(property);
            }
        }
    }
    let mut used: Vec<String> = Vec::new();
    let mut rest = css.as_str();
    while let Some(at) = rest.find("var(--") {
        rest = &rest[at + 4..];
        let end = rest.find([')', ',']).expect("the end of a var()");
        used.push(rest[..end].trim().to_string());
    }
    assert!(
        used.len() > 100,
        "the scan looks wrong: {} uses",
        used.len()
    );
    used.sort();
    used.dedup();
    let mut missing = Vec::new();
    for name in &used {
        // `--root-size` is the page's head's (`text_size_head`), with the sheet's own default beside it.
        if global.contains(name) || name == "--root-size" {
            continue;
        }
        for (palette, theme) in &palettes {
            if !theme.contains_key(name) {
                missing.push(format!("{name} is not declared in {palette}"));
            }
        }
    }
    assert_eq!(missing, Vec::<String>::new());
}

/// `selector { body }` pairs of the stylesheet; the rules inside an `@media` block are read as rules too.
fn rules(css: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut selector = String::new();
    let mut body: Option<String> = None;
    for c in css.chars() {
        match (c, body.as_mut()) {
            ('{', None) => {
                if selector.trim_start().starts_with('@') {
                    selector.clear();
                } else {
                    body = Some(String::new());
                }
            }
            ('}', Some(_)) => {
                out.push((selector.trim().to_string(), body.take().unwrap()));
                selector.clear();
            }
            ('}', None) => selector.clear(),
            (c, Some(b)) => b.push(c),
            (c, None) => selector.push(c),
        }
    }
    out
}

/// `property: value` pairs of one rule's body.
fn declarations(body: &str) -> Vec<(String, String)> {
    body.split(';')
        .filter_map(|d| d.split_once(':'))
        .map(|(p, v)| (p.trim().to_string(), v.trim().to_string()))
        .collect()
}
