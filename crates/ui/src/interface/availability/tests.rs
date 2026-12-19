use super::*;
use crate::i18n::{Locale, t};

fn situation(bits: u32) -> Situation {
    Situation {
        document_open: bits & 1 != 0,
        focused: bits & 2 != 0,
        raw: bits & 4 != 0,
        can_undo: bits & 8 != 0,
        can_redo: bits & 16 != 0,
        can_go_back: bits & 32 != 0,
        can_go_forward: bits & 64 != 0,
    }
}

/// Every situation the fields can make, impossible ones too: the check must have an answer for each.
fn every_situation() -> impl Iterator<Item = Situation> {
    (0..128).map(situation)
}

/// Each reason is words in both languages, a sentence the user can act on, and never a blame.
#[test]
fn every_reason_is_a_sentence_in_both_languages_and_blames_no_one() {
    let mut seen = std::collections::BTreeSet::new();
    for s in every_situation() {
        for command in Command::ALL {
            if let Some(key) = refusal(*command, &s) {
                seen.insert(key);
            }
        }
    }
    assert_eq!(seen.len(), 7, "{seen:?}");
    for key in seen {
        for locale in [Locale::En, Locale::Ja] {
            let said = t(locale, key);
            assert_ne!(said, key, "{key} has no words in {locale:?}");
            assert!(said.ends_with(['.', '。']), "{key}: {said}");
            for blame in ["you did", "your fault", "invalid", "illegal", "wrong"] {
                assert!(!said.to_lowercase().contains(blame), "{key}: {said}");
            }
        }
    }
}

/// What can run, written out by hand from the way the application works, independently of [`refusal`].
fn can_run(command: Command, s: &Situation) -> bool {
    match command {
        Command::Undo => s.can_undo,
        Command::Redo => s.can_redo,
        Command::Back => s.can_go_back,
        Command::Forward => s.can_go_forward,
        Command::UpOneLevel => s.raw || s.focused,
        Command::ToggleRaw
        | Command::Search
        | Command::ToggleDocumentMap
        | Command::DocumentStatistics => s.document_open,
        Command::TogglePreview => s.document_open && s.focused && !s.raw,
        Command::Open
        | Command::OpenRecent
        | Command::New
        | Command::Save
        | Command::SaveAs
        | Command::Settings
        | Command::KeyboardShortcuts
        | Command::QuickActions
        | Command::CloseSearch
        | Command::OpenCard
        | Command::PreviousCard
        | Command::NextCard => true,
    }
}

#[test]
fn a_command_is_refused_exactly_when_it_cannot_run_and_never_for_nothing() {
    for s in every_situation() {
        for command in Command::ALL {
            let refused = refusal(*command, &s);
            assert_eq!(
                refused.is_none(),
                can_run(*command, &s),
                "{command:?} in {s:?}: {refused:?}"
            );
        }
    }
}

/// The three that the welcome page can do, and the ones it cannot.
#[test]
fn with_no_document_open_only_the_commands_that_start_one_can_run() {
    let welcome = situation(0);
    let can: Vec<_> = Command::ALL
        .iter()
        .filter(|c| refusal(**c, &welcome).is_none())
        .collect();
    for command in [
        Command::Open,
        Command::OpenRecent,
        Command::New,
        Command::Settings,
    ] {
        assert!(can.contains(&&command), "{command:?}");
    }
    for command in [
        Command::Search,
        Command::ToggleRaw,
        Command::TogglePreview,
        Command::Undo,
    ] {
        assert!(!can.contains(&&command), "{command:?}");
    }
    assert_eq!(
        refusal(Command::Search, &welcome),
        Some("palette.why.no_document")
    );
}

/// The reason for "Up one level" in the overview is the sentence the status line has always said.
#[test]
fn up_one_level_in_the_overview_says_there_is_no_level_above() {
    let overview = situation(1);
    assert_eq!(
        refusal(Command::UpOneLevel, &overview),
        Some("status.no_level_above")
    );
}

#[test]
fn typing_not_yet_applied_is_a_step_undo_can_take_back_and_ends_redo() {
    let mut session = crate::EditorSession::open("# One\nbody\n".to_string(), None).unwrap();
    session.settle_on_open();
    let idle = Situation::of(&session, false);
    let typing = Situation::of(&session, true);
    assert!(!idle.can_undo && typing.can_undo);
    assert!(!typing.can_redo);
    assert!(refusal(Command::Undo, &idle).is_some());
    assert!(refusal(Command::Undo, &typing).is_none());
}
