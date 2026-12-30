//! RFC-087, level 2: hiding the Document Map, in every view, by the side-nav pattern
//! of §8: "« Hide" in the map's header, and the "» Map" strip while it is hidden.
//!
//! The views are `landmark_tests::host`'s: the shell's composition (toolbar, map, the
//! one Writing Area, status bar), mounted in a bare `VirtualDom`. The map's state is a
//! signal there as in the shell, so a test changes it and looks again.
//!
//! What a bare `VirtualDom` cannot show is focus, or a click: those are checked in the
//! running application (the GUI run). What is checked here is what they rely on: the
//! hidden map holds nothing but its strip, each Writing Area's primary surface is still
//! there, the claim on focus is made only after the strip, and the two buttons are wired
//! as the source says.

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_core::DocumentFormat;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{
    EditorSession, FileTextProfile, Platform, TOGGLE_DOCUMENT_MAP, document_map_title_key,
    listed_commands, shortcut_label,
};

use crate::DocumentMapPane;
use crate::command_palette::CommandPalette;
use crate::landmark_tests::{CASE, MAP_CLAIM, MAP_SHOWN, MAP_SIGNAL, VIEWS, View, host};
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

/// What a click on the hidden map's strip does: claims focus, then toggles.
fn press_strip(dom: &mut VirtualDom) {
    let mut claim = MAP_CLAIM.with(|s| s.get()).expect("the host is mounted");
    dom.in_scope(ScopeId::ROOT, || claim.set(true));
    press(dom);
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

fn named<'a>(all: &'a [Rendered], name: &str) -> Vec<&'a Rendered> {
    all.iter()
        .filter(|e| e.attr("aria-label") == Some(name))
        .collect()
}

