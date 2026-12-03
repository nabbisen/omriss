//! The overview's keys: Enter opens the selected card, Up and Down move the selection.
//! They act only when focus is the overview's own — a card, or the application root —
//! and never when it is on a button, a link, an input or a text area (RFC-087 §9.4).
//!
//! The root's `keydown` sees every key that bubbles up to it and cannot ask where it
//! came from. So the keys are stopped on the way: [`OverviewKeysEndHere`] sits between
//! the root and everything in it, and ends these three there. The root then sees them
//! only when the root itself has focus. The cards, inside, handle their own. Nothing is
//! prevented, only not passed on, so a focused control still does its own job with Enter.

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

/// Everything under the application root goes inside this, once. It ends the overview's
/// keys, so that the root's handler gets them only when they were pressed on the root.
/// The host's style sheet gives it the root's own layout (`.app-content`); it must not
/// be `display: contents`, which aborts WebKitGTK's web process when a dialog closes.
#[component]
pub fn OverviewKeysEndHere(children: Element) -> Element {
    rsx! {
        div {
            class: "app-content",
            onkeydown: move |event| {
                if overview_key_of(&event.data()).is_some() {
                    event.stop_propagation();
                }
            },
            {children}
        }
    }
}
