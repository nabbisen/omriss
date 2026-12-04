//! The Document Map row action menu (rename, move, join, delete).

use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{DocumentMapNode, EditorSession, node_id_from_raw};

use crate::draft_sync::Before;
use crate::structure_request::StructureRequest;

use super::draft::{commit_draft_if_dirty, sync_draft};
use super::node_tree::{capability_title, disabled_title};

#[component]
pub(super) fn NodeRowMenu(
    node: DocumentMapNode,
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    draft: Signal<String>,
    status: Signal<String>,
    mut request: Signal<Option<StructureRequest>>,
    mut menu_open_for: Signal<Option<u64>>,
) -> Element {
    let lang = *locale.read();
    let caps = node.capabilities.clone();
    let node_id = node_id_from_raw(node.id);

    rsx! {
        div {
            class: "row-menu",
            "data-focus-scope": "contain",
            "data-focus-arrows": "true",
            role: "menu",
            "aria-label": t(lang, "document_map.actions"),
            "data-row-menu-id": "{node.id}",
            tabindex: "-1",
            onclick: move |ev| ev.stop_propagation(),
            onkeydown: move |ev| {
                let activates_item = matches!(ev.key(), Key::Enter)
                    || matches!(ev.key(), Key::Character(ref ch) if ch == " ");
                if activates_item {
                    ev.stop_propagation();
                    return;
                }
                // Tab, the arrows, Home and End are the focus script's
                // (RFC-059 §12): it keeps them inside this menu. Escape closes.
                if matches!(ev.key(), Key::Escape) {
                    ev.stop_propagation();
                    ev.prevent_default();
                    menu_open_for.set(None);
                }
            },

            if !caps.can_move_up.is_hidden() {
                button {
                    class: "row-menu-item",
                    "data-focus-return": "row-actions-{node.id}",
                    role: "menuitem",
                    disabled: !caps.can_move_up.is_allowed(),
                    title: disabled_title(lang, &caps.can_move_up),
                    onclick: move |_| {
                        if !commit_draft_if_dirty(
                            &mut session.clone(),
                            &mut draft.clone(),
                            &mut status.clone(),
                        ) {
                            return;
                        }
                        let before = Before::editing(&session);
                        let _ = session.write().focus(node_id);
                        if session.write().move_focused_up().is_ok() {
                            sync_draft(&session, &mut draft.clone(), status, before);
                        }
                        menu_open_for.set(None);
                    },
                    {t(lang, "document_map.action.move_up")}
                }
            }
            if !caps.can_move_down.is_hidden() {
                button {
                    class: "row-menu-item",
                    "data-focus-return": "row-actions-{node.id}",
                    role: "menuitem",
                    disabled: !caps.can_move_down.is_allowed(),
                    title: disabled_title(lang, &caps.can_move_down),
                    onclick: move |_| {
                        if !commit_draft_if_dirty(
                            &mut session.clone(),
                            &mut draft.clone(),
                            &mut status.clone(),
                        ) {
                            return;
                        }
                        let before = Before::editing(&session);
                        let _ = session.write().focus(node_id);
                        if session.write().move_focused_down().is_ok() {
                            sync_draft(&session, &mut draft.clone(), status, before);
                        }
                        menu_open_for.set(None);
                    },
                    {t(lang, "document_map.action.move_down")}
                }
            }
            if !caps.can_move_inside_previous.is_hidden() {
                button {
                    class: "row-menu-item",
                    "data-focus-return": "row-actions-{node.id}",
                    role: "menuitem",
                    disabled: !caps.can_move_inside_previous.is_allowed(),
                    title: disabled_title(lang, &caps.can_move_inside_previous),
                    onclick: move |_| {
                        if !commit_draft_if_dirty(
                            &mut session.clone(),
                            &mut draft.clone(),
                            &mut status.clone(),
                        ) {
                            return;
                        }
                        let before = Before::editing(&session);
                        let _ = session.write().focus(node_id);
                        if session.write().demote_focused().is_ok() {
                            sync_draft(&session, &mut draft.clone(), status, before);
                        }
                        menu_open_for.set(None);
                    },
                    {t(lang, "document_map.action.move_inside_previous")}
                }
            }
            if !caps.can_move_out_one_level.is_hidden() {
                button {
                    class: "row-menu-item",
                    "data-focus-return": "row-actions-{node.id}",
                    role: "menuitem",
                    disabled: !caps.can_move_out_one_level.is_allowed(),
                    title: disabled_title(lang, &caps.can_move_out_one_level),
                    onclick: move |_| {
                        if !commit_draft_if_dirty(
                            &mut session.clone(),
                            &mut draft.clone(),
                            &mut status.clone(),
                        ) {
                            return;
                        }
                        let before = Before::editing(&session);
                        let _ = session.write().focus(node_id);
                        if session.write().promote_focused().is_ok() {
                            sync_draft(&session, &mut draft.clone(), status, before);
                        }
                        menu_open_for.set(None);
                    },
                    {t(lang, "document_map.action.move_out_one_level")}
                }
            }

            if !caps.can_rename.is_hidden() {
                button {
                    class: "row-menu-item",
                    "data-focus-return": "row-actions-{node.id}",
                    role: "menuitem",
                    disabled: !caps.can_rename.is_allowed(),
                    title: disabled_title(lang, &caps.can_rename),
                    onclick: move |_| {
                        if !commit_draft_if_dirty(
                            &mut session.clone(),
                            &mut draft.clone(),
                            &mut status.clone(),
                        ) {
                            return;
                        }
                        let before = Before::moving(&session);
                        let _ = session.write().focus(node_id);
                        sync_draft(&session, &mut draft.clone(), status, before);
                        request.set(Some(StructureRequest::Rename));
                        menu_open_for.set(None);
                    },
                    {t(lang, "document_map.action.rename")}
                }
            }
            if !caps.can_join_with_previous.is_hidden() {
                button {
                    class: "row-menu-item",
                    "data-focus-return": "row-actions-{node.id}",
                    role: "menuitem",
                    disabled: !caps.can_join_with_previous.is_allowed(),
                    title: capability_title(
                        lang,
                        &caps.can_join_with_previous,
                        "document_map.action.join_with_previous.title",
                    ),
                    "aria-label": t(lang, "document_map.action.join_with_previous.title"),
                    onclick: move |_| {
                        if !commit_draft_if_dirty(
                            &mut session.clone(),
                            &mut draft.clone(),
                            &mut status.clone(),
                        ) {
                            return;
                        }
                        let before = Before::editing(&session);
                        let _ = session.write().focus(node_id);
                        if session.write().merge_focused_up().is_ok() {
                            sync_draft(&session, &mut draft.clone(), status, before);
                        }
                        menu_open_for.set(None);
                    },
                    {t(lang, "document_map.action.join_with_previous")}
                }
            }

            if !caps.can_delete.is_hidden() {
                button {
                    class: "row-menu-item row-menu-item--danger",
                    "data-focus-return": "row-actions-{node.id}",
                    role: "menuitem",
                    disabled: !caps.can_delete.is_allowed(),
                    onclick: move |_| {
                        if !commit_draft_if_dirty(
                            &mut session.clone(),
                            &mut draft.clone(),
                            &mut status.clone(),
                        ) {
                            return;
                        }
                        let before = Before::moving(&session);
                        let _ = session.write().focus(node_id);
                        sync_draft(&session, &mut draft.clone(), status, before);
                        request.set(Some(StructureRequest::Delete));
                        menu_open_for.set(None);
                    },
                    {t(lang, "document_map.action.delete")}
                }
            }

        }
    }
}

#[cfg(test)]
mod tests;
