//! The overview's keys: Enter opens the selected card, Up and Down move the selection.
//! They act only when focus is the overview's own — a card, or the application root —
//! and never when it is on a button, a link, an input or a text area (RFC-087 §9.4).
//!
//! How the keys are kept to those two places: [`crate::RootKeysEndHere`].

use dioxus::prelude::*;
use keyboard_types::{Code, Modifiers};
use omriss_ui::{EditorSession, ViewMode};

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

/// The overview key a physical key is, if any. `modified` is whether Ctrl, Shift, Alt or
/// Meta is held: then it is some other shortcut, or none.
pub fn overview_key(code: Code, modified: bool) -> Option<OverviewKey> {
    if modified {
        return None;
    }
    match code {
        Code::Enter => Some(OverviewKey::Open),
        Code::ArrowUp => Some(OverviewKey::Previous),
        Code::ArrowDown => Some(OverviewKey::Next),
        _ => None,
    }
}

/// [`overview_key`] of a keyboard event.
pub(crate) fn overview_key_of(data: &KeyboardData) -> Option<OverviewKey> {
    let held = Modifiers::CONTROL | Modifiers::SHIFT | Modifiers::ALT | Modifiers::META;
    overview_key(data.code(), data.modifiers().intersects(held))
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
