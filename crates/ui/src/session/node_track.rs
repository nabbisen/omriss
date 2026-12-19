//! RFC-090 §14.1, §15.3, §15.4: **a node is found after a change by where it starts, not by its id.**
//!
//! A node's id is an ordinal path. A commit of pending typing happens before every way to a node (a
//! row, a row menu, a card, a key), and the typing can add or remove a node before it, so the id that
//! named the section the user pointed at may name another one after it. What stays true of the node is
//! where it starts in the text, carried across the changes since.
//!
//! Every format whose nodes start somewhere in the text is tracked: Markdown (a section starts at its
//! heading) and JSON (a value). Plain text, and a file its format cannot read, have the
//! whole-document node only, which keeps its id.

use omriss_core::{DocumentFormat, DocumentRevision, NodeId};

use super::EditorSession;

/// Where the node a user pointed at is, taken **before** a change and read **after** it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeTrack(Track);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Track {
    /// The whole-document node: its id is kept.
    ById,
    /// A node, by the byte of the text where it starts at this revision.
    At {
        revision: DocumentRevision,
        start: usize,
    },
    /// Not a node of the document when it was pointed at: there is nothing to find.
    Gone,
}

impl NodeTrack {
    /// This track, taken at revision `from`, of a document whose text at `to` is byte for byte what it
    /// was then (an action that was taken back).
    pub(crate) fn rebased(self, from: DocumentRevision, to: DocumentRevision) -> Self {
        match self.0 {
            Track::At { revision, start } if revision == from => Self(Track::At {
                revision: to,
                start,
            }),
            _ => self,
        }
    }
}

impl EditorSession {
    /// Records where node `id` is, before a change of the document.
    pub fn track_node(&self, id: NodeId) -> NodeTrack {
        let (structure, index) = self.pane_view();
        if id == structure.root_id {
            return NodeTrack(Track::ById);
        }
        let node = index.get(&id).and_then(|&at| structure.nodes.get(at));
        NodeTrack(match node.map(|n| n.source_range) {
            None => Track::Gone,
            Some(None) => Track::ById,
            Some(Some(range)) => Track::At {
                revision: self.document.revision(),
                start: range.start,
            },
        })
    }

    /// The node that starts at byte `start` of the document as it is now (never the whole-document
    /// node): where a move says it put its section (`EditResult::section_start`, RFC-090 §16.5).
    pub fn node_starting_at(&self, start: usize) -> Option<NodeId> {
        let (structure, _) = self.pane_view();
        structure
            .nodes
            .iter()
            .find(|n| n.id != structure.root_id && n.source_range.is_some_and(|r| r.start == start))
            .map(|n| n.id)
    }

    /// The node `track` is, in the document as it is now: the node that starts where the tracked one
    /// did, carried across every change since. `None` when it is gone (its start was replaced, or it was
    /// not there to begin with), or when the changes since cannot be followed.
    pub fn tracked_node(&self, track: NodeTrack, id: NodeId) -> Option<NodeId> {
        match track.0 {
            Track::ById => Some(id),
            Track::Gone => None,
            Track::At { revision, start } => {
                // A section is known by its heading's first byte, which an edit of the section leaves
                // alone. A JSON value is replaced whole when it is edited, so the new text that begins
                // where it began is that value (RFC-090 §16.3).
                // A move and a level change rewrite a span and keep most of it: what they kept is followed
                // (RFC-090 §19), so only a section whose heading the change removed is lost.
                let start = self.document.map_heading_since(
                    revision,
                    start,
                    self.format == DocumentFormat::Json,
                )?;
                self.node_starting_at(start)
            }
        }
    }
}
