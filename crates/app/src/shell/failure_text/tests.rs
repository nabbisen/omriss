//! RFC-073 §8.1–§8.3: every failure in words, in both locales, and none of them
//! the operating system's.

use std::io::{Error, ErrorKind};
use std::path::Path;

use omriss_ui::i18n::Locale;

use super::{
    dialog_did_not_open_key, dialog_did_not_open_key_on, open_failure_message, open_io_key,
    save_failure_key,
};
use crate::file::failure::{IoReason, OpenFailure};
use crate::file::file_dialog::DialogKind;

const LOCALES: [Locale; 2] = [Locale::En, Locale::Ja];

fn every_open_failure() -> Vec<OpenFailure> {
    let mut v = vec![
        OpenFailure::NotFound {
            path: "/tmp/a file.md".into(),
        },
        OpenFailure::NotReachable,
        OpenFailure::NotUtf8,
        OpenFailure::Internal,
        OpenFailure::CommandLineOption,
        OpenFailure::TooLarge {
            limit: crate::file::failure::MAX_FILE_BYTES,
        },
    ];
    for kind in [
        ErrorKind::PermissionDenied,
        ErrorKind::IsADirectory,
        ErrorKind::TimedOut,
        ErrorKind::Other,
        ErrorKind::UnexpectedEof,
    ] {
        v.push(OpenFailure::Io { kind });
    }
    v
}

#[test]
fn every_open_failure_has_a_message_in_both_locales_with_no_leftover_placeholder() {
    for locale in LOCALES {
        for failure in every_open_failure() {
            let text = open_failure_message(locale, &failure);
            assert!(
                !text.is_empty() && !text.contains('{'),
                "{failure:?}: {text}"
            );
            assert!(!text.starts_with("error."), "a key, not a message: {text}");
        }
    }
}

/// RFC-074 §16 (§8.1): the words, exactly, for a recent entry the portal no longer gives.
#[test]
fn a_file_the_portal_no_longer_gives_says_so_and_what_to_do() {
    assert_eq!(
        open_failure_message(Locale::En, &OpenFailure::NotReachable),
        "omriss can no longer reach this file. If it still exists, open it with Open, and omriss can read it again."
    );
    let ja = open_failure_message(Locale::Ja, &OpenFailure::NotReachable);
    assert_eq!(
        ja,
        "omriss はこのファイルにアクセスできなくなりました。ファイルがまだある場合は、「開く」で選び直すと、また読み込めます。"
    );
    // No path: the machine-made one tells the reader nothing; and no blame, no OS words.
    for locale in LOCALES {
        let words = open_failure_message(locale, &OpenFailure::NotReachable);
        assert!(
            !words.contains("/run/user") && !words.to_lowercase().contains("os error"),
            "{words}"
        );
    }
}

/// What kind of failure a path gives: a portal's path that is not there (or not given) is "not reachable"; any
/// other path keeps the words it had.
#[test]
fn only_a_portals_path_is_told_it_cannot_be_reached() {
    use std::path::Path;
    let portal = Path::new("/run/user/1000/doc/ab12cd/notes.md");
    let own = Path::new("/home/me/notes.md");
    let gone = Error::from(ErrorKind::NotFound);
    let denied = Error::from(ErrorKind::PermissionDenied);
    assert_eq!(
        OpenFailure::from_io(portal, &gone),
        OpenFailure::NotReachable
    );
    assert_eq!(
        OpenFailure::from_io(portal, &denied),
        OpenFailure::NotReachable
    );
    assert_eq!(
        OpenFailure::from_io(own, &gone),
        OpenFailure::NotFound {
            path: "/home/me/notes.md".into()
        }
    );
    assert_eq!(
        OpenFailure::from_io(own, &denied),
        OpenFailure::Io {
            kind: ErrorKind::PermissionDenied
        }
    );
    // A portal's file that WAS reached and is something else says what it is.
    for kind in [ErrorKind::IsADirectory, ErrorKind::InvalidData] {
        assert_eq!(
            OpenFailure::from_io(portal, &Error::from(kind)),
            OpenFailure::Io { kind }
        );
    }
}

