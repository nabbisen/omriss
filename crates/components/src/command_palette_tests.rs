//! RFC-081 §8.1, §8.4, §8.8: what Quick Actions lists, what each row hands to the dispatcher,
//! and the keys it shows.
//!
//! A row is clicked and the command it sends is read: a row whose words say Back and whose
//! command is another is what the string ids could never rule out.

use std::cell::RefCell;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{Command, Platform, document_map_title_key, listed_commands, shortcut_label};

use crate::command_palette::CommandPalette;
use crate::test_keys::{click, settle};
use crate::test_texts::elements_in;

thread_local! {
    static CHOSEN: RefCell<Vec<Command>> = const { RefCell::new(Vec::new()) };
}

fn palette() -> Element {
    rsx! {
        CommandPalette {
            locale: use_signal(|| Locale::En),
            map_visible: true,
            on_close: move |()| {},
            on_execute: move |command| CHOSEN.with(|c| c.borrow_mut().push(command)),
        }
    }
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
    let listed = listed_commands();
    let shown = rows(&dom);
    assert_eq!(shown.len(), listed.len(), "one row for each listed command");
    for (row, spec) in shown.iter().zip(&listed) {
        let words = if spec.command == Command::ToggleDocumentMap {
            t(Locale::En, document_map_title_key(true))
        } else {
            t(Locale::En, spec.title_key)
        };
        assert!(row.text.contains(words), "{} is not {words}", row.text);
        let before = CHOSEN.with(|c| c.borrow().len());
        click(&mut dom, row.id.expect("a row has a listener"));
        let chosen = CHOSEN.with(|c| c.borrow().clone());
        assert_eq!(chosen.len(), before + 1, "{words}: nothing was chosen");
        assert_eq!(chosen[before], spec.command, "{words}");
    }
}

/// §8.8: the keys the rows show are derived from the table, and Quick Actions itself is not a row.
#[test]
fn the_rows_show_the_keys_the_table_has_and_quick_actions_is_not_one() {
    let dom = mounted();
    for (row, spec) in rows(&dom).iter().zip(listed_commands()) {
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
