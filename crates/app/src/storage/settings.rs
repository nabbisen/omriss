//! Application settings: persistent local configuration (RFC-036).
//!
//! Settings are stored in the OS-appropriate user config directory:
//!   Linux   : ~/.config/omriss/settings.toml
//!   macOS   : ~/Library/Application Support/omriss/settings.toml
//!   Windows : %APPDATA%\omriss\settings.toml
//!
//! INVARIANT (RFC-036): settings never touch or reference the content of
//! Markdown documents. The settings file may hold file *paths* in the
//! recent-files list, but never document bodies or headings.
//!
//! Failure policy (RFC-083 §10): the user is never blocked from opening the editor by a
//! bad config file, and never loses a setting silently. A wrong value resets that value
//! only; a file that cannot be read is set aside, never overwritten; and in each case the
//! user is told, in words. Settings are loaded **once**, at start (`read`), and changed
//! through **one** writer, [`store::SettingsStore`] (`store`).

use std::path::PathBuf;

mod read;
mod store;
mod values;

pub(crate) use read::{Loaded, Outcome, UnreadableWhy, load_settings_file};
#[cfg(test)]
pub(crate) use store::SaveWhy;
pub(crate) use store::{SettingsNotice, SettingsStore};
pub(crate) use values::SettingValue;

/// Maximum number of paths kept in the recent-files list.
const MAX_RECENT: usize = 10;

/// All persisted application preferences (RFC-036 §4 initial settings).
#[derive(Debug, Clone, PartialEq)]
pub struct AppSettings {
    /// Ordered list of recently opened file paths (most recent first).
    pub recent_files: Vec<String>,

    /// Editor font size in points.
    pub font_size: u8,

    /// Whether long lines wrap in the body editor.
    pub line_wrap: bool,

    /// Whether the Document Map is shown (RFC-087). Shown unless the writer hid it,
    /// so a settings file written before this field loads with the map shown.
    pub document_map_visible: bool,

    /// The language the user chose, as a BCP 47 tag (RFC-083 §10.7). **Absent means "follow
    /// the computer"**, detected at start, so nothing changes for anyone who never chose.
    pub language: Option<String>,

    /// Keys this version does not know, kept and written back unchanged (RFC-083 §10.3): a
    /// settings file written by a newer omriss survives a run of an older one.
    unknown: toml::Table,
}

fn default_font_size() -> u8 {
    14
}
fn default_true() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            recent_files: Vec::new(),
            font_size: default_font_size(),
            line_wrap: default_true(),
            document_map_visible: default_true(),
            language: None,
            unknown: toml::Table::new(),
        }
    }
}

impl AppSettings {
    /// Returns the platform-specific path for the settings file, or `None`
    /// when the config directory cannot be determined.
    pub fn settings_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("omriss").join("settings.toml"))
    }

    /// Adds the file at `path` to the recent-files list, if it can be listed: the list
    /// is TOML, whose strings are text, so a path that is not valid UTF-8 cannot be
    /// kept in it without being changed into a different path (RFC-068 §7.5). Such a
    /// file opens and saves at its own path all the same; it just is not remembered.
    /// Returns whether it was added.
    pub fn push_recent_path(&mut self, path: &std::path::Path) -> bool {
        match path.to_str() {
            Some(text) => {
                self.push_recent(text);
                true
            }
            None => false,
        }
    }

    /// Adds `path` to the front of the recent-files list, deduplicating and
    /// capping at `MAX_RECENT` entries.
    pub fn push_recent(&mut self, path: &str) {
        self.recent_files.retain(|p| p != path);
        self.recent_files.insert(0, path.to_string());
        self.recent_files.truncate(MAX_RECENT);
    }

    /// Removes a specific path from the recent-files list.
    #[allow(dead_code)]
    pub(crate) fn remove_recent(&mut self, path: &str) {
        self.recent_files.retain(|p| p != path);
    }

    /// Returns only the recent paths that still exist on disk.
    pub fn valid_recent_files(&self) -> Vec<String> {
        self.recent_files
            .iter()
            .filter(|p| std::path::Path::new(p.as_str()).exists())
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests;
