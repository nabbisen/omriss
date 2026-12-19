//! What the page's `<head>` is given (`Config::with_custom_head`), in one place.
//!
//! * the page's first name (`STARTUP_HEAD`, RFC-060 §11 item 2);
//! * the engine's own undo turned off from the first keystroke (`NO_ENGINE_HISTORY_HEAD`, 0.18.0 D.1);
//! * the colors the window opens in (`colors_head`, RFC-080 §11.1.4);
//! * the text size the window opens at (`text_size_head`, RFC-080 §11.1.2);
//! * **no DNS lookup without a click** (RFC-064 §9f.3): [`NO_DNS_PREFETCH_HEAD`].
//!
//! The last is the web platform's switch for DNS prefetching, which a browser does for the hosts of the
//! links on a page. A link in a preview names a host the reader has not chosen to contact, and the
//! lookup alone tells that host's resolver which document is open. Links stay links (§9d.3): a click is
//! the reader's own act. **Not claimed:** a WebView2 preconnect on hover or pointer-down cannot be seen
//! by DevTools or by a log server, so this tag is not said to prevent it.

/// `x-dns-prefetch-control: off`, as the `<meta>` form the platform reads from the head.
pub const NO_DNS_PREFETCH_HEAD: &str =
    r#"<meta http-equiv="x-dns-prefetch-control" content="off">"#;

/// The whole head the page is given. `text_size` is the one the window opens at (RFC-080 §11.1.2), as a
/// style, so that it is never shown at another size first.
pub fn page_head(
    text_size: omriss_ui::TextSize,
    colors: omriss_ui::Colors,
    font: omriss_ui::WritingFont,
    spacing: omriss_ui::LineSpacing,
) -> String {
    format!(
        "{}{}{}{}{}{}",
        NO_DNS_PREFETCH_HEAD,
        omriss_components::STARTUP_HEAD,
        omriss_components::NO_ENGINE_HISTORY_HEAD,
        omriss_components::text_size_head(text_size),
        omriss_components::colors_head(colors),
        omriss_components::writing_head(font, spacing)
    )
}

#[cfg(test)]
mod tests;
