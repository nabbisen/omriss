//! RFC-090 §14.3, §15: late keys after a commit that left the field's text apart from the document.
//!
//! A section's field holds its body. A commit can leave that body holding something else than the text
//! committed: a typed heading splits it, an unclosed code block takes in what follows. Keys that arrive
//! in the field after such a commit cannot be committed as "the section's text": what was committed
//! would be written a second time, or what follows would be deleted. So **only the late keys** are
//! written, where they were typed, and nothing already committed is written again.

use omriss_core::{
    ByteRange, DocumentFormat, DocumentRevision, NodeId, document_newline, normalize_to_lf,
};

use super::EditorSession;
use crate::editor::raw_text::{source_offset_from_start, text_area_edit_after};
use crate::editor::structure_change::Operation;

/// Where committed text is: a revision, its first byte there, and the bytes.
type Lies = (DocumentRevision, usize, String);

/// Text that was committed from a section's field, and where it is.
#[derive(Debug, Clone)]
pub struct CommittedText {
    node: NodeId,
    /// As the field held it, with `\n` line ends.
    text: String,
    /// `None` once its place cannot be said.
    at: Option<Lies>,
    /// The text's first line end is the heading's, not the section's: the heading was the file's
    /// last line and had none (§17.2). `at` is where the rest of the text is.
    gave_a_line_end: bool,
    /// Keys of this burst were not made: nothing more of it is written (§17.3).
    not_made: bool,
}

/// What of a field's text is in the section: all of it, or all but the line end it gave the heading.
fn in_the_section(text: &str, gave_a_line_end: bool) -> &str {
    match text.strip_prefix('\n') {
        Some(rest) if gave_a_line_end => rest,
        _ => text,
    }
}

/// What became of late keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LateKeys {
    /// Written where they were typed.
    Placed,
    /// Their place had changed and they were one run of new text: that run was added at the end of
    /// the section on screen (§15, "C").
    AtEnd,
    /// Their place had changed and they were more than that (a deletion, a replacement, typing in
    /// two places), or the run could not be added: nothing was written (§16.1).
    NotMade,
    /// There was nothing to write.
    Nothing,
}

impl CommittedText {
    /// Whether this is what a field holding `text` was committed from.
    pub fn is_of(&self, text: &str) -> bool {
        self.text == normalize_to_lf(text)
    }

    /// For a document whose text at `to` is byte for byte what it was at `from` (an action that was
    /// taken back).
    pub fn rebased(mut self, from: DocumentRevision, to: DocumentRevision) -> Self {
        if let Some((revision, ..)) = &mut self.at
            && *revision == from
        {
            *revision = to;
        }
        self
    }
}

impl EditorSession {
    /// After a commit of `committed` from the focused section's field: `Some` when that section no
    /// longer holds it (a line end the commit added after it aside).
    pub fn committed_apart(&self, committed: &str) -> Option<CommittedText> {
        if self.format != DocumentFormat::Markdown || self.raw_editing() {
            return None;
        }
        let node = self.view.focused()?;
        let range = self.document.outline().node(node)?.body_range;
        let source = self.document.source();
        let text = normalize_to_lf(committed);
        let body = normalize_to_lf(&source[range.as_range()]);
        let holds = body
            .strip_prefix(text.as_str())
            .is_some_and(|rest| rest.bytes().all(|b| b == b'\n'));
        if holds {
            return None;
        }
        let rest = &source[range.start..];
        let after = normalize_to_lf(rest);
        let gave_a_line_end = !after.starts_with(text.as_str());
        let there = in_the_section(&text, gave_a_line_end);
        // Neither all of it nor all but the heading's line end: its place cannot be said.
        let found = !gave_a_line_end || (text.starts_with('\n') && after.starts_with(there));
        let at = found.then(|| {
            let end = source_offset_from_start(rest, there.len());
            (
                self.document.revision(),
                range.start,
                rest[..end].to_string(),
            )
        });
        Some(CommittedText {
            node,
            text,
            at,
            gave_a_line_end,
            not_made: false,
        })
    }

