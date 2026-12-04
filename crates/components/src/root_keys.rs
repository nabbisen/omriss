//! The keys that act only from certain places end here on their way to the root.
//!
//! The root's `keydown` sees every key that bubbles up to it and cannot ask where it
//! came from. So everything under the root sits inside [`RootKeysEndHere`]:
//!
//! * the overview's Enter, Up and Down (RFC-087 §9.4): the cards, inside, handle their
//!   own. Nothing is prevented, so a focused control still does its own job with Enter.
//! * undo and redo (0.18.0 D.1): the document's surfaces, inside, handle their own. A
//!   history key that gets this far came from somewhere else, and does nothing at all.
//!
//! The root then sees these keys only when the root itself has focus.

use dioxus::prelude::*;

use crate::history_keys::history_key_of;
use crate::overview_keys::overview_key_of;

/// Everything under the application root goes inside this, once. The host's style sheet
/// gives it the root's own layout (`.app-content`); it must not be `display: contents`,
/// which aborts WebKitGTK's web process when a dialog closes.
#[component]
pub fn RootKeysEndHere(children: Element) -> Element {
    rsx! {
        div {
            class: "app-content",
            onkeydown: move |event| {
                if overview_key_of(&event.data()).is_some() {
                    event.stop_propagation();
                } else if history_key_of(&event.data()).is_some() {
                    event.prevent_default();
                    event.stop_propagation();
                }
            },
            {children}
        }
    }
}
