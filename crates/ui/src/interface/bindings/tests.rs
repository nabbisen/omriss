use super::*;

/// A key press on layout `layout`: the (code, key) pairs below are what a browser reports.
fn press(code: Code, key: &str, primary: bool, shift: bool, alt: bool) -> Chord {
    Chord {
        key: key.to_string(),
        code,
        primary,
        shift,
        alt,
        composing: false,
    }
}

fn ctrl(code: Code, key: &str) -> Option<Command> {
    command_for(&press(code, key, true, false, false))
}

fn ctrl_shift(code: Code, key: &str) -> Option<Command> {
    command_for(&press(code, key, true, true, false))
}

// ── The bindings, as they were: QWERTY is byte-for-byte what `interpret_code` did ─────

/// The function this table replaced (crates/app/src/input/keyboard.rs, 0.18.1), kept here
/// as the oracle for the claim that no key is added, removed or moved.
fn old_interpret_code(code: Code, ctrl: bool, shift: bool, alt: bool) -> Option<Command> {
    match code {
        Code::KeyO if ctrl && !shift && !alt => Some(Command::Open),
        Code::KeyS if ctrl && !shift && !alt => Some(Command::Save),
        Code::KeyS if ctrl && shift && !alt => Some(Command::SaveAs),
        Code::KeyZ if ctrl && !shift && !alt => Some(Command::Undo),
        Code::KeyY if ctrl && !shift && !alt => Some(Command::Redo),
        Code::KeyZ if ctrl && shift && !alt => Some(Command::Redo),
        Code::ArrowLeft if alt && !ctrl && !shift => Some(Command::Back),
        Code::ArrowRight if alt && !ctrl && !shift => Some(Command::Forward),
        Code::Escape if !ctrl && !shift && !alt => Some(Command::UpOneLevel),
        Code::Enter if !ctrl && !shift && !alt => Some(Command::OpenCard),
        Code::ArrowUp if !ctrl && !shift && !alt => Some(Command::PreviousCard),
        Code::ArrowDown if !ctrl && !shift && !alt => Some(Command::NextCard),
        Code::Backquote if ctrl && !shift && !alt => Some(Command::ToggleRaw),
        Code::KeyF if ctrl && !shift && !alt => Some(Command::Search),
        Code::KeyP if ctrl && !shift && !alt => Some(Command::QuickActions),
        Code::KeyP if ctrl && shift && !alt => Some(Command::TogglePreview),
        _ => None,
    }
}

/// The keys the study decided (RFC-081 §12.1), as the oracle for what the table gained, on a US keyboard.
fn added_since_the_slice(code: Code, ctrl: bool, shift: bool, alt: bool) -> Option<Command> {
    match code {
        Code::F1 if !ctrl && !shift && !alt => Some(Command::Help),
        Code::F6 if !ctrl && !shift && !alt => Some(Command::NextArea),
        Code::F6 if !ctrl && shift && !alt => Some(Command::PreviousArea),
        Code::F9 if !ctrl && !shift && !alt => Some(Command::ToggleDocumentMap),
        Code::Comma if ctrl && !shift && !alt => Some(Command::Settings),
        Code::Equal if ctrl && !alt => Some(Command::LargerText),
        Code::Minus if ctrl && !shift && !alt => Some(Command::SmallerText),
        Code::Digit0 if ctrl && !shift && !alt => Some(Command::NormalText),
        _ => None,
    }
}

/// What a US keyboard prints for a code: the letters, lower case (with Shift held a browser
/// reports the capital: the table compares without case), and the backquote.
fn us_key(code: Code, shifted: bool) -> String {
    for letter in 'a'..='z' {
        if letter_code(letter) == Some(code) {
            return if shifted {
                letter.to_ascii_uppercase().to_string()
            } else {
                letter.to_string()
            };
        }
    }
    match code {
        Code::Backquote => if shifted { "~" } else { "`" }.to_string(),
        _ => String::new(),
    }
}