    /// Writes what `held` (the field's text) adds to `committed`, as one ordinary undoable edit.
    /// Returns what happened, and what the field's text is now committed as, for keys later still.
    pub fn apply_late_keys(
        &mut self,
        committed: &CommittedText,
        held: &str,
    ) -> (LateKeys, CommittedText) {
        let text = normalize_to_lf(held);
        let mut next = CommittedText {
            node: committed.node,
            text: text.clone(),
            at: None,
            gave_a_line_end: committed.gave_a_line_end && text.starts_with('\n'),
            not_made: committed.not_made,
        };
        if committed.not_made {
            return (LateKeys::NotMade, next);
        }
        if text == committed.text {
            next.at = committed.at.clone();
            return (LateKeys::Nothing, next);
        }
        let there = in_the_section(&text, committed.gave_a_line_end);
        if let Some(at) = self.place_late_keys(committed, there) {
            next.at = at;
            return (LateKeys::Placed, next);
        }
        match inserted(&committed.text, &text) {
            Some(run) if self.add_at_end(committed.node, run) => (LateKeys::AtEnd, next),
            _ => {
                next.not_made = true;
                (LateKeys::NotMade, next)
            }
        }
    }

    /// Where they were typed, or `None` when that cannot be said. The inner value is where the
    /// field's whole text now is.
    fn place_late_keys(&mut self, committed: &CommittedText, held: &str) -> Option<Option<Lies>> {
        let (revision, start, bytes) = committed.at.as_ref()?;
        let source = self.document.source();
        let before = source.get(..*start).unwrap_or("");
        let first = self.document.map_offset_since(*revision, *start);
        let Some(edit) = text_area_edit_after(before, bytes, held, document_newline(source)) else {
            // Only the line end the heading has was taken out of the field: nothing to change.
            return Some(first.map(|first| (self.document.revision(), first, bytes.clone())));
        };
        let from = self
            .document
            .map_offset_since(*revision, start + edit.range.start)?;
        let to = self
            .document
            .map_offset_since(*revision, start + edit.range.end)?;
        // The keys took the place of what is still there, and nothing else.
        if source.get(from..to) != bytes.get(edit.range.clone()) {
            return None;
        }
        let range = ByteRange::new(from, to).ok()?;
        let now = [
            &bytes[..edit.range.start],
            &edit.replacement,
            &bytes[edit.range.end..],
        ]
        .concat();
        let pending = self.begin_change(Operation::BodyCommit);
        let base = self.document.revision();
        self.document
            .replace_range(range, edit.replacement, base)
            .ok()?;
        self.finish_change(pending);
        self.prune_dead_history();
        Some(first.map(|first| (self.document.revision(), first, now)))
    }

    /// At the end of the text of the section on screen, or of the one they were typed in when none is
    /// on screen.
    fn add_at_end(&mut self, typed_in: NodeId, keys: &str) -> bool {
        let outline = self.document.outline();
        let node = self
            .view
            .focused()
            .filter(|&id| outline.contains(id))
            .unwrap_or(typed_in);
        let Ok(snapshot) = self.document.focus_snapshot(node) else {
            return false;
        };
        let draft = format!("{}{keys}", normalize_to_lf(&snapshot.body));
        self.commit_focused_body(&snapshot, draft).is_ok()
    }
}

#[cfg(test)]
mod tests;

/// The one run of text that `now` has and `then` does not, when that is the whole difference.
/// Anything else would write again what is already written, or take out what cannot be found.
fn inserted<'a>(then: &str, now: &'a str) -> Option<&'a str> {
    let head: usize = then
        .chars()
        .zip(now.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    let tail: usize = then[head..]
        .chars()
        .rev()
        .zip(now[head..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    (head + tail == then.len()).then(|| &now[head..now.len() - tail])
}
