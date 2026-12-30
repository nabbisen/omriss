//! Focused Content Area — the right panel (RFC-050).
//!
//! This panel has one job: edit, preview, and show save status for the
//! selected content. It contains:
//!
//! - breadcrumb path + section title;
//! - the section body textarea;
//! - Preview toggle;
//! - save status feedback;
//! - read-only child section navigation links (navigation only, no structure controls).
//!
//! **Structure controls (move in/out, move up/down, join, delete, add section)
//! are NOT here.** They live in `DocumentMapPane`. Any structural operation
//! triggered here (e.g. from keyboard shortcuts) is routed through the session
//! by the parent `App`, not this component.
//!
//! Apply-on-navigation (RFC-053 DraftState): the draft is committed whenever
//! the user navigates, saves, opens preview, or the component commits via
//! blur. There is no explicit "Done" primary action.
//!
//! RFC-054 J7a/J7b: for a non-Markdown (JSON) focus, this dispatches to
//! `structured::StructuredFocusView` instead of the Markdown body/preview/
//! children rendering below, which is otherwise completely unchanged --
//! `session.read().format()` is checked once, first, before any of the
//! Markdown-only `current_snapshot()` logic runs.

pub(crate) mod structured;

use dioxus::prelude::*;
use omriss_core::DocumentFormat;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{Command, EditorSession, Spot, icon_of};

use super::draft_sync::{commit_and_resync, open_preview};
use super::{Breadcrumb, PreviewPane};
use crate::field::{Slot, use_draft_field};
use crate::field_name::{FieldHint, FieldWords};
use crate::icon::IconMark;
use structured::StructuredFocusView;

