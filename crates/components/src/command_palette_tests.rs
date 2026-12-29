//! RFC-081 §8.1, §8.4, §8.8: what Quick Actions lists, what each row hands to the dispatcher,
//! and the keys it shows.
//!
//! A row is clicked and the command it sends is read: a row whose words say Back and whose
//! command is another is what the string ids could never rule out.

use std::cell::RefCell;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{
    Command, CommandSpec, Platform, Situation, TOOLBAR_COMMANDS, all_labels, command_icon,
    document_map_title_key, listed_commands, shortcut_label, toolbar_first,
};

use crate::command_palette::{CommandPalette, PaletteStart};
use crate::test_keys::{click, settle};
use crate::test_texts::elements_in;

thread_local! {
    static CHOSEN: RefCell<Vec<Command>> = const { RefCell::new(Vec::new()) };
    static SITUATION: std::cell::Cell<Situation> = const { std::cell::Cell::new(EVERYTHING_CAN_RUN) };
    static START: std::cell::Cell<PaletteStart> = const { std::cell::Cell::new(PaletteStart::Actions) };
    static MAP_VISIBLE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    static PART: std::cell::Cell<Option<omriss_ui::Part>> = const { std::cell::Cell::new(None) };
}

/// A situation in which every command can run: a section is open, and every step has somewhere to go.
const EVERYTHING_CAN_RUN: Situation = Situation {
    document_open: true,
    focused: true,
    raw: false,
    can_undo: true,
    can_redo: true,
    can_go_back: true,
    can_go_forward: true,
    can_larger_text: true,
    can_smaller_text: true,
    can_normal_text: true,
};

/// The welcome page: no document is open and nothing has been done.
const WELCOME: Situation = Situation {
    document_open: false,
    focused: false,
    raw: false,
    can_undo: false,
    can_redo: false,
    can_go_back: false,
    can_go_forward: false,
    can_larger_text: true,
    can_smaller_text: true,
    can_normal_text: true,
};

fn palette() -> Element {
    rsx! {
        CommandPalette {
            locale: use_signal(|| Locale::En),
            map_visible: MAP_VISIBLE.with(std::cell::Cell::get),
            situation: SITUATION.with(std::cell::Cell::get),
            search_open: false,
            part: PART.with(std::cell::Cell::get),
            start: START.with(std::cell::Cell::get),
            on_close: move |()| {},
            on_execute: move |command| CHOSEN.with(|c| c.borrow_mut().push(command)),
        }
    }
}

/// The commands in the order the rows stand with nothing typed: the toolbar's first (RFC-080 §15.1 item 2).
fn listed_in_rows() -> Vec<CommandSpec> {
    toolbar_first(&listed_commands())
}

fn rows(dom: &VirtualDom) -> Vec<crate::test_texts::Rendered> {
    elements_in(dom)
        .into_iter()
        .filter(|e| {
            e.tag == "button" && e.attr("class").is_some_and(|c| c.contains("palette-item"))
        })
        .collect()
}

fn mounted() -> VirtualDom {
    mounted_in(EVERYTHING_CAN_RUN, PaletteStart::Actions)
}

fn mounted_in(situation: Situation, start: PaletteStart) -> VirtualDom {
    PART.with(|p| p.set(None));
    mounted_with_part(situation, start, None)
}

fn mounted_with_part(
    situation: Situation,
    start: PaletteStart,
    part: Option<omriss_ui::Part>,
) -> VirtualDom {
    PART.with(|p| p.set(part));
    SITUATION.with(|s| s.set(situation));
    START.with(|s| s.set(start));
    let mut dom = VirtualDom::new(palette);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    settle(&mut dom);
    dom
}

