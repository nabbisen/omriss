//! The picture beside a button's word (RFC-080 §5.4a). The table that says which picture is on which button is
//! `omriss_ui::interface::icons`; this draws one.
//!
//! The drawing keeps the RFC's rules in one place:
//! - **inline SVG in `currentColor`**: it takes the color of the word beside it, so it follows every palette and
//!   Windows' contrast themes with nothing of its own to keep up (§5.3), and is as legible as the word is;
//! - **sized in `em`** (style sheet `.icon`): it grows with the text and the text size;
//! - **`aria-hidden`**, because the word is the name, and never focusable;
//! - **first in the button**, before the word, on the start side (the gap is a logical margin, so it is right of the
//!   picture in left-to-right text and left of it in right-to-left);
//! - **never alone**: this is drawn inside a button that also holds its word, and a source test holds every use to it.

use dioxus::prelude::*;
use omriss_ui::{Icon, VIEW_BOX};

/// The picture, or nothing when a button has none. Put it first in the button, before the word.
#[component]
pub fn IconMark(icon: Option<Icon>) -> Element {
    let Some(icon) = icon else {
        return rsx! {};
    };
    rsx! {
        svg {
            class: "icon",
            view_box: VIEW_BOX,
            "aria-hidden": "true",
            "focusable": "false",
            fill: "currentColor",
            path { d: icon.path_data() }
        }
    }
}

/// The room for a picture in a list whose rows do not all have one: the word of a row without a picture stands where
/// the word of a row with one does, so the titles of Quick Actions line up.
#[component]
pub fn IconSlot(icon: Option<Icon>) -> Element {
    rsx! {
        span { class: "icon-slot", "aria-hidden": "true",
            IconMark { icon }
        }
    }
}

#[cfg(test)]
mod tests;
