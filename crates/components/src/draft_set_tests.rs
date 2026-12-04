//! RFC-085 §3.2, the guard: the draft is set from the document in one place.
//!
//! A surface that opens a node and builds the draft itself — from the Markdown
//! snapshot, from a whole file — makes a draft that is not the node's committed
//! content, and the next navigation commits the difference as if the user had
//! typed it (RFC-085 F2). Opening goes through `draft_sync::open_node` (and
//! `open_overview`, `zoom_out`), which ends in `draft_sync::sync`. Every other
//! `draft.set(…)` in the UI layer is listed here with its reason, so a new one
//! is a decision, not an accident. The existing guards do not cover this:
//! `commit_path_tests` scans for the commit call, `text_area_sites_tests` for
//! text areas that deliver a typed value.
//!
//! RFC-090 §3.4 narrows it: the draft has a field in the page, and only `field::show_text`
//! changes both. `draft_sync` is no longer exempt; it calls that.

use crate::source_scan::scan;

/// `(file, text that must be in the line, why it may set the draft)`.
///
/// RFC-090 §3.4: a draft changes by typing in its field, or by `field::show_text`, which
/// writes the field too. A writer that does neither leaves the field showing something
/// else than the draft holds.
const ALLOWED: &[(&str, &str, &str)] = &[
    (
        "input_ledger.rs",
        "draft.set(value)",
        "what a text area delivered (`received`, which every typed value goes through, \
         RFC-088), and what the page was read back to hold once it matched its report: the \
         field already holds both",
    ),
    (
        "field.rs",
        "draft.set(text.clone())",
        "`show_text`, the one external write",
    ),
    (
        "field.rs",
        "draft.set(committed)",
        "a commit that only stored the text: the field holds the same, line endings aside",
    ),
    (
        "field.rs",
        "draft.set(held)",
        "after a refused write, what the page answered that the field holds (RFC-090 §8.1)",
    ),
    (
        "late.rs",
        "draft.set(held)",
        "late typing: the page wrote nothing, and this is what its field holds (RFC-090 §8.1.2)",
    ),
];

fn file_of(offender: &str) -> &str {
    offender
        .split(':')
        .next()
        .and_then(|p| p.rsplit('/').next())
        .unwrap_or("")
}

fn is_allowed(offender: &str) -> bool {
    let file = file_of(offender);
    ALLOWED
        .iter()
        .any(|(f, text, _)| *f == file && offender.contains(text))
}

#[test]
fn nothing_sets_the_draft_but_show_text_and_the_listed_places() {
    let (scanned, offenders) = scan(&["draft.set(", "draft.write(", "draft.with_mut("], |_| {
        false
    });
    assert!(scanned > 30, "scan looks wrong: only {scanned} files read");
    let unlisted: Vec<_> = offenders.iter().filter(|o| !is_allowed(o)).collect();
    assert!(
        unlisted.is_empty(),
        "these set the draft past its field (RFC-085 §3.2, RFC-090 §3.4). Open a node with \
         draft_sync::open_node / open_overview / zoom_out, or write both with \
         field::show_text; if neither fits, list the place in ALLOWED with its reason:\n{}",
        unlisted
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn every_listed_place_still_exists() {
    // A reason that outlives its code is noise: each entry must match a line.
    let (_, offenders) = scan(&["draft.set("], |_| false);
    for (file, text, _) in ALLOWED {
        assert!(
            offenders
                .iter()
                .any(|o| file_of(o) == *file && o.contains(text)),
            "ALLOWED lists {file}: `{text}`, which is no longer in the code"
        );
    }
}