#[test]
fn each_row_hands_the_dispatcher_the_command_its_words_name() {
    CHOSEN.with(|c| c.borrow_mut().clear());
    let mut dom = mounted();
    let listed = listed_in_rows();
    let shown = rows(&dom);
    assert_eq!(shown.len(), listed.len(), "one row for each listed command");
    for (row, spec) in shown.iter().zip(&listed) {
        let words = if spec.command == Command::ToggleDocumentMap {
            t(Locale::En, document_map_title_key(true))
        } else {
            t(Locale::En, spec.title_key)
        };
        assert!(row.text.contains(words), "{} is not {words}", row.text);
        // "All keyboard shortcuts" is a view of Quick Actions itself: it hands the dispatcher nothing.
        if spec.command == Command::KeyboardShortcuts {
            continue;
        }
        let before = CHOSEN.with(|c| c.borrow().len());
        click(&mut dom, row.id.expect("a row has a listener"));
        let chosen = CHOSEN.with(|c| c.borrow().clone());
        assert_eq!(chosen.len(), before + 1, "{words}: nothing was chosen");
        assert_eq!(chosen[before], spec.command, "{words}");
    }
}

/// RFC-080 §5.4a.2: Quick Actions shows the same pictures as the buttons, from the one table. Every row keeps the room
/// for a picture (so the titles stand in a line), and a row has the picture of its command, before its title, or none
/// where the table says none.
#[test]
fn each_row_has_the_picture_of_its_button_or_the_room_for_one() {
    let dom = mounted();
    let all = elements_in(&dom);
    let mut with_a_picture = 0;
    for (row, spec) in rows(&dom).iter().zip(listed_in_rows()) {
        let at = all
            .iter()
            .position(|e| e.id.is_some() && e.id == row.id)
            .expect("the row");
        let slot = &all[at + 1];
        assert_eq!(
            slot.attr("class"),
            Some("icon-slot"),
            "{}: the room for a picture comes first",
            spec.id
        );
        let next = all.get(at + 2);
        match command_icon(spec.command, true) {
            Some(icon) => {
                with_a_picture += 1;
                assert_eq!(next.map(|e| e.tag.as_str()), Some("svg"), "{}", spec.id);
                assert_eq!(all[at + 3].attr("d"), Some(icon.path_data()), "{}", spec.id);
            }
            None => assert_ne!(
                next.map(|e| e.tag.as_str()),
                Some("svg"),
                "{} has none in the table",
                spec.id
            ),
        }
    }
    assert_eq!(
        with_a_picture, 10,
        "Open, Save, Undo, Redo, Up, Plain File Text, Preview, the Document Map, Search and Settings"
    );
}

/// The Document Map's row says what it will do (Show, when the map is hidden), and its picture says the same: the
/// strip's, not the hide button's.
#[test]
fn the_document_maps_row_has_the_picture_of_what_it_will_do() {
    MAP_VISIBLE.with(|m| m.set(false));
    let dom = mounted();
    MAP_VISIBLE.with(|m| m.set(true));
    let all = elements_in(&dom);
    let at = rows(&dom)
        .iter()
        .zip(listed_in_rows())
        .find(|(_, spec)| spec.command == Command::ToggleDocumentMap)
        .map(|(row, _)| {
            all.iter()
                .position(|e| e.id.is_some() && e.id == row.id)
                .unwrap()
        })
        .expect("the row");
    assert_eq!(all[at + 2].tag, "svg");
    assert_eq!(
        all[at + 3].attr("d"),
        Some(omriss_ui::Icon::PanelLeftExpand.path_data())
    );
}

/// §8.8: the keys the rows show are derived from the table, and Quick Actions itself is not a row.
#[test]
fn the_rows_show_the_keys_the_table_has_and_quick_actions_is_not_one() {
    let dom = mounted();
    for (row, spec) in rows(&dom).iter().zip(listed_in_rows()) {
        match shortcut_label(spec.command, Platform::current()) {
            Some(label) => assert!(row.text.contains(&label), "{}: {label}", row.text),
            None => assert!(
                !row.text.contains("Ctrl") && !row.text.contains("Alt+"),
                "{} shows a key it does not have",
                row.text
            ),
        }
        assert_ne!(spec.command, Command::QuickActions);
    }
}

