//! Right-panel rendering and editing for a focused non-Markdown (JSON)
//! node (RFC-054 §4.4–§4.7, §7.4 — `focused_content_pane.rs` dispatches
//! here instead of its Markdown body/preview/children path).
//!
//! J7a built the read half (`focused_structured_content()`, no input
//! anywhere). J7b adds the write half: a text/number input, an on/off
//! toggle, a container raw-text editor, and `DraftState` (RFC-053 §9.3)
//! blocking — apply-on-navigation, the same interaction pattern RFC-050
//! already established for Markdown's body textarea, rather than the
//! RFC-054 §4.4/§4.5 mockup's separate `[Done]` button. Consistency with
//! the one interaction pattern this app already uses everywhere else, and
//! `DraftState`'s own purpose (blocking *navigation* away from an invalid
//! draft), both point the same way: commit on blur/navigate, not on a
//! second explicit action. On/off is the one case with no natural "blur"
//! — a toggle click commits immediately, matching §4.6's mockup exactly.

use dioxus::prelude::*;
use omriss_core::{FocusedContent, ValueKind, normalize_to_lf};
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{EditorSession, StructureErrorKindCatalogKey};

use crate::draft_sync::json_edit_error_key;
use crate::field::late::Change;
use crate::field::{Caret, Slot, show_committed, show_text, use_draft_field};
use crate::field_name::FieldWords;

#[component]
pub fn StructuredFocusView(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    draft: Signal<String>,
    status: Signal<String>,
) -> Element {
    let lang = *locale.read();
    let mut raw_open = use_signal(|| false);
    let Some(content) = session.read().focused_structured_content() else {
        return rsx! {};
    };
    // The heading is the node's title as a person reads it (RFC-073 §8.6): a list
    // member's number gets its word, the document's root is "Document".
    let heading = session
        .read()
        .focused_path()
        .last()
        .map(|item| item.display_title(lang))
        .unwrap_or_default();
    // And in which language those words are (RFC-079 §8.1).
    let heading_lang = session
        .read()
        .focused_path()
        .last()
        .map_or("", |item| item.title_lang(lang));

    match content {
        FocusedContent::StructuredValue { value_kind, .. } => {
            let draft_state = session.read().structured_draft_state(&draft.read());
            let is_invalid = draft_state == omriss_core::DraftState::InvalidUncommitted;

            let do_blur = move |_: Event<FocusData>| {
                commit_value_draft(session, draft, status);
            };

            rsx! {
                h1 { class: "focus-title", lang: heading_lang, "{heading}" }
                p { class: "structured-kind-label", "{kind_label(lang, value_kind)}" }
                match value_kind {
                    ValueKind::NoValue => rsx! {
                        p {
                            class: "focused-content-empty-hint",
                            {t(lang, "focused_content.json.empty_value_hint")}
                        }
                    },
                    ValueKind::OnOff => rsx! {
                        div { class: "structured-onoff",
                            button {
                                class: if *draft.read() == "true" { "btn-onoff active" } else { "btn-onoff" },
                                onclick: move |_| commit_onoff(session, draft, status, "true"),
                                {t(lang, "focused_content.json.onoff.on")}
                            }
                            button {
                                class: if *draft.read() == "false" { "btn-onoff active" } else { "btn-onoff" },
                                onclick: move |_| commit_onoff(session, draft, status, "false"),
                                {t(lang, "focused_content.json.onoff.off")}
                            }
                        }
                    },
                    // A string is edited in a text area, so a line break in it
                    // can be shown, kept and typed (RFC-084 §10.2). It starts one
                    // line high and grows with its content: the wrapper holds a
                    // hidden copy of the text that gives the grid cell its height.
                    ValueKind::Text => rsx! {
                        // The text area and its hidden copy are the user's text and say so alike: the
                        // language chooses the font a generic family becomes, so the copy that gives
                        // the cell its height would wrap differently from the field (RFC-079 §8.1).
                        // Its name is the interface's words, so it is outside the element that says `lang=""`.
                        FieldWords { id: "name-json-value", text: kind_label(lang, value_kind).to_string() }
                        div {
                            class: "structured-value-grow",
                            lang: "",
                            "data-replicated-value": "{normalize_to_lf(&draft.read())}",
                            StringField { draft, onblur: do_blur }
                        }
                    },
                    // A number keeps its one-line field.
                    _ => rsx! {
                        FieldWords { id: "name-json-value", text: kind_label(lang, value_kind).to_string() }
                        NumberField {
                            draft,
                            is_invalid,
                            onblur: do_blur,
                        }
                        if is_invalid {
                            p { class: "structured-error", role: "alert",
                                {t(lang, value_error_key(value_kind))}
                            }
                        }
                    },
                }
            }
        }
        FocusedContent::StructuredGroup {
            child_count,
            summary,
            raw_text_available,
            ..
        } => {
            let draft_state = session.read().structured_draft_state(&draft.read());
            let is_invalid = draft_state == omriss_core::DraftState::InvalidUncommitted;
            let do_blur = move |_: Event<FocusData>| {
                commit_raw_draft(session, draft, status);
            };

            rsx! {
                h1 { class: "focus-title", lang: heading_lang, "{heading}" }
                p { class: "focused-content-empty-hint", {t(lang, "focused_content.json.group_hint")} }
                p {
                    class: "structured-item-count",
                    "{t(lang, \"focused_content.json.item_count_label\")}: {child_count}"
                }
                if *raw_open.read() {
                    FieldWords {
                        id: "name-json-value",
                        text: t(lang, "focused_content.json.raw_text_label").to_string(),
                    }
                    GroupField {
                        draft,
                        is_invalid,
                        onblur: do_blur,
                    }
                    if is_invalid {
                        p { class: "structured-error", role: "alert",
                            {t(lang, "focused_content.json.error.invalid_raw_value")}
                        }
                    }
                } else {
                    if raw_text_available && !summary.is_empty() {
                        pre { class: "structured-group-summary", lang: "", "{summary}" }
                    }
                    if raw_text_available {
                        button {
                            class: "btn-show-raw",
                            onclick: move |_| raw_open.set(true),
                            {t(lang, "focused_content.json.show_as_text")}
                        }
                    }
                }
            }
        }
        FocusedContent::MarkdownSection { .. } => rsx! {},
        FocusedContent::Unsupported { reason, .. } => rsx! {
            p { class: "focused-content-empty-hint", "{t(lang, reason.catalog_key())}" }
        },
    }
}

