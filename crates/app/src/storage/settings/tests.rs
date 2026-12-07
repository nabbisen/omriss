use super::*;

fn with_recents(paths: &[&str]) -> AppSettings {
    let mut s = AppSettings::default();
    // push_recent inserts at front, so push in reverse to get the given order.
    for p in paths.iter().rev() {
        s.push_recent(p);
    }
    s
}

#[test]
fn push_recent_inserts_at_front() {
    let mut s = AppSettings::default();
    s.push_recent("/a.md");
    s.push_recent("/b.md");
    assert_eq!(s.recent_files, vec!["/b.md", "/a.md"]);
}

#[test]
fn push_recent_deduplicates_and_promotes_to_front() {
    let mut s = with_recents(&["/a.md", "/b.md", "/c.md"]);
    // Re-opening an existing file moves it to the front without duplicating.
    s.push_recent("/c.md");
    assert_eq!(s.recent_files, vec!["/c.md", "/a.md", "/b.md"]);
    assert_eq!(s.recent_files.iter().filter(|p| *p == "/c.md").count(), 1);
}

#[test]
fn push_recent_caps_at_max() {
    let mut s = AppSettings::default();
    for i in 0..(MAX_RECENT + 5) {
        s.push_recent(&format!("/file{i}.md"));
    }
    assert_eq!(s.recent_files.len(), MAX_RECENT);
    // The most recently pushed survives; the oldest are dropped.
    assert_eq!(s.recent_files[0], format!("/file{}.md", MAX_RECENT + 4));
}

#[test]
fn remove_recent_drops_only_the_named_path() {
    let mut s = with_recents(&["/a.md", "/b.md", "/c.md"]);
    s.remove_recent("/b.md");
    assert_eq!(s.recent_files, vec!["/a.md", "/c.md"]);
}

// ── RFC-068 §7.1: settings go through the durable write ──────────────────────

mod durable {
    use super::*;
    use crate::storage::settings::store::write_settings;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    pub(super) fn scratch(label: &str) -> std::path::PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "omriss-settings-{}-{label}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn save_creates_the_folder_and_what_is_read_back_is_what_was_saved() {
        let dir = scratch("roundtrip");
        let path = dir.join("nested").join("settings.toml");
        let mut s = AppSettings::default();
        s.push_recent("/a.md");
        s.font_size = 18;
        write_settings(&path, &s).unwrap();
        let back = load_settings_file(&path);
        assert_eq!(back.outcome, Outcome::Read);
        assert_eq!(back.settings, s);
        // Nothing but the file itself: no temporary beside it.
        let left: Vec<_> = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left, vec![std::ffi::OsString::from("settings.toml")]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_save_that_cannot_complete_leaves_the_old_settings_whole() {
        // The target is a directory: the write fails, and a settings file beside it is not touched.
        let dir = scratch("intact");
        fs::create_dir_all(&dir).unwrap();
        let good = dir.join("settings.toml");
        let mut old = AppSettings::default();
        old.push_recent("/kept.md");
        write_settings(&good, &old).unwrap();
        let before = fs::read(&good).unwrap();

        let blocked = dir.join("as-a-directory");
        fs::create_dir_all(&blocked).unwrap();
        assert!(write_settings(&blocked, &AppSettings::default()).is_err());

        assert_eq!(fs::read(&good).unwrap(), before);
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_save_into_a_folder_that_cannot_be_written_keeps_the_old_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("readonly");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        let mut old = AppSettings::default();
        old.push_recent("/kept.md");
        write_settings(&path, &old).unwrap();
        let before = fs::read(&path).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
        let probe = fs::File::create(dir.join("probe")).is_ok();
        if !probe {
            let new = AppSettings {
                font_size: 30,
                ..AppSettings::default()
            };
            assert!(write_settings(&path, &new).is_err());
            assert_eq!(
                fs::read(&path).unwrap(),
                before,
                "the old settings must survive"
            );
        }
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        let _ = fs::remove_dir_all(dir);
    }
}

// ── RFC-083 §10.1 to §10.4: the loader ───────────────────────────────────────

mod loader {
    use super::durable::scratch;
    use super::*;
    use std::fs;

