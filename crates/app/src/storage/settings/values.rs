//! The settings' values, one at a time (RFC-083 §10.2, §10.3).
//!
//! A file that is TOML is read **value by value**: a value of the wrong type, or out of range, takes
//! its default and is named; every other value is used. A key this version does not know is kept
//! and written back as it was.

use super::AppSettings;
use omriss_ui::i18n::Locale;

/// A setting that was reset because its value was wrong. What the notice names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingValue {
    RecentFiles,
    FontSize,
    LineWrap,
    DocumentMap,
    Language,
}

impl SettingValue {
    /// The key in the file.
    pub(crate) fn key(self) -> &'static str {
        match self {
            SettingValue::RecentFiles => "recent_files",
            SettingValue::FontSize => "font_size",
            SettingValue::LineWrap => "line_wrap",
            SettingValue::DocumentMap => "document_map_visible",
            SettingValue::Language => "language",
        }
    }

    /// The catalog key of the words that name it.
    pub(crate) fn name_key(self) -> &'static str {
        match self {
            SettingValue::RecentFiles => "settings.name.recent_files",
            SettingValue::FontSize => "settings.name.font_size",
            SettingValue::LineWrap => "settings.name.line_wrap",
            SettingValue::DocumentMap => "settings.name.document_map",
            SettingValue::Language => "settings.name.language",
        }
    }

    /// Every setting, for the tests that check each one has words.
    #[cfg(test)]
    pub(crate) const ALL: [SettingValue; 5] = [
        SettingValue::RecentFiles,
        SettingValue::FontSize,
        SettingValue::LineWrap,
        SettingValue::DocumentMap,
        SettingValue::Language,
    ];
}

impl AppSettings {
    /// Reads settings from a parsed table, one value at a time. Returns them and the values that
    /// were wrong, each reset to its default. A value that is absent is not wrong: an older file
    /// has no `language`.
    pub(crate) fn from_table(mut table: toml::Table) -> (Self, Vec<SettingValue>) {
        let mut reset = Vec::new();
        let mut settings = AppSettings::default();

        match table.remove(SettingValue::RecentFiles.key()) {
            None => {}
            Some(toml::Value::Array(items)) => {
                // A list is one value, but one wrong entry should not cost the others: the
                // entries that are text are kept, and the list is named as repaired.
                let mut wrong = false;
                for item in items {
                    match item {
                        toml::Value::String(path) => settings.recent_files.push(path),
                        _ => wrong = true,
                    }
                }
                settings.recent_files.truncate(super::MAX_RECENT);
                if wrong {
                    reset.push(SettingValue::RecentFiles);
                }
            }
            Some(_) => reset.push(SettingValue::RecentFiles),
        }

        match table.remove(SettingValue::FontSize.key()) {
            None => {}
            Some(toml::Value::Integer(n)) => match u8::try_from(n) {
                Ok(size) => settings.font_size = size,
                Err(_) => reset.push(SettingValue::FontSize),
            },
            Some(_) => reset.push(SettingValue::FontSize),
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
            // An unknown tag is a wrong value (§10.7): it is not kept, and the language is
            // detected as if none had been chosen.
            Some(toml::Value::String(tag)) if Locale::from_tag(&tag).is_some() => {
                settings.language = Some(tag)
            }
            Some(_) => reset.push(SettingValue::Language),
        }

        // What is left is not ours: kept as it was.
        settings.unknown = table;
        (settings, reset)
    }

    /// The file's contents as a table: the settings this version knows, and every key it does not,
    /// as they were read.
    pub(crate) fn to_table(&self) -> toml::Table {
        let mut table = self.unknown.clone();
        table.insert(
            SettingValue::RecentFiles.key().into(),
            toml::Value::Array(
                self.recent_files
                    .iter()
                    .map(|p| toml::Value::String(p.clone()))
                    .collect(),
            ),
        );
        table.insert(
            SettingValue::FontSize.key().into(),
            toml::Value::Integer(i64::from(self.font_size)),
        );
        table.insert(
            SettingValue::LineWrap.key().into(),
            toml::Value::Boolean(self.line_wrap),
        );
        table.insert(
            SettingValue::DocumentMap.key().into(),
            toml::Value::Boolean(self.document_map_visible),
        );
        if let Some(tag) = &self.language {
            table.insert(
                SettingValue::Language.key().into(),
                toml::Value::String(tag.clone()),
            );
        }
        table
    }

    /// The text of the settings file.
    pub(crate) fn to_toml(&self) -> std::io::Result<String> {
        toml::to_string_pretty(&self.to_table()).map_err(std::io::Error::other)
    }

    /// The keys this version does not know (for tests).
    #[cfg(test)]
    pub(crate) fn unknown_keys(&self) -> &toml::Table {
        &self.unknown
    }
}
