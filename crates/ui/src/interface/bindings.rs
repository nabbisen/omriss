//! The binding table: which key does which command (RFC-081 §8.5 to §8.8).
//!
//! The table is data: a command, a key and the modifiers held. A key is a **letter** or a
//! **named key**.
//!
//! * A letter matches what is *printed on the key* (`KeyboardEvent.key`, compared without
//!   case) when that is one ASCII letter. A key that prints **one ASCII character that is
//!   not a letter** (a punctuation mark, a digit) is no letter's key, and matches no
//!   letter: Ctrl+; is not Undo on Dvorak because the physical key under it is Z on a US
//!   keyboard (RFC-081 §9.1). Anything else (a Russian, Arabic or Greek letter, or a named
//!   value such as `Process`) prints no Latin letter, and matches the physical key that
//!   carries that letter on a US keyboard. So on QWERTZ the key labelled Z undoes, and on
//!   AZERTY it is the key labelled Z (physical W), and the key at physical Z, labelled
//!   W, does nothing.
//! * A named key (Esc, Enter, an arrow, the backquote) matches the physical code, until
//!   the key study decides otherwise.
//!
//! Ctrl or Meta is the primary modifier on every platform. Only its **label** changes:
//! ⌘ on macOS. Shortcuts never fire while an input method is composing: Enter and Ctrl+Z
//! belong to it then.
//!
//! What every surface asks (the application root, the document's surfaces, the toolbar)
//! is [`command_for`]; none of them has a table of its own.

use keyboard_types::Code;

use super::commands::Command;

/// What a binding is on: a letter, a printed character, or a named key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundKey {
    /// A Latin letter (lower case), matched by the character printed on the key.
    Letter(char),
    /// A key matched by its physical code.
    Named(Code),
    /// A key that prints **one ASCII character that is not a letter** (`+`, `-`, `,`, `0`): matched by the character
    /// the key prints, **with Shift ignored**, because the layout decides whether Shift is needed to print it
    /// (Arabic's `,`, the US `+`). If what is printed is not ASCII (a dead key, a non-Latin character: French's
    /// `0` prints `à`), it falls back to the physical `Code`, with Shift matched as the binding says (RFC-081
    /// §12.2). Letters keep §8.5's rule, in which Shift is part of the chord.
    Printed(char, Code),
}

/// One row of the table. The modifiers are exact: a chord with one more or one fewer held
/// is another chord. `primary` is Ctrl, or Meta (Cmd) on macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub command: Command,
    pub key: BoundKey,
    pub primary: bool,
    pub shift: bool,
    pub alt: bool,
}

const fn bind(command: Command, key: BoundKey, primary: bool, shift: bool, alt: bool) -> Binding {
    Binding {
        command,
        key,
        primary,
        shift,
        alt,
    }
}

/// Every key the application binds. A command's label is its first row.
pub const BINDINGS: &[Binding] = &[
    bind(Command::Open, BoundKey::Letter('o'), true, false, false),
    bind(Command::Save, BoundKey::Letter('s'), true, false, false),
    bind(Command::SaveAs, BoundKey::Letter('s'), true, true, false),
    bind(Command::Undo, BoundKey::Letter('z'), true, false, false),
    bind(Command::Redo, BoundKey::Letter('y'), true, false, false),
    bind(Command::Redo, BoundKey::Letter('z'), true, true, false),
    bind(
        Command::Back,
        BoundKey::Named(Code::ArrowLeft),
        false,
        false,
        true,
    ),
    bind(
        Command::Forward,
        BoundKey::Named(Code::ArrowRight),
        false,
        false,
        true,
    ),
    bind(
        Command::UpOneLevel,
        BoundKey::Named(Code::Escape),
        false,
        false,
        false,
    ),
    bind(
        Command::OpenCard,
        BoundKey::Named(Code::Enter),
        false,
        false,
        false,
    ),
    bind(
        Command::PreviousCard,
        BoundKey::Named(Code::ArrowUp),
        false,
        false,
        false,
    ),
    bind(
        Command::NextCard,
        BoundKey::Named(Code::ArrowDown),
        false,
        false,
        false,
    ),
    bind(
        Command::ToggleRaw,
        BoundKey::Named(Code::Backquote),
        true,
        false,
        false,
    ),
    bind(Command::Search, BoundKey::Letter('f'), true, false, false),
    bind(
        Command::QuickActions,
        BoundKey::Letter('p'),
        true,
        false,
        false,
    ),
    bind(
        Command::TogglePreview,
        BoundKey::Letter('p'),
        true,
        true,
        false,
    ),
    // RFC-081 §12.1: the keys the study decided.
    bind(
        Command::Help,
        BoundKey::Named(Code::F1),
        false,
        false,
        false,
    ),
    bind(
        Command::NextArea,
        BoundKey::Named(Code::F6),
        false,
        false,
        false,
    ),
    bind(
        Command::PreviousArea,
        BoundKey::Named(Code::F6),
        false,
        true,
        false,
    ),
    bind(
        Command::ToggleDocumentMap,
        BoundKey::Named(Code::F9),
        false,
        false,
        false,
    ),
    bind(
        Command::Settings,
        BoundKey::Printed(',', Code::Comma),
        true,
        false,
        false,
    ),
    // The text size: a set of three, or none (§12.1). `+` needs Shift on a US keyboard and is what prints on a
    // German one; `=` is the same key without Shift on a US keyboard.
    bind(
        Command::LargerText,
        BoundKey::Printed('+', Code::Equal),
        true,
        true,
        false,
    ),
    bind(
        Command::LargerText,
        BoundKey::Printed('=', Code::Equal),
        true,
        false,
        false,
    ),
    bind(
        Command::SmallerText,
        BoundKey::Printed('-', Code::Minus),
        true,
        false,
        false,
    ),
    bind(
        Command::NormalText,
        BoundKey::Printed('0', Code::Digit0),
        true,
        false,
        false,
    ),
];

