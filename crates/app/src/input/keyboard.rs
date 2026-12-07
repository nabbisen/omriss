//! Keys to commands (RFC-014, RFC-081 §8).
//!
//! There is no table here: the keys are rows of the binding table in `omriss-ui`, and
//! [`interpret`] only reads the event into a chord and asks it. Mode-specific meaning (Enter
//! zooms into a card in the overview and is a newline in the Writing Area) is the caller's
//! responsibility.

use dioxus::prelude::KeyboardData;
use omriss_components::chord_of;
use omriss_ui::{Command, command_for};

/// The command a keyboard event is, or `None` if it is not a recognized shortcut. Nothing
/// is recognized while an input method is composing.
pub fn interpret(data: &KeyboardData) -> Option<Command> {
    command_for(&chord_of(data))
}

#[cfg(test)]
mod tests;
