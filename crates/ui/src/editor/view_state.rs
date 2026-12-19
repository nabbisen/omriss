//! Renderer-independent view state for the layer-by-layer workflow.
//!
//! The GUI shows either the whole-document outline or a single focused
//! section ("one layer at a time"). Navigation keeps browser-style
//! back/forward history of focused nodes. A raw-source overlay (RFC-017) can
//! be activated from any mode; it preserves the underlying mode so the user
//! returns to where they were. None of this touches the document text.

use omriss_core::NodeId;

use crate::session::NodeTrack;

/// What the main pane is currently showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    /// The whole-document outline (the "map").
    #[default]
    Outline,
    /// One section focused as the current working layer.
    Focus(NodeId),
    /// Full canonical Markdown source, read-only in M3 (RFC-017).
    RawSource,
}

/// Focus location plus browser-style navigation history.
///
/// Raw-source mode is an orthogonal overlay: it does not push a history
/// entry; leaving it returns to the mode that was active on entry.
#[derive(Debug, Clone, Default)]
pub struct ViewState {
    mode: ViewMode,
    back: Vec<Visit>,
    forward: Vec<Visit>,
    /// Where the node of the current view is, as its owner last said: it goes into the history with
    /// the view when the view is left.
    here: Option<NodeTrack>,
    /// Saved mode to restore when leaving raw-source view.
    pre_raw: Option<ViewMode>,
}

/// A view in the history, and where its node was.
#[derive(Debug, Clone, Default)]
struct Visit {
    mode: ViewMode,
    place: Option<NodeTrack>,
}

impl ViewState {
    /// Starts at the whole-document outline.
    pub fn new() -> Self {
        Self::default()
    }

    /// The current view.
    pub fn mode(&self) -> ViewMode {
        self.mode
    }

    /// The currently focused node, if any.
    pub fn focused(&self) -> Option<NodeId> {
        let effective = self.pre_raw.unwrap_or(self.mode);
        match effective {
            ViewMode::Focus(id) => Some(id),
            ViewMode::Outline | ViewMode::RawSource => None,
        }
    }

    /// Whether `back()` would change the view.
    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    /// Whether `forward()` would change the view.
    pub fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    /// Focuses `id`, pushing the previous view onto the back history and
    /// clearing the forward history (a new branch, like a browser).
    /// Re-focusing the current node is a no-op.
    pub fn focus(&mut self, id: NodeId) {
        self.leave_raw();
        self.navigate(ViewMode::Focus(id));
    }

    /// Returns to the whole-document outline through the same history rules.
    pub fn show_outline(&mut self) {
        self.leave_raw();
        self.navigate(ViewMode::Outline);
    }

    /// Enters the raw-source overlay (RFC-017). Does not push a history entry;
    /// `leave_raw()` restores exactly this mode.
    pub fn show_raw(&mut self) {
        if self.mode != ViewMode::RawSource {
            self.pre_raw = Some(self.mode);
            self.mode = ViewMode::RawSource;
        }
    }

    /// Leaves raw-source view, returning to the mode that was active on entry.
    pub fn leave_raw(&mut self) {
        if self.mode == ViewMode::RawSource {
            self.mode = self.pre_raw.take().unwrap_or(ViewMode::Outline);
        }
    }

    /// Returns to the whole-document outline and forgets every navigation
    /// history entry (RFC-076 §4.2). Unlike [`retain_alive`], which keeps a
    /// focus whose node id still exists, this never keeps anything: after the
    /// whole document was replaced, an id that still resolves is a coincidence
    /// of ordinal paths, not the section the user was in. If the raw overlay is
    /// active it stays active; leaving it lands on the outline.
    pub fn reset_to_outline(&mut self) {
        self.back.clear();
        self.forward.clear();
        self.here = None;
        if self.mode == ViewMode::RawSource {
            self.pre_raw = Some(ViewMode::Outline);
        } else {
            self.mode = ViewMode::Outline;
            self.pre_raw = None;
        }
    }

    /// Whether the raw-source overlay is currently active.
    pub fn is_raw(&self) -> bool {
        self.mode == ViewMode::RawSource
    }

    /// Steps back in history; returns the new mode, or `None` at the start.
    pub fn back(&mut self) -> Option<ViewMode> {
        self.leave_raw();
        let previous = self.back.pop()?;
        let left = self.arrive(previous);
        self.forward.push(left);
        Some(self.mode)
    }

    /// Steps forward in history; returns the new mode, or `None` at the end.
    pub fn forward(&mut self) -> Option<ViewMode> {
        self.leave_raw();
        let next = self.forward.pop()?;
        let left = self.arrive(next);
        self.back.push(left);
        Some(self.mode)
    }

    /// Says where the node of the current view is, so that the view can be found again in the history
    /// after the document has changed.
    pub(crate) fn set_place(&mut self, place: Option<NodeTrack>) {
        self.here = place;
    }