const ALL_THE_CODES: &[Code] = &[
    Code::KeyA,
    Code::KeyB,
    Code::KeyC,
    Code::KeyD,
    Code::KeyE,
    Code::KeyF,
    Code::KeyG,
    Code::KeyH,
    Code::KeyI,
    Code::KeyJ,
    Code::KeyK,
    Code::KeyL,
    Code::KeyM,
    Code::KeyN,
    Code::KeyO,
    Code::KeyP,
    Code::KeyQ,
    Code::KeyR,
    Code::KeyS,
    Code::KeyT,
    Code::KeyU,
    Code::KeyV,
    Code::KeyW,
    Code::KeyX,
    Code::KeyY,
    Code::KeyZ,
    Code::Digit0,
    Code::Digit1,
    Code::Digit9,
    Code::Backquote,
    Code::Minus,
    Code::Equal,
    Code::BracketLeft,
    Code::Slash,
    Code::Backslash,
    Code::Escape,
    Code::Enter,
    Code::NumpadEnter,
    Code::Space,
    Code::Tab,
    Code::Backspace,
    Code::Delete,
    Code::Home,
    Code::End,
    Code::PageUp,
    Code::PageDown,
    Code::ArrowLeft,
    Code::ArrowRight,
    Code::ArrowUp,
    Code::ArrowDown,
    Code::F1,
    Code::F5,
    Code::F12,
];

/// The constraint of the slice: every (code, modifiers) the old function accepted still
/// does the same, and every one it did not is still nothing, on a US keyboard.
#[test]
fn on_qwerty_every_key_does_what_it_did() {
    let mut accepted = 0;
    for &code in ALL_THE_CODES {
        for held in 0..8 {
            let (p, s, a) = (held & 1 != 0, held & 2 != 0, held & 4 != 0);
            let chord = press(code, &us_key(code, s), p, s, a);
            let old = old_interpret_code(code, p, s, a);
            // The keys RFC-081 §12.1 added are the only difference: every key the old function took still does what
            // it did, and everything else is still nothing.
            let new = added_since_the_slice(code, p, s, a);
            assert_eq!(
                command_for(&chord),
                old.or(new),
                "{code:?} ctrl={p} shift={s} alt={a}"
            );
            assert!(old.is_none() || new.is_none(), "{code:?}: a key moved");
            accepted += old.is_some() as usize;
        }
    }
    // The sixteen bindings of 0.18.1, not one more.
    assert_eq!(accepted, 16);
}

// ── One layout at a time, with the pairs a browser reports ──────────────────────────────

#[test]
fn qwertz_the_key_labelled_z_undoes_and_the_one_labelled_y_redoes() {
    // German: the physical Y position prints Z, and the Z position prints Y.
    assert_eq!(ctrl(Code::KeyY, "z"), Some(Command::Undo));
    assert_eq!(ctrl(Code::KeyZ, "y"), Some(Command::Redo));
    assert_eq!(ctrl_shift(Code::KeyY, "Z"), Some(Command::Redo));
    // Nothing is left on the QWERTY meaning of the two positions.
    assert_ne!(ctrl(Code::KeyZ, "y"), Some(Command::Undo));
    assert_ne!(ctrl(Code::KeyY, "z"), Some(Command::Redo));
}

#[test]
fn azerty_the_key_labelled_z_undoes_and_physical_z_labelled_w_does_nothing() {
    // French: physical W prints Z; physical Z prints W; physical A prints Q; Q prints A.
    assert_eq!(ctrl(Code::KeyW, "z"), Some(Command::Undo));
    assert_eq!(ctrl(Code::KeyZ, "w"), None);
    assert_eq!(ctrl(Code::KeyQ, "a"), None);
    assert_eq!(ctrl(Code::KeyA, "q"), None);
    // Ctrl+S is the key labelled S, where it is.
    assert_eq!(ctrl(Code::KeyS, "s"), Some(Command::Save));
    // And the key labelled P, Ctrl+Shift+P, the preview.
    assert_eq!(ctrl_shift(Code::KeyP, "P"), Some(Command::TogglePreview));
}

