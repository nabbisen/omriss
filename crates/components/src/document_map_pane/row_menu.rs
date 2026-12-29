//! The Document Map row action menu (rename, move, join, delete).

use dioxus::prelude::*;
use omriss_core::{EditResult, NodeId, StructuralEditError};
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{
    DocumentMapNode, EditorSession, ViewMode, is_structural_refusal_key, node_id_from_raw,
    structural_refusal_key,
};

use crate::draft_sync::{Before, STALE_SECTION, commit_and_find};
use crate::icon::IconSlot;
use crate::structure_request::StructureRequest;

use super::draft::sync_draft;
use super::node_tree::{capability_title, disabled_title};

/// The first half of every row-menu action on a node (RFC-090 §9, §13.2, §14.1): commit what is
/// pending, find the section the menu was opened on, and move to it.
///
/// It stops, with the document as it is and the field showing it, when:
///
/// * the commit is refused (its words are in the status line);
/// * **the section is not there any more**: the commit's typing replaced its heading, or the
///   focus is refused. The operation would otherwise run on another section. The status says the
///   section no longer exists.
///
/// A commit that added or removed a heading *before* the section does not stop it: the section is found
/// by where its heading starts, carried across the commit, and the menu's id (an ordinal path, which now
/// names another section) is not used. Otherwise it returns what the action will have been, taken before
/// the focus moves: a move if it is refused, an edit of the structure if it is done (RFC-090 §8.1).
fn point_at_node(
    session: &mut Signal<EditorSession>,
    draft: &mut Signal<String>,
    status: &mut Signal<String>,
    node_id: NodeId,
) -> Option<(Before, Before)> {
    let node_id = commit_and_find(session, draft, status, node_id)?;
    let moving = Before::moving(session);
    let editing = Before::editing(session);
    if session.write().focus(node_id).is_err() {
        sync_draft(session, draft, *status, moving);
        status.set(STALE_SECTION.into());
        return None;
    }
    Some((moving, editing))
}

/// The one sequence of every row-menu operation on a node (RFC-090 §9, §10): [`point_at_node`], run
/// the operation, and then **show where the document is**, whether or not the operation was done.
/// Returns where the section pointed at is now, when that can be said.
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
) -> Option<NodeId> {
    let (moving, editing) = point_at_node(&mut session, &mut draft, &mut status, node_id)?;
    let pointed = match session.peek().view_mode() {
        ViewMode::Focus(id) => Some(id),
        _ => None,
    };
    let result = operation(&mut session.write());
    match result {
        Ok(done) => {
            sync_draft(&session, &mut draft, status, editing);
            if is_structural_refusal_key(&status.peek()) {
                status.set(String::new());
            }
            let start = done.section_start?;
            session.peek().node_starting_at(start)
        }
        Err(error) => {
            sync_draft(&session, &mut draft, status, moving);
            status.set(structural_refusal_key(&error).into());
            pointed
        }
    }
}

/// A row menu's Move (RFC-090 §16.5): the operation, and then the Map is told where the section went,
/// so that focus returns to **that section's** ⋯. The id the menu was opened on now names another row.
fn move_node(
    session: Signal<EditorSession>,
    draft: Signal<String>,
    status: Signal<String>,
    node_id: NodeId,
    mut moved: Signal<Option<Moved>>,
    operation: impl FnOnce(&mut EditorSession) -> Result<EditResult, StructuralEditError>,
) {
    if let Some(now) = run_on_node(session, draft, status, node_id, operation) {
        let times = moved.peek().map_or(0, |m| m.times) + 1;
        moved.set(Some(Moved { times, id: now.0 }));
    }
}

/// The last section a row menu moved, and how many moves there have been: its ⋯ asks for focus once
/// for each (`data-focus-take`, `focus.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Moved {
    pub(super) times: u64,
    pub(super) id: u64,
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
    moved: Signal<Option<Moved>>,
) -> Element {
    let lang = *locale.read();
    // Drawn from the document as it is when this renders, not as it was when the menu opened, with the
    // level changes and moves run as the whole operation, so a button that is enabled is a change that
    // is made (RFC-078 §8.3, RFC-090 §14.4). The session keeps the answer for the revision. A node that
    // is not in the document any more has no menu: it closes (RFC-078 §9.3).
    let id = node.id;
    let caps = session.read().menu_capabilities(id);
    use_effect(use_reactive((&id,), move |(id,)| {
        if session.read().menu_capabilities(id).is_none() && *menu_open_for.peek() == Some(id) {
            menu_open_for.set(None);
        }
    }));
    let Some(caps) = caps else {
        return rsx! {};
    };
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
            // A press in the menu is not a press on its row: no drag starts from it (RFC-092).
            onmousedown: move |ev| ev.stop_propagation(),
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
                    return;
                }
                // **No application key acts while the menu is open** (RFC-081 §13 item 2): F9 would hide the map under
                // it, F1 and Ctrl+, would open over it. A menu is a container with a few keys of its own, and every
                // other key stays inside it, by this one rule, so the root never hears it.
                ev.stop_propagation();
            },

            if !caps.can_move_up.is_hidden() {
                button {
                    class: "row-menu-item",
                    "data-focus-return": "row-actions-{node.id}",
                    role: "menuitem",
                    disabled: !caps.can_move_up.is_allowed(),
                    title: disabled_title(lang, &caps.can_move_up),
                    onclick: move |_| {
                        move_node(session, draft, status, node_id, moved, |s| s.move_focused_up());
                        menu_open_for.set(None);
                    },
                    IconSlot { icon: omriss_ui::icon_of(omriss_ui::Spot::MoveUp) }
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
                        move_node(session, draft, status, node_id, moved, |s| s.move_focused_down());
                        menu_open_for.set(None);
                    },
                    IconSlot { icon: omriss_ui::icon_of(omriss_ui::Spot::MoveDown) }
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
                        move_node(session, draft, status, node_id, moved, |s| s.demote_focused());
                        menu_open_for.set(None);
                    },
                    IconSlot { icon: omriss_ui::icon_of(omriss_ui::Spot::MoveInsidePrevious) }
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
                        move_node(session, draft, status, node_id, moved, |s| s.promote_focused());
                        menu_open_for.set(None);
                    },
                    IconSlot { icon: omriss_ui::icon_of(omriss_ui::Spot::MoveOutOneLevel) }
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
                    IconSlot { icon: omriss_ui::icon_of(omriss_ui::Spot::Rename) }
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
                    IconSlot { icon: omriss_ui::icon_of(omriss_ui::Spot::JoinWithPrevious) }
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
                    IconSlot { icon: omriss_ui::icon_of(omriss_ui::Spot::Delete) }
                    {t(lang, "document_map.action.delete")}
                }
            }

        }
    }
}

#[cfg(test)]
mod tests;
