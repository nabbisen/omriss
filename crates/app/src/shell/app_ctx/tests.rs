use super::*;
use crate::storage::settings::SaveWhy;
use crate::storage::settings::UnreadableWhy;
use std::path::PathBuf;

fn cannot_save() -> SettingsNotice {
    SettingsNotice::CannotSave {
        why: SaveWhy::NotAllowed,
    }
}

fn repaired() -> SettingsNotice {
    SettingsNotice::Repaired {
        reset: vec![crate::storage::settings::SettingValue::Language],
    }
}

fn unreadable() -> SettingsNotice {
    SettingsNotice::Unreadable {
        why: UnreadableWhy::NotToml,
        file: PathBuf::from("/c/settings.toml"),
        kept_as: Some(PathBuf::from("/c/settings.toml.bak")),
        at_start: true,
    }
}

/// RFC-083 §11.4: "could not be saved" is removed when a later write succeeds, because it is no longer true.
#[test]
fn a_cannot_save_notice_goes_when_a_write_succeeds_and_the_others_stay() {
    let mut notices = vec![repaired(), cannot_save(), unreadable()];
    apply_update(
        &mut notices,
        SettingsUpdate {
            notices: vec![],
            saved: true,
            written: vec![],
            ..SettingsUpdate::default()
        },
    );
    assert_eq!(notices, vec![repaired(), unreadable()]);
}

#[test]
fn a_write_that_did_not_succeed_removes_nothing() {
    let mut notices = vec![cannot_save()];
    apply_update(&mut notices, SettingsUpdate::default());
    assert_eq!(notices, vec![cannot_save()]);
}

#[test]
fn a_new_notice_is_added_once() {
    let mut notices = vec![];
    for _ in 0..3 {
        apply_update(
            &mut notices,
            SettingsUpdate {
                notices: vec![cannot_save()],
                saved: false,
                written: vec![],
                ..SettingsUpdate::default()
            },
        );
    }
    assert_eq!(notices, vec![cannot_save()]);
}

/// A notice that came or went between the render and the click cannot make the click dismiss another:
/// the click names the notice, not its row.
#[test]
fn dismissing_names_the_notice_not_its_row() {
    let mut notices = vec![repaired(), cannot_save(), unreadable()];
    let key_shown_second = notices[1].key();
    // Between the render and the click the first notice went away: the row that was second is first now.
    notices.remove(0);
    dismiss_notice(&mut notices, &key_shown_second);
    assert_eq!(
        notices,
        vec![unreadable()],
        "the one clicked went, the other stayed"
    );
    // A key that is not there dismisses nothing.
    dismiss_notice(&mut notices, "no such notice");
    assert_eq!(notices, vec![unreadable()]);
}

/// The shell's region dismisses through `dismiss_notice` with the key the region hands back, and the
/// writer applies what a change did through `apply_update`.
#[test]
fn the_shell_dismisses_by_key_and_applies_what_a_change_did() {
    let app = omriss_source_text::without_test_modules(include_str!("../app.rs"));
    assert!(app.contains("dismiss_notice(&mut notices.write(), &key);"));
    assert!(app.contains("on_dismiss_notice: move |key: String|"));
    // The writer is the settings writer's (RFC-093 §4.6): what a change did is applied where its write ends, and where a
    // close writes it.
    let writer = omriss_source_text::without_test_modules(include_str!("../settings_writer.rs"));
    assert_eq!(
        writer
            .matches("apply_update(&mut ctx.notices.write(), update);")
            .count(),
        2
    );
    let ctx = omriss_source_text::without_test_modules(include_str!("../app_ctx.rs"));
    assert!(ctx.contains("settings_writer::change_settings(ctx, change)"));
}
