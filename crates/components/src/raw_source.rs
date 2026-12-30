//! Plain file text view (RFC-017/RFC-048, editable per RFC-076): transparent
//! inspection of the canonical text, the recovery path when the structure
//! projection is incomplete, and — by explicit choice — a way to edit it.
//!
//! The view always opens **read-only**. Someone who opens it to look is not one
//! keystroke from changing the file; editing starts only when they choose
//! **Edit**. While editing, the one live draft is the raw text, held in the same
//! `draft` signal the Writing Area uses, so the raw draft and a section draft
//! can never both exist (RFC-076 §3.3): the section draft is committed before
//! the view opens, and the raw draft before it closes. A raw commit replaces
//! text across the whole document and is one undo step; focus returns to the
//! outline rather than being guessed at, and the structure-change notice says
//! what changed.

use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::{Locale, t, t_args};

use crate::draft_sync::{Before, commit_and_resync, commit_or_block, sync};
use crate::field::late::Change;
use crate::field::{Caret, Slot, show_text, use_draft_field};
use crate::field_name::FieldWords;
use crate::unreadable::WhyNoStructureWhileMapHidden;

/// The editing limit in the words the notice uses: "1 MB".
pub(crate) fn editing_limit_text() -> String {
    format!(
        "{} MB",
        omriss_ui::MAX_EDITABLE_PLAIN_TEXT_BYTES / 1_000_000
    )
}

#[component]
pub fn RawSourceView(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    draft: Signal<String>,
    status: Signal<String>,
    /// Whether the Document Map is shown (RFC-087). Handed on, never read here.
    map_visible: ReadSignal<bool>,
) -> Element {
    let lang = *locale.read();
    let editing = session.read().raw_editing();
    // Above the editing limit the view is read-only, and says why (RFC-068 §12).
    let editable = session.read().raw_editable();
    // Snapshot the source once to avoid repeated borrows inside rsx!
    let source = session.read().source().to_string();
    let line_count = source.lines().count();

    let toggle_editing = move |_| {
        if !editing {
            let text = session.write().begin_raw_edit();
            // The view is read-only until now: there is no field yet.
            show_text(&mut draft.clone(), text, Caret::Moved, Change::commit());
            return;
        }
        // Commit first; a refused commit keeps the user in the editor.
        if !commit_or_block(
            &mut session.clone(),
            &mut draft.clone(),
            &mut status.clone(),
        ) {
            return;
        }
        let before = Before::moving(&session);
        session.write().end_raw_edit();
        sync(&session, &mut draft.clone(), status, before);
    };
    // Apply on blur, like every other draft (RFC-050).
    let apply = move |_: Event<FocusData>| {
        commit_and_resync(
            &mut session.clone(),
            &mut draft.clone(),
            &mut status.clone(),
        );
    };

    let focus_in = crate::focus::use_focus_in(omriss_ui::Part::Writing);
    rsx! {
        main { class: "main-pane raw-source", "aria-label": t(lang, "focused_content.title"), onfocusin: focus_in,
            crate::messages::MessageRegion {}
            div { class: "raw-toolbar",
                h2 { {t(lang, "raw.title")} }
                if editable {
                    button {
                        class: "raw-edit-toggle",
                        onclick: toggle_editing,
                        if editing {
                            {t(lang, "raw.stop_editing")}
                        } else {
                            {t(lang, "raw.edit")}
                        }
                    }
                }
                span { class: "raw-meta hint-text",
                    "{line_count} lines"
                }
            }
            WhyNoStructureWhileMapHidden { session, locale, map_visible }
            p {
                class: "raw-notice hint-text",
                "aria-live": "polite",
                if editing {
                    {t(lang, "raw.editing_notice")}
                } else if editable {
                    {t(lang, "raw.readonly_notice")}
                } else {
                    // In place of Edit: why there is none, and that the file is not changed.
                    {t_args(lang, "raw.too_large_to_edit", &[("limit", &editing_limit_text())])}
                }
            }
            if editing {
                RawField { locale, draft, onblur: apply }
            } else {
                pre {
                    class: "raw-pre",
                    // Focusable, so a keyboard user can scroll the source, and
                    // the view's primary surface (RFC-059 §12.3). role="region"
                    // + label so screen readers can browse it.
                    role: "region",
                    tabindex: "0",
                    "data-focus-primary": "true",
                    "aria-label": t(lang, "raw.source_label"),
                    code { class: "raw-code", lang: "", {source} }
                }
            }
        }
    }
}

/// The plain file text's text area, created with the draft of that moment (RFC-090 §3.1).
#[component]
fn RawField(
    locale: Signal<Locale>,
    draft: Signal<String>,
    onblur: EventHandler<Event<FocusData>>,
) -> Element {
    let lang = *locale.read();
    let first = use_hook(|| draft.peek().clone());
    let field = use_draft_field(Slot::Raw);
    rsx! {
        FieldWords { id: "name-raw-editor", text: t(lang, "raw.editor_label").to_string() }
        textarea {
            class: "raw-editor",
            lang: "",
            "data-draft-field": "{field}",
            "data-focus-primary": "true",
            "aria-labelledby": "name-raw-editor",
            spellcheck: "false",
            autofocus: true,
            "data-draft-area": "true",
            "data-created-with-text": "true",
            initial_value: "{first}",
            oninput: move |event| crate::input_ledger::received(draft, event.value()),
            onblur: move |event| onblur.call(event),
        }
    }
}
