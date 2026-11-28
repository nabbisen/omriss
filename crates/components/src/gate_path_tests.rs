//! RFC-088 §3.2, the guard's guard: every place a draft is committed or replaced from a text
//! area passes the input ledger first.
//!
//! Found by construction (Task: RFC-088 PR 2): the commit calls on `EditorSession` that take a
//! draft are `commit_focused_body` (Markdown), `commit_raw_draft` (plain file text) and
//! `commit_structured_draft` (JSON). The first two are called only from `draft_sync`
//! (`commit_path_tests`), whose one funnel, `commit_or_block`, opens with the gate. The JSON
//! ones are also called from three handlers in `structured.rs`, and Save is a handler of its
//! own. This scans the UI layer, function by function, so a new commit point that does not
//! pass the gate fails here instead of passing review.

use std::fs;
use std::path::{Path, PathBuf};

use crate::source_scan::{production_code, ui_layer_files};

/// Calls that put a draft into the document.
const COMMITS: &[&str] = &[
    ".commit_focused_body(",
    ".commit_raw_draft(",
    ".commit_structured_draft(",
    ".commit_raw_text(",
];

/// What a function must contain, if it contains one of [`COMMITS`], to be a gated commit
/// point: the gate, or the funnel that opens with it.
const GATES: &[&str] = &[
    "input_ledger::gate(",
    "commit_or_block(",
    "commit_and_resync(",
];

fn is_fn_start(line: &str) -> bool {
    let t = line.trim_start();
    let t = t
        .strip_prefix("pub(crate) ")
        .or_else(|| t.strip_prefix("pub "))
        .unwrap_or(t);
    let t = t.strip_prefix("async ").unwrap_or(t);
    t.starts_with("fn ")
}

/// `(function's first line, its text)` for every function in `text`'s production code. A
/// function ends where the next one starts, which is exact enough for a name-and-contains scan.
fn functions(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (_, line) in production_code(text) {
        if is_fn_start(line) {
            out.push((line.trim().to_string(), String::new()));
        }
        if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

/// Functions that commit a draft and do not pass a gate.
fn ungated(text: &str) -> Vec<String> {
    functions(text)
        .into_iter()
        .filter(|(_, body)| COMMITS.iter().any(|c| body.contains(c)))
        .filter(|(_, body)| !GATES.iter().any(|g| body.contains(g)))
        .map(|(head, _)| head)
        .collect()
}

fn is_draft_sync(path: &Path) -> bool {
    path.components().any(|c| c.as_os_str() == "draft_sync")
        || path.file_name().is_some_and(|n| n == "draft_sync.rs")
}

#[test]
fn every_commit_point_outside_draft_sync_passes_the_gate() {
    let files = ui_layer_files();
    assert!(files.len() > 30, "scan looks wrong: {} files", files.len());
    let mut bad = Vec::new();
    for path in files.iter().filter(|p| !is_draft_sync(p)) {
        let text = fs::read_to_string(path).unwrap();
        for head in ungated(&text) {
            bad.push(format!("{}: {head}", path.display()));
        }
    }
    assert!(
        bad.is_empty(),
        "these commit a draft without passing the input ledger (RFC-088): call \
         `input_ledger::gate` first, or go through draft_sync::commit_or_block:\n{}",
        bad.join("\n")
    );
}

#[test]
fn the_commit_points_we_know_are_found() {
    // The scan is only meaningful while it sees the places it guards.
    let structured = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/focused_content_pane/structured.rs"),
    )
    .unwrap();
    let found: Vec<_> = functions(&structured)
        .into_iter()
        .filter(|(_, b)| COMMITS.iter().any(|c| b.contains(c)))
        .map(|(h, _)| h)
        .collect();
    assert_eq!(found.len(), 3, "the three JSON commit handlers: {found:?}");
    for (head, body) in functions(&structured)
        .into_iter()
        .filter(|(_, b)| COMMITS.iter().any(|c| b.contains(c)))
    {
        assert!(body.contains("input_ledger::gate("), "{head}");
    }
}

#[test]
fn the_funnel_and_the_resync_open_with_the_ledger() {
    let text =
        fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/draft_sync.rs"))
            .unwrap();
    let code: String = production_code(&text)
        .iter()
        .map(|(_, l)| format!("{l}\n"))
        .collect();
    let funnel = code
        .split("pub fn commit_or_block(")
        .nth(1)
        .expect("commit_or_block");
    let first_commit = funnel.find("commit_raw_draft(").expect("its raw branch");
    let gate = funnel
        .find("input_ledger::gate(")
        .expect("the gate in the funnel");
    assert!(
        gate < first_commit,
        "the gate comes before the first commit"
    );

    let sync = code.split("pub fn sync(").nth(1).expect("sync");
    let first_set = sync.find("draft.set(").expect("sync sets the draft");
    let agrees = sync
        .find("input_ledger::agrees()")
        .expect("sync asks the ledger");
    assert!(
        agrees < first_set,
        "the check comes before the draft is reset"
    );

    let pending = code.split("pub fn is_pending(").nth(1).expect("is_pending");
    assert!(
        pending.find("input_ledger::agrees()").unwrap()
            < pending.find("raw_draft_differs").unwrap(),
        "a lost input is pending text"
    );
}

#[test]
fn save_passes_the_gate_before_it_commits() {
    let text = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/src/shell/actions.rs"),
    )
    .unwrap();
    let code: String = production_code(&text)
        .iter()
        .map(|(_, l)| format!("{l}\n"))
        .collect();
    let save = code
        .split("pub(crate) fn handle_save(")
        .nth(1)
        .expect("handle_save");
    let gate = save.find("draft_sync_gate(").expect("handle_save gates");
    let commit = save.find("commit_pending(").expect("handle_save commits");
    assert!(
        gate < commit,
        "the gate comes first, so a lost input is never saved as it was"
    );
    // And the gate resumes the save: Save goes on by itself once the text is recovered.
    assert!(
        code.contains("Some(Box::new(move || handle_save(ctx, force_new_path)))"),
        "the gate resumes Save"
    );
}

