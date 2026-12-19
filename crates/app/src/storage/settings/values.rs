//! The settings' values, one at a time (RFC-083 §10.2, §11.2).
//!
//! A file that is TOML is read **value by value**: a value of the wrong type, or out of range, is not
//! used (this session takes the starting value) and is named; every other value is used. **Nothing is
//! removed from the file by reading**: a value this build cannot read, and a key it does not know, stay
//! as written (the store edits the file in place, `store.rs`), until this build writes that setting
//! itself.

use super::AppSettings;
use omriss_ui::i18n::Locale;

/// A setting that was reset because its value was wrong. What the notice names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingValue {
    RecentFiles,
    /// A recent list with some entries that are not text: the others are used (§11.2). Named as
    /// "some entries of the recent files list". Written as `recent_files`, like the whole list.
    SomeRecentFiles,
    TextSize,
    Colors,
    WritingFont,
    LineSpacing,
    LineWrap,
    DocumentMap,
    Language,
    RememberRecent,
    Disclosures,
    WindowSize,
    WindowMaximized,
}

impl SettingValue {
    /// The key in the file.
    pub(crate) fn key(self) -> &'static str {
        match self {
            SettingValue::RecentFiles | SettingValue::SomeRecentFiles => "recent_files",
            SettingValue::TextSize => "text_size",
            SettingValue::Colors => "colors",
            SettingValue::WritingFont => "writing_font",
            SettingValue::LineSpacing => "line_spacing",
            SettingValue::LineWrap => "line_wrap",
            SettingValue::DocumentMap => "document_map_visible",
            SettingValue::Language => "language",
            SettingValue::RememberRecent => "remember_recent",
            SettingValue::Disclosures => "open_disclosures",
            SettingValue::WindowSize => "window_size",
            SettingValue::WindowMaximized => "window_maximized",
        }
    }

    /// The catalog key of the words that name it.
    pub(crate) fn name_key(self) -> &'static str {
        match self {
            SettingValue::RecentFiles => "settings.name.recent_files",
            SettingValue::SomeRecentFiles => "settings.name.some_recent_files",
            SettingValue::TextSize => "settings.name.text_size",
            SettingValue::Colors => "settings.name.colors",
            SettingValue::WritingFont => "settings.name.writing_font",
            SettingValue::LineSpacing => "settings.name.line_spacing",
            SettingValue::LineWrap => "settings.name.line_wrap",
            SettingValue::DocumentMap => "settings.name.document_map",
            SettingValue::Language => "settings.name.language",
            SettingValue::RememberRecent => "settings.name.remember_recent",
            SettingValue::Disclosures => "settings.name.disclosures",
            SettingValue::WindowSize => "settings.name.window_size",
            SettingValue::WindowMaximized => "settings.name.window_maximized",
        }
    }

    /// Every setting, for the tests that check each one has words.
    #[cfg(test)]
    pub(crate) const ALL: [SettingValue; 13] = [
        SettingValue::RecentFiles,
        SettingValue::SomeRecentFiles,
        SettingValue::TextSize,
        SettingValue::Colors,
        SettingValue::WritingFont,
        SettingValue::LineSpacing,
        SettingValue::LineWrap,
        SettingValue::DocumentMap,
        SettingValue::Language,
        SettingValue::RememberRecent,
        SettingValue::Disclosures,
        SettingValue::WindowSize,
        SettingValue::WindowMaximized,
    ];
}

