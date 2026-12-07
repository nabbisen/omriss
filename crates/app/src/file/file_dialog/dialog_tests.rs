//! RFC-089 §9.8: a "no file" that comes back faster than a person could answer means the dialog
//! never opened; slower, it is a cancel. One function times every dialog, and these tests read the
//! sources to keep it the only one.

use std::path::PathBuf;
use std::time::Duration;

use super::{DialogAnswer, NO_PERSON_ANSWERS_WITHIN, timed_dialog};

/// A clock that says `0` when the dialog is asked and `took` when it has answered.
fn answered_after(took: Duration, file: Option<&str>) -> DialogAnswer {
    let mut readings = vec![took, Duration::ZERO];
    timed_dialog(&mut || readings.pop().unwrap(), || file.map(PathBuf::from))
}

#[test]
fn a_no_file_at_5_ms_is_a_dialog_that_never_opened() {
    assert_eq!(
        answered_after(Duration::from_millis(5), None),
        DialogAnswer::DidNotOpen
    );
}

#[test]
fn a_no_file_at_2_s_is_a_cancel_and_says_nothing() {
    assert_eq!(
        answered_after(Duration::from_secs(2), None),
        DialogAnswer::Cancelled
    );
}

#[test]
fn the_limit_is_300_ms_and_a_dialog_exactly_at_it_was_answered_by_a_person() {
    assert_eq!(NO_PERSON_ANSWERS_WITHIN, Duration::from_millis(300));
    assert_eq!(
        answered_after(NO_PERSON_ANSWERS_WITHIN - Duration::from_millis(1), None),
        DialogAnswer::DidNotOpen
    );
    assert_eq!(
        answered_after(NO_PERSON_ANSWERS_WITHIN, None),
        DialogAnswer::Cancelled
    );
}

#[test]
fn a_file_is_a_file_however_fast_it_came() {
    // A stand-in `zenity` that prints a path at once, or a portal that remembers a choice.
    for took in [
        Duration::ZERO,
        Duration::from_millis(5),
        Duration::from_secs(9),
    ] {
        assert_eq!(
            answered_after(took, Some("/tmp/a.md")),
            DialogAnswer::File(PathBuf::from("/tmp/a.md")),
            "after {took:?}"
        );
    }
}

#[test]
fn the_dialog_is_asked_once_and_the_clock_read_twice() {
    let mut reads = 0;
    let mut asked = 0;
    let answer = timed_dialog(
        &mut || {
            reads += 1;
            Duration::from_millis(reads)
        },
        || {
            asked += 1;
            None
        },
    );
    assert_eq!((reads, asked), (2, 1));
    assert_eq!(answer, DialogAnswer::DidNotOpen);
}

// ── every dialog goes through the one function ─────────────────────────────────

/// The text of a source file before its first `#[cfg(test)]`, with Windows line endings read as
/// Unix ones.
fn source_before_tests(path: &std::path::Path) -> String {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
        .replace("\r\n", "\n");
    match text.find("#[cfg(test)]") {
        Some(at) => text[..at].to_string(),
        None => text,
    }
}

fn rust_files(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// No line comment's text counts as code.
fn code_only(source: &str) -> String {
    source
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn only_ask_dialog_asks_an_rfd_dialog_and_every_caller_goes_through_it() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let dialog_file = src.join("file").join("file_dialog.rs");
    let mut asked_in_the_function = 0;
    for file in &files {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        if name.ends_with("tests.rs") {
            continue;
        }
        let code = code_only(&source_before_tests(file));
        for call in [
            ".pick_file(",
            ".pick_files(",
            ".save_file(",
            ".pick_folder(",
            ".pick_folders(",
        ] {
            for (at, _) in code.match_indices(call) {
                // Only `ask_dialog`, in file_dialog.rs, may call one: the function that times it.
                let before = &code[..at];
                let inside_ask = *file == dialog_file
                    && before.rfind("fn ask_dialog(").is_some_and(|f| {
                        !before[f..].contains("\nfn ") && !before[f..].contains("\npub fn ")
                    });
                assert!(
                    inside_ask,
                    "{} calls `{call}` outside `ask_dialog`: a dialog asked there is not timed (RFC-089 §9.8)",
                    file.display()
                );
                asked_in_the_function += 1;
            }
        }
        // No other way to a dialog: any use of rfd's types outside file_dialog.rs would be one.
        if *file != dialog_file {
            assert!(
                !code.contains("rfd::"),
                "{} uses rfd directly; every dialog goes through file_dialog::ask_dialog",
                file.display()
            );
        }
    }
    assert_eq!(
        asked_in_the_function, 2,
        "`ask_dialog` asks exactly Open and Save"
    );
    // The dialogs the file layer builds are only handed to `ask_dialog`.
    let code = code_only(&source_before_tests(&dialog_file));
    let builds = code.matches("markdown_dialog(labels)").count();
    let handed = code.matches("ask_dialog(markdown_dialog(labels),").count();
    assert_eq!(
        builds, handed,
        "a dialog is built and not handed to `ask_dialog`"
    );
    assert_eq!(handed, 2, "Open and Save As each ask through `ask_dialog`");
}