#[test]
fn the_scanner_sees_an_ungated_commit_and_ignores_a_gated_one() {
    let src = "fn bad(s: S) {\n    s.write().commit_structured_draft(&d);\n}\n\
               fn good(s: S) {\n    if !input_ledger::gate(d, st, None) { return; }\n    s.write().commit_structured_draft(&d);\n}\n\
               fn via_funnel(s: S) {\n    commit_or_block(&mut s, &mut d, &mut st);\n    s.write().commit_focused_body(&b, d);\n}\n\
               fn unrelated() {\n    other();\n}\n";
    let bad = ungated(src);
    assert_eq!(bad, vec!["fn bad(s: S) {".to_string()]);
}

#[test]
fn nothing_says_saved_while_an_input_is_lost() {
    // The words "Saved" and "Unsaved" are chosen in two places: the Writing Area's footer and
    // the status bar. Both must ask the ledger, or a lost input would sit beside "Saved".
    for (file, needle) in [
        (
            "src/focused_content_pane.rs",
            "!crate::input_ledger::agrees()",
        ),
        ("src/status_bar.rs", "!crate::input_ledger::agrees()"),
        ("src/toolbar.rs", "draft_sync::is_pending("),
    ] {
        let text =
            fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap();
        let code: String = production_code(&text)
            .iter()
            .map(|(_, l)| format!("{l}\n"))
            .collect();
        assert!(
            code.contains(needle),
            "{file} must ask whether an input was lost: {needle}"
        );
    }
}

/// A text area's `value` is applied from the draft on every render of the component that holds
/// it. A lost input leaves the draft behind the box, so a render of that component would wipe
/// what was typed. Nothing that renders a draft text area may therefore read the ledger (which
/// would render it whenever a report arrives); the labels that need it are components of their own.
#[test]
fn no_component_that_holds_a_draft_text_area_reads_the_ledger() {
    let mut checked = 0;
    for path in ui_layer_files() {
        let text = fs::read_to_string(&path).unwrap();
        for (head, body) in functions(&text) {
            if body.contains("\"data-draft-area\"") {
                checked += 1;
                assert!(
                    !body.contains("input_ledger::agrees()"),
                    "{}: {head} holds a draft text area and reads the ledger; move the read into \
                     a component of its own (see SaveStatusLabel)",
                    path.display()
                );
            }
        }
    }
    assert!(
        checked >= 3,
        "found only {checked} functions with a draft text area"
    );
}
