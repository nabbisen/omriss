//! Section-title dialog for Document Map structure actions (RFC-049).

use crate::field_name::FieldWords;
use dioxus::prelude::*;
use omriss_ui::i18n::{Locale, t};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionTitleChoice {
    Confirm(String),
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionTitleAction {
    AddTopLevel,
    AddInside,
    AddAfter,
    Rename,
}

impl SectionTitleAction {
    fn title_key(self) -> &'static str {
        match self {
            Self::AddTopLevel => "dialog.section_title.add_top_level.title",
            Self::AddInside => "dialog.section_title.add_inside.title",
            Self::AddAfter => "dialog.section_title.add_after.title",
            Self::Rename => "dialog.section_title.rename.title",
        }
    }

    fn confirm_key(self) -> &'static str {
        match self {
            Self::AddTopLevel | Self::AddInside | Self::AddAfter => {
                "dialog.section_title.add.confirm"
            }
            Self::Rename => "dialog.section_title.rename.confirm",
        }
    }
}

#[component]
pub fn SectionTitleDialog(
    locale: Signal<Locale>,
    action: SectionTitleAction,
    initial_title: String,
    on_choice: EventHandler<SectionTitleChoice>,
) -> Element {
    let lang = *locale.read();
    let mut title = use_signal(move || initial_title);
    // The field is created with the title, and no render writes it again (RFC-090 §3.1).
    let first = use_hook(|| title.peek().clone());

    rsx! {
        div {
            class: "modal-overlay",
            "data-focus-scope": "contain",
            "data-focus-arrows": "true",
            role: "dialog",
            "aria-modal": "true",
            "aria-labelledby": "section-title-label",
            tabindex: "-1",
            div { class: "modal",
                h2 { id: "section-title-label", {t(lang, action.title_key())} }
                FieldWords {
                    id: "name-section-title",
                    text: t(lang, "dialog.section_title.label").to_string(),
                    shown: true,
                }
                input {
                    class: "search-input split-dialog-input",
                    lang: "",
                    r#type: "text",
                    "aria-labelledby": "name-section-title",
                    "data-created-with-text": "true",
                    initial_value: "{first}",
                    oninput: move |evt| title.set(evt.value()),
                    onkeydown: move |evt| {
                        use keyboard_types::Code;
                        // While an input method composes, Enter confirms the conversion and Esc
                        // cancels it: they are its keys, not the dialog's (RFC-081 §9.3). The
                        // everyday case in Japanese.
                        if crate::input_method_has_the_key(&evt.data()) {
                            return;
                        }
                        match evt.data().code() {
                            // Handled here, so it must not also reach `div.app`:
                            // the dialog has closed by the time it bubbles, and
                            // Enter and Escape are shortcuts there.
                            Code::Enter if !title.read().trim().is_empty() => {
                                evt.stop_propagation();
                                let t = title.read().trim().to_string();
                                on_choice.call(SectionTitleChoice::Confirm(t));
                            }
                            Code::Escape => {
                                evt.stop_propagation();
                                on_choice.call(SectionTitleChoice::Cancel);
                            }
                            _ => {}
                        }
                    },
                }
                div { class: "modal-actions",
                    button {
                        class: "primary",
                        disabled: title.read().trim().is_empty(),
                        onclick: {
                            move |_| {
                                let t = title.read().trim().to_string();
                                if !t.is_empty() {
                                    on_choice.call(SectionTitleChoice::Confirm(t));
                                }
                            }
                        },
                        {t(lang, action.confirm_key())}
                    }
                    button {
                        onclick: move |_| on_choice.call(SectionTitleChoice::Cancel),
                        {t(lang, "dialog.section_title.cancel")}
                    }
                }
            }
        }
    }
}