#[test]
fn jis_the_japanese_keyboard_keeps_its_letters_and_its_named_keys() {
    // The letters are where a US keyboard has them; the backquote's key is elsewhere
    // (Shift+@ on JIS, physical BracketLeft-ish), and named keys keep matching the code.
    assert_eq!(ctrl(Code::KeyZ, "z"), Some(Command::Undo));
    assert_eq!(ctrl(Code::KeyY, "y"), Some(Command::Redo));
    assert_eq!(ctrl(Code::KeyS, "s"), Some(Command::Save));
    assert_eq!(ctrl(Code::KeyP, "p"), Some(Command::QuickActions));
    assert_eq!(ctrl(Code::Backquote, "`"), Some(Command::ToggleRaw));
    assert_eq!(
        command_for(&press(Code::Escape, "", false, false, false)),
        Some(Command::UpOneLevel)
    );
}

#[test]
fn russian_and_arabic_fall_back_to_the_physical_key() {
    // The key prints no Latin letter: the physical key that carries the letter is used.
    for (code, key, expected) in [
        (Code::KeyZ, "я", Command::Undo),
        (Code::KeyY, "н", Command::Redo),
        (Code::KeyS, "ы", Command::Save),
        (Code::KeyZ, "ئ", Command::Undo),
        (Code::KeyS, "س", Command::Save),
    ] {
        assert_eq!(ctrl(code, key), Some(expected), "{code:?} {key}");
    }
    assert_eq!(ctrl(Code::KeyQ, "й"), None);
}

#[test]
fn dvorak_follows_the_printed_letter_too() {
    // Dvorak: Z is on the physical Slash key, S on Semicolon, O on KeyS; the letter on the
    // physical KeyZ position prints a semicolon.
    assert_eq!(ctrl(Code::Slash, "z"), Some(Command::Undo));
    assert_eq!(ctrl(Code::Semicolon, "s"), Some(Command::Save));
    assert_eq!(ctrl(Code::KeyS, "o"), Some(Command::Open));
    // A key that prints a punctuation mark is no letter's key (RFC-081 §9.1): Ctrl+; is nothing,
    // although a US keyboard has Z at that place.
    assert_eq!(ctrl(Code::KeyZ, ";"), None);
    // The position that is Save on QWERTY prints O, so it is Open, never Save.
    assert_ne!(ctrl(Code::KeyS, "o"), Some(Command::Save));
}

#[test]
fn a_capital_is_the_same_letter() {
    // Caps Lock, or Shift: the key prints Z.
    assert_eq!(ctrl(Code::KeyZ, "Z"), Some(Command::Undo));
    assert_eq!(ctrl_shift(Code::KeyS, "S"), Some(Command::SaveAs));
}

#[test]
fn named_keys_keep_matching_the_code_whatever_the_layout() {
    for key in ["", "Escape", "ж"] {
        assert_eq!(
            command_for(&press(Code::Escape, key, false, false, false)),
            Some(Command::UpOneLevel)
        );
    }
    assert_eq!(
        command_for(&press(Code::ArrowLeft, "", false, false, true)),
        Some(Command::Back)
    );
}

// ── Composition (RFC-081 §8.7) ──────────────────────────────────────────────────────────

#[test]
fn no_shortcut_fires_while_an_input_method_is_composing() {
    for (code, key, p, s, a) in [
        (Code::KeyZ, "z", true, false, false),
        (Code::KeyS, "s", true, false, false),
        (Code::KeyS, "S", true, true, false),
        (Code::Enter, "", false, false, false),
        (Code::Escape, "", false, false, false),
        (Code::ArrowDown, "", false, false, false),
        (Code::ArrowLeft, "", false, false, true),
    ] {
        let mut chord = press(code, key, p, s, a);
        assert!(command_for(&chord).is_some(), "{code:?} is a shortcut");
        chord.composing = true;
        assert_eq!(command_for(&chord), None, "{code:?} while composing");
    }
}

// ── The table itself ────────────────────────────────────────────────────────────────────

#[test]
fn no_two_rows_are_the_same_chord() {
    for (i, a) in BINDINGS.iter().enumerate() {
        for b in &BINDINGS[i + 1..] {
            assert!(
                (a.key, a.primary, a.shift, a.alt) != (b.key, b.primary, b.shift, b.alt),
                "{:?} and {:?} are one chord",
                a.command,
                b.command
            );
        }
    }
}

