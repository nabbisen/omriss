//! Status bar (RFC-010, RFC-029).
//!
//! Shows: status message (polite/assertive live region) · dirty marker ·
//! file name. Statistics and line-ending details are omitted to reduce noise
//! for new users (less-is-more design principle).

use dioxus::prelude::*;
use omriss_ui::EditorSession;

use crate::draft_sync;
use crate::sentence::SentenceText;
use omriss_ui::i18n::{Locale, Piece, pieces_text, t};

/// The pieces of the sentence the status line holds now, when it holds one with the user's own text in it (RFC-079 §9
/// item 2, RFC-092 §12 item 4): a title that was dragged is its own element with `lang=""`, so that a screen reader does
/// not speak it in the interface's language. The line itself is one string (a key, or a sentence made of one); the
/// pieces are kept beside it with the sentence they make, and are used only while the line still says exactly that: a
/// later message of any kind, from anywhere, makes them stale without anyone having to clear them.
static SAID_WITH_THEIRS: GlobalSignal<Vec<Piece>> = Signal::global(Vec::new);

/// Says a sentence that holds the user's own text on the status line: the line becomes the sentence as it reads, and
/// the page draws the user's part as an element of its own.
pub fn say_pieces(mut status: Signal<String>, pieces: Vec<Piece>) {
    let text = pieces_text(&pieces);
    *SAID_WITH_THEIRS.write() = pieces;
    status.set(text);
}

/// The pieces of the status line's message, if it is the sentence that was said with them.
fn pieces_of(message: &str) -> Option<Vec<Piece>> {
    let said = SAID_WITH_THEIRS.read();
    (!said.is_empty() && pieces_text(&said) == message).then(|| said.clone())
}

/// A save the disk did not confirm is not an error, and it needs the reader (RFC-080 §5.4.8, RFC-068 §9): it stays
/// until it is dismissed.
fn needs_dismissing(key: &str) -> bool {
    key == "status.saved_unconfirmed"
}

fn is_error_key(key: &str) -> bool {
    key.starts_with("error.")
}

/// Whether the message **waits for the reader** (RFC-080 §5.4.8, RFC-081 §13 item 1): an error, or a save the
/// disk did not confirm. It is never replaced by a routine message (a refused key, a text size, a count of
/// words): those have a line of their own. It goes when it is dismissed, or when a save succeeds.
pub(crate) fn waits_for_the_reader(key: &str) -> bool {
    is_error_key(key) || needs_dismissing(key)
}

/// A save that was confirmed: what a waiting message about a save was waiting for.
fn settles_a_waiting_message(key: &str) -> bool {
    key == "status.saved"
}

/// A path as text, cut after its last separator: the directory (with the separator) and the file
/// name. Either separator counts, on every platform: a path from another system is still a path.
pub(crate) fn split_path(path: &str) -> (&str, &str) {
    match path.rfind(['/', '\\']) {
        Some(i) => path.split_at(i + 1),
        None => ("", path),
    }
}

/// The status messages that say the document was saved (`save_outcome` sets them).
pub(crate) fn says_saved(key: &str) -> bool {
    matches!(key, "status.saved" | "status.saved_unconfirmed")
}

