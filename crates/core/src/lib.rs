//! # omriss
//!
//! Source-preserving Markdown document engine for **Omriss**, the layer
//! editor. This crate owns the canonical document model, the derived outline
//! index, and all edit operations. It is UI-independent by design (RFC-001):
//! it must never depend on Dioxus, WebView, file dialogs, or any desktop
//! runtime, and every behavior here is testable through `cargo test` alone.
//!
//! ## The core invariant
//!
//! > The canonical document is the raw Markdown source text. The outline tree
//! > is a derived navigational index. Editing one section must not rewrite
//! > unrelated source bytes.
//!
//! ## Quick example
//!
//! ```
//! use omriss_core::{Document, ReplaceSectionBody};
//!
//! let mut doc = Document::parse("# A\nbody\n\n# B\nkeep me\n".to_string()).unwrap();
//! let first = doc.outline().root().children[0];
//! let result = doc.replace_section_body(ReplaceSectionBody {
//!     node_id: first,
//!     base_revision: doc.revision(),
//!     new_body: "rewritten\n\n".to_string(),
//! }).unwrap();
//! assert!(result.reindexed);
//! assert_eq!(doc.source(), "# A\nrewritten\n\n# B\nkeep me\n");
//! doc.undo().unwrap();
//! assert_eq!(doc.source(), "# A\nbody\n\n# B\nkeep me\n");
//! ```

// ── Cross-cutting primitives (depended on by both doc/ and index/) ──────────
mod error;
mod newline;
mod range;

// ── Domain modules ───────────────────────────────────────────────────────────
//
// doc/     : document model, edit operations, undo, preview, structural edits
// index/   : Markdown heading parser and derived outline tree
// formats/ : document format identification and (later) adapters (RFC-053)
mod doc;
pub mod formats;
mod index;

#[cfg(test)]
mod tests;

// ── Public API ──────────────────────────────────────────────────────────────
pub use doc::document::{Document, FocusSnapshot, OutlineItem};
pub use doc::edit::{EditResult, ReplaceSectionBody};
pub use doc::history::{Carried, DEFAULT_HISTORY_CAPACITY, EditHistory, EditRecord, SectionMoved};
pub use doc::preview::{
    ImageDestination, Preview, RemoteImages, document_html, image_destination, section_html,
    section_preview,
};
pub use doc::revision::DocumentRevision;
pub use doc::structural::{
    DropEffect, DropOutcome, DropPosition, MoveTarget, StructuralEditError, move_section_to_dry_run,
};
pub use error::{DocumentError, EditError, IndexError};
pub use formats::DocumentFormat;
pub use formats::adapter::{ActiveAdapter, DocumentFormatAdapter};
pub use formats::draft::DraftState;
pub use formats::edit::{
    AppliedEdit, EditDescription, MoveDirection, NewNodeSpec, StructureCommand, ValidatedEdit,
};
pub use formats::error::{
    ApplyEditError, EditValidationError, FocusError, MAX_STRUCTURE_NODES, StructureCommandError,
    StructureError, StructureErrorKind,
};
pub use formats::focused_content::{FocusedContent, ValueKind};
pub use formats::json::JsonAdapter;
pub use formats::markdown::MarkdownAdapter;
pub use formats::own_text::OwnText;
pub use formats::plain_text::PlainTextAdapter;
pub use formats::structure::{
    Capability, CapabilityReason, DocumentStructure, NodeCapabilities, StructureNode,
    StructureNodeKind,
};
pub use formats::unsupported::{TomlAdapter, YamlExperimentalAdapter};
pub use index::outline::{HeadingLevel, NodeId, Outline, SectionNode};
pub use newline::{document_newline, normalize_to_lf};
pub use range::{ByteRange, RangeError};