#[test]
fn a_letter_is_a_lower_case_latin_letter_with_a_place_on_a_us_keyboard() {
    for b in BINDINGS {
        if let BoundKey::Letter(c) = b.key {
            assert!(c.is_ascii_lowercase(), "{:?}", b.command);
            assert!(letter_code(c).is_some(), "{:?}", b.command);
        }
    }
}

#[test]
fn a_command_shows_a_key_exactly_when_it_has_one() {
    // A command shows a key exactly when the table has a row for it: every one that
    // has a row shows it, and none shows one it does not have.
    for cmd in Command::ALL {
        let has_row = BINDINGS.iter().any(|b| b.command == *cmd);
        assert_eq!(
            has_row,
            shortcut_label(*cmd, Platform::Other).is_some(),
            "{cmd:?}"
        );
    }
}

// ── Labels (RFC-081 §8.8) ───────────────────────────────────────────────────────────────

/// The strings the registry had written by hand (0.18.1): derived labels equal them, so no
/// label changed on Windows and Linux.
#[test]
fn derived_labels_are_the_ones_that_were_written_by_hand() {
    for (command, label) in [
        (Command::Open, "Ctrl+O"),
        (Command::Save, "Ctrl+S"),
        (Command::SaveAs, "Ctrl+Shift+S"),
        (Command::Undo, "Ctrl+Z"),
        (Command::Redo, "Ctrl+Y"),
        (Command::Back, "Alt+\u{2190}"),
        (Command::Forward, "Alt+\u{2192}"),
        (Command::UpOneLevel, "Esc"),
        (Command::ToggleRaw, "Ctrl+`"),
        (Command::TogglePreview, "Ctrl+Shift+P"),
        (Command::Search, "Ctrl+F"),
        (Command::QuickActions, "Ctrl+P"),
        (Command::Help, "F1"),
        (Command::NextArea, "F6"),
        (Command::ToggleDocumentMap, "F9"),
        (Command::Settings, "Ctrl+,"),
        (Command::LargerText, "Ctrl++"),
        (Command::SmallerText, "Ctrl+-"),
        (Command::NormalText, "Ctrl+0"),
    ] {
        assert_eq!(
            shortcut_label(command, Platform::Other).as_deref(),
            Some(label)
        );
    }
    for command in [
        Command::New,
        Command::DocumentStatistics,
        Command::GoToToolbar,
        Command::GoToMap,
        Command::GoToWriting,
    ] {
        assert_eq!(
            shortcut_label(command, Platform::Other),
            None,
            "{command:?}"
        );
    }
}

#[test]
fn on_macos_the_primary_modifier_is_written_cmd() {
    assert_eq!(
        shortcut_label(Command::Save, Platform::Mac).as_deref(),
        Some("\u{2318}+S")
    );
    assert_eq!(
        shortcut_label(Command::SaveAs, Platform::Mac).as_deref(),
        Some("\u{2318}+Shift+S")
    );
    // Only that: Alt and Esc are written as they were.
    assert_eq!(
        shortcut_label(Command::Back, Platform::Mac).as_deref(),
        Some("Alt+\u{2190}")
    );
    assert_eq!(
        shortcut_label(Command::UpOneLevel, Platform::Mac).as_deref(),
        Some("Esc")
    );
}

// ── The keyboard reference cannot drift (RFC-081 §8.9) ──────────────────────────────────

/// The keys of every row of the "Keys" tables in `docs/src/keyboard-reference.md`, as the
/// page writes them: `**Enter**` is `Enter`, `**↑** / **↓**` is two keys.
fn documented_keys() -> Vec<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/src/keyboard-reference.md");
    let text = std::fs::read_to_string(path)
        .expect("the keyboard reference")
        .replace("\r\n", "\n");
    let mut keys = Vec::new();
    let mut in_keys_table = false;
    for line in text.lines() {
        if !line.starts_with('|') {
            in_keys_table = false;
            continue;
        }
        let first = line
            .trim_matches('|')
            .split('|')
            .next()
            .unwrap_or("")
            .trim();
        if first == "Keys" {
            in_keys_table = true;
            continue;
        }
        if !in_keys_table || first.starts_with("---") {
            continue;
        }
        for key in first.replace("**", "").replace("\\`", "`").split(" / ") {
            keys.push(key.trim().to_string());
        }
    }
    keys
}

