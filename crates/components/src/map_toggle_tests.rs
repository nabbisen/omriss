//! RFC-087, level 2: hiding the Document Map, in every view.
//!
//! The views are `landmark_tests::host`'s: the shell's composition (toolbar, map, the
//! one Writing Area, status bar), mounted in a bare `VirtualDom`. The map's state is a
//! signal there as in the shell, so a test changes it and looks again.
//!
//! What a bare `VirtualDom` cannot show is focus: that the focus script moves focus out
//! of a map being hidden is checked in the running application (the GUI run). What is
//! checked here is what it relies on: the hidden map holds nothing, and each Writing
//! Area's primary surface is still there.

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{COMMANDS, TOGGLE_DOCUMENT_MAP, document_map_title_key};

use crate::command_palette::CommandPalette;
use crate::landmark_tests::{CASE, MAP_SHOWN, MAP_SIGNAL, VIEWS, View, host};
use crate::source_scan::production_code;
use crate::test_texts::{Rendered, elements_in, elements_of_settled, texts_of};

const LOCALES: [Locale; 2] = [Locale::En, Locale::Ja];

fn settle(dom: &mut VirtualDom) {
    for _ in 0..5 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

fn mounted(view: View, locale: Locale, shown: bool) -> VirtualDom {
    CASE.with(|c| c.set((view, locale)));
    MAP_SHOWN.with(|m| m.set(shown));
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

/// What the toggle does to the state the views read.
fn press(dom: &mut VirtualDom) {
    let mut signal = MAP_SIGNAL.with(|s| s.get()).expect("the host is mounted");
    dom.in_scope(ScopeId::ROOT, || {
        let shown = *signal.peek();
        signal.set(!shown);
    });
    settle(dom);
}

fn count(all: &[Rendered], tag: &str) -> usize {
    all.iter().filter(|e| e.tag == tag).count()
}

fn with_class<'a>(all: &'a [Rendered], class: &str) -> Vec<&'a Rendered> {
    all.iter()
        .filter(|e| {
            e.attr("class")
                .is_some_and(|c| c.split_whitespace().any(|c| c == class))
        })
        .collect()
}

/// Everything the map renders is gone when it is hidden, and comes back.
#[test]
fn the_toggle_hides_and_shows_the_map_in_every_view() {
    for locale in LOCALES {
        for view in VIEWS.into_iter().filter(|v| *v != View::Welcome) {
            let mut dom = mounted(view, locale, true);
            for (step, shown) in [(0, true), (1, false), (2, true), (3, false)] {
                if step > 0 {
                    press(&mut dom);
                }
                let all = elements_in(&dom);
                let at = format!("{view:?}/{locale:?} step {step}");
                // The landmark, and anything else of the map's: a hidden map is absent,
                // not merely unseen.
                assert_eq!(count(&all, "aside"), usize::from(shown), "{at}");
                let left: Vec<_> = all
                    .iter()
                    .filter(|e| e.attr("class").is_some_and(|c| c.contains("document-map")))
                    .collect();
                assert_eq!(!left.is_empty(), shown, "{at}: {left:?}");
                // The Writing Area is there either way, once.
                assert_eq!(count(&all, "main"), 1, "{at}");
                assert_eq!(
                    with_class(&all, "map-hidden").len(),
                    usize::from(!shown),
                    "{at}"
                );
            }
        }
    }
}

/// RFC-087 §6.2: a word, in both locales, saying what the button will do; never
/// hidden itself; disabled only where there is no map at all.
#[test]
fn the_button_says_what_it_will_do_and_is_always_there() {
    for locale in LOCALES {
        for view in VIEWS {
            for shown in [true, false] {
                let dom = mounted(view, locale, shown);
                let all = elements_in(&dom);
                let at = format!("{view:?}/{locale:?} shown={shown}");
                let buttons = with_class(&all, "toolbar-map-toggle");
                assert_eq!(buttons.len(), 1, "{at}");
                let will = t(locale, document_map_title_key(shown));
                assert_eq!(buttons[0].attr("aria-label"), Some(will), "{at}");
                assert_eq!(
                    buttons[0].attr("disabled") == Some("true"),
                    view == View::Welcome,
                    "{at}"
                );
                // The one visible label is that same word; the other keeps its room
                // (so the button does not move) and is not read out.
                let labels: Vec<&Rendered> = with_class(&all, "label");
                assert_eq!(labels.len(), 2, "{at}: {labels:?}");
                for label in labels {
                    let spare = label
                        .attr("class")
                        .is_some_and(|c| c.contains("label-spare"));
                    assert_eq!(label.text != will, spare, "{at}: {label:?}");
                    assert_eq!(
                        label.attr("aria-hidden"),
                        Some(if spare { "true" } else { "false" }),
                        "{at}"
                    );
                }
            }
        }
    }
    assert_eq!(t(Locale::En, "view.hide_document_map"), "Hide Document Map");
    assert_eq!(t(Locale::En, "view.show_document_map"), "Show Document Map");
    assert_eq!(
        t(Locale::Ja, "view.hide_document_map"),
        "ドキュメントマップを隠す"
    );
    assert_eq!(
        t(Locale::Ja, "view.show_document_map"),
        "ドキュメントマップを表示"
    );
}

