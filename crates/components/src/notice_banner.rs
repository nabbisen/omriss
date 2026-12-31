//! A notice the user reads and dismisses (RFC-083 §10.6): in words, until dismissed. Since RFC-080 §15.1 item 4 it stands in the
//! region beside the work (`messages.rs`), not under the toolbar.
//!
//! It does not fit RFC-071's structure notice, which is a status line driven by the document's last
//! edit and cleared by the next one: this one must stay until the user has read it, whatever they
//! do meanwhile, and there may be more than one. It is announced when it arrives by the announcer of `messages.rs` (RFC-080 §15.10), not
//! by its row: a row comes and goes with the view, and a live row inserted with its words is not announced alike by every engine.

use dioxus::prelude::*;
use omriss_ui::i18n::Piece;

use crate::sentence::SentenceText;

/// One notice: what makes it the same notice, and its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeLine {
    /// Names this notice, whatever else is shown with it. A click dismisses **this** key, and the
    /// row is keyed by it, so a notice that comes or goes meanwhile cannot make a click dismiss
    /// another (RFC-083 §11.4).
    pub key: String,
    /// Its words; the user's own text in it (a file's path) is a piece of its own (RFC-079 §9 item 2).
    pub text: Vec<Piece>,
}

/// One notice as a row of the region (RFC-080 §15.1 item 4): its words, and its Dismiss, which dismisses **this** notice by its key.
#[component]
pub fn NoticeRow(
    line: NoticeLine,
    dismiss_label: String,
    on_dismiss: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "settings-notice",
            span { class: "settings-notice-text",
                SentenceText { pieces: line.text.clone() }
            }
            button {
                class: "settings-notice-dismiss",
                onclick: {
                    let key = line.key.clone();
                    move |_| on_dismiss.call(key.clone())
                },
                "{dismiss_label}"
            }
        }
    }
}

#[cfg(test)]
mod tests;
