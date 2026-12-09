//! RFC-079 §3.3, §7: the layout check. The real `App` is rendered by the server-side renderer, put
//! with `style.css` into headless Chromium, and measured by `measure.js`, which the Windows checks
//! run in the real WebView2 too.
//!
//! * **Assert** (the CI gate): no horizontal overflow, no text cut off with no way to have it, and
//!   WCAG 1.4.12's spacing breaks neither.
//! * **Compare** (for a change of the CSS): every box with the old style sheet and with the new, in
//!   one run, never against stored numbers.
//!
//! Both need Chromium and are ignored by `cargo test`; `scripts/check-layout.sh` runs them.

mod browser;
mod clicks;
mod views;

use omriss_ui::i18n::Locale;

use browser::{Work, measure, page};
pub(crate) use views::use_steps;
use views::{View, render, views};

const CSS: &str = include_str!("../../../assets/style.css");
const WINDOWS: [(u32, u32); 2] = [(1280, 900), (640, 480)];
/// WCAG 1.4.12: what a reader may set, and nothing may be lost.
const SPACING: &str = "*{line-height:1.5!important;letter-spacing:0.12em!important;\
word-spacing:0.16em!important}p{margin-bottom:2em!important}";

/// Every view in each language, as markup.
fn each_view(work: &Work, mut seen: impl FnMut(&View, Locale, &str)) {
    for locale in Locale::ALL {
        for view in views() {
            let markup = render(&view, *locale, work.path());
            seen(&view, *locale, &markup);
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

/// Runs without Chromium: a view that is no longer reached fails `cargo test`.
#[test]
fn every_view_is_reached() {
    let work = Work::new();
    each_view(&work, |view, locale, markup| {
        assert!(
            has_class(markup, view.marker),
            "{} ({}): no .{} on the page",
            view.name,
            locale.tag(),
            view.marker
        );
    });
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
    let markup = render(&writing, Locale::En, work.path());
    assert!(
        markup.contains(
            "title=\"A section inside with a rather long heading that does not fit the map\""
        ),
        "no title on the card"
    );
}

/// The findings of every view, in each language and window, with `css`.
fn findings(css: &str) -> Vec<String> {
    let work = Work::new();
    let mut found = Vec::new();
    let mut small = std::collections::BTreeSet::new();
    each_view(&work, |view, locale, markup| {
        for size in WINDOWS {
            let report = measure(work.path(), &page(markup, locale, css), size);
            assert!(
                !report.boxes.is_empty(),
                "{}: nothing was measured",
                view.name
            );
            small.extend(report.small);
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
    });
    // Recorded, not judged (§7.3): seen with `--nocapture`.
    println!("targets under 24x24 px: {small:#?}");
    found
}

#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_every_view_fits() {
    assert_eq!(findings(CSS), Vec::<String>::new());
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
    let markup = render(&view, Locale::En, work.path());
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

/// A height that fits the text as it is, and cuts it off once the reader spaces it out.
#[test]
#[ignore = "needs Chromium: scripts/check-layout.sh"]
fn assert_fails_on_spacing_that_cuts_text_off() {
    let tight =
        ".toolbar button{height:20px;padding-top:0;padding-bottom:0;line-height:1;overflow:hidden}";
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

// ── compare ────────────────────────────────────────────────────────────────

/// No tolerance (§7.1): a 16 px root makes every pixel value of the sheet an exact fraction of a rem.
#[test]
#[ignore = "needs Chromium and a base style sheet: scripts/check-layout.sh --compare"]
fn compare_the_css_with_its_base() {
    let base = std::env::var("OMRISS_LAYOUT_BASE_CSS").expect("OMRISS_LAYOUT_BASE_CSS");
    let base = std::fs::read_to_string(base).expect("the base style sheet");
    let work = Work::new();
    let (mut pages, mut boxes) = (0, 0);
    let mut moved = Vec::new();
    each_view(&work, |view, locale, markup| {
        for size in WINDOWS {
            let before = measure(work.path(), &page(markup, locale, &base), size).boxes;
            let after = measure(work.path(), &page(markup, locale, CSS), size).boxes;
            let at = format!("{} {} {}x{}", view.name, locale.tag(), size.0, size.1);
            assert_eq!(before.len(), after.len(), "{at}: another number of boxes");
            pages += 1;
            boxes += before.len();
            moved.extend(
                before
                    .iter()
                    .zip(&after)
                    .filter(|(b, a)| b != a)
                    .map(|(b, a)| format!("{at}: {b}  ->  {a}")),
            );
        }
    });
    println!(
        "compared {boxes} boxes on {pages} pages; {} differ",
        moved.len()
    );
    assert!(
        moved.is_empty(),
        "{} of {boxes} boxes differ, the first: {:#?}",
        moved.len(),
        &moved[..moved.len().min(40)]
    );
}