/// RFC-087 §6.2: immediately before Search, with the other view controls.
#[test]
fn the_button_sits_immediately_before_search() {
    let dom = mounted(View::Focus, Locale::En, true);
    let buttons: Vec<Rendered> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.tag == "button")
        .collect();
    let map = buttons
        .iter()
        .position(|b| b.attr("class") == Some("toolbar-map-toggle"))
        .expect("the map toggle");
    assert_eq!(
        buttons[map + 1].attr("aria-label"),
        Some(t(Locale::En, "search.title")),
        "the next button is Search"
    );
}

/// RFC-060's landmark rule with the map hidden: no map landmark, and every landmark
/// that is left has a name.
#[test]
fn every_landmark_has_a_name_with_the_map_hidden() {
    for locale in LOCALES {
        for view in VIEWS {
            let dom = mounted(view, locale, false);
            let all = elements_in(&dom);
            let name = |e: &Rendered| {
                e.attr("aria-label")
                    .or_else(|| e.attr("aria-labelledby"))
                    .map(str::to_string)
            };
            let landmarks: Vec<&Rendered> = all
                .iter()
                .filter(|e| {
                    matches!(
                        e.tag.as_str(),
                        "main" | "header" | "footer" | "nav" | "aside"
                    ) || matches!(e.attr("role"), Some("region" | "toolbar" | "search"))
                })
                .collect();
            assert!(landmarks.len() >= 3, "{view:?}/{locale:?}");
            assert!(
                landmarks.iter().all(|e| name(e).is_some()),
                "{view:?}/{locale:?}: {landmarks:?}"
            );
            assert_eq!(count(&all, "aside"), 0, "{view:?}/{locale:?}");
            assert!(
                all.iter()
                    .all(|e| e.attr("aria-label") != Some(t(locale, "aria.document_map"))),
                "{view:?}/{locale:?}: nothing is still called the Document Map"
            );
        }
    }
}

/// RFC-087 §2.5, what the focus script's fallback needs: a hidden map leaves it nothing
/// to pick, and the Writing Area's primary surface is what it was (RFC-059 §12.3).
#[test]
fn hiding_the_map_keeps_each_writing_areas_primary_surface() {
    for view in VIEWS.into_iter().filter(|v| *v != View::Welcome) {
        let primaries = |shown: bool| -> Vec<(String, Option<String>)> {
            let dom = mounted(view, Locale::En, shown);
            elements_in(&dom)
                .into_iter()
                .filter(|e| e.attr("data-focus-primary").is_some())
                .map(|e| (e.tag.clone(), e.attr("class").map(str::to_string)))
                .collect()
        };
        assert_eq!(primaries(true), primaries(false), "{view:?}");
    }
    // And where there is a text to write in, there is one to fall back to.
    for view in [View::Focus, View::FocusJson, View::PlainText] {
        let dom = mounted(view, Locale::En, false);
        assert_eq!(
            elements_in(&dom)
                .iter()
                .filter(|e| e.attr("data-focus-primary").is_some())
                .count(),
            1,
            "{view:?}"
        );
    }
}

/// RFC-086 §3.2 holds across the toggle: after hiding, and after showing, the
/// application goes quiet.
#[test]
fn the_application_settles_after_each_press() {
    for view in VIEWS.into_iter().filter(|v| *v != View::Welcome) {
        let mut dom = mounted(view, Locale::En, true);
        for press_no in 1..=2 {
            press(&mut dom);
            let mut waiting = std::pin::pin!(dom.wait_for_work());
            let quiet = std::future::Future::poll(
                waiting.as_mut(),
                &mut std::task::Context::from_waker(std::task::Waker::noop()),
            )
            .is_pending();
            assert!(quiet, "{view:?}: still working after press {press_no}");
        }
    }
}

// ── Quick Actions ───────────────────────────────────────────────────────────

thread_local! {
    static PALETTE: std::cell::Cell<(Locale, bool)> =
        const { std::cell::Cell::new((Locale::En, true)) };
}