// The fields are components of their own so that the text each is created with is taken
// when it is created, and never again (RFC-090 §3.1).

/// A JSON string's text area.
#[component]
fn StringField(draft: Signal<String>, onblur: EventHandler<Event<FocusData>>) -> Element {
    let first = use_hook(|| draft.peek().clone());
    let field = use_draft_field(Slot::JsonText);
    rsx! {
        textarea {
            "data-focus-primary": "true",
            class: "structured-value-input",
            lang: "",
            rows: "1",
            "aria-labelledby": "name-json-value",
            "data-draft-field": "{field}",
            "data-draft-area": "true",
            "data-created-with-text": "true",
            initial_value: "{first}",
            oninput: move |ev| crate::input_ledger::received(draft, ev.value()),
            onblur: move |event| onblur.call(event),
        }
    }
}

/// A JSON number's one-line field.
#[component]
fn NumberField(
    draft: Signal<String>,
    is_invalid: bool,
    onblur: EventHandler<Event<FocusData>>,
) -> Element {
    let first = use_hook(|| draft.peek().clone());
    let field = use_draft_field(Slot::JsonNumber);
    rsx! {
        input {
            r#type: "text",
            "data-focus-primary": "true",
            class: if is_invalid { "structured-value-input invalid" } else { "structured-value-input" },
            lang: "",
            "aria-labelledby": "name-json-value",
            "aria-invalid": if is_invalid { "true" } else { "false" },
            "data-draft-field": "{field}",
            "data-draft-area": "true",
            "data-created-with-text": "true",
            initial_value: "{first}",
            oninput: move |ev| crate::input_ledger::received(draft, ev.value()),
            onblur: move |event| onblur.call(event),
        }
    }
}

/// A JSON object's or list's own text.
#[component]
fn GroupField(
    draft: Signal<String>,
    is_invalid: bool,
    onblur: EventHandler<Event<FocusData>>,
) -> Element {
    let first = use_hook(|| draft.peek().clone());
    let field = use_draft_field(Slot::JsonGroup);
    rsx! {
        textarea {
            "data-focus-primary": "true",
            class: if is_invalid { "structured-raw-editor invalid" } else { "structured-raw-editor" },
            lang: "",
            "aria-labelledby": "name-json-value",
            "aria-invalid": if is_invalid { "true" } else { "false" },
            "data-draft-field": "{field}",
            "data-draft-area": "true",
            "data-created-with-text": "true",
            initial_value: "{first}",
            oninput: move |ev| crate::input_ledger::received(draft, ev.value()),
            onblur: move |event| onblur.call(event),
        }
    }
}

