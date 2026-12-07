//! The Document Map row action menu (rename, move, join, delete).

use dioxus::prelude::*;
use omriss_core::{EditResult, NodeId, StructuralEditError};
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{DocumentMapNode, EditorSession, node_id_from_raw, structural_refusal_key};

use crate::draft_sync::Before;
use crate::structure_request::StructureRequest;

use super::draft::{commit_draft_if_dirty, sync_draft};
use super::node_tree::{capability_title, disabled_title};

/// The one sequence of every row-menu operation on a node (RFC-090 §9, §10): commit what is
/// pending, focus the node, run the operation, and then **show where the document is**, whether
/// or not the operation was done.
///
/// The row menu focuses its node first. If the operation is refused the document does not
/// change, but the focus has moved, so what the field holds (the text of the section the user was
/// in) would sit under the heading of the section they pointed at, and the next typing would
/// be committed into it. So a refusal re-syncs the field to the node the session is now on, like
/// any other move to a node, and says why in the status line.
pub(super) fn run_on_node(
    mut session: Signal<EditorSession>,
    mut draft: Signal<String>,
    mut status: Signal<String>,
    node_id: NodeId,
    operation: impl FnOnce(&mut EditorSession) -> Result<EditResult, StructuralEditError>,
) {
    if !commit_draft_if_dirty(&mut session, &mut draft, &mut status) {
        return;
    }
    // What this will have been, taken before the focus moves: a move if it is refused, an edit
    // of the structure if it is done (RFC-090 §8.1).
    let moving = Before::moving(&session);
    let editing = Before::editing(&session);
    let _ = session.write().focus(node_id);
    let result = operation(&mut session.write());
    match result {
        Ok(_) => sync_draft(&session, &mut draft, status, editing),
        Err(error) => {
            sync_draft(&session, &mut draft, status, moving);
            status.set(structural_refusal_key(&error).into());
        }
    }
}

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
                        run_on_node(session, draft, status, node_id, |s| s.move_focused_up());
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
                        run_on_node(session, draft, status, node_id, |s| s.move_focused_down());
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
                        run_on_node(session, draft, status, node_id, |s| s.demote_focused());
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
                        run_on_node(session, draft, status, node_id, |s| s.promote_focused());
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
                        run_on_node(session, draft, status, node_id, |s| s.merge_focused_up());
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