/// RFC-081 §8.7: Enter that confirms an input method's conversion, and Esc that cancels it, are
/// the input method's: Quick Actions runs and closes nothing.
#[test]
fn while_an_input_method_composes_quick_actions_runs_and_closes_nothing() {
    CHOSEN.with(|c| c.borrow_mut().clear());
    let mut dom = mounted();
    let overlay = elements_in(&dom)
        .into_iter()
        .find(|e| {
            e.attr("class")
                .is_some_and(|c| c.contains("palette-overlay"))
        })
        .and_then(|e| e.id)
        .expect("the overlay listens for keys");
    for code in [keyboard_types::Code::Enter, keyboard_types::Code::Escape] {
        crate::test_keys::send_composing(
            &mut dom,
            overlay,
            code,
            keyboard_types::Modifiers::empty(),
        );
    }
    assert!(CHOSEN.with(|c| c.borrow().is_empty()), "a command ran");
    // The same Enter, not composing, runs the first row.
    crate::test_keys::press(&mut dom, overlay, keyboard_types::Code::Enter);
    assert_eq!(CHOSEN.with(|c| c.borrow().clone()), [Command::Open]);
}

// ── RFC-081 §3.3, §3.3a, §11.1.6, §11.1.7 ────────────────────────────────────────────────

/// Each entry says what it does, in a line of its own, and its keys.
#[test]
fn each_row_has_its_title_a_line_saying_what_it_does_and_its_keys() {
    let dom = mounted();
    let shown = rows(&dom);
    for (row, spec) in shown.iter().zip(listed_in_rows()) {
        let description = t(Locale::En, spec.description_key);
        assert!(
            row.text.contains(description),
            "{}: {description}",
            row.text
        );
    }
    let save = shown
        .iter()
        .find(|r| r.text.contains("Ctrl+S"))
        .expect("Save");
    assert!(
        save.text.contains("Save the document to its file."),
        "{}",
        save.text
    );
}

/// An action that cannot run now is shown, disabled, with the reason: never absent, and never silent.
#[test]
fn what_cannot_run_now_is_listed_disabled_with_its_reason_and_chooses_nothing() {
    CHOSEN.with(|c| c.borrow_mut().clear());
    let mut dom = mounted_in(WELCOME, PaletteStart::Actions);
    let shown = rows(&dom);
    assert_eq!(shown.len(), listed_commands().len(), "none is left out");
    let search = shown
        .iter()
        .find(|r| r.text.contains("Look for words"))
        .expect("Search is listed with no document open");
    assert_eq!(search.attr("aria-disabled"), Some("true"));
    assert!(
        search.text.contains("Open a file first."),
        "{}",
        search.text
    );
    click(&mut dom, search.id.expect("a listener"));
    assert!(
        CHOSEN.with(|c| c.borrow().is_empty()),
        "a disabled row chose a command"
    );
    // And what can run is not marked.
    let open = shown
        .iter()
        .find(|r| r.text.contains("Choose a Markdown"))
        .expect("Open");
    assert_eq!(open.attr("aria-disabled"), None);
    click(&mut dom, open.id.expect("a listener"));
    assert_eq!(CHOSEN.with(|c| c.borrow().clone()), [Command::Open]);
}

/// Every disabled row says why, in words, in both languages (the reason is the dispatcher's own check).
#[test]
fn every_disabled_row_has_a_reason() {
    let dom = mounted_in(WELCOME, PaletteStart::Actions);
    let disabled: Vec<_> = rows(&dom)
        .into_iter()
        .filter(|r| r.attr("aria-disabled") == Some("true"))
        .collect();
    assert!(disabled.len() >= 6, "{}", disabled.len());
    for row in &disabled {
        assert!(
            row.text.contains("first.")
                || row.text.contains("nothing to")
                || row.text.contains("no earlier")
                || row.text.contains("no later")
                || row.text.contains("Open a section"),
            "{}",
            row.text
        );
    }
}

fn texts(dom: &VirtualDom) -> String {
    elements_in(dom)
        .iter()
        .map(|e| e.text.clone())
        .collect::<Vec<_>>()
        .join(" | ")
}