/// Every key of the table is on the page, and every key on the page is in the table. Keys and
/// commands, not wording (RFC-080's vocabulary audit owns that).
#[test]
fn the_keyboard_reference_lists_exactly_the_keys_the_table_binds() {
    let mut in_the_table: Vec<String> = BINDINGS
        .iter()
        .map(|b| binding_label(b, Platform::Other))
        .collect();
    let mut on_the_page = documented_keys();
    in_the_table.sort();
    on_the_page.sort();
    assert_eq!(
        on_the_page, in_the_table,
        "docs/src/keyboard-reference.md and the binding table disagree"
    );
}

/// Each documented key is described by the command the table gives it: the row's action
/// names that command in the words the registry's title does, or its own.
#[test]
fn each_documented_key_is_on_a_row_about_its_command() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/src/keyboard-reference.md");
    let text = std::fs::read_to_string(path)
        .expect("the keyboard reference")
        .replace("\r\n", "\n");
    let words = |command: Command| -> &'static [&'static str] {
        match command {
            Command::Open => &["Open"],
            Command::Save => &["Save"],
            Command::SaveAs => &["Save As"],
            Command::Undo => &["Undo"],
            Command::Redo => &["Redo"],
            Command::Back => &["Back"],
            Command::Forward => &["Forward"],
            Command::UpOneLevel => &["up one level"],
            Command::OpenCard => &["Open the selected heading"],
            Command::PreviousCard | Command::NextCard => &["Move selection"],
            Command::ToggleRaw => &["plain file text"],
            Command::Search => &["search panel"],
            Command::QuickActions => &["Quick Actions"],
            Command::TogglePreview => &["preview"],
            Command::ToggleDocumentMap => &["Document Map"],
            Command::Settings => &["Settings"],
            Command::Help => &["Help"],
            Command::NextArea => &["Next area"],
            Command::PreviousArea => &["Previous area"],
            Command::LargerText => &["Larger text"],
            Command::SmallerText => &["Smaller text"],
            Command::NormalText => &["Normal text size"],
            Command::New
            | Command::DocumentStatistics
            | Command::OpenRecent
            | Command::KeyboardShortcuts
            | Command::GoToToolbar
            | Command::GoToMap
            | Command::GoToWriting
            | Command::CloseSearch => &[],
        }
    };
    for binding in BINDINGS {
        let label = binding_label(binding, Platform::Other);
        let row = text
            .lines()
            .filter(|l| l.starts_with('|'))
            .find(|l| {
                let first = l.trim_matches('|').split('|').next().unwrap_or("");
                first
                    .replace("**", "")
                    .replace("\\`", "`")
                    .split(" / ")
                    .any(|k| k.trim() == label)
            })
            .unwrap_or_else(|| panic!("{label} is not on the page"));
        let row = row.to_lowercase();
        assert!(
            words(binding.command)
                .iter()
                .all(|w| row.contains(&w.to_lowercase())),
            "{label} ({:?}) is on a row that does not say so: {row}",
            binding.command
        );
    }
}

// ── A key that prints a punctuation mark or a digit has no letter binding (RFC-081 §9.1) ──

