//! The Settings dialog (RFC-083 §4, §15; 0.19.0 item 9).
//!
//! It replaces the gear popover. A real dialog (RFC-059 §12): focus stays inside, Esc closes it, and focus
//! goes back to what opened it. Every choice is **used and saved at once**; there is no Apply.
//!
//! The dialog knows nothing of the settings file. It is given what it shows ([`SettingsView`]) and says what
//! the user chose ([`SettingsEvent`]); the shell makes the change through the one writer. What asks first
//! (a clear, a turn-off that clears, a reset) is asked here, once, inside the dialog, and what was done can
//! be undone from the same place until the dialog closes (§4.6, §15 items 2 and 5).
//!
//! It shows: the language and the **text size** (both always visible, RFC-083 §4.2, RFC-080 §11.2), and two
//! disclosures, **Line wrapping** and **Recent files**. Colors, the font and the line spacing are the next
//! pieces of item 10 (RFC-080); a control that changes nothing is never shown.

use dioxus::prelude::*;
use omriss_ui::i18n::{Arg, Locale, t, t_args, t_pieces};

use crate::sentence::SentenceText;
use omriss_ui::{Colors, LineSpacing, Palette, TextSize, WritingFont};

/// Which language the user has chosen: one of the shipped ones, or "the same as my computer".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageChoice {
    /// No language is chosen: the one detected at start is used (RFC-083 §10.7).
    Computer,
    Chosen(Locale),
}

/// A part of the dialog that is closed until the user opens it (§4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Disclosure {
    /// The font for writing and the line spacing (RFC-080 §5.1): not always visible, but said when changed.
    Display,
    LineWrapping,
    RecentFiles,
}

impl Disclosure {
    pub const ALL: [Disclosure; 3] = [
        Disclosure::Display,
        Disclosure::LineWrapping,
        Disclosure::RecentFiles,
    ];

    /// The name the settings file keeps it under. Never changes: it is what "left open" is remembered by.
    pub const fn name(self) -> &'static str {
        match self {
            Disclosure::Display => "display",
            Disclosure::LineWrapping => "line_wrapping",
            Disclosure::RecentFiles => "recent_files",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.name() == name)
    }

    const fn title_key(self) -> &'static str {
        match self {
            Disclosure::Display => "settings.display.title",
            Disclosure::LineWrapping => "settings.wrap.title",
            Disclosure::RecentFiles => "settings.recent.title",
        }
    }
}

/// What the user last did here that Undo takes back, for the words beside the button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsDone {
    /// The list was cleared.
    Cleared,
    /// Remembering was turned off, and the list cleared with it.
    TurnedOff,
    /// The settings were reset.
    Reset,
}

/// What the dialog shows.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsView {
    pub language: LanguageChoice,
    /// The size of the text now.
    pub text_size: TextSize,
    /// The colors chosen now.
    pub colors: Colors,
    /// The font for writing now.
    pub writing_font: WritingFont,
    /// The line spacing now.
    pub line_spacing: LineSpacing,
    /// The palette the computer asks for: what "the same as my computer" is now.
    pub system_palette: Palette,
    /// The language the computer asks for: what "the same as my computer" is now.
    pub detected: Locale,
    /// Whether long lines wrap.
    pub wrap: bool,
    /// Whether recently opened files are remembered.
    pub remember: bool,
    /// How many files are in the list now.
    pub recent_count: usize,
    /// The disclosures that are open.
    pub open: Vec<Disclosure>,
    /// What can be undone, if anything.
    pub done: Option<SettingsDone>,
}

impl SettingsView {
    /// Settings inside `disclosure` that differ from their default: said on the disclosure, so that the app
    /// never looks different for a reason the user cannot see (§4.3).
    pub fn changed_in(&self, disclosure: Disclosure) -> usize {
        match disclosure {
            Disclosure::Display => {
                usize::from(self.writing_font != WritingFont::Mono)
                    + usize::from(self.line_spacing != LineSpacing::Normal)
            }
            Disclosure::LineWrapping => usize::from(!self.wrap),
            Disclosure::RecentFiles => usize::from(!self.remember),
        }
    }