    fn file(label: &str, text: &[u8]) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = scratch(label);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::write(&path, text).unwrap();
        (dir, path)
    }

    #[test]
    fn a_missing_file_is_not_a_fault() {
        let dir = scratch("missing");
        let loaded = load_settings_file(&dir.join("settings.toml"));
        assert_eq!(loaded.outcome, Outcome::Read);
        assert_eq!(loaded.settings, AppSettings::default());
        assert!(loaded.writable);
    }

    #[test]
    fn a_file_from_before_the_newer_fields_loads_unchanged() {
        // What 0.17.0 wrote: no document_map_visible, no language.
        let (dir, path) = file(
            "old",
            b"recent_files = [\"/a.md\"]\nfont_size = 18\nline_wrap = false\n",
        );
        let loaded = load_settings_file(&path);
        assert_eq!(loaded.outcome, Outcome::Read, "absent is not wrong");
        let s = loaded.settings;
        assert_eq!(s.recent_files, vec!["/a.md"]);
        assert_eq!(s.font_size, 18);
        assert!(!s.line_wrap);
        assert!(s.document_map_visible);
        assert_eq!(s.language, None);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn one_wrong_value_resets_that_value_only_and_names_it() {
        for (wrong, which) in [
            ("font_size = \"big\"", SettingValue::FontSize),
            ("font_size = 300", SettingValue::FontSize),
            ("font_size = -2", SettingValue::FontSize),
            ("line_wrap = \"yes\"", SettingValue::LineWrap),
            ("document_map_visible = 3", SettingValue::DocumentMap),
            ("recent_files = 5", SettingValue::RecentFiles),
            ("language = \"fr\"", SettingValue::Language),
            ("language = 7", SettingValue::Language),
        ] {
            // Everything else in the file is right and unusual, so that "kept" is visible.
            let mut lines = vec![
                "recent_files = [\"/kept.md\"]",
                "font_size = 22",
                "line_wrap = false",
                "document_map_visible = false",
                "language = \"ja\"",
            ];
            let key = wrong.split(' ').next().unwrap();
            lines.retain(|l| !l.starts_with(key));
            lines.push(wrong);
            let (dir, path) = file("wrong", lines.join("\n").as_bytes());
            let loaded = load_settings_file(&path);
            assert_eq!(
                loaded.outcome,
                Outcome::Repaired { reset: vec![which] },
                "{wrong}"
            );
            let defaults = AppSettings::default();
            let s = loaded.settings;
            // The wrong one is the default; every other is what the file said.
            assert_eq!(
                s.recent_files,
                if which == SettingValue::RecentFiles {
                    defaults.recent_files
                } else {
                    vec!["/kept.md".to_string()]
                },
                "{wrong}"
            );
            assert_eq!(
                s.font_size,
                if which == SettingValue::FontSize {
                    defaults.font_size
                } else {
                    22
                },
                "{wrong}"
            );
            assert_eq!(
                s.line_wrap,
                if which == SettingValue::LineWrap {
                    defaults.line_wrap
                } else {
                    false
                },
                "{wrong}"
            );
            assert_eq!(
                s.document_map_visible,
                which == SettingValue::DocumentMap,
                "{wrong}"
            );
            assert_eq!(
                s.language,
                if which == SettingValue::Language {
                    None
                } else {
                    Some("ja".to_string())
                },
                "{wrong}"
            );
            assert!(loaded.writable);
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn several_wrong_values_are_all_named_and_the_rest_kept() {
        let (dir, path) = file(
            "several",
            b"font_size = \"x\"\nline_wrap = 1\nrecent_files = [\"/a.md\"]\n",
        );
        let loaded = load_settings_file(&path);
        assert_eq!(
            loaded.outcome,
            Outcome::Repaired {
                reset: vec![SettingValue::FontSize, SettingValue::LineWrap]
            }
        );
        assert_eq!(loaded.settings.recent_files, vec!["/a.md"]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_recent_list_with_one_wrong_entry_keeps_the_others_and_is_named() {
        let (dir, path) = file("list", b"recent_files = [\"/a.md\", 3, \"/b.md\"]\n");
        let loaded = load_settings_file(&path);
        assert_eq!(loaded.settings.recent_files, vec!["/a.md", "/b.md"]);
        assert_eq!(
            loaded.outcome,
            Outcome::Repaired {
                reset: vec![SettingValue::RecentFiles]
            }
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_byte_order_mark_is_not_part_of_the_text() {
        let (dir, path) = file("bom", b"\xEF\xBB\xBFfont_size = 20\n");
        let loaded = load_settings_file(&path);
        assert_eq!(loaded.outcome, Outcome::Read);
        assert_eq!(loaded.settings.font_size, 20);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn keys_this_version_does_not_know_survive_a_load_and_a_save() {
        let text = "font_size = 18\nfuture_flag = true\nfuture_name = \"x\"\n\
                    future_list = [1, 2, 3]\n[future_table]\nnested = \"kept\"\nn = 4.5\n";
        let (dir, path) = file("unknown", text.as_bytes());
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(notices.is_empty());
        assert_eq!(store.settings().unknown_keys().len(), 4);
        // An ordinary change, then read the file back as a newer omriss would.
        assert!(store.update(|s| s.push_recent("/a.md")).is_none());
        let on_disk: toml::Table = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let before: toml::Table = toml::from_str(text).unwrap();
        for key in ["future_flag", "future_name", "future_list", "future_table"] {
            assert_eq!(on_disk[key], before[key], "{key} must come back as it was");
        }
        assert_eq!(on_disk["font_size"].as_integer(), Some(18));
        assert_eq!(on_disk["recent_files"].as_array().unwrap().len(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_that_is_not_toml_is_set_aside_with_its_bytes_and_the_new_file_comes_after() {
        let damaged = b"this is [not toml\n\x00\xff garbage";
        let (dir, path) = file("nottoml", damaged);
        let bak = dir.join("settings.toml.bak");
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        // Moved aside, byte for byte, and nothing is at the settings path yet.
        assert_eq!(fs::read(&bak).unwrap(), damaged);
        assert!(
            !path.exists(),
            "the new file is written only after the move"
        );
        assert_eq!(
            notices,
            vec![SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                file: path.clone(),
                kept_as: Some(bak.clone())
            }]
        );
        assert!(store.writable());
        assert_eq!(store.settings(), &AppSettings::default());
        // The first change writes the new file; the backup is still the old bytes.
        assert!(store.update(|s| s.font_size = 20).is_none());
        assert!(path.exists());
        assert_eq!(fs::read(&bak).unwrap(), damaged);
        assert_eq!(load_settings_file(&path).settings.font_size, 20);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn an_older_backup_is_replaced() {
        let (dir, path) = file("replace-bak", b"not = toml = at all");
        fs::write(dir.join("settings.toml.bak"), b"an older backup").unwrap();
        let _ = SettingsStore::load_at(Some(path));
        assert_eq!(
            fs::read(dir.join("settings.toml.bak")).unwrap(),
            b"not = toml = at all"
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_file_that_cannot_be_read_is_never_overwritten_and_nothing_is_written_this_session() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, path) = file(
            "mode000",
            b"font_size = 30\nrecent_files = [\"/mine.md\"]\n",
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read(&path).is_ok() {
            // Running as a user who can read anything (root): the condition cannot be made.
            fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
            let _ = fs::remove_dir_all(dir);
            return;
        }
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(!store.writable());
        assert_eq!(
            notices,
            vec![SettingsNotice::Unreadable {
                why: UnreadableWhy::CannotRead(std::io::ErrorKind::PermissionDenied),
                file: path.clone(),
                kept_as: None
            }]
        );
        // Ordinary actions change the copy in memory and write nothing: the file is as it was.
        assert!(store.update(|s| s.push_recent("/new.md")).is_none());
        assert!(store.update(|s| s.document_map_visible = false).is_none());
        assert_eq!(store.settings().recent_files, vec!["/new.md"]);
        assert!(
            !dir.join("settings.toml.bak").exists(),
            "nothing was moved either"
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "font_size = 30\nrecent_files = [\"/mine.md\"]\n"
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_file_that_cannot_be_moved_aside_is_left_and_nothing_is_written() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, path) = file("cannot-move", b"not toml [[[");
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
        if fs::File::create(dir.join("probe")).is_ok() {
            // Running as a user for whom the folder is writable anyway.
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
            let _ = fs::remove_dir_all(dir);
            return;
        }
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(!store.writable());
        assert!(matches!(
            &notices[..],
            [SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                kept_as: None,
                ..
            }]
        ));
        assert!(store.update(|s| s.font_size = 40).is_none());
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"not toml [[[");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn with_no_settings_folder_at_all_settings_work_and_the_user_is_told() {
        let (mut store, notices) = SettingsStore::load_at(None);
        assert_eq!(
            notices,
            vec![SettingsNotice::CannotSave {
                why: SaveWhy::NoFolder
            }]
        );
        assert!(
            store.update(|s| s.line_wrap = false).is_none(),
            "told once, at start"
        );
        assert!(!store.settings().line_wrap);
    }
}

// ── RFC-083 §10.5: one copy, one writer ──────────────────────────────────────

mod writer {
    use super::durable::scratch;
    use super::*;
    use std::fs;

    #[test]
    fn a_change_is_in_the_copy_and_on_disk_and_survives_a_restart() {
        let dir = scratch("restart");
        let path = dir.join("settings.toml");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        assert!(store.update(|s| s.push_recent("/a.md")).is_none());
        assert!(store.update(|s| s.document_map_visible = false).is_none());
        assert!(store.update(|s| s.language = Some("ja".into())).is_none());
        let (again, notices) = SettingsStore::load_at(Some(path));
        assert!(notices.is_empty());
        assert_eq!(again.settings().recent_files, vec!["/a.md"]);
        assert!(!again.settings().document_map_visible);
        assert_eq!(again.settings().language.as_deref(), Some("ja"));
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_write_that_fails_is_told_once_and_the_change_is_kept_for_the_session() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("failing");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
        if fs::File::create(dir.join("probe")).is_ok() {
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
            let _ = fs::remove_dir_all(dir);
            return;
        }
        let first = store.update(|s| s.font_size = 33);
        let second = store.update(|s| s.font_size = 34);
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            first,
            Some(SettingsNotice::CannotSave {
                why: SaveWhy::NotAllowed
            })
        );
        assert_eq!(second, None, "not told again this session");
        assert_eq!(
            store.settings().font_size,
            34,
            "the change is used all the same"
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// The regression that motivates §10: with a damaged file, an ordinary action used to write the
    /// defaults over it, so the settings were gone for good and nothing said so.
    #[test]
    fn with_a_damaged_file_opening_a_document_and_hiding_the_map_lose_nothing_silently() {
        let damaged = b"font_size = 30\nrecent_files = [\"/mine.md\", \n[[[";
        let dir = scratch("regression");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::write(&path, damaged).unwrap();

        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(notices.len(), 1, "the user is told, at start");
        // Open a document (the recent list), then hide the map: the two read-change-writes.
        let _ = store.update(|s| {
            s.push_recent_path(std::path::Path::new("/opened.md"));
        });
        let _ = store.update(|s| s.document_map_visible = false);

        assert_eq!(
            fs::read(dir.join("settings.toml.bak")).unwrap(),
            damaged,
            "the damaged bytes are still there"
        );
        let now = load_settings_file(&path);
        assert_eq!(now.outcome, Outcome::Read, "and the new file is whole");
        assert_eq!(now.settings.recent_files, vec!["/opened.md"]);
        assert!(!now.settings.document_map_visible);
        let _ = fs::remove_dir_all(dir);
    }

    /// The same, for a file that is TOML with one wrong value: the other values are never lost, and
    /// the wrong one was named at start.
    #[test]
    fn with_one_wrong_value_the_ordinary_actions_keep_every_other_value() {
        let dir = scratch("one-wrong");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::write(
            &path,
            "font_size = \"huge\"\nline_wrap = false\nrecent_files = [\"/mine.md\"]\nlanguage = \"ja\"\n",
        )
        .unwrap();
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(
            notices,
            vec![SettingsNotice::Repaired {
                reset: vec![SettingValue::FontSize]
            }]
        );
        let _ = store.update(|s| {
            s.push_recent("/opened.md");
        });
        let now = load_settings_file(&path).settings;
        assert!(!now.line_wrap);
        assert_eq!(now.recent_files, vec!["/opened.md", "/mine.md"]);
        assert_eq!(now.language.as_deref(), Some("ja"));
        assert_eq!(now.font_size, 14, "the wrong value is the default now");
        let _ = fs::remove_dir_all(dir);
    }
}

// ── RFC-083 §10.7: the language ──────────────────────────────────────────────

mod language {
    use super::*;
    use crate::locale::startup_locale;
    use omriss_ui::i18n::Locale;

    #[test]
    fn absent_means_follow_the_computer() {
        let s = AppSettings::default();
        assert_eq!(s.language, None);
        assert_eq!(startup_locale(&s, Locale::Ja), Locale::Ja);
        assert_eq!(startup_locale(&s, Locale::En), Locale::En);
    }

    #[test]
    fn a_chosen_language_wins_over_the_computers() {
        let s = AppSettings {
            language: Some("ja".into()),
            ..AppSettings::default()
        };
        assert_eq!(startup_locale(&s, Locale::En), Locale::Ja);
        let s = AppSettings {
            language: Some("en".into()),
            ..AppSettings::default()
        };
        assert_eq!(startup_locale(&s, Locale::Ja), Locale::En);
    }

    #[test]
    fn choosing_stores_the_tag_and_it_is_restored_at_restart() {
        let dir = super::durable::scratch("lang");
        let path = dir.join("settings.toml");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        let _ = store.update(|s| s.language = Some(Locale::Ja.tag().to_string()));
        let (again, notices) = SettingsStore::load_at(Some(path));
        assert!(notices.is_empty());
        assert_eq!(startup_locale(again.settings(), Locale::En), Locale::Ja);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_unknown_tag_is_reset_with_the_notice_and_the_language_is_detected() {
        let dir = super::durable::scratch("lang-unknown");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        std::fs::write(&path, "language = \"fr\"\nfont_size = 19\n").unwrap();
        let (store, notices) = SettingsStore::load_at(Some(path));
        assert_eq!(
            notices,
            vec![SettingsNotice::Repaired {
                reset: vec![SettingValue::Language]
            }]
        );
        assert_eq!(store.settings().language, None);
        assert_eq!(store.settings().font_size, 19);
        assert_eq!(startup_locale(store.settings(), Locale::Ja), Locale::Ja);
        let _ = std::fs::remove_dir_all(dir);
    }
}

// ── RFC-083 §10.6: the notice is in words, in both languages ─────────────────

mod notice_text {
    use super::*;
    use crate::shell::settings_notice::settings_notice_text;
    use omriss_ui::i18n::Locale;
    use std::path::PathBuf;

    fn every_notice() -> Vec<SettingsNotice> {
        vec![
            SettingsNotice::Repaired {
                reset: SettingValue::ALL.to_vec(),
            },
            SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                file: PathBuf::from("/home/me/.config/omriss/settings.toml"),
                kept_as: Some(PathBuf::from("/home/me/.config/omriss/settings.toml.bak")),
            },
            SettingsNotice::Unreadable {
                why: UnreadableWhy::CannotRead(std::io::ErrorKind::PermissionDenied),
                file: PathBuf::from("/home/me/.config/omriss/settings.toml"),
                kept_as: None,
            },
            SettingsNotice::CannotSave {
                why: SaveWhy::NotAllowed,
            },
            SettingsNotice::CannotSave {
                why: SaveWhy::StorageFull,
            },
            SettingsNotice::CannotSave {
                why: SaveWhy::NoFolder,
            },
            SettingsNotice::CannotSave {
                why: SaveWhy::Other,
            },
        ]
    }

    #[test]
    fn every_notice_has_words_in_both_locales_with_nothing_left_unfilled() {
        for locale in Locale::ALL {
            for notice in every_notice() {
                let text = settings_notice_text(*locale, &notice);
                assert!(
                    !text.contains('{')
                        && !["settings.notice", "settings.name", "settings.why"]
                            .iter()
                            .any(|key| text.contains(key)),
                    "{locale:?}: {text}"
                );
                assert!(text.chars().count() > 20, "{locale:?}: {text}");
            }
        }
    }

    #[test]
    fn the_repaired_notice_names_each_reset_value_in_words() {
        let reset = vec![SettingValue::FontSize, SettingValue::Language];
        let en = settings_notice_text(
            Locale::En,
            &SettingsNotice::Repaired {
                reset: reset.clone(),
            },
        );
        assert!(
            en.contains("text size") && en.contains("the language"),
            "{en}"
        );
        let ja = settings_notice_text(Locale::Ja, &SettingsNotice::Repaired { reset });
        assert!(ja.contains("文字の大きさ") && ja.contains("言語"), "{ja}");
    }

    #[test]
    fn the_unreadable_notice_gives_the_full_path_of_the_kept_file() {
        let notice = SettingsNotice::Unreadable {
            why: UnreadableWhy::NotToml,
            file: PathBuf::from("/c/settings.toml"),
            kept_as: Some(PathBuf::from("/c/settings.toml.bak")),
        };
        for locale in Locale::ALL {
            assert!(settings_notice_text(*locale, &notice).contains("/c/settings.toml.bak"));
        }
    }

    #[test]
    fn a_file_left_in_place_says_so_and_that_nothing_is_saved_this_session() {
        let notice = SettingsNotice::Unreadable {
            why: UnreadableWhy::CannotRead(std::io::ErrorKind::PermissionDenied),
            file: PathBuf::from("/c/settings.toml"),
            kept_as: None,
        };
        let en = settings_notice_text(Locale::En, &notice);
        assert!(
            en.contains("/c/settings.toml") && en.contains("will not save"),
            "{en}"
        );
        let ja = settings_notice_text(Locale::Ja, &notice);
        assert!(
            ja.contains("/c/settings.toml") && ja.contains("保存しません"),
            "{ja}"
        );
    }
}

// ── RFC-083 §10.5: the source says where the file is read and written ────────

mod one_reader_one_writer {
    use std::path::{Path, PathBuf};

    fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    /// Every non-test source of the app, as (path relative to `src` with `/`, code before its tests).
    fn app_code() -> Vec<(String, String)> {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        sources(&src, &mut files);
        files
            .into_iter()
            .filter(|f| {
                let name = f.file_name().unwrap().to_string_lossy().into_owned();
                !name.ends_with("tests.rs") && !name.ends_with("_tests.rs")
            })
            .map(|f| {
                let text = std::fs::read_to_string(&f).unwrap().replace("\r\n", "\n");
                let code = text.split("#[cfg(test)]").next().unwrap().to_string();
                let code: String = code
                    .lines()
                    .filter(|l| !l.trim_start().starts_with("//"))
                    .map(|l| format!("{l}\n"))
                    .collect();
                let rel = f
                    .strip_prefix(&src)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                (rel, code)
            })
            .collect()
    }

    fn files_with(needle: &str) -> Vec<String> {
        app_code()
            .into_iter()
            .filter(|(_, code)| code.contains(needle))
            .map(|(f, _)| f)
            .collect()
    }

    #[test]
    fn only_start_up_loads_the_settings_file() {
        // The one load is `SettingsStore::load()` in `main.rs`; `load_at` is the loader's own seam and
        // `load_settings_file` is the reader, both inside `storage/settings`.
        assert_eq!(files_with("SettingsStore::load("), vec!["main.rs"]);
        for needle in ["load_settings_file(", "SettingsStore::load_at("] {
            let found = files_with(needle);
            assert!(
                found.iter().all(|f| f.starts_with("storage/settings/")),
                "{needle} is used outside the settings module: {found:?}"
            );
        }
        // The old read-change-write paths do not come back.
        for needle in [
            "AppSettings::load",
            "load_from(",
            "remember_document_map_in",
            ".save()",
        ] {
            assert!(
                files_with(needle).is_empty(),
                "{needle} is a read-change-write path: {:?}",
                files_with(needle)
            );
        }
    }

    #[test]
    fn the_settings_are_written_in_one_place_and_changed_through_one_function() {
        // The file is written by the store, and by nothing else.
        let writers = files_with("write_settings(");
        assert!(
            writers.iter().all(|f| f == "storage/settings/store.rs"),
            "{writers:?}"
        );
        // Every change goes through `change_settings`; the store's `update` has one caller.
        let callers = files_with(".update(");
        let callers: Vec<_> = callers
            .into_iter()
            .filter(|f| {
                app_code()
                    .iter()
                    .find(|(p, _)| p == f)
                    .is_some_and(|(_, code)| code.contains("settings.write().update("))
            })
            .collect();
        assert_eq!(callers, vec!["shell/app_ctx.rs"], "{callers:?}");
        // And the shell's writers use it: opening a file, hiding the map, choosing a language.
        for (file, needle) in [
            ("shell/actions.rs", "change_settings(ctx"),
            ("shell/dispatch.rs", "change_settings(ctx"),
            ("shell/app.rs", "change_settings(ctx"),
        ] {
            assert!(
                files_with(needle).contains(&file.to_string()),
                "{file} does not use {needle}"
            );
        }
    }
}
