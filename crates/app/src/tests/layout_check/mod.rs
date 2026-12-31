//! RFC-079 §3.3, §7: the layout check. The real `App` is rendered by the server-side renderer, put
//! with `style.css` into headless Chromium, and measured by `measure.js`, which the Windows checks
//! run in the real WebView2 too.
//!
//! * **Assert** (the CI gate): no horizontal overflow, no text cut off with no way to have it, and
//!   WCAG 1.4.12's spacing breaks neither.
//! * **Compare** (for a change of the CSS or of the markup): every box as the base commit made it, with
//!   its markup and its style sheet, and as this one makes it, in one run, never against stored
//!   numbers (§8.3).
//!
//! Both need Chromium and are ignored by `cargo test`; `scripts/check-layout.sh` runs them.

mod browser;
mod by_construction;
mod clicks;
mod user_text;
mod views;

use omriss_ui::i18n::Locale;

use browser::{
    MAP_PANEL, MESSAGE_COVERED, MESSAGE_REGION, MESSAGE_ROOM, Os, PAGE_SCROLL, Run, TOOLBAR_ROWS,
    TOOLBAR_WIDTHS, Work, first_paint_root_size, measure, measure_matrix, measure_reading,
    measure_reading_after, page, page_with, run_script, screenshot, screenshot_after,
    swatch_colors,
};
pub(crate) use views::use_steps;
use views::{View, markup_in, views};

const CSS: &str = include_str!("../../../assets/style.css");
const WINDOWS: [(u32, u32); 2] = [(1280, 900), (640, 480)];
/// WCAG 1.4.12: what a reader may set, and nothing may be lost.
const SPACING: &str = "*{line-height:1.5!important;letter-spacing:0.12em!important;\
word-spacing:0.16em!important}p{margin-bottom:2em!important}";

/// Every view in each language and each of `windows`, as markup **for that window** (RFC-080 §15.8 item 4): a check that measures a page in
/// a window is given the page the application draws in it, narrow where the rule says narrow, and not one page for every window.
fn each_view(
    work: &Work,
    windows: &[(u32, u32)],
    mut seen: impl FnMut(&View, Locale, (u32, u32), &str),
) {
    for locale in Locale::ALL {
        for view in views() {
            for &window in windows {
                let markup = markup_in(&view, *locale, work.path(), 100, window);
                seen(&view, *locale, window, &markup);
            }
        }
    }
}

fn has_class(markup: &str, class: &str) -> bool {
    markup.split("class=\"").skip(1).any(|rest| {
        rest.split('"')
            .next()
            .is_some_and(|classes| classes.split_whitespace().any(|c| c == class))
    })
}

/// RFC-080 §15.8 item 4: **every check measures the markup of the window it measures in.** The page a check is given is the page the
/// application draws in that window: narrow where the rule says narrow (the panel's own view, which is a panel in any window, apart), at
/// every window of every check and every text size. (Without Chromium. A check that rendered one wide page for all its windows would have
/// a Map beside the Writing Area in a window where the product has a strip.)
#[test]
fn every_check_is_given_the_markup_of_the_window_it_measures_in() {
    let work = Work::new();
    let mut windows: Vec<(u32, u32)> = WINDOWS.to_vec();
    windows.extend(MATRIX_WINDOWS);
    windows.extend(TEXT_SIZE_WINDOWS);
    windows.push((4000, 800));
    windows.sort_unstable();
    windows.dedup();
    let (mut narrow_pages, mut wide_pages) = (0, 0);
    each_view(&work, &windows, |view, locale, size, markup| {
        if !has_class(markup, "body")
            || view.name == "map-panel"
            || view.name == "message-with-panel"
            || view.name == "messages-all-with-panel"
        {
            return;
        }
        let says = has_class(markup, "narrow");
        assert_eq!(
            says,
            omriss_ui::is_narrow(f64::from(size.0), 16.0),
            "{} ({}) in {}x{}: the page says {}",
            view.name,
            locale.tag(),
            size.0,
            size.1,
            if says { "narrow" } else { "wide" }
        );
        if says {
            narrow_pages += 1;
        } else {
            wide_pages += 1;
        }
    });
    assert!(
        narrow_pages > 40 && wide_pages > 40,
        "{narrow_pages} narrow, {wide_pages} wide"
    );
}

/// Runs without Chromium: a view that is no longer reached fails `cargo test`.
#[test]
fn every_view_is_reached() {
    let work = Work::new();
    each_view(&work, &WINDOWS, |view, locale, _, markup| {
        assert!(
            has_class(markup, view.marker),
            "{} ({}): no .{} on the page",
            view.name,
            locale.tag(),
            view.marker
        );
    });
}

/// RFC-080 §15.1 item 3: and in a window that is narrow, where the Document Map is a panel that is closed until it is opened: a view that
/// needs the map's rows (the row menu) opens it first, as a person does, and the others are reached as they were. The panel's own view is
/// the panel, open, in every window.
#[test]
fn every_view_is_reached_in_a_narrow_window_too() {
    let work = Work::new();
    for locale in Locale::ALL {
        for view in views() {
            for percent in [100u16, 150] {
                let markup = markup_in(&view, *locale, work.path(), percent, (540, 360));
                assert!(
                    has_class(&markup, view.marker),
                    "{} ({}, {percent} %, 540 wide): no .{} on the page",
                    view.name,
                    locale.tag(),
                    view.marker
                );
                // The welcome screen has no body: no Map, so nothing for the window to be narrow about.
                assert!(
                    !has_class(&markup, "body") || has_class(&markup, "narrow"),
                    "{} ({}, {percent} %): 540 px is narrow, and the body says so",
                    view.name,
                    locale.tag()
                );
            }
        }
    }
}

/// RFC-080 §15.1 item 3: the layout check sets the class by **the rule the page script applies** (`is_narrow`, 44.25 rem): at the edge, one
/// pixel makes the difference, at every text size (the root's size is the percent of 16 px). A check that said narrow where the script says
/// wide (or the other way) would measure a layout nobody has.
#[test]
fn the_layout_check_says_narrow_where_the_rule_says_narrow() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    for percent in [100u16, 125, 150, 175, 200] {
        let rem = f64::from(percent) * 16.0 / 100.0;
        let edge = (44.25 * rem).ceil() as u32;
        for (width, narrow) in [
            (edge - 1, true),
            (edge, false),
            (edge + 100, false),
            (200, true),
        ] {
            assert_eq!(
                omriss_ui::is_narrow(f64::from(width), rem),
                narrow,
                "{width} px at {percent} %: the rule"
            );
            let markup = markup_in(&view, Locale::En, work.path(), percent, (width, 480));
            assert_eq!(
                has_class(&markup, "narrow"),
                narrow,
                "{width} px at {percent} %: the check's page says {}",
                if narrow { "wide" } else { "narrow" }
            );
        }
    }
}

/// RFC-079 §11: **one meaning of "empty"**. A section that is only the blank line before the next heading shows
/// both its hint over the field and the paragraph that says how to begin; a section with text shows neither.
#[test]
fn an_empty_section_to_the_eye_shows_its_hint_and_its_guidance_and_one_with_text_neither() {
    let work = Work::new();
    let mut seen = 0;
    each_view(&work, &WINDOWS[..1], |view, _, _, markup| {
        if view.name == "writing-empty" {
            seen += 1;
            assert!(has_class(markup, "field-hint"), "the hint");
            assert!(
                has_class(markup, "focused-content-empty-hint"),
                "the guidance"
            );
        }
        if view.name == "writing" {
            assert!(!has_class(markup, "field-hint"), "no hint over text");
            assert!(
                !has_class(markup, "focused-content-empty-hint"),
                "no guidance over text"
            );
        }
    });
    assert_eq!(seen, 2, "both languages");
}

/// §7.2: a child's card cuts a long name off, and says all of it in its title. Without Chromium, so
/// that `cargo test` holds it on every platform.
#[test]
fn a_cut_off_card_says_all_of_its_name() {
    let work = Work::new();
    let writing = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let markup = markup_in(&writing, Locale::En, work.path(), 100, WINDOWS[0]);
    assert!(
        markup.contains(
            "title=\"A section inside with a rather long heading that does not fit the map\""
        ),
        "no title on the card"
    );
}

/// The findings of every view, in each language and window, with `css`.
fn findings(css: &str) -> Vec<String> {
    findings_in(css, &WINDOWS)
}

/// The same, in the windows given.
fn findings_in(css: &str, windows: &[(u32, u32)]) -> Vec<String> {
    findings_with(None, css, windows)
}

/// The same at a text size: the views as the window draws them at `percent` ([`markup_in`]), with its style ([`at_text_size`]).
fn findings_at(percent: u16, windows: &[(u32, u32)]) -> Vec<String> {
    findings_with(Some(percent), &at_text_size(percent), windows)
}

fn findings_with(percent: Option<u16>, css: &str, windows: &[(u32, u32)]) -> Vec<String> {
    let work = Work::new();
    let mut found = Vec::new();
    let mut small = std::collections::BTreeSet::new();
    for locale in Locale::ALL {
        let locale = *locale;
        for view in views() {
            for &size in windows {
                // The page as the window draws it in this window: narrow, with the Map a panel, when the rule says so (§15.1 item 3).
                let markup = markup_in(&view, locale, work.path(), percent.unwrap_or(100), size);
                let (view, markup) = (&view, markup.as_str());
                let report = measure(work.path(), &page(markup, locale, css), size);
                assert!(
                    !report.boxes.is_empty(),
                    "{}: nothing was measured",
                    view.name
                );
                small.extend(report.small.iter().cloned());
                // Targets are asserted (RFC-080 §5.4.7, ruled in §11.1.8): at the least the page itself says.
                found.extend(report.small.iter().map(|target| {
                    format!(
                        "{} {} {}x{}: a target under {} px: {target}",
                        view.name,
                        locale.tag(),
                        size.0,
                        size.1,
                        report.least
                    )
                }));
                found.extend(report.findings.into_iter().map(|finding| {
                    format!(
                        "{} {} {}x{}: {finding}",
                        view.name,
                        locale.tag(),
                        size.0,
                        size.1
                    )
                }));
            }
        }
    }
    // What is under the least, kept to see with `--nocapture`.
    println!("targets under the least: {small:#?}");
    found
}

#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_every_view_fits() {
    assert_eq!(findings(CSS), Vec::<String>::new());
}

/// RFC-080 §11.1.1, §12: the windows a text size is judged in. The default window (1080 x 720) at an OS
/// factor of 1, 1.25 and 1.5 is a CSS viewport of 1080 x 720, 864 x 576 and 720 x 480.
const TEXT_SIZE_WINDOWS: [(u32, u32); 3] = [(1080, 720), (864, 576), (720, 480)];

/// Prints, for each text size, how many findings each window has and in which views. Not a test of anything:
/// it is how PR 2 found which sizes pass (`--nocapture`).
#[test]
#[ignore = "needs Chromium: a measurement, run by hand"]
fn report_every_text_size() {
    for percent in [100, 125, 150, 175, 200] {
        let found = findings_at(percent, &TEXT_SIZE_WINDOWS);
        let mut by_window = std::collections::BTreeMap::<String, usize>::new();
        let mut by_view = std::collections::BTreeMap::<String, usize>::new();
        for f in &found {
            let mut words = f.split_whitespace();
            let (view, _, window) = (words.next(), words.next(), words.next());
            *by_window
                .entry(window.unwrap_or("?").to_string())
                .or_default() += 1;
            *by_view.entry(view.unwrap_or("?").to_string()).or_default() += 1;
        }
        println!(
            "TEXTSIZE {percent}%: {} findings; by window {by_window:?}; by view {by_view:?}",
            found.len()
        );
        for f in found.iter().take(12) {
            println!("TEXTSIZE   {percent}% {f}");
        }
    }
}

/// RFC-080 §15.13 (PR 4's list): **every** finding of the whole matrix at **every** size (100-200 %, all four windows, every view, both
/// languages), one line each, as `LIST <percent> <view> <locale> <WxH>: <finding>`. A measurement, not a test of anything (`--nocapture`);
/// it changes nothing and asserts nothing.
#[test]
#[ignore = "needs Chromium: a measurement, run by hand"]
fn list_every_finding_at_every_size() {
    for percent in [100u16, 125, 150, 175, 200] {
        let found = findings_at(percent, &MATRIX_WINDOWS);
        println!("LISTCOUNT {percent}% {}", found.len());
        for f in &found {
            println!("LIST {percent} {f}");
        }
    }
}

