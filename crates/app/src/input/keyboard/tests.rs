use keyboard_types::{Code, Modifiers};
use omriss_components::{OverviewKey, chord, history_key, overview_key};
use omriss_ui::{Command, command_for};

use crate::shell::dispatch::command_for_key;

/// What a US keyboard prints for a letter code, lower case.
fn us_key(code: Code) -> &'static str {
    match code {
        Code::KeyY => "y",
        Code::KeyZ => "z",
        Code::KeyX => "x",
        Code::KeyS => "s",
        Code::KeyO => "o",
        Code::KeyP => "p",
        Code::KeyF => "f",
        Code::KeyQ => "q",
        _ => "",
    }
}

fn held(ctrl: bool, shift: bool, alt: bool) -> Modifiers {
    let mut m = Modifiers::empty();
    if ctrl {
        m |= Modifiers::CONTROL;
    }
    if shift {
        m |= Modifiers::SHIFT;
    }
    if alt {
        m |= Modifiers::ALT;
    }
    m
}

fn interpret_code(code: Code, ctrl: bool, shift: bool, alt: bool) -> Option<Command> {
    command_for(&chord(code, us_key(code), held(ctrl, shift, alt), false))
}

#[test]
fn plain_navigation_keys_map_without_modifiers() {
    assert_eq!(
        interpret_code(Code::Escape, false, false, false),
        Some(Command::UpOneLevel)
    );
    assert_eq!(
        interpret_code(Code::Enter, false, false, false),
        Some(Command::OpenCard)
    );
    assert_eq!(
        interpret_code(Code::ArrowUp, false, false, false),
        Some(Command::PreviousCard)
    );
    assert_eq!(
        interpret_code(Code::ArrowDown, false, false, false),
        Some(Command::NextCard)
    );
}

#[test]
fn ctrl_shortcuts_require_ctrl_and_reject_extra_modifiers() {
    assert_eq!(
        interpret_code(Code::KeyS, true, false, false),
        Some(Command::Save)
    );
    // Without ctrl, a bare 'S' is a literal character, not a shortcut.
    assert_eq!(interpret_code(Code::KeyS, false, false, false), None);
    // Ctrl+Alt+S is not a defined binding.
    assert_eq!(interpret_code(Code::KeyS, true, false, true), None);
}

#[test]
fn shift_distinguishes_save_from_save_as() {
    assert_eq!(
        interpret_code(Code::KeyS, true, true, false),
        Some(Command::SaveAs)
    );
}

#[test]
fn both_redo_bindings_resolve() {
    assert_eq!(
        interpret_code(Code::KeyY, true, false, false),
        Some(Command::Redo)
    );
    assert_eq!(
        interpret_code(Code::KeyZ, true, true, false),
        Some(Command::Redo)
    );
    assert_eq!(
        interpret_code(Code::KeyZ, true, false, false),
        Some(Command::Undo)
    );
}

#[test]
fn shift_distinguishes_palette_from_preview() {
    assert_eq!(
        interpret_code(Code::KeyP, true, false, false),
        Some(Command::QuickActions)
    );
    assert_eq!(
        interpret_code(Code::KeyP, true, true, false),
        Some(Command::TogglePreview)
    );
}

#[test]
fn alt_arrows_navigate_history() {
    assert_eq!(
        interpret_code(Code::ArrowLeft, false, false, true),
        Some(Command::Back)
    );
    assert_eq!(
        interpret_code(Code::ArrowRight, false, false, true),
        Some(Command::Forward)
    );
    assert_eq!(interpret_code(Code::ArrowLeft, false, false, false), None);
}

#[test]
fn unmapped_keys_return_none() {
    assert_eq!(interpret_code(Code::KeyQ, true, false, false), None);
    assert_eq!(interpret_code(Code::Tab, false, false, false), None);
}

/// RFC-087 §9.4: what the overview takes to be its keys is exactly what the application
/// maps to them. A key in one and not the other would either reach the overview from a
/// button, or be stopped and lost.
#[test]
fn the_overviews_keys_are_the_ones_the_application_maps_to_it() {
    let codes = [
        Code::Enter,
        Code::NumpadEnter,
        Code::ArrowUp,
        Code::ArrowDown,
        Code::ArrowLeft,
        Code::ArrowRight,
        Code::Space,
        Code::Escape,
        Code::Tab,
        Code::Home,
        Code::End,
        Code::PageUp,
        Code::PageDown,
        Code::KeyS,
    ];
    for code in codes {
        for bits in 0..8 {
            let (ctrl, shift, alt) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
            let application = match interpret_code(code, ctrl, shift, alt) {
                Some(Command::OpenCard) => Some(OverviewKey::Open),
                Some(Command::PreviousCard) => Some(OverviewKey::Previous),
                Some(Command::NextCard) => Some(OverviewKey::Next),
                _ => None,
            };
            let chord = chord(code, us_key(code), held(ctrl, shift, alt), false);
            assert_eq!(
                application,
                overview_key(&chord),
                "{code:?} ctrl={ctrl} shift={shift} alt={alt}"
            );
        }
    }
}

/// 0.18.0 D.1: what the surfaces take to be undo and redo is exactly what the application
/// maps to them. A chord in one and not the other would either do nothing from the root, or
/// undo from a place that must not.
#[test]
fn the_history_keys_are_the_ones_the_application_maps_to_undo_and_redo() {
    use omriss_components::HistoryKey;

    let codes = [Code::KeyZ, Code::KeyY, Code::KeyX, Code::KeyS, Code::Enter];
    for code in codes {
        for bits in 0..8 {
            let (ctrl, shift, alt) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
            let application = match interpret_code(code, ctrl, shift, alt) {
                Some(Command::Undo) => Some(HistoryKey::Undo),
                Some(Command::Redo) => Some(HistoryKey::Redo),
                _ => None,
            };
            let chord = chord(code, us_key(code), held(ctrl, shift, alt), false);
            assert_eq!(
                application,
                history_key(&chord),
                "{code:?} ctrl={ctrl} shift={shift} alt={alt}"
            );
        }
    }
}

/// The same holds on a layout that moves the letters: the surfaces and the root read one
/// table, so QWERTZ's Z (physical Y) is undo in all three.
#[test]
fn on_qwertz_the_surfaces_and_the_root_agree() {
    use omriss_components::HistoryKey;

    let z_key = chord(Code::KeyY, "z", Modifiers::CONTROL, false);
    assert_eq!(command_for(&z_key), Some(Command::Undo));
    assert_eq!(history_key(&z_key), Some(HistoryKey::Undo));
    let y_key = chord(Code::KeyZ, "y", Modifiers::CONTROL, false);
    assert_eq!(command_for(&y_key), Some(Command::Redo));
    assert_eq!(history_key(&y_key), Some(HistoryKey::Redo));
}

/// RFC-081 §8.3: Esc is one key and one command ("up one level"), and what it closes first
/// is decided where the keys act, by this function.
#[test]
fn esc_closes_what_is_open_before_it_goes_up() {
    assert_eq!(
        command_for_key(Command::UpOneLevel, true, true),
        Command::CloseSearch
    );
    assert_eq!(
        command_for_key(Command::UpOneLevel, false, true),
        Command::ToggleRaw
    );
    assert_eq!(
        command_for_key(Command::UpOneLevel, false, false),
        Command::UpOneLevel
    );
    for other in [Command::Save, Command::Undo, Command::OpenCard] {
        assert_eq!(command_for_key(other, true, true), other);
    }
}
