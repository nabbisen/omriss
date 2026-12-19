//! The `aria-keyshortcuts` of a control, from the one table of keys (RFC-081 §3.3a, §13 item 5).
//!
//! Every control that does what a key does says so, wherever it is, so a screen reader announces what works: not
//! only the toolbar's buttons but the map's Hide, the Preview and the others. The value is derived from the table,
//! never written by hand, and `every_control_that_has_a_key_says_it` holds the sources to it.

use omriss_ui::{Command, Platform, aria_keyshortcuts};

/// The value of `aria-keyshortcuts` for a control that does `command`: `None` when the command has no key.
pub(crate) fn keys_of(command: Command) -> Option<String> {
    aria_keyshortcuts(command, Platform::current())
}

#[cfg(test)]
mod tests;