#[test]
fn no_operating_system_text_reaches_a_message() {
    // What the OS says for each kind, and what `Error` prints: none of it may appear.
    for kind in [
        ErrorKind::PermissionDenied,
        ErrorKind::IsADirectory,
        ErrorKind::TimedOut,
        ErrorKind::Other,
    ] {
        let os_text = Error::from(kind).to_string();
        let os_raw = Error::from_raw_os_error(13).to_string();
        for locale in LOCALES {
            let text = open_failure_message(locale, &OpenFailure::Io { kind });
            assert!(!text.contains(&os_text), "{kind:?}: {text}");
            assert!(
                !text.contains(&os_raw) && !text.contains("os error"),
                "{text}"
            );
        }
    }
}

#[test]
fn the_path_is_data_and_is_interpolated() {
    let failure = OpenFailure::NotFound {
        path: "/home/u/{x}/notes.md".into(),
    };
    for locale in LOCALES {
        let text = open_failure_message(locale, &failure);
        assert!(text.contains("/home/u/{x}/notes.md"), "{text}");
    }
}

#[test]
fn a_missing_file_is_not_found_however_it_was_discovered() {
    let e = Error::from(ErrorKind::NotFound);
    assert_eq!(
        OpenFailure::from_io(Path::new("/x/y.md"), &e),
        OpenFailure::NotFound {
            path: "/x/y.md".into()
        }
    );
    assert_eq!(
        OpenFailure::from_io(
            Path::new("/x/y.md"),
            &Error::from(ErrorKind::PermissionDenied)
        ),
        OpenFailure::Io {
            kind: ErrorKind::PermissionDenied
        }
    );
}

#[test]
fn the_kinds_a_desktop_user_meets_have_their_own_words_and_the_rest_one_general_message() {
    assert_eq!(
        open_io_key(ErrorKind::PermissionDenied),
        "error.open.io.permission_denied"
    );
    assert_eq!(
        open_io_key(ErrorKind::IsADirectory),
        "error.open.io.is_a_directory"
    );
    assert_eq!(open_io_key(ErrorKind::TimedOut), "error.open.io.general");
    assert_eq!(open_io_key(ErrorKind::Other), "error.open.io.general");
    assert_eq!(
        IoReason::from_kind(ErrorKind::StorageFull),
        IoReason::StorageFull
    );
}

#[test]
fn every_save_failure_says_why_in_both_locales() {
    use omriss_ui::i18n::t;
    let cases = [
        (ErrorKind::PermissionDenied, "error.save.permission_denied"),
        (ErrorKind::StorageFull, "error.save.storage_full"),
        (ErrorKind::ReadOnlyFilesystem, "error.save.read_only"),
        (ErrorKind::NotFound, "error.save.folder_missing"),
        (ErrorKind::TimedOut, "error.save_failed"),
        (ErrorKind::IsADirectory, "error.save_failed"),
    ];
    for (kind, key) in cases {
        assert_eq!(save_failure_key(kind), key, "{kind:?}");
        for locale in LOCALES {
            let text = t(locale, key);
            assert_ne!(text, key, "{key} is in the catalog");
            assert!(!text.contains("os error"), "{text}");
        }
    }
    // The specific ones say something the general one does not.
    assert_ne!(
        t(Locale::En, "error.save.permission_denied"),
        t(Locale::En, "error.save_failed")
    );
    assert!(t(Locale::En, "error.save.permission_denied").contains("permission"));
    assert!(t(Locale::En, "error.save.storage_full").contains("full"));
}

#[test]
fn the_english_wording_says_utf8_files_not_utf8_markdown_files() {
    let text = open_failure_message(Locale::En, &OpenFailure::NotUtf8);
    assert!(text.contains("UTF-8"));
    assert!(!text.contains("Markdown"), "JSON is opened too: {text}");
}

