//! 0.18.0 D.1, level 2: the history keys are always prevented, act only from the
//! document's surfaces and the root, and apply pending typing before undoing it.
//!
//! The page is the shell's, as in `overview_keys_tests`, with Search, Quick Actions and a
//! title dialog open beside it. Keys are sent to mounted elements and bubble as they do in
//! the WebView. What the WebView itself would do with a key that was not prevented is the
//! GUI check `scripts/gui/regress-engine-undo.sh`.

use std::cell::Cell;

use dioxus::dioxus_core::ElementId;
use dioxus::prelude::*;
use keyboard_types::{Code, Modifiers};
use omriss_core::DocumentFormat;
use omriss_ui::i18n::Locale;
use omriss_ui::{EditorSession, FileTextProfile, ViewMode};

use crate::history_keys::history_key_of;
use crate::source_scan::production_code;
use crate::test_keys::{click, send, send_composing, send_printed, settle};
use crate::test_texts::{Rendered, elements_in};
use crate::{
    CommandPalette, DocumentMapPane, DocumentSurfaces, FocusedContentPane, HistoryKey,
    NO_ENGINE_HISTORY_HEAD, OverviewPane, RawSourceView, RootKeysEndHere, SearchPanel,
    SectionTitleAction, SectionTitleDialog, SettingsDialog, StatusBar, Toolbar, act_on_history,
    history_key, is_history_key,
};
use crate::{LanguageChoice, SettingsView};

const MARKDOWN: &str = "# One\n\nfirst\n\n## Inner\n\nd\n\n# Two\n\nsecond\n";

