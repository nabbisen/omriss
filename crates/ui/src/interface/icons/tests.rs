use std::collections::BTreeMap;
use std::path::PathBuf;

use super::*;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/icons")
}

/// Every place has a row, and a place with none says why in words: a table with a hole, or a bare "none", cannot be
/// read by the architect (§5.4a.2: "one row per command with its reason").
#[test]
fn every_place_shows_an_icon_or_says_why_it_shows_none() {
    for place in spots() {
        if let Picture::None(reason) = picture(place) {
            assert!(
                reason.split_whitespace().count() >= 5,
                "{place:?} shows no icon and the reason is too short to be one: {reason:?}"
            );
        }
    }
}

/// §5.4a.3: one meaning per icon, one icon per meaning. A picture on two spots says two things with one sign, unless
/// the table names them as one meaning (`SHARED`: the three buttons that add a section).
#[test]
fn no_icon_is_on_two_places_but_the_ones_the_table_names_as_one_meaning() {
    let mut seen: BTreeMap<&str, Vec<Spot>> = BTreeMap::new();
    for spot in spots() {
        if let Some(icon) = icon_of(spot) {
            seen.entry(icon.file_stem()).or_default().push(spot);
        }
    }
    for (icon, on) in &seen {
        if on.len() > 1 {
            let shared = SHARED.iter().find(|(i, _, _)| i.file_stem() == *icon);
            let Some((_, named, reason)) = shared else {
                panic!("{icon} is on {on:?}, and the table does not name them as one meaning");
            };
            let mut named = named.to_vec();
            let mut on = on.clone();
            named.sort_by_key(|s| format!("{s:?}"));
            on.sort_by_key(|s| format!("{s:?}"));
            assert_eq!(named, on, "{icon}: SHARED lists the spots that have it");
            assert!(
                reason.split_whitespace().count() >= 6,
                "{icon}: say why they are one meaning"
            );
        }
    }
    for (icon, named, _) in SHARED {
        assert!(named.len() > 1, "{icon:?} is shared by one spot only");
        assert!(named.iter().all(|&s| icon_of(s) == Some(*icon)), "{icon:?}");
    }
}

/// No icon of the set is idle: a file nothing draws is in the binary for no reason, and the notices must cover what
/// the binary holds (RFC-089 §9.3.1).
#[test]
fn every_icon_is_used() {
    for &icon in Icon::ALL {
        assert!(
            spots().into_iter().any(|p| icon_of(p) == Some(icon)),
            "{} is on no spot",
            icon.file_stem()
        );
    }
}

/// The spots are the commands and the ones that are not: a command added later has a row in the match (it does not
/// compile without), and it is a place here without anyone listing it.
#[test]
fn every_command_is_a_place() {
    let all = spots();
    for &command in Command::ALL {
        assert!(all.contains(&Spot::Command(command)), "{command:?}");
    }
    let mut once = all.clone();
    once.dedup();
    assert_eq!(once.len(), all.len(), "a place is listed twice");
}

/// The vendored folder and the enum are the same set: a file with no variant is vendored for nothing, a variant with
/// no file does not build, and the enum's order is the notices' order.
#[test]
fn the_folder_holds_the_icons_of_the_set_and_no_other() {
    let mut on_disk: Vec<String> = std::fs::read_dir(folder())
        .expect("the icons are vendored")
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".svg"))
        .collect();
    on_disk.sort();
    let mut in_code: Vec<String> = Icon::ALL
        .iter()
        .map(|i| format!("{}.svg", i.file_stem()))
        .collect();
    in_code.sort();
    assert_eq!(on_disk, in_code);
    let sorted: Vec<&str> = Icon::ALL.iter().map(|i| i.file_stem()).collect();
    let mut again = sorted.clone();
    again.sort();
    assert_eq!(
        sorted, again,
        "ALL is in the order the notices name the icons"
    );
}

