//! The paths the document portal makes (RFC-074 §8): `/run/user/<uid>/doc/<id>/<name>`.
//!
//! Inside a Flatpak sandbox a file the user chose, or handed over with "Open With", is not at its own path but
//! at one the portal made up. It is the same file; but the path is machine-made, says nothing to a person,
//! and may not be there at the next start (the portal exports a forwarded file non-persistently, RFC-074 §16).
//! Two things follow and are decided by this one function: such a recent entry is kept even when it cannot be
//! reached now (§8.1), and such a path is shown by its file name alone (§8.2).

/// Whether `path` is under `/run/user/<uid>/doc/`, with something below it.
pub fn is_portal_path(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("/run/user/") else {
        return false;
    };
    let mut parts = rest.split('/');
    let user = parts.next().unwrap_or("");
    !user.is_empty()
        && user.bytes().all(|b| b.is_ascii_digit())
        && parts.next() == Some("doc")
        && parts.next().is_some_and(|id| !id.is_empty())
}

/// The path as a reader is shown it (RFC-074 §8.2): a portal's path is machine-made and means nothing, so only
/// the file's name is shown; any other path is shown whole. The name is what follows the last separator.
pub fn shown_path(path: &str) -> &str {
    if is_portal_path(path) {
        path.rsplit('/').next().unwrap_or(path)
    } else {
        path
    }
}

#[cfg(test)]
mod tests {
    use super::{is_portal_path, shown_path};

    #[test]
    fn a_portals_path_is_shown_by_its_name_and_no_other_path_is_shortened() {
        assert_eq!(shown_path("/run/user/1000/doc/ab12cd/notes.md"), "notes.md");
        assert_eq!(shown_path("/run/user/1000/doc/ab12cd/a b.md"), "a b.md");
        for whole in [
            "/home/me/notes.md",
            "/run/user/1000/notes.md",
            "C:\\a\\b.md",
            "",
        ] {
            assert_eq!(shown_path(whole), whole);
        }
    }

    #[test]
    fn the_portals_paths_are_known_and_nothing_else_is() {
        for yes in [
            "/run/user/1000/doc/ab12cd/notes.md",
            "/run/user/0/doc/ff/a.md",
            "/run/user/1000/doc/by-app/io.github.nabbisen.omriss/ab12cd/notes.md",
        ] {
            assert!(is_portal_path(yes), "{yes}");
        }
        for no in [
            "",
            "/",
            "/run/user/1000/doc",
            "/run/user/1000/doc/",
            "/run/user//doc/ab/notes.md",
            "/run/user/me/doc/ab/notes.md",
            "/run/user/1000/other/ab/notes.md",
            "/run/user/1000/docs/ab/notes.md",
            "/home/me/run/user/1000/doc/ab/notes.md",
            "run/user/1000/doc/ab/notes.md",
            "/run/user/1000",
            "C:\\run\\user\\1000\\doc\\ab\\notes.md",
        ] {
            assert!(!is_portal_path(no), "{no}");
        }
    }
}
