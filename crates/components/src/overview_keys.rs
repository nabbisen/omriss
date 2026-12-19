//! The overview's keys: Enter opens the selected card, Up and Down move the selection.
//! They act only when focus is the overview's own — a card, or the application root —
//! and never when it is on a button, a link, an input or a text area (RFC-087 §9.4).
//!
//! How the keys are kept to those two places: [`crate::RootKeysEndHere`].

use dioxus::prelude::*;
use omriss_ui::{Chord, Command, EditorSession, ViewMode, command_for};

use crate::chord::chord_of;
use crate::draft_sync::open_node;

/// What one of the overview's keys asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverviewKey {
    /// Enter: open the selected card.
    Open,
    /// Up: select the card before.
    Previous,
    /// Down: select the card after.
    Next,
}

/// The overview key a chord is, if any: what the binding table says (RFC-081 §8.5). With
/// Ctrl, Shift, Alt or Meta held it is some other shortcut, or none.
pub fn overview_key(chord: &Chord) -> Option<OverviewKey> {
    match command_for(chord)? {
        Command::OpenCard => Some(OverviewKey::Open),
        Command::PreviousCard => Some(OverviewKey::Previous),
        Command::NextCard => Some(OverviewKey::Next),
        _ => None,
    }
}

/// [`overview_key`] of a keyboard event.
pub(crate) fn overview_key_of(data: &KeyboardData) -> Option<OverviewKey> {
    overview_key(&chord_of(data))
}

/// The key of a card itself (RFC-081 §3.6): the overview's own, and **Space**, which does what Enter does. A card
/// is a `role="button"` and a button is pressed with Space as well as Enter; it is a `div`, so the page does not
/// press it, and this does. Space with another key held, or while an input method composes, is not it.
pub(crate) fn card_key_of(data: &KeyboardData) -> Option<OverviewKey> {
    if let Some(key) = overview_key_of(data) {
        return Some(key);
    }
    let is_space = matches!(data.key(), Key::Character(ref c) if c == " ");
    (is_space && data.modifiers().is_empty() && !data.is_composing()).then_some(OverviewKey::Open)
}

/// Does what `key` asks, while the overview is the view; otherwise nothing.
pub fn act_on_overview(
    key: OverviewKey,
    mut session: Signal<EditorSession>,
    mut draft: Signal<String>,
    mut status: Signal<String>,
    mut selected_card: Signal<usize>,
) {
    if !matches!(session.peek().view_mode(), ViewMode::Outline) {
        return;
    }
    let items = session.peek().current_children();
    let len = items.len();
    if len == 0 {
        return;
    }
    let current = *selected_card.peek();
    match key {
        OverviewKey::Open => {
            if let Some(item) = items.get(current) {
                open_node(&mut session, &mut draft, &mut status, item.id);
            }
        }
        OverviewKey::Previous => {
            selected_card.set(if current == 0 { len - 1 } else { current - 1 });
        }
        OverviewKey::Next => selected_card.set((current + 1) % len),
    }
}