/// With nothing typed the entries sit under their area's name.
#[test]
fn with_nothing_typed_the_entries_are_grouped_by_area() {
    let dom = mounted();
    let headings: Vec<_> = elements_in(&dom)
        .into_iter()
        .filter(|e| e.tag == "h3" && e.attr("class") == Some("palette-group"))
        .map(|e| e.text)
        .collect();
    // The toolbar's commands are the first group (and are not also under their areas, so "Edit" and "Search", whose
    // commands are all on the toolbar, have none left).
    assert_eq!(
        headings.first().map(String::as_str),
        Some("Toolbar"),
        "{headings:?}"
    );
    for want in [
        "File",
        "Moving around",
        "View",
        "The application",
        "Keys here",
    ] {
        assert!(headings.iter().any(|h| h == want), "{want} in {headings:?}");
    }
}

/// RFC-080 §15.1 item 2: the first group is "Toolbar", with every toolbar command in the toolbar's order, always: the
/// same rows in the same order whichever buttons have left the toolbar (the list does not know which have), and nothing
/// else before them.
#[test]
fn the_first_group_is_the_toolbar_with_every_toolbar_command_in_its_order() {
    for situation in [EVERYTHING_CAN_RUN, WELCOME] {
        let dom = mounted_in(situation, PaletteStart::Actions);
        let shown = rows(&dom);
        let words: Vec<String> = TOOLBAR_COMMANDS
            .iter()
            .map(|c| t(Locale::En, c.spec().title_key).to_string())
            .collect();
        assert!(shown.len() > words.len());
        for (row, word) in shown.iter().zip(&words) {
            assert!(
                row.text.starts_with(word.as_str()),
                "{} is not {word}",
                row.text
            );
        }
        // Each is listed once: one row for each listed command, and the ten are the first ten.
        assert_eq!(shown.len(), listed_commands().len());
        // The heading is before the first row.
        let all = elements_in(&dom);
        let heading = all
            .iter()
            .position(|e| e.tag == "h3" && e.attr("class") == Some("palette-group"))
            .expect("a heading");
        assert_eq!(all[heading].text, "Toolbar");
        let first_row = all
            .iter()
            .position(|e| e.id.is_some() && e.id == shown[0].id)
            .expect("the first row");
        assert!(heading < first_row);
    }
}

/// "Keys here" is information: a heading and a list with no option or button role, whose rows are the keys of
/// where the user was, and the contract of Undo.
#[test]
fn keys_here_is_a_list_of_information_and_not_of_actions() {
    let dom = mounted();
    let all = elements_in(&dom);
    let section = all
        .iter()
        .position(|e| e.tag == "section" && e.attr("class") == Some("palette-keys-here"))
        .expect("a Keys here section");
    let list = all[section..]
        .iter()
        .find(|e| e.tag == "ul")
        .expect("a list under the heading");
    assert_eq!(list.attr("role"), Some("list"));
    assert!(
        all[section..]
            .iter()
            .all(|e| e.attr("role") != Some("option"))
    );
    assert!(
        all[section..].iter().all(|e| e.tag != "button"),
        "a key listed as information is not a control"
    );
    let words = texts(&dom);
    assert!(words.contains("The Writing Area"), "{words}");
    assert!(
        words.contains("Everywhere") && words.contains("not yet applied"),
        "{words}"
    );
}

/// RFC-081 §13 item 4: "Keys here" lists the part of the window focus was in as Quick Actions opened, and not the
/// window's mode. The map is shown in all of these; only focus in the map lists its keys.
#[test]
fn keys_here_are_the_keys_of_the_part_focus_was_in_and_not_of_the_view() {
    use omriss_ui::Part;
    MAP_VISIBLE.with(|m| m.set(true));
    for (part, writing, map) in [
        (Some(Part::Writing), true, false),
        (None, true, false),
        (Some(Part::Map), false, true),
        (Some(Part::Toolbar), false, false),
        (Some(Part::Preview), false, false),
    ] {
        let dom = mounted_with_part(EVERYTHING_CAN_RUN, PaletteStart::KeysHere, part);
        let words = texts(&dom);
        assert_eq!(
            words.contains("The Writing Area"),
            writing,
            "{part:?}: {words}"
        );
        assert_eq!(words.contains("The Document Map"), map, "{part:?}: {words}");
        assert!(words.contains("Everywhere"), "{part:?}: {words}");
    }
}

