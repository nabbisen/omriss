//! RFC-079 §9 item 2, RFC-092 §12.1: a sentence that holds the user's own text is made by `t_pieces` and drawn by
//! `SentenceText`, so that the user's part is an element of its own with `lang=""`. `t_args` makes a plain string and has
//! no place for that: it is for the interface's own words and for numbers.
//!
//! Three rules, read from the sources (all of `crates/*/src`, test modules and test files left out):
//!
//! 1. **Every call of `t_args` is listed here, with the reason its arguments are not the user's text.** A new call fails
//!    this test until it is added, which is where the question is asked: can any argument be a title, a path, a file name or
//!    anything else the user wrote? If so it is `t_pieces` with `Arg::Theirs`, not a line in this list.
//! 2. **No call of `t_args` fills a placeholder that is the user's by its name** (`title`, `target`, `path`, `file`,
//!    `backup`, `names`, `why`): the catalog's placeholders for the user's text are those, and they are only filled by pieces.
//! 3. **No placeholder that is the user's by its name (`title`, `target`, `path`, `file`, `backup`) is given as `Arg::Words`**:
//!    in a piece call it must be `Arg::Theirs`. (`names` and `why` are not in this rule: they hold the interface's own words
//!    there, a setting's catalog name and the catalog's words for a failure.)

use std::path::{Path, PathBuf};

/// `(file under crates/, how many calls, why none of them holds the user's text)`.
const CALLS: &[(&str, usize, &str)] = &[
    (
        "app/src/shell/failure_text.rs",
        1,
        "`limit`: the size limit, a number the interface formats",
    ),
    (
        "app/src/shell/dispatch.rs",
        3,
        "the text size's name (a catalog word) twice with its percent, and the statistics' counts of words and sections: numbers and the interface's words",
    ),
    (
        "ui/src/editor/structure_change.rs",
        1,
        "`count`: how many headings appeared or disappeared; the headings themselves are not in the sentence",
    ),
    (
        "ui/src/interface/title.rs",
        1,
        "`number`: a list member's position, which core gives as its number alone (a position is not text of the user's)",
    ),
    (
        "components/src/overview_pane.rs",
        1,
        "`count`: how many children",
    ),
    (
        "components/src/unreadable.rs",
        2,
        "`format`: the name of a file format the application knows (JSON, TOML, YAML), chosen by the application from the detected format and never read from the file; and `limit`, a number",
    ),
    (
        "components/src/raw_source.rs",
        1,
        "`limit`: the editing limit, a number",
    ),
    (
        "components/src/settings_dialog.rs",
        7,
        "`language`: the detected language's own name, **the interface's word in another language** (a different question: it wants `lang` of its own, not `\"\"`; see the audit's note); the colors' palette name and the text size's name (catalog words) with its percent; counts of changes and of recent files",
    ),
    (
        "components/src/command_palette.rs",
        1,
        "`key`: the shortcut that opens Quick Actions, from the interface's key bindings",
    ),
    (
        "components/src/preview_pane.rs",
        2,
        "`count`: how many remote images wait",
    ),
    (
        "components/src/welcome.rs",
        1,
        "`key`: the shortcut that opens Quick Actions",
    ),
];

/// Placeholders that are the user's text (a title, a path, a file's or a setting's name, the system's words about a file).
const THEIRS: &[&str] = &["title", "target", "path", "file", "backup", "names", "why"];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("sources") {
        let path = entry.expect("an entry").path();
        let name = path
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        if path.is_dir() {
            if name != "tests" {
                sources(&path, out);
            }
        } else if name.ends_with(".rs") && !name.ends_with("tests.rs") && !name.starts_with("test_")
        {
            out.push(path);
        }
    }
}

