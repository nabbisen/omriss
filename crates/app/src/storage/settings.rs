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
//! bad config file, and never loses a setting silently. A wrong value is not used, and
//! stays in the file until that setting is changed (§11.2); a file that is not TOML is set
//! aside, one that cannot be read is left and tried again at the next change, neither is overwritten; and in each case the
//! user is told, in words. Settings are read at start, and changed through **one** writer,
//! [`store::SettingsStore`] (`store`), which reads the file again before each write and
//! edits it in place (§11.1, §11.3), so that two omriss processes do not lose each other's
//! changes.

use std::path::PathBuf;

mod read;
mod store;
mod values;

pub(crate) use read::{Loaded, Outcome, UnreadableWhy, load_settings_file};
#[cfg(test)]
pub(crate) use store::SaveWhy;
pub(crate) use store::{
    Begun, Found, SettingChange, SettingsNotice, SettingsStore, SettingsUpdate, WriteJob, WriteRan,
};
pub(crate) use values::SettingValue;

/// Maximum number of paths kept in the recent-files list.
const MAX_RECENT: usize = 10;

/// All persisted application preferences (RFC-036 §4 initial settings).
#[derive(Debug, Clone, PartialEq)]
pub struct AppSettings {
    /// Ordered list of recently opened file paths (most recent first).
    pub recent_files: Vec<String>,

    /// The colors (RFC-080 §11.1.4): a palette, or the same as the computer's (the default).
    pub colors: omriss_ui::Colors,
    /// The font for writing (RFC-080 §5.1).
    pub writing_font: omriss_ui::WritingFont,
    /// The line spacing (RFC-080 §5.1).
    pub line_spacing: omriss_ui::LineSpacing,
    /// The size of the text, as a percent of the system's (RFC-080 §11.1.2): one of the sizes offered.
    pub text_size: omriss_ui::TextSize,

    /// Whether long lines wrap in the body editor.
    pub line_wrap: bool,

    /// Whether the Document Map is shown (RFC-087). Shown unless the writer hid it,
    /// so a settings file written before this field loads with the map shown.
    pub document_map_visible: bool,

    /// The language the user chose, as a BCP 47 tag (RFC-083 §10.7). **Absent means "follow
    /// the computer"**, detected at start, so nothing changes for anyone who never chose.
    pub language: Option<String>,

    /// Whether the recent-files list is kept (RFC-083 §15 item 2, the owner's Privacy note). On unless
    /// the user turned it off; while it is off nothing is recorded and the list in the file is empty
    /// (RFC-083 §16 item 1: every write that leaves it off leaves no list).
    pub remember_recent: bool,

    /// The disclosures of the Settings dialog the user left open, by name (§4.3: left open, it stays
    /// open). Names this build does not know are kept: they are a newer omriss's.
    pub open_disclosures: Vec<String>,

    /// The window's size when it was last closed or resized, in logical pixels, **when it was not
    /// maximised** (RFC-083 §15 item 7): the size it comes back to. Not shown as a setting. The window's
    /// position is not kept (§3): it breaks when a monitor is disconnected.
    pub window_size: Option<WindowSize>,

    /// Whether the window was maximised when it was last closed.
    pub window_maximized: bool,
}

/// A window size in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

impl WindowSize {
    /// The smallest window omriss is laid out for (the layout check's narrow window): a size read from a
    /// file is never smaller, whatever it says.
    pub const SMALLEST: WindowSize = WindowSize {
        width: 640,
        height: 480,
    };
    /// The largest a file may say: beyond any screen, so a value no one wrote by hand is not used.
    pub const LARGEST: u32 = 16_384;

    /// This size, held to `SMALLEST` below and to `most` (the monitor's size) above. The smallest wins
    /// where a monitor is smaller than the smallest window.
    pub fn limited_to(self, most: Option<WindowSize>) -> WindowSize {
        let width = most.map_or(self.width, |m| self.width.min(m.width));
        let height = most.map_or(self.height, |m| self.height.min(m.height));
        WindowSize {
            width: width.max(Self::SMALLEST.width),
            height: height.max(Self::SMALLEST.height),
        }
    }
}

fn default_true() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            recent_files: Vec::new(),
            colors: omriss_ui::Colors::Computer,
            writing_font: omriss_ui::WritingFont::Mono,
            line_spacing: omriss_ui::LineSpacing::Normal,
            text_size: omriss_ui::TextSize::NORMAL,
            line_wrap: default_true(),
            document_map_visible: default_true(),
            language: None,
            remember_recent: default_true(),
            open_disclosures: Vec::new(),
            window_size: None,
            window_maximized: false,
        }
    }
}

impl AppSettings {
    /// Returns the platform-specific path for the settings file, or `None`
    /// when the config directory cannot be determined.
    pub fn settings_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("omriss").join("settings.toml"))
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

    /// Returns only the recent paths that still exist on disk, **and every path the document portal made**
    /// (`/run/user/<uid>/doc/…`, RFC-074 §8.1): the portal does not keep every file it forwarded to the next
    /// start, so such a path may not be there while the file is, and the entry is not dropped; choosing it
    /// says it cannot be reached and what to do (`OpenFailure::NotReachable`). **Nothing while remembering is
    /// off** (RFC-083 §15 item 2): a list a file still holds is not shown, whoever wrote it.
    pub fn valid_recent_files(&self) -> Vec<String> {
        if !self.remember_recent {
            return Vec::new();
        }
        self.recent_files
            .iter()
            .filter(|p| omriss_ui::is_portal_path(p) || std::path::Path::new(p.as_str()).exists())
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests;
