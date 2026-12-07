//! Shared by the source-scanning guard tests (`commit_path_tests`,
//! `focus_path_tests`): walk the UI layer's sources and report where a
//! forbidden call appears outside the one module that may make it.
//!
//! Scope: `crates/components/src` and `crates/app/src`. Test code is exempt: files named
//! `tests.rs` / `*_tests.rs`, anything under a directory named `tests`, and test modules inside a
//! file (`#[cfg(test)] mod x;` and `#[cfg(test)] mod x { … }`, removed by `omriss-source-text`,
//! the workspace's one reader of source text). Code written after a test module is read.
//! Comment lines are ignored.

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Test code, by file name or location.
pub(crate) fn is_test_file(path: &Path) -> bool {
    let name = path.file_name().unwrap().to_string_lossy();
    name == "tests.rs"
        || name.ends_with("_tests.rs")
        || path.components().any(|c| c.as_os_str() == "tests")
}

/// Non-comment, non-test code of `text`, as `(line number, line)`.
///
/// Test **modules** are removed by the workspace's one helper (`omriss-source-text`,
/// RFC-064 §9f.6), so code written after a test module is still read. Line numbers are kept.
pub(crate) fn production_code(text: &str) -> Vec<(usize, String)> {
    omriss_source_text::production_lines(text)
}

/// The source text of a file as a source test reads it: LF line endings, no test modules.
pub(crate) fn source_of(text: &str) -> String {
    omriss_source_text::without_test_modules(text)
}

/// [`source_of`] the file at `path`.
pub(crate) fn read_source(path: impl AsRef<Path>) -> String {
    let path = path.as_ref();
    source_of(
        &fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display())),
    )
}

pub(crate) fn ui_layer_roots() -> Vec<PathBuf> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    vec![manifest.join("src"), manifest.join("../app/src")]
}

/// Every non-test source file of the UI layer, for a guard that reads more than one
/// line at a time.
pub(crate) fn ui_layer_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for root in ui_layer_roots() {
        rust_files(&root, &mut files);
    }
    files.retain(|p| !is_test_file(p));
    files
}

/// `path` as a scan reports it: the crate's directory name, then the path inside it, always with
/// `/`, and never a drive letter or a colon. A report line is `file:line: code`, and the guards
/// that read it split at the first `:` and at the last `/`: on Windows `path.display()` is
/// `C:\…\x.rs`, which breaks both. `root` is one of [`ui_layer_roots`] (`…/<crate>/src`).
pub(crate) fn display_path(root: &Path, path: &Path) -> String {
    let krate = root
        .parent()
        .and_then(Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let inside = path.strip_prefix(root).unwrap_or(path);
    let parts: Vec<String> = inside
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    format!("{krate}/src/{}", parts.join("/"))
}

/// Scans the UI layer for lines containing any of `forbidden`, skipping test
/// code and every file `exempt` accepts. Returns the number of files scanned
/// (so a wrong path cannot make a scan vacuous) and `path:line: code` for each
/// offence.
pub(crate) fn scan(forbidden: &[&str], exempt: impl Fn(&Path) -> bool) -> (usize, Vec<String>) {
    let mut scanned = 0;
    let mut offenders = Vec::new();
    for root in ui_layer_roots() {
        let mut files = Vec::new();
        rust_files(&root, &mut files);
        for path in files.iter().filter(|p| !is_test_file(p) && !exempt(p)) {
            scanned += 1;
            let text = read_source(path);
            // `production_code` reads lines, so CRLF and LF checkouts scan the same.
            for (line, code) in production_code(&text) {
                if forbidden.iter().any(|f| code.contains(f)) {
                    offenders.push(format!(
                        "{}:{line}: {}",
                        display_path(&root, path),
                        code.trim()
                    ));
                }
            }
        }
    }
    (scanned, offenders)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_names_the_crate_and_the_path_inside_it_with_slashes() {
        let shown = display_path(
            Path::new("/w/crates/app/src"),
            Path::new("/w/crates/app/src/shell/app.rs"),
        );
        assert_eq!(shown, "app/src/shell/app.rs");
        // The `<root>/../app/src` form `ui_layer_roots` gives for the sibling crate.
        let sibling = display_path(
            Path::new("/w/crates/components/../app/src"),
            Path::new("/w/crates/components/../app/src/main.rs"),
        );
        assert_eq!(sibling, "app/src/main.rs");
    }

    /// Windows: `C:\work\omriss\crates\components\src\draft_sync\tests.rs` becomes a name with no
    /// drive letter and no backslash, which is what the guards that split a report line need.
    #[cfg(windows)]
    #[test]
    fn a_windows_path_is_reported_without_a_drive_letter_or_a_backslash() {
        let shown = display_path(
            Path::new(r"C:\work\omriss\crates\components\src"),
            Path::new(r"C:\work\omriss\crates\components\src\draft_sync\tests.rs"),
        );
        assert_eq!(shown, "components/src/draft_sync/tests.rs");
    }

    /// Every report line of a real scan splits the way the guards split it: at the first `:`
    /// the file, at the last `/` its name.
    #[test]
    fn a_real_scan_reports_lines_the_guards_can_split() {
        let (_, offenders) = scan(&["fn "], |_| false);
        assert!(!offenders.is_empty());
        for line in offenders.iter().take(200) {
            let file = line.split(':').next().unwrap();
            assert!(file.ends_with(".rs"), "{line}");
            assert!(!file.contains('\\'), "{line}");
            assert!(file.rsplit('/').next().unwrap().ends_with(".rs"), "{line}");
        }
    }

    #[test]
    fn crlf_and_lf_checkouts_scan_alike() {
        let lf = "fn a() {}\n// a comment\nfn b() { forbidden(); }\n#[cfg(test)]\nmod t {\n    fn t() { forbidden(); }\n}\nfn c() {}\n";
        let crlf = lf.replace('\n', "\r\n");
        assert_eq!(production_code(lf), production_code(&crlf));
        // The comment and the test module are gone; the code after the module is not.
        assert_eq!(production_code(&crlf).len(), 3);
    }
}
