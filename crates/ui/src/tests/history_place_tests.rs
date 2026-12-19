//! RFC-090 §15.2, §15.3: Back and Forward find their place by where it is, and a plain-text commit
//! records its edit where a person would say it was made.

use crate::{EditorSession, node_id_from_raw};

const DOC: &str = "# One\n\nalpha\n\n# Two\n\nbeta\n\n# Three\n\ngamma\n";

fn open(source: &str) -> EditorSession {
    EditorSession::open(source.to_string(), None).unwrap()
}

fn find(
    node: &crate::DocumentMapNode,
    wanted: &dyn Fn(&crate::DocumentMapNode) -> bool,
) -> Option<crate::DocumentMapNode> {
    if wanted(node) {
        return Some(node.clone());
    }
    node.children.iter().find_map(|c| find(c, wanted))
}

fn id_of(session: &EditorSession, title: &str) -> omriss_core::NodeId {
    let found = find(&session.document_map_nodes(), &|n| n.title == title);
    node_id_from_raw(found.unwrap_or_else(|| panic!("no {title}")).id)
}

fn go(session: &mut EditorSession, title: &str) {
    let id = id_of(session, title);
    session.focus(id).unwrap();
}

fn type_body(session: &mut EditorSession, body: &str) {
    let snapshot = session.current_snapshot().unwrap();
    session
        .commit_focused_body(&snapshot, body.to_string())
        .unwrap();
}

fn title(snapshot: Option<omriss_core::FocusSnapshot>) -> String {
    snapshot.map(|s| s.title).unwrap_or_default()
}

#[test]
fn back_and_forward_find_their_sections_after_headings_are_typed_before_them() {
    let mut session = open(DOC);
    go(&mut session, "Three");
    go(&mut session, "Two");
    go(&mut session, "One");
    type_body(&mut session, "\nalpha\n\n# Added\n\nx\n\n");
    assert_eq!(title(session.back()), "Two");
    assert_eq!(title(session.back()), "Three");
    assert_eq!(title(session.forward()), "Two");
    assert_eq!(title(session.forward()), "One");
}

/// The entry made by leaving a section carries its place too: the section left, then changed under.
#[test]
fn the_section_that_was_left_is_found_after_an_edit_made_elsewhere() {
    let mut session = open(DOC);
    go(&mut session, "Three");
    go(&mut session, "One");
    session.back().unwrap();
    // Now on Three, with One in Forward. Type a heading in Three, and in One via Forward.
    assert_eq!(title(session.forward()), "One");
    type_body(&mut session, "\nalpha\n\n## Inside\n\nx\n\n");
    assert_eq!(title(session.back()), "Three");
    assert_eq!(title(session.forward()), "One");
}

#[test]
fn an_entry_whose_section_is_gone_is_dropped_and_never_another() {
    let mut session = open(DOC);
    go(&mut session, "Three");
    go(&mut session, "Two");
    go(&mut session, "One");
    // An unclosed fence in One takes the headings after it out of the outline.
    type_body(&mut session, "\nalpha\n\n```\n");
    assert_eq!(session.back().map(|s| s.title), None);
}

/// Delete shows the whole document and remembers where it came from: the deleted section is not
/// there to go back to, and its id (now the next section's) is not taken for it.
#[test]
fn back_after_delete_does_not_open_the_section_that_took_the_deleted_ones_id() {
    let mut session = open(DOC);
    go(&mut session, "One");
    go(&mut session, "Two");
    session.delete_focused().unwrap();
    assert_eq!(title(session.back()), "One");
    assert_eq!(session.forward().map(|s| s.title), None);
}

#[test]
fn a_change_with_no_pruning_of_its_own_is_carried_when_back_is_asked() {
    let mut session = open(DOC);
    go(&mut session, "Three");
    go(&mut session, "One");
    // A section added after One shifts Two's and Three's ids.
    session.add_after_focused("Half").unwrap();
    assert_eq!(title(session.back()), "Three");
}

