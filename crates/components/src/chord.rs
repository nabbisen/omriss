//! A keyboard event, as the binding table reads it (RFC-081 §8.5).
//!
//! The one place that turns what the WebView reports into an [`omriss_ui::Chord`]: the
//! printed character, the physical key, the modifiers, and whether an input method is
//! composing. Every surface that asks "which command is this?" goes through it.

use dioxus::prelude::*;
use keyboard_types::{Code, Modifiers};
use omriss_ui::Chord;

/// **The one composition guard** (RFC-081 §9.3). While an input method composes, Enter confirms the
/// conversion and Esc cancels it: the keys are the input method's, and nothing in omriss acts on them.
/// Every handler that acts on Enter or Esc in a text field asks this first, and returns if it says so
/// (`chord_of` carries the same fact into the binding table). A source test finds any handler that
/// matches Enter or Esc without it.
pub fn input_method_has_the_key(data: &KeyboardData) -> bool {
    data.is_composing()
}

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
