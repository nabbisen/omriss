//! A sentence that holds the user's own text (RFC-079 §9 item 2): **one rule**. The sentence is the interface's,
//! in the interface's language; the user's part (a file's path, a title) is **its own element with `lang=""`**,
//! and a name in its own language (a language's, in itself, RFC-092 §12.2) is its own element with that language's tag,
//! so a screen reader does not speak a Japanese file name in English, or an English one in Japanese. The words
//! around it are plain text of the element that holds the sentence, and that element stays one element: a
//! description a dialog points at (`aria-describedby`) is read as one.

use dioxus::prelude::*;
use omriss_ui::i18n::Piece;

/// The pieces of a sentence ([`omriss_ui::i18n::t_pieces`]), the user's own text as elements of its own.
#[component]
pub fn SentenceText(pieces: Vec<Piece>) -> Element {
    rsx! {
        for piece in pieces {
            match piece {
                Piece::Words(words) => rsx! { "{words}" },
                Piece::Theirs(theirs) => rsx! {
                    span { class: "users-text", lang: "", "{theirs}" }
                },
                // A name in its own language (a language's, in itself): not the user's and not the sentence's.
                Piece::In(tag, name) => rsx! {
                    span { class: "language-name", lang: "{tag}", "{name}" }
                },
            }
        }
    }
}
