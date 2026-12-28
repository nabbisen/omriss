//! Structural editing: promote/demote, move, drop, split, delete, merge (RFC-023..026, RFC-092).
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
mod drop_move;
mod error;
mod level;
mod move_ops;
mod preflight;
mod rename;

use crate::Document;
use crate::doc::edit::EditResult;
use crate::doc::history::{Carried, EditRecord, SectionMoved};
use crate::range::ByteRange;

pub use drop_move::{DropEffect, DropOutcome, DropPosition, move_section_to_dry_run};
pub use error::StructuralEditError;
pub use move_ops::MoveTarget;

pub(crate) use delete_split_merge::{delete_section, merge_with_prev_sibling, split_section};
pub(crate) use drop_move::move_section_to;
pub(crate) use level::{
    demote_section, level_change_dry_run, level_change_refusal, promote_section,
};
pub(crate) use move_ops::{move_dry_run, move_section};
pub(crate) use preflight::{document_newline, heading_line_terminator, joining_separator};
pub(crate) use rename::rename_section;

/// A change of the sections within `span` of the text, as `new_source` is the whole text after it:
/// only that span is replaced and recorded. What is before and after it is byte for byte as it was, so
/// an offset there can still be carried across the change, and across its undo (RFC-090 §15.3).
struct Rewritten {
    new_source: String,
    span: ByteRange,
    /// Where the heading of the section acted on starts in `new_source`.
    section_start: usize,
    /// Where it started in the text before.
    section_from: usize,
    /// What of `span` the change kept, byte for byte, and where it is now (RFC-090 §19): the sections in the
    /// span that it moved or left, so that a view on one of them is found again.
    carried: Vec<Carried>,
}

fn apply_rewritten(
    doc: &mut Document,
    rewritten: Rewritten,
) -> Result<EditResult, StructuralEditError> {
    let Rewritten {
        new_source,
        span,
        section_start,
        section_from,
        carried,
    } = rewritten;
    let source = doc.source();
    let after = source.len() - span.end;
    debug_assert_eq!(source.get(..span.start), new_source.get(..span.start));
    debug_assert_eq!(
        source.get(span.end..),
        new_source.get(new_source.len() - after..)
    );
    let old_text = source[span.as_range()].to_string();
    let new_text = new_source[span.start..new_source.len() - after].to_string();
    let result = doc.apply_replacement(span, &new_text)?;
    doc.note_carried(carried.clone());
    doc.record_history(EditRecord {
        replaced_range: result.replaced_range,
        old_text,
        new_range: result.new_range,
        new_text,
        revision_before: result.old_revision,
        revision_after: result.new_revision,
        section: Some(SectionMoved {
            before: section_from,
            after: section_start,
            carried,
        }),
    });
    Ok(EditResult {
        section_start: Some(section_start),
        ..result
    })
}
