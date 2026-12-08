//! Link reference definitions across a change that moves text (RFC-078 §9.1).
//!
//! `[x]: /somewhere` may be written twice; **the first one wins**. A change that moves text can put the
//! second one first, and then every `[x]` in the document leads somewhere else, though no character of
//! any link or definition was changed. A change that would do that is refused.

use std::collections::BTreeMap;

use pulldown_cmark::{Options, Parser};

/// The parts of Markdown omriss reads: the outline's metadata blocks (a definition inside one is not
/// one) and what the preview shows (a footnote definition is not a link definition).
fn options() -> Options {
    Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS
        | Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
}

/// Each label (without regard to case) and where it leads.
fn destinations(source: &str) -> BTreeMap<String, String> {
    // The parser keeps the first definition of each label, which is the one that counts.
    Parser::new_ext(source, options())
        .reference_definitions()
        .iter()
        .map(|(label, definition)| (label.to_lowercase(), definition.dest.to_string()))
        .collect()
}

/// Whether every link reference label leads, in `after`, where it led in `before`.
pub(super) fn keeps_link_destinations(before: &str, after: &str) -> bool {
    destinations(before) == destinations(after)
}