/// `(line, the call as written)` for each `t_args(` call in the production code of `text` (not its definition, not a comment).
fn calls(text: &str) -> Vec<(usize, String)> {
    let code = omriss_source_text::without_test_modules(text);
    let lines: Vec<&str> = code.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let code_part = line.split("//").next().unwrap_or("");
        let mut from = 0;
        while let Some(at) = code_part[from..].find("t_args(") {
            let start = from + at;
            from = start + "t_args(".len();
            let before = &code_part[..start];
            if before.ends_with("fn ")
                || before.ends_with(|c: char| c.is_alphanumeric() || c == '_')
            {
                continue;
            }
            // To the matching parenthesis, over lines.
            let mut text = String::new();
            let mut depth = 0i32;
            'scan: for (j, l) in lines[i..].iter().enumerate() {
                let l = l.split("//").next().unwrap_or("");
                let begin = if j == 0 { start } else { 0 };
                for c in l[begin..].chars() {
                    text.push(c);
                    match c {
                        '(' => depth += 1,
                        ')' => {
                            depth -= 1;
                            if depth == 0 {
                                break 'scan;
                            }
                        }
                        _ => {}
                    }
                }
                text.push('\n');
            }
            out.push((i + 1, text));
        }
    }
    out
}

fn production_files() -> Vec<(String, PathBuf)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for krate in ["app", "components", "ui", "core"] {
        sources(&root.join(krate).join("src"), &mut files);
    }
    assert!(
        files.len() > 100,
        "{} files: the walk found too little",
        files.len()
    );
    files
        .into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&root)
                .expect("under crates")
                .to_string_lossy()
                .replace('\\', "/");
            (rel, p)
        })
        .collect()
}

#[test]
fn every_call_of_t_args_is_listed_with_the_reason_its_arguments_are_not_the_users_text() {
    let mut found: Vec<(String, usize)> = Vec::new();
    for (rel, path) in production_files() {
        // The catalog's own function is defined and documented in `i18n.rs`; its uses in the tree are what is counted.
        let n = calls(&std::fs::read_to_string(&path).expect("a source")).len();
        if n > 0 {
            found.push((rel, n));
        }
    }
    for (file, n) in &found {
        let listed = CALLS.iter().find(|(f, _, _)| f == file);
        match listed {
            None => panic!(
                "{file} calls t_args {n} time(s) and is not in CALLS. If an argument can be the user's text (a title, a path, a file name), \
                 make the sentence with t_pieces and Arg::Theirs and draw it with SentenceText (RFC-079 §9 item 2); otherwise list the file with the reason."
            ),
            Some((_, listed, why)) => assert_eq!(
                n, listed,
                "{file}: {n} call(s) of t_args, listed {listed} ({why}): a call was added or removed; say why its arguments are not the user's text"
            ),
        }
    }
    for (file, _, _) in CALLS {
        assert!(
            found.iter().any(|(f, _)| f == file),
            "{file} is listed in CALLS and calls t_args no more: remove it"
        );
    }
}

#[test]
fn no_call_of_t_args_fills_a_placeholder_that_is_the_users() {
    let mut seen = 0;
    for (rel, path) in production_files() {
        for (line, call) in calls(&std::fs::read_to_string(&path).expect("a source")) {
            seen += 1;
            for name in THEIRS {
                assert!(
                    !call.contains(&format!("(\"{name}\"")),
                    "{rel}:{line}: t_args fills `{name}`, which is the user's text by its name; use t_pieces with Arg::Theirs:\n{call}"
                );
            }
        }
    }
    assert!(seen >= 20, "{seen} calls read: the scan found too little");
}

#[test]
fn no_placeholder_that_is_the_users_is_given_as_the_interfaces_words() {
    let mut files = 0;
    for (rel, path) in production_files() {
        let text = omriss_source_text::without_test_modules(
            &std::fs::read_to_string(&path).expect("a source"),
        );
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            // The placeholder and its argument may be on one line, as every call in the tree writes them.
            for name in ["title", "target", "path", "file", "backup"] {
                assert!(
                    !code.contains(&format!("(\"{name}\", Arg::Words(")),
                    "{rel}:{}: `{name}` is the user's text and is given as Arg::Words; it is Arg::Theirs",
                    n + 1
                );
            }
        }
        files += 1;
    }
    assert!(files > 100);
}

/// The scan itself: it sees a call over several lines, does not see a definition, a comment or a longer name, and the rule
/// refuses what it is for.
#[test]
fn the_scan_sees_a_call_over_several_lines_and_not_a_definition_a_comment_or_a_longer_name() {
    let text = "pub fn t_args(a: u8) {}\n// t_args(x)\nfn f() {\n    let a = t_args(\n        lang,\n        \"k\",\n        &[(\"title\", &x)],\n    );\n    let b = not_t_args(1);\n}\n";
    let found = calls(text);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, 4);
    assert!(found[0].1.contains("(\"title\""), "{}", found[0].1);
}
