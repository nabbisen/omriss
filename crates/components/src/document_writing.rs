//! RFC-080 §5.1, §5.5, §11.2 (PR 4): the page says which font and which line spacing the writing is in.
//!
//! Two attributes on the root, `data-writing-font` and `data-line-spacing`, which the style sheet reads: the
//! Writing Area, the plain file text and the raw editors take their font from the first and their line height
//! from the second. **At the start** they are in the page's head ([`writing_head`]), so that a window never
//! shows the writing in another font first; **when changed** [`DocumentWriting`] sets them, and **the place is
//! kept** (§5.4.9, RFC-080 §13 item 6): each scrolled container goes to the same part of its text, not the same
//! number of pixels from the top of text that is now taller or shorter.

use dioxus::prelude::*;
use omriss_ui::{LineSpacing, WritingFont};

/// A constant: the two names are data, and reach the script through the eval channel, as one list.
///
/// The place of a container is how far down its text it is (`scrollTop` over `scrollHeight`), taken before the
/// change and put back after it: a line spacing of 1.5 makes the text half as tall again, and the reader is
/// still at the same line.
#[doc(hidden)]
pub const WRITING_SCRIPT: &str = "const [font, spacing] = await dioxus.recv(); \
    const root = document.documentElement; \
    const kept = []; \
    for (const el of document.querySelectorAll('*')) { \
        if (el.scrollTop > 0 && el.scrollHeight > 0) { kept.push([el, el.scrollTop, el.scrollHeight]); } \
    } \
    root.dataset.writingFont = font; \
    root.dataset.lineSpacing = spacing; \
    for (const [el, top, height] of kept) { \
        const now = el.scrollHeight; \
        if (now > 0 && now !== height) { el.scrollTop = top * now / height; } \
    }";

/// The `<head>` part that names the font and the spacing as the page is parsed. Built only from the two enums,
/// whose names are fixed words.
pub fn writing_head(font: WritingFont, spacing: LineSpacing) -> String {
    format!(
        "<script>document.documentElement.dataset.writingFont = \"{}\"; document.documentElement.dataset.lineSpacing = \"{}\";</script>",
        font.attr(),
        spacing.attr()
    )
}

/// Keeps `<html data-writing-font data-line-spacing>` the two chosen.
#[component]
pub fn DocumentWriting(font: Signal<WritingFont>, spacing: Signal<LineSpacing>) -> Element {
    use_effect(move || {
        let names = [font.read().attr(), spacing.read().attr()];
        let eval = document::eval(WRITING_SCRIPT);
        let _ = eval.send(names);
    });
    rsx! {}
}

#[cfg(test)]
mod tests;
