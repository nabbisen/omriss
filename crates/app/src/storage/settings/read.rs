//! The loader (RFC-083 §10.1, §10.4): one file, three outcomes.
//!
//! * **Read**: every value is used. A missing file is not a fault: it is "Read" with the defaults.
//! * **Repaired**: the file is TOML but some values were wrong; each is not used, and the file keeps
//!   it as written until this build writes that setting itself (§11.2).
//! * **Unreadable**: the file exists but cannot be read, or is not TOML.
//!
//! **An unreadable file is never overwritten.** One that is not TOML is moved aside before anything
//! is written: to `settings.toml.bak` (replacing an older session's backup), and, when this session has
//! set one aside already, to the next free `settings.toml.bak.2`, `.3`, … (§13.4). One that cannot be
//! read, or cannot be moved, is left where it is and **is not written this time**: what the user
//! changes is used, and is written by the first write that finds the file readable again (§12.2).

use std::io;
use std::path::{Path, PathBuf};

use super::{AppSettings, SettingValue};

/// Why a settings file could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum UnreadableWhy {
    /// The file is not TOML (or not text).
    NotToml,
    /// The file could not be read at all.
    CannotRead(io::ErrorKind),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outcome {
    Read,
    Repaired {
        reset: Vec<SettingValue>,
    },
    Unreadable {
        why: UnreadableWhy,
        /// Where the old file was moved to, if it was.
        kept_as: Option<PathBuf>,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct Loaded {
    pub settings: AppSettings,
    pub outcome: Outcome,
    /// The file's text, when it was read and is TOML: what an edit starts from (RFC-083 §11.3). `None`
    /// when there is no file, or none that this session may use.
    pub text: Option<String>,
}

/// Where a file that is not TOML is set aside, beside it. The first one of a session is
/// `settings.toml.bak`, which replaces an older session's. A later one in the same session takes the
/// first name of `settings.toml.bak.2`, `.3`, … that nothing has, so it replaces nothing: this
/// session's backups are all still there (§13.4).
fn backup_path(path: &Path, set_aside_before: bool) -> PathBuf {
    let named = |suffix: String| {
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(suffix);
        path.with_file_name(name)
    };
    if !set_aside_before {
        return named(".bak".to_string());
    }
    let mut number = 2u32;
    // (`symlink_metadata`: a link that leads nowhere is still a name that is taken.)
    while named(format!(".bak.{number}")).symlink_metadata().is_ok() {
        number += 1;
    }
    named(format!(".bak.{number}"))
}

/// Loads the settings file at `path`. This is the one reader: it is called at start-up, and by the store
/// before each write, which edits what it read (RFC-083 §11.1), and nowhere else
/// (`one_reader_one_writer::only_the_store_reads_the_settings_file` holds the source to it).
/// `set_aside_before`: this session has set a file aside already ([`backup_path`]).
pub(crate) fn load_settings_file(path: &Path, set_aside_before: bool) -> Loaded {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        // No file yet: the defaults, and a first save makes one.
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Loaded {
                settings: AppSettings::default(),
                outcome: Outcome::Read,
                text: None,
            };
        }
        // It is there and cannot be read: it is not ours to touch.
        Err(e) => {
            return Loaded {
                settings: AppSettings::default(),
                outcome: Outcome::Unreadable {
                    why: UnreadableWhy::CannotRead(e.kind()),
                    kept_as: None,
                },
                text: None,
            };
        }
    };
    // (A byte order mark an editor on Windows may have added is read past by the TOML reader itself:
    // `a_byte_order_mark_is_not_part_of_the_text` holds that.)
    let parsed = std::str::from_utf8(&bytes).ok().and_then(|text| {
        toml::from_str::<toml::Table>(text)
            .ok()
            .map(|table| (table, text.to_string()))
    });
    match parsed {
        Some((table, text)) => {
            let (settings, reset) = AppSettings::from_table(table);
            let outcome = if reset.is_empty() {
                Outcome::Read
            } else {
                Outcome::Repaired { reset }
            };
            Loaded {
                settings,
                outcome,
                text: Some(text),
            }
        }
        None => {
            // Not TOML: moved aside before anything is written.
            let backup = backup_path(path, set_aside_before);
            let moved = crate::file::durable_write::move_aside(path, &backup).is_ok();
            Loaded {
                settings: AppSettings::default(),
                outcome: Outcome::Unreadable {
                    why: UnreadableWhy::NotToml,
                    kept_as: moved.then_some(backup),
                },
                text: None,
            }
        }
    }
}