#[test]
fn a_file_over_the_ceiling_is_told_its_limit_and_that_it_was_not_changed() {
    let failure = OpenFailure::TooLarge {
        limit: crate::file::failure::MAX_FILE_BYTES,
    };
    let en = open_failure_message(Locale::En, &failure);
    assert_eq!(
        en,
        "This file is larger than 100 MB, the largest omriss opens safely. It was not changed. Open it in a program made for large files."
    );
    let ja = open_failure_message(Locale::Ja, &failure);
    assert!(
        ja.contains("100 MB") && ja.contains("変更されていません"),
        "{ja}"
    );
    // The words follow the limit the failure carries, not a number written in the catalog.
    let other = open_failure_message(Locale::En, &OpenFailure::TooLarge { limit: 7_000_000 });
    assert!(
        other.contains("7 MB") && !other.contains("100 MB"),
        "{other}"
    );
}

// ── a dialog that never opened (RFC-089 §9.8) ──────────────────────────────────

fn did_not_open_words(kind: DialogKind, linux: bool, locale: Locale) -> String {
    omriss_ui::i18n::t(locale, dialog_did_not_open_key_on(kind, linux)).to_string()
}

#[test]
fn every_dialog_message_exists_in_both_locales() {
    for kind in [DialogKind::Open, DialogKind::Save] {
        for linux in [false, true] {
            for locale in LOCALES {
                let key = dialog_did_not_open_key_on(kind, linux);
                let words = did_not_open_words(kind, linux, locale);
                assert!(
                    !words.is_empty() && words != key,
                    "{key} in {locale:?}: {words:?}"
                );
            }
        }
    }
}

#[test]
fn open_says_no_file_was_opened_and_save_says_nothing_was_saved_and_the_text_is_still_here() {
    assert!(did_not_open_words(DialogKind::Open, false, Locale::En).contains("no file was opened"));
    let save = did_not_open_words(DialogKind::Save, false, Locale::En);
    assert!(save.contains("nothing was saved"), "{save}");
    assert!(save.contains("Your text is still here"), "{save}");
    let save_ja = did_not_open_words(DialogKind::Save, false, Locale::Ja);
    assert!(save_ja.contains("何も保存されていません"), "{save_ja}");
    assert!(save_ja.contains("残っています"), "{save_ja}");
    // Opening never says anything was saved.
    for locale in LOCALES {
        let open = did_not_open_words(DialogKind::Open, true, locale);
        assert!(!open.contains("saved") && !open.contains("保存"), "{open}");
    }
}

#[test]
fn only_linux_is_told_about_the_portal_and_zenity() {
    for kind in [DialogKind::Open, DialogKind::Save] {
        for locale in LOCALES {
            let plain = did_not_open_words(kind, false, locale);
            let linux = did_not_open_words(kind, true, locale);
            assert!(
                !plain.contains("zenity")
                    && !plain.contains("portal")
                    && !plain.contains("ポータル"),
                "{plain}"
            );
            assert!(linux.contains("zenity"), "{linux}");
            assert!(
                linux.starts_with(&plain),
                "the Linux message is the plain one with the sentence added: {linux}"
            );
        }
    }
    // What this system picks is by the system it is built for.
    let on_this_system = dialog_did_not_open_key(DialogKind::Open);
    assert_eq!(
        on_this_system,
        dialog_did_not_open_key_on(DialogKind::Open, cfg!(target_os = "linux"))
    );
}

#[test]
fn none_of_the_messages_blames_the_user_or_carries_the_systems_words() {
    for kind in [DialogKind::Open, DialogKind::Save] {
        for linux in [false, true] {
            for locale in LOCALES {
                let words = did_not_open_words(kind, linux, locale).to_lowercase();
                for blame in [
                    "you must",
                    "you failed",
                    "you did not",
                    "your fault",
                    "invalid",
                    "os error",
                ] {
                    assert!(!words.contains(blame), "{words}");
                }
            }
        }
    }
}
