//! RFC-080 §5.4a, as rendered: an icon is inline SVG in `currentColor`, hidden from a screen reader, never focusable,
//! and first in the button, before its word.

use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{Command, EditorSession, Icon, Spot, icon_of};

use super::{IconMark, IconSlot};
use crate::test_texts::elements_of_settled;
use crate::toolbar::Toolbar;

#[test]
fn an_icon_is_hidden_from_a_screen_reader_and_never_takes_the_focus() {
    fn app() -> Element {
        rsx! { IconMark { icon: Some(Icon::Save) } }
    }
    let found = elements_of_settled(app);
    assert_eq!(
        found.iter().map(|e| e.tag.as_str()).collect::<Vec<_>>(),
        ["svg", "path"]
    );
    let svg = &found[0];
    assert_eq!(svg.attr("aria-hidden"), Some("true"));
    assert_eq!(svg.attr("focusable"), Some("false"));
    assert_eq!(svg.attr("fill"), Some("currentColor"));
    assert_eq!(svg.attr("viewBox"), Some("0 0 20 20"));
    assert_eq!(svg.attr("class"), Some("icon"));
    assert_eq!(found[1].attr("d"), Some(Icon::Save.path_data()));
    for banned in ["aria-label", "role", "tabindex", "style", "title"] {
        assert_eq!(svg.attr(banned), None, "an icon has {banned}");
    }
    // The path keeps no fill of its own: it takes the svg's, which is the color of the word beside it.
    assert_eq!(found[1].attr("fill"), None);
}

#[test]
fn no_icon_draws_nothing_and_a_slot_draws_the_room() {
    fn none() -> Element {
        rsx! { IconMark { icon: None } }
    }
    fn slot() -> Element {
        rsx! { IconSlot { icon: None } }
    }
    fn full() -> Element {
        rsx! { IconSlot { icon: icon_of(Spot::Command(Command::Open)) } }
    }
    assert!(elements_of_settled(none).is_empty());
    let empty = elements_of_settled(slot);
    assert_eq!(empty.len(), 1);
    assert_eq!(empty[0].attr("class"), Some("icon-slot"));
    assert_eq!(empty[0].attr("aria-hidden"), Some("true"));
    let drawn: Vec<_> = elements_of_settled(full)
        .iter()
        .map(|e| e.tag.clone())
        .collect();
    assert_eq!(drawn, ["span", "svg", "path"]);
}

fn toolbar() -> Element {
    let session = use_signal(|| {
        let mut s = EditorSession::open("# One\nbody\n".to_string(), None).unwrap();
        s.settle_on_open();
        s
    });
    let locale = use_signal(|| Locale::En);
    let draft = use_signal(String::new);
    let status = use_signal(String::new);
    let text_size = use_signal(|| omriss_ui::TextSize::NORMAL);
    rsx! {
        Toolbar {
            session, locale, text_size, draft, status,
            on_open: move |()| {},
            on_save: move |()| {},
            on_save_as: move |()| {},
            search_available: true,
            on_search: move |()| {},
            on_settings: move |()| {},
            on_open_recent: move |()| {},
            on_quick_actions: move |()| {},
        }
    }
}

/// In the toolbar, a button has its picture where the table says, **first**, then its word, and a button the table
/// gives none has no `svg` at all. The picture is never a button of its own.
#[test]
fn the_toolbars_buttons_have_the_pictures_of_the_table_before_their_words() {
    let found = elements_of_settled(toolbar);
    let en = |key: &'static str| t(Locale::En, key);
    let words = [
        (Command::Open, en("menu.file.open")),
        (Command::OpenRecent, en("menu.file.open_recent")),
        (Command::Save, en("menu.file.save")),
        (Command::SaveAs, en("menu.file.save_as")),
        (Command::Undo, en("toolbar.undo")),
        (Command::Redo, en("toolbar.redo")),
        (Command::Back, en("nav.back")),
        (Command::Forward, en("nav.forward")),
        (Command::Search, en("search.title")),
        (Command::Settings, en("menu.settings")),
        (Command::QuickActions, en("palette.title")),
    ];
    for (command, word) in words {
        let at = found
            .iter()
            .position(|e| e.tag == "button" && e.text.trim() == word.trim())
            .unwrap_or_else(|| panic!("no button says {word:?}"));
        let next_tag = found.get(at + 1).map(|e| e.tag.as_str());
        match icon_of(Spot::Command(command)) {
            Some(icon) => {
                assert_eq!(
                    next_tag,
                    Some("svg"),
                    "{command:?}: the picture is the first thing in its button"
                );
                assert_eq!(
                    found[at + 2].attr("d"),
                    Some(icon.path_data()),
                    "{command:?}"
                );
            }
            None => assert_ne!(next_tag, Some("svg"), "{command:?} has none in the table"),
        }
    }
    // Every picture in the bar is inside a button that has a word (never alone): one svg per button at most, and the
    // buttons that have one are the six the table gives one.
    let buttons_with_a_picture = found
        .windows(2)
        .filter(|w| w[0].tag == "button" && w[1].tag == "svg")
        .count();
    assert_eq!(buttons_with_a_picture, 6);
    assert_eq!(found.iter().filter(|e| e.tag == "svg").count(), 6);
}

