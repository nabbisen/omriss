//! The Document Map's tree (RFC-049), projected from the session's
//! `DocumentStructure` (RFC-085 §3.1) by `super::structure_bridge`. Selection is
//! session state rather than document structure (RFC-053 §14), so it is added
//! here, from the focused node.

use omriss_core::formats::structure::{markdown_exact_capabilities, markdown_node_capabilities};
use omriss_core::{DocumentFormat, DocumentRevision, NodeCapabilities, NodeId};

use crate::interface::document_map::DocumentMapNode;

/// One node's capabilities with its level changes made exact, and what they were made for.
#[derive(Debug, Clone)]
pub(super) struct ExactCapabilities {
    revision: DocumentRevision,
    id: u64,
    capabilities: NodeCapabilities,
}

#[cfg(test)]
impl super::EditorSession {
    /// How many times the operation was run for an exact capability.
    pub(crate) fn exact_runs(&self) -> u32 {
        self.exact_runs.get()
    }
}

impl super::EditorSession {
    /// Build a `DocumentMapNode` tree for the Document Map left panel.
    ///
    /// Returns the root node. The root itself is not shown as a row; the
    /// caller renders `root.children`. `selected_id` is the currently focused
    /// `NodeId`, if any.
    ///
    /// Every format is projected from its `DocumentStructure` (RFC-085 §3.1):
    /// for Markdown, `MarkdownAdapter`'s, whose capabilities are
    /// `markdown_node_capabilities` (RFC-053 S2).
    pub fn document_map_nodes(&self) -> DocumentMapNode {
        let selected = self.view.focused();
        let (structure, _) = self.pane_view();
        super::structure_bridge::document_map_node(&structure, selected)
    }

    /// The capabilities an **open row menu** shows for the node `id`, from the document **as it is
    /// now** (RFC-078 §8.3, RFC-090 §14.4), or `None` when the node is not in the document: the menu
    /// then closes, and does not show what was so when it opened (RFC-078 §9.3).
    ///
    /// For Markdown the two level changes and the two moves are run as the whole operation on the
    /// text, so a change the menu offers is a change that is made; once per revision and node. Another
    /// format's are its structure's own.
    pub fn menu_capabilities(&self, id: u64) -> Option<NodeCapabilities> {
        if self.format != DocumentFormat::Markdown {
            let (structure, index) = self.pane_view();
            let node = index
                .get(&NodeId(id))
                .and_then(|&at| structure.nodes.get(at))?;
            return Some(node.capabilities.clone());
        }
        let outline = self.document.outline();
        let node = outline.node(NodeId(id)).filter(|n| !n.is_root())?;
        let revision = self.document.revision();
        if let Some(kept) = self.exact_cache.borrow().as_ref()
            && kept.revision == revision
            && kept.id == id
        {
            return Some(kept.capabilities.clone());
        }
        #[cfg(test)]
        self.exact_runs.set(self.exact_runs.get() + 1);
        let source = self.document.source();
        let cheap = markdown_node_capabilities(outline, source, node.id);
        let capabilities = markdown_exact_capabilities(outline, source, node.id, &cheap);
        *self.exact_cache.borrow_mut() = Some(ExactCapabilities {
            revision,
            id,
            capabilities: capabilities.clone(),
        });
        Some(capabilities)
    }
}