    /// Whether Reset would change something: the settings it would change, in the order it names them.
    pub fn reset_would_change(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if self.language != LanguageChoice::Computer {
            names.push("settings.reset.language");
        }
        if self.text_size != TextSize::NORMAL {
            names.push("settings.reset.text_size");
        }
        if self.colors != Colors::Computer {
            names.push("settings.reset.colors");
        }
        if self.writing_font != WritingFont::Mono {
            names.push("settings.reset.writing_font");
        }
        if self.line_spacing != LineSpacing::Normal {
            names.push("settings.reset.line_spacing");
        }
        if !self.wrap {
            names.push("settings.reset.wrap");
        }
        if !self.remember {
            names.push("settings.reset.remember");
        }
        names
    }
}

/// What the user chose. The shell makes it, through the one writer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsEvent {
    Language(LanguageChoice),
    /// A size of the text, one of those offered.
    TextSize(TextSize),
    /// The colors: a palette, or the same as the computer's.
    Colors(Colors),
    /// The font for writing.
    WritingFont(WritingFont),
    /// The line spacing.
    LineSpacing(LineSpacing),
    Wrap(bool),
    /// Turn remembering on.
    RememberOn,
    /// Turn remembering off, **and clear the list** (the confirmation said so).
    RememberOff,
    ClearRecent,
    Reset,
    Undo,
    Disclosure(Disclosure, bool),
}

/// The buttons that ask a question: named, so that the layout check and the GUI scripts can press them.
const CLEAR_ID: &str = "settings-clear";
const RESET_ID: &str = "settings-reset";

/// A question the dialog has asked and is waiting on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asking {
    Clear,
    TurnOff,
    Reset,
}

