//! Document Map panel — the single structure-organization surface (RFC-049).
//!
//! All structural editing actions (add, rename, move, join, delete) live here.
//! The right-side `FocusedContentPane` contains none of them.
//!
//! ## Reactive design
//!
//! `session` is subscribed in a `use_effect`. The effect pushes two derived
//! local signals: `item_tree` (for `ItemTreeView`) and `map_root_sig` (the
//! `DocumentMapNode` tree for row-menu rendering), and only when the structure
//! changed. Inside the effect every read of a signal it also writes is a
//! `peek()`: a `read()` there subscribes the effect to its own writes and it
//! never stops (RFC-086). `settle_tests` pins that no pane keeps
//! working once it has settled.

mod create_buttons;
mod draft;
mod drag_window;
mod map_drop;
mod node_tree;
mod outside_press;
pub(crate) mod row_menu;

use dioxus::prelude::*;
use dioxus_swdir_tree::item_tree::node::NodeId as SwNodeId;
use dioxus_swdir_tree::{ItemTree, ItemTreeEvent, SelectionMode};
use omriss_core::DocumentFormat;
use omriss_ui::i18n::{Locale, t};
use omriss_ui::{
    DocumentMapNode, EditorSession, EmptyMap, ViewMode, document_map_title_key, node_id_from_raw,
};

use crate::document_narrow::PanelClose;
use crate::draft_sync::{open_node_at, open_raw};
use crate::icon::IconMark;
use crate::structure_request::StructureRequest;
use crate::unreadable::{too_large_message, unreadable_message};
use create_buttons::SelectedSectionCreateButtons;
use draft::{commit_draft_if_dirty, sync_draft};
use node_tree::{
    collect_ancestors, find_node, icon_class, index_nodes, same_structure, to_item_node,
};
use row_menu::NodeRowMenu;

