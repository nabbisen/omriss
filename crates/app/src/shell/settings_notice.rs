//! What the user is told about their settings (RFC-083 §10.6), in words.
//!
//! The notice is held as data ([`SettingsNotice`]) and put into words here, in the language that is
//! current when it is shown, so that choosing another language changes it.

use omriss_ui::i18n::{Locale, t, t_args};

use crate::storage::settings::{SettingsNotice, UnreadableWhy};

/// The notices the start-up load produced, handed to the shell as launch context.
#[derive(Debug, Clone, Default)]
pub(crate) struct StartupNotices(pub Vec<SettingsNotice>);

/// The notice as a sentence for `locale`. Plain and never blaming: what happened, what omriss did, and
/// where the old file is.
pub(crate) fn settings_notice_text(locale: Locale, notice: &SettingsNotice) -> String {
    match notice {
        SettingsNotice::Repaired { reset } => {
            let separator = if locale == Locale::Ja { "、" } else { ", " };
            let names = reset
                .iter()
                .map(|value| t(locale, value.name_key()))
                .collect::<Vec<_>>()
                .join(separator);
            t_args(locale, "settings.notice.repaired", &[("names", &names)])
        }
        // Set aside: the old file is where the notice says (at start the session is also running on the
        // starting settings; at a write, what it changed is written to a new file).
        SettingsNotice::Unreadable {
            kept_as: Some(backup),
            at_start,
            ..
        } => t_args(
            locale,
            if *at_start {
                "settings.notice.unreadable_kept"
            } else {
                "settings.notice.unreadable_set_aside"
            },
            &[("backup", &backup.to_string_lossy())],
        ),
        // Left where it was because it could not be read: nothing was tried on it, and what the user
        // changes waits for the file to be readable (§12.2).
        SettingsNotice::Unreadable {
            why: UnreadableWhy::CannotRead(_),
            file,
            kept_as: None,
            at_start,
        } => t_args(
            locale,
            if *at_start {
                "settings.notice.unreadable_left"
            } else {
                "settings.notice.unreadable_left_later"
            },
            &[("file", &file.to_string_lossy())],
        ),
        // Left where it was because it could not be set aside: the one case that says so.
        SettingsNotice::Unreadable {
            why: UnreadableWhy::NotToml,
            file,
            kept_as: None,
            at_start,
        } => t_args(
            locale,
            if *at_start {
                "settings.notice.unreadable_not_moved"
            } else {
                "settings.notice.unreadable_not_moved_later"
            },
            &[("file", &file.to_string_lossy())],
        ),
        SettingsNotice::CannotSave { why } => t_args(
            locale,
            "settings.notice.cannot_save",
            &[("why", t(locale, why.key()))],
        ),
        SettingsNotice::ReadAgain => t(locale, "settings.notice.read_again").to_string(),
    }
}
