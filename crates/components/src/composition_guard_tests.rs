//! RFC-081 §9.3: no text field acts on an input method's Enter or Esc.
//!
//! While an input method composes, Enter confirms the conversion and Esc cancels it: the everyday
//! case in Japanese. Every handler that acts on Enter or Esc asks [`crate::input_method_has_the_key`]
//! first. This finds any handler in the UI layer that matches Enter or Esc without asking.

use crate::source_scan::{
    display_path, production_code, read_source, ui_layer_files, ui_layer_roots,
};

const MATCHES: &[&str] = &["Code::Enter", "Code::Escape", "Key::Enter", "Key::Escape"];
const GUARD: &str = "input_method_has_the_key(";

/// Files whose Enter and Esc are a tree's, a card's or a menu's, with no text field in them: there is no
/// input method to yield to. Each is checked to hold no `input` or `textarea`.
const NOT_FIELDS: &[(&str, &str)] = &[
    ("overview_pane.rs", "Enter opens a card"),
    (
        "document_map_pane.rs",
        "the tree's rows and their menu button",
    ),
    ("row_menu.rs", "a menu's items"),
    (
        "toolbar.rs",
        "Esc closes the language pop-over, which holds a list, not a field",
    ),
    ("test_keys.rs", "the test stand-in for a key event"),
];

fn is_exempt(path: &str) -> bool {
    NOT_FIELDS.iter().any(|(name, _)| path.ends_with(name))
}

/// `(place, guarded)` for each line that matches Enter or Esc in production code of `files`.
fn handlers(text: &str, place: &str) -> Vec<(String, bool)> {
    let lines = production_code(text);
    let mut out = Vec::new();
    for (at, (number, line)) in lines.iter().enumerate() {
        if !MATCHES.iter().any(|m| line.contains(m)) {
            continue;
        }
        // The handler it is in: from the nearest `onkeydown` above it.
        let start = lines[..=at]
            .iter()
            .rposition(|(_, l)| l.contains("onkeydown") || l.contains("on_keydown"));
        let guarded = start.is_some_and(|s| lines[s..=at].iter().any(|(_, l)| l.contains(GUARD)));
        out.push((format!("{place}:{number}"), guarded));
    }
    out
}

#[test]
fn every_handler_that_acts_on_enter_or_esc_asks_the_composition_guard_first() {
    let mut unguarded = Vec::new();
    let mut guarded = 0;
    let mut scanned = 0;
    for path in ui_layer_files() {
        scanned += 1;
        let shown = path.display().to_string();
        if is_exempt(&shown) {
            continue;
        }
        let text = read_source(&path);
        let root = ui_layer_roots()
            .into_iter()
            .find(|r| path.starts_with(r))
            .unwrap_or_default();
        for (place, ok) in handlers(&text, &display_path(&root, &path)) {
            if ok {
                guarded += 1;
            } else {
                unguarded.push(place);
            }
        }
    }
    assert!(scanned > 60, "scan looks wrong: {scanned} files");
    assert!(
        guarded >= 3,
        "the scan did not find the guarded handlers it must: {guarded}"
    );
    assert!(
        unguarded.is_empty(),
        "a handler acts on Enter or Esc and does not ask `input_method_has_the_key` first (RFC-081 §9.3):\n{}",
        unguarded.join("\n")
    );
}

/// The files exempt from the rule hold no text field: if one gains one, it is decided on.
#[test]
fn the_files_exempt_from_the_guard_have_no_text_field() {
    let mut seen = 0;
    for path in ui_layer_files() {
        let shown = path.display().to_string();
        if !is_exempt(&shown) || shown.ends_with("test_keys.rs") {
            continue;
        }
        seen += 1;
        for (number, line) in production_code(&read_source(&path)) {
            let open = line.trim();
            assert!(
                open != "input {" && open != "textarea {",
                "{shown}:{number}: a text field in a file exempt from the composition guard"
            );
        }
    }
    assert!(seen >= 3, "the exempt files were not found: {seen}");
}

/// The scan itself: a handler without the guard is found, one with it is not.
#[test]
fn the_scan_finds_an_unguarded_handler_and_passes_a_guarded_one() {
    let bad = "input {\n    onkeydown: move |evt| {\n        match evt.data().code() {\n            Code::Enter => go(),\n            _ => {}\n        }\n    },\n}\n";
    assert_eq!(handlers(bad, "x.rs"), vec![("x.rs:4".to_string(), false)]);
    let good = "input {\n    onkeydown: move |evt| {\n        if crate::input_method_has_the_key(&evt.data()) { return; }\n        match evt.key() {\n            Key::Escape => close(),\n            _ => {}\n        }\n    },\n}\n";
    assert_eq!(handlers(good, "y.rs"), vec![("y.rs:5".to_string(), true)]);
    // A match with no handler above it is not guarded.
    assert_eq!(
        handlers("fn k() { Key::Enter => 1 }\n", "z.rs"),
        vec![("z.rs:1".to_string(), false)]
    );
}

// ── The section-title dialog, as a user of Japanese meets it ─────────────────────────────

mod section_title_dialog {
    use std::cell::RefCell;

    use dioxus::prelude::*;
    use keyboard_types::{Code, Modifiers};
    use omriss_ui::i18n::Locale;

    use crate::test_keys::{press, send_composing, settle};
    use crate::test_texts::elements_in;
    use crate::{SectionTitleAction, SectionTitleChoice, SectionTitleDialog};

    thread_local! {
        static CHOSEN: RefCell<Vec<SectionTitleChoice>> = const { RefCell::new(Vec::new()) };
    }

    fn host() -> Element {
        rsx! {
            SectionTitleDialog {
                locale: use_signal(Locale::default),
                action: SectionTitleAction::Rename,
                initial_title: "Notes".to_string(),
                on_choice: |c| CHOSEN.with(|v| v.borrow_mut().push(c)),
            }
        }
    }

    fn mounted() -> (VirtualDom, dioxus::dioxus_core::ElementId) {
        CHOSEN.with(|v| v.borrow_mut().clear());
        let mut dom = VirtualDom::new(host);
        dom.rebuild_in_place();
        settle(&mut dom);
        let field = elements_in(&dom)
            .into_iter()
            .find(|e| e.tag == "input")
            .and_then(|e| e.id)
            .expect("the title field listens for keys");
        (dom, field)
    }

    /// The Enter that confirms a conversion must not confirm the dialog, nor the Esc that cancels one
    /// cancel it: the input method's keys.
    #[test]
    fn the_enter_and_esc_of_an_input_method_neither_confirm_nor_cancel_the_dialog() {
        let (mut dom, field) = mounted();
        for code in [Code::Enter, Code::Escape] {
            send_composing(&mut dom, field, code, Modifiers::empty());
        }
        assert!(
            CHOSEN.with(|v| v.borrow().is_empty()),
            "the dialog acted on an input method's key: {:?}",
            CHOSEN.with(|v| v.borrow().clone())
        );
    }

    #[test]
    fn the_same_keys_when_nothing_composes_confirm_and_cancel() {
        let (mut dom, field) = mounted();
        press(&mut dom, field, Code::Enter);
        assert_eq!(
            CHOSEN.with(|v| v.borrow().clone()),
            vec![SectionTitleChoice::Confirm("Notes".into())]
        );
        let (mut dom, field) = mounted();
        press(&mut dom, field, Code::Escape);
        assert_eq!(
            CHOSEN.with(|v| v.borrow().clone()),
            vec![SectionTitleChoice::Cancel]
        );
    }
}
