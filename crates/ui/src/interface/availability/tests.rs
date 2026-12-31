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
        can_larger_text: bits & 128 != 0,
        can_smaller_text: bits & 256 != 0,
        can_normal_text: bits & 512 != 0,
    }
}

/// Every situation the fields can make, impossible ones too: the check must have an answer for each.
fn every_situation() -> impl Iterator<Item = Situation> {
    (0..1024).map(situation)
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
    assert_eq!(seen.len(), 10, "{seen:?}");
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
        Command::LargerText => s.can_larger_text,
        Command::SmallerText => s.can_smaller_text,
        Command::NormalText => s.can_normal_text,
        Command::GoToMap | Command::GoToWriting | Command::NextArea | Command::PreviousArea => {
            s.document_open
        }
        Command::Open
        | Command::OpenRecent
        | Command::New
        | Command::Save
        | Command::SaveAs
        | Command::Settings
        | Command::KeyboardShortcuts
        | Command::Help
        | Command::GoToToolbar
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

/// Typing not yet applied ends the redo history: Redo is refused while it is pending, even with something to redo.
#[test]
fn redo_is_refused_while_typing_is_pending_even_with_something_to_redo() {
    let mut session = crate::EditorSession::open("# One\nbody\n".to_string(), None).unwrap();
    session.settle_on_open();
    let one = session.outline_items()[0].id;
    let snapshot = session.focus(one).unwrap();
    session
        .commit_focused_body(&snapshot, "more words\n".to_string())
        .unwrap();
    session.undo().unwrap();
    assert!(session.can_redo());
    assert!(refusal(Command::Redo, &Situation::of(&session, false)).is_none());
    assert_eq!(
        refusal(Command::Redo, &Situation::of(&session, true)),
        Some("palette.why.nothing_to_redo")
    );
}

/// The text size's steps end where the offered sizes end, and the normal size is not offered when it is the one.
#[test]
fn the_text_steps_end_where_the_offered_sizes_end() {
    let session = crate::EditorSession::open("# One\nbody\n".to_string(), None).unwrap();
    let at = |percent| {
        Situation::of(&session, false)
            .with_text_size(crate::TextSize::from_percent(percent).unwrap())
    };
    assert_eq!(refusal(Command::LargerText, &at(100)), None);
    assert_eq!(
        refusal(Command::SmallerText, &at(100)),
        Some("palette.why.smallest_text")
    );
    assert_eq!(
        refusal(Command::NormalText, &at(100)),
        Some("palette.why.normal_text")
    );
    assert_eq!(refusal(Command::LargerText, &at(150)), None);
    assert_eq!(refusal(Command::LargerText, &at(175)), None);
    assert_eq!(
        refusal(Command::LargerText, &at(200)),
        Some("palette.why.largest_text")
    );
    assert_eq!(refusal(Command::SmallerText, &at(200)), None);
    assert_eq!(refusal(Command::NormalText, &at(200)), None);
    assert_eq!(refusal(Command::SmallerText, &at(150)), None);
    assert_eq!(refusal(Command::NormalText, &at(150)), None);
    assert_eq!(refusal(Command::LargerText, &at(125)), None);
    assert_eq!(refusal(Command::SmallerText, &at(125)), None);
}

/// Moving between the parts of the window needs a document: with none there is only the toolbar.
#[test]
fn moving_between_areas_needs_a_document_except_to_the_toolbar() {
    let welcome = situation(0);
    for command in [
        Command::GoToMap,
        Command::GoToWriting,
        Command::NextArea,
        Command::PreviousArea,
    ] {
        assert_eq!(
            refusal(command, &welcome),
            Some("palette.why.no_document"),
            "{command:?}"
        );
    }
    assert_eq!(refusal(Command::GoToToolbar, &welcome), None);
    assert_eq!(refusal(Command::Help, &welcome), None);
}