/// The defect: on Dvorak the physical keys that carry letters of a US keyboard print punctuation
/// (`;` where Z is, `,` where W is, `.` where E is, `'` where Q is), and the old rule fell back to the
/// physical code for them: Ctrl+; undid, and on Colemak and Workman a punctuation key opened Quick Actions.
#[test]
fn a_key_that_prints_one_ascii_character_that_is_not_a_letter_binds_no_letter() {
    for printed in [
        ";", ",", ".", "'", "/", "-", "=", "[", "]", "\\", "`", "0", "1", "9", " ",
    ] {
        for &code in ALL_THE_CODES {
            for (p, s) in [(true, false), (true, true)] {
                let command = command_for(&press(code, printed, p, s, false));
                let is_a_named_key_binding = matches!((code, p, s), (Code::Backquote, true, false));
                // The keys of §12.2 are *bound to what they print*, which is the opposite of a letter's place.
                let is_a_printed_binding = matches!(
                    (printed, command),
                    (",", Some(Command::Settings))
                        | ("-", Some(Command::SmallerText))
                        | ("=", Some(Command::LargerText))
                        | ("0", Some(Command::NormalText))
                );
                assert!(
                    command.is_none() || is_a_named_key_binding || is_a_printed_binding,
                    "Ctrl{} {printed:?} at {code:?} is {command:?}",
                    if s { "+Shift" } else { "" }
                );
            }
        }
    }
}

#[test]
fn colemak_and_workman_punctuation_keys_do_not_open_quick_actions() {
    // Colemak: the physical P key prints `;`; Workman prints `;` there too. Before, Ctrl+; was Ctrl+P.
    assert_eq!(ctrl(Code::KeyP, ";"), None);
    assert_eq!(ctrl_shift(Code::KeyP, ":"), None);
    // The letter that is printed there still works where it is.
    assert_eq!(ctrl(Code::Semicolon, "p"), Some(Command::QuickActions));
}

#[test]
fn a_key_that_prints_something_else_still_falls_back_to_the_physical_key() {
    // Another script, a named value, a dead key, an empty string: the letter's place on a US keyboard.
    for printed in ["я", "ж", "ع", "Process", "Dead", "Unidentified", "", "ß"] {
        assert_eq!(
            ctrl(Code::KeyZ, printed),
            Some(Command::Undo),
            "{printed:?}"
        );
    }
}

// ── RFC-081 §12.2: a key that prints a character other than a letter is matched by what it prints ──

/// One key event on a layout: the physical key, what it prints, and whether Shift was held.
fn on(code: Code, key: &str, shift: bool) -> Option<Command> {
    command_for(&press(code, key, true, shift, false))
}

/// The five layouts the study measured (Windows runner, 2026-12-19), as the events they report. The keys of the text
/// size, and Ctrl+, reach on all five, by what they print, with Shift ignored.
#[test]
fn the_text_size_and_settings_keys_reach_on_the_five_layouts() {
    use Command::{LargerText, NormalText, Settings, SmallerText};
    // US QWERTY: `+` is Shift+=, `=` is the same key.
    assert_eq!(on(Code::Equal, "+", true), Some(LargerText));
    assert_eq!(on(Code::Equal, "=", false), Some(LargerText));
    assert_eq!(on(Code::Minus, "-", false), Some(SmallerText));
    assert_eq!(on(Code::Digit0, "0", false), Some(NormalText));
    assert_eq!(on(Code::Comma, ",", false), Some(Settings));
    // German QWERTZ: `+` is its own key (no Shift), `-` is where a US keyboard has `/`.
    assert_eq!(on(Code::BracketRight, "+", false), Some(LargerText));
    assert_eq!(on(Code::Slash, "-", false), Some(SmallerText));
    assert_eq!(on(Code::Digit0, "0", false), Some(NormalText));
    assert_eq!(on(Code::Comma, ",", false), Some(Settings));
    // French AZERTY: `=` and `-` print unshifted; the 0 key prints `à` (not ASCII), so it is the physical 0 key; `,` is on M.
    assert_eq!(on(Code::Equal, "=", false), Some(LargerText));
    assert_eq!(on(Code::Equal, "+", true), Some(LargerText));
    assert_eq!(on(Code::Digit6, "-", false), Some(SmallerText));
    assert_eq!(on(Code::Digit0, "\u{e0}", false), Some(NormalText));
    assert_eq!(on(Code::KeyM, ",", false), Some(Settings));
    // JIS: `+` is Shift+; and `-` is the key left of ^.
    assert_eq!(on(Code::Semicolon, "+", true), Some(LargerText));
    assert_eq!(on(Code::Minus, "-", false), Some(SmallerText));
    assert_eq!(on(Code::Digit0, "0", false), Some(NormalText));
    assert_eq!(on(Code::Comma, ",", false), Some(Settings));
    // Arabic: `,` needs Shift there, and the digit key prints a non-ASCII digit: the physical 0 key.
    assert_eq!(on(Code::Comma, ",", true), Some(Settings));
    assert_eq!(on(Code::Digit0, "\u{660}", false), Some(NormalText));
    assert_eq!(on(Code::Minus, "-", false), Some(SmallerText));
    assert_eq!(on(Code::Equal, "=", false), Some(LargerText));
}

