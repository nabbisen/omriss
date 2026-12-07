//! One writer (RFC-083 §10.5, §11.1).
//!
//! The settings are loaded at start into a [`SettingsStore`] the shell holds, and every change goes
//! through [`SettingsStore::update`]. **Every write first reads the file again** (the start-up reader),
//! applies the change to what it read, and **edits that file's text** with `toml_edit` (§11.3): the value
//! that changed is the only text that changes, so another omriss process's changes, a newer omriss's
//! values, a hand-edited file's comments and key order all survive. The in-memory copy becomes what was
//! written. One copy per process, written whole, is what lost one process's recent files to the other.

use std::io;
use std::path::PathBuf;

use toml_edit::{Document, Item, Value};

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

impl SettingsNotice {
    /// What makes this notice the same notice: dismissing is by this, never by the row it is shown in
    /// (§11.4), so a notice added or removed meanwhile cannot make a click dismiss another.
    pub(crate) fn key(&self) -> String {
        match self {
            SettingsNotice::Repaired { reset } => format!(
                "repaired:{}",
                reset
                    .iter()
                    .map(|v| v.name_key())
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            SettingsNotice::Unreadable { file, .. } => format!("unreadable:{}", file.display()),
            SettingsNotice::CannotSave { .. } => "cannot_save".to_string(),
        }
    }
}

/// What a change did, for the shell to show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SettingsUpdate {
    /// Notices to show now: a file found damaged at this write and set aside, or a first failure to save.
    pub notices: Vec<SettingsNotice>,
    /// The file was written. A "could not be saved" notice is then no longer true, and is removed (§11.4).
    pub saved: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct SettingsStore {
    settings: AppSettings,
    /// `None` when there is no settings folder at all.
    path: Option<PathBuf>,
    writable: bool,
    /// A write that failed has been told; it is not told again until a write has succeeded.
    told_cannot_save: bool,
    /// Settings changed in this session whose write failed. They are used all the same, and are
    /// written with the next write that can be: the notice says omriss will try again.
    unsaved: Vec<SettingValue>,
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
            unsaved: Vec::new(),
        }
    }
}

impl SettingsStore {
    /// Loads the settings: **the load at start-up.** Returns the store and what the user is to be
    /// told.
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
            ..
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
                unsaved: Vec::new(),
            },
            notices,
        )
    }

    pub(crate) fn settings(&self) -> &AppSettings {
        &self.settings
    }

    /// Changes the setting `touched` and writes it. `change` changes that setting and no other.
    ///
    /// The file is read again first, and handled as at start (§11.1): one that is not TOML is set
    /// aside before anything is written; one that cannot be read, or cannot be set aside, is not
    /// written, and nothing is written for the rest of the session. The change is applied to what was
    /// read, and the file's text is edited in that one value. A change that could not be written is
    /// kept for the session, told once, and written with the next write.
    pub(crate) fn update(
        &mut self,
        touched: SettingValue,
        change: impl FnOnce(&mut AppSettings),
    ) -> SettingsUpdate {
        let mut told = SettingsUpdate::default();
        let Some(path) = self.path.clone().filter(|_| self.writable) else {
            change(&mut self.settings);
            return told;
        };
        let Loaded {
            settings: mut current,
            outcome,
            writable,
            text,
        } = load_settings_file(&path);
        if let Outcome::Unreadable { why, kept_as } = outcome {
            if kept_as.is_none() {
                self.told_cannot_save = true;
            }
            told.notices.push(SettingsNotice::Unreadable {
                why,
                file: path.clone(),
                kept_as,
            });
        }
        if !writable {
            // Not ours to write, now or again in this session (the notice says so).
            self.writable = false;
            change(&mut self.settings);
            return told;
        }
        // What this session changed and could not write comes along with this write.
        for earlier in self.unsaved.clone() {
            copy_value(&mut current, &self.settings, earlier);
        }
        let before = current.clone();
        change(&mut current);
        debug_assert!(
            only_differs_in(&before, &current, touched),
            "a change to {touched:?} changed another setting"
        );
        let mut written = self.unsaved.clone();
        if !written.contains(&touched) {
            written.push(touched);
        }
        let result = write_changes(&path, text.as_deref(), &current, &written);
        self.settings = current;
        match result {
            Ok(()) => {
                self.unsaved.clear();
                self.told_cannot_save = false;
                told.saved = true;
            }
            Err(e) => {
                self.unsaved = written;
                if !self.told_cannot_save {
                    self.told_cannot_save = true;
                    told.notices.push(SettingsNotice::CannotSave {
                        why: SaveWhy::of(e.kind()),
                    });
                }
            }
        }
        told
    }
}

