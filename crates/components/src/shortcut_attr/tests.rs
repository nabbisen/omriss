use super::*;
use crate::source_scan::{read_source, ui_layer_files};

/// RFC-081 §13 item 5: **every control that has a key says it** (`aria-keyshortcuts`), not only the toolbar's. The
/// sources are read: a control that shows the icon of a command, or a button named below, carries the attribute made
/// from the one table of keys, so a screen reader announces what works and nothing else.
#[test]
fn every_control_that_has_a_key_says_it() {
    let mut checked = 0;
    for file in ui_layer_files() {
        let source = read_source(&file);
        let lines: Vec<&str> = source.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            // A control that shows a command's icon is that command's control.
            let Some(at) = line.find("Command::") else {
                continue;
            };
            if !(line.contains("icon_of(")
                || line.contains("icon(Command::")
                || line.contains("Spot::Command("))
            {
                continue;
            }
            let name: String = line[at + "Command::".len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric())
                .collect();
            let Some(command) = Command::ALL.iter().find(|c| format!("{c:?}") == name) else {
                continue;
            };
            if keys_of(*command).is_none() {
                continue;
            }
            // The button that holds it: the nearest `button {` above (or on this line).
            let start = (0..=i)
                .rev()
                .find(|&j| lines[j].contains("button {"))
                .unwrap_or_else(|| {
                    panic!(
                        "{}:{}: {name}'s icon is not in a button",
                        file.display(),
                        i + 1
                    )
                });
            let button = lines[start..=i].join("\n");
            assert!(
                button.contains("aria-keyshortcuts"),
                "{}:{}: a button for {name}, which has a key, does not say it:\n{button}",
                file.display(),
                i + 1
            );
            checked += 1;
        }
    }
    assert!(checked >= 7, "the scan found only {checked} controls");
}

/// The buttons that do a command with no icon of their own: named here, each carries the attribute.
#[test]
fn the_buttons_without_an_icon_say_their_keys_too() {
    for (file, class, command) in [
        ("preview_pane.rs", "preview-back", "TogglePreview"),
        ("search_panel.rs", "search-close", "UpOneLevel"),
        ("toolbar.rs", "toolbar-settings-btn", "Settings"),
        (
            "document_map_pane.rs",
            "document-map-hide",
            "ToggleDocumentMap",
        ),
    ] {
        let source = read_source(format!("{}/src/{file}", env!("CARGO_MANIFEST_DIR")));
        let at = source
            .find(&format!("\"{class}\""))
            .unwrap_or_else(|| panic!("{file}: no {class}"));
        let button = &source[at..source[at..]
            .find("onclick")
            .map_or(source.len(), |n| at + n)];
        assert!(
            button.contains("aria-keyshortcuts") && button.contains(command),
            "{file}: {class} does not say the keys of {command}: {button}"
        );
    }
}

/// The value is the table's: a command with keys has it, one without has none.
#[test]
fn the_value_comes_from_the_table() {
    let f9 = keys_of(Command::ToggleDocumentMap).expect("the map has a key");
    assert!(f9.contains("F9"), "{f9}");
    assert_eq!(keys_of(Command::OpenRecent), None);
}
