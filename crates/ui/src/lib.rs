//! # omriss-ui
//!
//! Renderer-independent GUI logic for Omriss: editor sessions,
//! focus navigation state, file text profile, search, command registry,
//! document statistics, and internationalized UI strings. Everything here
//! is plain Rust with no windowing or WebView dependency, so it builds and
//! tests on any host; the desktop shell in the `omriss` app package wires these
//! types to Dioxus.
//!
//! ```
//! use omriss_ui::{i18n::{t, Locale}, EditorSession};
//!
//! let mut session = EditorSession::open("# Idea\n\nDraft.\n".to_string(), None)?;
//! let top = session.outline_items();
//! let snapshot = session.focus(top[0].id)?;
//! assert_eq!(snapshot.title, "Idea");
//! assert_eq!(t(Locale::Ja, "toolbar.undo"), "元に戻す");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

// ── Domain modules ───────────────────────────────────────────────────────────
//
// editor/    : in-editor state — navigation, search, view mode, statistics
// file/      : file-level concerns — encoding and line-ending profile
// interface/ : UI model types — command registry, Document Map view model
// i18n/      : internationalization catalogs and locale lookup
// session    : EditorSession facade (wires everything together)

pub mod editor;
pub mod file;
pub mod i18n;
pub mod interface;
mod session;

#[cfg(test)]
mod tests;

// ── Public API ──────────────────────────────────────────────────────────────
pub use editor::navigation::SiblingInfo;
pub use editor::search::{DocumentIdentity, SearchMatch, SearchMatchKind};
pub use editor::stats::{DocumentStats, StatsUnit};
pub use editor::structure_change::{StructureChange, StructureChangeKind};
pub use editor::view_state::{ViewMode, ViewState};
pub use file::content_stamp::ContentStamp;
pub use file::file_profile::{FileTextProfile, NewlinePolicy};
pub use file::portal_path::{is_portal_path, shown_path};
pub use interface::availability::{Situation, refusal};
pub use interface::bindings::{
    BINDINGS, Binding, BoundKey, Chord, Platform, all_labels, aria_keyshortcuts, binding_label,
    command_for, is_taken_from_the_page, letter_code, shortcut_label,
};
pub use interface::colors::{Colors, Palette};
pub use interface::commands::{
    Command, CommandSpec, TOGGLE_DOCUMENT_MAP, TOOLBAR_COMMANDS, TOOLBAR_GROUP_KEY,
    TOOLBAR_LEAVING_ORDER, document_map_title_key, filter_commands, group_key, listed_commands,
    palette_group_key, toolbar_first, toolbar_leaves_at,
};
pub use interface::document_map::{CapabilityReasonCatalogKey, DocumentMapNode, node_id_from_raw};
pub use interface::errors::{
    StructureErrorKindCatalogKey, is_structural_refusal_key, structural_refusal_key,
};
pub use interface::icons::{Icon, Picture, Spot, VIEW_BOX, command_icon, icon_of, picture, spots};
pub use interface::keys_here::{Area, Part, areas_here};
pub use interface::node_item::NodeItem;
pub use interface::text_size::{NARROW_BELOW_REM, TextSize, is_narrow};
pub use interface::title::{PRODUCT_NAME, display_title, display_title_lang, window_title};
pub use interface::writing::{LineSpacing, WritingFont};
pub use session::{
    Checkpoint, CommittedText, EditorSession, EmptyMap, HistoryStep, LateKeys,
    MAX_EDITABLE_PLAIN_TEXT_BYTES, NodeTrack, Place, RawCommit,
};
// Structural editing and capability types re-exported for the desktop crate
// (RFC-053: capability vocabulary and DraftState now live in omriss-core).
pub use omriss_core::{
    Capability, CapabilityReason, DraftState, MoveTarget, NodeCapabilities, StructuralEditError,
};
