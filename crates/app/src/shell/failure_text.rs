//! Failures in words (RFC-073 §8): the file layer says what went wrong as data
//! ([`OpenFailure`], an `io::ErrorKind`); this is where a locale is in scope and
//! the catalog is read.
//!
//! Each message says what happened and what to do, and never blames the user
//! (RFC-080 §5.4 rule 8). None carries operating-system text: the screen and the
//! dialog's accessible description (`aria-describedby`) say only what is here
//! (RFC-060 §5, F-5).

use std::io::ErrorKind;

use omriss_ui::i18n::{Arg, Locale, Piece, t, t_args, t_pieces};

use crate::file::failure::{IoReason, OpenFailure};
use crate::file::file_dialog::DialogKind;

/// The message under an open failure's title, as one string.
#[cfg(test)]
pub(crate) fn open_failure_message(locale: Locale, failure: &OpenFailure) -> String {
    omriss_ui::i18n::pieces_text(&open_failure_pieces(locale, failure))
}

/// The message under an open failure's title, **with the file's path as a piece of its own** (RFC-079 §9 item 2):
/// the sentence is the interface's, and the path is the user's text, so it is its own element with `lang=""`
/// inside the sentence, and the sentence stays the one description the dialog points at.
pub(crate) fn open_failure_pieces(locale: Locale, failure: &OpenFailure) -> Vec<Piece> {
    let words = |key: &str| vec![Piece::Words(t(locale, key).to_string())];
    match failure {
        OpenFailure::NotFound { path } => t_pieces(
            locale,
            "error.open.not_found",
            &[("path", Arg::Theirs(path))],
        ),
        OpenFailure::NotReachable => words("error.open.not_reachable"),
        OpenFailure::NotUtf8 => words("error.open.not_utf8"),
        OpenFailure::Io { kind } => words(open_io_key(*kind)),
        OpenFailure::Internal => words("error.open.internal"),
        OpenFailure::CommandLineOption => words("error.open.command_line_option"),
        OpenFailure::TooLarge { limit } => vec![Piece::Words(t_args(
            locale,
            "error.open.too_large",
            &[("limit", &format!("{} MB", limit / 1_000_000))],
        ))],
    }
}

/// The catalog key for a read failure of this kind. Exhaustive over [`IoReason`]
/// with no wildcard: a new reason is a compile error here.
pub(crate) fn open_io_key(kind: ErrorKind) -> &'static str {
    match IoReason::from_kind(kind) {
        IoReason::PermissionDenied => "error.open.io.permission_denied",
        IoReason::IsADirectory => "error.open.io.is_a_directory",
        // `NotFound` never arrives here (`OpenFailure::from_io` makes it
        // `NotFound { path }`); the others cannot come from a read. All are the
        // general message, named so the map reads as complete.
        IoReason::NotFound
        | IoReason::StorageFull
        | IoReason::ReadOnlyFilesystem
        | IoReason::Other => "error.open.io.general",
    }
}

/// The status message (a catalog key) for a save that failed with `kind`. It
/// says why where it can, and that the writing is safe. Exhaustive, no wildcard.
pub(crate) fn save_failure_key(kind: ErrorKind) -> &'static str {
    match IoReason::from_kind(kind) {
        IoReason::PermissionDenied => "error.save.permission_denied",
        IoReason::StorageFull => "error.save.storage_full",
        IoReason::ReadOnlyFilesystem => "error.save.read_only",
        IoReason::NotFound => "error.save.folder_missing",
        // A directory where the file should be, and every other kind.
        IoReason::IsADirectory | IoReason::Other => "error.save_failed",
    }
}

/// The status message (a catalog key) for a dialog that never opened (RFC-089 §9.8). It says that
/// nothing was opened, or that nothing was saved and the text is still here; **on Linux** it adds what
/// the dialog needs there, which is no part of any other system's message.
pub(crate) fn dialog_did_not_open_key(kind: DialogKind) -> &'static str {
    dialog_did_not_open_key_on(kind, cfg!(target_os = "linux"))
}

/// [`dialog_did_not_open_key`] for either kind of system, so both can be tested on one.
pub(crate) fn dialog_did_not_open_key_on(kind: DialogKind, linux: bool) -> &'static str {
    match (kind, linux) {
        (DialogKind::Open, false) => "error.dialog.did_not_open.open",
        (DialogKind::Open, true) => "error.dialog.did_not_open.open_linux",
        (DialogKind::Save, false) => "error.dialog.did_not_open.save",
        (DialogKind::Save, true) => "error.dialog.did_not_open.save_linux",
    }
}

#[cfg(test)]
mod dialog_tests;
#[cfg(test)]
mod tests;
