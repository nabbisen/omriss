use super::*;
use crate::storage::settings::SettingsUpdate;

/// A text size by its percent: one of those offered.
fn pct(percent: i64) -> omriss_ui::TextSize {
    omriss_ui::TextSize::from_percent(percent).expect("an offered size")
}

/// The first notice a change produced, if any.
fn told(update: SettingsUpdate) -> Option<SettingsNotice> {
    update.notices.into_iter().next()
}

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
        s.text_size = pct(125);
        write_settings(&path, &s).unwrap();
        let back = load_settings_file(&path, false);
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
                text_size: pct(150),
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
        let loaded = load_settings_file(&dir.join("settings.toml"), false);
        assert_eq!(loaded.outcome, Outcome::Read);
        assert_eq!(loaded.settings, AppSettings::default());
    }

    #[test]
    fn a_file_from_before_the_newer_fields_loads_unchanged() {
        // What 0.17.0 wrote: no document_map_visible, no language.
        let (dir, path) = file(
            "old",
            b"recent_files = [\"/a.md\"]\ntext_size = 125\nline_wrap = false\n",
        );
        let loaded = load_settings_file(&path, false);
        assert_eq!(loaded.outcome, Outcome::Read, "absent is not wrong");
        let s = loaded.settings;
        assert_eq!(s.recent_files, vec!["/a.md"]);
        assert_eq!(s.text_size, pct(125));
        assert!(!s.line_wrap);
        assert!(s.document_map_visible);
        assert_eq!(s.language, None);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn one_wrong_value_resets_that_value_only_and_names_it() {
        for (wrong, which) in [
            ("text_size = \"big\"", SettingValue::TextSize),
            ("text_size = 300", SettingValue::TextSize),
            ("text_size = -2", SettingValue::TextSize),
            ("line_wrap = \"yes\"", SettingValue::LineWrap),
            ("document_map_visible = 3", SettingValue::DocumentMap),
            ("recent_files = 5", SettingValue::RecentFiles),
            ("language = \"fr\"", SettingValue::Language),
            ("language = 7", SettingValue::Language),
        ] {
            // Everything else in the file is right and unusual, so that "kept" is visible.
            let mut lines = vec![
                "recent_files = [\"/kept.md\"]",
                "text_size = 150",
                "line_wrap = false",
                "document_map_visible = false",
                "language = \"ja\"",
            ];
            let key = wrong.split(' ').next().unwrap();
            lines.retain(|l| !l.starts_with(key));
            lines.push(wrong);
            let (dir, path) = file("wrong", lines.join("\n").as_bytes());
            let loaded = load_settings_file(&path, false);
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
                s.text_size,
                if which == SettingValue::TextSize {
                    defaults.text_size
                } else {
                    pct(150)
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
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn several_wrong_values_are_all_named_and_the_rest_kept() {
        let (dir, path) = file(
            "several",
            b"text_size = \"x\"\nline_wrap = 1\nrecent_files = [\"/a.md\"]\n",
        );
        let loaded = load_settings_file(&path, false);
        assert_eq!(
            loaded.outcome,
            Outcome::Repaired {
                reset: vec![SettingValue::TextSize, SettingValue::LineWrap]
            }
        );
        assert_eq!(loaded.settings.recent_files, vec!["/a.md"]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_recent_list_with_one_wrong_entry_keeps_the_others_and_is_named() {
        let (dir, path) = file("list", b"recent_files = [\"/a.md\", 3, \"/b.md\"]\n");
        let loaded = load_settings_file(&path, false);
        assert_eq!(loaded.settings.recent_files, vec!["/a.md", "/b.md"]);
        assert_eq!(
            loaded.outcome,
            Outcome::Repaired {
                reset: vec![SettingValue::SomeRecentFiles]
            },
            "named as some entries of the list: the others are used"
        );
        // A list with no entry that is text is named whole.
        let (dir2, path2) = file("list-none", b"recent_files = [1, 2]\n");
        assert_eq!(
            load_settings_file(&path2, false).outcome,
            Outcome::Repaired {
                reset: vec![SettingValue::RecentFiles]
            }
        );
        let _ = fs::remove_dir_all(dir2);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_byte_order_mark_is_not_part_of_the_text() {
        let (dir, path) = file("bom", b"\xEF\xBB\xBFtext_size = 150\n");
        let loaded = load_settings_file(&path, false);
        assert_eq!(loaded.outcome, Outcome::Read);
        assert_eq!(loaded.settings.text_size, pct(150));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn keys_this_version_does_not_know_survive_a_load_and_a_save() {
        let text = "text_size = 125\nfuture_flag = true\nfuture_name = \"x\"\n\
                    future_list = [1, 2, 3]\n[future_table]\nnested = \"kept\"\nn = 4.5\n";
        let (dir, path) = file("unknown", text.as_bytes());
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(notices.is_empty());
        // An ordinary change, then read the file back as a newer omriss would.
        assert!(told(store.update(SettingChange::Opened("/a.md".to_string()))).is_none());
        let on_disk: toml::Table = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let before: toml::Table = toml::from_str(text).unwrap();
        for key in ["future_flag", "future_name", "future_list", "future_table"] {
            assert_eq!(on_disk[key], before[key], "{key} must come back as it was");
        }
        assert_eq!(on_disk["text_size"].as_integer(), Some(125));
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
                kept_as: Some(bak.clone()),
                at_start: true,
            }]
        );
        assert_eq!(store.settings(), &AppSettings::default());
        // The first change writes the new file; the backup is still the old bytes.
        assert!(told(store.update(SettingChange::TextSize(pct(150)))).is_none());
        assert!(path.exists());
        assert_eq!(fs::read(&bak).unwrap(), damaged);
        assert_eq!(
            load_settings_file(&path, false).settings.text_size,
            pct(150)
        );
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
    fn a_file_that_cannot_be_read_is_never_overwritten_and_what_is_changed_waits_to_be_written() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, path) = file(
            "mode000",
            b"text_size = 150\nrecent_files = [\"/mine.md\"]\n",
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read(&path).is_ok() {
            // Running as a user who can read anything (root): the condition cannot be made.
            fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
            let _ = fs::remove_dir_all(dir);
            return;
        }
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(
            notices,
            vec![SettingsNotice::Unreadable {
                why: UnreadableWhy::CannotRead(std::io::ErrorKind::PermissionDenied),
                file: path.clone(),
                kept_as: None,
                at_start: true,
            }]
        );
        // Ordinary actions change the copy in memory and write nothing this time: the file is as it was.
        assert!(told(store.update(SettingChange::Opened("/new.md".to_string()))).is_none());
        assert!(told(store.update(SettingChange::DocumentMap(false))).is_none());
        assert_eq!(store.settings().recent_files, vec!["/new.md"]);
        assert!(
            !dir.join("settings.toml.bak").exists(),
            "nothing was moved either"
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "text_size = 150\nrecent_files = [\"/mine.md\"]\n"
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_file_that_cannot_be_moved_aside_is_left_and_is_not_written_this_time() {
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
        assert!(matches!(
            &notices[..],
            [SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                kept_as: None,
                ..
            }]
        ));
        assert!(told(store.update(SettingChange::TextSize(pct(100)))).is_none());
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
            told(store.update(SettingChange::LineWrap(false))).is_none(),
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
        assert!(told(store.update(SettingChange::Opened("/a.md".to_string()))).is_none());
        assert!(told(store.update(SettingChange::DocumentMap(false))).is_none());
        assert!(told(store.update(SettingChange::Language("ja".to_string()))).is_none());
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
        let first = told(store.update(SettingChange::TextSize(pct(125))));
        let second = told(store.update(SettingChange::TextSize(pct(150))));
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            first,
            Some(SettingsNotice::CannotSave {
                why: SaveWhy::NotAllowed
            })
        );
        assert_eq!(second, None, "not told again this session");
        assert_eq!(
            store.settings().text_size,
            pct(150),
            "the change is used all the same"
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// The regression that motivates §10: with a damaged file, an ordinary action used to write the
    /// defaults over it, so the settings were gone for good and nothing said so.
    #[test]
    fn with_a_damaged_file_opening_a_document_and_hiding_the_map_lose_nothing_silently() {
        let damaged = b"text_size = 150\nrecent_files = [\"/mine.md\", \n[[[";
        let dir = scratch("regression");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::write(&path, damaged).unwrap();

        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(notices.len(), 1, "the user is told, at start");
        // Open a document (the recent list), then hide the map: the two read-change-writes.
        let _ = store.update(SettingChange::Opened("/opened.md".to_string()));
        let _ = store.update(SettingChange::DocumentMap(false));

        assert_eq!(
            fs::read(dir.join("settings.toml.bak")).unwrap(),
            damaged,
            "the damaged bytes are still there"
        );
        let now = load_settings_file(&path, false);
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
            "text_size = \"huge\"\nline_wrap = false\nrecent_files = [\"/mine.md\"]\nlanguage = \"ja\"\n",
        )
        .unwrap();
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(
            notices,
            vec![SettingsNotice::Repaired {
                reset: vec![SettingValue::TextSize]
            }]
        );
        let _ = store.update(SettingChange::Opened("/opened.md".to_string()));
        let now = load_settings_file(&path, false).settings;
        assert!(!now.line_wrap);
        assert_eq!(now.recent_files, vec!["/opened.md", "/mine.md"]);
        assert_eq!(now.language.as_deref(), Some("ja"));
        assert_eq!(
            now.text_size,
            pct(100),
            "the wrong value is the default now"
        );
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
        let _ = store.update(SettingChange::Language(Locale::Ja.tag().to_string()));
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
        std::fs::write(&path, "language = \"fr\"\ntext_size = 150\n").unwrap();
        let (store, notices) = SettingsStore::load_at(Some(path));
        assert_eq!(
            notices,
            vec![SettingsNotice::Repaired {
                reset: vec![SettingValue::Language]
            }]
        );
        assert_eq!(store.settings().language, None);
        assert_eq!(store.settings().text_size, pct(150));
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
                at_start: true,
            },
            SettingsNotice::Unreadable {
                why: UnreadableWhy::CannotRead(std::io::ErrorKind::PermissionDenied),
                file: PathBuf::from("/home/me/.config/omriss/settings.toml"),
                kept_as: None,
                at_start: true,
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
        let reset = vec![SettingValue::TextSize, SettingValue::Language];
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
            at_start: true,
        };
        for locale in Locale::ALL {
            assert!(settings_notice_text(*locale, &notice).contains("/c/settings.toml.bak"));
        }
    }

    #[test]
    fn a_file_left_in_place_says_so_and_that_what_you_change_waits_for_the_file() {
        let notice = |at_start| SettingsNotice::Unreadable {
            why: UnreadableWhy::CannotRead(std::io::ErrorKind::PermissionDenied),
            file: PathBuf::from("/c/settings.toml"),
            kept_as: None,
            at_start,
        };
        let en = settings_notice_text(Locale::En, &notice(true));
        assert!(
            en.contains("/c/settings.toml")
                && en.contains("is using its starting settings")
                && en.contains(
                    "What you change is used now and saved when omriss can read the file again"
                ),
            "{en}"
        );
        // It does not say that nothing is saved in this session: that is not so any more (§12.2).
        assert!(!en.contains("this session"), "{en}");
        let ja = settings_notice_text(Locale::Ja, &notice(true));
        assert!(
            ja.contains("/c/settings.toml")
                && ja.contains("初期の設定")
                && ja.contains("読み込めるようになったとき"),
            "{ja}"
        );
        assert!(!ja.contains("今回は設定を保存しません"), "{ja}");
        // At a write the session is not on the starting settings, and the notice does not say so.
        let later = settings_notice_text(Locale::En, &notice(false));
        assert!(!later.contains("starting settings"), "{later}");
        assert!(
            later.contains("saved when omriss can read the file again"),
            "{later}"
        );
        // A file that could not be *read* is not said to be "not set aside" (RFC-083 §11.4): nothing
        // was tried on it. The could-not-move words are for the could-not-move case.
        assert!(!en.contains("set it aside"), "{en}");
        for at_start in [true, false] {
            let not_moved = SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                file: PathBuf::from("/c/settings.toml"),
                kept_as: None,
                at_start,
            };
            let text = settings_notice_text(Locale::En, &not_moved);
            assert!(
                text.contains("could not set it aside")
                    && text.contains("saved when omriss can set the file aside")
                    && !text.contains("this session"),
                "{text}"
            );
        }
        // Set aside: at start it is also on the starting settings; at a write it only says where the old file is.
        let kept = |at_start| SettingsNotice::Unreadable {
            why: UnreadableWhy::NotToml,
            file: PathBuf::from("/c/settings.toml"),
            kept_as: Some(PathBuf::from("/c/settings.toml.bak")),
            at_start,
        };
        assert!(settings_notice_text(Locale::En, &kept(true)).contains("starting settings"));
        let kept_later = settings_notice_text(Locale::En, &kept(false));
        assert!(
            kept_later.contains("/c/settings.toml.bak")
                && !kept_later.contains("starting settings"),
            "{kept_later}"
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

    /// Every non-test source of the app, as (path relative to `src` with `/`, code without its test modules).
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
                let code =
                    omriss_source_text::without_test_modules(&std::fs::read_to_string(&f).unwrap());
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
        let mut files: Vec<String> = app_code()
            .into_iter()
            .filter(|(_, code)| code.contains(needle))
            .map(|(f, _)| f)
            .collect();
        files.sort(); // the directory's own order differs between systems (and between runs on one)
        files
    }

    #[test]
    fn only_the_store_reads_the_settings_file() {
        // The start-up load is `SettingsStore::load()` in `main.rs`; `load_at` is the loader's own seam.
        // The reader, `load_settings_file`, is called by the store at start and before each write
        // (RFC-083 §11.1), and by nothing outside `storage/settings`.
        assert_eq!(files_with("SettingsStore::load("), vec!["main.rs"]);
        for needle in ["load_settings_file(", "SettingsStore::load_at("] {
            let found = files_with(needle);
            assert!(
                found.iter().all(|f| f.starts_with("storage/settings/")),
                "{needle} is used outside the settings module: {found:?}"
            );
        }
        let store = app_code()
            .into_iter()
            .find(|(f, _)| f == "storage/settings/store.rs")
            .unwrap()
            .1;
        assert_eq!(
            store.matches("load_settings_file(").count(),
            2,
            "the store reads the file at start and in `update`, and nowhere else"
        );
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
        // The file is written by the store, and by nothing else: the durable write is called with the
        // settings path in one function of the store, and the only other files that name the durable
        // write are the document's own (RFC-083 §12.6: this reads the real write path, not a test
        // fixture's name).
        let mut durable = files_with("write_durably");
        durable.sort(); // the directory's own order differs between systems
        assert_eq!(
            durable,
            vec![
                "file/durable_write.rs",
                "file/file_dialog.rs",
                // The document's save runs off the window's thread and names the durable write as its default
                // (RFC-093 §4.1); it is the document's own, as `file_dialog.rs` is.
                "shell/save_flow.rs",
                "storage/settings/store.rs"
            ],
            "{durable:?}"
        );
        let store = app_code()
            .into_iter()
            .find(|(f, _)| f == "storage/settings/store.rs")
            .unwrap()
            .1;
        assert_eq!(store.matches("write_durably(").count(), 1, "{store}");
        assert!(store.matches("write_text(").count() > 0);
        let settings_path = files_with("settings_path()");
        assert!(
            settings_path
                .iter()
                .all(|f| f.starts_with("storage/settings")),
            "the settings file's path is used outside the settings module: {settings_path:?}"
        );
        let write_text = files_with("write_text(");
        assert_eq!(
            write_text,
            vec!["storage/settings/store.rs"],
            "{write_text:?}"
        );
        // Every change goes through `change_settings`, which is the settings writer's (RFC-093 §4.6): the store's
        // three steps, `begin`, the write and `finish`, are called in one place, and `update` (the three in a row, for a
        // close and a test) has one caller. **Any** call of a method called `update` is looked at, whatever its receiver
        // is called, and a path call too: a second caller, spelled in any way, fails here and is decided on.
        let callers = files_with(".update(");
        assert_eq!(callers, vec!["shell/settings_writer.rs"], "{callers:?}");
        // (The store's own `update` is the three in a row.)
        let begins = files_with(".begin(");
        assert_eq!(
            begins,
            vec!["shell/settings_writer.rs", "storage/settings/store.rs"],
            "{begins:?}"
        );
        let finishes = files_with(".finish(");
        assert_eq!(
            finishes,
            vec!["shell/settings_writer.rs", "storage/settings/store.rs"],
            "{finishes:?}"
        );
        let writer = app_code()
            .into_iter()
            .find(|(f, _)| f == "shell/settings_writer.rs")
            .unwrap()
            .1;
        assert_eq!(writer.matches(".update(").count(), 1, "{writer}");
        assert!(writer.contains("settings.write().update(change)"));
        assert!(writer.contains("settings.write().begin(change)"));
        assert!(writer.contains("settings.write().finish(ran)"));
        assert!(
            files_with("SettingsStore::update(").is_empty(),
            "the store's update is called as a method, in one place"
        );
        // And the shell's writers use it: opening a file, hiding the map, choosing a language.
        for (file, needle) in [
            ("shell/actions.rs", "change_settings(ctx"),
            ("shell/dispatch.rs", "change_settings(ctx"),
            ("shell/settings_dialog.rs", "change_settings(ctx"),
        ] {
            assert!(
                files_with(needle).contains(&file.to_string()),
                "{file} does not use {needle}"
            );
        }
    }
}

// ── RFC-083 §11: two processes, values kept, edits in place, notices that are true ──────────────────

mod round_two {
    use super::durable::scratch;
    use super::*;
    use crate::storage::settings::SettingsUpdate;
    use omriss_ui::i18n::Locale;
    use std::fs;
    use std::path::{Path, PathBuf};

    pub(super) fn dir_with(label: &str, text: &[u8]) -> (PathBuf, PathBuf) {
        let dir = scratch(label);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::write(&path, text).unwrap();
        (dir, path)
    }

    pub(super) fn text(path: &Path) -> String {
        fs::read_to_string(path).unwrap()
    }

    pub(super) fn open(store: &mut SettingsStore, file: &str) -> SettingsUpdate {
        store.update(SettingChange::Opened(file.to_string()))
    }

    // ── 1. Two omriss processes do not overwrite each other ──

    /// The defect: each process wrote its whole start-up copy, so B's list, without what A had just
    /// opened, removed it. Two stores on one path stand for the two processes.
    #[test]
    fn two_stores_on_one_path_with_interleaved_changes_lose_nothing() {
        let dir = scratch("two-processes");
        let path = dir.join("settings.toml");
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        let (mut b, _) = SettingsStore::load_at(Some(path.clone()));

        open(&mut a, "/from-a-1.md");
        open(&mut b, "/from-b-1.md");
        a.update(SettingChange::Language("ja".to_string()));
        open(&mut b, "/from-b-2.md");
        b.update(SettingChange::DocumentMap(false));
        open(&mut a, "/from-a-2.md");

        let (end, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(notices.is_empty(), "{notices:?}");
        assert_eq!(
            end.settings().recent_files,
            vec![
                "/from-a-2.md",
                "/from-b-2.md",
                "/from-b-1.md",
                "/from-a-1.md"
            ],
            "every open is in the list, newest first"
        );
        assert_eq!(end.settings().language.as_deref(), Some("ja"));
        assert!(!end.settings().document_map_visible);
        // The copy a process holds is what it wrote: it has the other's changes too.
        assert_eq!(a.settings(), end.settings());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_language_chosen_in_one_process_is_not_undone_by_the_others_next_open() {
        let dir = scratch("language-race");
        let path = dir.join("settings.toml");
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        let (mut b, _) = SettingsStore::load_at(Some(path.clone()));
        a.update(SettingChange::Language("ja".to_string()));
        open(&mut b, "/x.md");
        assert!(text(&path).contains("language = \"ja\""), "{}", text(&path));
        let _ = fs::remove_dir_all(dir);
    }

    /// The read at a write is handled as at start: a file that became not-TOML is set aside first.
    #[test]
    fn a_file_that_turned_into_garbage_meanwhile_is_set_aside_at_the_next_write() {
        let (dir, path) = dir_with("garbage-later", b"text_size = 125\n");
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(notices.is_empty());
        let damaged = b"[[[ not toml \xff";
        fs::write(&path, damaged).unwrap();
        let update = open(&mut store, "/x.md");
        assert_eq!(
            update.notices,
            vec![SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                file: path.clone(),
                kept_as: Some(dir.join("settings.toml.bak")),
                at_start: false,
            }]
        );
        assert!(update.saved);
        assert_eq!(fs::read(dir.join("settings.toml.bak")).unwrap(), damaged);
        let now = load_settings_file(&path, false).settings;
        assert_eq!(now.recent_files, vec!["/x.md"]);
        // §12.3: with nothing to merge with, the session's own settings are written, not the defaults.
        assert_eq!(
            now.text_size,
            pct(125),
            "the session's text size was in the file at start"
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// §12.2: a file that cannot be read is not written *this time*. It is tried again at the next
    /// change, and the changes made meanwhile are written then.
    #[cfg(unix)]
    #[test]
    fn a_file_that_cannot_be_read_at_a_write_is_not_written_this_time_and_is_at_the_next() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, path) = dir_with("unreadable-later", b"text_size = 125\n");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read(&path).is_ok() {
            fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
            let _ = fs::remove_dir_all(dir);
            return;
        }
        let update = open(&mut store, "/x.md");
        assert!(!update.saved);
        assert!(matches!(
            &update.notices[..],
            [SettingsNotice::Unreadable {
                why: UnreadableWhy::CannotRead(_),
                kept_as: None,
                at_start: false,
                ..
            }]
        ));
        // Still unreadable: not written again, and not told again.
        let again = open(&mut store, "/y.md");
        assert!(!again.saved && again.notices.is_empty(), "{again:?}");
        // The lock goes (a scanner, a sync client): the next change writes, the earlier ones with it.
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        let later = store.update(SettingChange::DocumentMap(false));
        assert!(later.saved, "{later:?}");
        let on_disk = load_settings_file(&path, false).settings;
        assert_eq!(on_disk.text_size, pct(125), "what the file held is kept");
        assert_eq!(on_disk.recent_files, vec!["/y.md", "/x.md"]);
        assert!(!on_disk.document_map_visible);
        let _ = fs::remove_dir_all(dir);
    }

    // ── 2. A value this build cannot read is kept as written ──

    #[test]
    fn a_language_a_newer_omriss_wrote_stays_in_the_file_through_every_other_write() {
        let (dir, path) = dir_with(
            "newer-language",
            b"language = \"fr\"\ntext_size = 125\nfuture_flag = true\n",
        );
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        let named = vec![SettingsNotice::Repaired {
            reset: vec![SettingValue::Language],
        }];
        assert_eq!(notices, named);
        assert_eq!(
            store.settings().language,
            None,
            "this session uses the starting value"
        );

        open(&mut store, "/a.md");
        store.update(SettingChange::DocumentMap(false));
        let after = text(&path);
        assert!(after.contains("language = \"fr\"\n"), "{after}");
        assert!(after.contains("future_flag = true\n"), "{after}");

        // Every start while the file holds it says so: true each time.
        let (_, again) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(again, named);

        // Until this build writes that setting itself: a choice in the language list.
        store.update(SettingChange::Language("ja".to_string()));
        let end = text(&path);
        assert!(
            end.contains("language = \"ja\"") && !end.contains("\"fr\""),
            "{end}"
        );
        let (_, last) = SettingsStore::load_at(Some(path));
        assert!(last.is_empty(), "{last:?}");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn every_value_this_build_cannot_read_stays_until_that_setting_is_written() {
        let wrong = "recent_files = 5\ntext_size = \"huge\"\nline_wrap = \"yes\"\n\
                     document_map_visible = 3\nlanguage = 7\n";
        for (change, key) in [
            (
                SettingChange::Opened("/x.md".to_string()),
                "recent_files = 5",
            ),
            (SettingChange::TextSize(pct(150)), "text_size = \"huge\""),
            (SettingChange::LineWrap(false), "line_wrap = \"yes\""),
            (
                SettingChange::DocumentMap(false),
                "document_map_visible = 3",
            ),
            (SettingChange::Language("en".to_string()), "language = 7"),
        ] {
            let (dir, path) = dir_with("every-wrong", wrong.as_bytes());
            let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
            store.update(change.clone());
            let after = text(&path);
            // The one that was written is replaced; each of the others is as it was.
            for other in wrong.lines().filter(|l| *l != key) {
                assert!(
                    after.contains(other),
                    "{change:?}: {other} is gone from\n{after}"
                );
            }
            assert!(
                !after.contains(key),
                "{change:?}: {key} was not replaced\n{after}"
            );
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn a_recent_list_with_bad_entries_keeps_the_good_ones_and_loses_the_bad_at_the_next_open() {
        let (dir, path) = dir_with("list-bad", b"recent_files = [\"/a.md\", 3, \"/b.md\"]\n");
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(
            notices,
            vec![SettingsNotice::Repaired {
                reset: vec![SettingValue::SomeRecentFiles]
            }]
        );
        assert_eq!(store.settings().recent_files, vec!["/a.md", "/b.md"]);
        store.update(SettingChange::TextSize(pct(125)));
        assert!(
            text(&path).contains("recent_files = [\"/a.md\", 3, \"/b.md\"]"),
            "{}",
            text(&path)
        );
        open(&mut store, "/c.md");
        let (again, notices) = SettingsStore::load_at(Some(path));
        assert!(notices.is_empty(), "{notices:?}");
        assert_eq!(
            again.settings().recent_files,
            vec!["/c.md", "/a.md", "/b.md"]
        );
        let _ = fs::remove_dir_all(dir);
    }

    // ── 3. Comments, key order and formatting are kept ──

    #[test]
    fn a_hand_edited_file_keeps_its_comments_order_and_spacing_and_only_the_changed_value_changes()
    {
        let original = "# my omriss settings\r\n\
                        text_size   =   125   # I like it big\r\n\
                        \r\n\
                        [future]\r\n\
                        # a newer omriss's table\r\n\
                        nested = 'kept'\r\n\
                        \r\n\
                        # ---\r\n";
        let (dir, path) = dir_with("hand-edited", original.as_bytes());
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        store.update(SettingChange::TextSize(pct(150)));
        let after = text(&path);
        assert_eq!(
            after,
            original.replace("text_size   =   125   #", "text_size   =   150   #"),
            "only the value's own text changed"
        );
        // A setting that was not in the file is added among the top-level keys (a key after a table
        // header would belong to the table), and nothing else changes.
        store.update(SettingChange::LineWrap(false));
        assert_eq!(
            text(&path),
            after.replace("big\r\n", "big\r\nline_wrap = false\r\n")
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_byte_order_mark_the_file_began_with_does_not_stop_an_edit_and_is_kept() {
        let (dir, path) = dir_with("bom-edit", b"\xEF\xBB\xBFtext_size = 125\n");
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(notices.is_empty());
        let update = store.update(SettingChange::TextSize(pct(150)));
        assert!(update.saved && update.notices.is_empty(), "{update:?}");
        assert_eq!(
            load_settings_file(&path, false).settings.text_size,
            pct(150)
        );
        assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFtext_size = 150\n");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_new_file_holds_every_setting() {
        let dir = scratch("new-file");
        let path = dir.join("settings.toml");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        open(&mut store, "/a.md");
        let t = text(&path);
        for key in [
            "recent_files",
            "text_size",
            "line_wrap",
            "document_map_visible",
        ] {
            assert!(t.contains(key), "{key} missing from\n{t}");
        }
        assert!(
            !t.contains("language"),
            "no language chosen: none written\n{t}"
        );
        let _ = fs::remove_dir_all(dir);
    }

    // ── 4. Notices that are true ──

    /// A write that failed is kept for the session, told once, and tried again at the next write; the
    /// notice goes when one succeeds.
    #[cfg(unix)]
    #[test]
    fn a_failed_write_is_told_once_tried_again_and_the_earlier_change_is_not_lost() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("retry");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
        if fs::File::create(dir.join("probe")).is_ok() {
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
            let _ = fs::remove_dir_all(dir);
            return;
        }
        let first = store.update(SettingChange::TextSize(pct(125)));
        assert!(!first.saved);
        assert_eq!(
            first.notices,
            vec![SettingsNotice::CannotSave {
                why: SaveWhy::NotAllowed
            }]
        );
        let second = open(&mut store, "/x.md");
        assert!(!second.saved && second.notices.is_empty(), "told once");

        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        let third = store.update(SettingChange::LineWrap(false));
        assert!(third.saved, "the next write that can be, is: {third:?}");
        let on_disk = load_settings_file(&path, false).settings;
        assert_eq!(
            on_disk.text_size,
            pct(125),
            "the change that could not be written was written"
        );
        assert_eq!(on_disk.recent_files, vec!["/x.md"]);
        assert!(!on_disk.line_wrap);

        // A success re-arms the notice: a later failure is told again (the first one was removed).
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
        let fourth = store.update(SettingChange::TextSize(pct(100)));
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            fourth.notices,
            vec![SettingsNotice::CannotSave {
                why: SaveWhy::NotAllowed
            }]
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// A non-empty directory where the backup goes: the move-aside fails on every platform, and as
    /// root (a permission trick does neither).
    #[test]
    fn a_non_empty_directory_at_the_backup_makes_the_move_aside_fail_and_the_file_is_left() {
        let (dir, path) = dir_with("bak-is-dir", b"not toml [[[");
        let bak = dir.join("settings.toml.bak");
        fs::create_dir_all(&bak).unwrap();
        fs::write(bak.join("in-the-way"), b"x").unwrap();
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(
            notices,
            vec![SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                file: path.clone(),
                kept_as: None,
                at_start: true,
            }]
        );
        let update = open(&mut store, "/x.md");
        assert!(!update.saved && update.notices.is_empty(), "{update:?}");
        assert_eq!(fs::read(&path).unwrap(), b"not toml [[[", "left as it was");
        assert!(bak.join("in-the-way").exists());
        // And the notice says why in the could-not-move words.
        let en = crate::shell::settings_notice::settings_notice_text(Locale::En, &notices[0]);
        assert!(en.contains("could not set it aside"), "{en}");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_notice_is_named_by_its_kind_and_its_cause_never_by_its_place() {
        let file = PathBuf::from("/c/settings.toml");
        let unreadable = |why, kept_as| SettingsNotice::Unreadable {
            why,
            file: file.clone(),
            kept_as,
            at_start: true,
        };
        let all = [
            SettingsNotice::Repaired {
                reset: vec![SettingValue::Language],
            },
            unreadable(
                UnreadableWhy::CannotRead(std::io::ErrorKind::PermissionDenied),
                None,
            ),
            unreadable(UnreadableWhy::NotToml, None),
            unreadable(
                UnreadableWhy::NotToml,
                Some(PathBuf::from("/c/settings.toml.bak")),
            ),
            SettingsNotice::CannotSave {
                why: SaveWhy::NotAllowed,
            },
            SettingsNotice::CannotSave {
                why: SaveWhy::StorageFull,
            },
        ];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a.key(), b.key(), "{a:?} and {b:?} are different notices");
            }
        }
        // The same notice is the same notice: told at start or at a write, and with fewer names.
        assert_eq!(
            unreadable(UnreadableWhy::NotToml, None).key(),
            SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                file: file.clone(),
                kept_as: None,
                at_start: false
            }
            .key()
        );
        assert_eq!(
            SettingsNotice::Repaired {
                reset: vec![SettingValue::Language, SettingValue::TextSize]
            }
            .key(),
            SettingsNotice::Repaired {
                reset: vec![SettingValue::TextSize]
            }
            .key()
        );
    }
}

// ── RFC-083 §12: a file is written only by a write that has just read it ─────────────────────────────

mod round_three {
    use super::round_two::{dir_with, open, text};
    use super::*;
    use std::fs;

    // ── 1. A change that could not be written is replayed as a change ──

    /// The defect: the carry-over copied A's whole recent list over the file, so what B saved in the
    /// meantime was lost again. Two stores on one path stand for the two processes; A's write fails
    /// without a permission trick, so this runs on every system and as root.
    #[test]
    fn what_another_process_saved_meanwhile_is_not_lost_when_a_failed_write_is_written_later() {
        let (dir, path) = dir_with("replay", b"text_size = 125\n");
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        let (mut b, _) = SettingsStore::load_at(Some(path.clone()));
        a.fail_writes();
        let failed = open(&mut a, "/from-a.md");
        assert!(!failed.saved);
        open(&mut b, "/from-b-1.md");
        open(&mut b, "/from-b-2.md");
        a.writes_work_again();
        let any = a.update(SettingChange::DocumentMap(false));
        assert!(any.saved, "{any:?}");
        let on_disk = load_settings_file(&path, false).settings;
        assert_eq!(
            on_disk.recent_files,
            vec!["/from-a.md", "/from-b-2.md", "/from-b-1.md"],
            "A's open is written as an open, on top of what B saved: {}",
            text(&path)
        );
        assert!(!on_disk.document_map_visible);
        assert_eq!(on_disk.text_size, pct(125));
        let _ = fs::remove_dir_all(dir);
    }

    /// The same, for a value another process changed and this one did not: it is not written back.
    #[test]
    fn a_value_this_process_did_not_change_is_never_written_over_another_processs() {
        let (dir, path) = dir_with("replay-value", b"text_size = 125\nlanguage = \"en\"\n");
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        let (mut b, _) = SettingsStore::load_at(Some(path.clone()));
        a.fail_writes();
        a.update(SettingChange::DocumentMap(false));
        b.update(SettingChange::Language("ja".to_string()));
        a.writes_work_again();
        a.update(SettingChange::LineWrap(false));
        let on_disk = text(&path);
        assert!(on_disk.contains("language = \"ja\""), "{on_disk}");
        assert!(
            on_disk.contains("document_map_visible = false"),
            "{on_disk}"
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// Changes made while nothing could be written are kept as short as what they say: the last
    /// choice is the choice, and a recent list holds ten.
    #[test]
    fn pending_changes_are_the_last_of_each_and_at_most_a_recent_lists_worth_of_opens() {
        let (dir, path) = dir_with("replay-compact", b"text_size = 125\n");
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        a.fail_writes();
        for i in 0..25 {
            open(&mut a, &format!("/{i}.md"));
            a.update(SettingChange::DocumentMap(i % 2 == 0));
        }
        assert_eq!(
            a.pending_len(),
            super::MAX_RECENT + 1,
            "ten opens and the one map choice wait: no more"
        );
        // The same file opened again is one change, not two.
        let before = a.pending_len();
        open(&mut a, "/24.md");
        open(&mut a, "/24.md");
        assert_eq!(a.pending_len(), before);
        a.writes_work_again();
        a.update(SettingChange::TextSize(pct(150)));
        let on_disk = load_settings_file(&path, false).settings;
        let expected: Vec<String> = (15..25).rev().map(|i| format!("/{i}.md")).collect();
        assert_eq!(on_disk.recent_files, expected);
        assert!(
            on_disk.document_map_visible,
            "the last choice (24 is even) is the choice"
        );
        assert_eq!(on_disk.text_size, pct(150));
        let _ = fs::remove_dir_all(dir);
    }

    // ── 2. One rule for a file that cannot be read, at start and at every write ──

    /// A directory where the file should be cannot be read on any system, and as root. Nothing is
    /// written, nothing is moved, nothing is told twice, and **there is no state that lasts until
    /// restart**: when the file can be read again, the next change writes, and writes what was changed meanwhile.
    #[test]
    fn a_file_that_cannot_be_read_stops_nothing_for_good() {
        let dir = super::durable::scratch("unreadable-dir");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::create_dir_all(&path).unwrap();
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(
            matches!(
                &notices[..],
                [SettingsNotice::Unreadable {
                    why: UnreadableWhy::CannotRead(_),
                    kept_as: None,
                    at_start: true,
                    ..
                }]
            ),
            "{notices:?}"
        );
        let first = open(&mut store, "/x.md");
        let second = store.update(SettingChange::DocumentMap(false));
        for update in [&first, &second] {
            assert!(
                !update.saved && update.notices.is_empty(),
                "told at start, once: {update:?}"
            );
        }
        assert!(
            path.is_dir(),
            "nothing was written over it, nothing was moved"
        );
        assert!(!dir.join("settings.toml.bak").exists());
        // The settings are used all the same.
        assert_eq!(store.settings().recent_files, vec!["/x.md"]);
        assert!(!store.settings().document_map_visible);
        // It can be read again (a brief lock ended): the next change writes.
        fs::remove_dir_all(&path).unwrap();
        let third = open(&mut store, "/y.md");
        assert!(third.saved, "{third:?}");
        let on_disk = load_settings_file(&path, false).settings;
        assert_eq!(on_disk.recent_files, vec!["/y.md", "/x.md"]);
        assert!(!on_disk.document_map_visible);
        let _ = fs::remove_dir_all(dir);
    }

    /// The same rule for a file that is not TOML and cannot be set aside: not written this time, and
    /// set aside and written at the first change after what was in the way is gone.
    #[test]
    fn a_file_that_cannot_be_set_aside_is_set_aside_and_written_when_it_can_be() {
        let (dir, path) = dir_with("aside-later", b"not toml [[[");
        let bak = dir.join("settings.toml.bak");
        fs::create_dir_all(&bak).unwrap();
        fs::write(bak.join("in-the-way"), b"x").unwrap();
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(matches!(
            &notices[..],
            [SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                kept_as: None,
                at_start: true,
                ..
            }]
        ));
        let blocked = open(&mut store, "/x.md");
        assert!(!blocked.saved && blocked.notices.is_empty(), "{blocked:?}");
        assert_eq!(fs::read(&path).unwrap(), b"not toml [[[");
        fs::remove_dir_all(&bak).unwrap();
        let free = open(&mut store, "/y.md");
        assert!(free.saved, "{free:?}");
        assert_eq!(fs::read(&bak).unwrap(), b"not toml [[[");
        assert_eq!(
            free.notices,
            vec![SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                file: path.clone(),
                kept_as: Some(bak.clone()),
                at_start: false,
            }]
        );
        assert_eq!(
            load_settings_file(&path, false).settings.recent_files,
            vec!["/y.md", "/x.md"]
        );
        let _ = fs::remove_dir_all(dir);
    }

    // ── 3. A file that is missing at a write is written whole ──

    #[test]
    fn a_file_that_is_missing_at_a_write_is_written_whole_from_the_session() {
        let (dir, path) = dir_with(
            "gone",
            b"text_size = 125\nrecent_files = [\"/before.md\"]\nlanguage = \"ja\"\n",
        );
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        fs::remove_file(&path).unwrap();
        let update = store.update(SettingChange::DocumentMap(false));
        assert!(update.saved, "{update:?}");
        let on_disk = load_settings_file(&path, false).settings;
        assert_eq!(
            on_disk.text_size,
            pct(125),
            "the session's settings, not the defaults"
        );
        assert_eq!(on_disk.recent_files, vec!["/before.md"]);
        assert_eq!(on_disk.language.as_deref(), Some("ja"));
        assert!(!on_disk.document_map_visible);
        let _ = fs::remove_dir_all(dir);
    }

    // ── 4. Notices ──

    /// A "repaired" notice loses each name as this build writes that setting, and goes when none is left.
    #[test]
    fn a_repaired_notice_loses_each_name_as_it_is_written_and_goes_when_none_is_left() {
        use crate::shell::app_ctx::apply_update;
        let (dir, path) = dir_with(
            "repaired-goes",
            b"text_size = \"huge\"\nline_wrap = \"yes\"\nrecent_files = [\"/a.md\", 3]\n",
        );
        let (mut store, mut notices) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(
            notices,
            vec![SettingsNotice::Repaired {
                reset: vec![
                    SettingValue::SomeRecentFiles,
                    SettingValue::TextSize,
                    SettingValue::LineWrap
                ]
            }]
        );
        let key = notices[0].key();
        apply_update(
            &mut notices,
            store.update(SettingChange::TextSize(pct(125))),
        );
        assert_eq!(
            notices,
            vec![SettingsNotice::Repaired {
                reset: vec![SettingValue::SomeRecentFiles, SettingValue::LineWrap]
            }]
        );
        assert_eq!(notices[0].key(), key, "the same notice, with fewer names");
        // Opening a file writes the list: the bad entry is gone from the file, so its name is.
        apply_update(
            &mut notices,
            store.update(SettingChange::Opened("/b.md".to_string())),
        );
        apply_update(&mut notices, store.update(SettingChange::LineWrap(true)));
        assert!(notices.is_empty(), "{notices:?}");
        let _ = fs::remove_dir_all(dir);
    }

    /// A failure that has stopped being true goes: "left as it is" when a read finds nothing to leave,
    /// even if the write after it fails (§13.3), and "could not be saved" when a write works.
    #[test]
    fn a_notice_goes_when_it_stops_being_true_and_one_that_is_still_true_stays() {
        use crate::shell::app_ctx::apply_update;
        let dir = super::durable::scratch("untrue");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::create_dir_all(&path).unwrap();
        let (mut store, mut notices) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(notices.len(), 1);
        fs::remove_dir_all(&path).unwrap();
        store.fail_writes();
        apply_update(&mut notices, open(&mut store, "/x.md"));
        assert!(
            matches!(notices[..], [SettingsNotice::CannotSave { .. }]),
            "the file could be looked at, and the write failed: {notices:?}"
        );
        store.writes_work_again();
        apply_update(&mut notices, open(&mut store, "/y.md"));
        assert!(notices.is_empty(), "{notices:?}");
        let _ = fs::remove_dir_all(dir);
    }

    /// A second notice of another cause is not dropped for the first (the key is kind and cause).
    #[test]
    fn a_second_notice_with_another_cause_is_shown_beside_the_first() {
        use crate::shell::app_ctx::apply_update;
        let mut notices = vec![SettingsNotice::CannotSave {
            why: SaveWhy::NotAllowed,
        }];
        apply_update(
            &mut notices,
            SettingsUpdate {
                notices: vec![SettingsNotice::CannotSave {
                    why: SaveWhy::StorageFull,
                }],
                ..SettingsUpdate::default()
            },
        );
        assert_eq!(notices.len(), 2);
        let file = PathBuf::from("/c/settings.toml");
        for kept_as in [None, Some(PathBuf::from("/c/settings.toml.bak"))] {
            apply_update(
                &mut notices,
                SettingsUpdate {
                    notices: vec![SettingsNotice::Unreadable {
                        why: UnreadableWhy::NotToml,
                        file: file.clone(),
                        kept_as,
                        at_start: false,
                    }],
                    ..SettingsUpdate::default()
                },
            );
        }
        assert_eq!(notices.len(), 4, "{notices:?}");
    }

    /// A failure that keeps happening is one notice; a dismissed one does not come back with the next change.
    #[test]
    fn a_failure_is_told_once_until_a_write_succeeds() {
        use crate::shell::app_ctx::{apply_update, dismiss_notice};
        let (dir, path) = dir_with("once", b"text_size = 125\n");
        let (mut store, mut notices) = SettingsStore::load_at(Some(path.clone()));
        store.fail_writes();
        apply_update(&mut notices, open(&mut store, "/a.md"));
        assert_eq!(notices.len(), 1);
        let key = notices[0].key();
        dismiss_notice(&mut notices, &key);
        apply_update(&mut notices, open(&mut store, "/b.md"));
        assert!(notices.is_empty(), "it came back: {notices:?}");
        store.writes_work_again();
        let written = open(&mut store, "/c.md");
        assert!(written.saved);
        apply_update(&mut notices, written);
        store.fail_writes();
        apply_update(&mut notices, open(&mut store, "/d.md"));
        assert_eq!(notices.len(), 1, "a success re-arms it");
        let _ = fs::remove_dir_all(dir);
    }

    // ── 5. Line endings are as the documentation says ──

    /// A file is written with the first line ending it has.
    #[test]
    fn a_file_is_written_with_the_first_line_ending_it_has() {
        for (label, before, expect_crlf) in [
            (
                "crlf-first",
                &b"text_size = 125\r\nline_wrap = true\nlanguage = \"en\"\n"[..],
                true,
            ),
            (
                "lf-first",
                &b"text_size = 125\nline_wrap = true\r\nlanguage = \"en\"\r\n"[..],
                false,
            ),
            (
                "all-crlf",
                &b"text_size = 125\r\nline_wrap = true\r\n"[..],
                true,
            ),
            ("all-lf", &b"text_size = 125\nline_wrap = true\n"[..], false),
        ] {
            let (dir, path) = dir_with(label, before);
            let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
            store.update(SettingChange::TextSize(pct(150)));
            let out = fs::read(&path).unwrap();
            let crlf = out.windows(2).filter(|w| w == b"\r\n").count();
            let lf = out.iter().filter(|b| **b == b'\n').count();
            if expect_crlf {
                assert_eq!(crlf, lf, "{label}: {:?}", String::from_utf8_lossy(&out));
            } else {
                assert_eq!(crlf, 0, "{label}: {:?}", String::from_utf8_lossy(&out));
            }
            assert!(text(&path).contains("text_size = 150"), "{label}");
            let _ = fs::remove_dir_all(dir);
        }
    }
}

// ── RFC-083 §13: round 4 ──────────────────────────────────────────────────────────────────────────

mod round_four {
    use super::round_two::{dir_with, open, text};
    use super::*;
    use crate::shell::app_ctx::apply_update;
    use std::fs;

    // ── 1. A whole-file write reports every setting it wrote ──

    /// A value was wrong at start; the file then goes missing, or is set aside, and is written whole.
    /// The wrong value is in no file this build keeps, so "repaired" no longer says it is.
    #[test]
    fn a_whole_file_write_ends_the_repaired_notice() {
        for (label, spoil) in [("whole-missing", None), ("whole-aside", Some(&b"[[["[..]))] {
            let (dir, path) = dir_with(
                label,
                b"text_size = \"huge\"\nlanguage = 5\nrecent_files = 3\n",
            );
            let (mut store, mut notices) = SettingsStore::load_at(Some(path.clone()));
            assert!(matches!(notices[..], [SettingsNotice::Repaired { .. }]));
            match spoil {
                None => fs::remove_file(&path).unwrap(),
                Some(bytes) => fs::write(&path, bytes).unwrap(),
            }
            // A change of one setting that is none of the wrong ones.
            let update = store.update(SettingChange::DocumentMap(false));
            assert!(update.saved, "{label}: {update:?}");
            assert_eq!(update.written.len(), 12, "{label}: {:?}", update.written);
            apply_update(&mut notices, update);
            assert!(
                !notices
                    .iter()
                    .any(|n| matches!(n, SettingsNotice::Repaired { .. })),
                "{label}: {notices:?}"
            );
            let _ = fs::remove_dir_all(dir);
        }
    }

    /// An edit of the file reports what it edited, and no more: the wrong value is still in it.
    #[test]
    fn an_edit_reports_only_what_it_edited() {
        let (dir, path) = dir_with("edit-reports", b"text_size = \"huge\"\n");
        let (mut store, mut notices) = SettingsStore::load_at(Some(path.clone()));
        let update = store.update(SettingChange::DocumentMap(false));
        assert_eq!(update.written, vec![SettingValue::DocumentMap]);
        apply_update(&mut notices, update);
        assert!(matches!(notices[..], [SettingsNotice::Repaired { .. }]));
        assert!(text(&path).contains("text_size = \"huge\""));
        let _ = fs::remove_dir_all(dir);
    }

    // ── 2. A session that started on the defaults and later reads the file ──

    /// A store whose file could not be read at start (a directory is at its place, which every system
    /// refuses to read), then made readable with `bytes`.
    fn started_locked_out(
        label: &str,
        bytes: &[u8],
    ) -> (PathBuf, PathBuf, SettingsStore, Vec<SettingsNotice>) {
        let dir = super::durable::scratch(label);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::create_dir_all(&path).unwrap();
        let (store, notices) = SettingsStore::load_at(Some(path.clone()));
        fs::remove_dir_all(&path).unwrap();
        fs::write(&path, bytes).unwrap();
        (dir, path, store, notices)
    }

    #[test]
    fn reading_the_file_later_says_that_its_other_settings_wait_for_the_next_start() {
        let (dir, path, mut store, mut notices) = started_locked_out(
            "read-again",
            b"text_size = 125\nlanguage = \"ja\"\ndocument_map_visible = false\n",
        );
        assert!(notices[0].says_a_file_was_left());
        let update = open(&mut store, "/a.md");
        assert!(update.saved);
        apply_update(&mut notices, update);
        assert_eq!(notices, vec![SettingsNotice::ReadAgain]);
        assert!(text(&path).contains("text_size = 125") && text(&path).contains("/a.md"));
        // Once: the next change says nothing more.
        let next = open(&mut store, "/b.md");
        assert!(next.notices.is_empty(), "{next:?}");
        let _ = fs::remove_dir_all(dir);
    }

    /// The read works and the write does not: "left as it is" goes, "could not be saved" is said, and
    /// "can read it again, and saved" waits for a write that works.
    #[test]
    fn read_again_is_said_when_the_change_is_saved_not_before() {
        let (dir, _, mut store, mut notices) =
            started_locked_out("read-again-later", b"text_size = 125\n");
        store.fail_writes();
        apply_update(&mut notices, open(&mut store, "/a.md"));
        assert!(
            matches!(notices[..], [SettingsNotice::CannotSave { .. }]),
            "{notices:?}"
        );
        store.writes_work_again();
        apply_update(&mut notices, open(&mut store, "/b.md"));
        assert_eq!(notices, vec![SettingsNotice::ReadAgain]);
        let _ = fs::remove_dir_all(dir);
    }

    /// A file that is gone, or set aside, was not read: nothing says it was.
    #[test]
    fn a_file_that_was_not_read_is_not_said_to_be_read_again() {
        let (dir, path, mut store, mut notices) = started_locked_out("not-read-gone", b"x = 1\n");
        fs::remove_file(&path).unwrap();
        apply_update(&mut notices, open(&mut store, "/a.md"));
        assert!(notices.is_empty(), "{notices:?}");
        let _ = fs::remove_dir_all(dir);

        let (dir, _, mut store, mut notices) = started_locked_out("not-read-aside", b"[[[");
        apply_update(&mut notices, open(&mut store, "/a.md"));
        assert!(
            matches!(
                notices[..],
                [SettingsNotice::Unreadable {
                    kept_as: Some(_),
                    ..
                }]
            ),
            "{notices:?}"
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// A session that read its file at start did not start on the defaults: a later lock and release
    /// says nothing about the next start.
    #[test]
    fn a_session_that_read_its_file_at_start_never_says_it() {
        let (dir, path) = dir_with("read-at-start", b"text_size = 125\n");
        let (mut store, mut notices) = SettingsStore::load_at(Some(path.clone()));
        fs::remove_file(&path).unwrap();
        fs::create_dir_all(&path).unwrap();
        apply_update(&mut notices, open(&mut store, "/a.md"));
        assert_eq!(notices.len(), 1);
        fs::remove_dir_all(&path).unwrap();
        fs::write(&path, b"text_size = 125\n").unwrap();
        apply_update(&mut notices, open(&mut store, "/b.md"));
        assert!(notices.is_empty(), "{notices:?}");
        let _ = fs::remove_dir_all(dir);
    }

    // ── 3. "Could not be read" goes when a read succeeds ──

    /// And is told again if the file is left once more, though no write has succeeded between.
    #[test]
    fn a_file_left_again_after_a_read_is_told_again() {
        let (dir, path, mut store, mut notices) =
            started_locked_out("left-again", b"text_size = 125\n");
        store.fail_writes();
        apply_update(&mut notices, open(&mut store, "/a.md"));
        assert!(!notices.iter().any(SettingsNotice::says_a_file_was_left));
        fs::remove_file(&path).unwrap();
        fs::create_dir_all(&path).unwrap();
        apply_update(&mut notices, open(&mut store, "/b.md"));
        assert!(
            notices.iter().any(SettingsNotice::says_a_file_was_left),
            "the file is left again and nothing says so: {notices:?}"
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// "Can read your settings file again" stops being so when the file is left once more.
    #[test]
    fn read_again_goes_when_the_file_is_left_once_more() {
        let (dir, path, mut store, mut notices) =
            started_locked_out("again-then-left", b"text_size = 125\n");
        apply_update(&mut notices, open(&mut store, "/a.md"));
        assert_eq!(notices, vec![SettingsNotice::ReadAgain]);
        fs::remove_file(&path).unwrap();
        fs::create_dir_all(&path).unwrap();
        apply_update(&mut notices, open(&mut store, "/b.md"));
        assert!(
            matches!(&notices[..], [n] if n.says_a_file_was_left()),
            "{notices:?}"
        );
        let _ = fs::remove_dir_all(dir);
    }

    // ── 4. A second set-aside never replaces this session's backup ──

    #[test]
    fn a_second_set_aside_takes_the_next_free_name_and_is_a_second_notice() {
        let (dir, path) = dir_with("twice", b"first [[[");
        fs::write(dir.join("settings.toml.bak"), b"an older session's").unwrap();
        // Taken by something this session did not make: left alone.
        fs::write(dir.join("settings.toml.bak.2"), b"older too").unwrap();
        let (mut store, mut notices) = SettingsStore::load_at(Some(path.clone()));
        let first = dir.join("settings.toml.bak");
        assert_eq!(
            fs::read(&first).unwrap(),
            b"first [[[",
            "the first replaces an older one"
        );

        for (bytes, name) in [
            (&b"second [[["[..], "settings.toml.bak.3"),
            (&b"third [[["[..], "settings.toml.bak.4"),
        ] {
            fs::write(&path, bytes).unwrap();
            apply_update(&mut notices, open(&mut store, "/a.md"));
            assert_eq!(fs::read(dir.join(name)).unwrap(), bytes, "{name}");
            assert!(
                notices.iter().any(|n| matches!(
                    n,
                    SettingsNotice::Unreadable { kept_as: Some(kept), .. } if kept == &dir.join(name)
                )),
                "its notice names {name}: {notices:?}"
            );
        }
        assert_eq!(fs::read(&first).unwrap(), b"first [[[");
        assert_eq!(
            fs::read(dir.join("settings.toml.bak.2")).unwrap(),
            b"older too"
        );
        assert_eq!(
            notices.len(),
            3,
            "one notice for each file kept: {notices:?}"
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// The first set-aside of a session that happens at a write, not at start, is `.bak` too.
    #[test]
    fn the_first_set_aside_of_a_session_is_bak_wherever_it_happens() {
        let (dir, path) = dir_with("first-at-write", b"text_size = 125\n");
        fs::write(dir.join("settings.toml.bak"), b"an older session's").unwrap();
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        fs::write(&path, b"one [[[").unwrap();
        open(&mut store, "/a.md");
        assert_eq!(fs::read(dir.join("settings.toml.bak")).unwrap(), b"one [[[");
        fs::write(&path, b"two [[[").unwrap();
        open(&mut store, "/b.md");
        assert_eq!(fs::read(dir.join("settings.toml.bak")).unwrap(), b"one [[[");
        assert_eq!(
            fs::read(dir.join("settings.toml.bak.2")).unwrap(),
            b"two [[["
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn read_again_is_said_in_both_languages() {
        use crate::shell::settings_notice::settings_notice_text;
        use omriss_ui::i18n::Locale;
        assert_eq!(
            settings_notice_text(Locale::En, &SettingsNotice::ReadAgain),
            "omriss can read your settings file again and saved your change to it. The other settings in it are kept and are used the next time omriss starts."
        );
        let ja = settings_notice_text(Locale::Ja, &SettingsNotice::ReadAgain);
        assert!(ja.contains("次に omriss を起動したとき"), "{ja}");
    }

    // ── 2 (the screen). Nothing reads the settings back into the screen ──

    /// "The other settings are used the next time omriss starts" is true because the screen reads the
    /// settings at start only: the language in `main`, the map and the recent list in the shell's first
    /// render. The one later read is the recent list after a file is opened.
    #[test]
    fn the_screen_reads_the_settings_only_where_it_is_listed() {
        let read = |text: &str| omriss_source_text::without_test_modules(text);
        let main = read(include_str!("../../main.rs"));
        let app = read(include_str!("../../shell/app.rs"));
        let actions = read(include_str!("../../shell/actions.rs"));
        let dispatch = read(include_str!("../../shell/dispatch.rs"));
        let ctx = read(include_str!("../../shell/app_ctx.rs"));
        let count = |code: &str| code.matches(".settings()").count();
        assert_eq!(
            count(&main),
            6,
            "the language, the window's size, the text size, the colors, the font and the spacing, at start"
        );
        assert_eq!(
            count(&app),
            10,
            "the map, the recent list, the language choice, line wrapping, the text size, the colors, the font, the spacing and the window's size, and the first frame's narrow-or-not (the window's size and the text size), at start"
        );
        assert_eq!(count(&actions), 1, "the recent list, after an open");
        assert_eq!(count(&dispatch), 0);
        assert_eq!(count(&ctx), 0);
    }
}

// ── RFC-083 §15: what the Settings dialog changes ───────────────────────────

mod dialog_settings {
    use super::durable::scratch;
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn file(label: &str, text: &str) -> (PathBuf, PathBuf) {
        let dir = scratch(label);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::write(&path, text).unwrap();
        (dir, path)
    }

    fn read(path: &std::path::Path) -> String {
        fs::read_to_string(path).unwrap()
    }

    fn update(store: &mut SettingsStore, change: SettingChange) {
        let done = store.update(change);
        assert!(done.saved, "{done:?}");
    }

    #[test]
    fn remembering_off_the_cleared_list_and_the_open_disclosures_survive_a_restart() {
        let (dir, path) = file("round-trip", "recent_files = [\"/a.md\", \"/b.md\"]\n");
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(notices.is_empty());
        update(&mut store, SettingChange::RememberRecent(false));
        update(&mut store, SettingChange::ClearRecent);
        for name in ["line_wrapping", "recent_files"] {
            update(
                &mut store,
                SettingChange::Disclosure {
                    name: name.into(),
                    open: true,
                },
            );
        }
        let text = read(&path);
        assert!(text.contains("remember_recent = false"), "{text}");
        assert!(
            text.contains("recent_files = []"),
            "no list is written: {text}"
        );
        assert!(
            text.contains("open_disclosures = [\"line_wrapping\", \"recent_files\"]"),
            "{text}"
        );
        let (again, notices) = SettingsStore::load_at(Some(path));
        assert!(notices.is_empty(), "{notices:?}");
        assert!(!again.settings().remember_recent);
        assert!(again.settings().recent_files.is_empty());
        assert_eq!(
            again.settings().open_disclosures,
            vec!["line_wrapping", "recent_files"]
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn while_remembering_is_off_an_opened_file_is_not_listed_and_when_on_it_is() {
        let (dir, path) = file("off-records-nothing", "remember_recent = false\n");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        update(&mut store, SettingChange::Opened("/a.md".into()));
        assert!(store.settings().recent_files.is_empty());
        assert!(
            !read(&path).contains("a.md"),
            "no path is written while it is off: {}",
            read(&path)
        );
        update(&mut store, SettingChange::RememberRecent(true));
        update(&mut store, SettingChange::Opened("/b.md".into()));
        assert_eq!(store.settings().recent_files, vec!["/b.md"]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_list_a_file_still_holds_is_not_shown_while_remembering_is_off() {
        // The settings file is itself a path that exists.
        let (dir, path) = file("hold-and-hide", "");
        let here = path.to_str().unwrap().to_string();
        let mut s = AppSettings {
            recent_files: vec![here.clone()],
            ..AppSettings::default()
        };
        assert_eq!(s.valid_recent_files(), vec![here]);
        s.remember_recent = false;
        assert!(s.valid_recent_files().is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_cleared_list_comes_back_whole_and_only_as_the_list_it_was() {
        let (dir, path) = file("clear-restore", "recent_files = [\"/a.md\", \"/b.md\"]\n");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        update(&mut store, SettingChange::ClearRecent);
        assert!(store.settings().recent_files.is_empty());
        update(
            &mut store,
            SettingChange::RestoreRecent(vec!["/a.md".into(), "/b.md".into()]),
        );
        assert_eq!(store.settings().recent_files, vec!["/a.md", "/b.md"]);
        assert!(
            read(&path).contains("[\"/a.md\", \"/b.md\"]"),
            "{}",
            read(&path)
        );
        // The list is never longer than the list may be, whatever is put back.
        let long: Vec<String> = (0..MAX_RECENT + 4).map(|n| format!("/f{n}.md")).collect();
        update(&mut store, SettingChange::RestoreRecent(long));
        assert_eq!(store.settings().recent_files.len(), MAX_RECENT);
        let _ = fs::remove_dir_all(dir);
    }

    // ── RFC-083 §16 item 1: while remembering is off, no list is in the file, by construction ──

    fn files_that(dir: &std::path::Path, names: &[&str]) -> Vec<String> {
        names
            .iter()
            .map(|n| {
                let p = dir.join(n);
                fs::write(&p, "x").unwrap();
                p.to_str().unwrap().to_string()
            })
            .collect()
    }

    /// Another window turned remembering off, and this one (which still says on) puts back what it cleared:
    /// nothing is listed in a file that says off.
    #[test]
    fn undo_of_a_clear_adds_nothing_to_a_file_another_window_turned_off() {
        let (dir, path) = file("restore-off", "recent_files = [\"/a.md\", \"/b.md\"]\n");
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        let (mut b, _) = SettingsStore::load_at(Some(path.clone()));
        update(&mut a, SettingChange::ClearRecent);
        update(&mut b, SettingChange::RememberRecent(false));
        update(
            &mut a,
            SettingChange::RestoreRecent(vec!["/a.md".into(), "/b.md".into()]),
        );
        let text = read(&path);
        assert!(text.contains("remember_recent = false"), "{text}");
        assert!(
            !text.contains(".md"),
            "no list in a file that says off: {text}"
        );
        assert!(a.settings().recent_files.is_empty(), "nor in the window");
        let _ = fs::remove_dir_all(dir);
    }

    /// The same, for a file opened: the window still says on, and the file says off.
    #[test]
    fn an_opened_file_adds_nothing_to_a_file_another_window_turned_off() {
        let (dir, path) = file("opened-off", "");
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        let (mut b, _) = SettingsStore::load_at(Some(path.clone()));
        update(&mut b, SettingChange::RememberRecent(false));
        update(&mut a, SettingChange::Opened("/new.md".into()));
        let text = read(&path);
        assert!(!text.contains("new.md"), "{text}");
        let _ = fs::remove_dir_all(dir);
    }

    /// Turning remembering off empties the list in the very write that turns it off: there is no state of
    /// the file with off and a list, and a file another window added to is emptied too.
    #[test]
    fn turning_remembering_off_empties_the_list_in_the_same_write() {
        let (dir, path) = file("off-same-write", "recent_files = [\"/a.md\"]\n");
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        let (mut b, _) = SettingsStore::load_at(Some(path.clone()));
        update(&mut b, SettingChange::Opened("/from-b.md".into()));
        // `a` does not know of /from-b.md; its one write is the turning off.
        update(&mut a, SettingChange::RememberRecent(false));
        let text = read(&path);
        assert!(text.contains("remember_recent = false"), "{text}");
        assert!(text.contains("recent_files = []"), "{text}");
        assert!(a.settings().recent_files.is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    /// Whatever the write is for: a list left in a file that says off is gone in it.
    #[test]
    fn any_write_to_a_file_that_says_off_leaves_no_list() {
        let (dir, path) = file(
            "off-any-write",
            "remember_recent = false\nrecent_files = [\"/left.md\"]\n",
        );
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        update(&mut a, SettingChange::LineWrap(false));
        let text = read(&path);
        assert!(text.contains("recent_files = []"), "{text}");
        assert!(!text.contains("left.md"), "{text}");
        assert!(a.settings().recent_files.is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    /// A file that is gone and written whole from the session never holds a list with it off, even when the
    /// session started from a file that held one.
    #[test]
    fn a_file_written_whole_with_remembering_off_holds_no_list() {
        let (dir, path) = file(
            "off-whole",
            "remember_recent = false\nrecent_files = [\"/left.md\"]\n",
        );
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(
            a.settings().recent_files,
            vec!["/left.md"],
            "as it was read"
        );
        fs::remove_file(&path).unwrap();
        update(&mut a, SettingChange::LineWrap(false));
        let text = read(&path);
        assert!(!text.contains("left.md"), "{text}");
        assert!(text.contains("remember_recent = false"), "{text}");
        let _ = fs::remove_dir_all(dir);
    }

    /// Files opened and not yet written are still listed when a restore comes after them: it adds to the
    /// list, and the changes before it count.
    #[test]
    fn a_restore_keeps_the_files_opened_before_it_that_have_not_been_written() {
        let (dir, path) = file("restore-after-opened", "");
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        a.fail_writes();
        a.update(SettingChange::Opened("/opened.md".into()));
        a.update(SettingChange::RestoreRecent(vec!["/cleared.md".into()]));
        a.writes_work_again();
        assert!(a.update(SettingChange::LineWrap(false)).saved);
        let (again, _) = SettingsStore::load_at(Some(path));
        assert_eq!(
            again.settings().recent_files,
            vec!["/opened.md", "/cleared.md"]
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// Undo of a Clear is a change: what was opened since comes first, then what was cleared, with no repeats.
    #[test]
    fn undo_of_a_clear_is_merged_with_what_was_opened_since_newest_first() {
        let (dir, path) = file("restore-merge", "");
        let was = files_that(&dir, &["a.md", "b.md", "c.md"]);
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        for p in was.iter().rev() {
            update(&mut a, SettingChange::Opened(p.clone()));
        }
        assert_eq!(a.settings().recent_files, was);
        update(&mut a, SettingChange::ClearRecent);
        // Another window opens two files meanwhile, one of them one that was cleared.
        let (mut b, _) = SettingsStore::load_at(Some(path.clone()));
        let new = files_that(&dir, &["n.md"]);
        update(&mut b, SettingChange::Opened(new[0].clone()));
        update(&mut b, SettingChange::Opened(was[1].clone()));
        update(&mut a, SettingChange::RestoreRecent(was.clone()));
        let (again, _) = SettingsStore::load_at(Some(path));
        assert_eq!(
            again.settings().recent_files,
            vec![
                was[1].clone(),
                new[0].clone(),
                was[0].clone(),
                was[2].clone()
            ],
            "the newer files first, then the cleared ones that are not listed already"
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// An Undo does not copy an old list over a newer one, and does not make the list longer than it may be.
    #[test]
    fn undo_of_a_clear_never_makes_the_list_longer_than_it_may_be() {
        let (dir, path) = file("restore-long", "");
        let (mut a, _) = SettingsStore::load_at(Some(path.clone()));
        for n in 0..MAX_RECENT {
            update(&mut a, SettingChange::Opened(format!("/new{n}.md")));
        }
        let old: Vec<String> = (0..4).map(|n| format!("/old{n}.md")).collect();
        update(&mut a, SettingChange::RestoreRecent(old));
        assert_eq!(a.settings().recent_files.len(), MAX_RECENT);
        assert!(
            a.settings()
                .recent_files
                .iter()
                .all(|p| p.starts_with("/new")),
            "the newer ones win: {:?}",
            a.settings().recent_files
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn following_the_computer_removes_the_language_and_changes_nothing_else() {
        let (dir, path) = file(
            "follow",
            "# mine\ntext_size = 150\nlanguage = \"ja\"\nfuture_key = \"from a newer omriss\"\n",
        );
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        update(&mut store, SettingChange::FollowComputer);
        let text = read(&path);
        assert!(!text.contains("language"), "{text}");
        assert!(text.contains("# mine"), "{text}");
        assert!(text.contains("text_size = 150"), "{text}");
        assert!(
            text.contains("future_key = \"from a newer omriss\""),
            "{text}"
        );
        assert_eq!(store.settings().language, None);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_disclosure_changes_only_its_own_name_and_keeps_the_names_it_does_not_know() {
        let (dir, path) = file("names", "open_disclosures = [\"from_a_newer_omriss\"]\n");
        let (mut store, _) = SettingsStore::load_at(Some(path));
        let set = |store: &mut SettingsStore, name: &str, open| {
            update(
                store,
                SettingChange::Disclosure {
                    name: name.into(),
                    open,
                },
            )
        };
        set(&mut store, "recent_files", true);
        set(&mut store, "recent_files", true);
        assert_eq!(
            store.settings().open_disclosures,
            vec!["from_a_newer_omriss", "recent_files"],
            "opened once, kept once"
        );
        set(&mut store, "recent_files", false);
        assert_eq!(
            store.settings().open_disclosures,
            vec!["from_a_newer_omriss"]
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_wrong_value_for_either_is_named_and_what_else_the_file_says_is_used() {
        for (wrong, which) in [
            ("remember_recent = \"no\"", SettingValue::RememberRecent),
            ("open_disclosures = 5", SettingValue::Disclosures),
            ("open_disclosures = [1, \"x\"]", SettingValue::Disclosures),
        ] {
            let (dir, path) = file(
                "wrong",
                &format!("language = \"ja\"\nline_wrap = false\n{wrong}\n"),
            );
            let loaded = load_settings_file(&path, false);
            assert_eq!(
                loaded.outcome,
                Outcome::Repaired { reset: vec![which] },
                "{wrong}"
            );
            let s = loaded.settings;
            assert!(s.remember_recent, "{wrong}: the default");
            assert!(s.open_disclosures.is_empty(), "{wrong}: the default");
            assert_eq!(s.language.as_deref(), Some("ja"), "{wrong}");
            assert!(!s.line_wrap, "{wrong}");
            // The file keeps what it said until this build writes that setting.
            assert!(read(&path).contains(wrong), "{wrong}");
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn changes_that_could_not_be_written_are_written_in_order_over_what_another_window_saved() {
        let (dir, path) = file("replay", "recent_files = [\"/theirs.md\"]\n");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        store.fail_writes();
        store.update(SettingChange::RememberRecent(false));
        store.update(SettingChange::ClearRecent);
        assert_eq!(store.pending_len(), 2);
        store.writes_work_again();
        update(&mut store, SettingChange::LineWrap(false));
        let (again, _) = SettingsStore::load_at(Some(path.clone()));
        assert!(!again.settings().remember_recent);
        assert!(again.settings().recent_files.is_empty(), "{}", read(&path));
        assert!(!again.settings().line_wrap);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn turning_remembering_off_drops_the_files_that_were_waiting_to_be_listed() {
        let (dir, path) = file("off-drops-pending", "");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        store.fail_writes();
        store.update(SettingChange::Opened("/waiting.md".into()));
        assert_eq!(store.pending_len(), 1);
        store.update(SettingChange::RememberRecent(false));
        assert_eq!(store.pending_len(), 1, "only the choice waits");
        store.writes_work_again();
        update(&mut store, SettingChange::ClearRecent);
        assert!(!read(&path).contains("waiting.md"), "{}", read(&path));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_clear_makes_the_files_waiting_to_be_listed_not_matter_and_so_they_do_not_wait() {
        let (dir, path) = file("clear-drops-pending", "");
        let (mut store, _) = SettingsStore::load_at(Some(path));
        store.fail_writes();
        store.update(SettingChange::Opened("/waiting.md".into()));
        store.update(SettingChange::Opened("/waiting-too.md".into()));
        assert_eq!(store.pending_len(), 2);
        store.update(SettingChange::ClearRecent);
        assert_eq!(store.pending_len(), 1, "only the clear waits");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn each_new_change_touches_the_one_setting_it_names() {
        let changes = [
            (SettingChange::FollowComputer, SettingValue::Language),
            (
                SettingChange::RememberRecent(false),
                SettingValue::RememberRecent,
            ),
            (SettingChange::ClearRecent, SettingValue::RecentFiles),
            (
                SettingChange::RestoreRecent(vec!["/a".into()]),
                SettingValue::RecentFiles,
            ),
            (
                SettingChange::Disclosure {
                    name: "x".into(),
                    open: true,
                },
                SettingValue::Disclosures,
            ),
        ];
        for (change, which) in changes {
            assert_eq!(change.touches(), which, "{change:?}");
            // `apply` asserts it changes no other setting (a debug assertion, on in tests).
            let mut s = AppSettings {
                language: Some("ja".into()),
                recent_files: vec!["/z".into()],
                ..AppSettings::default()
            };
            change.apply(&mut s);
        }
    }
}

// ── RFC-083 §15 item 7: the window's size and maximized state ──────────────

mod window_settings {
    use super::durable::scratch;
    use super::*;
    use crate::storage::settings::WindowSize;
    use std::fs;

    fn file(label: &str, text: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = scratch(label);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::write(&path, text).unwrap();
        (dir, path)
    }

    #[test]
    fn the_size_and_the_maximized_state_survive_a_restart_and_nothing_else_changes() {
        let (dir, path) = file("window", "# mine\nlanguage = \"ja\"\nfuture = 1\n");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        for change in [
            SettingChange::WindowSize(WindowSize {
                width: 900,
                height: 600,
            }),
            SettingChange::WindowMaximized(true),
        ] {
            assert!(store.update(change).saved);
        }
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("window_size = [900, 600]"), "{text}");
        assert!(text.contains("window_maximized = true"), "{text}");
        assert!(
            text.contains("# mine") && text.contains("future = 1"),
            "{text}"
        );
        let (again, notices) = SettingsStore::load_at(Some(path));
        assert!(notices.is_empty(), "{notices:?}");
        assert_eq!(
            again.settings().window_size,
            Some(WindowSize {
                width: 900,
                height: 600
            })
        );
        assert!(again.settings().window_maximized);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_size_that_cannot_be_a_window_is_named_and_the_window_opens_at_its_default() {
        for wrong in [
            "window_size = [900]",
            "window_size = [900, 600, 3]",
            "window_size = [\"a\", 600]",
            "window_size = [0, 600]",
            "window_size = [-5, 600]",
            "window_size = [99999999, 600]",
            "window_size = 900",
            "window_maximized = \"yes\"",
        ] {
            let (dir, path) = file("window-wrong", &format!("language = \"ja\"\n{wrong}\n"));
            let loaded = load_settings_file(&path, false);
            let which = if wrong.starts_with("window_size") {
                SettingValue::WindowSize
            } else {
                SettingValue::WindowMaximized
            };
            assert_eq!(
                loaded.outcome,
                Outcome::Repaired { reset: vec![which] },
                "{wrong}"
            );
            assert_eq!(loaded.settings.window_size, None, "{wrong}");
            assert!(!loaded.settings.window_maximized, "{wrong}");
            assert_eq!(loaded.settings.language.as_deref(), Some("ja"), "{wrong}");
            assert!(
                fs::read_to_string(&path).unwrap().contains(wrong),
                "{wrong}"
            );
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn a_size_smaller_than_the_smallest_window_is_used_as_the_smallest() {
        let (dir, path) = file("window-small", "window_size = [100, 100]\n");
        let loaded = load_settings_file(&path, false);
        assert_eq!(loaded.outcome, Outcome::Read);
        assert_eq!(loaded.settings.window_size, Some(WindowSize::SMALLEST));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_last_size_is_the_one_that_waits_when_the_file_cannot_be_written() {
        let (dir, path) = file("window-pending", "");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        store.fail_writes();
        for width in [800, 850, 900] {
            store.update(SettingChange::WindowSize(WindowSize { width, height: 600 }));
        }
        assert_eq!(store.pending_len(), 1, "one size waits, the last");
        store.writes_work_again();
        assert!(store.update(SettingChange::WindowMaximized(false)).saved);
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .contains("window_size = [900, 600]")
        );
        let _ = fs::remove_dir_all(dir);
    }
}

// ── RFC-080 §11.1.4: the colors ─────────────────────────────────────────────

mod colors_settings {
    use super::durable::scratch;
    use super::*;
    use omriss_ui::{Colors, Palette};
    use std::fs;

    fn file(label: &str, text: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = scratch(label);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::write(&path, text).unwrap();
        (dir, path)
    }

    #[test]
    fn each_choice_is_kept_by_its_name_and_read_back() {
        for choice in Colors::ALL {
            let (dir, path) = file("colors-each", "# mine\nfuture = 1\n");
            let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
            assert!(store.update(SettingChange::Colors(choice)).saved);
            let loaded = load_settings_file(&path, false);
            assert_eq!(loaded.settings.colors, choice);
            let text = fs::read_to_string(&path).unwrap();
            assert!(
                text.contains("# mine") && text.contains("future = 1"),
                "{text}"
            );
            if choice == Colors::Computer {
                assert!(!text.contains("colors"), "no choice is no key: {text}");
            } else {
                assert!(
                    text.contains(&format!("colors = \"{}\"", choice.attr())),
                    "{text}"
                );
            }
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn going_back_to_the_computers_takes_the_key_away() {
        let (dir, path) = file("colors-back", "colors = \"dark-high\"\nlanguage = \"ja\"\n");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(store.settings().colors, Colors::Chosen(Palette::DarkHigh));
        assert!(store.update(SettingChange::Colors(Colors::Computer)).saved);
        let text = fs::read_to_string(&path).unwrap();
        assert!(
            !text.contains("colors") && text.contains("language = \"ja\""),
            "{text}"
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_name_this_build_does_not_have_is_a_wrong_value_named_and_kept() {
        for wrong in ["\"sepia\"", "\"Light\"", "3", "true", "[\"dark\"]"] {
            let (dir, path) = file(
                "colors-wrong",
                &format!("colors = {wrong}\nline_wrap = false\n"),
            );
            let loaded = load_settings_file(&path, false);
            assert_eq!(loaded.settings.colors, Colors::Computer, "{wrong}");
            assert!(!loaded.settings.line_wrap, "the others are read: {wrong}");
            match &loaded.outcome {
                Outcome::Repaired { reset } => {
                    assert_eq!(reset, &vec![SettingValue::Colors], "{wrong}")
                }
                other => panic!("{wrong}: {other:?}"),
            }
            assert!(
                fs::read_to_string(&path)
                    .unwrap()
                    .contains(&format!("colors = {wrong}"))
            );
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn a_change_to_one_setting_does_not_touch_the_colors() {
        let (dir, path) = file("colors-alone", "colors = \"light-high\"\n");
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        assert!(store.update(SettingChange::LineWrap(false)).saved);
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .contains("colors = \"light-high\"")
        );
        let _ = fs::remove_dir_all(dir);
    }
}

// ── RFC-080 §5.1, §11.1.7: the font for writing and the line spacing ───────────

mod writing_settings {
    use super::durable::scratch;
    use super::*;
    use omriss_ui::{LineSpacing, WritingFont};
    use std::fs;

    fn file(label: &str, text: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = scratch(label);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::write(&path, text).unwrap();
        (dir, path)
    }

    #[test]
    fn each_font_and_each_spacing_is_kept_by_its_name_and_read_back() {
        for font in WritingFont::ALL {
            for spacing in LineSpacing::ALL {
                let (dir, path) = file("writing-each", "# mine\nfuture = 1\n");
                let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
                assert!(store.update(SettingChange::WritingFont(font)).saved);
                assert!(store.update(SettingChange::LineSpacing(spacing)).saved);
                let loaded = load_settings_file(&path, false);
                assert_eq!(loaded.settings.writing_font, font);
                assert_eq!(loaded.settings.line_spacing, spacing);
                let text = fs::read_to_string(&path).unwrap();
                assert!(
                    text.contains(&format!("writing_font = \"{}\"", font.attr())),
                    "{text}"
                );
                assert!(
                    text.contains(&format!("line_spacing = \"{}\"", spacing.attr())),
                    "{text}"
                );
                assert!(
                    text.contains("# mine") && text.contains("future = 1"),
                    "{text}"
                );
                let _ = fs::remove_dir_all(dir);
            }
        }
    }

    #[test]
    fn a_name_this_build_does_not_have_is_a_wrong_value_named_and_kept() {
        for (key, wrong, value) in [
            ("writing_font", "\"comic\"", SettingValue::WritingFont),
            ("writing_font", "2", SettingValue::WritingFont),
            ("writing_font", "[\"mono\"]", SettingValue::WritingFont),
            ("line_spacing", "\"wide\"", SettingValue::LineSpacing),
            ("line_spacing", "1.5", SettingValue::LineSpacing),
            ("line_spacing", "true", SettingValue::LineSpacing),
        ] {
            let (dir, path) = file(
                "writing-wrong",
                &format!("{key} = {wrong}\nline_wrap = false\n"),
            );
            let loaded = load_settings_file(&path, false);
            assert_eq!(
                loaded.settings.writing_font,
                WritingFont::Mono,
                "{key} {wrong}"
            );
            assert_eq!(
                loaded.settings.line_spacing,
                LineSpacing::Normal,
                "{key} {wrong}"
            );
            assert!(
                !loaded.settings.line_wrap,
                "the others are read: {key} {wrong}"
            );
            match &loaded.outcome {
                Outcome::Repaired { reset } => assert_eq!(reset, &vec![value], "{key} {wrong}"),
                other => panic!("{key} {wrong}: {other:?}"),
            }
            assert!(
                fs::read_to_string(&path)
                    .unwrap()
                    .contains(&format!("{key} = {wrong}"))
            );
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn changing_one_leaves_the_other_and_the_rest_as_they_were() {
        let (dir, path) = file(
            "writing-alone",
            "writing_font = \"serif\"\nline_spacing = \"loose\"\ncolors = \"dark\"\n",
        );
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        assert!(
            store
                .update(SettingChange::LineSpacing(LineSpacing::Relaxed))
                .saved
        );
        let text = fs::read_to_string(&path).unwrap();
        assert!(
            text.contains("writing_font = \"serif\"") && text.contains("colors = \"dark\""),
            "{text}"
        );
        assert!(text.contains("line_spacing = \"relaxed\""), "{text}");
        let _ = fs::remove_dir_all(dir);
    }
}