/// RFC-080 §7: every view in each palette, both languages, in the default window and the small one. The palettes
/// change colors and edges, never sizes; this holds that they stay so (an edge that took room, a swatch that
/// does not fit), and that the page measures the same whichever one the root names.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_every_palette_fits() {
    let work = Work::new();
    let mut found = Vec::new();
    each_view(
        &work,
        &[(1080, 720), WINDOWS[1]],
        |view, locale, size, markup| {
            for palette in omriss_ui::Palette::ALL {
                let report = measure(
                    work.path(),
                    &page_with(markup, locale, CSS, &[("data-colors", palette.attr())]),
                    size,
                );
                found.extend(report.findings.into_iter().map(|finding| {
                    format!(
                        "{} {} {} {}x{}: {finding}",
                        view.name,
                        locale.tag(),
                        palette.attr(),
                        size.0,
                        size.1
                    )
                }));
            }
        },
    );
    assert_eq!(found, Vec::<String>::new());
}

/// The `--bg` and `--text` of the palette `name`, as the browser writes a color (`rgb(r, g, b)`).
fn palette_colors(name: &str) -> (String, String) {
    let marker = match name {
        // Dark is the root's; whichever other names share its block.
        "dark" => ":root, [data-colors=\"dark\"]".to_string(),
        other => format!("\n[data-colors=\"{other}\"] {{"),
    };
    let from = CSS
        .find(&marker)
        .unwrap_or_else(|| panic!("no {name} palette"))
        + marker.len();
    // Dark's marker is the start of a selector list: its block begins at the next `{`.
    let from = if marker.ends_with('{') {
        from
    } else {
        from + CSS[from..].find('{').expect("its block") + 1
    };
    let block = &CSS[from..];
    let block = &block[..block.find('}').expect("its end")];
    let rgb = |token: &str| {
        let at = block.find(&format!("{token}: #")).expect("a token") + token.len() + 3;
        let hex = &block[at..at + 6];
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex");
        format!("rgb({}, {}, {})", byte(0), byte(2), byte(4))
    };
    (rgb("--bg"), rgb("--text"))
}

