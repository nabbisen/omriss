//! Dragging a section in the Document Map (RFC-092 §5–§7): where it may be dropped, what the user is told before and after
//! letting go, and the drop itself.
//!
//! The Map draws its own rows, so the drag is the Map's own small state machine, not the tree widget's: one place knows
//! the section pressed, the zone under the pointer, and what the document would say to a drop there. That state is
//! `Signal<Option<Drag>>`; nothing is read from it while no drag is on, so a map that is not being dragged renders as it
//! did.
//!
//! * A press on a row (`press`) starts it; a release on the same row ends it, and the click that follows opens the row, as it
//!   always did (RFC-092 §11 D1).
//! * Entering a drop zone asks the document, as a dry run, once for each (source, target, position) of one revision
//!   (`enter`, §5, D5). A zone that would be refused says why; so does the caption, which is also the live region.
//! * A release over a zone that would be made does it (`release`, then `perform`): the commit of pending typing,
//!   both sections found again by where their headings are, one `move_section_to`, and the Map, the field and focus on
//!   the moved section (§6).
//! * A release anywhere outside the Map, Esc wherever the keyboard is, and a button let go outside the window cancel it
//!   (D2, D3): the page script (`drag_window.rs`) says so.

use std::collections::HashMap;

use dioxus::prelude::*;
use omriss_core::{
    DocumentFormat, DocumentRevision, DropEffect, DropOutcome, DropPosition, StructuralEditError,
};
use omriss_ui::i18n::{Arg, Locale, Piece, t, t_pieces};
use omriss_ui::{DocumentMapNode, EditorSession, node_id_from_raw, structural_refusal_key};

use crate::draft_sync::{Before, STALE_SECTION, commit_and_find_both};
use crate::sentence::SentenceText;
use crate::status_bar::say_pieces;

use super::draft::sync_draft;
use super::node_tree::find_node;
use super::row_menu::Moved;

/// Where, relative to a row, a drop is meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Zone {
    Before,
    Into,
    After,
}

impl Zone {
    pub(super) fn position(self) -> DropPosition {
        match self {
            Zone::Before => DropPosition::Before,
            Zone::Into => DropPosition::Into,
            Zone::After => DropPosition::After,
        }
    }

    fn class(self) -> &'static str {
        match self {
            Zone::Before => "map-drop-zone--before",
            Zone::Into => "map-drop-zone--into",
            Zone::After => "map-drop-zone--after",
        }
    }

    /// The status line after the section was moved.
    fn moved_key(self) -> &'static str {
        match self {
            Zone::Before => "status.moved_before",
            Zone::Into => "status.moved_into",
            Zone::After => "status.moved_after",
        }
    }

    /// The caption while the pointer is over a zone that would be made.
    fn would_key(self) -> &'static str {
        match self {
            Zone::Before => "document_map.drop.before",
            Zone::Into => "document_map.drop.into",
            Zone::After => "document_map.drop.after",
        }
    }
}

/// What the document says to a drop at a zone (RFC-092 §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Verdict {
    /// The text would change: a place to drop.
    Makes,
    /// The section is there already, at that level: nothing would change, and nothing is recorded.
    NoChange,
    /// Refused, with the words of why.
    Refused(&'static str),
}

impl Verdict {
    fn class(self) -> &'static str {
        match self {
            Verdict::Makes => "is-ok",
            Verdict::NoChange => "is-same",
            Verdict::Refused(_) => "is-refused",
        }
    }
}

/// The dry run's answer as a verdict. The words of a refusal are the ones the row menu's refusals have.
pub(super) fn verdict_of(result: Result<DropEffect, StructuralEditError>) -> Verdict {
    match result {
        Ok(DropEffect::Moves) => Verdict::Makes,
        Ok(DropEffect::NoChange) => Verdict::NoChange,
        Err(error) => Verdict::Refused(structural_refusal_key(&error)),
    }
}

/// The zone under the pointer, and what a drop there would be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Hover {
    target: u64,
    zone: Zone,
    target_title: String,
    verdict: Verdict,
}

