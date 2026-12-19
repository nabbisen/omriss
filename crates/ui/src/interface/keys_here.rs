//! "Keys here": the keys that work where the user was (RFC-081 §3.3, §11.1.7), and "All keyboard shortcuts".
//!
//! Information, not actions: a list under a heading. What is listed here is what the application does, and
//! `docs/src/keyboard-reference.md` is held to it by a test (§8.9), so a key cannot be written in one and not
//! in the other.

use super::availability::Situation;

/// An area of the window with keys of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    /// The cards of the whole-document overview.
    Overview,
    /// The Document Map's tree.
    Map,
    /// The Writing Area: a section's text.
    Writing,
    /// The plain file text.
    FileText,
    /// The search panel.
    Search,
    /// Keys that work everywhere.
    Everywhere,
}

impl Area {
    /// Every area, in the order "All keyboard shortcuts" lists them.
    pub const ALL: &'static [Area] = &[
        Area::Everywhere,
        Area::Overview,
        Area::Map,
        Area::Writing,
        Area::FileText,
        Area::Search,
    ];

    /// The catalog key of the area's name.
    pub const fn name_key(self) -> &'static str {
        match self {
            Area::Overview => "palette.area.overview",
            Area::Map => "palette.area.map",
            Area::Writing => "palette.area.writing",
            Area::FileText => "palette.area.file_text",
            Area::Search => "palette.area.search",
            Area::Everywhere => "palette.area.everywhere",
        }
    }

    /// The keys that work in this area and are not a command in the binding table: the key as written, and the
    /// catalog key of what it does. A key that is a command is shown with its command (Quick Actions), from the
    /// binding table.
    pub const fn keys(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Area::Overview => &[
                ("\u{2191} \u{2193}", "palette.key.overview.select"),
                ("Enter", "palette.key.overview.open"),
                ("Space", "palette.key.overview.space"),
            ],
            Area::Map => &[
                ("\u{2191} \u{2193}", "palette.key.map.move"),
                ("\u{2190} \u{2192}", "palette.key.map.fold"),
                ("Home End", "palette.key.map.ends"),
                ("Enter", "palette.key.map.open"),
            ],
            Area::Writing => &[
                ("Esc", "palette.key.writing.up"),
                ("Tab", "palette.key.writing.tab"),
            ],
            Area::FileText => &[("Esc", "palette.key.file_text.leave")],
            Area::Search => &[
                ("Esc", "palette.key.search.close"),
                ("Ctrl+F", "palette.key.search.again"),
            ],
            Area::Everywhere => &[("Ctrl+Z", "palette.key.undo_contract")],
        }
    }
}

/// The areas whose keys are "here": where focus was when Quick Actions opened, as far as the window's state says.
/// `search_open` is whether the search panel is shown; `map_visible` whether the Document Map is.
pub fn areas_here(situation: &Situation, search_open: bool, map_visible: bool) -> Vec<Area> {
    let mut here = Vec::new();
    if search_open {
        here.push(Area::Search);
    }
    if situation.raw {
        here.push(Area::FileText);
    } else if situation.focused {
        here.push(Area::Writing);
        if map_visible {
            here.push(Area::Map);
        }
    } else if situation.document_open {
        here.push(Area::Overview);
        if map_visible {
            here.push(Area::Map);
        }
    }
    here.push(Area::Everywhere);
    here
}

#[cfg(test)]
mod tests;