/// What the keys are "here" depends on where the user was.
#[test]
fn keys_here_follow_the_place() {
    let dom = mounted_in(
        Situation {
            focused: false,
            ..EVERYTHING_CAN_RUN
        },
        PaletteStart::Actions,
    );
    let words = texts(&dom);
    assert!(
        words.contains("The overview") && words.contains("Choose a card"),
        "{words}"
    );
    assert!(!words.contains("The Writing Area"), "{words}");
    let dom = mounted_in(
        Situation {
            raw: true,
            ..EVERYTHING_CAN_RUN
        },
        PaletteStart::Actions,
    );
    assert!(texts(&dom).contains("Leave the plain file text"));
}

/// Its own keys are written in a footer, from the table.
#[test]
fn the_footer_says_its_own_keys() {
    let dom = mounted();
    let footer = elements_in(&dom)
        .into_iter()
        .find(|e| e.attr("class") == Some("palette-footer"))
        .expect("a footer");
    assert!(
        footer.text.contains("Enter run") && footer.text.contains("Esc close"),
        "{}",
        footer.text
    );
    assert!(footer.text.contains("Ctrl+P"), "{}", footer.text);
}

/// "All keyboard shortcuts" is every key, grouped by where it works.
#[test]
fn all_keyboard_shortcuts_lists_every_key_by_area() {
    let dom = mounted_in(EVERYTHING_CAN_RUN, PaletteStart::AllKeys);
    let words = texts(&dom);
    for want in [
        "All keyboard shortcuts",
        "Ctrl+S",
        "Ctrl+Shift+S",
        "Alt+\u{2190}",
        "Ctrl+P",
        "The overview",
        "The Document Map",
        "The Writing Area",
        "The plain file text",
        "The search panel",
        "Everywhere",
    ] {
        assert!(words.contains(want), "{want} in {words}");
    }
    assert!(
        rows(&dom).is_empty(),
        "the action rows are not shown with the keys"
    );
}

/// Choosing "All keyboard shortcuts" in the list shows the keys, without leaving Quick Actions.
#[test]
fn choosing_all_keyboard_shortcuts_shows_the_keys_in_place() {
    CHOSEN.with(|c| c.borrow_mut().clear());
    let mut dom = mounted();
    let row = rows(&dom)
        .into_iter()
        .find(|r| r.text.contains("See every keyboard shortcut"))
        .expect("the row");
    click(&mut dom, row.id.expect("a listener"));
    assert!(
        CHOSEN.with(|c| c.borrow().is_empty()),
        "the page was asked to do something"
    );
    assert!(texts(&dom).contains("Everywhere"));
    assert!(rows(&dom).is_empty());
}

/// A command with two keys shows both (Redo has Ctrl+Y and Ctrl+Shift+Z), each as written in the table.
#[test]
fn a_row_shows_every_key_its_command_has() {
    let dom = mounted();
    let redo = rows(&dom)
        .into_iter()
        .find(|r| r.text.contains("Redo"))
        .expect("Redo");
    let labels = all_labels(Command::Redo, Platform::current());
    assert!(labels.len() >= 2, "{labels:?}");
    for label in labels {
        assert!(redo.text.contains(&label), "{}: {label}", redo.text);
    }
}

/// "Go to ..." and the text size are always listed, with words, and the steps past the ends are disabled with the
/// reason (RFC-081 §11.1.4, §12.1).
#[test]
fn the_ways_between_the_areas_and_the_text_sizes_are_always_listed() {
    let dom = mounted();
    let shown: String = rows(&dom).iter().map(|r| format!("{}\n", r.text)).collect();
    for want in [
        "Go to the toolbar",
        "Go to the Document Map",
        "Go to the Writing Area",
        "Next area",
        "Previous area",
        "Larger text",
        "Smaller text",
        "Normal text size",
        "F6",
        "Ctrl++",
    ] {
        assert!(shown.contains(want), "{want} in {shown}");
    }
}