#[component]
pub fn FocusedContentPane(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    draft: Signal<String>,
    status: Signal<String>,
    preview_open: Signal<bool>,
) -> Element {
    let lang = *locale.read();
    let focus_in = crate::focus::use_focus_in(omriss_ui::Part::Writing);

    if session.read().format() != DocumentFormat::Markdown {
        return rsx! {
            main {
                class: "focused-content-pane",
                "aria-label": t(lang, "focused_content.title"),
                onfocusin: focus_in,
                Breadcrumb { session, locale, draft, status }
                crate::messages::MessageRegion {}
                StructuredFocusView { session, locale, draft, status }
            }
        };
    }

    let Some(snapshot) = session.read().current_snapshot() else {
        return rsx! {
            main {
                class: "focused-content-pane",
                "aria-label": t(lang, "focused_content.title"),
                crate::messages::MessageRegion {}
            }
        };
    };

    let local_dirty = session.read().body_draft_differs(&draft.read());

    // Commit on blur (apply-on-navigation pattern: RFC-050).
    let do_blur = move |_: Event<FocusData>| {
        commit_and_resync(&mut session, &mut draft, &mut status);
    };

    rsx! {
        main {
            class: "focused-content-pane",
            "aria-label": t(lang, "focused_content.title"),
            onfocusin: focus_in,

            Breadcrumb { session, locale, draft, status }
            // RFC-080 §15.1 item 4: what waits for the reader stands here, under the breadcrumb.
            crate::messages::MessageRegion {}

            // ── Section title ─────────────────────────────────────────────
            h1 {
                class: "focus-title",
                lang: omriss_ui::display_title_lang(lang, &snapshot.title, false),
                "{omriss_ui::display_title(lang, &snapshot.title, false)}"
                if local_dirty {
                    // Named differently from the document's "Unsaved" (RFC-059 §6.4, RFC-080 §5.4.1): this is a draft in the
                    // Writing Area that the section does not hold yet.
                    span { class: "local-dirty",
                        span { "aria-hidden": "true", " \u{25cf} " }
                        {t(lang, "marker.draft")}
                    }
                }
            }

            // ── Preview or editor ─────────────────────────────────────────
            if *preview_open.read() {
                PreviewPane {
                    session,
                    locale,
                    on_close: move |()| {
                        let mut po = preview_open;
                        po.set(false);
                    },
                }
            } else {
                // Empty section guidance
                if crate::field_name::empty_to_the_eye(&snapshot.body) && !local_dirty {
                    p {
                        class: "focused-content-empty-hint",
                        {t(lang, "focused_content.empty_section_hint")}
                    }
                }

                BodyField { locale, draft, onblur: do_blur }

                // ── Editor footer: preview toggle + save status ───────────
                div { class: "focused-content-footer",
                    button {
                        class: if *preview_open.read() { "btn-preview active" } else { "btn-preview" },
                        title: t(lang, "editor.preview"),
                        "aria-keyshortcuts": crate::shortcut_attr::keys_of(Command::TogglePreview),
                        onclick: move |_| {
                            if *preview_open.read() {
                                let mut po = preview_open;
                                po.set(false);
                            } else {
                                // Commit draft before preview (apply-on-navigation).
                                open_preview(&mut session, &mut draft, &mut status, preview_open);
                            }
                        },
                        IconMark { icon: icon_of(Spot::Command(Command::TogglePreview)) }
                        {t(lang, "editor.preview")}
                    }

                    // Save status (right-aligned via CSS flex)
                    SaveStatusLabel { session, locale, draft }
                }
            }

            // ── Read-only child navigation ────────────────────────────────
            // Children are shown as navigation links only; structure ops
            // (add, delete, rename, move) belong to the Document Map.
            if !snapshot.children.is_empty() {
                section {
                    class: "focused-content-children",
                    "aria-label": t(lang, "focus.children"),
                    for child in snapshot.children.clone() {
                        button {
                            class: "child-card",
                            lang: "",
                            key: "{child.id.0}",
                            // The card cuts a long name off; all of it is here (RFC-079 §7.2).
                            title: card_label(&child.title, child.child_count),
                            onclick: move |_| {
                                // Commit before zooming in, then open the child.
                                crate::draft_sync::open_node(
                                    &mut session,
                                    &mut draft,
                                    &mut status,
                                    child.id,
                                );
                            },
                            "{child.title}"
                            if child.child_count > 0 {
                                span { class: "count", " ({child.child_count})" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// What a child's card says, in one string.
fn card_label(title: &str, child_count: usize) -> String {
    match child_count {
        0 => title.to_string(),
        n => format!("{title} ({n})"),
    }
}

/// The section body's text area. Its own component, so that the text it is created with
/// is taken when it is created, and never again (RFC-090 §3.1).
#[component]
fn BodyField(
    locale: Signal<Locale>,
    draft: Signal<String>,
    onblur: EventHandler<Event<FocusData>>,
) -> Element {
    let lang = *locale.read();
    let first = use_hook(|| draft.peek().clone());
    let field = use_draft_field(Slot::Body);
    rsx! {
        // The field's name is the interface's words, in an element of the interface's language: the field is of no
        // known language, and an attribute of it would be spoken as such (RFC-079 §9 item 1).
        FieldWords { id: "name-body-editor", text: t(lang, "aria.editor").to_string() }
        // Beside the field, while it is empty: the words a placeholder said (RFC-079 §10).
        div { class: "body-field",
            FieldHint {
                name: "name-body-editor",
                draft,
                text: t(lang, "editor.body.hint").to_string(),
            }
        textarea {
            class: "body-editor",
            // The user's text: its language is not known (RFC-079 §8.1).
            lang: "",
            "data-draft-field": "{field}",
            "data-focus-primary": "true",
            "aria-labelledby": "name-body-editor",
            autofocus: true,
            "data-draft-area": "true",
            "data-created-with-text": "true",
            initial_value: "{first}",
            oninput: move |event| crate::input_ledger::received(draft, event.value()),
            onblur: move |event| onblur.call(event),
        }
        }
    }
}

/// The word "Saved" or "Unsaved" at the right of the editor's footer.
///
/// Its own component, so that typing renders this label and not the whole Writing Area
/// again. It is decided by `draft_sync::is_unsaved` (RFC-088 §10): the
/// word "Saved" is never shown while the document differs from the file, the box holds typing
/// that is not in the document yet, or an input in the box was lost.
#[component]
pub(crate) fn SaveStatusLabel(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    draft: Signal<String>,
) -> Element {
    let lang = *locale.read();
    // The one rule for "unsaved" (RFC-088 §10).
    let unsaved = crate::draft_sync::is_unsaved(&session, &draft);
    rsx! {
        span { class: "save-status", "aria-live": "polite",
            if unsaved {
                {t(lang, "status.unsaved")}
            } else {
                {t(lang, "status.saved")}
            }
        }
    }
}