/// RFC-080 §13 item 1: each choice in the Colors list is drawn in the palette it names, whatever the root names
/// and whatever the computer asks for. "The same as my computer" is the palette the computer asks for: Light under
/// a light computer, Dark otherwise (a root that said Light must not give it its own colors).
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_every_swatch_is_drawn_in_the_palette_it_names_under_both_computers() {
    let work = Work::new();
    let names: Vec<&str> = omriss_ui::Colors::ALL.iter().map(|c| c.attr()).collect();
    assert!(names.contains(&"computer"), "{names:?}");
    let mut wrong = Vec::new();
    for os in [Os::Dark, Os::Light] {
        for root in [
            None,
            Some("dark"),
            Some("light"),
            Some("dark-high"),
            Some("light-high"),
        ] {
            let drawn = swatch_colors(work.path(), CSS, root, os, &names);
            for (name, got) in names.iter().zip(drawn) {
                let expected = match *name {
                    "computer" => palette_colors(if os == Os::Light { "light" } else { "dark" }),
                    other => palette_colors(other),
                };
                if got != expected {
                    wrong.push(format!(
                        "{name} under a root of {root:?} and a {os:?} computer: {got:?}, not {expected:?}"
                    ));
                }
            }
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// RFC-080 §13 item 5: the page's first frame is at the text size kept. The head (`text_size_head`) is before the
/// style sheet, as in the application; nothing runs to correct it; the root's computed size is the kept percent of
/// the browser's 16 px, at each size offered.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_the_first_paint_is_at_the_text_size_kept() {
    let work = Work::new();
    let mut wrong = Vec::new();
    for size in omriss_ui::TextSize::OFFERED {
        let got = first_paint_root_size(work.path(), &omriss_components::text_size_head(size), CSS);
        let want = 16.0 * f64::from(size.percent()) / 100.0;
        if (got - want).abs() > 0.01 {
            wrong.push(format!(
                "{}%: the first paint is {got} px, not {want} px",
                size.percent()
            ));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// RFC-080 §13 item 6: **the place is kept when the line spacing changes** (and the font), as it is for the text
/// size (§5.4.9). The real script, on a scrolled Writing Area under the real sheet: how far down its text the area
/// is stays what it was, whichever spacing it is changed to.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_the_place_is_kept_when_the_line_spacing_changes() {
    let work = Work::new();
    let lines: String = (0..400).map(|n| format!("line {n}\n")).collect();
    // A browser may keep the place on its own when the text changes height (Chromium's scroll anchoring); not every
    // one does. Anchoring is off here, so what is checked is the page's script and nothing else.
    let body = format!(
        "<textarea class=\"body-editor\" style=\"height: 20rem; overflow-anchor: none\">{lines}</textarea>"
    );
    let mut wrong = Vec::new();
    for (from, to) in [
        ("normal", "loose"),
        ("loose", "normal"),
        ("normal", "relaxed"),
        ("relaxed", "loose"),
    ] {
        let root = format!(" data-line-spacing=\"{from}\"");
        let found = run_script(
            work.path(),
            CSS,
            &root,
            &body,
            &Run {
                before: "const el = document.querySelector('textarea'); el.scrollTop = el.scrollHeight / 2; \
                 window.was = el.scrollTop / el.scrollHeight; window.height = el.scrollHeight",
                script: omriss_components::WRITING_SCRIPT,
                message: &format!("['mono', '{to}']"),
                read: "{ was: window.was, now: document.querySelector('textarea').scrollTop / document.querySelector('textarea').scrollHeight, \
                   before: window.height, after: document.querySelector('textarea').scrollHeight }",
            },
        );
        let value: serde_json::Value = serde_json::from_str(&found).expect("JSON");
        let (was, now) = (
            value["was"].as_f64().unwrap(),
            value["now"].as_f64().unwrap(),
        );
        // The spacing did change the height of the text: a page whose script never ran proves nothing.
        let (before, after) = (
            value["before"].as_f64().unwrap(),
            value["after"].as_f64().unwrap(),
        );
        if (before - after).abs() < 1.0 {
            wrong.push(format!(
                "{from} -> {to}: the text is {before} px tall and still is"
            ));
        }
        // The same place in the text, to a line (1/400 of it), and not still at the same pixels.
        if (was - now).abs() > 0.005 {
            wrong.push(format!(
                "{from} -> {to}: the place was {was:.3} of the text and is {now:.3}"
            ));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// RFC-080 §13 item 7: **the caret returns where it was** when the Preview or the plain file text is left, and the
/// Writing Area's field is created again. The real page script, in a real browser: a draft field whose selection
/// the user moved is taken away and created again with the same text (it has the selection), with another text
/// (it is at the end, as before), and a field that is not a draft field is not remembered.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_the_caret_returns_where_it_was() {
    let work = Work::new();
    let steps = |first: &str, again: &str, class: &str, draft: bool| {
        let mark = if draft { "data-draft-field=\"1\"" } else { "" };
        format!(
            "{created}; \
             const settle = () => new Promise((r) => setTimeout(r, 20)); \
             const make = (text, cls) => {{ const t = document.createElement('textarea'); \
               t.className = cls; t.value = text; t.setAttribute('data-created-with-text', 'true'); \
               if ({draft}) t.setAttribute('data-draft-field', '1'); document.getElementById('main').appendChild(t); return t; }}; \
             const a = make({first:?}, {class:?}); await settle(); \
             a.focus(); a.setSelectionRange(6, 11, 'forward'); \
             a.remove(); await settle(); \
             const b = make({again:?}, {class:?}); await settle(); \
             window.__found = [b.selectionStart, b.selectionEnd, {mark:?}];",
            created = omriss_components::CREATED_SCRIPT,
            draft = draft,
        )
    };
    let mut wrong = Vec::new();
    for (name, first, again, class, draft, want) in [
        (
            "the same text comes back with its selection",
            "hello brave world",
            "hello brave world",
            "body-editor",
            true,
            [6, 11],
        ),
        (
            "another text is at the end",
            "hello brave world",
            "hello brave world!",
            "body-editor",
            true,
            [18, 18],
        ),
        (
            "the plain file text's field too",
            "hello brave world",
            "hello brave world",
            "raw-editor",
            true,
            [6, 11],
        ),
        (
            "a field that is not a draft is not remembered",
            "hello brave world",
            "hello brave world",
            "search-input",
            false,
            [17, 17],
        ),
    ] {
        let found = run_script(
            work.path(),
            CSS,
            "",
            "",
            &Run {
                before: "",
                script: &steps(first, again, class, draft),
                message: "null",
                read: "window.__found.slice(0, 2)",
            },
        );
        let got: Vec<u64> = serde_json::from_str(&found).expect("two numbers");
        if got != want.map(|n: u64| n).to_vec() {
            wrong.push(format!("{name}: {got:?}, not {want:?}"));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// RFC-080 §5.1, §5.5 (PR 4): the writing in each font at each line spacing, in both languages, where the
/// writing is (the Writing Area, the plain file text, a structured file's raw field) and in Settings, which shows
/// the choices in their own fonts and at their own spacing. A font or a spacing that made a page overflow would
/// be a choice that makes the application unusable (RFC-080 §4).
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_every_writing_choice_fits() {
    let work = Work::new();
    let mut found = Vec::new();
    let mut looked_at = 0;
    each_view(
        &work,
        &[(1080, 720), WINDOWS[1]],
        |view, locale, size, markup| {
            let writing = ["writing", "file-text", "json", "toml", "raw", "settings"];
            if !writing.iter().any(|w| view.name.starts_with(w)) {
                return;
            }
            for font in omriss_ui::WritingFont::ALL {
                for spacing in omriss_ui::LineSpacing::ALL {
                    looked_at += 1;
                    let report = measure(
                        work.path(),
                        &page_with(
                            markup,
                            locale,
                            CSS,
                            &[
                                ("data-writing-font", font.attr()),
                                ("data-line-spacing", spacing.attr()),
                            ],
                        ),
                        size,
                    );
                    found.extend(report.findings.into_iter().map(|finding| {
                        format!(
                            "{} {} {} {} {}x{}: {finding}",
                            view.name,
                            locale.tag(),
                            font.attr(),
                            spacing.attr(),
                            size.0,
                            size.1
                        )
                    }));
                }
            }
        },
    );
    assert!(looked_at > 100, "only {looked_at} pages were looked at");
    assert_eq!(found, Vec::<String>::new());
}

/// The style a text size adds: the root's size, as the page's head and the shell set it. The toolbar's gate is not in it: the toolbar
/// draws `data-text-size` itself (RFC-080 §15.3), so the markup is the one the size makes ([`markup_in`]).
fn at_text_size(percent: u16) -> String {
    format!("{CSS}\nhtml{{font-size:{percent}%}}")
}

/// RFC-080 §15.14: **a text size is offered only if the layout check passes at it in the whole matrix**: every view, both languages, all four
/// windows (1080x720 down to 540x360), 0 findings. This is that rule, for every size the dialog offers; it is the one bar for 100 % as for
/// 200 %. A size added to `TextSize::OFFERED` without fitting fails here; and no size is held back (there is no list of sizes that do not fit).
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_every_offered_text_size_fits_in_the_whole_matrix() {
    for size in omriss_ui::TextSize::OFFERED {
        assert_eq!(
            findings_at(size.percent(), &MATRIX_WINDOWS),
            Vec::<String>::new(),
            "at {}%",
            size.percent()
        );
    }
}

/// RFC-080 §15.1 item 3: **the Map is a panel in a narrow window, and it never squeezes the Writing Area.** In every cell of the matrix
/// (both languages, every text size, every window) that is narrow by the rule (`is_narrow`, the page script's own): the Writing Area is
/// where it is with the map closed (same start edge, same width); the panel is over its start edge, between the toolbar and the status bar,
/// as wide as the smaller of 16.25 rem and 85 % of the window, and nothing scrolls sideways. In a cell that is not narrow the map is a column
/// beside the Writing Area, as it was, and the body does not say narrow.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_the_map_panel_overlays_the_writing_area_and_never_squeezes_it() {
    let work = Work::new();
    let pick = |name: &str| {
        views()
            .into_iter()
            .find(|v| v.name == name)
            .expect("a view")
    };
    let (closed, open) = (pick("map-hidden"), pick("map-panel"));
    let mut wrong = Vec::new();
    let (mut narrow_cells, mut wide_cells) = (0, 0);
    for locale in Locale::ALL {
        for percent in [100u16, 125, 150, 175, 200] {
            let css = at_text_size(percent);
            for size in MATRIX_WINDOWS {
                let narrow =
                    omriss_ui::is_narrow(f64::from(size.0), f64::from(percent) * 16.0 / 100.0);
                let cell = format!("{} {percent}% {}x{}", locale.tag(), size.0, size.1);
                let read = |view: &View| {
                    let markup = markup_in(view, *locale, work.path(), percent, size);
                    measure_reading(work.path(), &markup, *locale, &css, size, MAP_PANEL).1
                };
                let (shut, shown) = (read(&closed), read(&open));
                let has = |r: &serde_json::Value, class: &str| {
                    r["body"]
                        .as_str()
                        .is_some_and(|c| c.split_whitespace().any(|c| c == class))
                };
                if !narrow {
                    wide_cells += 1;
                    if has(&shut, "narrow") {
                        wrong.push(format!("{cell}: the body says narrow in a wide window"));
                    }
                    continue;
                }
                narrow_cells += 1;
                if !has(&shut, "narrow") || !has(&shown, "narrow") {
                    wrong.push(format!("{cell}: the body does not say narrow"));
                }
                // The Writing Area is where it is with the panel closed, to the pixel.
                for edge in ["left", "right", "top", "bottom", "width"] {
                    let (a, b) = (
                        shut["main"][edge].as_f64().unwrap(),
                        shown["main"][edge].as_f64().unwrap(),
                    );
                    if (a - b).abs() > 0.5 {
                        wrong.push(format!(
                            "{cell}: the Writing Area's {edge} is {a} with the panel closed and {b} open"
                        ));
                    }
                }
                let aside = &shown["aside"];
                if aside.is_null() {
                    wrong.push(format!("{cell}: no panel in the view that opens it"));
                    continue;
                }
                if !shut["aside"].is_null() {
                    wrong.push(format!("{cell}: a panel while it is closed"));
                }
                let rem = shown["rem"].as_f64().unwrap();
                let body_width = shown["bodyBox"]["width"].as_f64().unwrap();
                let want = (16.25 * rem).min(0.85 * body_width);
                let got = aside["width"].as_f64().unwrap();
                if (got - want).abs() > 1.0 {
                    wrong.push(format!("{cell}: the panel is {got} wide, not {want}"));
                }
                let (left, right) = (
                    aside["left"].as_f64().unwrap(),
                    aside["right"].as_f64().unwrap(),
                );
                let (body_left, body_right) = (
                    shown["bodyBox"]["left"].as_f64().unwrap(),
                    shown["bodyBox"]["right"].as_f64().unwrap(),
                );
                // The start edge (left in both languages here: both are left-to-right).
                if (left - body_left).abs() > 1.0 || right > body_right + 1.0 {
                    wrong.push(format!(
                        "{cell}: the panel is at {left}..{right}, not at the body's start {body_left}..{body_right}"
                    ));
                }
                // Between the toolbar and the status bar.
                let (top, bottom) = (
                    aside["top"].as_f64().unwrap(),
                    aside["bottom"].as_f64().unwrap(),
                );
                if top < shown["toolbarBottom"].as_f64().unwrap() - 1.0
                    || bottom > shown["statusTop"].as_f64().unwrap() + 1.0
                {
                    wrong.push(format!(
                        "{cell}: the panel is at {top}..{bottom}, not between the toolbar ({}) and the status bar ({})",
                        shown["toolbarBottom"], shown["statusTop"]
                    ));
                }
                // Nothing scrolls sideways at any size, closed or open (every size is offered since RFC-080 §15.14), and **the panel adds none**.
                let (closed_across, open_across) = (
                    shut["across"].as_f64().unwrap(),
                    shown["across"].as_f64().unwrap(),
                );
                if open_across > closed_across + 1.0 {
                    wrong.push(format!(
                        "{cell}: the panel makes the page scroll sideways: {closed_across} closed, {open_across} open"
                    ));
                }
                if open_across.max(closed_across) > 1.0 {
                    wrong.push(format!(
                        "{cell}: the page scrolls sideways by {closed_across} closed and {open_across} open"
                    ));
                }
            }
        }
    }
    println!("MAP_PANEL cells: {narrow_cells} narrow, {wide_cells} wide");
    assert!(
        narrow_cells > 20 && wide_cells > 5,
        "both kinds of cell are read"
    );
    assert_eq!(wrong, Vec::<String>::new());
}

/// RFC-080 §15.1 item 4, §15.9: **messages that wait stand beside the work.** In every cell of the matrix (both languages, every text
/// size, every window): the region is in the Writing Area's column, under the breadcrumb where the page has one, at the start of the
/// column; it is a third of the column at most, and when what it holds is taller it scrolls within itself (`overflow-y`), so that it can
/// never take the page; its rows stand in the page in the order they are drawn, newest first (a failed save, the structure notice, the
/// settings notices); each row is whole in the column's width, and nothing makes the page scroll sideways. A failed save's Save As and
/// Dismiss are in the region, not in the status bar.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_the_messages_that_wait_stand_in_one_region_beside_the_work() {
    let work = Work::new();
    let pick = |name: &str| {
        views()
            .into_iter()
            .find(|v| v.name == name)
            .expect("a view")
    };
    let (one, all, with_panel) = (
        pick("message-failed-save"),
        pick("messages-all"),
        pick("message-with-panel"),
    );
    let mut wrong = Vec::new();
    let (mut cells, mut scrolled_cells, mut scrolling_cells) = (0, 0, 0);
    for locale in Locale::ALL {
        for percent in [100u16, 125, 150] {
            let css = at_text_size(percent);
            for size in MATRIX_WINDOWS {
                let cell_of = |name: &str| {
                    format!("{name} {} {percent}% {}x{}", locale.tag(), size.0, size.1)
                };
                for view in [&one, &all, &with_panel] {
                    let cell = cell_of(view.name);
                    let markup = markup_in(view, *locale, work.path(), percent, size);
                    let read =
                        measure_reading(work.path(), &markup, *locale, &css, size, MESSAGE_REGION)
                            .1;
                    cells += 1;
                    let f = |v: &serde_json::Value| v.as_f64().unwrap();
                    let (region, column) = (&read["region"], &read["column"]);
                    if region.is_null() || column.is_null() {
                        wrong.push(format!("{cell}: no region, or no column"));
                        continue;
                    }
                    // In the column, at its start, under the breadcrumb.
                    if f(&region["left"]) < f(&column["left"]) - 0.5
                        || f(&region["right"]) > f(&column["right"]) + 0.5
                    {
                        wrong.push(format!(
                            "{cell}: the region {}..{} is not inside the column {}..{}",
                            region["left"], region["right"], column["left"], column["right"]
                        ));
                    }
                    if f(&region["top"]) < f(&column["top"]) - 0.5 {
                        wrong.push(format!("{cell}: the region starts above the column"));
                    }
                    if !read["crumbBottom"].is_null()
                        && f(&region["top"]) < f(&read["crumbBottom"]) - 0.5
                    {
                        wrong.push(format!(
                            "{cell}: the region ({}) is above the breadcrumb's end ({})",
                            region["top"], read["crumbBottom"]
                        ));
                    }
                    // A third of the column at most; taller, it scrolls within itself.
                    if f(&region["height"]) > f(&column["height"]) / 3.0 + 1.0 {
                        wrong.push(format!(
                            "{cell}: the region is {} tall in a column {} tall: more than a third",
                            region["height"], column["height"]
                        ));
                    }
                    let taller = read["scrollHeight"].as_f64().unwrap()
                        > read["clientHeight"].as_f64().unwrap() + 1.0;
                    if taller {
                        scrolled_cells += 1;
                        if !matches!(read["overflowY"].as_str(), Some("auto" | "scroll")) {
                            wrong.push(format!(
                                "{cell}: the region is taller than itself and does not scroll within itself"
                            ));
                        }
                    }
                    // Rows: whole in the region's width, in the order they are drawn, with their words and buttons.
                    let rows = read["rows"].as_array().unwrap();
                    let shown: Vec<&serde_json::Value> =
                        rows.iter().filter(|r| r["empty"] != true).collect();
                    for r in &shown {
                        let b = &r["box"];
                        if f(&b["left"]) < f(&region["left"]) - 0.5
                            || f(&b["right"]) > f(&region["right"]) + 0.5
                        {
                            wrong.push(format!("{cell}: a row is wider than the region: {b}"));
                        }
                    }
                    let tops: Vec<f64> = shown.iter().map(|r| f(&r["box"]["top"])).collect();
                    if tops.windows(2).any(|w| w[0] > w[1]) {
                        wrong.push(format!(
                            "{cell}: the rows are not in the order they are drawn: {tops:?}"
                        ));
                    }
                    if view.name != "messages-all" && shown.len() != 1 {
                        wrong.push(format!("{cell}: {} rows, not 1", shown.len()));
                    }
                    if view.name == "messages-all" {
                        // A failed save, the structure notice, and the two settings notices, newest first.
                        let kinds: Vec<String> = shown
                            .iter()
                            .map(|r| r["cls"].as_str().unwrap_or("").to_string())
                            .collect();
                        let want = [
                            "message message-error",
                            "structure-notice",
                            "settings-notice",
                            "settings-notice",
                        ];
                        if kinds != want {
                            wrong.push(format!("{cell}: the rows are {kinds:?}, not {want:?}"));
                        }
                    }
                    if view.name == "message-failed-save" {
                        let labels: Vec<&str> = shown[0]["buttons"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|b| b["text"].as_str().unwrap())
                            .collect();
                        let want = [
                            omriss_ui::i18n::t(*locale, "menu.file.save_as"),
                            omriss_ui::i18n::t(*locale, "status.dismiss"),
                        ];
                        if labels != want {
                            wrong.push(format!("{cell}: the failed save's buttons are {labels:?}"));
                        }
                    }
                    if percent <= 150 && f(&read["across"]) > 1.0 {
                        wrong.push(format!(
                            "{cell}: the page scrolls sideways by {}",
                            read["across"]
                        ));
                    }
                    // The column scrolled to its end (a short window scrolls it to the field that has the keyboard): the region is still in
                    // view, so that a message that waits is never scrolled out of sight.
                    let scrolled = measure_reading_after(
                        work.path(),
                        &markup,
                        *locale,
                        &css,
                        size,
                        "(function(){var m=document.querySelector('main');if(m){m.scrollTop=m.scrollHeight;}})();",
                        MESSAGE_REGION,
                    )
                    .1;
                    if f(&scrolled["columnScrolls"]) > 1.0 {
                        scrolling_cells += 1;
                        let (top, bottom) = (
                            f(&scrolled["region"]["top"]),
                            f(&scrolled["region"]["bottom"]),
                        );
                        let (column_top, column_bottom) = (
                            f(&scrolled["column"]["top"]),
                            f(&scrolled["column"]["bottom"]),
                        );
                        if f(&scrolled["columnScrolled"]) < 1.0 {
                            wrong.push(format!("{cell}: the column did not scroll"));
                        } else if top < column_top - 0.5 || bottom > column_bottom + 0.5 {
                            wrong.push(format!(
                                "{cell}: the column is scrolled to its end and the region {top}..{bottom} is not in view in the column {column_top}..{column_bottom}"
                            ));
                        }
                    }
                }
            }
        }
    }
    println!(
        "MESSAGE_REGION cells: {cells}, {scrolled_cells} that scroll within themselves, {scrolling_cells} whose column scrolls"
    );
    assert!(cells > 60, "the cells are read");
    assert!(
        scrolled_cells > 0,
        "a region tall enough to scroll within itself is read"
    );
    assert!(
        scrolling_cells > 5,
        "a column that scrolls, with the region in view in it, is read"
    );
    assert_eq!(wrong, Vec::<String>::new());
}

/// RFC-080 §15.10 (PR 3b): **a message that waits is never covered by the Map panel**, and the panel's own Close is never covered either.
/// In every cell of the matrix (both languages, every text size, every window), with the Map a panel and a failed save standing, and with
/// every kind of message standing (the region at its tallest, scrolling within itself): the topmost thing at the start and at the middle of
/// every row and every button the region shows is that row or button; the same for the panel's Close; and the panel starts where the region
/// ends. The page's own script (`message_room.js`, the one the application runs) says where that is.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_message_that_waits_is_never_covered_by_the_panel() {
    let work = Work::new();
    let pick = |name: &str| {
        views()
            .into_iter()
            .find(|v| v.name == name)
            .expect("a view")
    };
    let (one, all) = (pick("message-with-panel"), pick("messages-all-with-panel"));
    let mut wrong = Vec::new();
    let (mut cells, mut tall_cells, mut hits_read) = (0, 0, 0);
    for locale in Locale::ALL {
        for percent in [100u16, 125, 150] {
            let css = at_text_size(percent);
            for size in MATRIX_WINDOWS {
                for view in [&one, &all] {
                    let cell = format!(
                        "{} {} {percent}% {}x{}",
                        view.name,
                        locale.tag(),
                        size.0,
                        size.1
                    );
                    let markup = markup_in(view, *locale, work.path(), percent, size);
                    let read = measure_reading_after(
                        work.path(),
                        &markup,
                        *locale,
                        &css,
                        size,
                        MESSAGE_ROOM,
                        MESSAGE_COVERED,
                    )
                    .1;
                    cells += 1;
                    let f = |v: &serde_json::Value| v.as_f64().unwrap();
                    let (region, aside) = (&read["region"], &read["aside"]);
                    if region.is_null() || aside.is_null() {
                        wrong.push(format!("{cell}: no region, or no panel"));
                        continue;
                    }
                    // The panel starts where the region ends (a pixel of rounding), so that the two do not overlap at all.
                    if f(&aside["top"]) < f(&region["bottom"]) - 1.0 {
                        wrong.push(format!(
                            "{cell}: the panel starts at {} and the region ends at {}: they overlap",
                            aside["top"], region["bottom"]
                        ));
                    }
                    if f(&region["bottom"]) > f(&aside["top"]) + 1.0 {
                        wrong.push(format!(
                            "{cell}: the region ends at {}, below where the panel starts ({}): a gap of the panel's top is not the region's",
                            region["bottom"], aside["top"]
                        ));
                    }
                    let rows = read["rows"].as_u64().unwrap();
                    if (view.name == "message-with-panel" && rows != 1)
                        || (view.name == "messages-all-with-panel" && rows != 4)
                    {
                        wrong.push(format!("{cell}: {rows} rows"));
                    }
                    for hit in read["hits"].as_array().unwrap() {
                        if hit["shown"] == false {
                            continue;
                        }
                        hits_read += 1;
                        if hit["mine"] != true {
                            wrong.push(format!(
                                "{cell}: {} is covered at ({}, {}) by {}",
                                hit["what"], hit["x"], hit["y"], hit["over"]
                            ));
                        }
                    }
                    if !read["hits"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|h| h["what"] == "close" && h["mine"] == true)
                    {
                        wrong.push(format!(
                            "{cell}: the panel's Close is not read, or is covered"
                        ));
                    }
                    if view.name == "messages-all-with-panel" {
                        tall_cells += 1;
                    }
                }
            }
        }
    }
    println!(
        "MESSAGE_COVERED cells: {cells} ({tall_cells} with every kind), {hits_read} points read"
    );
    assert!(cells > 40, "the cells are read");
    assert!(hits_read > 150, "the points are read");
    assert_eq!(wrong, Vec::<String>::new());
}

/// Pictures of the Map panel with messages standing (RFC-080 §15.10), in both languages, at the narrow windows: the mechanism, shown. A tool,
/// run by hand: `OMRISS_MESSAGE_SHOTS=dir`; it asserts nothing.
#[test]
#[ignore = "a tool, run by hand: OMRISS_MESSAGE_SHOTS=dir"]
fn write_the_pictures_of_the_panel_with_messages() {
    let Ok(dir) = std::env::var("OMRISS_MESSAGE_SHOTS") else {
        return;
    };
    let work = Work::new();
    for locale in Locale::ALL {
        for name in ["message-with-panel", "messages-all-with-panel"] {
            let view = views()
                .into_iter()
                .find(|v| v.name == name)
                .expect("a view");
            for (percent, size) in [
                (100u16, (540u32, 360u32)),
                (100, (864, 576)),
                (150, (864, 576)),
                (150, (540, 360)),
            ] {
                let markup = markup_in(&view, *locale, work.path(), percent, size);
                let to = std::path::Path::new(&dir).join(format!(
                    "{name}-{}-{percent}-{}x{}.png",
                    locale.tag(),
                    size.0,
                    size.1
                ));
                screenshot_after(
                    work.path(),
                    &markup,
                    *locale,
                    &at_text_size(percent),
                    size,
                    MESSAGE_ROOM,
                    &to,
                );
            }
        }
    }
}

/// The rule can fail: with the panel at the top of the Writing Area (the room not told), a message is covered and the rule sees it.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_panel_that_covers_a_message_is_seen() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "message-with-panel")
        .expect("a view");
    let markup = markup_in(&view, Locale::En, work.path(), 100, (864, 576));
    let read = measure_reading_after(
        work.path(),
        &markup,
        Locale::En,
        &at_text_size(100),
        (864, 576),
        "",
        MESSAGE_COVERED,
    )
    .1;
    let covered = read["hits"]
        .as_array()
        .unwrap()
        .iter()
        .any(|h| h["shown"] == true && h["mine"] != true);
    assert!(
        covered,
        "without the room the panel covers the message, and the check sees it: {read}"
    );
}

/// The rule can fail: a region with no bound is seen where it takes more than a third of the column.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_region_that_has_no_bound_is_seen() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "messages-all")
        .expect("a view");
    let markup = markup_in(&view, Locale::En, work.path(), 150, (540, 360));
    let css = format!(
        "{}\n.message-region{{max-height:none!important}}",
        at_text_size(150)
    );
    let read = measure_reading(
        work.path(),
        &markup,
        Locale::En,
        &css,
        (540, 360),
        MESSAGE_REGION,
    )
    .1;
    assert!(
        read["region"]["height"].as_f64().unwrap()
            > read["column"]["height"].as_f64().unwrap() / 3.0 + 1.0,
        "a region without a bound takes more than a third, and the reading shows it: {read}"
    );
}

/// The rule can fail: with the panel a column again (the Writing Area pushed over by it), the check says so.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_panel_that_squeezes_the_writing_area_is_seen() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "map-panel")
        .expect("a view");
    let markup = markup_in(&view, Locale::En, work.path(), 100, (540, 360));
    let css = format!(
        "{}\n.document-map-pane.as-panel{{position:static!important;width:16.25rem!important}}",
        at_text_size(100)
    );
    let squeezed = measure_reading(
        work.path(),
        &markup,
        Locale::En,
        &css,
        (540, 360),
        MAP_PANEL,
    )
    .1;
    let whole = measure_reading(
        work.path(),
        &markup,
        Locale::En,
        &at_text_size(100),
        (540, 360),
        MAP_PANEL,
    )
    .1;
    assert!(
        (squeezed["main"]["width"].as_f64().unwrap() - whole["main"]["width"].as_f64().unwrap())
            .abs()
            > 1.0,
        "a panel in the flow moves the Writing Area, and the reading shows it: {squeezed} {whole}"
    );
}

/// The rule can fail: a size that is too much for a window is seen, in the window that shows it. A dialog's floor of 20 rem, as the style
/// sheet had it before RFC-080 §15.14 (A), is wider than a 540 px window at 175 % and more at 200 %.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_text_size_that_does_not_fit_is_seen_where_it_does_not() {
    for percent in [175u16, 200] {
        let css = format!("{}\n.modal{{min-width:20rem}}", at_text_size(percent));
        let found = findings_with(Some(percent), &css, &[MATRIX_WINDOWS[3]]);
        assert!(
            found
                .iter()
                .any(|f| f.contains(" 540x360: beyond div.modal")),
            "{percent}%: {} findings, no dialog beyond the window",
            found.len()
        );
    }
}

/// RFC-080 §5.4.7, §11.1.8: targets are asserted, and the rule can fail. A button that is made smaller than the
/// least is seen, in every view that has one; and the least itself grows with the text size (32 px at 100 %, 40
/// at 125 %, 48 at 150 %: past the 44 px that WCAG 2.5.5 asks from about 137 %).
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_target_under_the_least_is_seen_and_the_least_grows_with_the_text_size() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("writing");
    let markup = markup_in(&view, Locale::En, work.path(), 100, TEXT_SIZE_WINDOWS[0]);
    let least = |css: &str| {
        measure(
            work.path(),
            &page(&markup, Locale::En, css),
            TEXT_SIZE_WINDOWS[0],
        )
    };
    let least_at = |percent: u16| {
        let markup = markup_in(
            &view,
            Locale::En,
            work.path(),
            percent,
            TEXT_SIZE_WINDOWS[0],
        );
        measure(
            work.path(),
            &page(&markup, Locale::En, &at_text_size(percent)),
            TEXT_SIZE_WINDOWS[0],
        )
    };
    let normal = least(CSS);
    assert!(normal.small.is_empty(), "{:?}", normal.small);
    assert_eq!(normal.least, 32.0);
    let tight = least(&format!(
        "{CSS}\nbutton{{min-height:0;min-width:0;height:20px;padding:0}}"
    ));
    assert!(
        tight.small.iter().any(|s| s.starts_with("button")),
        "a 20 px button is not seen: {:?}",
        tight.small
    );
    for (percent, want) in [(125, 40.0), (150, 48.0)] {
        let at = least_at(percent);
        assert_eq!(at.least, want, "at {percent}%");
        assert!(at.small.is_empty(), "at {percent}%: {:?}", at.small);
    }
}

#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_text_spacing_breaks_nothing() {
    assert_eq!(findings(&format!("{CSS}{SPACING}")), Vec::<String>::new());
}

