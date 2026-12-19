//! Whether a command can run now, and if not, why (RFC-081 §11.1.6).
//!
//! **One check.** The dispatcher asks [`refusal`] before it does anything, and Quick Actions asks it to
//! decide what to show disabled and with what sentence. The reason comes from the same check that refuses
//! the command, so the two cannot disagree: a listed command is disabled exactly when the dispatcher would
//! refuse it, and each refusal is a sentence the user can act on, never silence (RFC-053).

use super::commands::Command;
use super::text_size::TextSize;
use crate::editor::view_state::ViewMode;
use crate::session::EditorSession;

/// Where the application is, as far as what a command can do depends on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Situation {
    /// A document is open (not the welcome page).
    pub document_open: bool,
    /// A section is focused in the Writing Area (not the overview).
    pub focused: bool,
    /// The plain file text is shown.
    pub raw: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    /// A larger text size is offered (RFC-081 §12.1).
    pub can_larger_text: bool,
    /// A smaller text size is offered.
    pub can_smaller_text: bool,
    /// The text size is not the normal one.
    pub can_normal_text: bool,
}

impl Situation {
    /// The situation of `session`. `pending` is typing the section does not hold yet: it is one step Undo can
    /// take back, and it ends the redo history (0.18.0 E.1).
    pub fn of(session: &EditorSession, pending: bool) -> Self {
        Situation {
            document_open: session.document_open(),
            focused: matches!(session.view_mode(), ViewMode::Focus(_)),
            raw: session.is_raw(),
            can_undo: session.can_undo() || pending,
            can_redo: session.can_redo() && !pending,
            can_go_back: session.can_go_back(),
            can_go_forward: session.can_go_forward(),
            // Until the size is said: everything is possible.
            can_larger_text: true,
            can_smaller_text: true,
            can_normal_text: true,
        }
    }

    /// The same, at the text size now chosen: past either end of the offered sizes the step is not possible, and
    /// the normal size is not asked for when it is already the one.
    pub fn with_text_size(self, size: TextSize) -> Self {
        Situation {
            can_larger_text: size.larger().is_some(),
            can_smaller_text: size.smaller().is_some(),
            can_normal_text: size != TextSize::NORMAL,
            ..self
        }
    }
}

/// The catalog key of the sentence that says why `command` cannot run in `situation`, or `None` when it can.
///
/// A sentence says what to do, not only what is wrong ("Open a file first").
pub fn refusal(command: Command, situation: &Situation) -> Option<&'static str> {
    let s = situation;
    match command {
        Command::Undo if !s.can_undo => Some("palette.why.nothing_to_undo"),
        Command::Redo if !s.can_redo => Some("palette.why.nothing_to_redo"),
        Command::Back if !s.can_go_back => Some("palette.why.nowhere_back"),
        Command::Forward if !s.can_go_forward => Some("palette.why.nowhere_forward"),
        Command::UpOneLevel if !s.raw && !s.focused => Some(if s.document_open {
            // The sentence the status line has always said for it.
            "status.no_level_above"
        } else {
            "palette.why.no_document"
        }),
        Command::ToggleRaw
        | Command::Search
        | Command::ToggleDocumentMap
        | Command::DocumentStatistics
            if !s.document_open =>
        {
            Some("palette.why.no_document")
        }
        Command::TogglePreview if !s.document_open => Some("palette.why.no_document"),
        Command::TogglePreview if !s.focused || s.raw => Some("palette.why.preview_needs_section"),
        Command::LargerText if !s.can_larger_text => Some("palette.why.largest_text"),
        Command::SmallerText if !s.can_smaller_text => Some("palette.why.smallest_text"),
        Command::NormalText if !s.can_normal_text => Some("palette.why.normal_text"),
        // Moving between areas needs the areas: with no document there is only the toolbar.
        Command::GoToMap | Command::GoToWriting | Command::NextArea | Command::PreviousArea
            if !s.document_open =>
        {
            Some("palette.why.no_document")
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
