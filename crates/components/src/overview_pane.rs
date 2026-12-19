//! Overview canvas: shown in the main pane when the user is in outline mode.
//! Displays the document's current-level children as clickable heading cards
//! (RFC-011) with keyboard-selected highlighting driven by `selected_card`.

use dioxus::prelude::*;
use omriss_core::StructureNodeKind;
use omriss_ui::EditorSession;
use omriss_ui::i18n::{Locale, t, t_args};

use crate::draft_sync::open_node;
use crate::focused_content_pane::structured::kind_label;
use crate::overview_keys::{OverviewKey, act_on_overview, card_key_of};

#[component]
pub fn OverviewPane(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    draft: Signal<String>,
    status: Signal<String>,
    selected_card: Signal<usize>,
) -> Element {
    let mut draft = draft;
    let mut status = status;
    let mut session = session;
    let lang = *locale.read();
    let items = session.read().current_children();
    let sel = *selected_card.read();
    // How many times Up or Down moved the highlight from a card: each is one move of the keyboard with it.
    let mut moves = use_signal(|| 0u32);

    rsx! {
        main { class: "main-pane", "aria-label": t(lang, "focused_content.title"), "data-focus-area": "writing",
            if items.is_empty() {
                p { class: "outline-empty", {t(lang, "outline.empty")} }
                p { class: "outline-hint", {t(lang, "outline.no-headings.hint")} }
            } else {
                div {
                    class: "overview-cards",
                    // The cards' own keys (RFC-087 §9.4). Like all of the overview's keys
                    // they end at `OverviewKeysEndHere`, so the root does not act again.
                    onkeydown: move |event| {
                        if let Some(key) = card_key_of(&event.data()) {
                            // Space on a card is not the page's to scroll with.
                            event.prevent_default();
                            act_on_overview(key, session, draft, status, selected_card);
                            // The keyboard goes with the highlight (RFC-081 §3.6): the card now selected takes it.
                            if matches!(key, OverviewKey::Previous | OverviewKey::Next) {
                                let next = *moves.peek() + 1;
                                moves.set(next);
                            }
                        }
                    },
                    for (idx , item) in items.iter().enumerate() {
                        {
                            let id = item.id;
                            let count = item.child_count;
                            let title = item.display_title(lang);
                            let title_lang = item.title_lang(lang);
                            // The label each format already uses (RFC-085 §3.3 item 3): "H2"
                            // for a Markdown section; for JSON, what the value is. A group or
                            // list is told apart by its item count, below.
                            let level_label = match (item.level, item.value_kind) {
                                (Some(l), _) => format!("H{}", l.as_u8()),
                                (None, Some(kind)) => kind_label(lang, kind).to_string(),
                                (None, None) => String::new(),
                            };
                            let is_markdown = item.level.is_some()
                                || item.kind == StructureNodeKind::MarkdownSection
                                || item.kind == StructureNodeKind::DocumentRoot;
                            let meta = if is_markdown && count == 1 {
                                "overview.card.subsections_one"
                            } else if is_markdown {
                                "overview.card.subsections"
                            } else if count == 1 {
                                "overview.card.items_one"
                            } else {
                                "overview.card.items"
                            };
                            let count_text = t_args(lang, meta, &[("count", &count.to_string())]);
                            let is_selected = idx == sel;
                            rsx! {
                                div {
                                    key: "{id.0}",
                                    role: "button",
                                    tabindex: if is_selected { "0" } else { "-1" },
                                    // Once for each press of Up or Down, on the card that press selected
                                    // (`focus.rs`). Not before the first: a card is not given the keyboard
                                    // for being shown.
                                    "data-focus-take": if is_selected && *moves.read() > 0 { "card-{moves}" },
                                    class: if is_selected {
                                        "overview-card overview-card--selected"
                                    } else {
                                        "overview-card"
                                    },
                                    onclick: move |_| {
                                        selected_card.set(idx);
                                        open_node(&mut session, &mut draft, &mut status, id);
                                    },
                                    div { class: "card-header",
                                        span { class: "card-level", "{level_label}" }
                                        span { class: "card-title", lang: title_lang,
                                            "{title}"
                                        }
                                    }
                                    if count > 0 {
                                        div { class: "card-meta",
                                            span { class: "count", "{count_text}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