// ── the check can fail: one fault of each kind ─────────────────────────────

/// The findings of one view in the narrow window, in English.
fn narrow(name: &str, css: &str) -> Vec<String> {
    let work = Work::new();
    let view = views().into_iter().find(|v| v.name == name).expect(name);
    let markup = markup_in(&view, Locale::En, work.path(), 100, WINDOWS[1]);
    measure(work.path(), &page(&markup, Locale::En, css), WINDOWS[1]).findings
}

/// The view is clean as it is, and with `fault` the check reports `kind` at `element`.
fn fails_on(view: &str, fault: &str, kind: &str, element: &str) {
    assert_eq!(narrow(view, CSS), Vec::<String>::new(), "clean first");
    let found = narrow(view, &format!("{CSS}{fault}"));
    assert!(
        found
            .iter()
            .any(|f| f.starts_with(kind) && f.contains(element)),
        "no {kind} at {element}: {found:#?}"
    );
}

#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_fails_on_a_toolbar_too_wide() {
    fails_on(
        "writing",
        ".toolbar{min-width:1500px}",
        "beyond",
        "header.toolbar",
    );
}

#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_fails_on_a_notice_that_cannot_wrap() {
    fails_on(
        "notice",
        ".settings-notice-text{white-space:nowrap}",
        "spills",
        "div.settings-notice",
    );
}

#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_fails_on_a_button_wider_than_its_dialog() {
    fails_on(
        "dialog-unsaved",
        ".modal-actions button{min-width:900px}",
        "spills",
        "div.modal-actions",
    );
}

#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_fails_on_text_cut_off() {
    fails_on(
        "writing",
        ".toolbar button{width:30px;overflow:hidden}",
        "clipped",
        "button",
    );
}

/// A page of one field, 60 px wide, with the markup `field`, measured in the narrow window.
fn one_field(field: &str) -> browser::Report {
    let work = Work::new();
    let markup = format!("<style></style>{field}");
    measure(
        work.path(),
        &page(
            &markup,
            Locale::En,
            "input{width:60px;box-sizing:border-box}",
        ),
        WINDOWS[1],
    )
}

/// RFC-080 §15.14, F: **a field's value may be longer than the field**; it holds the person's text and scrolls it. The check says so
/// (it is excused, with its reason) and does not call it a finding.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_value_longer_than_its_field_is_not_a_finding() {
    let report = one_field(
        "<input type=\"text\" value=\"a value that is a good deal longer than sixty pixels\">",
    );
    assert_eq!(report.findings, Vec::<String>::new());
    assert!(
        report
            .excused
            .iter()
            .any(|e| e.starts_with("clipped input")),
        "excused, and said so: {:?}",
        report.excused
    );
}

/// …and **a placeholder is not a value**: nothing can scroll to it, so a placeholder that is cut off is a finding, as a label or a button is.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_placeholder_cut_off_is_still_a_finding() {
    let report = one_field(
        "<input type=\"text\" placeholder=\"a placeholder that is a good deal longer than sixty pixels\">",
    );
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.starts_with("clipped input")),
        "a cut placeholder is a finding: findings {:?}, excused {:?}",
        report.findings,
        report.excused
    );
}

/// A height that fits the text as it is, and cuts it off once the reader spaces it out.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_fails_on_spacing_that_cuts_text_off() {
    let tight = ".toolbar button{height:20px;min-height:0;padding-top:0;padding-bottom:0;line-height:1;overflow:hidden}";
    assert_eq!(
        narrow("writing", &format!("{CSS}{tight}")),
        Vec::<String>::new()
    );
    let found = narrow("writing", &format!("{CSS}{tight}{SPACING}"));
    assert!(
        found
            .iter()
            .any(|f| f.starts_with("clipped") && f.contains("down")),
        "{found:#?}"
    );
}

/// RFC-083 §15 item 2: the setting is real. With "Wrap long lines" off a long line stays on one line and
/// the field scrolls sideways (the measurement says so, and excuses it); with it on, **nothing scrolls**.
/// Without this the layout check would pass whether the setting did anything or not.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_wrap_wraps_and_no_wrap_scrolls() {
    let work = Work::new();
    for (wrapping, scrolling, marker) in [
        ("writing", "writing-no-wrap", "scrolls textarea.body-editor"),
        ("file-text", "file-text-no-wrap", "scrolls pre.raw-pre"),
        (
            "json-value",
            "json-value-no-wrap",
            "scrolls textarea.structured-value-input",
        ),
    ] {
        for locale in Locale::ALL {
            let measured = |name: &str| {
                let view = views().into_iter().find(|v| v.name == name).expect(name);
                let markup = markup_in(&view, *locale, work.path(), 100, WINDOWS[1]);
                measure(work.path(), &page(&markup, *locale, CSS), WINDOWS[1])
            };
            let on = measured(wrapping);
            let off = measured(scrolling);
            assert!(on.findings.is_empty(), "{wrapping}: {:?}", on.findings);
            assert!(
                on.excused.iter().all(|e| !e.starts_with("scrolls")),
                "{wrapping} ({}): wraps, and so does not scroll: {:?}",
                locale.tag(),
                on.excused
            );
            assert!(off.findings.is_empty(), "{scrolling}: {:?}", off.findings);
            assert!(
                off.excused.iter().any(|e| e.starts_with(marker)),
                "{scrolling} ({}): the line stays on one line and the field scrolls: {:?}",
                locale.tag(),
                off.excused
            );
        }
    }
}

