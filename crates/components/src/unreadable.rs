//! A file whose structure cannot be shown (RFC-085 §3.4, §7 PR 5).
//!
//! The Document Map says why it has no rows; the Writing Area, outside plain file
//! text, says the same thing — one catalog key, not a copy — and offers the way to
//! the text. It never shows an empty "Document" card or an empty view: there is
//! nothing to open but the text.

use dioxus::prelude::*;
use omriss_core::DocumentFormat;
use omriss_ui::i18n::{Locale, t, t_args};
use omriss_ui::{EditorSession, EmptyMap};

use crate::draft_sync::open_raw;

/// The sentence for a file whose structure cannot be shown. It says what
/// happened, where the text is, and what makes the structure appear; it does not
/// blame the user (RFC-080 §5.4 rule 8). The words follow the format.
pub(crate) fn unreadable_message(lang: Locale, format: DocumentFormat) -> String {
    match format {
        DocumentFormat::Json => t_args(lang, "document_map.unreadable", &[("format", "JSON")]),
        DocumentFormat::Toml => t_args(
            lang,
            "document_map.unsupported_format",
            &[("format", "TOML")],
        ),
        DocumentFormat::YamlExperimental => t_args(
            lang,
            "document_map.unsupported_format",
            &[("format", "YAML")],
        ),
        DocumentFormat::Markdown | DocumentFormat::PlainText | DocumentFormat::Unsupported => {
            t(lang, "document_map.plain_text").to_string()
        }
    }
}

/// "1,000,000": a count with its thousands separators, in the words of both locales.
pub(crate) fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The sentence for a valid file with more nodes than a structure is built for (RFC-068 §11,
/// §12.3). It states the constant, and says the text can be *viewed* in plain file text, and
/// *edited* there only when the file is under the editing limit.
pub(crate) fn too_large_message(lang: Locale, editable: bool) -> String {
    let key = if editable {
        "document_map.too_large_editable"
    } else {
        "document_map.too_large_view_only"
    };
    t_args(
        lang,
        key,
        &[("limit", &thousands(omriss_core::MAX_STRUCTURE_NODES))],
    )
}

/// The sentence for whichever reason the structure cannot be shown.
pub(crate) fn why_no_structure(lang: Locale, session: &EditorSession) -> String {
    match session.empty_map() {
        Some(EmptyMap::TooLarge) => too_large_message(lang, session.raw_editable()),
        _ => unreadable_message(lang, session.format()),
    }
}

/// The Writing Area for a file whose structure cannot be shown, when plain file
/// text is not open: the map's sentence and a button to the text.
#[component]
pub fn UnreadablePane(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    draft: Signal<String>,
    status: Signal<String>,
) -> Element {
    let lang = *locale.read();
    let message = why_no_structure(lang, &session.read());
    rsx! {
        main { class: "main-pane unreadable-pane", "aria-label": t(lang, "focused_content.title"),
            p { class: "unreadable-sentence", "{message}" }
            button {
                class: "unreadable-show-raw",
                onclick: move |_| {
                    open_raw(&mut session.clone(), &mut draft.clone(), &mut status.clone());
                },
                {t(lang, "document_map.action.show_plain_text")}
            }
        }
    }
}

#[cfg(test)]
mod tests;