/// A drag that is on.
#[derive(Debug, Clone)]
pub(super) struct Drag {
    source: u64,
    source_title: String,
    /// The document the ids belong to: an ordinal path names another section once the text moves on, so a drag
    /// that finds the document changed under it is over.
    revision: DocumentRevision,
    hover: Option<Hover>,
    /// The dry runs made in this drag, kept: the revision cannot change in one (§5).
    asked: HashMap<(u64, Zone), Verdict>,
}

impl Drag {
    /// What the tree's class says about the drag: nothing while none is on.
    pub(super) fn look(drag: Option<&Drag>) -> &'static str {
        match drag {
            None => "",
            Some(drag) => match drag.hover.as_ref().map(|h| h.verdict) {
                None => "is-dragging",
                Some(Verdict::Makes) => "is-dragging drop-ok",
                Some(Verdict::NoChange) => "is-dragging drop-same",
                Some(Verdict::Refused(_)) => "is-dragging drop-refused",
            },
        }
    }

    /// A drag that has only begun: nothing hovered, no dry run made. What an ending of an earlier drag leaves behind
    /// would show here (RFC-092 §12.4).
    #[cfg(test)]
    pub(super) fn is_fresh(&self) -> bool {
        self.hover.is_none() && self.asked.is_empty()
    }

    /// The zone of row `row` the pointer is over, with its verdict.
    pub(super) fn hover_at(drag: Option<&Drag>, row: u64) -> Option<(Zone, Verdict)> {
        let hover = drag?.hover.as_ref()?;
        (hover.target == row).then_some((hover.zone, hover.verdict))
    }
}

fn title_of(root: &Option<DocumentMapNode>, id: u64, lang: Locale) -> Option<String> {
    let node = find_node(root.as_ref()?, id)?;
    Some(node.display_title(lang))
}

/// The pointer went down on row `source`: a drag may begin. Only a Markdown document has sections to move (§9).
pub(super) fn press(
    mut drag: Signal<Option<Drag>>,
    session: Signal<EditorSession>,
    map_root: Signal<Option<DocumentMapNode>>,
    lang: Locale,
    source: u64,
) {
    let revision = {
        let session = session.peek();
        if session.format() != DocumentFormat::Markdown {
            return;
        }
        session.revision()
    };
    let Some(source_title) = title_of(&map_root.peek(), source, lang) else {
        return;
    };
    drag.set(Some(Drag {
        source,
        source_title,
        revision,
        hover: None,
        asked: HashMap::new(),
    }));
}

/// What the document says to dropping `source` at `zone` of `target`: the dry run, which costs the operation's own cost.
fn ask(session: Signal<EditorSession>, source: u64, target: u64, zone: Zone) -> Verdict {
    #[cfg(test)]
    ASKED.with(|n| n.set(n.get() + 1));
    verdict_of(session.peek().drop_dry_run(
        node_id_from_raw(source),
        node_id_from_raw(target),
        zone.position(),
    ))
}

/// The pointer entered a zone of row `target`. The document is asked once for each zone and revision (§5).
pub(super) fn enter(
    mut drag: Signal<Option<Drag>>,
    session: Signal<EditorSession>,
    map_root: Signal<Option<DocumentMapNode>>,
    lang: Locale,
    target: u64,
    zone: Zone,
) {
    let revision = session.peek().revision();
    let mut slot = drag.write();
    if slot.as_ref().is_some_and(|d| d.revision != revision) {
        *slot = None;
        return;
    }
    let Some(d) = slot.as_mut() else {
        return;
    };
    // Over its own row, a drag is a click that has not been let go of: there is nowhere to drop.
    if target == d.source {
        d.hover = None;
        return;
    }
    let source = d.source;
    let verdict = *d
        .asked
        .entry((target, zone))
        .or_insert_with(|| ask(session, source, target, zone));
    d.hover = Some(Hover {
        target,
        zone,
        target_title: title_of(&map_root.peek(), target, lang).unwrap_or_default(),
        verdict,
    });
}