// ── compare ────────────────────────────────────────────────────────────────

/// Where a page is kept by `dump_the_pages`: `<view>.<language>.html`.
fn dumped(
    dir: &std::path::Path,
    view: &View,
    locale: Locale,
    window: Option<(u32, u32)>,
) -> std::path::PathBuf {
    match window {
        Some((width, height)) => dir.join(format!(
            "{}.{}.{width}x{height}.html",
            view.name,
            locale.tag()
        )),
        // How a base before RFC-080 §15.8 dumped: one page for every window.
        None => dir.join(format!("{}.{}.html", view.name, locale.tag())),
    }
}

/// What stands in a dumped page for the run's own temporary folder, which differs from run to run.
const WORK: &str = "{WORK}";

/// Writes the markup of every view in each language to `OMRISS_LAYOUT_DUMP`, for `--compare`: it is run
/// at the base commit, so that the base is measured with the markup *its* code makes (§8.3). Rendering
/// needs no Chromium.
#[test]
#[ignore = "writes files: scripts/check-layout.sh --compare"]
fn dump_the_pages() {
    let dir =
        std::path::PathBuf::from(std::env::var("OMRISS_LAYOUT_DUMP").expect("OMRISS_LAYOUT_DUMP"));
    std::fs::create_dir_all(&dir).expect("the dump folder");
    let work = Work::new();
    let mut written = 0;
    let mut names = std::collections::BTreeSet::new();
    each_view(&work, &WINDOWS, |view, locale, size, markup| {
        let kept = markup.replace(work.path().to_string_lossy().as_ref(), WORK);
        let file = dumped(&dir, view, locale, Some(size));
        std::fs::write(&file, kept).expect("a page");
        names.insert(file);
        written += 1;
    });
    println!("dumped {written} pages to {}", dir.display());
    assert!(written >= 80, "only {written} pages");
    // One file for each view, language and window: a page that took another's name would be lost.
    assert_eq!(names.len(), written, "two pages in one file");
}

/// No tolerance (§7.1): a 16 px root makes every pixel value of the sheet an exact fraction of a rem.
///
/// The base is `OMRISS_LAYOUT_BASE_CSS` with the markup of `OMRISS_LAYOUT_BASE_PAGES` (the base commit's
/// own, from `dump_the_pages`): a change that moves a class or an element is a change of the layout too.
/// With no pages, the base sheet is put on the markup of this commit, which is the sheet alone, and the
/// run says so. A view only one side has is listed, not measured; a different number of boxes is a
/// difference, not a stop.
#[test]
#[ignore = "needs Chromium and a base style sheet: scripts/check-layout.sh --compare"]
fn compare_the_css_with_its_base() {
    let base = std::env::var("OMRISS_LAYOUT_BASE_CSS").expect("OMRISS_LAYOUT_BASE_CSS");
    let base = std::fs::read_to_string(base).expect("the base style sheet");
    let pages_dir = std::env::var("OMRISS_LAYOUT_BASE_PAGES")
        .ok()
        .map(std::path::PathBuf::from);
    if pages_dir.is_none() {
        println!(
            "WARNING: no OMRISS_LAYOUT_BASE_PAGES: the base style sheet is put on THIS commit's markup, so a \
             change of the markup is not seen"
        );
    }
    let work = Work::new();
    let (mut pages, mut boxes) = (0, 0);
    let mut moved = Vec::new();
    let mut only_here = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut base_has_one_page_per_view = std::collections::BTreeSet::new();
    each_view(&work, &WINDOWS, |view, locale, size, markup| {
        let before_markup = match &pages_dir {
            None => markup.to_string(),
            Some(dir) => match std::fs::read_to_string(dumped(dir, view, locale, Some(size))) {
                Ok(kept) => kept.replace(WORK, work.path().to_string_lossy().as_ref()),
                // A base from before RFC-080 §15.8 dumped one page for every window, and it is wide: said, below, for what it is.
                Err(_) => match std::fs::read_to_string(dumped(dir, view, locale, None)) {
                    Ok(kept) => {
                        base_has_one_page_per_view.insert(format!(
                            "{}.{}.html",
                            view.name,
                            locale.tag()
                        ));
                        kept.replace(WORK, work.path().to_string_lossy().as_ref())
                    }
                    Err(_) => {
                        only_here.push(format!("{} {}", view.name, locale.tag()));
                        return;
                    }
                },
            },
        };
        seen.insert(format!(
            "{}.{}.{}x{}.html",
            view.name,
            locale.tag(),
            size.0,
            size.1
        ));
        seen.insert(format!("{}.{}.html", view.name, locale.tag()));
        let before = measure(work.path(), &page(&before_markup, locale, &base), size).boxes;
        let after = measure(work.path(), &page(markup, locale, CSS), size).boxes;
        let at = format!("{} {} {}x{}", view.name, locale.tag(), size.0, size.1);
        pages += 1;
        boxes += before.len().max(after.len());
        if before.len() != after.len() {
            moved.push(format!(
                "{at}: another number of boxes, {} -> {}",
                before.len(),
                after.len()
            ));
            return;
        }
        moved.extend(
            before
                .iter()
                .zip(&after)
                .filter(|(b, a)| b != a)
                .map(|(b, a)| format!("{at}: {b}  ->  {a}")),
        );
    });
    if !base_has_one_page_per_view.is_empty() {
        println!(
            "WARNING: the base dumped one page for every window ({} views and languages): in a window where this commit's page is narrow, the \
             two sides are not the same markup, and what differs there is the Map's panel as much as the style sheet",
            base_has_one_page_per_view.len()
        );
    }
    let only_there: Vec<String> = pages_dir
        .iter()
        .flat_map(|dir| std::fs::read_dir(dir).expect("the pages").flatten())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".html") && !seen.contains(name))
        .filter(|name| {
            let (view, _) = name.split_once('.').unwrap_or((name, ""));
            !only_here.iter().any(|h| h.starts_with(&format!("{view} ")))
        })
        .collect();
    // How many boxes differ on each page: the first 40 differences say little about a change of the toolbar,
    // which moves every box below it.
    let mut tally = std::collections::BTreeMap::new();
    for line in &moved {
        *tally
            .entry(line.split(": ").next().unwrap_or_default())
            .or_insert(0usize) += 1;
    }
    for (page, n) in &tally {
        println!("differs: {page}: {n}");
    }
    println!(
        "compared {boxes} boxes on {pages} pages; {} differ; in this commit only: {only_here:?}; in the base only: {only_there:?}",
        moved.len()
    );
    assert!(
        moved.is_empty() && only_here.is_empty() && only_there.is_empty(),
        "{} of {boxes} boxes differ, the first: {:#?}; in this commit only: {only_here:?}; in the base only: {only_there:?}",
        moved.len(),
        &moved[..moved.len().min(40)]
    );
}

/// RFC-080 §15 point 1, 3 and 5: the matrix of the layout at large sizes. A measurement and not a rule: nothing here
/// fails. Every text size the code knows (100–200 %) in the windows the investigation names, in both languages, in the
/// views that have a map and the one that has its strip. One JSON line per cell (`MATRIX {...}`) to the file named by
/// `OMRISS_MATRIX_OUT`, and a picture of each cell with a finding to the folder named by `OMRISS_MATRIX_SHOTS`.
#[test]
#[ignore = "needs Chromium: a measurement, run by hand"]
fn report_the_matrix_of_the_layout_at_large_sizes() {
    use std::io::Write;
    let out = std::env::var("OMRISS_MATRIX_OUT").ok();
    let shots = std::env::var("OMRISS_MATRIX_SHOTS").ok();
    let mut file = out.map(|path| std::fs::File::create(path).expect("the matrix's file"));
    let work = Work::new();
    // Default window at Windows 100 % and 150 %, at 125 %, and factor 2 (what GNOME's twice-size text gives).
    let windows = [(1080u32, 720u32), (864, 576), (720, 480), (540, 360)];
    let wanted = ["writing", "map-hidden", "overview", "dialog-unsaved"];
    for locale in Locale::ALL {
        for view in views().into_iter().filter(|v| wanted.contains(&v.name)) {
            for percent in [100u16, 125, 150, 175, 200] {
                let css = at_text_size(percent);
                for size in windows {
                    let markup = markup_in(&view, *locale, work.path(), percent, size);
                    let (report, matrix) =
                        measure_matrix(work.path(), &markup, *locale, &css, size);
                    let cell = serde_json::json!({
                        "view": view.name, "lang": locale.tag(), "percent": percent,
                        "window": format!("{}x{}", size.0, size.1),
                        "findings": report.findings, "excused": report.excused.len(),
                        "small": report.small, "least": report.least, "matrix": matrix,
                    });
                    if let Some(file) = file.as_mut() {
                        writeln!(file, "MATRIX {cell}").expect("a line");
                    } else {
                        println!("MATRIX {cell}");
                    }
                    if let (Some(dir), false) = (&shots, report.findings.is_empty()) {
                        let to = std::path::Path::new(dir).join(format!(
                            "{}-{}-{}-{}x{}.png",
                            view.name,
                            locale.tag(),
                            percent,
                            size.0,
                            size.1
                        ));
                        screenshot(work.path(), &markup, *locale, &css, size, &to);
                    }
                }
            }
        }
    }
}

// ── RFC-080 §15.1 item 1, §15.2: above 100 % the toolbar is one row ────────────────────────────────────────────────

/// What every threshold rule waits for: the toolbar names a text size (it draws it itself, §15.3) and it is not 100 % (the owner's
/// ruling, §15.2).
const ABOVE_100: &str = ".toolbar[data-text-size]:not([data-text-size=\"100\"])";

/// The width, in `rem`, at which each button of the order of leaving goes, as the style sheet writes it: `(language tag,
/// number of the button)` to the threshold. Read from the sheet's own lines, one rule each:
/// `@container toolbar (max-width: 71.5rem) { .toolbar[data-text-size]:not([data-text-size="100"]):lang(ja) [data-leaves="3"] { display: none; } }`.
fn toolbar_thresholds(css: &str) -> std::collections::BTreeMap<(String, usize), f64> {
    let mut found = std::collections::BTreeMap::new();
    for line in css.lines() {
        let Some(rest) = line.trim().strip_prefix("@container toolbar (max-width: ") else {
            continue;
        };
        let (rem, rest) = rest.split_once("rem)").expect("a threshold in rem");
        // Every language is named, by the tag it is `lang`'d with: no rule is "the others'" (`:not(:lang(..))` is not read).
        assert!(
            !rest.contains(":not(:lang("),
            "a rule for every language but one: {line}"
        );
        let after = rest
            .split_once("\"]):lang(")
            .unwrap_or_else(|| panic!("a toolbar rule that names no language: {line}"))
            .1;
        let tag = after.split(')').next().expect("a tag").to_string();
        let at = rest.find("[data-leaves=\"").expect("the button") + "[data-leaves=\"".len();
        let number: usize = rest[at..]
            .split('"')
            .next()
            .unwrap()
            .parse()
            .expect("a number");
        let rem: f64 = rem.parse().expect("a number of rem");
        assert!(
            found.insert((tag.clone(), number), rem).is_none(),
            "two thresholds for button {number} in {tag}: {line}"
        );
    }
    found
}

/// Without Chromium: **each language the application has** has one threshold for each button, each lower than the one before it,
/// so that the buttons go in the order they are given and a rule cannot be left out or written twice. A language that is not
/// in [`Locale::ALL`] has no rule, and one that is has exactly ten: a new language fails here until it has thresholds of its
/// own, measured; until then it gets the net (a second row), never a cut button (RFC-080 §15.2).
#[test]
fn every_language_has_one_threshold_for_each_button_and_they_fall_with_the_order() {
    let found = toolbar_thresholds(CSS);
    for locale in Locale::ALL {
        let mut last = f64::INFINITY;
        for number in 1..=omriss_ui::TOOLBAR_LEAVING_ORDER.len() {
            let at = *found
                .get(&(locale.tag().to_string(), number))
                .unwrap_or_else(|| panic!("no threshold for button {number} ({})", locale.tag()));
            assert!(
                at < last,
                "button {number} ({}) goes at {at}rem, not below the one before ({last}rem)",
                locale.tag()
            );
            last = at;
        }
    }
    assert_eq!(
        found.len(),
        Locale::ALL.len() * omriss_ui::TOOLBAR_LEAVING_ORDER.len(),
        "a rule for a language the application does not have, or one too many: {:?}",
        found.keys().collect::<Vec<_>>()
    );
    // Quick Actions never leaves, and nothing else of the toolbar is taken away by a container query.
    let rules: Vec<&str> = CSS
        .lines()
        .filter(|l| l.trim().starts_with("@container toolbar"))
        .collect();
    assert!(
        rules.iter().all(|l| !l.contains("quick-actions")),
        "Quick Actions is hidden by a rule"
    );
}

