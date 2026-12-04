//! RFC-090, the source guards: no field omriss edits has a `value:`, each is created with
//! a text frozen at its creation, and nothing writes a field's signal past the field.
//! (The draft's writers are `draft_set_tests`'.)

use std::fs;

use crate::source_scan::{production_code, scan, ui_layer_files};

/// A field the user types into, as it stands in the source: its first line and the lines up
/// to the brace that closes it.
struct Field {
    place: String,
    lines: Vec<String>,
}

/// Every `input { … }` and `textarea { … }` element in `text`'s production code.
fn fields(place: &str, text: &str) -> Vec<Field> {
    let lines = production_code(text);
    let mut out = Vec::new();
    for (at, (number, line)) in lines.iter().enumerate() {
        let open = line.trim();
        if open != "input {" && open != "textarea {" {
            continue;
        }
        let mut depth = 0i32;
        let mut body = Vec::new();
        for (_, inner) in &lines[at..] {
            body.push(inner.trim().to_string());
            depth += inner.matches('{').count() as i32;
            depth -= inner.matches('}').count() as i32;
            if depth == 0 {
                break;
            }
        }
        out.push(Field {
            place: format!("{place}:{number}"),
            lines: body,
        });
    }
    out
}

fn all_fields() -> Vec<Field> {
    ui_layer_files()
        .iter()
        .flat_map(|path| {
            let text = fs::read_to_string(path).unwrap();
            fields(&path.display().to_string(), &text)
        })
        .collect()
}

impl Field {
    fn has(&self, start: &str) -> bool {
        self.lines.iter().any(|l| l.starts_with(start))
    }

    /// A field the user types into: not the hidden report sink, not a radio button.
    fn takes_text(&self) -> bool {
        !self
            .lines
            .iter()
            .any(|l| l == r#"r#type: "hidden","# || l == r#"r#type: "radio","#)
    }
}

/// The eight fields of RFC-090 §3.5: five that feed a draft, search, Quick Actions, and
/// the section title dialog.
const FIELDS: usize = 8;

#[test]
fn no_field_that_takes_text_has_a_value_attribute() {
    let typed: Vec<_> = all_fields().into_iter().filter(Field::takes_text).collect();
    assert_eq!(
        typed.len(),
        FIELDS,
        "the fields that take text changed; a new one follows RFC-090 and is counted here: {:?}",
        typed.iter().map(|f| &f.place).collect::<Vec<_>>()
    );
    let bad: Vec<_> = typed
        .iter()
        .filter(|f| f.has("value:") || f.has("\"value\":"))
        .map(|f| &f.place)
        .collect();
    assert!(
        bad.is_empty(),
        "`value:` is written by every render, over whatever was typed since (RFC-090 §3.1). \
         Create the field with `initial_value`, and change it with `field::show_text`: {bad:?}"
    );
}

/// `initial_value` is written again whenever its value changes, so it is bound to `first`,
/// a text taken once with `use_hook`. Quick Actions' query is the one field with no text of
/// its own.
#[test]
fn a_field_is_created_with_a_text_that_never_changes() {
    let typed: Vec<_> = all_fields().into_iter().filter(Field::takes_text).collect();
    let created: Vec<_> = typed.iter().filter(|f| f.has("initial_value")).collect();
    assert_eq!(created.len(), FIELDS - 1);
    for field in created {
        // The mark by which the page puts a new field's caret at the end of its text.
        assert!(
            field.has("\"data-created-with-text\": \"true\","),
            "{}: mark the field `data-created-with-text`",
            field.place
        );
        assert!(
            field
                .lines
                .iter()
                .any(|l| l == r#"initial_value: "{first}","#),
            "{}: bind `initial_value` to a text frozen at creation",
            field.place
        );
    }
    let (_, frozen) = scan(&["let first = use_hook("], |_| false);
    assert_eq!(frozen.len(), FIELDS - 1, "{frozen:?}");
}

/// RFC-090 §8.1.3: a write addresses one field by its identity, so every field that feeds
/// a draft has one, from the component that holds it.
#[test]
fn every_draft_field_has_an_identity() {
    let drafts: Vec<_> = all_fields()
        .into_iter()
        .filter(|f| f.has("\"data-draft-area\""))
        .collect();
    assert_eq!(drafts.len(), 5);
    for field in &drafts {
        assert!(
            field.has("\"data-draft-field\": \"{field}\","),
            "{}: give the field its identity",
            field.place
        );
    }
    let (_, registered) = scan(&["let field = use_draft_field(Slot::"], |_| false);
    assert_eq!(registered.len(), drafts.len(), "{registered:?}");
}

/// The short fields' texts are signals of their own, and only their fields set them.
#[test]
fn a_short_fields_text_is_set_only_by_its_field() {
    let (_, writes) = scan(
        &["query.set(", "query.write(", "title.set(", "title.write("],
        |_| false,
    );
    let (_, from_fields) = scan(
        &[
            "oninput: move |evt| query.set(evt.value()),",
            "oninput: move |evt| title.set(evt.value()),",
            "query.set(evt.value());",
        ],
        |_| false,
    );
    assert_eq!(writes, from_fields, "a write past the field (RFC-090 §3.4)");
    assert_eq!(
        writes.len(),
        3,
        "search, Quick Actions, the title: {writes:?}"
    );
}

#[test]
fn the_scanner_sees_a_value_attribute_and_not_a_value_in_a_handler() {
    let bad = fields(
        "x",
        "rsx! {\n    input {\n        value: \"{q}\",\n        oninput: move |e| { q.set(e.value()) },\n    }\n}\n",
    );
    assert!(bad[0].takes_text() && bad[0].has("value:"));
    let good = fields(
        "x",
        "textarea {\n    oninput: move |e| received(d, e.value()),\n}\nlet value: String = x;\n",
    );
    assert!(good.len() == 1 && !good[0].has("value:"));
}

/// Without the page's script a new field's caret is at its start, and typing lands before
/// the text instead of after it.
#[test]
fn the_host_installs_the_fields_script() {
    let (_, installed) = scan(&["    use_field_script();"], |_| false);
    assert_eq!(installed.len(), 1, "{installed:?}");
    assert!(installed[0].contains("shell/app.rs"), "{installed:?}");
}
