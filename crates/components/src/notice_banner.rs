//! A notice the user reads and dismisses (RFC-083 §10.6): near the top, in words, until dismissed.
//!
//! It does not fit RFC-071's structure notice, which is a status line driven by the document's last
//! edit and cleared by the next one: this one must stay until the user has read it, whatever they
//! do meanwhile, and there may be more than one. Each is an alert, so a screen reader announces it as
//! it appears (a live region inserted already filled is not reliably announced).

use dioxus::prelude::*;

#[component]
pub fn NoticeBanner(
    lines: Vec<String>,
    dismiss_label: String,
    on_dismiss: EventHandler<usize>,
) -> Element {
    rsx! {
        for (index, line) in lines.into_iter().enumerate() {
            div { key: "{index}", class: "settings-notice", role: "alert",
                span { class: "settings-notice-text", "{line}" }
                button {
                    class: "settings-notice-dismiss",
                    onclick: move |_| on_dismiss.call(index),
                    "{dismiss_label}"
                }
            }
        }
    }
}
