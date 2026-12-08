//! The Document Map row action menu (rename, move, join, delete).

use dioxus::prelude::*;
use omriss_core::{EditResult, NodeId, StructuralEditError};
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{
    DocumentMapNode, EditorSession, is_structural_refusal_key, node_id_from_raw,
    structural_refusal_key,
};

use crate::draft_sync::Before;
use crate::structure_request::StructureRequest;

use super::draft::{commit_draft_if_dirty, sync_draft};
use super::node_tree::{capability_title, disabled_title};

/// The headings of the document as the Document Map shows them: each one's id and title, in order.
/// What a menu was opened on is a place in this; if it is not the same after a commit, the menu's id
/// may name another section (ids are ordinal paths).
fn outline_shape(session: &Signal<EditorSession>) -> Vec<(u64, String)> {
    fn walk(node: &DocumentMapNode, out: &mut Vec<(u64, String)>) {
        out.push((node.id, node.title.clone()));
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(&session.peek().document_map_nodes(), &mut out);
    out
}

/// What the status line says when the section a menu was opened on is not there any more.
const STALE: &str = "error.struct.stale_node";

/// The first half of every row-menu action on a node (RFC-090 §9, §13.2, §13.3): commit what is
/// pending, check that the menu still points at the section it was opened on, and move to it.
///
/// It stops, with the document as it is and the field showing it, when:
///
/// * the commit is refused (its words are in the status line);
/// * **the commit changed the outline** (a heading was typed in the text): the ids of the menu are
///   ordinal paths and may now name another section, so nothing is done to it;
/// * **the focus is refused**: the section is gone. The operation would otherwise run on the section
///   the user was reading.
///
/// In the last two the status says the section no longer exists, and the field is shown again for
/// where the session is. Otherwise it returns what the action will have been, taken before the focus
/// moves: a move if it is refused, an edit of the structure if it is done (RFC-090 §8.1).
fn point_at_node(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
    node_id: NodeId,
) -> Option<(Before, Before)> {
    let shape = outline_shape(session);
    if !commit_draft_if_dirty(session, draft, status) {
        return None;
    }
    if outline_shape(session) != shape {
        sync_draft(session, draft, *status, Before::editing(session));
        status.set(STALE.into());
        return None;
    }
    let moving = Before::moving(session);
    let editing = Before::editing(session);
    if session.write().focus(node_id).is_err() {
        sync_draft(session, draft, *status, moving);
        status.set(STALE.into());
        return None;
    }
    Some((moving, editing))
}

/// The one sequence of every row-menu operation on a node (RFC-090 §9, §10): [`point_at_node`], run
/// the operation, and then **show where the document is**, whether or not the operation was done.
///
/// The row menu focuses its node first. If the operation is refused the document does not
/// change, but the focus has moved, so what the field holds (the text of the section the user was
/// in) would sit under the heading of the section they pointed at, and the next typing would
/// be committed into it. So a refusal re-syncs the field to the node the session is now on, like
/// any other move to a node, and says why in the status line. A done operation clears the words
/// of an earlier refusal (§13.6): they were about something that did not happen.
pub(crate) fn run_on_node(
    mut session: Signal<EditorSession>,
    mut draft: Signal<String>,
    mut status: Signal<String>,
    node_id: NodeId,
    operation: impl FnOnce(&mut EditorSession) -> Result<EditResult, StructuralEditError>,
) {
    let Some((moving, editing)) = point_at_node(&mut session, &mut draft, &mut status, node_id)
    else {
        return;
    };
    let result = operation(&mut session.write());
    match result {
        Ok(_) => {
            sync_draft(&session, &mut draft, status, editing);
            if is_structural_refusal_key(&status.peek()) {
                status.set(String::new());
            }
        }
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
    // Drawn from the document as it is when this renders, not as it was when the menu opened, with the
    // two level changes run as the whole operation, so a button that is enabled is a change that is
    // made (RFC-078 §8.3, RFC-090 §14.4). The session keeps the answer for the revision.
    let caps = session
        .read()
        .exact_capabilities(node.id)
        .unwrap_or_else(|| node.capabilities.clone());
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
                        // The same first half as every other action: a rename of the wrong section
                        // is not offered (RFC-090 §13.2).
                        let Some((moving, _)) =
                            point_at_node(&mut session.clone(), &mut draft.clone(), &mut status.clone(), node_id)
                        else {
                            menu_open_for.set(None);
                            return;
                        };
                        sync_draft(&session, &mut draft.clone(), status, moving);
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
                        let Some((moving, _)) =
                            point_at_node(&mut session.clone(), &mut draft.clone(), &mut status.clone(), node_id)
                        else {
                            menu_open_for.set(None);
                            return;
                        };
                        sync_draft(&session, &mut draft.clone(), status, moving);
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
