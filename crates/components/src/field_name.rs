//! The words of a field that holds the user's own text (RFC-079 §9 item 1).
//!
//! The field says `lang=""`: its text is of no known language. Its **name** and its **hint** are the interface's
//! words, and an attribute of the field (`aria-label`, `placeholder`) takes the field's language, so a screen
//! reader would speak them as "language unknown". They are elements of their own, in the interface's language,
//! and the field points at them: `aria-labelledby` for the name, `aria-describedby` for a hint. Visually
//! hidden (the field is what the eye sees), and always before the field, outside every `lang=""` element.

use dioxus::prelude::*;

/// One piece of the interface's words that a field points at.
#[component]
pub(crate) fn FieldWords(id: &'static str, text: String) -> Element {
    rsx! {
        span { id: "{id}", class: "visually-hidden", "{text}" }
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
}