/// Copies one setting from `from` to `to`.
fn copy_value(to: &mut AppSettings, from: &AppSettings, which: SettingValue) {
    match which {
        SettingValue::RecentFiles | SettingValue::SomeRecentFiles => {
            to.recent_files = from.recent_files.clone()
        }
        SettingValue::FontSize => to.font_size = from.font_size,
        SettingValue::LineWrap => to.line_wrap = from.line_wrap,
        SettingValue::DocumentMap => to.document_map_visible = from.document_map_visible,
        SettingValue::Language => to.language = from.language.clone(),
    }
}

/// Whether `a` and `b` agree on every setting but `which` (the store's check that a change touches the
/// one setting it says it does).
fn only_differs_in(a: &AppSettings, b: &AppSettings, which: SettingValue) -> bool {
    let mut b = b.clone();
    copy_value(&mut b, a, which);
    &b == a
}

/// The value of `which` in `settings`, as TOML. `None`: the key is not in the file (no language chosen).
fn toml_value(settings: &AppSettings, which: SettingValue) -> Option<Value> {
    Some(match which {
        SettingValue::RecentFiles | SettingValue::SomeRecentFiles => {
            Value::Array(settings.recent_files.iter().map(String::as_str).collect())
        }
        SettingValue::FontSize => Value::from(i64::from(settings.font_size)),
        SettingValue::LineWrap => Value::from(settings.line_wrap),
        SettingValue::DocumentMap => Value::from(settings.document_map_visible),
        SettingValue::Language => Value::from(settings.language.as_deref()?),
    })
}

/// Sets `which`'s key in `doc`: the value's text is replaced and the comment and spacing around it are
/// kept; a key that is not there is added at the end; no value removes the key.
fn put(doc: &mut Document, settings: &AppSettings, which: SettingValue) {
    let key = which.key();
    let Some(mut new) = toml_value(settings, which) else {
        doc.as_table_mut().remove(key);
        return;
    };
    match doc.as_table_mut().get_mut(key) {
        Some(item) => match item.as_value_mut() {
            Some(old) => {
                *new.decor_mut() = old.decor().clone();
                *old = new;
            }
            // A table or the like where a value belongs: replaced (it was not a value this build reads).
            None => *item = Item::Value(new),
        },
        None => {
            doc.as_table_mut().insert(key, Item::Value(new));
        }
    }
}

/// Writes the changes to the file: the text that was read, edited in the settings in `which`. With no
/// text (no file yet) a new file is made, holding every setting.
fn write_changes(
    path: &std::path::Path,
    text: Option<&str>,
    settings: &AppSettings,
    which: &[SettingValue],
) -> io::Result<()> {
    let out = match text {
        Some(text) => {
            let mut doc: Document = text.parse().map_err(io::Error::other)?;
            for one in which {
                put(&mut doc, settings, *one);
            }
            restore_style(text, doc.to_string())
        }
        None => new_file_text(settings),
    };
    write_text(path, &out)
}

/// `toml_edit` reads every line ending as `\n` and drops a byte order mark; a file that was edited on
/// Windows has `\r\n`, and may begin with one. The edited text gets them back, so that the only text
/// that differs from the file is the value that changed (§11.3). A file whose endings are mixed is
/// written with `\n` throughout: its lines cannot be told apart once read.
fn restore_style(original: &str, mut edited: String) -> String {
    let crlf = original.matches("\r\n").count();
    if crlf > 0 && crlf == original.matches('\n').count() {
        edited = edited.replace('\n', "\r\n");
    }
    match original.strip_prefix('\u{feff}') {
        Some(_) => format!("\u{feff}{edited}"),
        None => edited,
    }
}

/// The text of a new settings file: every setting this version has.
fn new_file_text(settings: &AppSettings) -> String {
    let mut doc = Document::new();
    for one in [
        SettingValue::RecentFiles,
        SettingValue::FontSize,
        SettingValue::LineWrap,
        SettingValue::DocumentMap,
        SettingValue::Language,
    ] {
        put(&mut doc, settings, one);
    }
    doc.to_string()
}

/// Writes the settings file, creating its folder, through the same durable write as a document
/// (RFC-068 §7.1): the old file is intact until the new one is complete and renamed over it.
fn write_text(path: &std::path::Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    crate::file::durable_write::write_durably(path, text.as_bytes()).map(|_| ())
}

/// A whole new file from `settings` (a test's fixture).
#[cfg(test)]
pub(crate) fn write_settings(path: &std::path::Path, settings: &AppSettings) -> io::Result<()> {
    write_text(path, &new_file_text(settings))
}

#[cfg(test)]
impl SettingsStore {
    pub(crate) fn writable(&self) -> bool {
        self.writable
    }
}
