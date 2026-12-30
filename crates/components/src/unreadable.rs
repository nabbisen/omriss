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
use crate::icon::IconMark;

/// The sentence for a file whose structure cannot be shown. It says what
/// happened, where the text is, and what makes the structure appear; it does not
/// blame the user (RFC-080 §5.4 rule 8). The words follow the format.
///
/// **It promises an edit only when the view will allow one** (RFC-088 §11, RFC-068 §12.3):
/// `editable` is [`EditorSession::raw_editable`], and above the editing limit the plain
/// file text is read-only, so the sentence says the text can be viewed and is too large to
/// edit there. Each sentence that says "view and edit" has a `_view_only` twin, in both
/// locales (`view_only_tests`).
pub(crate) fn unreadable_message(lang: Locale, format: DocumentFormat, editable: bool) -> String {
    let (key, format_name) = match format {
        DocumentFormat::Json => ("document_map.unreadable", Some("JSON")),
        DocumentFormat::Toml => ("document_map.unsupported_format", Some("TOML")),
        DocumentFormat::YamlExperimental => ("document_map.unsupported_format", Some("YAML")),
        DocumentFormat::Markdown | DocumentFormat::PlainText | DocumentFormat::Unsupported => {
            ("document_map.plain_text", None)
        }
    };
    let key = if editable {
        key.to_string()
    } else {
        view_only_key(key)
    };
    match format_name {
        Some(name) => t_args(lang, &key, &[("format", name)]),
        None => t(lang, &key).to_string(),
    }
}

/// The catalog key of the sentence that says the text can only be viewed.
pub(crate) fn view_only_key(key: &str) -> String {
    format!("{key}_view_only")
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
        _ => unreadable_message(lang, session.format(), session.raw_editable()),
    }
}

/// RFC-087 §7: while the Document Map is hidden, its sentence about why there is no
/// structure moves to the plain file text view, which is where such a file opens: the same
/// function and the same catalog key. While the map is shown it says it, and this is nothing,
/// so the two are never on screen together. Nothing either for a file whose structure can be
/// shown, or that simply has nothing to list.
///
/// A component of its own, and that matters: it alone reads `map_visible`, so pressing the
/// map's button never renders the view that holds the text area (a render re-applies the box's
/// value, RFC-088).
#[component]
pub(crate) fn WhyNoStructureWhileMapHidden(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    map_visible: ReadSignal<bool>,
) -> Element {
    if *map_visible.read() {
        return rsx! {};
    }
    let lang = *locale.read();
    let session = session.read();
    if !matches!(
        session.empty_map(),
        Some(EmptyMap::Unreadable | EmptyMap::TooLarge)
    ) {
        return rsx! {};
    }
    let message = why_no_structure(lang, &session);
    rsx! {
        p { class: "unreadable-sentence raw-why", "{message}" }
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
    let focus_in = crate::focus::use_focus_in(omriss_ui::Part::Writing);
    rsx! {
        main {
            class: "main-pane unreadable-pane",
            "aria-label": t(lang, "focused_content.title"),
            "data-focus-area": "writing",
            onfocusin: focus_in,
            crate::messages::MessageRegion {}
            p { class: "unreadable-sentence", "{message}" }
            button {
                class: "unreadable-show-raw",
                "aria-keyshortcuts": crate::shortcut_attr::keys_of(omriss_ui::Command::ToggleRaw),
                onclick: move |_| {
                    open_raw(&mut session.clone(), &mut draft.clone(), &mut status.clone());
                },
                IconMark { icon: omriss_ui::icon_of(omriss_ui::Spot::Command(omriss_ui::Command::ToggleRaw)) }
                {t(lang, "document_map.action.show_plain_text")}
            }
        }
    }
}

#[cfg(test)]
mod tests;