/// A key press, as the bindings read it. The dispatchers build it from the event; the tests
/// build it from real (code, key) pairs of each layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chord {
    /// `KeyboardEvent.key`: the character the key prints with this layout, when it prints
    /// one (empty for a named key).
    pub key: String,
    /// `KeyboardEvent.code`: the physical key.
    pub code: Code,
    /// Ctrl or Meta, folded as they always were.
    pub primary: bool,
    pub shift: bool,
    pub alt: bool,
    /// An input method is composing: the key is the input method's.
    pub composing: bool,
}

/// The physical key that carries `letter` on a US keyboard.
pub const fn letter_code(letter: char) -> Option<Code> {
    Some(match letter {
        'a' => Code::KeyA,
        'b' => Code::KeyB,
        'c' => Code::KeyC,
        'd' => Code::KeyD,
        'e' => Code::KeyE,
        'f' => Code::KeyF,
        'g' => Code::KeyG,
        'h' => Code::KeyH,
        'i' => Code::KeyI,
        'j' => Code::KeyJ,
        'k' => Code::KeyK,
        'l' => Code::KeyL,
        'm' => Code::KeyM,
        'n' => Code::KeyN,
        'o' => Code::KeyO,
        'p' => Code::KeyP,
        'q' => Code::KeyQ,
        'r' => Code::KeyR,
        's' => Code::KeyS,
        't' => Code::KeyT,
        'u' => Code::KeyU,
        'v' => Code::KeyV,
        'w' => Code::KeyW,
        'x' => Code::KeyX,
        'y' => Code::KeyY,
        'z' => Code::KeyZ,
        _ => return None,
    })
}

/// Whether a chord is on this key.
fn on_key(chord: &Chord, key: BoundKey) -> bool {
    match key {
        BoundKey::Named(code) => chord.code == code,
        // The printed character; only [`command_for`] knows how Shift counts for it.
        BoundKey::Printed(..) => false,
        BoundKey::Letter(letter) => {
            let mut printed = chord.key.chars();
            match (printed.next(), printed.next()) {
                // The key prints one Latin letter: that is what it is, whatever its position.
                (Some(c), None) if c.is_ascii_alphabetic() => c.to_ascii_lowercase() == letter,
                // It prints a punctuation mark or a digit: no letter's key prints that, so it
                // is no letter's key, whatever the US keyboard has at that place (§9.1).
                (Some(c), None) if c.is_ascii() => false,
                // It prints something else (another script, a named value, nothing): the
                // letter's place on a US keyboard.
                _ => letter_code(letter) == Some(chord.code),
            }
        }
    }
}

/// The command a chord is, if any.
pub fn command_for(chord: &Chord) -> Option<Command> {
    if chord.composing {
        return None;
    }
    BINDINGS.iter().find(|b| binds(b, chord)).map(|b| b.command)
}

/// Whether the page's own meaning of the key is taken away: the keys of RFC-081 §12.1, which a WebView would
/// otherwise take for itself (F1 for help, Ctrl++ and Ctrl+0 for a zoom of the page, F6 for its address bar).
pub fn is_taken_from_the_page(command: Command) -> bool {
    matches!(
        command,
        Command::Help
            | Command::NextArea
            | Command::PreviousArea
            | Command::ToggleDocumentMap
            | Command::Settings
            | Command::LargerText
            | Command::SmallerText
            | Command::NormalText
    )
}

/// The one character `chord` prints, if it prints exactly one ASCII character.
fn printed_ascii(chord: &Chord) -> Option<char> {
    let mut printed = chord.key.chars();
    match (printed.next(), printed.next()) {
        (Some(c), None) if c.is_ascii() => Some(c),
        _ => None,
    }
}