/// The rule's other half: a key that prints another character at a place the table knows is not that key. Ctrl+1 is
/// not Ctrl+0, and the French `à` key is the 0 key only because it prints a non-ASCII character.
#[test]
fn what_a_key_prints_decides_where_it_prints_ascii() {
    assert_eq!(
        on(Code::Digit0, "1", false),
        None,
        "a 0 key that prints 1 is not Normal text size"
    );
    assert_eq!(
        on(Code::Minus, "_", true),
        None,
        "an underscore is not a minus"
    );
    assert_eq!(
        on(Code::KeyA, "-", false),
        Some(Command::SmallerText),
        "the printed minus, wherever it is"
    );
    // Not ASCII and not the physical key: nothing.
    assert_eq!(on(Code::KeyQ, "\u{e0}", false), None);
}

/// Shift is ignored for what prints, but another modifier is not.
#[test]
fn a_printed_key_needs_exactly_ctrl_and_nothing_else() {
    assert_eq!(
        command_for(&press(Code::Minus, "-", false, false, false)),
        None
    );
    assert_eq!(
        command_for(&press(Code::Minus, "-", true, false, true)),
        None,
        "Ctrl+Alt+- is not it"
    );
}

/// §12.1: the label of each is the key as it prints, and a screen reader's name for the plus is `Plus`.
#[test]
fn the_printed_keys_are_written_as_they_print() {
    let labels = |c| all_labels(c, Platform::Other);
    assert_eq!(labels(Command::LargerText), ["Ctrl++", "Ctrl+="]);
    assert_eq!(labels(Command::SmallerText), ["Ctrl+-"]);
    assert_eq!(labels(Command::NormalText), ["Ctrl+0"]);
    assert_eq!(labels(Command::Settings), ["Ctrl+,"]);
    assert_eq!(
        aria_keyshortcuts(Command::LargerText, Platform::Other).as_deref(),
        Some("Control+Plus Control+=")
    );
}

/// §12.2: when the printed key is not ASCII, the physical key decides and Shift counts as the table writes it: the
/// French 0 key is Ctrl+0, and Ctrl+Shift on that key is not.
#[test]
fn a_key_that_prints_no_ascii_is_the_physical_key_with_shift_as_written() {
    assert_eq!(on(Code::Digit0, "\u{e0}", false), Some(Command::NormalText));
    assert_eq!(
        on(Code::Digit0, "\u{e0}", true),
        None,
        "Shift is as written: the table has none"
    );
    assert_eq!(
        on(Code::Digit1, "\u{e0}", false),
        None,
        "another physical key"
    );
    // A dead key prints nothing by itself.
    assert_eq!(on(Code::Digit0, "Dead", false), Some(Command::NormalText));
}

/// The keys a WebView would take for itself (F1, F6, a page zoom) are taken from the page; the others are left alone.
#[test]
fn the_keys_of_the_study_are_taken_from_the_page_and_the_old_ones_are_not() {
    use crate::is_taken_from_the_page as taken;
    for command in [
        Command::Help,
        Command::NextArea,
        Command::PreviousArea,
        Command::ToggleDocumentMap,
        Command::Settings,
        Command::LargerText,
        Command::SmallerText,
        Command::NormalText,
    ] {
        assert!(taken(command), "{command:?}");
    }
    // The keys of before are not changed by this: their defaults were never prevented here.
    for command in [
        Command::Open,
        Command::Save,
        Command::Undo,
        Command::Search,
        Command::QuickActions,
    ] {
        assert!(!taken(command), "{command:?}");
    }
    // Every command that is on an F key or on the sign keys is one of them, so a new binding cannot be forgotten.
    for binding in BINDINGS {
        let on_a_function_key =
            matches!(binding.key, BoundKey::Named(Code::F1 | Code::F6 | Code::F9));
        let on_a_sign = matches!(binding.key, BoundKey::Printed(..));
        if on_a_function_key || on_a_sign {
            assert!(
                taken(binding.command),
                "{:?} is bound to a key the page has its own meaning for",
                binding.command
            );
        }
    }
}