impl AppSettings {
    /// Reads settings from a parsed table, one value at a time. Returns them and the values that
    /// were wrong, each at its default for this session (the file keeps what it said). A value that
    /// is absent is not wrong: an older file has no `language`.
    pub(crate) fn from_table(mut table: toml::Table) -> (Self, Vec<SettingValue>) {
        let mut reset = Vec::new();
        let mut settings = AppSettings::default();

        match table.remove(SettingValue::RecentFiles.key()) {
            None => {}
            Some(toml::Value::Array(items)) => {
                // A list is one value, but one wrong entry should not cost the others: the
                // entries that are text are used, and the list is named as "some entries" (§11.2).
                // None that is text: the whole list is named.
                let mut wrong = false;
                for item in items {
                    match item {
                        toml::Value::String(path) => settings.recent_files.push(path),
                        _ => wrong = true,
                    }
                }
                settings.recent_files.truncate(super::MAX_RECENT);
                if wrong {
                    reset.push(if settings.recent_files.is_empty() {
                        SettingValue::RecentFiles
                    } else {
                        SettingValue::SomeRecentFiles
                    });
                }
            }
            Some(_) => reset.push(SettingValue::RecentFiles),
        }

        // Only a size that is offered is a size (RFC-080 §11.1.1): 175 is as wrong as "big", and is named.
        match table.remove(SettingValue::TextSize.key()) {
            None => {}
            Some(toml::Value::Integer(n)) => match omriss_ui::TextSize::from_percent(n) {
                Some(size) => settings.text_size = size,
                None => reset.push(SettingValue::TextSize),
            },
            Some(_) => reset.push(SettingValue::TextSize),
        }

        // A palette this build does not have (a newer build's) is a wrong value, named, and kept as written.
        match table.remove(SettingValue::Colors.key()) {
            None => {}
            Some(toml::Value::String(name)) => match omriss_ui::Colors::from_attr(&name) {
                Some(colors) => settings.colors = colors,
                None => reset.push(SettingValue::Colors),
            },
            Some(_) => reset.push(SettingValue::Colors),
        }

        match table.remove(SettingValue::WritingFont.key()) {
            None => {}
            Some(toml::Value::String(name)) => match omriss_ui::WritingFont::from_attr(&name) {
                Some(font) => settings.writing_font = font,
                None => reset.push(SettingValue::WritingFont),
            },
            Some(_) => reset.push(SettingValue::WritingFont),
        }
        match table.remove(SettingValue::LineSpacing.key()) {
            None => {}
            Some(toml::Value::String(name)) => match omriss_ui::LineSpacing::from_attr(&name) {
                Some(spacing) => settings.line_spacing = spacing,
                None => reset.push(SettingValue::LineSpacing),
            },
            Some(_) => reset.push(SettingValue::LineSpacing),
        }

        match table.remove(SettingValue::LineWrap.key()) {
            None => {}
            Some(toml::Value::Boolean(b)) => settings.line_wrap = b,
            Some(_) => reset.push(SettingValue::LineWrap),
        }

        match table.remove(SettingValue::DocumentMap.key()) {
            None => {}
            Some(toml::Value::Boolean(b)) => settings.document_map_visible = b,
            Some(_) => reset.push(SettingValue::DocumentMap),
        }

        match table.remove(SettingValue::Language.key()) {
            None => {}
            // An unknown tag is a wrong value (§10.7): this session does not use it and detects the
            // language as if none had been chosen. The file keeps it (§11.2): a newer omriss's.
            Some(toml::Value::String(tag)) if Locale::from_tag(&tag).is_some() => {
                settings.language = Some(tag)
            }
            Some(_) => reset.push(SettingValue::Language),
        }

        match table.remove(SettingValue::RememberRecent.key()) {
            None => {}
            Some(toml::Value::Boolean(b)) => settings.remember_recent = b,
            Some(_) => reset.push(SettingValue::RememberRecent),
        }

        match table.remove(SettingValue::Disclosures.key()) {
            None => {}
            // Names, as text. A name this build does not know is kept (it is a newer omriss's); a
            // value that is not a list of text is wrong, and the file keeps it (§11.2).
            Some(toml::Value::Array(items)) => {
                let names: Vec<String> = items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect();
                if names.len() == items.len() {
                    settings.open_disclosures = names;
                } else {
                    reset.push(SettingValue::Disclosures);
                }
            }
            Some(_) => reset.push(SettingValue::Disclosures),
        }

        match table.remove(SettingValue::WindowSize.key()) {
            None => {}
            // Two whole numbers, each a size a window can have. Anything else is wrong (§11.2): this
            // session opens at the default size, and the file keeps what it said.
            Some(toml::Value::Array(items)) => {
                let number = |v: &toml::Value| {
                    v.as_integer()
                        .and_then(|n| u32::try_from(n).ok())
                        .filter(|n| (1..=super::WindowSize::LARGEST).contains(n))
                };
                match items.as_slice() {
                    [w, h] => match (number(w), number(h)) {
                        (Some(width), Some(height)) => {
                            settings.window_size =
                                Some(super::WindowSize { width, height }.limited_to(None))
                        }
                        _ => reset.push(SettingValue::WindowSize),
                    },
                    _ => reset.push(SettingValue::WindowSize),
                }
            }
            Some(_) => reset.push(SettingValue::WindowSize),
        }

        match table.remove(SettingValue::WindowMaximized.key()) {
            None => {}
            Some(toml::Value::Boolean(b)) => settings.window_maximized = b,
            Some(_) => reset.push(SettingValue::WindowMaximized),
        }

        // What is left is not ours, and is not read into anything: the file keeps it.
        (settings, reset)
    }
}