/// Without Chromium: **every rule waits for the text size to be named, and for it not to be 100 %** (the owner's ruling,
/// RFC-080 §15.2): at 100 % the toolbar is today's, and so it is where the toolbar has no `data-text-size` at all.
#[test]
fn every_rule_that_takes_a_button_away_waits_for_a_text_size_above_100() {
    let rules: Vec<&str> = CSS
        .lines()
        .filter(|l| l.trim().starts_with("@container toolbar"))
        .collect();
    assert_eq!(rules.len(), 20, "the toolbar's rules");
    for rule in rules {
        assert!(
            rule.contains(ABOVE_100),
            "a rule that does not wait: {rule}"
        );
    }
}

/// Without Chromium: the toolbar is a container for the rules and keeps `wrap`: at 100 % it is the toolbar, above it a net. Where
/// a platform's fonts are wider than the thresholds' margin it takes a second row, and Quick Actions' button stays in the window;
/// `nowrap` would cut it off.
#[test]
fn the_toolbar_is_a_container_and_keeps_its_second_row() {
    assert!(
        CSS.contains(".toolbar { flex-wrap: wrap; container: toolbar / inline-size; }"),
        "the toolbar is not a container that may wrap"
    );
    assert!(
        !CSS.contains(".toolbar { flex-wrap: nowrap"),
        "the toolbar is never allowed to wrap"
    );
}

/// What the toolbar needs, in `rem`, for the buttons that stay: `widths[j]` with the first `j` buttons of the order gone,
/// in one row, with the unsaved marker (the view where the document has unsaved changes has it).
fn toolbar_widths(work: &Work, locale: Locale, css: &str) -> Vec<f64> {
    let view = views()
        .into_iter()
        .find(|v| v.name == "dialog-unsaved")
        .expect("the view with the marker");
    let markup = markup_in(&view, locale, work.path(), 100, (4000, 800));
    // A window wide enough that no rule of the sheet takes a button away.
    let (_, read) = measure_reading(
        work.path(),
        &markup,
        locale,
        css,
        (4000, 800),
        TOOLBAR_WIDTHS,
    );
    assert_eq!(read["unsaved"], true, "the marker is in the page");
    read["widths"]
        .as_array()
        .expect("widths")
        .iter()
        .map(|w| w.as_f64().expect("a number"))
        .collect()
}

/// RFC-080 §15.1 item 1: **the thresholds cannot drift.** Each button's threshold is at least what the toolbar needs to hold it
/// and every button after it in the order. A longer word or a new button then fails here; it never wraps silently.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_each_threshold_is_at_least_the_width_of_what_stays() {
    let work = Work::new();
    let found = toolbar_thresholds(CSS);
    let mut wrong = Vec::new();
    for locale in Locale::ALL {
        let widths = toolbar_widths(&work, *locale, CSS);
        for number in 1..=omriss_ui::TOOLBAR_LEAVING_ORDER.len() {
            // Button `number` is shown with the `number - 1` before it gone: that is what it needs to stay.
            let needs = widths[number - 1];
            let at = found[&(locale.tag().to_string(), number)];
            println!(
                "TOOLBAR {} button {number}: needs {needs:.2}rem, goes at {at}rem",
                locale.tag()
            );
            if at < needs {
                wrong.push(format!(
                    "{}: button {number} goes at {at}rem, but the toolbar needs {needs:.2}rem to hold it",
                    locale.tag()
                ));
            }
        }
        // Quick Actions alone (and the marker) is what is left at the end: it has to fit the smallest window there is.
        println!("TOOLBAR {} left alone: {:.2}rem", locale.tag(), widths[10]);
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// RFC-080 §15.1 item 1, §15.2: **above 100 % the toolbar is one row in every cell of the matrix**: every text size above it in
/// each of the windows RFC-080 names, both languages, with and without the unsaved marker. Quick Actions' button is in the window,
/// nothing sideways scrolls, and the buttons that are left are the last ones of the order (they go in the order given).
/// **At 100 % the toolbar is today's**: every one of the ten buttons is in it, Quick Actions' button is inside the window and
/// nothing scrolls sideways; a second row is allowed, and is what the default window has.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_the_toolbar_is_one_row_above_100_and_todays_at_100_in_every_cell() {
    let work = Work::new();
    let script = TOOLBAR_ROWS;
    let mut wrong = Vec::new();
    let mut looked = 0;
    for locale in Locale::ALL {
        for name in ["writing", "dialog-unsaved"] {
            let view = views()
                .into_iter()
                .find(|v| v.name == name)
                .expect("a view");
            for percent in [100u16, 125, 150, 175, 200] {
                let css = at_text_size(percent);
                for size in MATRIX_WINDOWS {
                    let markup = markup_in(&view, *locale, work.path(), percent, size);
                    let read = measure_reading(work.path(), &markup, *locale, &css, size, script).1;
                    looked += 1;
                    let cell = format!("{name} {} {percent}% {}x{}", locale.tag(), size.0, size.1);
                    // The window is the size asked for (the harness asserts the viewport too). No reading is taken again: when one was not
                    // what it should be, the cause was a page scrolled sideways (RFC-080 §15.4), which is now judged out, not retried.
                    if read["vw"] != size.0 {
                        wrong.push(format!(
                            "{cell}: read in a window {} wide, not {}",
                            read["vw"], size.0
                        ));
                        continue;
                    }
                    if percent > 100 && read["rows"] != 1 {
                        wrong.push(format!("{cell}: {} rows", read["rows"]));
                    }
                    wrong.extend(
                        judge_the_toolbar(&read, size.0)
                            .into_iter()
                            .map(|f| format!("{cell}: {f}")),
                    );
                    if read["across"].as_f64().unwrap() > 1.0 {
                        wrong.push(format!(
                            "{cell}: the toolbar scrolls sideways by {}",
                            read["across"]
                        ));
                    }
                    // What is left is the end of the order: m, m+1, ... 10; at 100 % all of it, from 1.
                    let numbers: Vec<u64> = read["numbers"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|n| n.as_u64().unwrap())
                        .collect();
                    // Kept to see with `--nocapture`: the rows, and which buttons each cell has left (the places in the order of leaving).
                    println!(
                        "TOOLBAR_CELL {cell}: {} row(s), left {numbers:?}",
                        read["rows"]
                    );
                    let first = if percent == 100 {
                        1
                    } else {
                        numbers.first().copied().unwrap_or(11)
                    };
                    let tail: Vec<u64> = (first..=10).collect();
                    if numbers != tail {
                        wrong.push(format!(
                            "{cell}: the buttons left are {numbers:?}, not {}",
                            if percent == 100 {
                                "all ten, as today".to_string()
                            } else {
                                "the end of the order".to_string()
                            }
                        ));
                    }
                }
            }
        }
    }
    assert_eq!(looked, 80);
    assert_eq!(wrong, Vec::<String>::new());
}

/// The toolbar judged in its own terms (RFC-080 §15.4): as wide as the window, and Quick Actions' button inside its box. The reading is
/// taken from the toolbar's left edge, so where the page is scrolled to is not in it.
fn judge_the_toolbar(read: &serde_json::Value, window: u32) -> Vec<String> {
    let (left, right, bar) = (
        read["qaLeft"].as_f64().unwrap(),
        read["qaRight"].as_f64().unwrap(),
        read["barWidth"].as_f64().unwrap(),
    );
    let mut wrong = Vec::new();
    if (bar - f64::from(window)).abs() > 0.5 {
        wrong.push(format!(
            "the toolbar is {bar} wide, in a window {window} wide (page: {})",
            read["page"]
        ));
    }
    if read["qaWidth"].as_f64().unwrap() == 0.0 || left < 0.0 || right > bar + 0.5 {
        wrong.push(format!(
            "Quick Actions is at {left}..{right}, in a toolbar {bar} wide (page: {})",
            read["page"]
        ));
    }
    wrong
}

/// Without Chromium: the judgement can fail, and a page scrolled somewhere is not what it judges.
#[test]
fn the_toolbars_judgement_fails_a_button_outside_its_box_and_a_narrow_toolbar() {
    let read = |left: f64, right: f64, width: f64, bar: f64| serde_json::json!({ "qaLeft": left, "qaRight": right, "qaWidth": width, "barWidth": bar, "page": { "scrollX": 319 } });
    assert_eq!(
        judge_the_toolbar(&read(329.0, 540.0, 211.0, 540.0), 540),
        Vec::<String>::new()
    );
    assert_eq!(
        judge_the_toolbar(&read(-10.5, 201.0, 211.5, 540.0), 540).len(),
        1,
        "left of the box"
    );
    assert_eq!(
        judge_the_toolbar(&read(329.0, 541.0, 212.0, 540.0), 540).len(),
        1,
        "right of the box"
    );
    assert_eq!(
        judge_the_toolbar(&read(0.0, 0.0, 0.0, 540.0), 540).len(),
        1,
        "no box at all"
    );
    assert_eq!(
        judge_the_toolbar(&read(100.0, 400.0, 300.0, 400.0), 540).len(),
        1,
        "a toolbar narrower than the window"
    );
    assert_eq!(
        judge_the_toolbar(&read(300.0, 640.0, 340.0, 640.0), 540).len(),
        1,
        "a toolbar wider than the window"
    );
}

/// A wide thing in the page, and the page scrolled sideways by it: what a page with a long line and a field that has the focus does by itself
/// while it loads (RFC-080 §15.4: the red cell on `main` was `html` scrolled by 319 px at 200 %).
const SCROLLED_PAGE: &str = "const wide = document.createElement('div'); wide.style.cssText = 'width:3000px;height:1px'; \
     document.body.appendChild(wide); window.scrollTo(1500, 0);";

/// RFC-080 §15.4: **every reading starts from a page scrolled to its start.** A page that has scrolled itself sideways before the reading
/// (here by 1500 px) is read at scroll 0, so no reading depends on what the page did while it loaded.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_page_that_scrolled_itself_is_read_from_its_start() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let markup = markup_in(&view, Locale::En, work.path(), 150, (864, 576));
    let (_, read) = measure_reading_after(
        work.path(),
        &markup,
        Locale::En,
        &at_text_size(150),
        (864, 576),
        SCROLLED_PAGE,
        TOOLBAR_ROWS,
    );
    assert_eq!(
        read["page"]["scrollX"], 0,
        "the page is read from its start: {}",
        read["page"]
    );
}

/// The same for the measuring of every view: a page that scrolled itself before it is measured has the boxes, and the findings, of the same
/// page that did not. (`SCROLLED_PAGE` makes the page 3000 px wide with a box in `body`: since PR 1f that is a finding, `wider html`, and it is
/// the same finding with the scroll and without.)
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_page_that_scrolled_itself_has_the_boxes_of_one_that_did_not() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let markup = markup_in(&view, Locale::En, work.path(), 150, (864, 576));
    let plain = page(&markup, Locale::En, &at_text_size(150));
    let measuring = "</div><script>";
    assert_eq!(plain.matches(measuring).count(), 1, "the measuring script");
    let scrolled = plain.replacen(
        measuring,
        &format!("</div><script>{SCROLLED_PAGE}</script><script>"),
        1,
    );
    let not_scrolled = plain.replacen(
        measuring,
        &format!(
            "</div><script>{}</script><script>",
            SCROLLED_PAGE.replace(" window.scrollTo(1500, 0);", "")
        ),
        1,
    );
    assert_ne!(not_scrolled, scrolled, "the one without the scroll");
    let a = measure(work.path(), &not_scrolled, (864, 576));
    let b = measure(work.path(), &scrolled, (864, 576));
    assert_eq!(a.boxes, b.boxes);
    assert_eq!(a.findings, b.findings);
    assert!(
        b.findings.iter().any(|f| f.starts_with("wider html +")),
        "the page 3000 px wide is a finding: {:?}",
        b.findings
    );
}

/// RFC-080 §15.4: **the toolbar is judged in its own terms.** Where the page is scrolled to when it is read, Quick Actions' button is inside
/// the toolbar's box and the toolbar is as wide as the window: the reading is taken from the toolbar's left edge.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_the_toolbar_is_read_from_its_own_edge_whatever_the_page_is_scrolled_to() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let markup = markup_in(&view, Locale::En, work.path(), 150, (864, 576));
    // After the start has been made, the page is scrolled again, inside the reading.
    let scrolled = format!("(window.scrollTo(1500, 0), {TOOLBAR_ROWS})");
    let (_, read) = measure_reading_after(
        work.path(),
        &markup,
        Locale::En,
        &at_text_size(150),
        (864, 576),
        SCROLLED_PAGE,
        &scrolled,
    );
    assert_eq!(
        read["page"]["scrollX"], 1500,
        "the page is scrolled: {}",
        read["page"]
    );
    let (left, right, bar) = (
        read["qaLeft"].as_f64().unwrap(),
        read["qaRight"].as_f64().unwrap(),
        read["barWidth"].as_f64().unwrap(),
    );
    assert!(
        left >= 0.0 && right <= bar + 0.5,
        "{left}..{right} in {bar}"
    );
    assert!((bar - 864.0).abs() <= 0.5, "the toolbar is {bar} wide");
}