/// What the page opens: the format, the file's text, and which view.
#[derive(Clone, Copy)]
struct Opening {
    format: DocumentFormat,
    source: &'static str,
    view: View,
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Overview,
    /// The first card, or the JSON member of this name.
    Open(&'static str),
    Raw,
}

const OVERVIEW: Opening = Opening {
    format: DocumentFormat::Markdown,
    source: MARKDOWN,
    view: View::Overview,
};
const SECTION: Opening = Opening {
    view: View::Open("One"),
    ..OVERVIEW
};

thread_local! {
    static OPENING: Cell<Opening> = const { Cell::new(OVERVIEW) };
    static SIGNALS: Cell<Option<Signals>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
struct Signals {
    session: Signal<EditorSession>,
    draft: Signal<String>,
    status: Signal<String>,
}

fn opened() -> (EditorSession, String) {
    let opening = OPENING.with(Cell::get);
    let mut session = EditorSession::open_detected(
        opening.source.to_string(),
        None,
        FileTextProfile::detect(opening.source, false),
        opening.format,
    )
    .unwrap();
    let mut draft = String::new();
    match opening.view {
        View::Overview => session.show_outline(),
        View::Open(title) => {
            let id = session
                .outline_items()
                .into_iter()
                .find(|i| i.title == title)
                .unwrap_or_else(|| panic!("no {title}"))
                .id;
            session.focus(id).unwrap();
            draft = match session.current_snapshot() {
                Some(s) if opening.format == DocumentFormat::Markdown => s.body,
                _ => match session.focused_structured_content() {
                    Some(omriss_core::FocusedContent::StructuredValue {
                        editable_text, ..
                    }) => editable_text,
                    _ => String::new(),
                },
            };
        }
        View::Raw => {
            session.show_raw();
            session.begin_raw_edit();
            draft = session.reload_raw_draft();
        }
    }
    (session, draft)
}

fn page() -> Element {
    let start = use_hook(opened);
    let session = use_signal(|| start.0.clone());
    let draft = use_signal(|| start.1.clone());
    let locale = use_signal(|| Locale::En);
    let status = use_signal(String::new);
    let selected_card = use_signal(|| 0usize);
    let preview_open = use_signal(|| false);
    let request = use_signal(|| None);
    let map_visible = use_signal(|| true);
    let focus_claim = use_signal(|| false);
    SIGNALS.with(|s| {
        s.set(Some(Signals {
            session,
            draft,
            status,
        }))
    });
    let mode = session.read().view_mode();
    let raw = session.read().is_raw();
    let text_size = use_signal(|| omriss_ui::TextSize::NORMAL);

    rsx! {
        div {
            class: "app",
            tabindex: 0,
            // The shell's root, as far as these keys go.
            onkeydown: move |event| {
                if is_history_key(&event.data()) {
                    event.prevent_default();
                }
                if let Some(key) = history_key_of(&event.data()) {
                    act_on_history(key, session, draft, status);
                }
            },
            RootKeysEndHere {
                Toolbar {
                    session, locale, text_size, draft, status,
                    on_open: move |()| {},
                    on_save: move |()| {},
                    on_save_as: move |()| {},
                    search_available: true,
                    on_search: move |()| {},
                    on_settings: move |()| {},
                    on_open_recent: move |()| {},
                    on_quick_actions: move |()| {},
                }
                DocumentSurfaces {
                    class: "body", session, draft, status,
                    DocumentMapPane {
                        session, locale, draft, status, request,
                        visible: *map_visible.read(),
                        on_toggle: move |()| {},
                        focus_claim,
                    }
                    if raw {
                        RawSourceView { session, locale, draft, status, map_visible }
                    } else if matches!(mode, ViewMode::Outline) {
                        OverviewPane { session, locale, draft, status, selected_card }
                    } else {
                        FocusedContentPane { session, locale, draft, status, preview_open }
                    }
                }
                StatusBar { session, locale, status, draft, on_save_as: move |()| {} }
                SearchPanel {
                    session, locale,
                    on_close: move |()| {},
                    on_navigate: move |_| {},
                    query: use_signal(String::new),
                }
                CommandPalette {
                    locale, map_visible: true,
                    situation: omriss_ui::Situation::of(&omriss_ui::EditorSession::open("# One\n".to_string(), None).unwrap(), false),
                    search_open: false,
                    on_close: move |()| {},
                    on_execute: move |_| {},
                }
                SectionTitleDialog {
                    locale,
                    action: SectionTitleAction::Rename,
                    initial_title: "One".to_string(),
                    on_choice: move |_| {},
                }
                SettingsDialog {
                    locale,
                    view: SettingsView {
                        language: LanguageChoice::Computer,
                        text_size: omriss_ui::TextSize::NORMAL,
                        colors: omriss_ui::Colors::Computer,
                        writing_font: omriss_ui::WritingFont::Mono,
                        line_spacing: omriss_ui::LineSpacing::Normal,
                        system_palette: omriss_ui::Palette::Dark,
                        detected: Locale::En,
                        wrap: true,
                        remember: true,
                        recent_count: 0,
                        open: Vec::new(),
                        done: None,
                    },
                    on_event: move |_| {},
                    on_close: move |()| {},
                }
            }
        }
    }
}

fn mounted(opening: Opening) -> VirtualDom {
    OPENING.with(|o| o.set(opening));
    let mut dom = VirtualDom::new(page);
    dom.rebuild_in_place();
    settle(&mut dom);
    dom
}

fn signals() -> Signals {
    SIGNALS.with(Cell::get).expect("mounted")
}

fn source(dom: &mut VirtualDom) -> String {
    let session = signals().session;
    dom.in_scope(ScopeId::ROOT, || session.peek().source().to_string())
}

fn draft_text(dom: &mut VirtualDom) -> String {
    let draft = signals().draft;
    dom.in_scope(ScopeId::ROOT, || draft.peek().clone())
}

fn status_key(dom: &mut VirtualDom) -> String {
    let status = signals().status;
    dom.in_scope(ScopeId::ROOT, || status.peek().clone())
}

fn pending(dom: &mut VirtualDom) -> bool {
    let s = signals();
    dom.in_scope(ScopeId::ROOT, || {
        crate::draft_sync::is_pending(&s.session, &s.draft)
    })
}

/// Types into the open box: what its `oninput` does.
fn type_into(dom: &mut VirtualDom, text: &str) {
    let draft = signals().draft;
    let text = text.to_string();
    dom.in_scope(ScopeId::ROOT, || crate::input_ledger::received(draft, text));
    settle(dom);
}

/// One edit already applied, so that there is something an Undo would take back.
fn apply(dom: &mut VirtualDom, text: &str) {
    type_into(dom, text);
    let mut s = signals();
    assert!(dom.in_scope(ScopeId::ROOT, || {
        crate::draft_sync::commit_and_resync(&mut s.session, &mut s.draft, &mut s.status)
    }));
    settle(dom);
}

fn with_class(dom: &VirtualDom, class: &str) -> ElementId {
    elements_in(dom)
        .into_iter()
        .find(|e| {
            e.attr("class")
                .is_some_and(|c| c.split_whitespace().any(|c| c == class))
        })
        .unwrap_or_else(|| panic!("no .{class}"))
        .id
        .unwrap_or_else(|| panic!(".{class} has no id"))
}

const UNDO: (Code, Modifiers) = (Code::KeyZ, Modifiers::CONTROL);
const REDO: (Code, Modifiers) = (Code::KeyY, Modifiers::CONTROL);

/// The three chords, and Cmd for Ctrl.
fn chords() -> [(Code, Modifiers); 6] {
    let shift = Modifiers::SHIFT;
    [
        UNDO,
        REDO,
        (Code::KeyZ, Modifiers::CONTROL | shift),
        (Code::KeyZ, Modifiers::META),
        (Code::KeyY, Modifiers::META),
        (Code::KeyZ, Modifiers::META | shift),
    ]
}

fn key(dom: &mut VirtualDom, element: ElementId, chord: (Code, Modifiers)) -> bool {
    send(dom, element, chord.0, chord.1)
}

// ── Always prevented ────────────────────────────────────────────────────────

/// Every element of the page that can take focus or hold text, on the document's surfaces
/// and off them, and the root: the engine's own undo and redo never run.
#[test]
fn the_history_keys_are_prevented_from_every_kind_of_surface() {
    // An element with no handler and nothing dynamic has no id to send to; a key on it
    // takes the path of its parents, which the elements listed here take too.
    let focusable = |e: &Rendered| {
        e.id.is_some()
            && (matches!(e.tag.as_str(), "button" | "input" | "textarea" | "select")
                || e.attr("tabindex").is_some())
    };
    let json = Opening {
        format: DocumentFormat::Json,
        source: "{\"version\": 1.50}\n",
        view: View::Open("version"),
    };
    let raw = Opening {
        view: View::Raw,
        ..OVERVIEW
    };
    let mut seen = Vec::new();
    for opening in [OVERVIEW, SECTION, json, raw] {
        let count = elements_in(&mounted(opening))
            .iter()
            .filter(|e| focusable(e))
            .count();
        for index in 0..count {
            for chord in chords() {
                // Afresh each time: a key that undid something redraws the page.
                let mut dom = mounted(opening);
                let element = elements_in(&dom)
                    .into_iter()
                    .filter(|e| focusable(e))
                    .nth(index)
                    .unwrap();
                let name = format!("{} {:?}", element.tag, element.attr("class"));
                let id = element.id.expect("listed for having one");
                assert!(!key(&mut dom, id, chord), "{name}: {chord:?} not prevented");
                seen.push(name);
            }
        }
    }
    // What this walked over, so that it cannot quietly walk over nothing.
    for class in [
        "app\"",
        "document-map-tree",
        "overview-card",
        "body-editor",
        "structured-value-input",
        "raw-editor",
        "search-input",
        "palette-input",
        "split-dialog-input",
        "toolbar-icon-btn",
        "row-menu-btn",
    ] {
        assert!(seen.iter().any(|n| n.contains(class)), "{class}");
    }
}

// ── Where they act ──────────────────────────────────────────────────────────

/// From Search, Quick Actions, a dialog: the document stays as it is.
#[test]
fn off_the_documents_surfaces_they_do_nothing() {
    for class in ["search-input", "palette-input", "split-dialog-input"] {
        let mut dom = mounted(SECTION);
        apply(&mut dom, "changed\n");
        let after = source(&mut dom);
        assert_ne!(after, MARKDOWN);
        let element = with_class(&dom, class);
        for chord in chords() {
            key(&mut dom, element, chord);
            assert_eq!(source(&mut dom), after, "{class} {chord:?}");
        }
        // And there is still nothing to redo, or the same to undo: no step was taken.
        let body = with_class(&dom, "body-editor");
        key(&mut dom, body, UNDO);
        assert_eq!(source(&mut dom), MARKDOWN, "{class}");
    }
}

/// From the text area, the map's tree, the toolbar, the application root and the overview,
/// they undo and redo the document.
#[test]
fn on_the_documents_surfaces_and_the_root_they_undo_and_redo() {
    // RFC-081 §8.5: the letter printed on the key, on every layout. Each is
    // `(layout, the key printing Z, the key printing Y)` as `(physical code, printed)`.
    // The physical key and the character it prints.
    type Printed = (Code, &'static str);
    let layouts: [(&str, Printed, Printed); 4] = [
        ("QWERTY", (Code::KeyZ, "z"), (Code::KeyY, "y")),
        ("QWERTZ", (Code::KeyY, "z"), (Code::KeyZ, "y")),
        ("AZERTY", (Code::KeyW, "z"), (Code::KeyY, "y")),
        // Russian prints no Latin letter: the physical key that has Z on a US keyboard.
        ("Russian", (Code::KeyZ, "я"), (Code::KeyY, "н")),
    ];
    for (layout, (undo_code, undo_printed), (redo_code, redo_printed)) in layouts {
        for (opening, class) in [
            (SECTION, "body-editor"),
            (SECTION, "document-map-tree"),
            (SECTION, "toolbar-icon-btn"),
            (SECTION, "app"),
            (OVERVIEW, "overview-card"),
            (OVERVIEW, "document-map-hide"),
        ] {
            let mut dom = mounted(opening);
            let session = signals().session;
            dom.in_scope(ScopeId::ROOT, || {
                let mut session = session;
                let id = session.peek().outline_items()[0].id;
                let shown = session.peek().view_mode();
                session.write().focus(id).unwrap();
                let snapshot = session.peek().current_snapshot().unwrap();
                session
                    .write()
                    .commit_focused_body(&snapshot, "changed\n".to_string())
                    .unwrap();
                if matches!(shown, ViewMode::Outline) {
                    session.write().show_outline();
                }
                let mut draft = signals().draft;
                let before = crate::draft_sync::Before::moving(&session);
                crate::draft_sync::sync(&session, &mut draft, Signal::new(String::new()), before);
            });
            settle(&mut dom);
            let changed = source(&mut dom);
            let element = with_class(&dom, class);
            let prevented = send_printed(
                &mut dom,
                element,
                undo_code,
                Some(undo_printed),
                Modifiers::CONTROL,
            );
            assert!(
                !prevented,
                "{layout} {class}: the engine's undo is prevented"
            );
            assert_eq!(source(&mut dom), MARKDOWN, "{layout} {class}: undo");
            let element = with_class(&dom, class);
            send_printed(
                &mut dom,
                element,
                redo_code,
                Some(redo_printed),
                Modifiers::CONTROL,
            );
            assert_eq!(source(&mut dom), changed, "{layout} {class}: Ctrl+Y");
            let element = with_class(&dom, class);
            send_printed(
                &mut dom,
                element,
                undo_code,
                Some(undo_printed),
                Modifiers::CONTROL,
            );
            send_printed(
                &mut dom,
                element,
                undo_code,
                Some(undo_printed),
                Modifiers::CONTROL | Modifiers::SHIFT,
            );
            assert_eq!(source(&mut dom), changed, "{layout} {class}: Ctrl+Shift+Z");
        }
    }
}

/// RFC-081 §8.7: while an input method composes, Ctrl+Z is the input method's. The
/// application neither undoes nor claims the key.
#[test]
fn while_an_input_method_composes_the_history_keys_are_not_the_applications() {
    let mut dom = mounted(SECTION);
    apply(&mut dom, "changed\n");
    let after = source(&mut dom);
    let editor = with_class(&dom, "body-editor");
    for (code, held) in [
        UNDO,
        REDO,
        (Code::KeyZ, Modifiers::CONTROL | Modifiers::SHIFT),
    ] {
        let default_still_happens = send_composing(&mut dom, editor, code, held);
        assert!(
            default_still_happens,
            "{code:?}: the input method's key was claimed"
        );
        assert_eq!(source(&mut dom), after, "{code:?}: the document changed");
    }
    // The same keys, not composing, are the application's: undo takes the change back.
    key(&mut dom, editor, UNDO);
    assert_ne!(source(&mut dom), after);
}

/// The Settings dialog is drawn over the page: there the keys do nothing, and the engine's
/// undo is still prevented.
#[test]
fn in_the_settings_dialog_they_do_nothing() {
    let mut dom = mounted(SECTION);
    apply(&mut dom, "changed\n");
    let after = source(&mut dom);
    let radio = elements_in(&dom)
        .into_iter()
        .find(|e| e.attr("name") == Some("settings-language"))
        .and_then(|e| e.id)
        .expect("the language's first choice");
    for chord in chords() {
        assert!(!key(&mut dom, radio, chord), "{chord:?} not prevented");
        assert_eq!(source(&mut dom), after, "{chord:?}");
    }
}

// ── Typing not yet applied ──────────────────────────────────────────────────

/// Ctrl+Z with typing not yet applied applies it as one step and undoes that step: the box
/// returns to the last applied text, and Ctrl+Y brings the typing back. What a save writes
/// at any point is what is shown, because nothing is left pending.
#[test]
fn undo_takes_back_pending_typing_and_redo_brings_it_back() {
    for (opening, class, typed, applied_first) in [
        (SECTION, "body-editor", "typed\n", true),
        // Nothing applied before: an empty history, and the typing is still a step.
        (SECTION, "body-editor", "typed\n", false),
        (
            Opening {
                view: View::Raw,
                ..OVERVIEW
            },
            "raw-editor",
            "# Typed\n",
            false,
        ),
    ] {
        let mut dom = mounted(opening);
        if applied_first {
            apply(&mut dom, "applied\n");
        }
        let before = source(&mut dom);
        let shown = draft_text(&mut dom);
        type_into(&mut dom, typed);
        assert!(pending(&mut dom));

        let area = with_class(&dom, class);
        key(&mut dom, area, UNDO);
        assert_eq!(source(&mut dom), before, "{class}: the document");
        assert_eq!(draft_text(&mut dom), shown, "{class}: the box");
        assert!(!pending(&mut dom), "{class}");

        let area = with_class(&dom, class);
        key(&mut dom, area, REDO);
        assert!(source(&mut dom).contains(typed.trim_end()), "{class}");
        assert!(draft_text(&mut dom).contains(typed.trim_end()), "{class}");
        assert!(!pending(&mut dom), "{class}");
    }
}

/// Each spelling of a number comes back as it was, in the box and in the source, whether
/// the new one was applied before the Undo or still pending.
#[test]
fn undo_restores_a_numbers_own_spelling() {
    for (source_text, spelling) in [
        ("{\"n\": 1.50}\n", "1.50"),
        ("{\"n\": -0}\n", "-0"),
        ("{\"n\": 1e3}\n", "1e3"),
        ("{\"n\": 0.1}\n", "0.1"),
        ("{\"n\": 2}\n", "2"),
    ] {
        for applied in [true, false] {
            let mut dom = mounted(Opening {
                format: DocumentFormat::Json,
                source: source_text,
                view: View::Open("n"),
            });
            assert_eq!(draft_text(&mut dom), spelling);
            if applied {
                apply(&mut dom, "2500");
            } else {
                type_into(&mut dom, "2500");
            }
            let field = with_class(&dom, "structured-value-input");
            key(&mut dom, field, UNDO);
            assert_eq!(draft_text(&mut dom), spelling, "applied {applied}");
            assert_eq!(source(&mut dom), source_text, "applied {applied}");
        }
    }
}

/// Typing that cannot be applied is neither applied nor lost, nothing is undone, and the
/// status line says why: a value that is not a number, and an input that never arrived.
#[test]
fn a_refused_apply_changes_nothing_and_says_so() {
    let json = Opening {
        format: DocumentFormat::Json,
        source: "{\"n\": 1}\n",
        view: View::Open("n"),
    };
    let mut dom = mounted(json);
    apply(&mut dom, "2");
    let applied = source(&mut dom);
    type_into(&mut dom, "2x");
    let field = with_class(&dom, "structured-value-input");
    for chord in [UNDO, REDO] {
        key(&mut dom, field, chord);
        assert_eq!(source(&mut dom), applied, "{chord:?}");
        assert_eq!(draft_text(&mut dom), "2x", "{chord:?}");
        assert!(!status_key(&mut dom).is_empty(), "{chord:?}");
    }

    let mut dom = mounted(SECTION);
    apply(&mut dom, "applied\n");
    let applied = source(&mut dom);
    let shown = draft_text(&mut dom);
    dom.in_scope(ScopeId::ROOT, || {
        crate::input_ledger::report("never arrived")
    });
    let area = with_class(&dom, "body-editor");
    key(&mut dom, area, UNDO);
    assert_eq!(source(&mut dom), applied);
    assert_eq!(draft_text(&mut dom), shown);
    assert!(!status_key(&mut dom).is_empty());
}

/// Redo with typing not yet applied does nothing and says nothing, although there is a
/// step that could have been redone before the typing.
#[test]
fn redo_over_pending_typing_does_nothing_and_says_nothing() {
    let mut dom = mounted(SECTION);
    apply(&mut dom, "applied\n");
    let area = with_class(&dom, "body-editor");
    key(&mut dom, area, UNDO);
    let before = source(&mut dom);
    type_into(&mut dom, "typed\n");
    let status = status_key(&mut dom);
    assert!(button(&dom, "Redo").1, "the button is not offered either");
    for class in ["body-editor", "toolbar-icon-btn"] {
        let element = with_class(&dom, class);
        key(&mut dom, element, REDO);
        assert_eq!(source(&mut dom), before, "{class}");
        assert_eq!(draft_text(&mut dom), "typed\n", "{class}");
        assert_eq!(status_key(&mut dom), status, "{class}");
    }
}

// ── The toolbar's buttons ───────────────────────────────────────────────────

/// The toolbar's button of this name, and whether it is disabled.
fn button(dom: &VirtualDom, name: &str) -> (ElementId, bool) {
    let button = elements_in(dom)
        .into_iter()
        .find(|e| e.tag == "button" && e.text == name)
        .unwrap_or_else(|| panic!("no button {name}"));
    let disabled = button.attr("disabled") == Some("true");
    (button.id.expect("it has a handler"), disabled)
}

/// Undo with typing not yet applied is the same step from the button as from Ctrl+Z,
/// whether or not anything was applied before; Redo then brings the typing back, and is
/// not offered while there is typing to be lost.
#[test]
fn the_toolbars_undo_and_redo_are_the_keys_own() {
    for applied_first in [true, false] {
        let mut dom = mounted(SECTION);
        if applied_first {
            apply(&mut dom, "applied\n");
        }
        let before = source(&mut dom);
        let shown = draft_text(&mut dom);
        type_into(&mut dom, "typed\n");
        let (undo, disabled) = button(&dom, "Undo");
        assert!(!disabled, "applied before: {applied_first}");
        assert!(button(&dom, "Redo").1, "no redo over typing");

        click(&mut dom, undo);
        settle(&mut dom);
        assert_eq!(source(&mut dom), before, "the document");
        assert_eq!(draft_text(&mut dom), shown, "the box");
        assert!(!pending(&mut dom));

        let (redo, disabled) = button(&dom, "Redo");
        assert!(!disabled);
        click(&mut dom, redo);
        settle(&mut dom);
        assert!(source(&mut dom).contains("typed"));
        assert_eq!(draft_text(&mut dom), "typed\n");
    }
}

/// With nothing applied and nothing typed there is nothing to do, and neither button
/// offers to.
#[test]
fn an_untouched_document_offers_neither() {
    let dom = mounted(SECTION);
    assert!(button(&dom, "Undo").1);
    assert!(button(&dom, "Redo").1);
}

// ── The chords, the shell and the head ──────────────────────────────────────

#[test]
fn only_the_three_chords_are_history_keys() {
    use HistoryKey::{Redo, Undo};
    let chord = |code, ctrl, shift, alt| {
        let held = [
            (ctrl, Modifiers::CONTROL),
            (shift, Modifiers::SHIFT),
            (alt, Modifiers::ALT),
        ]
        .into_iter()
        .filter(|(on, _)| *on)
        .fold(Modifiers::empty(), |all, (_, m)| all | m);
        crate::chord(
            code,
            crate::test_keys::us_letter(code).unwrap_or(""),
            held,
            false,
        )
    };
    assert_eq!(
        history_key(&chord(Code::KeyZ, true, false, false)),
        Some(Undo)
    );
    assert_eq!(
        history_key(&chord(Code::KeyY, true, false, false)),
        Some(Redo)
    );
    assert_eq!(
        history_key(&chord(Code::KeyZ, true, true, false)),
        Some(Redo)
    );
    for (code, ctrl, shift, alt) in [
        (Code::KeyZ, false, false, false),
        (Code::KeyZ, true, false, true),
        (Code::KeyY, true, true, false),
        (Code::KeyX, true, false, false),
    ] {
        assert_eq!(
            history_key(&chord(code, ctrl, shift, alt)),
            None,
            "{code:?}"
        );
    }
}

/// One function behind the keys, the toolbar and Quick Actions: nothing else in the
/// toolbar or the shell calls the session's undo or redo.
#[test]
fn there_is_one_way_to_undo_and_redo() {
    let code = |path: &str| {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
        production_code(&crate::source_scan::read_source(path))
            .iter()
            .map(|(_, l)| l.trim().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    };
    for path in [
        "src/toolbar.rs",
        "../app/src/shell/dispatch.rs",
        "../app/src/shell/app.rs",
    ] {
        let code = code(path);
        assert!(!code.contains(".undo()"), "{path}");
        assert!(!code.contains(".redo()"), "{path}");
    }
    let dispatch = code("../app/src/shell/dispatch.rs");
    for arm in [
        "Command::Undo => history(ctx, HistoryKey::Undo),",
        "Command::Redo => history(ctx, HistoryKey::Redo),",
        "act_on_history(key, ctx.session, ctx.draft, ctx.status);",
    ] {
        assert!(dispatch.contains(arm), "{arm}");
    }
}

/// The shell's root prevents the keys before anything can return early, its body is the
/// documents' surfaces, and the start-up head turns the engine's history off.
#[test]
fn the_shell_is_wired_and_the_engines_history_is_off() {
    let read = |path: &str| {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
        let text = crate::source_scan::read_source(path);
        production_code(&text)
            .iter()
            .map(|(_, l)| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
    };
    let app = read("../app/src/shell/app.rs");
    let handler = app
        .iter()
        .position(|l| l.starts_with("let on_keydown = use_callback("))
        .expect("the root's handler");
    assert_eq!(
        app[handler + 1..handler + 4],
        [
            "if is_history_key(&event.data()) {",
            "event.prevent_default();",
            "}"
        ]
    );
    assert!(app.iter().any(|l| l == "DocumentSurfaces {"));

    let head = read("../app/src/shell/page_head.rs").join(" ");
    assert!(head.contains("omriss_components::NO_ENGINE_HISTORY_HEAD"));
    for part in [
        "beforeinput",
        "historyUndo",
        "historyRedo",
        "preventDefault",
    ] {
        assert!(NO_ENGINE_HISTORY_HEAD.contains(part), "{part}");
    }
    // In the capture phase: nothing on the page can stop it first.
    assert!(NO_ENGINE_HISTORY_HEAD.contains("}, true);</script>"));
}