/// The pointer left a zone: if it is the one that was hovered, nothing is.
pub(super) fn leave(mut drag: Signal<Option<Drag>>, target: u64, zone: Zone) {
    let hovered = drag
        .peek()
        .as_ref()
        .and_then(|d| d.hover.as_ref())
        .is_some_and(|h| h.target == target && h.zone == zone);
    if hovered && let Some(d) = drag.write().as_mut() {
        d.hover = None;
    }
}

/// The drag ended without a drop and says so: Esc, a button let go outside the Map or the window (D2, D3).
pub(super) fn cancel(mut drag: Signal<Option<Drag>>, mut status: Signal<String>) {
    if drag.peek().is_some() {
        drag.set(None);
        status.set("status.drop_cancelled".into());
    }
}

/// The button was let go over nothing that is a zone, inside the Map: a click that was not on a zone, or a drag
/// that ended in the gap between rows. It ends the drag quietly; the user dropped nothing.
pub(super) fn end(mut drag: Signal<Option<Drag>>) {
    if drag.peek().is_some() {
        drag.set(None);
    }
}

/// A drop to make, found at the release.
pub(super) struct Request {
    source: u64,
    source_title: String,
    target: u64,
    target_title: String,
    zone: Zone,
}

/// The button was let go over zone `zone` of row `target`. Ends the drag. A drop that would be made is returned; one
/// that would not is said, in the status line, and changes nothing (§5).
pub(super) fn release(
    mut drag: Signal<Option<Drag>>,
    session: Signal<EditorSession>,
    map_root: Signal<Option<DocumentMapNode>>,
    lang: Locale,
    mut status: Signal<String>,
    target: u64,
    zone: Zone,
) -> Option<Request> {
    let d = drag.write().take()?;
    // Let go on the row it was pressed on: a click, which the row opens.
    if target == d.source {
        return None;
    }
    if session.peek().revision() != d.revision {
        status.set(STALE_SECTION.into());
        return None;
    }
    let verdict = d
        .asked
        .get(&(target, zone))
        .copied()
        .unwrap_or_else(|| ask(session, d.source, target, zone));
    let target_title = title_of(&map_root.peek(), target, lang).unwrap_or_default();
    match verdict {
        Verdict::Makes => Some(Request {
            source: d.source,
            source_title: d.source_title,
            target,
            target_title,
            zone,
        }),
        Verdict::NoChange => {
            say_pieces(
                status,
                t_pieces(
                    lang,
                    "status.drop_no_change",
                    &[("title", Arg::Theirs(&d.source_title))],
                ),
            );
            None
        }
        Verdict::Refused(key) => {
            status.set(key.into());
            None
        }
    }
}

/// The drop (§6): commit pending typing and find both sections by where their headings are; make the move as one
/// change; the session is on the moved section, the Map selects it, the field shows it, focus returns to its row. Late
/// keys are placed where they were typed, or said, by the same `sync` the row menu's moves end with.
pub(super) fn perform(
    mut session: Signal<EditorSession>,
    mut draft: Signal<String>,
    mut status: Signal<String>,
    mut moved: Signal<Option<Moved>>,
    lang: Locale,
    request: Request,
) {
    let Some((source, target)) = commit_and_find_both(
        &mut session,
        &mut draft,
        &mut status,
        node_id_from_raw(request.source),
        node_id_from_raw(request.target),
    ) else {
        return;
    };
    let editing = Before::editing(&session);
    let result = session
        .write()
        .drop_section(source, target, request.zone.position());
    match result {
        Ok(DropOutcome::Moved(done)) => {
            let now = done
                .section_start
                .and_then(|start| session.peek().node_starting_at(start));
            if let Some(now) = now {
                let _ = session.write().focus(now);
            }
            // Before the field is shown: what `sync` says of late keys is more to the point than this, and wins.
            say_pieces(
                status,
                t_pieces(
                    lang,
                    request.zone.moved_key(),
                    &[
                        ("title", Arg::Theirs(&request.source_title)),
                        ("target", Arg::Theirs(&request.target_title)),
                    ],
                ),
            );
            sync_draft(&session, &mut draft, status, editing);
            if let Some(now) = now {
                let times = moved.peek().map_or(0, |m| m.times) + 1;
                moved.set(Some(Moved { times, id: now.0 }));
            }
        }
        Ok(DropOutcome::NoChange) => {
            say_pieces(
                status,
                t_pieces(
                    lang,
                    "status.drop_no_change",
                    &[("title", Arg::Theirs(&request.source_title))],
                ),
            );
        }
        Err(error) => status.set(structural_refusal_key(&error).into()),
    }
}

