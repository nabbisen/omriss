//! RFC-080 §5.1, §5.5, §11.2 (PR 4): the page says which font and which line spacing the writing is in.
//!
//! Two attributes on the root, `data-writing-font` and `data-line-spacing`, which the style sheet reads: the
//! Writing Area, the plain file text and the raw editors take their font from the first and their line height
//! from the second. **At the start** they are in the page's head ([`writing_head`]), so that a window never
//! shows the writing in another font first; **when changed** [`DocumentWriting`] sets them.

use dioxus::prelude::*;
use omriss_ui::{LineSpacing, WritingFont};

/// A constant: the two names are data, and reach the script through the eval channel, as one list.
const WRITING_SCRIPT: &str = "const [font, spacing] = await dioxus.recv(); \
    document.documentElement.dataset.writingFont = font; \
    document.documentElement.dataset.lineSpacing = spacing;";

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
