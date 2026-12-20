//! The words of a field that holds the user's own text (RFC-079 §9 item 1).
//!
//! The field says `lang=""`: its text is of no known language. Its **name** and its **hint** are the interface's
//! words, and an attribute of the field (`aria-label`, `placeholder`) takes the field's language, so a screen
//! reader would speak them as "language unknown". They are elements of their own, in the interface's language,
//! and the field points at them: `aria-labelledby` for the name, `aria-describedby` for a hint. Visually
//! hidden (the field is what the eye sees), and always before the field, outside every `lang=""` element.

use dioxus::prelude::*;

/// One piece of the interface's words that a field points at. Hidden, or, with `shown`, **a label in sight**
/// (RFC-079 §10): a field whose only visible name was a placeholder shows its name, before it.
#[component]
pub(crate) fn FieldWords(id: &'static str, text: String, #[props(default)] shown: bool) -> Element {
    rsx! {
        span { id: "{id}", class: if shown { "field-label" } else { "visually-hidden" }, "{text}" }
    }
}

/// **One meaning of "empty"** (RFC-079 §11): empty to the eye. A section's body is usually the blank line that
/// separates it from the next heading, so a body of nothing but white space is a section with nothing in it. The hint
/// over the field and the paragraph that says how to begin both ask this, and nothing else asks what is empty.
pub(crate) fn empty_to_the_eye(text: &str) -> bool {
    text.trim().is_empty()
}

/// The words an **empty** field shows in its place (RFC-079 §10), in the interface's language, beside the field and
/// outside every `lang=""` element. Shown only while the field is **empty to the eye** (nothing but white space: a
/// section's body is the blank line that separates it from the next heading), and `aria-hidden`: the field's name already
/// says what it is for, and a screen reader does not read the same words twice. Its own component, over a memo of
/// one fact, so that typing renders it only when the field becomes empty or stops being so.
#[component]
pub(crate) fn FieldHint(
    /// The id of the words that name the field (`FieldWords`): the hint stands for them in sight.
    name: &'static str,
    draft: Signal<String>,
    text: String,
) -> Element {
    let empty = use_memo(move || empty_to_the_eye(&draft.read()));
    rsx! {
        if empty() {
            span {
                class: "field-hint",
                "aria-hidden": "true",
                "data-words-for": "{name}",
                "{text}"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_texts::elements_of_settled;

    fn host() -> Element {
        rsx! {
            FieldWords { id: "name-x", text: "Edit section text".to_string() }
        }
    }

    #[test]
    fn the_words_are_an_element_with_an_id_and_no_language_of_its_own() {
        let found = elements_of_settled(host);
        let words = found
            .iter()
            .find(|e| e.attr("id") == Some("name-x"))
            .expect("the element");
        assert_eq!(words.attr("class"), Some("visually-hidden"));
        assert_eq!(words.attr("lang"), None, "it takes the interface's");
        assert!(words.text.contains("Edit section text"), "{}", words.text);
    }

    fn label() -> Element {
        rsx! {
            FieldWords { id: "name-y", text: "Search".to_string(), shown: true }
        }
    }

    #[test]
    fn a_label_in_sight_is_not_the_hidden_class() {
        let found = elements_of_settled(label);
        let words = found
            .iter()
            .find(|e| e.attr("id") == Some("name-y"))
            .expect("the element");
        assert_eq!(words.attr("class"), Some("field-label"));
        assert_eq!(words.attr("lang"), None, "it takes the interface's");
    }

    #[test]
    fn empty_is_empty_to_the_eye() {
        for empty in ["", "\n", " \t\r\n\n", "\u{3000}"] {
            assert!(empty_to_the_eye(empty), "{empty:?}");
        }
        for text in ["a", "\n.\n", "\u{3042}"] {
            assert!(!empty_to_the_eye(text), "{text:?}");
        }
    }

    fn hint_over_nothing() -> Element {
        let draft = use_signal(String::new);
        rsx! {
            FieldHint { name: "name-x", draft, text: "Write here".to_string() }
        }
    }

    fn hint_over_blank_lines() -> Element {
        let draft = use_signal(|| "\n\n".to_string());
        rsx! {
            FieldHint { name: "name-x", draft, text: "Write here".to_string() }
        }
    }

    fn hint_over_text() -> Element {
        let draft = use_signal(|| "a".to_string());
        rsx! {
            FieldHint { name: "name-x", draft, text: "Write here".to_string() }
        }
    }

    #[test]
    fn the_hint_is_shown_while_the_field_is_empty_and_only_then() {
        let empty = elements_of_settled(hint_over_nothing);
        let hint = empty
            .iter()
            .find(|e| e.attr("data-words-for") == Some("name-x"))
            .expect("the hint of an empty field");
        assert_eq!(
            hint.attr("aria-hidden"),
            Some("true"),
            "the name says it already"
        );
        assert_eq!(hint.attr("lang"), None, "it takes the interface's");
        assert!(hint.text.contains("Write here"), "{}", hint.text);

        let blank = elements_of_settled(hint_over_blank_lines);
        assert!(
            blank
                .iter()
                .any(|e| e.attr("data-words-for") == Some("name-x")),
            "a section that is only the blank line before the next heading is empty to the eye"
        );

        let typed = elements_of_settled(hint_over_text);
        assert!(
            typed.iter().all(|e| e.attr("data-words-for").is_none()),
            "a field with text shows no hint"
        );
    }
}
