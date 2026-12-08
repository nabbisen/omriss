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
    /// A node, and a byte of the text at this revision: `ahead` bytes before where the node starts.
    At {
        revision: DocumentRevision,
        anchor: usize,
        ahead: usize,
    },
    /// Not a node of the document when it was pointed at: there is nothing to find.
    Gone,
}

impl NodeTrack {
    /// This track, taken at revision `from`, of a document whose text at `to` is byte for byte what it
    /// was then (an action that was taken back).
    pub(crate) fn rebased(self, from: DocumentRevision, to: DocumentRevision) -> Self {
        match self.0 {
            Track::At {
                revision,
                anchor,
                ahead,
            } if revision == from => Self(Track::At {
                revision: to,
                anchor,
                ahead,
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
            Some(Some(range)) => {
                // A section is known by its heading's first byte: what is typed above it goes before
                // that byte. A JSON value is replaced whole when it is edited, so it is known by the
                // byte before it (a `:`, a `[`, a `,` or a space), which an edit of it leaves alone.
                let ahead = usize::from(self.format == DocumentFormat::Json && range.start > 0);
                Track::At {
                    revision: self.document.revision(),
                    anchor: range.start - ahead,
                    ahead,
                }
            }
        })
    }

    /// The node `track` is, in the document as it is now: the node that starts where the tracked one
    /// did, carried across every change since. `None` when it is gone (its start was replaced, or it was
    /// not there to begin with), or when the changes since cannot be followed.
    pub fn tracked_node(&self, track: NodeTrack, id: NodeId) -> Option<NodeId> {
        match track.0 {
            Track::ById => Some(id),
            Track::Gone => None,
            Track::At {
                revision,
                anchor,
                ahead,
            } => {
                let start = self.document.map_offset_since(revision, anchor)? + ahead;
                let (structure, _) = self.pane_view();
                structure
                    .nodes
                    .iter()
                    .find(|n| {
                        n.id != structure.root_id
                            && n.source_range.is_some_and(|r| r.start == start)
                    })
                    .map(|n| n.id)
            }
        }
    }
}
