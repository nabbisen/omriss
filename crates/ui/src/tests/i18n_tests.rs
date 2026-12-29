use crate::i18n::{Locale, catalogs, placeholders, t, t_args};

fn keys(catalog: &'static [(&'static str, &'static str)]) -> Vec<&'static str> {
    catalog.iter().map(|(key, _)| *key).collect()
}

#[test]
fn catalogs_are_sorted_and_unique_so_binary_search_is_valid() {
    for (locale, catalog) in catalogs() {
        let keys = keys(catalog);
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(keys, sorted, "{locale:?} catalog must be sorted and unique");
    }
}

#[test]
fn every_japanese_key_exists_in_english_fallback() {
    let english = keys(catalogs()[0].1);
    for (locale, catalog) in catalogs() {
        for (key, _) in *catalog {
            assert!(
                english.binary_search(key).is_ok(),
                "{locale:?} key {key:?} is missing from the English fallback catalog"
            );
        }
    }
}

#[test]
fn catalogs_cover_identical_key_sets_for_full_parity() {
    // RFC-043 allows partial catalogs, but the shipped MVP keeps en/ja in
    // lockstep so reviewers notice when a string is added on one side only.
    let english = keys(catalogs()[0].1);
    for (locale, catalog) in catalogs() {
        assert_eq!(
            keys(catalog),
            english,
            "{locale:?} catalog diverged from English key set"
        );
    }
}

#[test]
fn no_catalog_entry_is_empty() {
    for (locale, catalog) in catalogs() {
        for (key, value) in *catalog {
            assert!(
                !value.trim().is_empty(),
                "{locale:?} entry {key:?} renders as an empty label"
            );
        }
    }
}

#[test]
fn lookup_resolves_in_the_requested_locale() {
    assert_eq!(t(Locale::En, "toolbar.undo"), "Undo");
    assert_eq!(t(Locale::Ja, "toolbar.undo"), "元に戻す");
}

#[test]
fn unknown_keys_fall_back_to_the_key_itself() {
    assert_eq!(t(Locale::Ja, "missing.key"), "missing.key");
    assert_eq!(t(Locale::En, "missing.key"), "missing.key");
}

#[test]
fn locale_tags_round_trip_and_tolerate_regions() {
    assert_eq!(Locale::from_tag("ja"), Some(Locale::Ja));
    assert_eq!(Locale::from_tag("ja-JP"), Some(Locale::Ja));
    assert_eq!(Locale::from_tag("en_US"), Some(Locale::En));
    assert_eq!(Locale::from_tag("fr"), None);
    for locale in Locale::ALL {
        assert_eq!(Locale::from_tag(locale.tag()), Some(*locale));
    }
}

#[test]
fn locale_tags_in_the_shape_windows_reports_map_correctly() {
    // Task 013: GetUserPreferredUILanguages reports tags like "ja-JP" and
    // "en-US"; an unsupported language (e.g. French) must fall back to
    // English rather than `from_tag` returning `None` and being mishandled.
    assert_eq!(Locale::from_tag("ja-JP"), Some(Locale::Ja));
    assert_eq!(Locale::from_tag("en-US"), Some(Locale::En));
    assert_eq!(Locale::from_tag("fr-FR"), None);
}

/// Whether `c` is a letter of Japanese (hiragana, katakana, the long-vowel mark, kanji): not its punctuation.
fn is_japanese_letter(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{ff66}'..='\u{ff9f}')
}

/// RFC-079 §11: "omriss" has a space on each side wherever it stands next to a letter of Japanese, as the catalog
/// mostly writes it. Next to punctuation (、 。 「 」) it has none.
#[test]
fn omriss_is_spaced_from_japanese_letters_in_the_japanese_catalog() {
    let ja = catalogs()
        .iter()
        .find(|(locale, _)| *locale == Locale::Ja)
        .expect("a Japanese catalog")
        .1;
    let mut wrong = Vec::new();
    let mut seen = 0;
    for (key, value) in ja {
        for (at, _) in value.match_indices("omriss") {
            seen += 1;
            let before = value[..at].chars().next_back();
            let after = value[at + "omriss".len()..].chars().next();
            if before.is_some_and(is_japanese_letter) || after.is_some_and(is_japanese_letter) {
                wrong.push(*key);
            }
        }
    }
    assert!(seen > 20, "the catalog names omriss in {seen} places");
    assert_eq!(wrong, Vec::<&str>::new());
}

/// The check can fail, and tells a spaced name from one that is not.
#[test]
fn the_japanese_spacing_rule_reads_what_it_means() {
    assert!(
        is_japanese_letter('は')
            && is_japanese_letter('ア')
            && is_japanese_letter('漢')
            && is_japanese_letter('ー')
    );
    assert!(
        !is_japanese_letter('、')
            && !is_japanese_letter('」')
            && !is_japanese_letter(' ')
            && !is_japanese_letter('a')
    );
}

// ── Interpolation (RFC-073 §4.1) ────────────────────────────────────────────

#[test]
fn every_key_has_the_same_placeholder_set_in_every_locale() {
    // A `ja` value that omits `{count}` would silently drop the number, and no
    // test of key *names* can see that.
    let english = catalogs()[0].1;
    for (locale, catalog) in catalogs() {
        for (key, value) in *catalog {
            let (_, en_value) = english
                .iter()
                .find(|(k, _)| k == key)
                .unwrap_or_else(|| panic!("{key:?} missing from English"));
            let mut expected = placeholders(en_value);
            let mut actual = placeholders(value);
            expected.sort_unstable();
            actual.sort_unstable();
            assert_eq!(
                actual, expected,
                "{locale:?} {key:?} has placeholders {actual:?}, English has {expected:?}"
            );
        }
    }
}

#[test]
fn placeholders_are_named_identifiers() {
    // `{}` and `{0}` are positional: they would make a translation
    // order-dependent, which is exactly what named placeholders avoid.
    for (locale, catalog) in catalogs() {
        for (key, value) in *catalog {
            for name in placeholders(value) {
                assert!(
                    !name.is_empty()
                        && name.starts_with(|c: char| c.is_ascii_lowercase())
                        && name.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                    "{locale:?} {key:?} has the non-named placeholder {{{name}}}"
                );
            }
        }
    }
}

#[test]
fn t_args_passes_a_placeholder_free_key_through_unchanged() {
    // A real key with no placeholder passes through unchanged, as `t` would.
    assert_eq!(t_args(Locale::En, "toolbar.undo", &[]), "Undo");
    assert_eq!(t_args(Locale::Ja, "toolbar.undo", &[]), "元に戻す");
}

#[test]
fn t_args_leaves_unknown_keys_as_the_key_itself() {
    assert_eq!(
        t_args(Locale::Ja, "missing.key", &[("n", "1")]),
        "missing.key"
    );
}

mod substitution {
    //! The substitution rules, exercised without depending on any catalog
    //! entry: the key *is* the template when it is missing from the catalogs.
    use super::*;

    fn fill(template: &str, args: &[(&str, &str)]) -> String {
        t_args(Locale::En, template, args)
    }

    #[test]
    fn replaces_a_placeholder() {
        assert_eq!(fill("{count} sections", &[("count", "3")]), "3 sections");
    }

    #[test]
    fn replaces_every_occurrence_and_is_order_independent() {
        assert_eq!(
            fill("{b} then {a} then {b}", &[("a", "1"), ("b", "2")]),
            "2 then 1 then 2"
        );
    }

    #[test]
    fn a_missing_argument_is_left_visible_not_dropped() {
        assert_eq!(fill("{count} sections", &[]), "{count} sections");
    }

    #[test]
    fn an_unused_argument_is_ignored() {
        assert_eq!(fill("plain", &[("count", "3")]), "plain");
    }

    #[test]
    fn a_value_containing_a_placeholder_is_not_expanded_again() {
        assert_eq!(
            fill("{a} {b}", &[("a", "{b}"), ("b", "x")]),
            "{b} x",
            "substitution must be a single pass"
        );
    }

    #[test]
    fn an_unclosed_brace_is_literal() {
        assert_eq!(fill("a { b", &[("b", "x")]), "a { b");
        assert_eq!(fill("{count", &[("count", "3")]), "{count");
    }

    #[test]
    fn non_ascii_text_around_placeholders_survives() {
        assert_eq!(fill("日本語 {n} 件", &[("n", "2")]), "日本語 2 件");
    }
}

// ── RFC-073 §4.4a: a tag with a codeset and no region ──────────────────────

#[test]
fn from_tag_reads_the_language_whatever_follows_it() {
    for (tag, locale) in [
        ("ja", Some(Locale::Ja)),
        ("ja-JP", Some(Locale::Ja)),
        ("ja_JP", Some(Locale::Ja)),
        ("ja_JP.UTF-8", Some(Locale::Ja)),
        ("ja.UTF-8", Some(Locale::Ja)),
        ("JA.utf8", Some(Locale::Ja)),
        ("en.UTF-8", Some(Locale::En)),
        ("en_US.UTF-8@euro", Some(Locale::En)),
        ("en@euro", Some(Locale::En)),
        ("fr.UTF-8", None),
        ("C.UTF-8", None),
        ("", None),
    ] {
        assert_eq!(Locale::from_tag(tag), locale, "{tag:?}");
    }
}

/// RFC-080 §5.4.10 (owner, 2026-11-26): the word "zoom" is used for nothing. Moving into and out of a section is
/// "Open section" and "Up one level"; size is "Text size". Neither language's words, nor the pages that tell a
/// user about the application, use it (the names of functions and old release notes are not words a user reads).
#[test]
fn the_word_zoom_is_used_for_nothing_in_either_language_or_in_the_user_docs() {
    let said = |text: &str| {
        let lower = text.to_lowercase();
        lower.contains("zoom")
            || text.contains("ズーム")
            || text.contains("拡大")
            || text.contains("縮小")
    };
    for (locale, catalog) in catalogs() {
        for (key, value) in *catalog {
            assert!(!said(value), "{locale:?} {key}: {value}");
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/src")).expect("the user docs") {
        let path = entry.expect("a file").path();
        if path.extension().is_some_and(|e| e == "md") {
            pages.push(path);
        }
    }
    assert!(pages.len() > 5, "{pages:?}");
    for page in pages {
        let text = std::fs::read_to_string(&page).expect("a page");
        for (n, line) in text.lines().enumerate() {
            assert!(!said(line), "{}:{}: {line}", page.display(), n + 1);
        }
    }
}

/// RFC-080 §13: the Writing Area has one name in Japanese, 編集エリア, in every string. It had three (ライティングエリア,
/// 書くための領域, 書く場所).
#[test]
fn the_writing_area_has_one_name_in_japanese() {
    for old in ["ライティングエリア", "書くための領域", "書く場所"] {
        for (key, value) in catalogs()
            .iter()
            .filter(|(l, _)| *l == Locale::Ja)
            .flat_map(|(_, c)| c.iter())
        {
            assert!(
                !value.contains(old),
                "{key} names the Writing Area {old}: {value}"
            );
        }
    }
    assert_eq!(t(Locale::Ja, "focused_content.title"), "編集エリア");
    for key in ["palette.area.writing", "nav.go_writing"] {
        assert!(t(Locale::Ja, key).contains("編集エリア"), "{key}");
    }
}

/// RFC-081 §13 items 7 and 9: the Undo contract is stated as the code does it, and the settings note says what
/// happens in the words of the other notices; both in both languages.
#[test]
fn the_undo_sentence_and_the_settings_note_say_what_the_program_does() {
    assert_eq!(
        t(Locale::En, "palette.key.undo_contract"),
        "Undo takes back the typing not yet applied, as one step; Redo brings it back."
    );
    assert_eq!(
        t(Locale::Ja, "palette.key.undo_contract"),
        "「元に戻す」は、まだ反映されていない入力をまとめて取り消します。「やり直し」で、その入力が戻ります。"
    );
    assert_eq!(
        t(Locale::Ja, "dialog.settings.intro"),
        "ここで選んだ内容は、すぐに反映され、保存されます。"
    );
}

// ── a name in its own language is a piece of its own (RFC-092 §12.2) ──────────

#[test]
fn a_name_in_its_own_language_is_its_own_piece_with_its_tag_and_reads_in_the_sentence() {
    use crate::i18n::{Arg, Piece, pieces_text, t_pieces};
    for locale in [Locale::En, Locale::Ja] {
        for detected in Locale::ALL {
            let pieces = t_pieces(
                locale,
                "settings.language.computer",
                &[("language", Arg::In(detected.tag(), detected.native_name()))],
            );
            let named: Vec<_> = pieces
                .iter()
                .filter_map(|p| match p {
                    Piece::In(tag, name) => Some((tag.as_str(), name.as_str())),
                    _ => None,
                })
                .collect();
            assert_eq!(named, vec![(detected.tag(), detected.native_name())]);
            // The sentence reads whole, the name in its place, and the words around it are the locale's.
            assert!(pieces_text(&pieces).contains(detected.native_name()));
            assert!(
                pieces
                    .iter()
                    .filter(|p| matches!(p, Piece::Words(_)))
                    .all(|p| !p.text().contains(detected.native_name())),
                "{locale:?}: {pieces:?}"
            );
            assert_eq!(
                detected.named_in_itself(),
                Piece::In(detected.tag().into(), detected.native_name().into())
            );
        }
    }
}
