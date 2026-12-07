//! A keyboard event, as the binding table reads it (RFC-081 §8.5).
//!
//! The one place that turns what the WebView reports into an [`omriss_ui::Chord`]: the
//! printed character, the physical key, the modifiers, and whether an input method is
//! composing. Every surface that asks "which command is this?" goes through it.

use dioxus::prelude::*;
use keyboard_types::{Code, Modifiers};
use omriss_ui::Chord;

/// The chord of a keyboard event.
pub fn chord_of(data: &KeyboardData) -> Chord {
    let key = match data.key() {
        Key::Character(printed) => printed,
        _ => String::new(),
    };
    chord(data.code(), &key, data.modifiers(), data.is_composing())
}

/// The chord of a physical key, the character it printed and the modifiers held. Ctrl and
/// Meta are one: the primary modifier, on every platform, as they always were.
pub fn chord(code: Code, printed: &str, held: Modifiers, composing: bool) -> Chord {
    Chord {
        key: printed.to_string(),
        code,
        primary: held.intersects(Modifiers::CONTROL | Modifiers::META),
        shift: held.contains(Modifiers::SHIFT),
        alt: held.contains(Modifiers::ALT),
        composing,
    }
}