/// RFC-087 §8.1–§8.4: exactly one control, where the map is or was: "« Hide" while it
/// is shown, the "» Map" strip while it is hidden, neither on Welcome, and no toolbar
/// button. Each is named for what it will do and shows the words the RFC gives it.
#[test]
fn one_control_at_the_maps_edge_in_each_state_and_none_on_welcome() {
    for locale in LOCALES {
        for view in VIEWS {
            for shown in [true, false] {
                let dom = mounted(view, locale, shown);
                let all = elements_in(&dom);
                let at = format!("{view:?}/{locale:?} shown={shown}");
                let welcome = view == View::Welcome;
                let hide = with_class(&all, "document-map-hide");
                let strip = with_class(&all, "map-strip");
                assert_eq!(hide.len(), usize::from(!welcome && shown), "{at}");
                assert_eq!(strip.len(), usize::from(!welcome && !shown), "{at}");
                // Nothing else on the page offers either, the toolbar included.
                let hides = named(&all, t(locale, "view.hide_document_map"));
                let shows = named(&all, t(locale, "view.show_document_map"));
                assert_eq!(hides.len(), hide.len(), "{at}");
                assert_eq!(shows.len(), strip.len(), "{at}");
                assert!(with_class(&all, "toolbar-map-toggle").is_empty(), "{at}");
                for button in hide.iter().chain(strip.iter()) {
                    assert_eq!(button.tag, "button", "{at}");
                    assert_eq!(button.attr("disabled"), None, "{at}");
                    assert_eq!(button.attr("role"), None, "{at}: not a landmark");
                }
                let visible = match locale {
                    // The picture is an svg: it is no text (RFC-080 §5.4a).
                    Locale::En => ("Hide", "Map"),
                    Locale::Ja => ("隠す", "マップ"),
                };
                if let Some(button) = hide.first() {
                    assert_eq!(button.text, visible.0, "{at}");
                }
                if let Some(button) = strip.first() {
                    assert_eq!(button.text, visible.1, "{at}");
                }
                // The arrows are drawing, not words.
                assert!(
                    all.iter()
                        .filter(|e| e.tag == "span" && matches!(e.text.as_str(), "« " | "»"))
                        .all(|e| e.attr("aria-hidden") == Some("true")),
                    "{at}"
                );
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

/// RFC-087 §8.1 and §8.2: "« Hide" ends the map's own header; the strip stands where
/// the map was, first in the body and so before the Writing Area in the tab order, and
/// holds nothing that takes focus of its own.
#[test]
fn the_controls_are_placed_where_the_map_is() {
    let class = |e: &Rendered| e.attr("class").unwrap_or_default().to_string();
    for view in VIEWS.into_iter().filter(|v| *v != View::Welcome) {
        let all = elements_in(&mounted(view, Locale::En, true));
        let aside = all.iter().position(|e| e.tag == "aside").expect("the map");
        assert_eq!(class(&all[aside + 1]), "document-map-header", "{view:?}");
        assert_eq!(class(&all[aside + 2]), "document-map-title", "{view:?}");
        assert_eq!(class(&all[aside + 3]), "document-map-hide", "{view:?}");

        let all = elements_in(&mounted(view, Locale::En, false));
        let body = all
            .iter()
            .position(|e| class(e) == "body map-hidden")
            .expect("the body");
        assert_eq!(class(&all[body + 1]), "map-strip", "{view:?}");
        let inside: Vec<&str> = all[body + 2..body + 5]
            .iter()
            .map(|e| e.tag.as_str())
            .collect();
        assert_eq!(inside, ["svg", "path", "span"], "{view:?}");
        assert_eq!(all[body + 5].tag, "main", "{view:?}");
    }
}

/// RFC-087 §8.5, what the focus script is told: the map asks for focus after the strip
/// showed it, and not when it was shown otherwise, was never hidden, or is shown again
/// later by another route.
#[test]
fn only_the_strip_makes_the_map_ask_for_focus() {
    let asks = |dom: &VirtualDom| -> bool {
        let all = elements_in(dom);
        let claims: Vec<&Rendered> = all
            .iter()
            .filter(|e| e.attr("data-focus-claim").is_some())
            .collect();
        // On the pane, which is added only when the map is shown; never on the tree.
        assert!(claims.iter().all(|e| e.tag == "aside"), "{claims:?}");
        !claims.is_empty()
    };
    for view in VIEWS.into_iter().filter(|v| *v != View::Welcome) {
        let mut dom = mounted(view, Locale::En, true);
        assert!(!asks(&dom), "{view:?}: at start");
        press(&mut dom);
        press(&mut dom);
        assert!(!asks(&dom), "{view:?}: shown by Quick Actions");
        press(&mut dom);
        press_strip(&mut dom);
        assert!(asks(&dom), "{view:?}: shown by the strip");
        press(&mut dom);
        press(&mut dom);
        assert!(!asks(&dom), "{view:?}: hidden, then shown by Quick Actions");
    }
    // Where focus goes: the tree, which scrolls to its selected row.
    let all = elements_in(&mounted(View::Focus, Locale::En, true));
    let targets: Vec<&Rendered> = all
        .iter()
        .filter(|e| e.attr("data-focus-claim-target").is_some())
        .collect();
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].attr("class"), Some("document-map-tree"));
    assert_eq!(targets[0].attr("tabindex"), Some("0"));
    assert_eq!(
        targets[0].attr("data-focus-reveal"),
        Some(".dx-swdir-row--selected")
    );
    assert!(all.iter().any(|e| {
        e.attr("class")
            .is_some_and(|c| c.contains("dx-swdir-row--selected"))
    }));
    let script = crate::source_scan::source_of(include_str!("focus.rs"));
    assert!(script.contains("if (node.matches('[data-focus-claim]')) claim(node);"));
    assert!(script.contains("node.querySelectorAll('[data-focus-claim]').forEach(claim);"));
    assert!(script.contains("el.querySelector('[data-focus-claim-target]')"));
    assert!(script.contains("target.getAttribute('data-focus-reveal')"));
}

fn map_code() -> String {
    production_code(&crate::source_scan::source_of(include_str!(
        "document_map_pane.rs"
    )))
    .iter()
    .map(|(_, l)| format!("{}\n", l.trim()))
    .collect()
}

/// What these tests do not click: the strip claims focus and toggles, "« Hide" only
/// toggles. Neither handles keys of its own (`overview_keys_tests` presses Enter on both).
#[test]
fn the_two_buttons_are_wired_to_the_toggle() {
    let code = map_code();
    let button = |class: &str| {
        code.split(&format!("class: \"{class}\",\n"))
            .nth(1)
            .unwrap_or_else(|| panic!("{class}"))
            .split("IconMark {")
            .next()
            .unwrap()
            .to_string()
    };
    let strip = button("map-strip");
    // The strip claims focus; in a wide window it toggles, in a narrow one it opens the panel (which is never remembered).
    assert!(
        strip.contains("focus_claim.set(true);\nif narrow {\non_open_from_strip.call(());\n} else {\non_toggle.call(());\n}"),
        "{strip}"
    );
    let hide = button("document-map-hide");
    assert!(hide.contains("on_toggle.call(());"), "{hide}");
    assert!(!hide.contains("focus_claim"), "{hide}");
    for words in [strip, hide] {
        assert!(!words.contains("onkeydown"), "{words}");
    }
}

// ── The caret's slot (§8, finding 2) ────────────────────────────────────────

fn branches_and_leaves() -> Element {
    let session = use_signal(|| {
        let source = "# Branch\n\n## Child\n\ntext\n\n# Leaf\n\ntext\n";
        let mut s = EditorSession::open_detected(
            source.to_string(),
            None,
            FileTextProfile::detect(source, false),
            DocumentFormat::Markdown,
        )
        .unwrap();
        s.settle_on_open();
        s
    });
    rsx! {
        DocumentMapPane {
            session,
            locale: use_signal(|| Locale::En),
            draft: use_signal(String::new),
            status: use_signal(String::new),
            request: use_signal(|| None),
            visible: true,
            on_toggle: move |()| {},
            focus_claim: use_signal(|| false),
        }
    }
}

/// Every row has the caret's slot, one of them: with a caret for a row with children,
/// empty and hidden from assistive technology for a leaf.
#[test]
fn every_row_has_the_carets_slot() {
    let all = elements_of_settled(branches_and_leaves);
    let rows = all
        .iter()
        .filter(|e| {
            e.attr("class")
                .is_some_and(|c| c.split_whitespace().any(|c| c == "dx-swdir-row"))
        })
        .count();
    let carets = with_class(&all, "dx-swdir-caret");
    assert_eq!(carets.len(), rows);
    let (leaves, branches): (Vec<&Rendered>, Vec<&Rendered>) =
        carets.into_iter().partition(|c| c.text.is_empty());
    assert!(
        !leaves.is_empty() && !branches.is_empty(),
        "both kinds are mounted"
    );
    for leaf in leaves {
        assert_eq!(leaf.attr("aria-hidden"), Some("true"));
    }
    for branch in branches {
        assert!(matches!(branch.text.as_str(), "▸" | "▾"), "{branch:?}");
        assert_eq!(branch.attr("aria-hidden"), None);
    }
    // The leaf's slot has no handler: a click there is a click on the row.
    assert!(
        map_code()
            .contains("} else {\nspan { class: \"dx-swdir-caret\", \"aria-hidden\": \"true\" }\n}")
    );
}

/// One width for the slot, whatever is in it: that is what lines the labels up.
#[test]
fn the_carets_slot_has_one_fixed_width() {
    let css = include_str!("../../app/assets/style.css").replace("\r\n", "\n");
    assert!(css.contains(
        "\n.dx-swdir-caret {\n  display: inline-block;\n  width: 1rem;\n  flex-shrink: 0;\n  text-align: center;\n}\n"
    ));
    assert_eq!(
        css.matches(".dx-swdir-caret").count(),
        1,
        "no rule overrides it"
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
            // Hide, then show as the strip does.
            if press_no == 1 {
                press(&mut dom);
            } else {
                press_strip(&mut dom);
            }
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
            situation: omriss_ui::Situation::of(&omriss_ui::EditorSession::open("# One\n".to_string(), None).unwrap(), false),
            search_open: false,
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
    let listed = listed_commands();
    let command: Vec<_> = listed
        .iter()
        .filter(|c| c.command == TOGGLE_DOCUMENT_MAP)
        .collect();
    assert_eq!(command.len(), 1);
    assert_eq!(
        shortcut_label(TOGGLE_DOCUMENT_MAP, Platform::Other).as_deref(),
        Some("F9"),
        "the key RFC-081 §12.1 decided"
    );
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
    let text = crate::source_scan::read_source(path);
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
    assert!(app.contains("initial_store.settings().document_map_visible"));
    assert!(
        app.contains("DocumentMapPane {\nsession, locale, draft, status,\nrequest: structure_request,\nvisible: *map_shown.read(),\nnarrow: *narrow.read(),\nstrip_take: *strip_take.read(),"),
        "the map is always mounted and told whether to show (and whether it is a panel)"
    );
    assert!(
        app.contains("on_toggle: move |()| run.call(Command::ToggleDocumentMap),\nfocus_claim: map_focus_claim,\n}"),
        "the map is always mounted and told whether to show"
    );
    // The body's classes are one function of the window (narrow or not), the panel and the saved choice (RFC-080 §15.1 item 3).
    assert!(
        app.contains("class: body_class(*narrow.read(), *map_panel.read(), *map_visible.read()),")
    );
    assert!(app.contains(r#"(false, _, true) => "body","#));
    assert!(app.contains(r#"(false, _, false) => "body map-hidden","#));
    let dispatch = shell_code("dispatch.rs");
    assert!(dispatch.contains("Command::ToggleDocumentMap => toggle_document_map(ctx),"));
    let toggle = dispatch
        .split("fn toggle_document_map(")
        .nth(1)
        .expect("the one toggle");
    // Up to the next function (the lines are trimmed, so braces do not say where it ends).
    let toggle = toggle.split("\npub(crate) fn ").next().unwrap();
    assert!(
        toggle.contains("change_settings(ctx, SettingChange::DocumentMap(visible));"),
        "the choice is remembered, through the one writer (RFC-083 §10.5)"
    );
    assert!(toggle.contains("document_open()"), "no map, no change");
}

/// RFC-087 §6.6: the column is capped only while the map is hidden, in `em`.
#[test]
fn the_column_has_a_maximum_in_em_only_while_the_map_is_hidden() {
    let css = include_str!("../../app/assets/style.css").replace("\r\n", "\n");
    assert!(css.contains(
        ".body.map-hidden > main { padding-inline: max(1.375rem, calc((100% - 56em) / 2)); }"
    ));
    // A button's word is never broken (§7.5); where the toolbar's rules do not hold it keeps `wrap` as a net (RFC-080 §15.1).
    assert!(css.contains(".toolbar { flex-wrap: wrap; container: toolbar / inline-size; }"));
    assert!(css.contains(".toolbar button { white-space: nowrap; }"));
}

/// RFC-087 §8.2: the strip is as tall as the body, because the body is a row that
/// stretches and the strip says nothing about its own height; and it never shrinks.
#[test]
fn the_strip_stands_the_full_height_of_the_body() {
    let css = include_str!("../../app/assets/style.css").replace("\r\n", "\n");
    assert!(css.contains("\n.body { display: flex; flex: 1; min-height: 0; }\n"));
    let strip = css
        .split("\n.map-strip {\n")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("the strip's rule");
    assert!(strip.contains("flex-shrink: 0;"));
    assert!(
        !strip.contains("height") && !strip.contains("align-self"),
        "{strip}"
    );
}