#[component]
pub fn StatusBar(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    status: Signal<String>,
    draft: Signal<String>,
    on_save_as: EventHandler<()>,
) -> Element {
    let lang = *locale.read();
    // The one rule for "unsaved" (RFC-088 §10): typing not yet in the document counts, and so
    // does an input that never arrived.
    let dirty = draft_sync::is_unsaved(&session, &draft);
    // The path is the file's own bytes; only here, to be read, does it become text.
    let file = session
        .read()
        .file_path()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    // A path the document portal made (Flatpak) says nothing to a reader: its file name alone is shown (RFC-074 §8.2).
    let file = omriss_ui::shown_path(&file).to_string();
    let (dir, name) = split_path(&file);
    let raw = session.read().is_raw();

    let key = status.read().clone();
    // The message that waits for the reader is kept here while routine messages come and go in the one status slot
    // (RFC-081 §13 item 1): every write of the slot is seen by this effect, so no writer has to know of the rule.
    let mut waiting: Signal<Option<String>> = use_signal(|| None);
    use_effect(move || {
        let said = status.read().clone();
        if waits_for_the_reader(&said) {
            waiting.set(Some(said));
        } else if settles_a_waiting_message(&said) {
            waiting.set(None);
        }
    });
    // What is said as the page is drawn counts before the effect has run.
    let waiting_key: Option<String> = if waits_for_the_reader(&key) {
        Some(key.clone())
    } else if settles_a_waiting_message(&key) {
        None
    } else {
        waiting.read().clone()
    };
    // "Saved" was true when it was said. Once anything is unsaved the line does not repeat it.
    let routine_msg = if waits_for_the_reader(&key) || (dirty && says_saved(&key)) {
        String::new()
    } else {
        t(lang, key.as_str()).to_string()
    };
    // A sentence with the user's own text in it keeps that text apart (it has no key, so `t` gave it back as it is).
    let routine_pieces = if routine_msg.is_empty() {
        None
    } else {
        pieces_of(&routine_msg)
    };
    // The line's words as one text, unless the page draws them as pieces (the same words, once).
    let plain_msg = if routine_pieces.is_some() {
        String::new()
    } else {
        routine_msg
    };
    let waiting_msg = waiting_key
        .as_deref()
        .map(|k| t(lang, k).to_string())
        .unwrap_or_default();
    let is_error = waiting_key.as_deref().is_some_and(is_error_key);
    let is_save_error = waiting_key.as_deref() == Some("error.save_failed");

    // RFC-071: an outline change the last edit did not intend. Non-modal — the
    // edit succeeded and may be what the user meant. The region is always
    // rendered and only its content changes, because a live region inserted
    // already filled is not reliably announced.
    let structure_notice = session
        .read()
        .structure_change()
        .map(|change| change.sentences(lang))
        .unwrap_or_default();

    rsx! {
        div {
            class: "structure-notice",
            role: "status",
            "aria-live": "polite",
            "aria-atomic": "true",
            for sentence in structure_notice.iter() {
                span { "{sentence}" }
            }
            // It stays until it is dismissed or acted on (RFC-080 §5.4.8): Undo is the action, closing is the other.
            if !structure_notice.is_empty() {
                button {
                    class: "status-action",
                    onclick: move |_| session.write().dismiss_structure_change(),
                    {t(lang, "status.dismiss")}
                }
            }
        }
        footer { class: "statusbar", "aria-label": t(lang, "aria.status_bar"),
            if is_error {
                span {
                    "aria-live": "assertive",
                    "aria-atomic": "true",
                    class: "status-error",
                    {waiting_msg.clone()}
                    if is_save_error {
                        " "
                        button {
                            class: "status-action",
                            onclick: move |_| on_save_as.call(()),
                            {t(lang, "menu.file.save_as")}
                        }
                    }
                    // A failed save, a refused edit: it stays until it is dismissed or acted on (RFC-080 §5.4.8).
                    button {
                        class: "status-action",
                        onclick: move |_| {
                            waiting.set(None);
                            status.set("status.ready".into());
                        },
                        {t(lang, "status.dismiss")}
                    }
                }
            } else if waiting_key.is_some() {
                span { "aria-live": "assertive", "aria-atomic": "true", class: "status-attention",
                    {waiting_msg.clone()}
                    button {
                        class: "status-action",
                        onclick: move |_| {
                            waiting.set(None);
                            status.set("status.ready".into());
                        },
                        {t(lang, "status.dismiss")}
                    }
                }
            }
            // The routine messages have their own line (a region of its own), so that a refused key is announced
            // and the message that waits is neither replaced nor announced again.
            span { class: "status-routine", "aria-live": "polite", "aria-atomic": "true",
                "{plain_msg}"
                if let Some(pieces) = routine_pieces {
                    SentenceText { pieces }
                }
            }
            if raw {
                span { class: "raw-badge", {t(lang, "raw.title")} }
            }
            if dirty {
                span { class: "dirty", {t(lang, "status.unsaved")} }
            }
            if !file.is_empty() {
                // Two spans (RFC-088 §11): the directory gives way when the bar is short, the file
                // name never does. Together they read as the whole path, which the title also holds
                // for when the directory is cut off (RFC-079 §7.2).
                // A file's name and its folders are the user's own words (RFC-079 §8.1).
                span { class: "file", lang: "", title: "{file}",
                    span { class: "file-dir", "{dir}" }
                    span { class: "file-name", "{name}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::split_path;

    #[test]
    fn a_path_is_cut_after_its_last_separator_and_reads_whole_again() {
        for (path, dir, name) in [
            ("/home/me/notes/essay.md", "/home/me/notes/", "essay.md"),
            (
                r"C:\Users\me\notes\essay.md",
                r"C:\Users\me\notes\",
                "essay.md",
            ),
            ("essay.md", "", "essay.md"),
            ("/essay.md", "/", "essay.md"),
            ("/tmp/日本語/ノート.md", "/tmp/日本語/", "ノート.md"),
        ] {
            let (d, n) = split_path(path);
            assert_eq!((d, n), (dir, name), "{path}");
            assert_eq!(
                format!("{d}{n}"),
                path,
                "the two spans read as the whole path"
            );
        }
    }
}
