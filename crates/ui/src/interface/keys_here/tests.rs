use super::*;
use crate::i18n::{Locale, t};

fn situation(document_open: bool, focused: bool, raw: bool) -> Situation {
    Situation {
        document_open,
        focused,
        raw,
        can_undo: false,
        can_redo: false,
        can_go_back: false,
        can_go_forward: false,
        can_larger_text: true,
        can_smaller_text: true,
        can_normal_text: true,
    }
}

#[test]
fn every_area_and_every_key_has_words_in_both_languages() {
    for area in Area::ALL {
        for locale in [Locale::En, Locale::Ja] {
            assert_ne!(t(locale, area.name_key()), area.name_key(), "{area:?}");
        }
        assert!(!area.keys().is_empty(), "{area:?}");
        for (key, does) in area.keys() {
            assert!(!key.is_empty());
            for locale in [Locale::En, Locale::Ja] {
                assert_ne!(t(locale, does), *does, "{area:?} {key} in {locale:?}");
            }
        }
    }
}

/// "Keys here" are the keys of the area focus was in: the section's text, the overview, the plain file text, and the
/// panel that is open; and always the ones that work everywhere.
#[test]
fn the_keys_here_are_those_of_where_the_user_was() {
    use Area::*;
    assert_eq!(
        areas_here(&situation(true, true, false), false, true),
        [Writing, Map, Everywhere]
    );
    assert_eq!(
        areas_here(&situation(true, true, false), false, false),
        [Writing, Everywhere]
    );
    assert_eq!(
        areas_here(&situation(true, false, false), false, true),
        [Overview, Map, Everywhere]
    );
    assert_eq!(
        areas_here(&situation(true, true, true), false, true),
        [FileText, Everywhere]
    );
    assert_eq!(
        areas_here(&situation(true, true, false), true, true),
        [Search, Writing, Map, Everywhere]
    );
    assert_eq!(
        areas_here(&situation(false, false, false), false, true),
        [Everywhere]
    );
}

/// §11.1.7: the contract of Undo with typing not yet applied is among the keys that work everywhere.
#[test]
fn the_undo_contract_is_among_the_keys_that_work_everywhere() {
    let does: Vec<_> = Area::Everywhere.keys().iter().map(|(_, d)| *d).collect();
    assert!(does.contains(&"palette.key.undo_contract"));
    assert!(t(Locale::En, "palette.key.undo_contract").contains("not yet applied"));
}

/// And the page says nothing Quick Actions does not: each area's table on the page is the area's keys, in the same
/// order and the same words, no more and no fewer (a key written on the page only, or dropped from one, is a break).
#[test]
fn each_area_table_on_the_reference_page_is_exactly_the_areas_keys() {
    let page = include_str!("../../../../../docs/src/keyboard-reference.md").replace("\r\n", "\n");
    for area in Area::ALL {
        let name = t(Locale::En, area.name_key());
        let heading = format!("### {name}\n");
        let start = page
            .find(&heading)
            .unwrap_or_else(|| panic!("no section for {name}"))
            + heading.len();
        let section = page[start..].split("\n#").next().unwrap();
        let rows: Vec<(String, String)> = section
            .lines()
            .filter(|l| l.starts_with('|'))
            .skip(2)
            .map(|l| {
                let cells: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
                (cells[0].to_string(), cells[1].to_string())
            })
            .collect();
        let table: Vec<(String, String)> = area
            .keys()
            .iter()
            .map(|(key, does)| (key.to_string(), t(Locale::En, does).to_string()))
            .collect();
        assert_eq!(rows, table, "{name}");
    }
}

/// The reference page says what Quick Actions says (§8.9): each key's words are on the page, once for the user.
#[test]
fn the_keyboard_reference_says_each_key_here_in_the_same_words() {
    let page = include_str!("../../../../../docs/src/keyboard-reference.md").replace("\r\n", "\n");
    for area in Area::ALL {
        let name = t(Locale::En, area.name_key());
        assert!(
            page.contains(name),
            "the reference has no section for {name}"
        );
        for (key, does) in area.keys() {
            let words = t(Locale::En, does);
            assert!(page.contains(words), "{name}: {key} {words}");
        }
    }
}
