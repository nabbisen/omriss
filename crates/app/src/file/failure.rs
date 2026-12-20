//! Why a file could not be opened or saved, as data (RFC-073 §4.3, §8).
//!
//! This layer has no `Locale` and must not acquire one (RFC-073 §3.2): it says
//! *what* went wrong, as a typed reason; `shell/failure_text.rs`, where a locale is
//! in scope, says it in words. No operating-system message crosses this
//! boundary: an `io::Error`'s text is for a log, never for a person (RFC-060 §5).

use std::io;
use std::path::Path;

use omriss_ui::is_portal_path;

fn is_portal_path_buf(path: &Path) -> bool {
    path.to_str().is_some_and(is_portal_path)
}

/// A failure to open a file (or to start with the command line given). Only the
/// failures that can happen have a variant, found by construction: every `Err`
/// that reaches `OpenOutcome::Failed` or `Modal::OpenError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenFailure {
    /// No file at `path` (a recent-files entry that moved, a mistyped argument).
    NotFound { path: String },
    /// A file at a path the document portal made (`/run/user/<uid>/doc/…`, Flatpak) cannot be reached now:
    /// the portal does not keep every file it forwarded to the next start (RFC-074 §8.1, §16). The file may
    /// still exist, so this is not "no file", and the machine-made path is no use to the reader, so it is not
    /// in the words.
    NotReachable,
    /// The bytes are not UTF-8 text.
    NotUtf8,
    /// The operating system refused the read, for a reason other than the file
    /// not being there. The kind decides the words; the OS's own text is dropped.
    Io { kind: io::ErrorKind },
    /// The text was read, but turning it into a document failed: an internal
    /// invariant of the outline (a bug in omriss, never in the user's file). The
    /// user is told nothing was changed, and that this is worth reporting.
    Internal,
    /// The command line gave an option; omriss takes a file path and no options.
    CommandLineOption,
    /// The file is larger than `limit` bytes ([`MAX_FILE_BYTES`]). Found from the file's length,
    /// before a byte of it is read, so a file above the ceiling costs nothing (RFC-068 §11).
    TooLarge { limit: u64 },
}

/// The largest file omriss opens, in bytes: 100 MB, for every file, whatever its format
/// (RFC-068 §11). Checked before reading (`file_dialog::read_markdown`, which every way into a
/// document goes through: Open, recent files, the command line and Reload).
///
/// Why this number: Markdown costs about 5× its size in memory, so at 100 MB it opens in under a
/// second and uses about 0.5 GB; it is the cheapest format's measured, comfortable end. There is
/// no data above it and nobody has asked for more. JSON costs about 40× its size, so what guards
/// *it* is a count of nodes, not this (`omriss_core::MAX_STRUCTURE_NODES`). A constant, not a
/// setting: a limit a user can raise is a limit that does not protect.
pub const MAX_FILE_BYTES: u64 = 100_000_000;

impl OpenFailure {
    /// The failure for `error`, met while reading `path`. A missing file is
    /// [`OpenFailure::NotFound`] however it was discovered, so the same words
    /// serve a recent-files entry and a file deleted between two clicks.
    pub fn from_io(path: &Path, error: &io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::not_there(path),
            // A portal path whose file the portal no longer gives is told as such (RFC-074 §16), not as a
            // matter of the user's permissions.
            io::ErrorKind::PermissionDenied if is_portal_path_buf(path) => Self::NotReachable,
            kind => OpenFailure::Io { kind },
        }
    }

    /// The failure for a path where there is no file: [`OpenFailure::NotReachable`] for a portal's path,
    /// [`OpenFailure::NotFound`] (with the path in its words) for any other.
    pub fn not_there(path: &Path) -> Self {
        if is_portal_path_buf(path) {
            OpenFailure::NotReachable
        } else {
            OpenFailure::NotFound {
                path: path.display().to_string(),
            }
        }
    }
}

/// The reasons an I/O failure is told apart for a person: the kinds a desktop
/// user actually meets, and one for everything else.
///
/// **The one wildcard.** `io::ErrorKind` is `#[non_exhaustive]` (the standard
/// library adds kinds), so [`IoReason::from_kind`] must have a general arm. It is
/// the only one in the failure maps: every map from a reason to words matches
/// `IoReason` exhaustively, so a new reason is a compile error there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoReason {
    PermissionDenied,
    NotFound,
    IsADirectory,
    StorageFull,
    ReadOnlyFilesystem,
    /// Any other kind.
    Other,
}

impl IoReason {
    pub fn from_kind(kind: io::ErrorKind) -> Self {
        match kind {
            io::ErrorKind::PermissionDenied => IoReason::PermissionDenied,
            io::ErrorKind::NotFound => IoReason::NotFound,
            io::ErrorKind::IsADirectory => IoReason::IsADirectory,
            io::ErrorKind::StorageFull => IoReason::StorageFull,
            io::ErrorKind::ReadOnlyFilesystem => IoReason::ReadOnlyFilesystem,
            // `ErrorKind` is `#[non_exhaustive]`: the one wildcard (see above).
            _ => IoReason::Other,
        }
    }
}