/// The section on screen is edited far past what the document keeps of its changes: leaving it still
/// remembers where it is, because the place is taken again at each change.
#[test]
fn a_section_edited_many_times_is_still_found_after_it_is_left() {
    let mut session = open(DOC);
    go(&mut session, "Two");
    for i in 0..150 {
        type_body(&mut session, &format!("\nbeta {i}\n\n"));
    }
    go(&mut session, "Three");
    assert_eq!(title(session.back()), "Two");
}

/// A move keeps the sections it went past (RFC-090 §19), so an entry for the other one is found where it
/// went, and never turns into the section that now stands where it stood.
#[test]
fn back_after_a_move_opens_the_section_that_was_passed_and_not_the_one_that_took_its_place() {
    let mut session = open(DOC);
    go(&mut session, "One");
    go(&mut session, "Two");
    session.move_focused_up().unwrap();
    assert_eq!(title(session.back()), "One");
}

/// An action that is taken back (late typing, RFC-090 §8.1.2) leaves the history as it was, also
/// for a section the action had rewritten.
#[test]
fn a_taken_back_action_leaves_the_history_as_it_was() {
    let mut session = open(DOC);
    go(&mut session, "Two");
    go(&mut session, "One");
    let checkpoint = session.checkpoint();
    session.move_focused_down().unwrap();
    assert!(session.revert(&checkpoint, Some(crate::HistoryStep::Undo)));
    assert_eq!(session.source(), DOC);
    assert_eq!(title(session.back()), "Two");
}

/// RFC-019: a place that has gone is passed over, and said: here a JSON member removed by an edit of
/// its group, which carries nothing itself.
#[test]
fn passing_over_a_gone_place_is_reported_once() {
    let mut session = EditorSession::open_detected(
        "{\"a\": [1, 2], \"b\": 3}\n".to_string(),
        None,
        crate::FileTextProfile::default(),
        omriss_core::DocumentFormat::Json,
    )
    .unwrap();
    let id = |s: &EditorSession, title: &str| id_of(s, title);
    let (a, b, two) = (id(&session, "a"), id(&session, "b"), id(&session, "2"));
    session.focus(b).unwrap();
    session.focus(two).unwrap();
    session.focus(a).unwrap();
    session.commit_structured_draft("[1]").unwrap();
    session.back();
    assert!(
        session.prune_and_report(),
        "the place it would have gone is gone"
    );
    assert!(!session.prune_and_report(), "said once");
    session.forward();
    assert!(!session.prune_and_report(), "nothing gone this way");
}

// ── §15.2: a plain-text commit, aligned to line starts ──────────────────────

/// Commits `draft` in the plain file text, with a track of `title` taken before.
fn tracked_across_raw(source: &str, draft: &str, title: &str) -> Option<String> {
    let mut session = open(source);
    let id = id_of(&session, title);
    let track = session.track_node(id);
    session.show_raw();
    session.commit_raw_draft(draft).unwrap();
    assert_eq!(
        crate::editor::raw_text::raw_edit(session.source(), draft),
        None,
        "the commit made the draft"
    );
    let now = session.tracked_node(track, id)?;
    find(&session.document_map_nodes(), &|n| n.id == now.0).map(|n| n.title)
}

#[test]
fn a_section_typed_before_another_does_not_take_its_place() {
    let source = "# Top\n\ntext\n\n## Next\n\nmore\n";
    let draft = "# Top\n\ntext\n\n## Notes\n\ntext\n\n## Next\n\nmore\n";
    assert_eq!(
        tracked_across_raw(source, draft, "Next").as_deref(),
        Some("Next")
    );
    // The same in a CRLF file.
    assert_eq!(
        tracked_across_raw(&source.replace('\n', "\r\n"), draft, "Next").as_deref(),
        Some("Next")
    );
}