/// Each file is a plain picture: one `<path>`, a 20 px box, nothing that runs or loads. The page draws the path in its
/// own element, so only what this test lets through can reach it.
#[test]
fn each_file_is_one_plain_path_in_a_20_px_box() {
    for &icon in Icon::ALL {
        let svg = icon.svg();
        assert!(
            !svg.contains('\r'),
            "{}: a CR (the folder is held to LF)",
            icon.file_stem()
        );
        assert!(
            svg.starts_with("<svg width=\"20\" height=\"20\" viewBox=\"0 0 20 20\""),
            "{}",
            icon.file_stem()
        );
        assert!(svg.contains(&format!("viewBox=\"{VIEW_BOX}\"")));
        assert_eq!(svg.matches("<path").count(), 1, "{}", icon.file_stem());
        for banned in [
            "<script",
            "<style",
            "href",
            "onload",
            "<image",
            "<use",
            "javascript",
            "<foreignObject",
            "<text",
        ] {
            assert!(!svg.contains(banned), "{} has {banned}", icon.file_stem());
        }
        let d = icon.path_data();
        assert!(d.starts_with('M'), "{}: {d}", icon.file_stem());
        assert!(
            d.chars()
                .all(|c| c.is_ascii_digit() || " .,-MmLlHhVvCcSsQqTtAaZz".contains(c)),
            "{} has more than a path in its data: {d}",
            icon.file_stem()
        );
        assert!(d.len() > 60, "{}", icon.file_stem());
    }
}

/// The two states of the map's toggle are two pictures; every other command has one.
#[test]
fn the_map_toggle_follows_the_state_and_nothing_else_does() {
    assert_eq!(
        command_icon(Command::ToggleDocumentMap, true),
        Some(Icon::PanelLeftContract)
    );
    assert_eq!(
        command_icon(Command::ToggleDocumentMap, false),
        Some(Icon::PanelLeftExpand)
    );
    for &command in Command::ALL {
        if command != Command::ToggleDocumentMap {
            assert_eq!(
                command_icon(command, true),
                command_icon(command, false),
                "{command:?}"
            );
        }
    }
}

/// §5.4a.2, the list the RFC names, one by one: open, save, undo and redo, search, settings, up one level, preview,
/// plain file text, hide and show the map, add, rename, move and delete a section. A change to the table that drops
/// one of them is a change to the RFC's list, and says so here.
#[test]
fn the_pictures_of_the_rfcs_list_are_there() {
    let wanted = [
        (Spot::Command(Command::Open), Icon::FolderOpen),
        (Spot::Command(Command::Save), Icon::Save),
        (Spot::Command(Command::Undo), Icon::ArrowUndo),
        (Spot::Command(Command::Redo), Icon::ArrowRedo),
        (Spot::Command(Command::Search), Icon::Search),
        (Spot::Command(Command::Settings), Icon::Settings),
        (Spot::Command(Command::UpOneLevel), Icon::FolderArrowUp),
        (Spot::Command(Command::TogglePreview), Icon::Eye),
        (Spot::Command(Command::ToggleRaw), Icon::DocumentText),
        (
            Spot::Command(Command::ToggleDocumentMap),
            Icon::PanelLeftContract,
        ),
        (Spot::ShowMap, Icon::PanelLeftExpand),
        (Spot::AddTopLevel, Icon::Add),
        (Spot::Rename, Icon::Edit),
        (Spot::MoveUp, Icon::ArrowUp),
        (Spot::MoveDown, Icon::ArrowDown),
        (Spot::MoveInsidePrevious, Icon::TextIndentIncrease),
        (Spot::MoveOutOneLevel, Icon::TextIndentDecrease),
        (Spot::Delete, Icon::Delete),
    ];
    for (place, icon) in wanted {
        assert_eq!(icon_of(place), Some(icon), "{place:?}");
    }
    assert_eq!(
        wanted.len(),
        Icon::ALL.len(),
        "every icon of the set is in the list"
    );
}

/// Where an icon would stand beside a word of near meaning, there is none (§5.4a.3; the older users' trouble is with
/// near meanings): Save and Save As, Open and Open recent, Back and Forward beside Undo and Redo.
#[test]
fn near_meanings_have_one_picture_between_them_at_most() {
    for pair in [
        [Command::Save, Command::SaveAs],
        [Command::Open, Command::OpenRecent],
    ] {
        let with: Vec<_> = pair
            .iter()
            .filter(|&&c| icon_of(Spot::Command(c)).is_some())
            .collect();
        assert!(with.len() <= 1, "{pair:?}");
    }
    for c in [Command::Back, Command::Forward] {
        assert_eq!(icon_of(Spot::Command(c)), None, "{c:?}");
    }
}
