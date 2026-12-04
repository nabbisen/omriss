use super::*;

#[test]
fn plain_navigation_keys_map_without_modifiers() {
    assert_eq!(
        interpret_code(Code::Escape, false, false, false),
        Some(AppCommand::Escape)
    );
    assert_eq!(
        interpret_code(Code::Enter, false, false, false),
        Some(AppCommand::Enter)
    );
    assert_eq!(
        interpret_code(Code::ArrowUp, false, false, false),
        Some(AppCommand::SelectUp)
    );
    assert_eq!(
        interpret_code(Code::ArrowDown, false, false, false),
        Some(AppCommand::SelectDown)
    );
}

#[test]
fn ctrl_shortcuts_require_ctrl_and_reject_extra_modifiers() {
    assert_eq!(
        interpret_code(Code::KeyS, true, false, false),
        Some(AppCommand::Save)
    );
    // Without ctrl, a bare 'S' is a literal character, not a shortcut.
    assert_eq!(interpret_code(Code::KeyS, false, false, false), None);
    // Ctrl+Alt+S is not a defined binding.
    assert_eq!(interpret_code(Code::KeyS, true, false, true), None);
}

#[test]
fn shift_distinguishes_save_from_save_as() {
    assert_eq!(
        interpret_code(Code::KeyS, true, false, false),
        Some(AppCommand::Save)
    );
    assert_eq!(
        interpret_code(Code::KeyS, true, true, false),
        Some(AppCommand::SaveAs)
    );
}

#[test]
fn both_redo_bindings_resolve() {
    // Ctrl+Y and Ctrl+Shift+Z are both Redo.
    assert_eq!(
        interpret_code(Code::KeyY, true, false, false),
        Some(AppCommand::Redo)
    );
    assert_eq!(
        interpret_code(Code::KeyZ, true, true, false),
        Some(AppCommand::Redo)
    );
    // Ctrl+Z alone is Undo.
    assert_eq!(
        interpret_code(Code::KeyZ, true, false, false),
        Some(AppCommand::Undo)
    );
}

#[test]
fn shift_distinguishes_palette_from_preview() {
    assert_eq!(
        interpret_code(Code::KeyP, true, false, false),
        Some(AppCommand::OpenPalette)
    );
    assert_eq!(
        interpret_code(Code::KeyP, true, true, false),
        Some(AppCommand::TogglePreview)
    );
}

#[test]
fn alt_arrows_navigate_history() {
    assert_eq!(
        interpret_code(Code::ArrowLeft, false, false, true),
        Some(AppCommand::Back)
    );
    assert_eq!(
        interpret_code(Code::ArrowRight, false, false, true),
        Some(AppCommand::Forward)
    );
    // Plain arrows (no alt) are selection movement, handled elsewhere.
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
    use omriss_components::{OverviewKey, overview_key};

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
        for held in 0..8 {
            let (ctrl, shift, alt) = (held & 1 != 0, held & 2 != 0, held & 4 != 0);
            let application = match interpret_code(code, ctrl, shift, alt) {
                Some(AppCommand::Enter) => Some(OverviewKey::Open),
                Some(AppCommand::SelectUp) => Some(OverviewKey::Previous),
                Some(AppCommand::SelectDown) => Some(OverviewKey::Next),
                _ => None,
            };
            assert_eq!(
                application,
                overview_key(code, ctrl || shift || alt),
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
    use omriss_components::{HistoryKey, history_key};

    let codes = [Code::KeyZ, Code::KeyY, Code::KeyX, Code::KeyS, Code::Enter];
    for code in codes {
        for held in 0..8 {
            let (ctrl, shift, alt) = (held & 1 != 0, held & 2 != 0, held & 4 != 0);
            let application = match interpret_code(code, ctrl, shift, alt) {
                Some(AppCommand::Undo) => Some(HistoryKey::Undo),
                Some(AppCommand::Redo) => Some(HistoryKey::Redo),
                _ => None,
            };
            assert_eq!(
                application,
                history_key(code, ctrl, shift, alt),
                "{code:?} ctrl={ctrl} shift={shift} alt={alt}"
            );
        }
    }
}
