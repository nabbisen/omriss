//! Document Map view-model types (RFC-049, RFC-053).
//!
//! This module defines the format-neutral tree that the `omriss` app renders in
//! the left panel. It is built by `EditorSession::document_map_nodes()` and
//! contains only plain Rust — no Dioxus, no WebView dependency.
//!
//! The capability vocabulary itself — `Capability`, `NodeCapabilities`,
//! `CapabilityReason` — and its production for Markdown now live in
//! `omriss-core` (RFC-053 §6/§14, reconciled here in S3). This module keeps
//! only what must not move: the `DocumentMapNode` view projection (it nests
//! children by value and carries `is_selected`, which is session state, not
//! document structure) and the catalog-key mapping, since `omriss-core` must
//! never depend on `omriss-ui` (RFC-001) or name a catalog key.

use omriss_core::{CapabilityReason, NodeCapabilities, NodeId, StructureNodeKind};

// ── Capability catalog-key mapping ────────────────────────────────────────────

/// Maps a core-owned [`CapabilityReason`] to its i18n catalog key (RFC-043).
///
/// This mapping must live in `omriss-ui`: `omriss-core` never depends on
/// `omriss-ui` (RFC-001) and must never name a catalog key (RFC-053 §6).
pub trait CapabilityReasonCatalogKey {
    /// Returns the i18n catalog key for this reason.
    fn catalog_key(self) -> &'static str;
}

impl CapabilityReasonCatalogKey for CapabilityReason {
    fn catalog_key(self) -> &'static str {
        match self {
            Self::RootNode => "capability.disabled.root_node",
            Self::NoSibling => "capability.disabled.no_sibling",
            Self::NoParent => "capability.disabled.no_parent",
            Self::ReadOnlyFormat => "capability.disabled.read_only_format",
            Self::ExperimentalFormat => "capability.disabled.experimental_format",
            Self::UnsafePreservation => "capability.disabled.unsafe_preservation",
            Self::UnsupportedForFormat => "capability.disabled.unsupported_for_format",
            Self::SetextTwoLevels => "capability.disabled.setext_two_levels",
            Self::LevelLimit => "capability.disabled.level_limit",
            Self::ListOrQuote => "capability.disabled.list_or_quote",
            Self::ReadsDifferently => "capability.disabled.reads_differently",
            Self::ExternalChangeConflict => "capability.disabled.external_change_conflict",
        }
    }
}

// ── DocumentMapNode ───────────────────────────────────────────────────────────

/// One row in the Document Map, ready for the left-panel tree widget.
///
/// Format-neutral: for Markdown this represents a section; for JSON it
/// represents an object, array, or value (RFC-054 J2/J5).
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentMapNode {
    /// Raw `NodeId.0` value — cast to the widget's node type at the call site.
    pub id: u64,
    /// The display title (heading text for Markdown; key/ordinal label for
    /// JSON).
    pub title: String,
    /// What this row represents, independent of format — RFC-054 J3F-IMPL-002:
    /// the row icon must not assume every format is Markdown (the `#`
    /// glyph is meaningless for a JSON key).
    pub kind: StructureNodeKind,
    /// The title is a list member's number, made up by omriss: say it with
    /// [`display_title`](crate::display_title), never raw (RFC-073 §8.6).
    pub positional: bool,
    /// Ordered child nodes.
    pub children: Vec<DocumentMapNode>,
    /// Whether this node is currently selected in the editor.
    pub is_selected: bool,
    /// Available actions for the row menu.
    pub capabilities: NodeCapabilities,
}

impl DocumentMapNode {
    /// The title as a person reads it, in `lang` (RFC-073 §8.6).
    pub fn display_title(&self, lang: crate::i18n::Locale) -> String {
        crate::interface::title::display_title(lang, &self.title, self.positional)
    }

    /// The language of [`display_title`](Self::display_title): `""` for the user's own text.
    pub fn title_lang(&self, lang: crate::i18n::Locale) -> &'static str {
        crate::interface::title::display_title_lang(lang, &self.title, self.positional)
    }

    /// Total number of descendants (not counting self).
    pub fn descendant_count(&self) -> usize {
        self.children.iter().map(|c| 1 + c.descendant_count()).sum()
    }
}

// ── Helper: Markdown node id back-cast ───────────────────────────────────────

/// Converts a raw `u64` from `DocumentMapNode::id` back to a core `NodeId`.
pub fn node_id_from_raw(raw: u64) -> NodeId {
    NodeId(raw)
}
