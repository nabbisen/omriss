use super::*;
use crate::storage::settings::SettingsUpdate;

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
                reset: vec![SettingValue::SomeRecentFiles]
            },
            "named as some entries of the list: the others are used"
        );
        // A list with no entry that is text is named whole.
        let (dir2, path2) = file("list-none", b"recent_files = [1, 2]\n");
        assert_eq!(
            load_settings_file(&path2).outcome,
            Outcome::Repaired {
                reset: vec![SettingValue::RecentFiles]
            }
        );
        let _ = fs::remove_dir_all(dir2);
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
        // An ordinary change, then read the file back as a newer omriss would.
        assert!(
            told(store.update(SettingValue::RecentFiles, |s| s.push_recent("/a.md"))).is_none()
        );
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
        assert!(told(store.update(SettingValue::FontSize, |s| s.font_size = 20)).is_none());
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
        assert!(
            told(store.update(SettingValue::RecentFiles, |s| s.push_recent("/new.md"))).is_none()
        );
        assert!(
            told(
                store.update(SettingValue::DocumentMap, |s| s.document_map_visible =
                    false)
            )
            .is_none()
        );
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
        assert!(told(store.update(SettingValue::FontSize, |s| s.font_size = 40)).is_none());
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
            told(store.update(SettingValue::LineWrap, |s| s.line_wrap = false)).is_none(),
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
        assert!(
            told(store.update(SettingValue::RecentFiles, |s| s.push_recent("/a.md"))).is_none()
        );
        assert!(
            told(
                store.update(SettingValue::DocumentMap, |s| s.document_map_visible =
                    false)
            )
            .is_none()
        );
        assert!(
            told(store.update(SettingValue::Language, |s| s.language = Some("ja".into())))
                .is_none()
        );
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
        let first = told(store.update(SettingValue::FontSize, |s| s.font_size = 33));
        let second = told(store.update(SettingValue::FontSize, |s| s.font_size = 34));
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
        let _ = store.update(SettingValue::RecentFiles, |s| {
            s.push_recent_path(std::path::Path::new("/opened.md"));
        });
        let _ = store.update(SettingValue::DocumentMap, |s| {
            s.document_map_visible = false
        });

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
        let _ = store.update(SettingValue::RecentFiles, |s| {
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
        let _ = store.update(SettingValue::Language, |s| {
            s.language = Some(Locale::Ja.tag().to_string())
        });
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
            en.contains("/c/settings.toml")
                && en.contains("Settings are not saved in this session"),
            "{en}"
        );
        let ja = settings_notice_text(Locale::Ja, &notice);
        assert!(
            ja.contains("/c/settings.toml") && ja.contains("保存しません"),
            "{ja}"
        );
        // A file that could not be *read* is not said to be "not set aside" (RFC-083 §11.4): nothing
        // was tried on it. The could-not-move words are for the could-not-move case.
        assert!(!en.contains("set it aside"), "{en}");
        let not_moved = SettingsNotice::Unreadable {
            why: UnreadableWhy::NotToml,
            file: PathBuf::from("/c/settings.toml"),
            kept_as: None,
        };
        assert!(settings_notice_text(Locale::En, &not_moved).contains("could not set it aside"));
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
        app_code()
            .into_iter()
            .filter(|(_, code)| code.contains(needle))
            .map(|(f, _)| f)
            .collect()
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
        // The file is written by the store, and by nothing else.
        let writers = files_with("write_settings(");
        assert!(
            writers.iter().all(|f| f == "storage/settings/store.rs"),
            "{writers:?}"
        );
        // Every change goes through `change_settings`; the store's `update` has one caller. **Any** call
        // of a method called `update` is looked at, whatever its receiver is called, and a path call
        // too: a second caller, spelled in any way, fails here and is decided on.
        let callers = files_with(".update(");
        assert_eq!(callers, vec!["shell/app_ctx.rs"], "{callers:?}");
        let ctx = app_code()
            .into_iter()
            .find(|(f, _)| f == "shell/app_ctx.rs")
            .unwrap()
            .1;
        assert_eq!(ctx.matches(".update(").count(), 1, "{ctx}");
        assert!(ctx.contains("settings.write().update(touched, change)"));
        assert!(
            files_with("SettingsStore::update(").is_empty(),
            "the store's update is called as a method, in one place"
        );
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

// ── RFC-083 §11: two processes, values kept, edits in place, notices that are true ──────────────────

mod round_two {
    use super::durable::scratch;
    use super::*;
    use crate::storage::settings::SettingsUpdate;
    use omriss_ui::i18n::Locale;
    use std::fs;
    use std::path::{Path, PathBuf};

    fn dir_with(label: &str, text: &[u8]) -> (PathBuf, PathBuf) {
        let dir = scratch(label);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        fs::write(&path, text).unwrap();
        (dir, path)
    }

    fn text(path: &Path) -> String {
        fs::read_to_string(path).unwrap()
    }

    fn open(store: &mut SettingsStore, file: &str) -> SettingsUpdate {
        store.update(SettingValue::RecentFiles, |s| s.push_recent(file))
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
        a.update(SettingValue::Language, |s| s.language = Some("ja".into()));
        open(&mut b, "/from-b-2.md");
        b.update(SettingValue::DocumentMap, |s| {
            s.document_map_visible = false
        });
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
        a.update(SettingValue::Language, |s| s.language = Some("ja".into()));
        open(&mut b, "/x.md");
        assert!(text(&path).contains("language = \"ja\""), "{}", text(&path));
        let _ = fs::remove_dir_all(dir);
    }

    /// The read at a write is handled as at start: a file that became not-TOML is set aside first.
    #[test]
    fn a_file_that_turned_into_garbage_meanwhile_is_set_aside_at_the_next_write() {
        let (dir, path) = dir_with("garbage-later", b"font_size = 18\n");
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
                kept_as: Some(dir.join("settings.toml.bak"))
            }]
        );
        assert!(update.saved);
        assert_eq!(fs::read(dir.join("settings.toml.bak")).unwrap(), damaged);
        assert_eq!(
            load_settings_file(&path).settings.recent_files,
            vec!["/x.md"]
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_file_that_cannot_be_read_at_a_write_is_not_written_then_or_again() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, path) = dir_with("unreadable-later", b"font_size = 18\n");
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
                ..
            }]
        ));
        // The notice says nothing is saved this session: so it is not, even once the file can be read.
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        let again = open(&mut store, "/y.md");
        assert!(!again.saved && again.notices.is_empty(), "{again:?}");
        assert_eq!(text(&path), "font_size = 18\n");
        assert_eq!(store.settings().recent_files, vec!["/y.md", "/x.md"]);
        let _ = fs::remove_dir_all(dir);
    }

    // ── 2. A value this build cannot read is kept as written ──

    #[test]
    fn a_language_a_newer_omriss_wrote_stays_in_the_file_through_every_other_write() {
        let (dir, path) = dir_with(
            "newer-language",
            b"language = \"fr\"\nfont_size = 18\nfuture_flag = true\n",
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
        store.update(SettingValue::DocumentMap, |s| {
            s.document_map_visible = false
        });
        let after = text(&path);
        assert!(after.contains("language = \"fr\"\n"), "{after}");
        assert!(after.contains("future_flag = true\n"), "{after}");

        // Every start while the file holds it says so: true each time.
        let (_, again) = SettingsStore::load_at(Some(path.clone()));
        assert_eq!(again, named);

        // Until this build writes that setting itself: a choice in the language list.
        store.update(SettingValue::Language, |s| s.language = Some("ja".into()));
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
        let wrong = "recent_files = 5\nfont_size = \"huge\"\nline_wrap = \"yes\"\n\
                     document_map_visible = 3\nlanguage = 7\n";
        for (touched, key, apply) in [
            (
                SettingValue::RecentFiles,
                "recent_files = 5",
                (|s: &mut AppSettings| s.push_recent("/x.md")) as fn(&mut AppSettings),
            ),
            (SettingValue::FontSize, "font_size = \"huge\"", |s| {
                s.font_size = 20
            }),
            (SettingValue::LineWrap, "line_wrap = \"yes\"", |s| {
                s.line_wrap = false
            }),
            (SettingValue::DocumentMap, "document_map_visible = 3", |s| {
                s.document_map_visible = false
            }),
            (SettingValue::Language, "language = 7", |s| {
                s.language = Some("en".into())
            }),
        ] {
            let (dir, path) = dir_with("every-wrong", wrong.as_bytes());
            let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
            store.update(touched, apply);
            let after = text(&path);
            // The one that was written is replaced; each of the others is as it was.
            for other in wrong.lines().filter(|l| *l != key) {
                assert!(
                    after.contains(other),
                    "{touched:?}: {other} is gone from\n{after}"
                );
            }
            assert!(
                !after.contains(key),
                "{touched:?}: {key} was not replaced\n{after}"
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
        store.update(SettingValue::FontSize, |s| s.font_size = 16);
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
                        font_size   =   18   # I like it big\r\n\
                        \r\n\
                        [future]\r\n\
                        # a newer omriss's table\r\n\
                        nested = 'kept'\r\n\
                        \r\n\
                        # ---\r\n";
        let (dir, path) = dir_with("hand-edited", original.as_bytes());
        let (mut store, _) = SettingsStore::load_at(Some(path.clone()));
        store.update(SettingValue::FontSize, |s| s.font_size = 20);
        let after = text(&path);
        assert_eq!(
            after,
            original.replace("font_size   =   18   #", "font_size   =   20   #"),
            "only the value's own text changed"
        );
        // A setting that was not in the file is added among the top-level keys (a key after a table
        // header would belong to the table), and nothing else changes.
        store.update(SettingValue::LineWrap, |s| s.line_wrap = false);
        assert_eq!(
            text(&path),
            after.replace("big\r\n", "big\r\nline_wrap = false\r\n")
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_byte_order_mark_the_file_began_with_does_not_stop_an_edit_and_is_kept() {
        let (dir, path) = dir_with("bom-edit", b"\xEF\xBB\xBFfont_size = 18\n");
        let (mut store, notices) = SettingsStore::load_at(Some(path.clone()));
        assert!(notices.is_empty());
        let update = store.update(SettingValue::FontSize, |s| s.font_size = 22);
        assert!(update.saved && update.notices.is_empty(), "{update:?}");
        assert_eq!(load_settings_file(&path).settings.font_size, 22);
        assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFfont_size = 22\n");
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
            "font_size",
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
        let first = store.update(SettingValue::FontSize, |s| s.font_size = 33);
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
        let third = store.update(SettingValue::LineWrap, |s| s.line_wrap = false);
        assert!(third.saved, "the next write that can be, is: {third:?}");
        let on_disk = load_settings_file(&path).settings;
        assert_eq!(
            on_disk.font_size, 33,
            "the change that could not be written was written"
        );
        assert_eq!(on_disk.recent_files, vec!["/x.md"]);
        assert!(!on_disk.line_wrap);

        // A success re-arms the notice: a later failure is told again (the first one was removed).
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
        let fourth = store.update(SettingValue::FontSize, |s| s.font_size = 40);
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
                kept_as: None
            }]
        );
        assert!(!store.writable());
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
    fn a_notice_is_named_by_what_it_says_never_by_its_place() {
        let repaired = SettingsNotice::Repaired {
            reset: vec![SettingValue::Language],
        };
        let other = SettingsNotice::Repaired {
            reset: vec![SettingValue::FontSize],
        };
        let cannot = SettingsNotice::CannotSave {
            why: SaveWhy::Other,
        };
        let unreadable = SettingsNotice::Unreadable {
            why: UnreadableWhy::NotToml,
            file: PathBuf::from("/c/settings.toml"),
            kept_as: None,
        };
        let keys = [repaired.key(), other.key(), cannot.key(), unreadable.key()];
        for (i, a) in keys.iter().enumerate() {
            for b in &keys[i + 1..] {
                assert_ne!(a, b);
            }
        }
        // The same notice, whatever its why: a later "could not be saved" is the same one.
        assert_eq!(
            cannot.key(),
            SettingsNotice::CannotSave {
                why: SaveWhy::StorageFull
            }
            .key()
        );
    }
}