    /// The node of the current view is now called `id`: the same section, so the history is not
    /// touched (a node's id is an ordinal path, and the section moved).
    pub(crate) fn renamed_to(&mut self, id: NodeId) {
        *self.pre_raw.as_mut().unwrap_or(&mut self.mode) = ViewMode::Focus(id);
    }

    /// Every place kept, the current view's and the history's, as `change` makes it.
    pub(crate) fn change_places(&mut self, change: impl Fn(NodeTrack) -> NodeTrack) {
        self.here = self.here.map(&change);
        for visit in self.back.iter_mut().chain(&mut self.forward) {
            visit.place = visit.place.map(&change);
        }
    }

    /// After the document changed (RFC-090 §15.3): each history entry is **found again** by where its
    /// node was (`find` gives the node it is now and where that one is, or `None` when it cannot be
    /// said), and one that cannot be found is dropped. An entry with no place, and the current view,
    /// are kept while their node exists (`is_alive`), as before.
    ///
    /// Returns whether the entry Back, and the one Forward, would have gone to next was dropped.
    pub(crate) fn carry(
        &mut self,
        mut find: impl FnMut(NodeId, NodeTrack) -> Option<(NodeId, NodeTrack)>,
        mut is_alive: impl FnMut(NodeId) -> bool,
    ) -> [bool; 2] {
        let dropped_next = [&mut self.back, &mut self.forward].map(|history| {
            let next = history.len().wrapping_sub(1);
            let (mut at, mut dropped) = (0, false);
            history.retain_mut(|visit| {
                let keep = match (visit.mode, visit.place) {
                    (ViewMode::Focus(id), Some(place)) => match find(id, place) {
                        Some((now, place)) => {
                            visit.mode = ViewMode::Focus(now);
                            visit.place = Some(place);
                            true
                        }
                        None => false,
                    },
                    (ViewMode::Focus(id), None) => is_alive(id),
                    (ViewMode::Outline | ViewMode::RawSource, _) => true,
                };
                dropped |= !keep && at == next;
                at += 1;
                keep
            });
            dropped
        });
        self.carry_current(&mut find, &mut is_alive);
        dropped_next
    }

    /// The current view, **found again like the history's** (RFC-090 §19): it names a node by an id, which is
    /// an ordinal path and may name another section after the change; `here` says where its heading was, and
    /// that is followed. A view that cannot be found goes to the Outline. A view with no place is kept while
    /// its node exists, as before.
    fn carry_current(
        &mut self,
        find: &mut impl FnMut(NodeId, NodeTrack) -> Option<(NodeId, NodeTrack)>,
        is_alive: &mut impl FnMut(NodeId) -> bool,
    ) {
        let effective = self.pre_raw.unwrap_or(self.mode);
        if let (ViewMode::Focus(id), Some(place)) = (effective, self.here) {
            let found = find(id, place);
            let now = match found {
                Some((now, place)) => {
                    self.here = Some(place);
                    ViewMode::Focus(now)
                }
                None => ViewMode::Outline,
            };
            // Under the overlay of the raw source it is the view the overlay will give back that is carried.
            *self.pre_raw.as_mut().unwrap_or(&mut self.mode) = now;
            return;
        }
        self.retain_current(|id| is_alive(id));
    }

    /// Drops history entries (and the focus itself) that reference nodes no
    /// longer present, e.g. after a structural edit removed a section.
    /// `is_alive` reports whether a node still exists in the outline.
    pub fn retain_alive(&mut self, mut is_alive: impl FnMut(NodeId) -> bool) {
        for history in [&mut self.back, &mut self.forward] {
            history.retain(|visit| match visit.mode {
                ViewMode::Outline | ViewMode::RawSource => true,
                ViewMode::Focus(id) => is_alive(id),
            });
        }
        self.retain_current(is_alive);
    }

    fn retain_current(&mut self, mut is_alive: impl FnMut(NodeId) -> bool) {
        let mut alive = |mode: ViewMode| match mode {
            ViewMode::Outline | ViewMode::RawSource => true,
            ViewMode::Focus(id) => is_alive(id),
        };
        if let Some(pre) = self.pre_raw
            && !alive(pre)
        {
            self.pre_raw = Some(ViewMode::Outline);
        }
        if !alive(self.mode) {
            self.mode = ViewMode::Outline;
        }
    }

    /// Makes `visit` the current view; returns the view that was left.
    fn arrive(&mut self, visit: Visit) -> Visit {
        Visit {
            mode: std::mem::replace(&mut self.mode, visit.mode),
            place: std::mem::replace(&mut self.here, visit.place),
        }
    }

    fn navigate(&mut self, target: ViewMode) {
        if target == self.mode {
            return;
        }
        let left = self.arrive(Visit {
            mode: target,
            place: None,
        });
        self.back.push(left);
        self.forward.clear();
    }
}