/// Whether `chord` is `binding`: the modifiers are exact, and the key is by the rule of its kind.
fn binds(binding: &Binding, chord: &Chord) -> bool {
    if binding.primary != chord.primary || binding.alt != chord.alt {
        return false;
    }
    match binding.key {
        // §12.2: what the key prints decides, and the layout decides whether Shift prints it.
        BoundKey::Printed(wanted, code) => match printed_ascii(chord) {
            Some(c) => c == wanted,
            None => binding.shift == chord.shift && chord.code == code,
        },
        key => binding.shift == chord.shift && on_key(chord, key),
    }
}

/// The platform's way of writing the primary modifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// ⌘.
    Mac,
    /// Ctrl.
    Other,
}

impl Platform {
    /// The platform this is built for.
    pub const fn current() -> Platform {
        if cfg!(target_os = "macos") {
            Platform::Mac
        } else {
            Platform::Other
        }
    }
}

fn key_label(key: BoundKey) -> String {
    match key {
        BoundKey::Letter(c) => c.to_ascii_uppercase().to_string(),
        BoundKey::Named(Code::ArrowLeft) => "\u{2190}".into(),
        BoundKey::Named(Code::ArrowRight) => "\u{2192}".into(),
        BoundKey::Named(Code::ArrowUp) => "\u{2191}".into(),
        BoundKey::Named(Code::ArrowDown) => "\u{2193}".into(),
        BoundKey::Named(Code::Escape) => "Esc".into(),
        BoundKey::Named(Code::Enter) => "Enter".into(),
        BoundKey::Named(Code::Backquote) => "`".into(),
        BoundKey::Named(other) => format!("{other:?}"),
        BoundKey::Printed(c, _) => c.to_string(),
    }
}

/// How a binding is written: `Ctrl+Shift+S`, `⌘+S`, `Alt+←`. Derived from the table, so
/// what is shown is what works.
pub fn binding_label(binding: &Binding, platform: Platform) -> String {
    let mut parts: Vec<String> = Vec::new();
    if binding.primary {
        parts.push(
            match platform {
                Platform::Mac => "\u{2318}",
                Platform::Other => "Ctrl",
            }
            .into(),
        );
    }
    // A printed character is written as it prints (`Ctrl++`): whether Shift makes it is the layout's (§12.2).
    if binding.shift && !matches!(binding.key, BoundKey::Printed(..)) {
        parts.push("Shift".into());
    }
    if binding.alt {
        parts.push("Alt".into());
    }
    parts.push(key_label(binding.key));
    parts.join("+")
}

/// Every way of writing every key a command has, for the search of Quick Actions: `Ctrl+Y Ctrl+Shift+Z`.
pub fn all_labels(command: Command, platform: Platform) -> Vec<String> {
    BINDINGS
        .iter()
        .filter(|b| b.command == command)
        .map(|b| binding_label(b, platform))
        .collect()
}

/// The `aria-keyshortcuts` value of a command (WAI-ARIA 1.2): each key as the platform's modifier names it
/// (`Control+Shift+S`, `Meta+S`), separated by spaces. Derived from the table, so a screen reader announces
/// what works and nothing else (RFC-081 §3.3a).
pub fn aria_keyshortcuts(command: Command, platform: Platform) -> Option<String> {
    let keys: Vec<String> = BINDINGS
        .iter()
        .filter(|b| b.command == command)
        .map(|b| {
            let mut parts: Vec<String> = Vec::new();
            if b.primary {
                parts.push(
                    match platform {
                        Platform::Mac => "Meta",
                        Platform::Other => "Control",
                    }
                    .into(),
                );
            }
            if b.shift && !matches!(b.key, BoundKey::Printed(..)) {
                parts.push("Shift".into());
            }
            if b.alt {
                parts.push("Alt".into());
            }
            parts.push(match b.key {
                BoundKey::Letter(c) => c.to_ascii_uppercase().to_string(),
                BoundKey::Named(Code::Escape) => "Escape".into(),
                BoundKey::Named(Code::Backquote) => "`".into(),
                BoundKey::Named(other) => format!("{other:?}"),
                // WAI-ARIA writes the plus key as `Plus`: a bare `+` is the separator.
                BoundKey::Printed('+', _) => "Plus".into(),
                BoundKey::Printed(c, _) => c.to_string(),
            });
            parts.join("+")
        })
        .collect();
    (!keys.is_empty()).then(|| keys.join(" "))
}

/// The label of a command's first key, if it has one.
pub fn shortcut_label(command: Command, platform: Platform) -> Option<String> {
    BINDINGS
        .iter()
        .find(|b| b.command == command)
        .map(|b| binding_label(b, platform))
}

#[cfg(test)]
mod tests;
