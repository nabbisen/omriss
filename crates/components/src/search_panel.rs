//! Search panel overlay (RFC-021): whole-document or current-section search
//! with section-grouped results and one-click focus navigation.

use crate::field_name::FieldWords;
use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{EditorSession, SearchMatch, SearchMatchKind};

#[component]
pub fn SearchPanel(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    on_close: EventHandler<()>,
    on_navigate: EventHandler<omriss_core::NodeId>,
    /// The host's, so that it outlives the panel: reopening shows the last query, run
    /// against whatever document is open then (RFC-080 §5.4 rule 9).
    query: Signal<String>,
) -> Element {
    let lang = *locale.read();
    let mut whole_doc = use_signal(|| true);

    // Derive results from query + scope.
    let results: Vec<SearchMatch> = {
        let q = query.read().clone();
        let wd = *whole_doc.read();
        let sess = session.read();
        if wd {
            sess.search_document(&q)
        } else {
            sess.search_section(&q)
        }
    };

    rsx! {
        div {
            class: "search-overlay",
            "data-focus-scope": "contain",
            role: "search",
            "aria-label": t(lang, "search.title"),
            div { class: "search-header",
                h2 { {t(lang, "search.title")} }
                button {
                    class: "search-close",
                    // Esc closes the panel from anywhere (`command_for_key`): it is "up one level"'s key.
                    "aria-keyshortcuts": crate::shortcut_attr::keys_of(omriss_ui::Command::UpOneLevel),
                    onclick: move |_| on_close.call(()),
                    "aria-label": t(lang, "search.close"),
                    "\u{00D7}"
                }
            }
            div { class: "search-controls",
                SearchField { locale, query }
                div { class: "search-scope",
                    label {
                        input {
                            r#type: "radio",
                            name: "scope",
                            checked: *whole_doc.read(),
                            onchange: move |_| whole_doc.set(true),
                        }
                        {t(lang, "search.scope.document")}
                    }
                    label {
                        input {
                            r#type: "radio",
                            name: "scope",
                            checked: !*whole_doc.read(),
                            onchange: move |_| whole_doc.set(false),
                        }
                        {t(lang, "search.scope.section")}
                    }
                }
            }
            div { class: "search-results",
                "aria-live": "polite",
                if query.read().trim().is_empty() {
                    // No query entered yet — show nothing.
                } else if results.is_empty() {
                    p { class: "search-empty hint-text", {t(lang, "search.no_results")} }
                } else {
                    p { class: "search-count hint-text",
                        "{results.len()} {t(lang, \"search.results\")}"
                    }
                    SearchResultList {
                        results: results.clone(),
                        session,
                        locale,
                        on_navigate,
                        on_close,
                    }
                }
            }
        }
    }
}

/// The search field, created with the last query (RFC-090 §3.1).
#[component]
fn SearchField(locale: Signal<Locale>, query: Signal<String>) -> Element {
    let lang = *locale.read();
    let first = use_hook(|| query.peek().clone());
    rsx! {
        FieldWords { id: "name-search-input", text: t(lang, "search.title").to_string(), shown: true }
        input {
            class: "search-input",
            lang: "",
            r#type: "search",
            "aria-labelledby": "name-search-input",
            autofocus: true,
            "data-created-with-text": "true",
            initial_value: "{first}",
            oninput: move |evt| query.set(evt.value()),
        }
    }
}

/// The results of a search, one button each: the word for what matched (a title
/// says "Heading" or "Key"; text says nothing), the path, and a preview. A result
/// opens its node; a title result opens it with no offset inside any text. One made
/// from a text the session no longer holds does nothing (0.18.0 D.2).
#[component]
pub fn SearchResultList(
    results: Vec<SearchMatch>,
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    on_navigate: EventHandler<omriss_core::NodeId>,
    on_close: EventHandler<()>,
) -> Element {
    let lang = *locale.read();
    rsx! {
        for (idx , result) in results.iter().enumerate() {
            {
                let path_labels: Vec<(String, &'static str)> = result
                    .path
                    .iter()
                    .map(|p| (p.display_title(lang), p.title_lang(lang)))
                    .collect();
                let preview = result.preview.clone();
                let chosen = result.clone();
                let kind_word = match result.kind {
                    SearchMatchKind::Heading => Some(t(lang, "search.kind.heading")),
                    SearchMatchKind::Key => Some(t(lang, "search.kind.key")),
                    SearchMatchKind::Text => None,
                };
                rsx! {
                    button {
                        class: "search-result",
                        // Two results can start at the same place (a key and its value):
                        // the position in the list is the identity.
                        key: "{idx}",
                        onclick: move |_| {
                            let Some(node_id) = session.peek().result_node(&chosen) else {
                                return;
                            };
                            on_navigate.call(node_id);
                            on_close.call(());
                        },
                        span { class: "result-path hint-text",
                            if let Some(word) = kind_word {
                                span { class: "result-kind", "{word}" }
                                " "
                            }
                            // Each title in its own language (RFC-079 §8.1): the user's, or "Item 3".
                            for (at , (label , label_lang)) in path_labels.iter().enumerate() {
                                if at > 0 {
                                    " › "
                                }
                                span { lang: *label_lang, "{label}" }
                            }
                        }
                        span { class: "result-preview", lang: "", "{preview}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