fn palette() -> Element {
    let (locale, shown) = PALETTE.with(|p| p.get());
    rsx! {
        CommandPalette {
            locale: use_signal(move || locale),
            map_visible: shown,
            on_close: move |()| {},
            on_execute: move |_| {},
        }
    }
}

/// RFC-087 §6.3: the same words in Quick Actions, and no shortcut in this slice.
#[test]
fn quick_actions_offers_the_command_in_the_same_words() {
    for locale in LOCALES {
        for shown in [true, false] {
            PALETTE.with(|p| p.set((locale, shown)));
            let texts = texts_of(palette);
            let will = t(locale, document_map_title_key(shown));
            let wont = t(locale, document_map_title_key(!shown));
            assert!(
                texts.iter().any(|x| x == will),
                "{locale:?} {shown}: {texts:?}"
            );
            assert!(
                !texts.iter().any(|x| x == wont),
                "{locale:?} {shown}: {texts:?}"
            );
            assert!(
                !elements_of_settled(palette)
                    .iter()
                    .any(|e| e.attr("disabled") == Some("true"))
            );
        }
    }
    let command: Vec<_> = COMMANDS
        .iter()
        .filter(|c| c.id == TOGGLE_DOCUMENT_MAP)
        .collect();
    assert_eq!(command.len(), 1);
    assert_eq!(command[0].shortcut, None, "the key is RFC-081's to choose");
}

#[test]
fn the_keyboard_reference_lists_the_command() {
    let reference = include_str!("../../../docs/src/keyboard-reference.md");
    for visible in [true, false] {
        let words = t(Locale::En, document_map_title_key(visible));
        assert!(
            reference.contains(words),
            "keyboard-reference.md lacks {words:?}"
        );
    }
}

// ── The shell ───────────────────────────────────────────────────────────────

fn shell_code(name: &str) -> String {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../app/src/shell")
        .join(name);
    let text = std::fs::read_to_string(path).unwrap();
    production_code(&text)
        .iter()
        .map(|(_, l)| format!("{}\n", l.trim()))
        .collect()
}

/// The shell wires what the tests above mount: it starts from the remembered choice,
/// keeps the map mounted (so its tree is not forgotten) and tells it whether to show,
/// and both the button and Quick Actions go through the one function that remembers.
#[test]
fn the_shell_wires_the_state_to_the_map_the_button_and_the_command() {
    let app = shell_code("app.rs");
    assert!(app.contains("initial_settings.document_map_visible"));
    assert!(
        app.contains("DocumentMapPane {\nsession, locale, draft, status,\nrequest: structure_request,\nvisible: *map_visible.read(),\n}"),
        "the map is always mounted and told whether to show"
    );
    assert!(app.contains("on_toggle_map: move |()| toggle_document_map(ctx)"));
    assert!(app.contains(r#"class: if *map_visible.read() { "body" } else { "body map-hidden" }"#));
    let dispatch = shell_code("dispatch.rs");
    assert!(dispatch.contains("TOGGLE_DOCUMENT_MAP => toggle_document_map(ctx),"));
    let toggle = dispatch
        .split("fn toggle_document_map(")
        .nth(1)
        .expect("the one toggle");
    // Up to the next function (the lines are trimmed, so braces do not say where it ends).
    let toggle = toggle.split("\npub(crate) fn ").next().unwrap();
    assert!(
        toggle.contains("remember_document_map_in("),
        "the choice is remembered"
    );
    assert!(toggle.contains("document_open()"), "no map, no change");
}

/// RFC-087 §6.6: the column is capped only while the map is hidden, in `em`.
#[test]
fn the_column_has_a_maximum_in_em_only_while_the_map_is_hidden() {
    let css = include_str!("../../app/assets/style.css").replace("\r\n", "\n");
    assert!(css.contains(
        ".body.map-hidden > main { padding-inline: max(22px, calc((100% - 56em) / 2)); }"
    ));
    // In a narrow window the toolbar wraps instead of breaking words or pushing the
    // button off screen: the way back is on screen at any width.
    assert!(css.contains(".toolbar { flex-wrap: wrap; }"));
    assert!(css.contains(".toolbar button { white-space: nowrap; }"));
    // The two labels share a cell, and the spare one keeps its room: `visibility`,
    // never `display: none`, which would let the button's width change.
    assert!(css.contains(".toolbar-map-toggle > .label { grid-area: 1 / 1; }"));
    assert!(css.contains(".toolbar-map-toggle > .label-spare { visibility: hidden; }"));
}
