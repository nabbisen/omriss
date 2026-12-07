//! One in-memory copy, one writer (RFC-083 §10.5).
//!
//! The settings are loaded once, at start, into a [`SettingsStore`] the shell holds. Every change
//! goes through [`SettingsStore::update`]: it changes the copy and writes it. There is no
//! read-change-write anywhere, which is what let one damaged value be written over by the next
//! ordinary action.

use std::io;
use std::path::PathBuf;

use super::{AppSettings, Loaded, Outcome, SettingValue, UnreadableWhy, load_settings_file};

/// Why settings could not be saved, in the words the notice has for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SaveWhy {
    /// The folder or the file does not allow it (permissions, a read-only disk).
    NotAllowed,
    StorageFull,
    /// There is no settings folder on this computer.
    NoFolder,
    Other,
}

impl SaveWhy {
    pub(crate) fn of(kind: io::ErrorKind) -> Self {
        match kind {
            io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => {
                SaveWhy::NotAllowed
            }
            io::ErrorKind::StorageFull => SaveWhy::StorageFull,
            _ => SaveWhy::Other,
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            SaveWhy::NotAllowed => "settings.why.not_allowed",
            SaveWhy::StorageFull => "settings.why.storage_full",
            SaveWhy::NoFolder => "settings.why.no_folder",
            SaveWhy::Other => "settings.why.other",
        }
    }
}

/// What the user is told about their settings (RFC-083 §10.6). Held structured, so that it is put
/// into words in the language that is current when it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SettingsNotice {
    /// The file was TOML and some values were wrong: they were reset.
    Repaired { reset: Vec<SettingValue> },
    /// The file could not be used. `kept_as` is where the old one went; `None` means it is where it
    /// was, and this session writes no settings.
    Unreadable {
        why: UnreadableWhy,
        file: PathBuf,
        kept_as: Option<PathBuf>,
    },
    /// Settings could not be saved in this session.
    CannotSave { why: SaveWhy },
}

#[derive(Debug, Clone)]
pub(crate) struct SettingsStore {
    settings: AppSettings,
    /// `None` when there is no settings folder at all.
    path: Option<PathBuf>,
    writable: bool,
    /// A write that failed has been told once; it is not told again this session.
    told_cannot_save: bool,
}

/// A store that holds the defaults and writes nowhere: what the app has when it is started with no
/// start-up load (a test).
impl Default for SettingsStore {
    fn default() -> Self {
        Self {
            settings: AppSettings::default(),
            path: None,
            writable: false,
            told_cannot_save: true,
        }
    }
}

impl SettingsStore {
    /// Loads the settings: **the one load, at start-up.** Returns the store and what the user is to
    /// be told.
    pub(crate) fn load() -> (Self, Vec<SettingsNotice>) {
        Self::load_at(AppSettings::settings_path())
    }

    pub(crate) fn load_at(path: Option<PathBuf>) -> (Self, Vec<SettingsNotice>) {
        let Some(file) = path.clone() else {
            // No folder for settings on this computer: they work, and are not kept.
            let store = Self {
                told_cannot_save: true,
                ..Self::default()
            };
            return (
                store,
                vec![SettingsNotice::CannotSave {
                    why: SaveWhy::NoFolder,
                }],
            );
        };
        let Loaded {
            settings,
            outcome,
            writable,
        } = load_settings_file(&file);
        let mut notices = Vec::new();
        let mut told_cannot_save = false;
        match outcome {
            Outcome::Read => {}
            Outcome::Repaired { reset } => notices.push(SettingsNotice::Repaired { reset }),
            Outcome::Unreadable { why, kept_as } => {
                // A file left where it is already says "no settings are saved this session": it
                // is not said twice.
                if kept_as.is_none() {
                    told_cannot_save = true;
                }
                notices.push(SettingsNotice::Unreadable { why, file, kept_as });
            }
        }
        (
            Self {
                settings,
                path,
                writable,
                told_cannot_save,
            },
            notices,
        )
    }

    pub(crate) fn settings(&self) -> &AppSettings {
        &self.settings
    }

    /// Changes the copy and writes it. The change is kept for this session whether or not it could
    /// be written. Returns a notice **once**, the first time a write fails.
    pub(crate) fn update(
        &mut self,
        change: impl FnOnce(&mut AppSettings),
    ) -> Option<SettingsNotice> {
        change(&mut self.settings);
        if !self.writable {
            return None;
        }
        let path = self.path.as_ref()?;
        match write_settings(path, &self.settings) {
            Ok(()) => None,
            Err(e) if !self.told_cannot_save => {
                self.told_cannot_save = true;
                Some(SettingsNotice::CannotSave {
                    why: SaveWhy::of(e.kind()),
                })
            }
            Err(_) => None,
        }
    }
}

/// Writes the settings file, creating its folder, through the same durable write as a document
/// (RFC-068 §7.1): the old file is intact until the new one is complete and renamed over it.
pub(crate) fn write_settings(path: &std::path::Path, settings: &AppSettings) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = settings.to_toml()?;
    crate::file::durable_write::write_durably(path, text.as_bytes()).map(|_| ())
}

#[cfg(test)]
impl SettingsStore {
    pub(crate) fn writable(&self) -> bool {
        self.writable
    }
}