// ── the source rules ────────────────────────────────────────────────────────

use crate::source_scan::{production_code, ui_layer_files};

/// §5.4a.4: not the Unicode glyphs used before (⌕ ⚙ ☰ ↑ « » ←): how they look depends on the installed fonts, and some
/// fonts lack them. Their characters, written either way, are in no code of the page.
#[test]
fn the_glyphs_the_icons_replace_are_in_no_code_of_the_page() {
    let glyphs = [0x2315u32, 0x2699, 0x2630, 0x2191, 0x00AB, 0x00BB, 0x2190];
    let mut found = Vec::new();
    let files = ui_layer_files();
    assert!(files.len() > 30, "the scan reads the sources");
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        for (number, line) in production_code(&text) {
            for glyph in glyphs {
                let written = format!("\\u{{{glyph:04x}}}");
                if line.contains(char::from_u32(glyph).unwrap())
                    || line.to_lowercase().contains(&written)
                {
                    found.push(format!(
                        "{}:{number}: U+{glyph:04X}: {}",
                        path.display(),
                        line.trim()
                    ));
                }
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

/// Only [`IconMark`] draws a picture: an `svg` written anywhere else would be a picture the table does not know, in
/// a color of its own, and a test could not hold it to the rules.
#[test]
fn only_the_icon_component_draws_an_svg() {
    let mut found = Vec::new();
    for path in ui_layer_files() {
        if path.file_name().is_some_and(|n| n == "icon.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (number, line) in production_code(&text) {
            if line.contains("svg {") || line.contains("<svg") {
                found.push(format!("{}:{number}: {}", path.display(), line.trim()));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

/// §5.4a.1: **never an icon alone.** Every `IconMark` stands first in a button, before the button's word, and the word
/// follows it. Read from the sources: the button above it holds no word before it, and a word is within the next lines.
#[test]
fn every_picture_is_first_in_a_button_and_has_its_word_after_it() {
    let mut uses = 0;
    let mut found = Vec::new();
    for path in ui_layer_files() {
        let text = std::fs::read_to_string(&path).unwrap();
        let lines = production_code(&text);
        for (at, (number, line)) in lines.iter().enumerate() {
            if !(line.contains("IconMark {") || line.contains("IconSlot {"))
                || path.file_name().is_some_and(|n| n == "icon.rs")
            {
                continue;
            }
            uses += 1;
            // The button this is in: the nearest line above (or this one) that opens one.
            let opens = (0..=at).rev().find(|&i| lines[i].1.contains("button {"));
            let Some(opens) = opens else {
                found.push(format!("{}:{number}: no button above it", path.display()));
                continue;
            };
            if at - opens > 24 {
                found.push(format!(
                    "{}:{number}: the button is {} lines above",
                    path.display(),
                    at - opens
                ));
            }
            // First: no word between the button's opening and the picture.
            let before: String = lines[opens..=at]
                .iter()
                .map(|(_, l)| l.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            let before = before.split("IconMark {").next().unwrap();
            let before = before.split("IconSlot {").next().unwrap();
            // A word in the other branch of an `if` is not before this picture.
            let before = before.rsplit("else {").next().unwrap();
            if before.contains("{t(") || before.contains("{title}") {
                found.push(format!(
                    "{}:{number}: a word stands before the picture",
                    path.display()
                ));
            }
            // And the word after it, close by.
            let after: String = lines[at..(at + 6).min(lines.len())]
                .iter()
                .map(|(_, l)| l.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            if !after.contains("{t(lang")
                && !after.contains("{t_fn(")
                && !after.contains("\"{title}\"")
            {
                found.push(format!(
                    "{}:{number}: no word after the picture",
                    path.display()
                ));
            }
        }
    }
    assert!(
        uses >= 14,
        "the scan found {uses} pictures; it reads the sources of the buttons"
    );
    assert!(found.is_empty(), "{found:#?}");
}

/// Each button's picture is the one **its own spot** says. The table is right by its tests; a button that asks for
/// another spot's picture is what they cannot see. Read from the sources: each `icon_of(Spot::…)` / `icon(Command::…)`
/// is followed, within a few lines, by the catalog key of the word beside it, and each pair below is there.
#[test]
fn every_button_asks_for_its_own_spot_and_the_word_beside_it_is_its_own() {
    // (the file, the spot as written, the catalog key of the word beside the picture)
    const SITES: &[(&str, &str, &str)] = &[
        ("toolbar.rs", "Command::Open", "menu.file.open"),
        ("toolbar.rs", "Command::Save", "menu.file.save"),
        ("toolbar.rs", "Command::Undo", "toolbar.undo"),
        ("toolbar.rs", "Command::Redo", "toolbar.redo"),
        ("toolbar.rs", "Command::Search", "search.title"),
        ("toolbar.rs", "Command::Settings", "menu.settings"),
        ("breadcrumb.rs", "Command::UpOneLevel", "nav.up_short"),
        (
            "focused_content_pane.rs",
            "Command::TogglePreview",
            "editor.preview",
        ),
        (
            "document_map_pane.rs",
            "Command::ToggleRaw",
            "document_map.action.show_plain_text",
        ),
        (
            "unreadable.rs",
            "Command::ToggleRaw",
            "document_map.action.show_plain_text",
        ),
        (
            "document_map_pane.rs",
            "Command::ToggleDocumentMap",
            "document_map.hide_short",
        ),
        (
            "document_map_pane.rs",
            "Spot::ShowMap",
            "document_map.strip",
        ),
        (
            "document_map_pane.rs",
            "Spot::AddTopLevel",
            "document_map.add_top_level",
        ),
        (
            "create_buttons.rs",
            "Spot::AddInside",
            "document_map.action.add_inside_short",
        ),
        (
            "create_buttons.rs",
            "Spot::AddAfter",
            "document_map.action.add_after_short",
        ),
        ("row_menu.rs", "Spot::MoveUp", "document_map.action.move_up"),
        (
            "row_menu.rs",
            "Spot::MoveDown",
            "document_map.action.move_down",
        ),
        (
            "row_menu.rs",
            "Spot::MoveInsidePrevious",
            "document_map.action.move_inside_previous",
        ),
        (
            "row_menu.rs",
            "Spot::MoveOutOneLevel",
            "document_map.action.move_out_one_level",
        ),
        ("row_menu.rs", "Spot::Rename", "document_map.action.rename"),
        (
            "row_menu.rs",
            "Spot::JoinWithPrevious",
            "document_map.action.join_with_previous",
        ),
        ("row_menu.rs", "Spot::Delete", "document_map.action.delete"),
    ];
    let mut found: Vec<(String, String, String)> = Vec::new();
    let mut wrong = Vec::new();
    for path in ui_layer_files() {
        if path.file_name().is_some_and(|n| n == "icon.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let lines = production_code(&text);
        for (at, (number, line)) in lines.iter().enumerate() {
            let asks = line.contains("icon_of(") || line.contains("icon(Command::");
            if !asks {
                continue;
            }
            // `Command::X` first (it is inside `Spot::Command(Command::X)` too), then `Spot::X`.
            let spot = ["Command::", "Spot::"].iter().find_map(|prefix| {
                let from = line.rfind(prefix)? + prefix.len();
                let name: String = line[from..]
                    .chars()
                    .take_while(|c| c.is_alphanumeric())
                    .collect();
                Some(format!("{prefix}{name}"))
            });
            // The toolbar's own closure, which the buttons call with their command.
            if line.contains("Spot::Command(command)") {
                continue;
            }
            let Some(spot) = spot else { continue };
            let window: String = lines[at..(at + 5).min(lines.len())]
                .iter()
                .map(|(_, l)| l.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            match SITES.iter().find(|(f, s, _)| *f == file && *s == spot) {
                Some((_, _, key)) if window.contains(&format!("\"{key}\"")) => {
                    found.push((file, spot, key.to_string()))
                }
                Some((_, _, key)) => wrong.push(format!(
                    "{}:{number}: {spot}: the word beside it is not {key}",
                    path.display()
                )),
                None => wrong.push(format!(
                    "{}:{number}: {spot} is asked for and is in no row of SITES",
                    path.display()
                )),
            }
        }
    }
    // The toolbar asks through a closure (`icon(Command::Open)`) and its words are in the same lines.
    for (file, spot, key) in SITES {
        assert!(
            found
                .iter()
                .any(|(f, s, k)| f == file && s == spot && k == key),
            "{file}: {spot} has no button with {key} beside it"
        );
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Every item of the row menu keeps the room for a picture (so the words stand in a line, Join's among them), and
/// every item has its own spot's. Seven items, seven slots.
#[test]
fn every_item_of_the_row_menu_has_its_slot() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/document_map_pane/row_menu.rs");
    let code: Vec<String> = production_code(&std::fs::read_to_string(path).unwrap())
        .into_iter()
        .map(|(_, l)| l)
        .collect();
    let items = code
        .iter()
        .filter(|l| l.contains("class: \"row-menu-item"))
        .count();
    let slots = code.iter().filter(|l| l.contains("IconSlot {")).count();
    assert_eq!(items, 7);
    assert_eq!(slots, items, "an item without its slot stands out of line");
}
