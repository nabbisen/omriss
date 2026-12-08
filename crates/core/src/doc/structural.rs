//! Structural editing: promote/demote, move, split, delete, merge (RFC-023..026).
//!
//! All operations go through `apply_replacement`, so they:
//! - roll back automatically if re-indexing fails (RFC-008 transaction shape);
//! - record an `EditRecord` for byte-exact undo/redo (RFC-044);
//! - never partially mutate the document.
//!
//! A setext heading (underlined with `===` or `---`) changes level by swapping its underline
//! character, within H1 and H2; going beyond two levels is refused, never converted to `#` style
//! (RFC-078).

mod definitions;
mod delete_split_merge;
mod error;
mod level;
mod move_ops;
mod preflight;
mod rename;

pub use error::StructuralEditError;
pub use move_ops::MoveTarget;

pub(crate) use delete_split_merge::{delete_section, merge_with_prev_sibling, split_section};
pub(crate) use level::{
    demote_section, level_change_dry_run, level_change_refusal, promote_section,
};
pub(crate) use move_ops::{move_dry_run, move_section};
pub(crate) use preflight::{document_newline, heading_line_terminator, joining_separator};
pub(crate) use rename::rename_section;