/// RFC-080 §15.2, §15.3: **the safe state is today's toolbar.** A toolbar that draws no text size has every button, whatever size
/// its font is: here the markup at 100 % with the gate taken off and the font at 150 %, in a window where the rules would take six away.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_toolbar_that_draws_no_text_size_has_todays_toolbar() {
    let work = Work::new();
    let css = format!("{CSS}\nhtml{{font-size:150%}}");
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    for locale in Locale::ALL {
        let drawn = markup_in(&view, *locale, work.path(), 100, (864, 576));
        let (sheet, page) = drawn.split_once("</style>").expect("the style sheet");
        let page = page.replacen(" data-text-size=\"100\"", "", 1);
        let markup = format!("{sheet}</style>{page}");
        assert_ne!(markup, drawn, "the toolbar draws its gate");
        let (_, read) = measure_reading(
            work.path(),
            &markup,
            *locale,
            &css,
            (864, 576),
            TOOLBAR_ROWS,
        );
        let numbers: Vec<u64> = read["numbers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_u64().unwrap())
            .collect();
        assert_eq!(
            numbers,
            (1..=10).collect::<Vec<u64>>(),
            "{}: a button left a toolbar that names no size",
            locale.tag()
        );
    }
}

/// The windows RFC-080 §15 names, in CSS px: the default window at Windows 100 % and 150 %, 125 % between them, and the
/// default window at an operating system factor of 2.
const MATRIX_WINDOWS: [(u32, u32); 4] = [(1080, 720), (864, 576), (720, 480), (540, 360)];

/// Writes the page of the view with the unsaved marker, in each language, to the folder named by `OMRISS_PAGES_OUT`
/// (`toolbar-en.html`, `toolbar-ja.html`), so that another engine can load them and read `toolbar_widths.js` (RFC-080 §15.1: the
/// margin of the thresholds is for the fonts and engines the application runs in). A tool, run by hand; it asserts nothing.
#[test]
#[ignore = "a tool, run by hand: OMRISS_PAGES_OUT=dir"]
fn write_the_toolbar_pages_for_another_engine() {
    let Ok(dir) = std::env::var("OMRISS_PAGES_OUT") else {
        return;
    };
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "dialog-unsaved")
        .expect("the view with the marker");
    for locale in Locale::ALL {
        let markup = markup_in(&view, *locale, work.path(), 100, WINDOWS[0]);
        let html = page(&markup, *locale, CSS);
        std::fs::write(
            std::path::Path::new(&dir).join(format!("toolbar-{}.html", locale.tag())),
            html,
        )
        .expect("a page");
    }
}

// ── RFC-080 §15.2: focus is never lost to a button that leaves ──────────────────────────────────────────────────────

/// The toolbar's page, as the application draws it, for a script to run in: the root says its language and a text size, the
/// body is the view's markup without its style sheet (the page has [`CSS`]).
fn toolbar_body(work: &Work, locale: Locale) -> String {
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let markup = markup_in(&view, locale, work.path(), 100, (900, 700));
    let from = markup.find("<style>").expect("the style sheet");
    let to = markup.find("</style>").expect("its end") + "</style>".len();
    format!("{}{}", &markup[..from], &markup[to..])
}

/// Without Chromium: **the application's first render at an offered size already has the toolbar's gate** (RFC-080 §15.3): the whole app
/// rendered with that size in its settings, as a window that opens at it, has `data-text-size="<percent>"` on the toolbar, and the root
/// names no size (nothing but the toolbar draws the gate).
#[test]
fn the_first_render_at_an_offered_size_has_the_toolbars_gate_and_nothing_else_names_it() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    for size in omriss_ui::TextSize::OFFERED {
        let markup = markup_in(&view, Locale::En, work.path(), size.percent(), WINDOWS[0]);
        let gate = format!("data-text-size=\"{}\"", size.percent());
        let page = markup.split_once("</style>").expect("the style sheet").1;
        assert_eq!(page.matches("data-text-size").count(), 1, "one gate");
        let header = page
            .split("<header")
            .nth(1)
            .and_then(|rest| rest.split('>').next())
            .expect("the toolbar");
        assert!(
            header.contains("class=\"toolbar\"") && header.contains(&gate),
            "at {}%: {header}",
            size.percent()
        );
    }
}

/// Runs the application's own focus script and text-size script on the toolbar, in the window the harness has (900 px: at 125 %
/// the toolbar's content is 42.5 rem, so Open recent and Search have left and Undo has not), and says which element has the
/// focus afterwards. `steps` runs between the two: in the page, with `wait(ms)`, the `dialog` helper, and `redraw(percent)`, which sets what
/// the toolbar's render does when the size changes (its gate: the text-size script does not write it).
fn focus_after(work: &Work, prelude: &str, setup: &str, steps: &str) -> String {
    let body = toolbar_body(work, Locale::En);
    // Headless Chromium's page is not "focused": the application's script acts only in the window that is (`document.hasFocus()`),
    // and `focus()` there sets the active element but sends no `focusin`: `put` says it, as a focused window would. The real
    // events are the Linux GUI script's and the Windows item's (WebKitGTK, WebView2). Nor does it draw frames while a script
    // waits, so `requestAnimationFrame` is a 16 ms timer (the script's two frames of waiting, and its resize observer, need them).
    let before = format!(
        "window.requestAnimationFrame = (f) => setTimeout(() => f(performance.now()), 16); {prelude}; \
         {focus}; Object.defineProperty(document, 'hasFocus', {{ value: () => true }}); \
         const wait = (ms) => new Promise((r) => setTimeout(r, ms)); \
         const byId = (id) => document.getElementById(id); \
         const redraw = (percent) => document.querySelector('.toolbar').setAttribute('data-text-size', String(percent)); \
         const until = async (test, ms) => {{ for (let t = 0; t < ms && !test(); t += 10) {{ await wait(10); }} }}; \
         const put = (el) => {{ let seen = false; el.addEventListener('focusin', () => {{ seen = true; }}, {{ once: true }}); \
           el.focus(); if (!seen) {{ el.dispatchEvent(new FocusEvent('focusin', {{ bubbles: true }})); }} }}; \
         const dialog = () => {{ const d = document.createElement('div'); \
           d.setAttribute('data-focus-scope', 'contain'); d.innerHTML = '<button id=\"inside\">inside</button>'; \
           byId('main').appendChild(d); return d; }}; \
         await wait(50); {setup}",
        focus = omriss_components::FOCUS_SCRIPT,
    );
    // The end: until focus is somewhere (at most a second of the page's time), so that a slow machine is waited for and a focus that
    // is lost stays lost (the page body is nowhere).
    let script = format!(
        "try {{ {steps}; await wait(50); \
         await until(() => document.activeElement && document.activeElement !== document.body \
           && document.activeElement.id !== 'inside', 1000); \
         await wait(50); }} catch (e) {{ window.__err = String(e); }}"
    );
    let found = run_script(
        work.path(),
        CSS,
        " lang=\"en\"",
        &body,
        &Run {
            before: &before,
            script: &script,
            message: "125",
            read: "window.__err ? 'ERROR ' + window.__err : (document.activeElement.id || document.activeElement.tagName)",
        },
    );
    serde_json::from_str(&found).expect("an id")
}

/// RFC-080 §15.2: **the focused button leaves, and focus goes to Quick Actions' button** (a text size above 100 % takes it away:
/// `display: none` would otherwise drop focus on the page body, and a keyboard user would lose their place). The same, for each
/// of two buttons; and a button that stays keeps the focus.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_focus_goes_to_quick_actions_when_the_focused_button_leaves() {
    let work = Work::new();
    let text_size = omriss_components::TEXT_SIZE_SCRIPT;
    for (button, left, want) in [
        (
            "#toolbar-open-recent-btn",
            true,
            "toolbar-quick-actions-btn",
        ),
        ("[data-leaves='6']", true, "toolbar-quick-actions-btn"),
        ("[data-leaves='9']", false, "BUTTON"),
    ] {
        // With the resize observer, without it, and without it and without the engine's `focusout` (Chromium says the loss of a button that
        // has gone, WebKitGTK may not): the toolbar's `data-text-size` is a second way the script learns of a text size, and with nothing
        // else saying it, the only one. The gate comes after the root's size, as a render comes after the effect that sends the size: the
        // text size alone takes nothing away. (RFC-080 §15.6 point 3: with the third form missing, a script that no longer watched the gate
        // was not caught here, the engine's `focusout` having said it.)
        for (prelude, how) in [
            ("", "with"),
            ("window.ResizeObserver = undefined", "without"),
            (
                "window.ResizeObserver = undefined; \
                 document.addEventListener('focusout', (e) => e.stopImmediatePropagation(), true)",
                "without, and with no focusout from the engine,",
            ),
        ] {
            let got = focus_after(
                &work,
                prelude,
                &format!("put(document.querySelector(\"{button}\")); await wait(50)"),
                &format!(
                    "{text_size}; await wait(60); redraw(125); await wait(50); \
                     const gone = document.querySelector(\"{button}\").getClientRects().length === 0; \
                     if (gone !== {left}) {{ throw new Error('the button should have left: {left}'); }}",
                ),
            );
            assert_eq!(got, want, "focus was on {button}, {how} a resize observer");
        }
    }
}

/// RFC-080 §15.2: **a focus return to a button that has left goes to Quick Actions' button**, not to the Writing Area (a dialog
/// opened from Open recent, the text size made larger while it was open, the dialog closed). And a return to a button that is
/// there still goes to it.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_return_to_a_button_that_has_left_goes_to_quick_actions() {
    let work = Work::new();
    let text_size = omriss_components::TEXT_SIZE_SCRIPT;
    let opened = "put(byId('toolbar-open-recent-btn')); await wait(50); \
                  const d = dialog(); await until(() => document.activeElement === byId('inside'), 1000); \
                  put(byId('inside')); await wait(50)";
    let left = focus_after(
        &work,
        "",
        opened,
        &format!("{text_size}; await wait(60); redraw(125); await wait(50); d.remove()"),
    );
    let there = focus_after(&work, "", opened, "d.remove()");
    assert_eq!(
        (left.as_str(), there.as_str()),
        ("toolbar-quick-actions-btn", "toolbar-open-recent-btn"),
        "after the dialog closed: (the button had left, the button was still there)"
    );
}

// ── RFC-080 §15.5 (PR 1e): the width of the page ───────────────────────────────────────────────────────────────────

/// The layout check used to put its own result in the page it measured as `pre#omriss-layout`, one line of JSON as wide as the line was long
/// (80,540 px at 200 % in English, 66,710 in Japanese), and a reading of the page's width that did not take it out read that line (PR 1e).
/// Since PR 1f the result is a `<script type="application/json">`, which has no box, and no reading takes anything out.
#[test]
#[ignore = "needs Chromium: a measurement, run by hand"]
fn report_the_width_of_the_page_in_every_view() {
    let work = Work::new();
    let windows = [(1080u32, 720u32), (864, 576), (720, 480), (540, 360)];
    let (mut cells, mut wide, mut with_findings, mut said_wide) = (0, 0, 0, 0);
    for view in views() {
        for locale in Locale::ALL {
            for percent in [100u16, 125, 150, 175, 200] {
                let css = at_text_size(percent);
                for size in windows {
                    let markup = markup_in(&view, *locale, work.path(), percent, size);
                    let (report, page) =
                        measure_reading(work.path(), &markup, *locale, &css, size, PAGE_SCROLL);
                    let over = page["htmlScrollW"].as_i64().expect("a width") - i64::from(size.0);
                    cells += 1;
                    wide += usize::from(over > 0);
                    with_findings += usize::from(!report.findings.is_empty());
                    // Since PR 1f `measure.js` says a page wider than its window itself: in exactly the cells that are wide.
                    let says = report
                        .findings
                        .iter()
                        .any(|f| f.starts_with("wider html +"));
                    said_wide += usize::from(says);
                    assert_eq!(
                        says,
                        over > 0,
                        "{} {} {percent} {}x{}: the page is {over} px over, and the finding is {says}: {:?}",
                        view.name,
                        locale.tag(),
                        size.0,
                        size.1,
                        report.findings
                    );
                    if over > 0 {
                        println!(
                            "WIDEPAGE {} {} {percent} {}x{} over={over} body={} past={} findings={} first={:?}",
                            view.name,
                            locale.tag(),
                            size.0,
                            size.1,
                            page["bodyScrollW"],
                            page["past"],
                            report.findings.len(),
                            report.findings.first()
                        );
                    }
                }
            }
        }
    }
    println!(
        "WIDEPAGE cells={cells} wider_than_the_window={wide} with_findings={with_findings} said_by_measure_js={said_wide}"
    );
}

