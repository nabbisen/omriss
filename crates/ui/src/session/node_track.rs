//! RFC-090 §14.1: **a node is found after a commit by where its heading is, not by its id.**
//!
//! A node's id is an ordinal path. A commit of pending typing happens before every way to a node (a
//! row, a row menu, a card, a key), and the typing can add or remove a heading before the node, so the
//! id that named the section the user pointed at may name another one after it. What stays true of the
//! section is where its heading starts, carried across the commit's replaced range.

use omriss_core::{DocumentFormat, DocumentRevision, NodeId};

use super::EditorSession;

/// Where the node a user pointed at is, taken **before** a commit and read **after** it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeTrack(Track);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Track {
    /// A format whose nodes are not headings in the text, or the whole-document node: its id is kept.
    ById,
    /// A Markdown heading, and where it started at this revision.
    Heading {
        revision: DocumentRevision,
        start: usize,
    },
    /// Not a node of the document when it was pointed at: there is nothing to find.
    Gone,
}

impl EditorSession {
    /// Records where node `id` is, before a commit that may change the document.
    pub fn track_node(&self, id: NodeId) -> NodeTrack {
        if self.format != DocumentFormat::Markdown {
            return NodeTrack(Track::ById);
        }
        let outline = self.document.outline();
        NodeTrack(match outline.node(id) {
            None => Track::Gone,
            Some(node) if node.is_root() => Track::ById,
            Some(node) => Track::Heading {
                revision: self.document.revision(),
                start: node.heading_range.start,
            },
        })
    }

    /// The node `track` is, in the document as it is now: the node whose heading starts where the
    /// tracked one did, carried across every edit since. `None` when the section is gone (its heading
    /// was replaced, or it was not there to begin with), or when the edits since cannot be followed.
    pub fn tracked_node(&self, track: NodeTrack, id: NodeId) -> Option<NodeId> {
        match track.0 {
            Track::ById => Some(id),
            Track::Gone => None,
            Track::Heading { revision, start } => {
                let at = self.document.map_offset_since(revision, start)?;
                self.document
                    .outline()
                    .iter()
                    .find(|n| !n.is_root() && n.heading_range.start == at)
                    .map(|n| n.id)
            }
        }
    }
}
