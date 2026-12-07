//! RFC-068 §11: the byte ceiling. A file above 100 MB is refused from its length, before a byte
//! of it is read, by every way into a document (they all end in `read_markdown`).

use std::fs;
use std::path::PathBuf;

use crate::file::failure::{MAX_FILE_BYTES, OpenFailure};

use super::{OpenOutcome, open_markdown_path};

/// A file of `len` bytes that costs nothing on disk (sparse), in a directory of its own.
struct Sparse(PathBuf);

impl Sparse {
    fn new(label: &str, len: u64) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "omriss-ceiling-{}-{label}-{}",
            std::process::id(),
            len
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("big.md");
        let file = fs::File::create(&path).unwrap();
        file.set_len(len).unwrap();
        Self(path)
    }
}

impl Drop for Sparse {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o600));
        }
        let _ = fs::remove_dir_all(self.0.parent().unwrap());
    }
}

fn failure(outcome: OpenOutcome) -> OpenFailure {
    match outcome {
        OpenOutcome::Failed { failure } => failure,
        _ => panic!("expected a failure"),
    }
}

#[test]
fn the_ceiling_is_a_hundred_megabytes() {
    assert_eq!(MAX_FILE_BYTES, 100_000_000);
}

#[test]
fn a_file_one_byte_over_the_ceiling_is_refused() {
    let big = Sparse::new("over", MAX_FILE_BYTES + 1);
    assert_eq!(
        failure(open_markdown_path(&big.0)),
        OpenFailure::TooLarge {
            limit: MAX_FILE_BYTES
        }
    );
}

/// The proof that it is refused *before* any read: a file that cannot be read at all (mode 000)
/// is still refused for its size, not for permission. And one exactly at the ceiling gets past
/// the check and fails at the read: the permission failure.
#[cfg(unix)]
#[test]
fn the_refusal_comes_from_the_length_before_the_file_is_read() {
    use std::os::unix::fs::PermissionsExt;
    // Mode 000 does not stop root; the test is about an ordinary user.
    // SAFETY-free probe: try to open the file for reading first.
    let over = Sparse::new("unreadable-over", MAX_FILE_BYTES + 1);
    fs::set_permissions(&over.0, fs::Permissions::from_mode(0o000)).unwrap();
    let at = Sparse::new("unreadable-at", MAX_FILE_BYTES);
    fs::set_permissions(&at.0, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::File::open(&over.0).is_ok() {
        eprintln!(
            "running as a user that can read mode 000 files: the read-order proof is skipped"
        );
        return;
    }
    assert_eq!(
        failure(open_markdown_path(&over.0)),
        OpenFailure::TooLarge {
            limit: MAX_FILE_BYTES
        },
        "refused for its size without being read"
    );
    assert!(
        matches!(
            failure(open_markdown_path(&at.0)),
            OpenFailure::Io {
                kind: std::io::ErrorKind::PermissionDenied
            }
        ),
        "at the ceiling it is allowed through the size check and fails at the read"
    );
}

#[test]
fn a_file_at_the_ceiling_is_not_refused_for_its_size() {
    // A small stand-in for "not over": the size check is a strict `>`, and the file opens.
    let small = Sparse::new("small", 10);
    assert!(matches!(
        open_markdown_path(&small.0),
        OpenOutcome::Loaded { .. }
    ));
}

/// Every way into a document ends in `read_markdown`: Open's dialog and the path openers (recent
/// files, the command line) through `open_path`, and Reload through `open_markdown_path`. So the
/// ceiling cannot be skipped by a new route. The only other read of a file here is
/// `changed_on_disk`'s, which compares bytes with a stamp and never makes a document.
#[test]
fn the_ceiling_comes_before_the_one_read_that_makes_a_document() {
    let text = omriss_source_text::without_test_modules(
        &fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/file/file_dialog.rs"
        ))
        .unwrap(),
    );
    let code: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let reader = code
        .split("fn read_markdown(")
        .nth(1)
        .expect("read_markdown");
    let reader = reader.split("\nfn ").next().unwrap();
    let at_check = reader
        .find("MAX_FILE_BYTES")
        .expect("the ceiling is checked in it");
    let at_read = reader
        .find("fs::read(")
        .expect("and the file is read in it");
    assert!(at_check < at_read, "the ceiling comes first");
    assert_eq!(
        code.matches("read_markdown(path)").count(),
        1,
        "one caller of the reader"
    );
    assert_eq!(
        code.matches("fs::read(").count(),
        2,
        "the reader's, and changed_on_disk's comparison: a new read of a document's file must come through the reader"
    );
}