/// Does the page scroll itself sideways while it loads, and by how much? The reading of `scrollX` is the first thing that runs after the
/// measuring (`before`), so it is what the page had done by then. Run it with every core busy (`OMRISS_PROBE_RUNS=20`): the page scrolls itself
/// only now and then, and under load (RFC-080 §15.5 point 4: 319 px while the result was a box in the page, 68 px, the whole of what the page
/// can scroll, without it; since PR 1f the result has no box).
#[test]
#[ignore = "needs Chromium: a measurement, run by hand, best under load"]
fn report_whether_the_page_scrolls_itself() {
    let work = Work::new();
    let runs: usize = std::env::var("OMRISS_PROBE_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(10);
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let before = "window.__sx = window.scrollX;";
    let read = "({ sx: window.__sx, html: document.documentElement.scrollWidth })";
    let mut moved = std::collections::BTreeMap::<String, usize>::new();
    let mut total = 0;
    for _ in 0..runs {
        for (locale, percent) in [(Locale::En, 200u16), (Locale::Ja, 200), (Locale::En, 175)] {
            let markup = markup_in(&view, locale, work.path(), percent, (540, 360));
            let css = at_text_size(percent);
            let read =
                measure_reading_after(work.path(), &markup, locale, &css, (540, 360), before, read)
                    .1;
            total += 1;
            if read["sx"].as_f64().expect("a scroll") != 0.0 {
                *moved
                    .entry(format!(
                        "{} {percent} % scrolled by {} in a page {} wide",
                        locale.tag(),
                        read["sx"],
                        read["html"]
                    ))
                    .or_default() += 1;
            }
        }
    }
    println!(
        "SELFSCROLL: {} of {total} readings had scrolled: {moved:?}",
        moved.values().sum::<usize>()
    );
}

/// A long line typed in the Writing Area, Wrap long lines on and off, in the window the layout check offers: is the page wider than the
/// window, or scrolled, afterwards? The text is set, the caret put at its end, the field scrolled to its end, and the page read where it is
/// (the reading is `page_scroll.js`, run right there: it is not moved to the page's start first).
#[test]
#[ignore = "needs Chromium: a measurement, run by hand"]
fn report_a_long_line_in_the_writing_area() {
    let work = Work::new();
    let typed = "const t = document.querySelector('textarea.body-editor'); \
        t.value = ('lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor. '.repeat(60)); \
        t.focus(); t.setSelectionRange(t.value.length, t.value.length); t.scrollLeft = 1e7; \
        window.__page = ";
    let before = format!("{typed}{PAGE_SCROLL};");
    let (mut cells, mut sideways) = (0, 0);
    for name in ["writing", "writing-no-wrap"] {
        let view = views()
            .into_iter()
            .find(|v| v.name == name)
            .expect("a view");
        for locale in Locale::ALL {
            for percent in [100u16, 125, 150] {
                let css = at_text_size(percent);
                for size in [(1080u32, 720u32), (864, 576), (720, 480), (540, 360)] {
                    let markup = markup_in(&view, *locale, work.path(), percent, size);
                    let page = measure_reading_after(
                        work.path(),
                        &markup,
                        *locale,
                        &css,
                        size,
                        &before,
                        "window.__page",
                    )
                    .1;
                    let moves = page["htmlScrollW"].as_i64().expect("a width") > i64::from(size.0)
                        || page["scrollX"].as_f64().expect("a scroll") != 0.0;
                    cells += 1;
                    sideways += usize::from(moves);
                    println!(
                        "LONGLINE {name} {} {percent} {}x{} sideways={moves} page={} scrollX={} field={}",
                        locale.tag(),
                        size.0,
                        size.1,
                        page["htmlScrollW"],
                        page["scrollX"],
                        page["field"]
                    );
                }
            }
        }
    }
    println!("LONGLINE cells={cells} sideways={sideways}");
}

/// RFC-080 §15.6 point 1: **the layout check's own result is never part of the page.** It is a `<script type="application/json">`: an element
/// with no box (`display: none` by the engine's own rule, no client rects), so that `html` is as wide as the page's own content and the
/// body holds only `#main` (and the scripts). Read where it is, in the page the check measured, with nothing taken out: the `writing` view at
/// 150 % in a window of 864 px, in both languages (the English line was 80,540 px wide as a `pre`).
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_the_layout_checks_own_result_is_no_box_and_the_page_is_as_wide_as_its_window() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let result = "(() => { const r = document.getElementById('omriss-layout'); \
        return r ? { tag: r.tagName, type: r.getAttribute('type'), boxes: r.getClientRects().length, \
        display: getComputedStyle(r).display, chars: r.textContent.length, page: ";
    let script = format!("{result}{PAGE_SCROLL} }} : null; }})()");
    for locale in [Locale::En, Locale::Ja] {
        let markup = markup_in(&view, locale, work.path(), 150, (864, 576));
        let (_, read) = measure_reading(
            work.path(),
            &markup,
            locale,
            &at_text_size(150),
            (864, 576),
            &script,
        );
        let who = format!("{} {read}", locale.tag());
        assert_eq!(read["tag"], "SCRIPT", "the result's element: {who}");
        assert_eq!(read["type"], "application/json", "{who}");
        assert_eq!(read["boxes"], 0, "the result has a box: {who}");
        assert_eq!(read["display"], "none", "{who}");
        assert!(
            read["chars"].as_u64().expect("a length") > 1000,
            "the result is there, and long: {who}"
        );
        let page = &read["page"];
        assert_eq!(page["htmlScrollW"], 864, "the page's width: {who}");
        assert_eq!(page["bodyScrollW"], 864, "the body's width: {who}");
        assert_eq!(page["bodyHolds"], serde_json::json!(["div"]), "{who}");
    }
}

/// RFC-080 §15.6 point 1, the other half: the result is data in a `<script>`, so what it holds must not be able to end the script. A value with
/// `</script>`, `<` and `&` in it comes back whole, from the matrix reading and from `measure.js`'s own result (whose names and classes come
/// from the page).
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_result_that_holds_a_closing_script_tag_comes_back_whole() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let markup = markup_in(&view, Locale::En, work.path(), 100, (864, 576));
    // Written in the page's script without the tag itself, which would end that script.
    let tricky = "</script><i>&amp; <!-- \"quoted\"";
    let said = "'<' + '/script><i>&amp; <!-- \"quoted\"'";
    let (_, read) = measure_reading(
        work.path(),
        &markup,
        Locale::En,
        &at_text_size(100),
        (864, 576),
        &format!("({said})"),
    );
    assert_eq!(read, serde_json::json!(tricky), "the matrix's result");
    // measure.js's own: a class that holds the same, on an element that overflows.
    let plain = page(&markup, Locale::En, &at_text_size(100));
    let measuring = "</div><script>";
    let html = plain.replacen(
        measuring,
        &format!(
            "</div><script>const b = document.createElement('div'); b.className = {said}; b.style.cssText = 'width:3000px;height:1px'; \
             document.getElementById('main').appendChild(b);</script><script>"
        ),
        1,
    );
    let found = measure(work.path(), &html, (864, 576)).findings;
    assert!(
        found.iter().any(|f| f.contains("0..3000")),
        "the finding of the box with the odd class is not read back: {found:?}"
    );
}

/// RFC-080 §15.6 point 2: **a page wider than its window is a finding of `measure.js` itself**, whatever makes it so. `measure.js` reads
/// `#main *`; a box 3000 px wide in `body` after `#main` was not a finding (PR 1e, `report_what_the_layout_check_does_not_see`), and the page
/// was 3000 px wide. `html`'s own width is read now: the finding is `wider html +N`, with the box in `#main` or outside it, scrolled or
/// not, and the page without a box has none.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_page_made_wide_by_a_box_outside_main_is_a_finding() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let markup = markup_in(&view, Locale::En, work.path(), 100, (864, 576));
    let plain = page(&markup, Locale::En, &at_text_size(100));
    let measuring = "</div><script>";
    assert_eq!(plain.matches(measuring).count(), 1, "the measuring script");
    let wide = |parent: &str| {
        format!(
            "const box = document.createElement('div'); box.style.cssText = 'width:3000px;height:1px'; {parent}.appendChild(box);"
        )
    };
    for (what, script) in [
        ("in #main", wide("document.getElementById('main')")),
        ("in body, outside #main", wide("document.body")),
        (
            "in body, and the page scrolled",
            format!("{} window.scrollTo(1500, 0);", wide("document.body")),
        ),
    ] {
        let html = plain.replacen(
            measuring,
            &format!("</div><script>{script}</script><script>"),
            1,
        );
        let found = measure(work.path(), &html, (864, 576)).findings;
        assert!(
            found.iter().any(|f| {
                f.strip_prefix("wider html +")
                    .and_then(|n| n.parse::<u32>().ok())
                    .is_some_and(|n| (2100..2200).contains(&n))
            }),
            "{what}: the page 3000 px wide in a window of 864 is not a finding: {found:?}"
        );
    }
    let found = measure(work.path(), &plain, (864, 576)).findings;
    assert!(
        !found.iter().any(|f| f.starts_with("wider html")),
        "the page without the box has a finding of that kind: {found:?}"
    );
}

/// RFC-080 §15.5 point 5: **a page made wider than the window by a box in `#main` is a finding**, read from the page's start. The page is made
/// 3000 px wide by a box in `#main` and scrolled to 1500 px before it is measured, as a page that scrolled itself is (§15.4): the box is
/// `beyond`, at 0..3000, as it is in a page that was not scrolled. (`measure.js` looks at what is inside `#main`: a page made wide by
/// something outside it is not seen; the application's page has nothing outside it, and `report_what_the_layout_check_does_not_see` says so.)
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_a_page_made_wide_by_a_box_is_a_finding_whether_or_not_it_was_scrolled() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let markup = markup_in(&view, Locale::En, work.path(), 100, (864, 576));
    let plain = page(&markup, Locale::En, &at_text_size(100));
    let measuring = "</div><script>";
    assert_eq!(plain.matches(measuring).count(), 1, "the measuring script");
    let wide = "const box = document.createElement('div'); box.style.cssText = 'width:3000px;height:1px'; \
                document.getElementById('main').appendChild(box);";
    let made_wide = plain.replacen(
        measuring,
        &format!("</div><script>{wide}</script><script>"),
        1,
    );
    let scrolled = plain.replacen(
        measuring,
        &format!("</div><script>{wide} window.scrollTo(1500, 0);</script><script>"),
        1,
    );
    for (what, html) in [("not scrolled", made_wide), ("scrolled", scrolled)] {
        let found = measure(work.path(), &html, (864, 576)).findings;
        assert!(
            found.iter().any(|f| f.starts_with("beyond div 0..3000")),
            "{what}: the box 3000 px wide is not a finding: {found:?}"
        );
    }
    assert!(
        !measure(work.path(), &plain, (864, 576))
            .findings
            .iter()
            .any(|f| f.contains("0..3000")),
        "the page without the box has a finding of that kind"
    );
}

/// RFC-080 §15.5 point 5, the other side: what `measure.js` looks at inside `#main` only. A box 3000 px wide in `body` and outside `#main` is
/// not a finding of that loop; since PR 1f the page's own width is one (`assert_a_page_made_wide_by_a_box_outside_main_is_a_finding`). Printed,
/// not asserted.
#[test]
#[ignore = "needs Chromium: a measurement, run by hand"]
fn report_what_the_layout_check_does_not_see() {
    let work = Work::new();
    let view = views()
        .into_iter()
        .find(|v| v.name == "writing")
        .expect("a view");
    let markup = markup_in(&view, Locale::En, work.path(), 100, (864, 576));
    let plain = page(&markup, Locale::En, &at_text_size(100));
    let measuring = "</div><script>";
    for (what, script) in [
        (
            "a box 3000 px wide in #main",
            "const box = document.createElement('div'); box.style.cssText = 'width:3000px;height:1px'; document.getElementById('main').appendChild(box);",
        ),
        (
            "a box 3000 px wide in body, outside #main",
            "const box = document.createElement('div'); box.style.cssText = 'width:3000px;height:1px'; document.body.appendChild(box);",
        ),
    ] {
        let html = plain.replacen(
            measuring,
            &format!("</div><script>{script}</script><script>"),
            1,
        );
        let report = measure(work.path(), &html, (864, 576));
        // The same box, put in the page after the measuring: what the page's width is with it.
        let page = measure_reading_after(
            work.path(),
            &markup,
            Locale::En,
            &at_text_size(100),
            (864, 576),
            script,
            PAGE_SCROLL,
        )
        .1;
        println!(
            "NOTSEEN {what}: page {} wide in a window of 864; findings {:?}; body holds {}",
            page["htmlScrollW"], report.findings, page["bodyHolds"]
        );
    }
}