/// A copy of the lines before, added after them, does not take their place (RFC-090 §16.4).
#[test]
fn a_copy_added_after_a_section_does_not_take_its_place() {
    for (source, draft) in [
        ("## A\n\n## B\n", "## A\n\n## B\nnew\n## B\n"),
        ("## A\r\n\r\n## B\r\n", "## A\n\n## B\nnew\n## B\n"),
    ] {
        let mut session = open(source);
        let b = id_of(&session, "B");
        let track = session.track_node(b);
        session.show_raw();
        session.commit_raw_draft(draft).unwrap();
        assert_eq!(session.tracked_node(track, b), Some(b), "{source:?}");
    }
}

#[test]
fn deleting_the_section_before_another_leaves_that_one_findable() {
    let source = "## One\n\na\n\n## Two\n\nb\n";
    let draft = "## Two\n\nb\n";
    assert_eq!(
        tracked_across_raw(source, draft, "Two").as_deref(),
        Some("Two")
    );
    assert_eq!(
        tracked_across_raw(&source.replace('\n', "\r\n"), draft, "Two").as_deref(),
        Some("Two")
    );
    // And with the old Mac's lone CR.
    assert_eq!(
        tracked_across_raw(&source.replace('\n', "\r"), draft, "Two").as_deref(),
        Some("Two")
    );
    // Between two others.
    let source = "## A\n\na\n\n## B\n\nb\n\n## C\n\nc\n";
    assert_eq!(
        tracked_across_raw(source, "## A\n\na\n\n## C\n\nc\n", "C").as_deref(),
        Some("C")
    );
    assert_eq!(
        tracked_across_raw(&source.replace('\n', "\r"), "## A\n\na\n\n## C\n\nc\n", "C").as_deref(),
        Some("C")
    );
}

/// A run with no line break is left where the comparison put it: sliding the `#` to the start of
/// its line would move the heading it was typed into.
#[test]
fn a_hash_typed_into_a_heading_leaves_that_heading_findable() {
    assert_eq!(
        tracked_across_raw("# T\n\n## Next\n", "# T\n\n### Next\n", "Next").as_deref(),
        Some("Next")
    );
}

#[test]
fn the_aligned_edit_makes_the_same_text() {
    use crate::editor::raw_text::{aligned_to_line_start, raw_edit};
    // Every deletion and every insertion of a short run, at every place of a text with repeats.
    let base = "ab\nab\r\n\nab\rb\n\u{e9}\nab\u{e9}\n";
    let marks: Vec<usize> = base
        .char_indices()
        .map(|(i, _)| i)
        .chain([base.len()])
        .collect();
    let runs = ["\n", "ab\n", "b\n", "\nab", "\u{e9}\n", "x", "\nx\n"];
    let mut checked = 0;
    for &at in &marks {
        for run in runs {
            let draft = format!("{}{run}{}", &base[..at], &base[at..]);
            checked += same_text(base, &draft);
        }
        for &end in marks.iter().filter(|&&e| e > at) {
            let draft = format!("{}{}", &base[..at], &base[end..]);
            checked += same_text(base, &draft);
        }
    }
    // How many of them the alignment moved: the check is not vacuous.
    assert!(checked > 10, "{checked}");

    fn same_text(base: &str, draft: &str) -> usize {
        let Some(edit) = raw_edit(base, draft) else {
            return 0;
        };
        let apply = |e: &crate::editor::raw_text::RawEdit| {
            let mut text = base.to_string();
            text.replace_range(e.range.clone(), &e.replacement);
            text
        };
        let aligned = aligned_to_line_start(base, edit.clone());
        assert_eq!(apply(&aligned), apply(&edit), "{base:?} -> {draft:?}");
        assert!(aligned.range.start <= edit.range.start);
        // It stops at the first line start it reaches (RFC-090 §16.4).
        let bytes = base.as_bytes();
        let line_start = |at: usize| {
            at == 0
                || bytes[at - 1] == b'\n'
                || (bytes[at - 1] == b'\r' && bytes.get(at) != Some(&b'\n'))
        };
        if aligned != edit {
            assert!(line_start(aligned.range.start), "{base:?} -> {draft:?}");
            assert!(
                !(aligned.range.start + 1..=edit.range.start).any(line_start),
                "{base:?} -> {draft:?}"
            );
        }
        usize::from(aligned != edit)
    }
}