/// The five-layouts test above names the commands it sends; a binding on a printed sign that it does not send is a
/// key no layout has been tried for (RFC-081 §12.2: unit tests cover the five layouts for every bound key).
#[test]
fn the_five_layouts_are_tried_for_every_binding_on_a_printed_sign() {
    let tried = [
        Command::LargerText,
        Command::SmallerText,
        Command::NormalText,
        Command::Settings,
    ];
    for binding in BINDINGS {
        if matches!(binding.key, BoundKey::Printed(..)) {
            assert!(
                tried.contains(&binding.command),
                "{:?} is bound to a printed sign and the five layouts are not tried for it",
                binding.command
            );
        }
    }
}

/// F1, F6 and F9 are physical keys: whatever a layout, or an input language, makes of the rest of the keyboard, they
/// are the same event (the study saw them the same on all five). With Ctrl, Alt or the wrong Shift they are nothing.
#[test]
fn the_function_keys_are_the_same_on_every_layout_and_nothing_with_another_modifier() {
    for (code, shift, command) in [
        (Code::F1, false, Command::Help),
        (Code::F6, false, Command::NextArea),
        (Code::F6, true, Command::PreviousArea),
        (Code::F9, false, Command::ToggleDocumentMap),
    ] {
        for printed in ["F1", "F6", "F9", "Unidentified"] {
            assert_eq!(
                command_for(&press(code, printed, false, shift, false)),
                Some(command),
                "{code:?} shift={shift} prints {printed}"
            );
        }
        assert_eq!(
            command_for(&press(code, "", true, shift, false)),
            None,
            "{code:?} with Ctrl"
        );
        assert_eq!(
            command_for(&press(code, "", false, shift, true)),
            None,
            "{code:?} with Alt"
        );
    }
    assert_eq!(
        command_for(&press(Code::F9, "F9", false, true, false)),
        None
    );
    assert_eq!(
        command_for(&press(Code::F1, "F1", false, true, false)),
        None
    );
}

/// RFC-081 §14: a key the GUI harness injects is a key the application never binds. The late-typing build
/// (`scripts/gui/build-late-typing.sh`) writes its keys in one place, `e.key !== 'F13'`; each is read from there, so a
/// new binding on one of them, or a harness key moved onto a bound one, is a red test and not a wrong gate.
#[test]
fn the_keys_the_harness_injects_are_not_in_the_binding_table() {
    use std::str::FromStr;
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/gui/build-late-typing.sh");
    let text = std::fs::read_to_string(&script).expect("the late-typing build is in the tree");
    let mut late = Vec::new();
    for part in text.split("e.key !== '").skip(1) {
        let name = part.split('\'').next().unwrap();
        late.push(Code::from_str(name).unwrap_or_else(|_| panic!("{name} is not a key")));
    }
    assert_eq!(
        late,
        [Code::F13, Code::F14],
        "the keys the late-typing build injects"
    );
    for code in late {
        let bound: Vec<_> = BINDINGS
            .iter()
            .filter(|b| matches!(b.key, BoundKey::Named(c) | BoundKey::Printed(_, c) if c == code))
            .collect();
        assert!(bound.is_empty(), "{code:?} is bound: {bound:?}");
        // Not as a chord either, with any modifiers.
        for (primary, shift, alt) in [
            (false, false, false),
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ] {
            assert_eq!(
                command_for(&press(code, &format!("{code:?}"), primary, shift, alt)),
                None,
                "{code:?} does something"
            );
        }
    }
}