/// What the caption says: the drop that would be made, that nothing would change, or why this is not a place to drop.
fn caption(lang: Locale, drag: Option<&Drag>) -> Vec<Piece> {
    let Some(drag) = drag else {
        return Vec::new();
    };
    let Some(hover) = drag.hover.as_ref() else {
        return Vec::new();
    };
    let source = Arg::Theirs(&drag.source_title);
    let target = Arg::Theirs(&hover.target_title);
    match hover.verdict {
        Verdict::Makes => t_pieces(
            lang,
            hover.zone.would_key(),
            &[("title", source), ("target", target)],
        ),
        Verdict::NoChange => t_pieces(lang, "document_map.drop.same", &[("title", source)]),
        Verdict::Refused(key) => t_pieces(
            lang,
            "document_map.drop.refused",
            &[("title", source), ("reason", Arg::Words(t(lang, key)))],
        ),
    }
}

/// The caption while a drag is over a zone, and the live region that says the same (RFC-092 §5, §7): what would be
/// done, or why it would not. It is always rendered, empty when there is nothing to say, because a live region added
/// already filled is not reliably announced. A tooltip is not relied on: none is shown while a button is held.
#[component]
pub(super) fn DropCaption(drag: Signal<Option<Drag>>, locale: Signal<Locale>) -> Element {
    let lang = *locale.read();
    let pieces = caption(lang, drag.read().as_ref());
    rsx! {
        div {
            class: "map-drop-caption",
            role: "status",
            "aria-live": "polite",
            "aria-atomic": "true",
            SentenceText { pieces }
        }
    }
}

/// The three zones of one row, while a drag is on (they are not rendered otherwise): Before, Into and After, laid over
/// the row so that none of them is inside another and the pointer is always in one (the row's own mouse events do not
/// say which).
#[component]
pub(super) fn RowZones(
    row: u64,
    drag: Signal<Option<Drag>>,
    session: Signal<EditorSession>,
    draft: Signal<String>,
    status: Signal<String>,
    moved: Signal<Option<Moved>>,
    map_root: Signal<Option<DocumentMapNode>>,
    locale: Signal<Locale>,
) -> Element {
    // Only this row's zones re-render when the pointer moves over them.
    let here = use_memo(move || Drag::hover_at(drag.read().as_ref(), row));
    let lang = *locale.read();
    let zone_div = move |zone: Zone| {
        let hot = *here.read();
        let state = hot
            .filter(|(hovered, _)| *hovered == zone)
            .map(|(_, verdict)| verdict);
        let class = match state {
            Some(verdict) => format!("map-drop-zone {} is-hot {}", zone.class(), verdict.class()),
            None => format!("map-drop-zone {}", zone.class()),
        };
        let refused = matches!(state, Some(Verdict::Refused(_)));
        rsx! {
            div {
                class: "{class}",
                "aria-disabled": if refused { "true" },
                onmouseenter: move |_| enter(drag, session, map_root, lang, row, zone),
                onmouseleave: move |_| leave(drag, row, zone),
                onmouseup: move |ev| {
                    ev.stop_propagation();
                    if let Some(request) = release(drag, session, map_root, lang, status, row, zone) {
                        perform(session, draft, status, moved, lang, request);
                    }
                },
            }
        }
    };
    rsx! {
        {zone_div(Zone::Before)}
        {zone_div(Zone::Into)}
        {zone_div(Zone::After)}
    }
}

#[cfg(test)]
thread_local! {
    /// How many times the document was asked (the dry run), for the test that says it is asked once.
    pub(super) static ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The Map's drag, for a test that reads it: the pane makes it, and says so here.
    pub(super) static MOUNTED: std::cell::Cell<Option<Signal<Option<Drag>>>> =
        const { std::cell::Cell::new(None) };
}

#[cfg(test)]
mod tests;