/// Commits `draft` as the focused value's new text (Text/Number), no-op
/// if unchanged. Shows the freshly committed
/// `editable_text` on success (e.g. a Text draft is re-decoded through
/// the same escaping `focused_content` used to show it); leaves `draft`
/// as-is on failure so the user's invalid input stays visible to fix.
fn commit_value_draft(
    mut session: Signal<EditorSession>,
    mut draft: Signal<String>,
    mut status: Signal<String>,
) {
    if !crate::input_ledger::gate(draft, status, None) {
        return;
    }
    let d = draft.read().clone();
    if !session.read().structured_draft_differs(&d) {
        return;
    }
    let result = session.write().commit_structured_draft(&d);
    match result {
        Ok(_) => {
            let content = session.read().focused_structured_content();
            if let Some(FocusedContent::StructuredValue { editable_text, .. }) = content {
                show_committed(&mut draft, editable_text);
            }
        }
        Err(kind) => status.set(json_edit_error_key(kind).into()),
    }
}

/// On/off commits immediately on click — there is no draft to leave
/// mid-edit for a two-button toggle (RFC-054 §4.6).
fn commit_onoff(
    mut session: Signal<EditorSession>,
    mut draft: Signal<String>,
    mut status: Signal<String>,
    literal: &'static str,
) {
    // No text area here, so there is nothing to lose, but the draft is about to be replaced:
    // the same gate (it clears itself when the page holds no text area).
    if !crate::input_ledger::gate(draft, status, None) {
        return;
    }
    show_text(
        &mut draft,
        literal.to_string(),
        Caret::Moved,
        Change::commit(),
    );
    let result = session.write().commit_structured_draft(literal);
    if let Err(kind) = result {
        status.set(json_edit_error_key(kind).into());
    }
}

/// Commits `draft` as the focused container's new raw text (RFC-054
/// §7.4), no-op if unchanged. Mirrors `commit_value_draft`'s
/// refresh-on-success / preserve-on-failure shape.
fn commit_raw_draft(
    mut session: Signal<EditorSession>,
    mut draft: Signal<String>,
    mut status: Signal<String>,
) {
    if !crate::input_ledger::gate(draft, status, None) {
        return;
    }
    let d = draft.read().clone();
    if !session.read().structured_draft_differs(&d) {
        return;
    }
    let result = session.write().commit_structured_draft(&d);
    match result {
        Ok(_) => {
            let text = session.read().focused_structured_raw_text();
            if let Some(text) = text {
                show_committed(&mut draft, text);
            }
        }
        Err(kind) => status.set(json_edit_error_key(kind).into()),
    }
}

/// The word the Writing Area, and an overview card, show for what a JSON value is.
pub(crate) fn kind_label(lang: Locale, kind: ValueKind) -> &'static str {
    match kind {
        ValueKind::Text => t(lang, "focused_content.json.kind.text"),
        ValueKind::Number => t(lang, "focused_content.json.kind.number"),
        ValueKind::OnOff => t(lang, "focused_content.json.kind.onoff"),
        ValueKind::NoValue => t(lang, "focused_content.json.kind.empty"),
        // Unused by any adapter today (see omriss-core's own doc comment
        // on the variant); a container's raw text is not modeled as a
        // ValueKind at all, since it comes from StructuredGroup, not
        // StructuredValue. Falls back to the Text label rather than
        // panicking if a future adapter ever does construct one.
        ValueKind::RawText => t(lang, "focused_content.json.kind.text"),
    }
}

/// RFC-054 §10's context-specific message for a `StructuredValue` commit
/// failure, chosen with the value kind this call site actually knows —
/// more specific than `json_edit_error_key`'s generic fallback. Only
/// `Number` and `OnOff` ever reach this (`Text` always encodes
/// successfully; `NoValue` is never editable).
fn value_error_key(kind: ValueKind) -> &'static str {
    match kind {
        ValueKind::Number => "focused_content.json.error.invalid_number",
        _ => "focused_content.json.error.invalid_raw_value",
    }
}

#[cfg(test)]
mod tests;
