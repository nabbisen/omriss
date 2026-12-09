//! RFC-090 §17.2, §17.3. No action of the page leaves late keys with no place, so that state is
//! **constructed** here: the text they would go into is changed between the commit and the keys.

use super::LateKeys;
use crate::session::EditorSession;

const DOC: &str = "# One\n\nalpha\n\n# Two\n\nbeta\n";
/// Typed into Two and committed: a heading in it splits the section.
const TYPED: &str = "\nhead\n# Split\ntail\n";
const COMMITTED: &str = "# One\n\nalpha\n\n# Two\n\nhead\n# Split\ntail\n";

fn on(session: &mut EditorSession, title: &str) {
    let heading = format!("# {title}");
    let start = session.document.source().find(&heading).expect("a heading");
    let id = session.node_starting_at(start).expect("a section");
    session.focus(id).unwrap();
}

fn commit(session: &mut EditorSession, text: &str) {
    let base = session.current_snapshot().expect("a section on screen");
    session.commit_focused_body(&base, text.into()).unwrap();
}

/// Two with `typed` committed in it, and what that was committed as.
fn apart(source: &str, typed: &str) -> (EditorSession, super::CommittedText) {
    let mut session = EditorSession::open(source.into(), None).unwrap();
    on(&mut session, "Two");
    commit(&mut session, typed);
    let committed = session.committed_apart(typed).expect("apart");
    (session, committed)
}

/// `apart`, with the word the keys go into replaced afterwards.
fn unplaceable() -> (EditorSession, super::CommittedText) {
    let (mut session, committed) = apart(DOC, TYPED);
    assert_eq!(session.document.source(), COMMITTED);
    let here = session.place();
    on(&mut session, "Split");
    commit(&mut session, "other\n");
    session.return_to(&here);
    (session, committed)
}

fn replaced() -> String {
    COMMITTED.replace("tail", "other")
}

#[test]
fn one_run_with_no_place_goes_to_the_end_of_the_section_on_screen() {
    let (mut session, committed) = unplaceable();
    let (became, _) = session.apply_late_keys(&committed, "\nhead\n# Split\nta!il\n");
    assert_eq!(became, LateKeys::AtEnd);
    assert_eq!(
        session.document.source(),
        replaced().replace("head\n", "head\n!\n")
    );
}

#[test]
fn anything_else_with_no_place_is_not_made() {
    for held in [
        "\nhead\n# Split\ntaXl\n",
        "X\nhead\n# Split\nta!il\n",
        "\nhead\n# Split\ntal\n",
    ] {
        let (mut session, committed) = unplaceable();
        let (became, _) = session.apply_late_keys(&committed, held);
        assert_eq!(became, LateKeys::NotMade, "{held:?}");
        assert_eq!(session.document.source(), replaced(), "{held:?}");
    }
}

/// The next keys of the same burst, one run of new text by themselves, are not made either; nor is it
/// forgotten when a later answer holds nothing new.
#[test]
fn a_burst_that_was_not_made_stays_not_made() {
    let (mut session, committed) = unplaceable();
    let (_, next) = session.apply_late_keys(&committed, "\nhead\n# Split\ntaXl\n");
    let (became, next) = session.apply_late_keys(&next, "\nhead\n# Split\ntaXl\n?");
    assert_eq!(became, LateKeys::NotMade);
    let (became, _) = session.apply_late_keys(&next, "\nhead\n# Split\ntaXl\n?");
    assert_eq!(became, LateKeys::NotMade);
    assert_eq!(session.document.source(), replaced());
}

// ── §17.2: a heading on the last line, with no line end ────────────────────

const LAST: &str = "# One\n\nalpha\n\n# Two";

#[test]
fn the_first_enter_is_the_headings_line_end_and_the_keys_are_placed() {
    for (held, section) in [
        ("\nhead\n# Split\ntail!", "head\n# Split\ntail!"),
        ("\nhead\n# Split!\ntail", "head\n# Split!\ntail"),
        ("\nhead\n# Split\ntaXl", "head\n# Split\ntaXl"),
        ("\n\nhead\n# Split\ntail", "\nhead\n# Split\ntail"),
        // Typed before that Enter: the first line of the section, never part of the heading.
        ("X\nhead\n# Split\ntail", "X\nhead\n# Split\ntail"),
        // The Enter taken out again: the heading keeps its line end.
        ("head\n# Split\ntail", "head\n# Split\ntail"),
    ] {
        let (mut session, committed) = apart(LAST, "\nhead\n# Split\ntail");
        let (became, _) = session.apply_late_keys(&committed, held);
        assert_eq!(became, LateKeys::Placed, "{held:?}");
        assert_eq!(
            session.document.source(),
            format!("{LAST}\n{section}"),
            "{held:?}"
        );
    }
}

#[test]
fn an_enter_alone_and_then_a_key() {
    let (mut session, committed) = apart(LAST, "\n");
    let (became, next) = session.apply_late_keys(&committed, "\nx");
    assert_eq!(became, LateKeys::Placed);
    assert_eq!(session.document.source(), format!("{LAST}\nx"));
    let (became, _) = session.apply_late_keys(&next, "\nxy");
    assert_eq!(became, LateKeys::Placed);
    assert_eq!(session.document.source(), format!("{LAST}\nxy"));
}

/// Once that Enter is gone from the field, an Enter typed there is a line of the section's own.
#[test]
fn an_enter_typed_again_is_the_sections_own() {
    let (mut session, committed) = apart(LAST, "\nhead\n# Split\ntail");
    let (_, next) = session.apply_late_keys(&committed, "head\n# Split\ntail");
    let (became, _) = session.apply_late_keys(&next, "\nhead\n# Split\ntail");
    assert_eq!(became, LateKeys::Placed);
    assert_eq!(
        session.document.source(),
        format!("{LAST}\n\nhead\n# Split\ntail")
    );
}

#[test]
fn a_crlf_document_keeps_its_line_ends_there_too() {
    let source = "# One\r\n\r\nalpha\r\n\r\n# Two";
    let (mut session, committed) = apart(source, "\nhead\n# Split\ntail");
    let (became, _) = session.apply_late_keys(&committed, "\nhead\n# Split\ntail\nmore");
    assert_eq!(became, LateKeys::Placed);
    assert_eq!(
        session.document.source(),
        format!("{source}\r\nhead\r\n# Split\r\ntail\r\nmore")
    );
}