#[component]
pub fn DocumentMapPane(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    draft: Signal<String>,
    status: Signal<String>,
    mut request: Signal<Option<StructureRequest>>,
    /// Whether the map is shown (RFC-087). Hidden, it renders only the strip at the left
    /// edge that brings it back (§8.2): no landmark for a screen reader to find, and
    /// nothing of the map. The component stays mounted, so the tree comes back as it was
    /// left, with the same branches open.
    visible: bool,
    /// The one way to hide and to show; the shell remembers the choice.
    on_toggle: EventHandler<()>,
    /// Set by the strip: the user asked for the map, so it takes focus as it appears
    /// (§8.5). Showing it any other way leaves focus where it is. Cleared on hiding.
    mut focus_claim: Signal<bool>,
    /// RFC-080 §15.1 item 3: the window is narrow, and the map is a panel over the Writing Area (`visible` is then whether the panel
    /// is open). The strip opens it, with its own Close, Esc, a click outside it or opening a section closes it, and the keyboard
    /// goes in on opening and comes back (the shell decides where, from `PanelClose`).
    #[props(default)]
    narrow: bool,
    /// Counts the times the strip is to take the keyboard (a panel opened from it was closed by Close, F9 or Esc).
    #[props(default)]
    strip_take: u32,
    /// The strip was pressed in a narrow window: open the panel from it.
    #[props(default)]
    on_open_from_strip: EventHandler<()>,
    /// The panel is to close, and why.
    #[props(default)]
    on_close_panel: EventHandler<PanelClose>,
) -> Element {
    let lang = *locale.read();

    // Local signals — component body reads only these, never `session` directly.
    let mut item_tree = use_signal(|| ItemTree::new().with_display(|s: &String| s.clone()));
    let mut map_root_sig: Signal<Option<DocumentMapNode>> = use_signal(|| None);
    let mut menu_open_for: Signal<Option<u64>> = use_signal(|| None);
    let mut menu_node_sig: Signal<Option<DocumentMapNode>> = use_signal(|| None);
    // The section a row menu last moved (§16.5), and the one whose branch is still to be opened.
    let moved: Signal<Option<row_menu::Moved>> = use_signal(|| None);
    let mut revealed: Signal<u64> = use_signal(|| 0);
    let mut is_raw_sig = use_signal(|| false);
    // A drag of a section, if one is on (RFC-092). Nothing in a render reads it but `look`, so a map that is not being
    // dragged renders as it did; the zones of the rows exist only while it is on.
    let drag: Signal<Option<map_drop::Drag>> = use_signal(|| None);
    let look = use_memo(move || map_drop::Drag::look(drag.read().as_ref()));
    drag_window::use_drag_window(drag, status);
    // A press anywhere outside the panel and its strip closes it, while no drag is on (§15.1 item 3).
    outside_press::use_outside_press(drag, on_close_panel);
    // The opening whose branch has been expanded: once each (0.18.0 D.3).
    let mut opening_shown: Signal<Option<u64>> = use_signal(|| None);
    // RFC-054 J3F-IMPL-001: the top-level "+ Add section" button below is a
    // panel-level control, not a row action -- it is not driven by
    // `NodeCapabilities` at all (the root's own capabilities are always
    // `hidden()`, for every format, so there is nothing on the root node to
    // gate it with). Structural add/rename/move/delete has no committed plan
    // for any format but Markdown (RFC-054 §13 Phase 4 is out of scope for
    // JSON entirely; TOML/YAML remain unimplemented), so gate on format
    // directly rather than inventing a new capability semantic for one button.
    //
    // J3F2-IMPL-001 (`.git-exclude/reviewed/008-rfc-054-j3f-impl-001-gate-creation-strip.md`):
    // defaulting to `Markdown` here meant the button rendered for one
    // frame on *any* format, JSON included, before the `use_effect` below
    // corrected it -- failing open on a control whose whole purpose is
    // preventing a Markdown heading from being spliced into a JSON file.
    // `None` fails closed instead: the gate below is `== Some(Markdown)`,
    // so the button stays hidden until the effect confirms the format
    // really is Markdown, never the reverse.
    let mut format_sig: Signal<Option<DocumentFormat>> = use_signal(|| None);

    // `session` is subscribed here only. Dioxus 0.7 tracks an effect's
    // dependencies by what it *reads*, and a `read()` of a signal the effect
    // also writes subscribes it to its own writes: each run queues the next, and
    // the map re-renders forever (RFC-086 L1; this comment used to claim the
    // opposite). So every read of `item_tree` and of the other local signals in
    // this effect is a `peek()`, and `settle_tests` fails if one comes
    // back.
    use_effect(move || {
        let root_node = session.read().document_map_nodes();
        let view = session.read().view_mode();
        let is_raw = session.read().is_raw();
        let format = session.read().format();
        let opening = session.read().opening();

        // A row menu is for the section it was opened on: opening it moves the session there. When the
        // session's focus leaves that section, by Back, a breadcrumb, a card or a search result, the
        // menu closes: left open on B while the user goes to A, its actions would run with a stale
        // idea of where they are (RFC-090 §13.4). The reads are `peek`s: this runs on the session.
        let focused = match view {
            ViewMode::Focus(id) => Some(id.0),
            _ => None,
        };
        let open = *menu_open_for.peek();
        if open.is_some() && open != focused {
            menu_open_for.set(None);
            menu_node_sig.set(None);
        }

        // The item tree and the row menus' tree are rebuilt only when the
        // structure changed. A focus change alters only which row is selected
        // (`is_selected`, which nothing in the map reads), and the tree below
        // follows that through `on_selected` (RFC-086 L3).
        let structure_changed = !map_root_sig
            .peek()
            .as_ref()
            .is_some_and(|old| same_structure(old, &root_node));
        if structure_changed {
            item_tree.write().set_tree(to_item_node(&root_node));
        }

        // The root itself is never rendered as a row (the caller renders
        // `root.children`), but `set_tree` starts every node collapsed
        // (`is_expanded: false`), including the root -- so its children stay
        // invisible until something expands it. Focusing a node expands its
        // ancestors (root among them), but a document with nothing focused (a
        // file opened in plain file text, say, or the whole-document view)
        // never takes that path and would render an empty Document Map despite
        // a correctly computed, non-empty structure -- found live, not by a unit
        // test. Expand the root unconditionally so top-level rows are visible
        // on open regardless of format or focus state.
        let root_sw_id = SwNodeId(root_node.id);
        if item_tree.peek().is_expanded(root_sw_id) == Some(false) {
            item_tree.write().on_toggled(root_sw_id);
        }

        if let ViewMode::Focus(focused_id) = view {
            let focused_sw = SwNodeId(focused_id.0);

            // Keep the current editor focus visible in the map, including
            // focus changes initiated from breadcrumbs, child links, or search.
            let mut ancestors: Vec<SwNodeId> = Vec::new();
            collect_ancestors(&root_node, focused_sw, &mut ancestors);
            // ancestors is bottom-up (child before parent); reverse to expand
            // outermost first so each level becomes visible.
            ancestors.reverse();
            for id in ancestors {
                if item_tree.peek().is_expanded(id) == Some(false) {
                    item_tree.write().on_toggled(id);
                }
            }

            // Sync visual selection for every focused-node change, including
            // navigation initiated outside the Document Map.
            item_tree
                .write()
                .on_selected(focused_sw, SelectionMode::Replace);
        } else {
            // Whole-document view: nothing is focused, so nothing may look
            // focused (RFC-085 §3.3 item 2) — in every format. After a
            // plain-text commit (RFC-076 §4.2) focus is reset to the whole
            // document, and the previous row would otherwise stay highlighted,
            // implying a focus the application does not hold. The root is never
            // rendered as a row, so selecting it shows no row as selected.
            item_tree
                .write()
                .on_selected(root_sw_id, SelectionMode::Replace);
        }

        // A section a row menu moved is shown, whatever branch it landed in: its ⋯ takes the focus.
        // Once for each move, so a branch the user closes afterwards stays closed.
        if let Some(moved) = *moved.peek()
            && *revealed.peek() != moved.times
        {
            let mut ancestors: Vec<SwNodeId> = Vec::new();
            collect_ancestors(&root_node, SwNodeId(moved.id), &mut ancestors);
            ancestors.reverse();
            for id in ancestors {
                if item_tree.peek().is_expanded(id) == Some(false) {
                    item_tree.write().on_toggled(id);
                }
            }
            revealed.set(moved.times);
        }

        // A document that opens shows, in the map, the level the Writing Area shows:
        // the opened section's branch is expanded. At the opening only, so a branch
        // the user collapses stays collapsed.
        if let Some((number, node)) = opening
            && *opening_shown.peek() != Some(number)
        {
            let node = SwNodeId(node.0);
            if item_tree.peek().is_expanded(node) == Some(false) {
                item_tree.write().on_toggled(node);
            }
            opening_shown.set(Some(number));
        }

        // A write wakes every reader, so write only what changed.
        if structure_changed {
            map_root_sig.set(Some(root_node));
        }
        if *is_raw_sig.peek() != is_raw {
            is_raw_sig.set(is_raw);
        }
        if *format_sig.peek() != Some(format) {
            format_sig.set(Some(format));
        }
    });

    // Hiding the map closes an open row menu, so it does not reappear with the map.
    // The reads of what is written here are `peek`s: it runs when `visible` changes.
    use_effect(use_reactive!(|visible| {
        if visible {
            return;
        }
        if menu_open_for.peek().is_some() {
            menu_open_for.set(None);
            menu_node_sig.set(None);
        }
        // A claim on focus ends with the showing it was made for: a later show by
        // another route does not take focus.
        if *focus_claim.peek() {
            focus_claim.set(false);
        }
    }));

    // Every hook is above this line.
    if !visible {
        // The whole strip is one button, where the map was (RFC-087 §8.2).
        return rsx! {
            button {
                class: "map-strip",
                "aria-label": t(lang, document_map_title_key(false)),
                // After a panel opened from this strip is closed with its Close, F9 or Esc, the keyboard is back on it.
                "data-focus-take": if strip_take > 0 { "{strip_take}" },
                onclick: move |_| {
                    focus_claim.set(true);
                    if narrow {
                        on_open_from_strip.call(());
                    } else {
                        on_toggle.call(());
                    }
                },
                IconMark { icon: omriss_ui::icon_of(omriss_ui::Spot::ShowMap) }
                span { {t(lang, "document_map.strip")} }
            }
        };
    }

    let mut on_event = move |ev: ItemTreeEvent| match ev {
        ItemTreeEvent::Toggled(id) => {
            item_tree.write().on_toggled(id);
        }
        ItemTreeEvent::Selected(id, mode) => {
            menu_open_for.set(None);
            let section_id = node_id_from_raw(id.0);
            if let Some(opened) = open_node_at(
                &mut session.clone(),
                &mut draft.clone(),
                &mut status.clone(),
                section_id,
            ) {
                item_tree.write().on_selected(SwNodeId(opened.0), mode);
                // A panel is for finding the section: the one that was found is open, and the panel gives way (§15.1 item 3).
                if narrow {
                    on_close_panel.call(PanelClose::SectionOpened);
                }
            }
        }
        ItemTreeEvent::Drag(_) => {}
    };

    let close_menu = move |_: Event<MouseData>| {
        menu_open_for.set(None);
        menu_node_sig.set(None);
    };

    // Read local signals only — no session subscription here.
    let map_root = map_root_sig.read();
    // The document root's raw id — we skip action buttons for this row since
    // the top-level "+ Add section" button already covers adding H1 sections.
    let doc_root_raw_id: u64 = map_root.as_ref().map(|r| r.id).unwrap_or(u64::MAX);
    let is_empty = map_root
        .as_ref()
        .map(|r| r.children.is_empty())
        .unwrap_or(true);
    let selected_raw_id = item_tree
        .read()
        .visible_rows()
        .into_iter()
        .find(|row| row.is_selected && row.id.0 != doc_root_raw_id)
        .map(|row| row.id.0);
    // One walk per render gives every row its node; no row searches from the
    // root (RFC-086 L2: that search was 89 % of a render at 8,000 rows).
    let node_index = map_root.as_ref().map(index_nodes).unwrap_or_default();
    let selected_node = selected_raw_id
        .and_then(|id| node_index.get(&id).copied())
        .cloned();
    let is_raw = *is_raw_sig.read();
    // Only a Markdown document has sections to move (RFC-092 §9); the zones are there while a drag is on.
    let drag_enabled = *format_sig.read() == Some(DocumentFormat::Markdown);
    let dragging = !look.read().is_empty();
    let tree_class = if dragging {
        format!("document-map-tree {}", look.read())
    } else {
        "document-map-tree".to_string()
    };
    let empty_map = session.read().empty_map();
    let unreadable_text =
        unreadable_message(lang, session.read().format(), session.read().raw_editable());
    let too_large_text = too_large_message(lang, session.read().raw_editable());
    // (view_mode is read only via session signal in use_effect; in_focus not needed here)
    let focus_in = crate::focus::use_focus_in(omriss_ui::Part::Map);

    rsx! {
        aside {
            class: if narrow { "document-map-pane as-panel" } else { "document-map-pane" },
            "aria-label": t(lang, "aria.document_map"),
            // Esc closes the panel when nothing inside it has a use for it: not a drag (the page's own script takes that one), not an
            // open row menu (it takes its own), not a key the tree acts on (it stops it).
            onkeydown: move |ev| {
                if narrow
                    && matches!(ev.key(), Key::Escape)
                    && drag.peek().is_none()
                    && menu_open_for.peek().is_none()
                {
                    ev.stop_propagation();
                    ev.prevent_default();
                    on_close_panel.call(PanelClose::Dismissed);
                }
            },
            "data-focus-area": "map",
            onfocusin: focus_in,
            // On the pane, not on the tree: the pane is added only when the map is shown,
            // while the tree is also added when an empty map gets its first section, which
            // must not move focus.
            // A panel that opens takes the keyboard, onto the current row, whichever way it was opened (§15.1 item 3): the claim is on
            // the element as it is added to the page (the page's script takes it then, not after), so it is not a signal that is set after
            // the render. In a wide window only the strip asks for it (§8.5), and showing the map by a key leaves the keyboard where it is.
            "data-focus-claim": if narrow || *focus_claim.read() { "true" },
            onclick: close_menu,

            div {
                class: "document-map-header",
                h2 { class: "document-map-title", {t(lang, "document_map.title")} }
                button {
                    class: "document-map-hide",
                    "aria-keyshortcuts": crate::shortcut_attr::keys_of(omriss_ui::Command::ToggleDocumentMap),
                    "aria-label": t(lang, if narrow { "document_map.close" } else { document_map_title_key(true) }),
                    onclick: move |ev| {
                        ev.stop_propagation();
                        if narrow {
                            on_close_panel.call(PanelClose::Dismissed);
                        } else {
                            on_toggle.call(());
                        }
                    },
                    IconMark { icon: omriss_ui::icon_of(omriss_ui::Spot::Command(omriss_ui::Command::ToggleDocumentMap)) }
                    {t(lang, if narrow { "document_map.close_short" } else { "document_map.hide_short" })}
                }
            }

            div {
                class: "document-map-create-actions",
                "aria-label": t(lang, "document_map.create_actions"),
                // RFC-054 J3F-IMPL-001: structural add has no committed plan
                // for any format but Markdown (RFC-054 §13 Phase 4 is out of
                // scope for JSON; TOML/YAML are unimplemented) -- this button
                // spliced a Markdown H1 heading into whatever text was open,
                // corrupting a JSON document's source, before this gate.
                if *format_sig.read() == Some(DocumentFormat::Markdown) {
                    button {
                        class: "document-map-create-action",
                        title: t(lang, "document_map.action.add_top_level"),
                        "aria-label": t(lang, "document_map.action.add_top_level"),
                        onclick: move |ev| {
                            ev.stop_propagation();
                            if !commit_draft_if_dirty(
                                &mut session.clone(),
                                &mut draft.clone(),
                                &mut status.clone(),
                            ) {
                                return;
                            }
                            request.set(Some(StructureRequest::AddTopLevel));
                        },
                        IconMark { icon: omriss_ui::icon_of(omriss_ui::Spot::AddTopLevel) }
                        {t(lang, "document_map.add_top_level")}
                    }
                }
                if let Some(selected) = selected_node.clone() {
                    SelectedSectionCreateButtons {
                        node: selected,
                        session,
                        locale,
                        draft,
                        status,
                        request,
                    }
                }
            }

            if is_empty {
                // What the map says depends on why it is empty, and on the format:
                // a Markdown hint tells a Markdown user to add headings, and no JSON
                // file is ever told to (RFC-085 §3.4).
                match empty_map {
                    Some(EmptyMap::NoHeadings) | None => rsx! {
                        p { class: "document-map-empty", {t(lang, "document_map.empty")} }
                        p { class: "document-map-hint", {t(lang, "document_map.no_headings_hint")} }
                    },
                    Some(EmptyMap::NoMembers) => rsx! {
                        p { class: "document-map-empty", {t(lang, "document_map.no_members")} }
                    },
                    Some(EmptyMap::Unreadable) => rsx! {
                        p { class: "document-map-empty", "{unreadable_text}" }
                    },
                    Some(EmptyMap::TooLarge) => rsx! {
                        p { class: "document-map-empty", "{too_large_text}" }
                    },
                }
            } else {
                // Render rows directly from item_tree so each row contains
                // both the tree content, the action trigger, and any open menu.
                // This keeps row capabilities visually attached to the row
                // that owns them.
                div {
                    class: "{tree_class}",
                    tabindex: "0",
                    // A button let go in the tree, on no zone: the drag is over, and nothing was dropped.
                    onmouseup: move |_| map_drop::end(drag),
                    // Where focus goes when the strip shows the map (rows take no focus
                    // of their own; the tree acts on the selected one).
                    "data-focus-claim-target": "true",
                    // And what is scrolled into view with it. Named here, once, rather
                    // than marked on the row: a focus change patches the rows' classes
                    // and nothing else (RFC-086 L3).
                    "data-focus-reveal": ".dx-swdir-row--selected",
                    onkeydown: move |evt| {
                        use dioxus_swdir_tree::TreeKey;
                        // The tree's keys are the tree's alone (RFC-081 §3.6): a key it acts on stops here, so the
                        // application's own meaning of it (Esc is "up one level") does not also happen, and a key with
                        // Alt or Meta held is the application's (Alt+Left is Back), never the tree's.
                        if evt.modifiers().alt() || evt.modifiers().meta() {
                            return;
                        }
                        let tree_key = match evt.key() {
                            Key::ArrowUp => TreeKey::Up,
                            Key::ArrowDown => TreeKey::Down,
                            Key::ArrowLeft => TreeKey::Left,
                            Key::ArrowRight => TreeKey::Right,
                            Key::Enter => TreeKey::Enter,
                            Key::Home => TreeKey::Home,
                            Key::End => TreeKey::End,
                            Key::Escape => TreeKey::Escape,
                            Key::Character(ref ch) if ch == " " => TreeKey::Space,
                            _ => return,
                        };
                        let mods = dioxus_swdir_tree::Modifiers {
                            shift: evt.modifiers().shift(),
                            ctrl: evt.modifiers().ctrl(),
                        };
                        let event = {
                            let tree = item_tree.read();
                            tree.handle_key(tree_key, mods)
                        };
                        if let Some(ev) = event {
                            evt.prevent_default();
                            evt.stop_propagation();
                            on_event(ev);
                        }
                    },
                    {item_tree.read().visible_rows().into_iter().filter_map(|row| {
                        let node_id = node_id_from_raw(row.id.0);
                        let raw_id = row.id.0;
                        // Never render the synthetic document root. It has no
                        // title and no buttons; rendering it as a blank first
                        // row shifts every real section row down one position,
                        // so clicks land on the wrong row (H1's + would target
                        // H2 and add an H3). Suppress it entirely.
                        if raw_id == doc_root_raw_id {
                            return None;
                        }
                        // Subtract the root's depth so H1 (tree depth 1) starts
                        // at indent 0, H2 at 1rem (16 px at the default size), and so on.
                        let indent_rem = row.depth.saturating_sub(1);
                        let has_children = row.has_children;
                        let caret = if row.is_expanded { "▾" } else { "▸" };
                        let mut row_class = "dx-swdir-row".to_string();
                        if row.is_selected { row_class.push_str(" dx-swdir-row--selected"); }
                        let map_node = node_index.get(&raw_id).copied();
                        let row_icon_class = icon_class(map_node.map(|n| n.kind));
                        // The title as a person reads it (RFC-073 §8.6): a list member's
                        // number gets its word, in the current language, here.
                        let row_label = map_node
                            .map(|n| n.display_title(lang))
                            .unwrap_or_else(|| row.label.clone());
                        let row_lang = map_node.map_or("", |n| n.title_lang(lang));
                        // Opens this row's menu, or closes it if it is open (§14.1: the menu is of the node
                        // that was opened, which a commit may have moved, never of the id the row had).
                        let mut toggle_menu = move || {
                        let cur = *menu_open_for.read();
                        if cur == Some(raw_id) {
                            menu_open_for.set(None);
                            menu_node_sig.set(None);
                            return;
                        }
                        menu_open_for.set(None);
                        menu_node_sig.set(None);
                        // The menu is of the node opened, which a commit may have moved (§14.1).
                        let Some(opened) = open_node_at(
                            &mut session.clone(),
                            &mut draft.clone(),
                            &mut status.clone(),
                            node_id,
                        ) else {
                            return;
                        };
                        let raw_id = opened.0;
                        item_tree
                            .write()
                            .on_selected(SwNodeId(raw_id), SelectionMode::Replace);
                        let fresh_root = session.read().document_map_nodes();
                        if let Some(menu_node) =
                            find_node(&fresh_root, raw_id).cloned()
                        {
                            // The tree and its rows are rebuilt by the effect above, which
                            // must still see them as they were (RFC-090 §15.1).
                            menu_node_sig.set(Some(menu_node));
                            menu_open_for.set(Some(raw_id));
                        }
                        };
                        let menu_returns_to = (*menu_open_for.read()).map(|open| format!("row-actions-{open}"));
                        let takes_focus = (*moved.read())
                            .filter(|m| m.id == raw_id)
                            .map(|m| m.times.to_string());
                        Some(rsx! {
                            div {
                                key: "{raw_id}",
                                class: "{row_class}",
                                style: "padding-inline-start: {indent_rem}rem;",
                                // A press starts a drag; a release on this row is the click below (RFC-092 §5).
                                onmousedown: move |ev| {
                                    if drag_enabled
                                        && ev.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                                    {
                                        map_drop::press(drag, session, map_root_sig, lang, raw_id);
                                    }
                                },
                                // Clicking anywhere on the row selects it.
                                onclick: move |ev| {
                                    ev.stop_propagation();
                                    menu_open_for.set(None);
                                    menu_node_sig.set(None);
                                    // The node opened is not always the row's: a commit can move it (§14.1).
                                    if let Some(opened) = open_node_at(
                                        &mut session.clone(),
                                        &mut draft.clone(),
                                        &mut status.clone(),
                                        node_id,
                                    ) {
                                        item_tree
                                            .write()
                                            .on_selected(SwNodeId(opened.0), SelectionMode::Replace);
                                        // A panel is for finding the section: the one that was found is open, and the panel gives way.
                                        if narrow {
                                            on_close_panel.call(PanelClose::SectionOpened);
                                        }
                                    }
                                },
                                // Every row has the caret's slot at one width, so
                                // siblings' labels line up (RFC-087 §8). With children the
                                // caret opens and closes; a leaf's slot is empty, and a
                                // click there is a click on the row.
                                if has_children {
                                    span {
                                        class: "dx-swdir-caret",
                                        onmousedown: move |ev| ev.stop_propagation(),
                                        onclick: move |ev| {
                                            ev.stop_propagation();
                                            item_tree.write().on_toggled(SwNodeId(raw_id));
                                        },
                                        "{caret}"
                                    }
                                } else {
                                    span { class: "dx-swdir-caret", "aria-hidden": "true" }
                                }
                                // Icon
                                span { class: "{row_icon_class}" }
                                // Label (no separate onclick — the row div handles click)
                                span {
                                    class: "dx-swdir-label",
                                    lang: row_lang,
                                    style: "flex: 1; overflow: hidden; text-overflow: ellipsis; pointer-events: none;",
                                    "{row_label}"
                                }
                                // Row mutation/organization menu.
                                button {
                                    class: "row-menu-btn",
                                    id: "row-actions-{raw_id}",
                                    title: t(lang, "document_map.actions"),
                                    "aria-label": t(lang, "document_map.actions"),
                                    "aria-haspopup": "menu",
                                    "aria-expanded": if *menu_open_for.read() == Some(raw_id) { "true" } else { "false" },
                                    // While a menu is open, focus returns from it to the button of the
                                    // section **that was opened** (RFC-090 §15.5): after a commit the button
                                    // that was pressed may be another section's by now.
                                    "data-focus-return": menu_returns_to.clone(),
                                    "data-focus-take": takes_focus.clone(),
                                    onmousedown: move |ev| {
                                        ev.prevent_default();
                                        ev.stop_propagation();
                                    },
                                    onclick: move |ev| {
                                        ev.stop_propagation();
                                        toggle_menu();
                                    },
                                    onkeydown: move |ev| {
                                        let activates_menu = matches!(ev.key(), Key::Enter)
                                            || matches!(ev.key(), Key::Character(ref ch) if ch == " ");
                                        if !activates_menu {
                                            return;
                                        }
                                        ev.stop_propagation();
                                        ev.prevent_default();
                                        toggle_menu();
                                    },
                                    "⋯"
                                }
                                if dragging {
                                    map_drop::RowZones {
                                        row: raw_id,
                                        drag,
                                        session,
                                        draft,
                                        status,
                                        moved,
                                        map_root: map_root_sig,
                                        locale,
                                    }
                                }
                                if *menu_open_for.read() == Some(raw_id) {
                                    if let Some(menu_node) = menu_node_sig
                                        .read()
                                        .as_ref()
                                        .filter(|node| node.id == raw_id)
                                        .cloned() {
                                        NodeRowMenu {
                                            node: menu_node,
                                            session,
                                            locale,
                                            draft,
                                            status,
                                            request,
                                            menu_open_for,
                                            moved,
                                        }
                                    }
                                }
                            }
                        })
                    })}
                }
            }

            // What a drag over a zone would do, or why it would not (RFC-092 §5): the live region of the drag.
            map_drop::DropCaption { drag, locale }

            // Plain-text view toggle is anchored at the bottom of the panel.
            button {
                class: "document-map-show-raw",
                "aria-keyshortcuts": crate::shortcut_attr::keys_of(omriss_ui::Command::ToggleRaw),
                onclick: move |ev| {
                    ev.stop_propagation();
                    // Either direction commits what is pending first: entering
                    // commits the section draft, leaving commits a raw draft
                    // (RFC-076 §3.3), so two drafts are never live at once.
                    if is_raw {
                        if !commit_draft_if_dirty(
                            &mut session.clone(),
                            &mut draft.clone(),
                            &mut status.clone(),
                        ) {
                            return;
                        }
                        let before = crate::draft_sync::Before::moving(&session);
                        session.write().leave_raw();
                        sync_draft(&session, &mut draft.clone(), status, before);
                        return;
                    }
                    open_raw(&mut session.clone(), &mut draft.clone(), &mut status.clone());
                },
                if is_raw {
                    {t(lang, "raw.back")}
                } else {
                    IconMark { icon: omriss_ui::icon_of(omriss_ui::Spot::Command(omriss_ui::Command::ToggleRaw)) }
                    {t(lang, "document_map.action.show_plain_text")}
                }
            }
        }
    }
}

#[cfg(test)]
mod after_typing_tests;
#[cfg(test)]
mod empty_tests;
#[cfg(test)]
mod menu_focus_tests;
#[cfg(test)]
mod opening_tests;
#[cfg(test)]
mod rfc086_tests;