#[component]
pub fn SettingsDialog(
    locale: Signal<Locale>,
    view: SettingsView,
    on_event: EventHandler<SettingsEvent>,
    on_close: EventHandler<()>,
) -> Element {
    let lang = *locale.read();
    let mut asking: Signal<Option<Asking>> = use_signal(|| None);
    let count = view.recent_count;

    // What is done is told and can be undone; a question is over once it is answered.
    let mut emit = move |event: SettingsEvent| {
        asking.set(None);
        on_event.call(event);
    };

    // The detected language is named in itself, in an element of its own (RFC-092 §12.2).
    let computer_label = t_pieces(
        lang,
        "settings.language.computer",
        &[(
            "language",
            Arg::In(view.detected.tag(), view.detected.native_name()),
        )],
    );
    let reset_names = view.reset_would_change();

    rsx! {
        div {
            class: "modal-overlay",
            "data-focus-scope": "contain",
            role: "dialog",
            "aria-modal": "true",
            "aria-labelledby": "settings-title",
            tabindex: "-1",
            onkeydown: move |event| {
                // While an input method composes, Esc is its key (RFC-081 §9.3).
                if crate::input_method_has_the_key(&event.data()) {
                    return;
                }
                // Drawn over the page, like any dialog: no undo of the document happens behind it, and
                // the engine's own is still prevented (0.18.0 D.1).
                if crate::history_keys::history_key_of(&event.data()).is_some() {
                    event.stop_propagation();
                    event.prevent_default();
                } else if event.data().key() == Key::Escape {
                    event.stop_propagation();
                    event.prevent_default();
                    // A question is closed first; the dialog the next time.
                    if asking.peek().is_some() {
                        asking.set(None);
                    } else {
                        on_close.call(());
                    }
                }
            },
            div { class: "modal settings-modal",
                h2 { id: "settings-title", {t(lang, "menu.settings")} }
                p { class: "hint-text", {t(lang, "dialog.settings.intro")} }

                // ── Language: always visible (§4.2) ─────────────────────────────
                fieldset { class: "settings-group",
                    legend { {t(lang, "menu.language")} }
                    for entry in Locale::ALL {
                        label { class: "settings-choice",
                            input {
                                r#type: "radio",
                                name: "settings-language",
                                checked: view.language == LanguageChoice::Chosen(*entry),
                                autofocus: view.language == LanguageChoice::Chosen(*entry),
                                value: entry.tag(),
                                // A click (the mouse, or an arrow key moving the choice) on what is not
                                // chosen yet; one on what is chosen changes nothing and says nothing.
                                onclick: {
                                    let choice = LanguageChoice::Chosen(*entry);
                                    move |_| {
                                        if view.language != choice {
                                            emit(SettingsEvent::Language(choice));
                                        }
                                    }
                                },
                            }
                            // Each language is named in itself, never translated (§4.2).
                            span { SentenceText { pieces: vec![entry.named_in_itself()] } }
                        }
                    }
                    label { class: "settings-choice",
                        input {
                            r#type: "radio",
                            name: "settings-language",
                            checked: view.language == LanguageChoice::Computer,
                            autofocus: view.language == LanguageChoice::Computer,
                            value: "computer",
                            onclick: move |_| {
                                if view.language != LanguageChoice::Computer {
                                    emit(SettingsEvent::Language(LanguageChoice::Computer));
                                }
                            },
                        }
                        span { SentenceText { pieces: computer_label } }
                    }
                }

                // ── Text size: always visible, each size written at its own size (RFC-080 §11.2) ──
                fieldset { class: "settings-group",
                    legend { {t(lang, "settings.text_size.title")} }
                    for size in TextSize::OFFERED {
                        label { class: "settings-choice",
                            input {
                                r#type: "radio",
                                name: "settings-text-size",
                                checked: view.text_size == size,
                                value: "{size.percent()}",
                                onclick: move |_| {
                                    if view.text_size != size {
                                        emit(SettingsEvent::TextSize(size));
                                    }
                                },
                            }
                            // At the size it names, whatever the text is at now: the page is `current`, the
                            // sample is `size`, so it is `size / current` of what is around it.
                            span {
                                class: "settings-size-sample",
                                style: "font-size: {sample_scale(size, view.text_size)}em",
                                {size_words(lang, size)}
                            }
                        }
                    }
                    p { class: "hint-text", {t(lang, "settings.text_size.help")} }
                }

                // ── Colors: always visible, each choice written in its own colors (RFC-080 §11.2) ──
                fieldset { class: "settings-group",
                    legend { {t(lang, "settings.colors.title")} }
                    for choice in Colors::ALL {
                        label { class: "settings-choice",
                            input {
                                r#type: "radio",
                                name: "settings-colors",
                                checked: view.colors == choice,
                                value: choice.attr(),
                                onclick: move |_| {
                                    if view.colors != choice {
                                        emit(SettingsEvent::Colors(choice));
                                    }
                                },
                            }
                            // The sample names its own palette, so the style sheet draws it as it will look;
                            // "the same as my computer" names `computer`, and is whatever the computer asks.
                            span {
                                class: "settings-swatch",
                                "data-colors": choice.attr(),
                                {colors_words(lang, choice, view.system_palette)}
                            }
                        }
                    }
                    p { class: "hint-text", {t(lang, "settings.colors.help")} }
                }

                // ── The disclosures (§4.3) ──────────────────────────────────────
                for disclosure in Disclosure::ALL {
                    {
                        let changed = view.changed_in(disclosure);
                        let is_open = view.open.contains(&disclosure);
                        let panel_id = format!("settings-panel-{}", disclosure.name());
                        rsx! {
                            div { class: "settings-disclosure",
                                button {
                                    class: "settings-disclosure-btn",
                                    "aria-expanded": "{is_open}",
                                    "aria-controls": "{panel_id}",
                                    onclick: move |_| emit(SettingsEvent::Disclosure(disclosure, !is_open)),
                                    span { "aria-hidden": "true", if is_open { "\u{25be} " } else { "\u{25b8} " } }
                                    {t(lang, disclosure.title_key())}
                                    if changed > 0 {
                                        span {
                                            class: "settings-changed",
                                            "aria-label": t_args(lang, "settings.changed.label", &[("count", &changed.to_string())]),
                                            " — "
                                            {t_args(lang, "settings.changed", &[("count", &changed.to_string())])}
                                        }
                                    }
                                }
                                if is_open {
                                    div { class: "settings-panel", id: "{panel_id}",
                                        match disclosure {
                                            Disclosure::Display => rsx! {
                                                fieldset { class: "settings-group",
                                                    legend { {t(lang, "settings.font.title")} }
                                                    for font in WritingFont::ALL {
                                                        label { class: "settings-choice",
                                                            input {
                                                                r#type: "radio",
                                                                name: "settings-font",
                                                                checked: view.writing_font == font,
                                                                value: font.attr(),
                                                                onclick: move |_| {
                                                                    if view.writing_font != font {
                                                                        emit(SettingsEvent::WritingFont(font));
                                                                    }
                                                                },
                                                            }
                                                            // Each name is set in its own font, so the choice is seen before it is made.
                                                            span {
                                                                class: "settings-font-sample",
                                                                "data-writing-font": font.attr(),
                                                                {t(lang, font.name_key())}
                                                            }
                                                        }
                                                    }
                                                    p { class: "hint-text", {t(lang, "settings.font.help")} }
                                                }
                                                fieldset { class: "settings-group",
                                                    legend { {t(lang, "settings.spacing.title")} }
                                                    for spacing in LineSpacing::ALL {
                                                        label { class: "settings-choice settings-spacing-choice",
                                                            input {
                                                                r#type: "radio",
                                                                name: "settings-spacing",
                                                                checked: view.line_spacing == spacing,
                                                                value: spacing.attr(),
                                                                onclick: move |_| {
                                                                    if view.line_spacing != spacing {
                                                                        emit(SettingsEvent::LineSpacing(spacing));
                                                                    }
                                                                },
                                                            }
                                                            span { class: "settings-spacing-name", {t(lang, spacing.name_key())} }
                                                            // The same words, at that spacing, in the font now chosen.
                                                            span {
                                                                class: "settings-spacing-sample",
                                                                "data-line-spacing": spacing.attr(),
                                                                "data-writing-font": view.writing_font.attr(),
                                                                {t(lang, "settings.sample.lines")}
                                                            }
                                                        }
                                                    }
                                                    p { class: "hint-text", {t(lang, "settings.spacing.help")} }
                                                }
                                            },
                                            Disclosure::LineWrapping => rsx! {
                                                Switch {
                                                    id: "settings-wrap",
                                                    label: t(lang, "settings.wrap.wrap").to_string(),
                                                    on: view.wrap,
                                                    on_word: t(lang, "settings.on").to_string(),
                                                    off_word: t(lang, "settings.off").to_string(),
                                                    onclick: move |_| emit(SettingsEvent::Wrap(!view.wrap)),
                                                }
                                                p { class: "hint-text", {t(lang, "settings.wrap.help")} }
                                            },
                                            Disclosure::RecentFiles => rsx! {
                                                Switch {
                                                    id: "settings-remember",
                                                    label: t(lang, "settings.recent.remember").to_string(),
                                                    on: view.remember,
                                                    on_word: t(lang, "settings.on").to_string(),
                                                    off_word: t(lang, "settings.off").to_string(),
                                                    onclick: move |_| {
                                                        if !view.remember {
                                                            emit(SettingsEvent::RememberOn);
                                                        } else if count > 0 {
                                                            asking.set(Some(Asking::TurnOff));
                                                        } else {
                                                            emit(SettingsEvent::RememberOff);
                                                        }
                                                    },
                                                }
                                                p { class: "hint-text", {t(lang, "settings.recent.help")} }
                                                p { class: "settings-count", {count_words(lang, count)} }
                                                if asking() == Some(Asking::TurnOff) {
                                                    Question {
                                                        text: forget_words(lang, "settings.recent.off_ask_one", "settings.recent.off_ask_many", count),
                                                        yes: t(lang, "settings.recent.off_yes").to_string(),
                                                        no: t(lang, "settings.recent.off_no").to_string(),
                                                        on_yes: move |()| emit(SettingsEvent::RememberOff),
                                                        on_no: move |()| asking.set(None),
                                                    }
                                                } else if asking() == Some(Asking::Clear) {
                                                    Question {
                                                        text: forget_words(lang, "settings.recent.clear_ask_one", "settings.recent.clear_ask_many", count),
                                                        yes: t(lang, "settings.recent.clear").to_string(),
                                                        no: t(lang, "settings.recent.keep").to_string(),
                                                        on_yes: move |()| emit(SettingsEvent::ClearRecent),
                                                        on_no: move |()| asking.set(None),
                                                    }
                                                } else {
                                                    button {
                                                        id: "{CLEAR_ID}",
                                                        disabled: count == 0,
                                                        onclick: move |_| asking.set(Some(Asking::Clear)),
                                                        {t(lang, "settings.recent.clear")}
                                                    }
                                                }
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // ── Reset (§4.6): names what it will change, asks once, can be undone ──
                div { class: "settings-reset",
                    if asking() == Some(Asking::Reset) {
                        div { class: "settings-question", role: "group", "aria-label": t(lang, "settings.reset"),
                            p { {t(lang, "settings.reset.ask")} }
                            ul {
                                for key in reset_names.iter() {
                                    li { {t(lang, key)} }
                                }
                            }
                            p { class: "hint-text", {t(lang, "settings.reset.recent_kept")} }
                            div { class: "modal-actions",
                                button { onclick: move |_| emit(SettingsEvent::Reset), {t(lang, "settings.reset.yes")} }
                                button { onclick: move |_| asking.set(None), {t(lang, "settings.reset.no")} }
                            }
                        }
                    } else {
                        button {
                            id: "{RESET_ID}",
                            disabled: reset_names.is_empty(),
                            "aria-describedby": if reset_names.is_empty() { "settings-reset-nothing" } else { "" },
                            onclick: move |_| asking.set(Some(Asking::Reset)),
                            {t(lang, "settings.reset")}
                        }
                        if reset_names.is_empty() {
                            span { class: "hint-text", id: "settings-reset-nothing", {t(lang, "settings.reset.nothing")} }
                        }
                    }
                }

                // ── What was done, and the way back ─────────────────────────────
                if let Some(done) = view.done {
                    div { class: "settings-done", role: "status",
                        span { {done_words(lang, done)} }
                        button { onclick: move |_| emit(SettingsEvent::Undo), {t(lang, "settings.undo")} }
                    }
                }

                div { class: "modal-actions",
                    button { onclick: move |_| on_close.call(()), {t(lang, "dialog.close")} }
                }
            }
        }
    }
}

/// A setting that is on or off, said in words as well as by its state: the label, then "On" or "Off".
#[component]
fn Switch(
    id: &'static str,
    label: String,
    on: bool,
    on_word: String,
    off_word: String,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let state = if on { &on_word } else { &off_word };
    rsx! {
        button {
            class: "settings-switch",
            id: "{id}",
            role: "switch",
            "aria-checked": "{on}",
            onclick: move |event| onclick.call(event),
            "{label}: {state}"
        }
    }
}

/// A question asked inside the dialog, with its two answers. The safe one is the second, and has focus.
#[component]
fn Question(
    text: String,
    yes: String,
    no: String,
    on_yes: EventHandler<()>,
    on_no: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "settings-question", role: "group", "aria-label": "{text}",
            p { "{text}" }
            div { class: "modal-actions",
                button { onclick: move |_| on_yes.call(()), "{yes}" }
                button { autofocus: true, onclick: move |_| on_no.call(()), "{no}" }
            }
        }
    }
}

/// The name of a choice of colors; the computer's says which palette it is now.
fn colors_words(lang: Locale, choice: Colors, system: Palette) -> String {
    match choice {
        Colors::Computer => t_args(
            lang,
            "settings.colors.computer",
            &[("palette", t(lang, system.name_key()))],
        ),
        Colors::Chosen(palette) => t(lang, palette.name_key()).to_string(),
    }
}

/// How big a size's sample is, in `em`, next to the text around it: the sample is at its own size, and the
/// page is at `current`.
pub(crate) fn sample_scale(size: TextSize, current: TextSize) -> String {
    format!(
        "{:.4}",
        f64::from(size.percent()) / f64::from(current.percent())
    )
}

/// "Large (125%)": the name and the percent, in the language.
fn size_words(lang: Locale, size: TextSize) -> String {
    t_args(
        lang,
        "settings.text_size.option",
        &[
            ("name", t(lang, size.name_key())),
            ("percent", &size.percent().to_string()),
        ],
    )
}

fn count_words(lang: Locale, count: usize) -> String {
    match count {
        0 => t(lang, "settings.recent.empty").to_string(),
        1 => t(lang, "settings.recent.count_one").to_string(),
        n => t_args(
            lang,
            "settings.recent.count_many",
            &[("count", &n.to_string())],
        ),
    }
}

/// "omriss will forget 3 files…": the sentence for one file, or for many.
fn forget_words(lang: Locale, one: &'static str, many: &'static str, count: usize) -> String {
    if count == 1 {
        t(lang, one).to_string()
    } else {
        t_args(lang, many, &[("count", &count.to_string())])
    }
}

fn done_words(lang: Locale, done: SettingsDone) -> String {
    t(
        lang,
        match done {
            SettingsDone::Cleared => "settings.recent.cleared",
            SettingsDone::TurnedOff => "settings.recent.turned_off",
            SettingsDone::Reset => "settings.reset.done",
        },
    )
    .to_string()
}

#[cfg(test)]
mod tests;
