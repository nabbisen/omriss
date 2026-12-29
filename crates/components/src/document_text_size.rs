//! RFC-080 §11.1.2: the text size scales the root. With every length in `rem` (RFC-079 §8.2), `html`'s
//! `font-size` is the one rule, so that text, controls and spacing grow together.
//!
//! The size is **one custom property, `--root-size`**, and the style sheet's one rule reads it
//! (`html { font-size: var(--root-size, 100%) }`): the head sets it and the script changes it, and neither
//! writes `font-size` itself, which the sheet (later in the page than the head) would otherwise beat
//! (RFC-080 §13 item 5).
//!
//! * **At the start** the size is in the page's head ([`text_size_head`]), as it is parsed: a window that
//!   opens at 150 % never shows 100 % first.
//! * **When it is changed** [`DocumentTextSize`] sets it on the root element, and moves each scrolled
//!   container by the same factor, so that the reader stays at the same place in the text (§5.4.9), not at
//!   the same number of pixels from the top of text that is now larger.

use dioxus::prelude::*;
use omriss_ui::TextSize;

/// A constant: the percent is data, and reaches the script through the eval channel.
///
/// It also names the size on the root, `data-text-size="150"`: the toolbar's buttons leave only above 100 % (RFC-080 §15.2), and
/// the style sheet's rules for it wait for this attribute, so a root that never has it (before this runs, or in an engine that
/// never runs it) keeps today's toolbar.
///
/// The factor is what the root's computed size did, which holds whatever the system's own text size is.
pub const TEXT_SIZE_SCRIPT: &str = "const percent = await dioxus.recv(); \
    const root = document.documentElement; \
    const before = parseFloat(getComputedStyle(root).fontSize); \
    root.style.setProperty('--root-size', percent + '%'); \
    root.setAttribute('data-text-size', String(percent)); \
    const after = parseFloat(getComputedStyle(root).fontSize); \
    if (before > 0 && after > 0 && before !== after) { \
        const factor = after / before; \
        for (const el of document.querySelectorAll('*')) { \
            if (el.scrollTop > 0) { el.scrollTop = el.scrollTop * factor; } \
        } \
    }";

/// The `<head>` part that sets the size as the page is parsed. A style, not a script: it needs no `eval`.
/// Built only from a [`TextSize`], which is a number of the sizes offered.
pub fn text_size_head(size: TextSize) -> String {
    format!(
        "<style id=\"text-size\">:root {{ --root-size: {}%; }}</style>",
        size.percent()
    )
}

/// Keeps `<html>`'s size the one chosen.
#[component]
pub fn DocumentTextSize(size: Signal<TextSize>) -> Element {
    use_effect(move || {
        let percent = size.read().percent();
        let eval = document::eval(TEXT_SIZE_SCRIPT);
        let _ = eval.send(percent);
    });
    rsx! {}
}

#[cfg(test)]
mod tests;
