//! Format-aware focus and JSON's read-only focused-content accessor
//! (RFC-054 J7a — the read half of app wiring; committing edits is J7b).
//!
//! `EditorSession::focus`'s Markdown path is completely unchanged: it is
//! still the literal `document.focus_snapshot(id)` call every existing
//! `crates/ui/src/tests/session_tests.rs` assertion already exercises, so
//! that protected suite needed no change here. Every other format
//! validates `id` against that format's own `DocumentStructure`, via
//! `EditorSession::structure_result`/`structure_or_fallback` (RFC-067
//! §3.1's revision-keyed cache, sitting under RFC-054 §0.4's freshness
//! rule rather than weakening it) — instead of the Markdown outline a
//! JSON-space `NodeId` was never a member of.

use crate::ViewMode;
use omriss_core::{
    DocumentError, DocumentFormat, DocumentFormatAdapter, FocusSnapshot, JsonAdapter, NodeId,
};

impl super::EditorSession {
    /// Focuses a node and returns its snapshot. For Markdown this is
    /// exactly the pre-RFC-054 behavior: `document.focus_snapshot(id)`
    /// against the shared heading outline. For every other format
    /// (RFC-054 J7a), `id` is validated against that format's own adapter
    /// structure instead — a JSON-space id was never a member of the
    /// Markdown outline `document.focus_snapshot` reads, which is why
    /// this used to fail safely for JSON ids
    /// (`focusing_a_json_derived_node_id_fails_safely_without_corrupting_session_state`,
    /// now revisited: it documented a real safety property this slice
    /// deliberately replaces with a different one — see
    /// `session_format_tests.rs`). The returned snapshot carries only a
    /// real `title` and `revision` for non-Markdown formats; `body`,
    /// `children`, and `path` are empty placeholders, since
    /// `focused_structured_content()` is the real read path for those
    /// formats, not this snapshot.
    pub fn focus(&mut self, id: NodeId) -> Result<FocusSnapshot, DocumentError> {
        let snapshot = match self.format {
            DocumentFormat::Markdown => self.document.focus_snapshot(id)?,
            _ => {
                let structure = self.structure_or_fallback();
                let node = structure
                    .nodes
                    .iter()
                    .find(|n| n.id == id)
                    .ok_or(DocumentError::NodeNotFound(id))?;
                FocusSnapshot {
                    node_id: id,
                    title: node.title.clone(),
                    level: None,
                    body: String::new(),
                    children: Vec::new(),
                    path: Vec::new(),
                    revision: self.document.revision(),
                }
            }
        };
        self.view.focus(id);
        self.view.set_place(Some(self.track_node(id)));
        Ok(snapshot)
    }

    /// Read-only right-panel content for a focused JSON node (RFC-054
    /// J7a). Markdown continues to use `current_snapshot()`/
    /// `FocusSnapshot.body`; every other format has no real adapter yet.
    /// `None` when nothing is focused, the id no longer resolves, or the
    /// file failed to parse as JSON (the Document Map falls back to
    /// `PlainTextAdapter` silently in that case — RFC-052 §5.2 — so there
    /// is nothing a user could have focused to reach here; `None` is the
    /// defensive case, not the expected one).
    pub fn focused_structured_content(&self) -> Option<omriss_core::FocusedContent> {
        let id = self.view.focused()?;
        if self.format != DocumentFormat::Json {
            return None;
        }
        // `structure_result`, not `structure_or_fallback`: this call is
        // adapter-specific (`JsonAdapter::focused_content` on a
        // `PlainTextAdapter`-built structure would be a category error),
        // so a parse failure here must mean "nothing to show," not "fall
        // back."
        let structure = self.structure_result().ok()?;
        JsonAdapter
            .focused_content(self.document.source(), &structure, id)
            .ok()
    }

    /// Carries the history across what changed (RFC-090 §15.3): each entry is found again by where
    /// its node was, and one that cannot be found is dropped, as is a focus that no longer resolves.
    /// Returns `true` if the view was lost as a result (on a section, now on none). `pub(super)`:
    /// called from several `session.rs` methods (`undo`, `redo`,
    /// `zoom_out`, ...), which is why this can't be fully private despite
    /// living in a sibling module.
    ///
    /// RFC-054 J7b fix: this used to check `document.outline()`
    /// unconditionally, regardless of `self.format`. For JSON (or any
    /// non-Markdown format), no real node id is ever a member of the
    /// Markdown outline `Document::parse` builds over that text (RFC-054
    /// §0.1) — so every call (after every `undo()`/`redo()`/commit) pruned
    /// the just-focused JSON node as "dead," silently kicking the view
    /// back to the outline. Found live: clicking Undo after a JSON edit
    /// visibly lost focus, something no unit test asserting only on
    /// `document.source()` after undo would ever catch.
    pub(super) fn prune_dead_history(&mut self) -> bool {
        self.carry_history().0
    }

    /// [`prune_dead_history`](Self::prune_dead_history), saying also whether the place Back, and the
    /// place Forward, would have gone to next is gone.
    pub(super) fn carry_history(&mut self) -> (bool, [bool; 2]) {
        let mode_before = self.view.mode();
        // Every format: a target is alive while the structure has the node.
        let (_, index) = self.pane_view();
        let mut view = std::mem::take(&mut self.view);
        let dropped_next = view.carry(
            |id, place| {
                let now = self.tracked_node(place, id)?;
                index
                    .contains_key(&now)
                    .then(|| (now, self.track_node(now)))
            },
            |id| index.contains_key(&id),
        );
        view.set_place(view.focused().map(|id| self.track_node(id)));
        self.view = view;
        // The view was **lost** when it was on a section and is now on none. A section that was found again under
        // another id (a move, a level change: RFC-090 §19) is still the view, and is not a loss.
        let lost = matches!(mode_before, ViewMode::Focus(_))
            && !matches!(self.view.mode(), ViewMode::Focus(_));
        (lost, dropped_next)
    }
}

#[cfg(test)]
mod tests {
    use crate::{EditorSession, ViewMode};

    const DOC: &str = "# Alpha\n\na\n\n# Beta\n\nb\n";

    /// `prune_dead_history` says the view was **lost** when it was on a section and is now on none, and says it
    /// once. A section found again under another id is the view still, and is not a loss (RFC-090 §19, §20.2).
    #[test]
    fn the_view_is_said_to_be_lost_when_its_section_is_gone_and_not_when_it_was_found_again() {
        let mut session = EditorSession::open(DOC.into(), None).unwrap();
        let beta = session
            .node_starting_at(DOC.find("# Beta").unwrap())
            .unwrap();
        session.focus(beta).unwrap();
        // Nothing changed: not lost.
        assert!(!session.prune_dead_history());
        // The section is deleted behind the session's back, as a change from outside would; the session is asked.
        let rev = session.document.revision();
        session.document.delete_section(beta, rev).unwrap();
        assert!(session.prune_dead_history(), "the view's section is gone");
        assert!(matches!(session.view_mode(), ViewMode::Outline));
        assert!(!session.prune_dead_history(), "said once");
    }
}
