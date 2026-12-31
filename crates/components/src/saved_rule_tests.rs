//! RFC-088 §10, the one rule for "saved": **nothing says "Saved" while anything is unsaved.**
//!
//! Unsaved is one function, `draft_sync::is_unsaved`: the document differs from the file, or the
//! text area holds typing that is not in the document yet (a draft not committed, or an input
//! that never arrived). The indicators are the toolbar's dot, the status line with its "Unsaved
//! changes", and the Writing Area's footer. (The window title carries no saved/unsaved word; a
//! test below pins that.) Each is mounted here in the four states, and a scan holds the call
//! sites to the one function.

use std::cell::Cell;

use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::{Locale, t};

use crate::focused_content_pane::SaveStatusLabel;
use crate::input_ledger;
use crate::source_scan::{production_code, ui_layer_files};
use crate::status_bar::StatusBar;
use crate::test_texts::{elements_of_settled, texts_of};
use crate::toolbar::Toolbar;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    /// Everything is in the file.
    Saved,
    /// The box holds typing that is not in the document yet.
    TypedNotCommitted,
    /// The document differs from the file.
    DocumentChanged,
    /// The page reported typing that never arrived.
    InputLost,
}

const ALL: [State; 4] = [
    State::Saved,
    State::TypedNotCommitted,
    State::DocumentChanged,
    State::InputLost,
];

thread_local! {
    static STATE: Cell<State> = const { Cell::new(State::Saved) };
}

/// The session, the draft and the status line for the state under test. The status line says
/// "Saved", as it does after a save: that is the message the rule must keep from being repeated.
fn scenario() -> (
    Signal<EditorSession>,
    Signal<String>,
    Signal<String>,
    Signal<Locale>,
) {
    let state = STATE.with(Cell::get);
    let mut session =
        EditorSession::open("# One\nbody\n\n# Two\nmore\n".to_string(), None).unwrap();
    session.settle_on_open();
    let snapshot = session.current_snapshot().expect("a section is focused");
    let body = snapshot.body.clone();
    let mut draft = body.clone();
    match state {
        State::Saved => {}
        State::TypedNotCommitted => draft = format!("{body}typed"),
        State::DocumentChanged => {
            session
                .commit_focused_body(&snapshot, "edited\n".to_string())
                .unwrap();
            draft = "edited\n".to_string();
        }
        State::InputLost => input_ledger::report("typed"),
    }
    (
        Signal::new(session),
        Signal::new(draft),
        Signal::new("status.saved".to_string()),
        Signal::new(Locale::En),
    )
}

fn saved_word() -> &'static str {
    t(Locale::En, "status.saved")
}

fn unsaved_word() -> &'static str {
    t(Locale::En, "status.unsaved")
}

fn status_bar_app() -> Element {
    let (session, draft, status, locale) = scenario();
    rsx! { StatusBar { session, locale, status, draft } }
}

fn footer_app() -> Element {
    let (session, draft, _status, locale) = scenario();
    rsx! { SaveStatusLabel { session, locale, draft } }
}

fn toolbar_app() -> Element {
    let (session, draft, status, locale) = scenario();
    let text_size = use_signal(|| omriss_ui::TextSize::NORMAL);
    rsx! {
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
    }
}

/// Runs `check` in each state, with the thread's ledger clean beforehand: the ledger is a global
/// of the runtime, and each mounted app has its own.
fn in_each_state(check: impl Fn(State)) {
    for state in ALL {
        STATE.with(|s| s.set(state));
        check(state);
    }
}

#[test]
fn the_status_line_never_says_saved_while_anything_is_unsaved() {
    in_each_state(|state| {
        let shown = texts_of(status_bar_app).join(" | ");
        if state == State::Saved {
            assert!(shown.contains(saved_word()), "{state:?}: {shown}");
            assert!(!shown.contains(unsaved_word()), "{state:?}: {shown}");
        } else {
            assert!(
                !shown.contains(saved_word()),
                "{state:?} says Saved: {shown}"
            );
            assert!(
                shown.contains(unsaved_word()),
                "{state:?} lacks Unsaved: {shown}"
            );
        }
    });
}

#[test]
fn the_footer_never_says_saved_while_anything_is_unsaved() {
    in_each_state(|state| {
        let shown = texts_of(footer_app).join(" | ");
        if state == State::Saved {
            assert_eq!(shown, saved_word(), "{state:?}");
        } else {
            assert_eq!(shown, unsaved_word(), "{state:?}");
        }
    });
}

#[test]
fn the_toolbar_dot_shows_exactly_when_anything_is_unsaved() {
    in_each_state(|state| {
        let dot = elements_of_settled(toolbar_app)
            .into_iter()
            .filter(|e| e.attr("class") == Some("dirty-indicator"))
            .count();
        assert_eq!(dot, usize::from(state != State::Saved), "{state:?}");
    });
}

#[test]
fn every_indicator_agrees_in_every_state() {
    // The dot, the status line's "Unsaved changes" and the footer, side by side: the rule is one
    // function, so there is no state in which they differ.
    in_each_state(|state| {
        let dot = elements_of_settled(toolbar_app)
            .iter()
            .any(|e| e.attr("class") == Some("dirty-indicator"));
        let line = texts_of(status_bar_app).iter().any(|t| t == unsaved_word());
        let footer = texts_of(footer_app).iter().any(|t| t == unsaved_word());
        assert!(
            dot == line && line == footer,
            "{state:?}: dot {dot}, line {line}, footer {footer}"
        );
    });
}

#[test]
fn a_saved_unconfirmed_message_is_not_repeated_over_unsaved_text_either() {
    assert!(crate::status_bar::says_saved("status.saved"));
    assert!(crate::status_bar::says_saved("status.saved_unconfirmed"));
    assert!(!crate::status_bar::says_saved("status.reloaded"));
    assert!(!crate::status_bar::says_saved("error.save_failed"));
}

#[test]
fn the_window_title_carries_no_saved_word() {
    // RFC-088 §10 lists the title among the indicators; today it names the file and nothing
    // else. If it ever gains a marker, it must ask `is_unsaved` and be added to this file.
    let title = omriss_ui::window_title(Some(std::path::Path::new("/tmp/essay.md")));
    assert!(
        !title.contains("Saved") && !title.to_lowercase().contains("unsaved"),
        "{title}"
    );
}

/// The indicators call the one function, and nothing in them asks the session directly: a
/// second rule would drift from the first.
#[test]
fn the_indicators_ask_the_one_function() {
    let mut seen = 0;
    for path in ui_layer_files() {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !["toolbar.rs", "status_bar.rs", "focused_content_pane.rs"].contains(&name.as_str()) {
            continue;
        }
        let text = crate::source_scan::read_source(&path);
        let code: Vec<String> = production_code(&text).into_iter().map(|(_, l)| l).collect();
        let code = code.join("\n");
        assert!(
            code.contains("is_unsaved("),
            "{name} must ask draft_sync::is_unsaved"
        );
        assert!(
            !code.contains(".is_dirty()") && !code.contains("input_ledger::agrees()"),
            "{name} decides saved/unsaved itself; ask draft_sync::is_unsaved instead"
        );
        seen += 1;
    }
    assert_eq!(seen, 3, "the three indicator files");
}

/// The open/new guards and the unsaved dialog's follow-up decide with the same function.
#[test]
fn the_app_decides_unsaved_with_the_same_function() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/src/shell");
    let actions = crate::source_scan::read_source(dir.join("actions.rs"));
    let code: String = production_code(&actions)
        .iter()
        .map(|(_, l)| format!("{l}\n"))
        .collect();
    assert!(
        !code.contains(".is_dirty()"),
        "actions.rs asks the session alone"
    );
    assert!(
        code.matches("has_unsaved(ctx)").count() >= 3,
        "open, new and the dialog's Save"
    );
    let ctx = crate::source_scan::read_source(dir.join("app_ctx.rs"));
    assert!(
        ctx.contains("draft_sync::is_unsaved("),
        "has_unsaved asks the one function"
    );
}

// ── RFC-088 §11: the status bar's path and the recovery message ─────────────

/// The file name is whole whatever the directory is; the directory is the part that gives way.
#[test]
fn the_status_bar_shows_the_path_as_a_directory_and_a_whole_file_name() {
    fn app() -> Element {
        let session = EditorSession::open(
            "# One\nbody\n".to_string(),
            Some(std::path::PathBuf::from(
                "/very/long/directory/that/goes/on/and/on/essay-on-durable-writes.md",
            )),
        )
        .unwrap();
        let (session, draft) = (Signal::new(session), Signal::new(String::new()));
        let (status, locale) = (Signal::new(String::new()), Signal::new(Locale::En));
        rsx! { StatusBar { session, locale, status, draft } }
    }
    let elements = elements_of_settled(app);
    let class = |c: &str| {
        elements
            .iter()
            .find(|e| e.attr("class") == Some(c))
            .unwrap_or_else(|| panic!("no element with class {c}"))
            .text
            .clone()
    };
    assert_eq!(class("file-name"), "essay-on-durable-writes.md");
    assert_eq!(
        class("file-dir"),
        "/very/long/directory/that/goes/on/and/on/"
    );
    // Together they are the whole path, which is what a screen reader reads.
    assert_eq!(
        format!("{}{}", class("file-dir"), class("file-name")),
        "/very/long/directory/that/goes/on/and/on/essay-on-durable-writes.md"
    );
    // And the whole of it can be had by pointing at it, when the directory is cut off.
    let file = elements.iter().find(|e| e.attr("class") == Some("file"));
    assert_eq!(
        file.and_then(|e| e.attr("title")),
        Some("/very/long/directory/that/goes/on/and/on/essay-on-durable-writes.md")
    );
}

/// RFC-074 §8.2: a path the document portal made says nothing to a reader, so the footer shows the file's name alone (no
/// directory, and no title that gives the machine-made path away).
#[test]
fn the_status_bar_shows_a_portals_file_by_its_name_alone() {
    fn app() -> Element {
        let session = EditorSession::open(
            "# One\nbody\n".to_string(),
            Some(std::path::PathBuf::from(
                "/run/user/1000/doc/f6i7fI7Z16aHHMzptO_qEQ/notes.md",
            )),
        )
        .unwrap();
        let (session, draft) = (Signal::new(session), Signal::new(String::new()));
        let (status, locale) = (Signal::new(String::new()), Signal::new(Locale::En));
        rsx! { StatusBar { session, locale, status, draft } }
    }
    let elements = elements_of_settled(app);
    let text = |c: &str| {
        elements
            .iter()
            .find(|e| e.attr("class") == Some(c))
            .map(|e| e.text.clone())
    };
    assert_eq!(text("file-name").as_deref(), Some("notes.md"));
    assert!(
        text("file-dir").is_none_or(|d| d.is_empty()),
        "no directory is shown"
    );
    let file = elements.iter().find(|e| e.attr("class") == Some("file"));
    assert_eq!(file.and_then(|e| e.attr("title")), Some("notes.md"));
}

#[test]
fn the_css_lets_the_directory_give_way_and_never_the_file_name() {
    let css = include_str!("../../app/assets/style.css");
    let rule = |sel: &str| {
        css.lines()
            .find(|l| l.trim_start().starts_with(sel))
            .unwrap_or_else(|| panic!("no rule {sel}"))
            .to_string()
    };
    assert!(rule(".statusbar .file-dir").contains("text-overflow: ellipsis"));
    // RFC-080 §15.14 B: the directory gives way first (it shrinks a hundred times faster); when it is gone and the name is still wider
    // than the room, the name ends in an ellipsis too (the whole path is in the title of `.file`).
    assert!(rule(".statusbar .file-dir").contains("flex: 0 100 auto"));
    let name = rule(".statusbar .file-name");
    assert!(name.contains("flex: 0 1 auto") && name.contains("min-width: 0"));
    assert!(name.contains("overflow: hidden") && name.contains("text-overflow: ellipsis"));
    assert!(
        !css.contains("direction: rtl"),
        "no direction trick (RFC-082)"
    );
}

/// RFC-080 §15.14, A-E: what cannot be given more room is given a way to wrap, to shrink or to wait, so that no size and no window cuts it.
/// The layout check measures the cells it draws; this holds the rules themselves, so that a cell it does not draw (a longer message, another
/// language) is still held. Read from the style sheet, without Chromium.
#[test]
fn the_css_lets_a_dialog_a_row_and_a_name_give_way_at_any_size() {
    let css = include_str!("../../app/assets/style.css");
    let rule = |sel: &str| -> String {
        css.lines()
            .find(|l| l.trim_start().starts_with(sel))
            .unwrap_or_else(|| panic!("no rule {sel}"))
            .to_string()
    };
    // A: a dialog's floor cannot be wider than the window.
    assert!(css.contains("min-width: min(20rem, calc(100vw - 2rem)); max-width: 30rem;"));
    // C: a Quick Actions row wraps, and its text has room of its own to wrap in.
    let item = css
        .split(".palette-item {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("the palette item rule");
    assert!(item.contains("flex-wrap: wrap"));
    assert!(rule(".palette-text").contains("flex: 1 1 10rem"));
    // D: the reset row wraps, and its button never shrinks below its word.
    assert!(rule(".settings-done {").contains("flex-wrap: wrap"));
    assert!(rule(".settings-done button").contains("flex: none"));
    // E: a Line spacing row wraps, and its sample keeps room to be read.
    assert!(rule(".settings-spacing-choice {").contains("flex-wrap: wrap"));
    assert!(rule(".settings-spacing-sample").contains("flex: 1 1 10rem"));
}

#[test]
fn the_recovery_message_says_what_to_do() {
    let en = t(Locale::En, "status.input_recovered");
    assert_eq!(
        en,
        "Your latest typing had not reached omriss; it has now been recovered. Please repeat your last action."
    );
    assert!(t(Locale::Ja, "status.input_recovered").contains("もう一度操作してください"));
}

/// RFC-080 §5.4.1: nothing by color alone. The toolbar's marker is a dot **and a word**: the word is the marker, the
/// dot is for the eye (it is hidden from assistive technology, which would otherwise read "black circle").
#[test]
fn the_toolbar_marker_carries_a_word_and_the_dot_is_only_for_the_eye() {
    // The icons hidden from assistive technology with no class of their own: the Search and Settings icons, and the
    // dot when something is unsaved.
    let hidden_icons = || {
        elements_of_settled(toolbar_app)
            .into_iter()
            .filter(|e| e.attr("aria-hidden") == Some("true") && e.attr("class").is_none())
            .count()
    };
    STATE.with(|s| s.set(State::Saved));
    let without_the_dot = hidden_icons();
    in_each_state(|state| {
        let word = t(Locale::En, "marker.unsaved");
        let said = texts_of(toolbar_app).iter().any(|t| t.trim() == word);
        assert_eq!(said, state != State::Saved, "{state:?}");
        assert_eq!(
            hidden_icons(),
            without_the_dot + usize::from(state != State::Saved),
            "{state:?}: the dot is not hidden from assistive technology"
        );
    });
}

fn pane_app() -> Element {
    let (session, draft, status, locale) = scenario();
    rsx! {
        crate::FocusedContentPane { session, locale, draft, status, preview_open: Signal::new(false) }
    }
}

/// The draft's marker is in the pane's heading exactly when the Writing Area holds typing the section does not,
/// and it never says the document's word (RFC-059 §6.4, RFC-080 §5.4.1).
#[test]
fn the_draft_marker_is_named_in_words_and_only_when_a_draft_is_not_applied() {
    in_each_state(|state| {
        let shown = texts_of(pane_app);
        let draft = shown.iter().any(|t| t.trim() == t_en("marker.draft"));
        assert_eq!(
            draft,
            state == State::TypedNotCommitted,
            "{state:?}: {shown:?}"
        );
        assert!(
            !shown.iter().any(|t| t.trim() == t_en("marker.unsaved")),
            "{state:?}: the pane says the document's word: {shown:?}"
        );
    });
}

fn t_en(key: &str) -> &str {
    t(Locale::En, key)
}

/// The document's "not saved" and a draft's "not applied yet" are named differently, in both languages (RFC-059
/// §6.4), and neither is the other's words.
#[test]
fn a_draft_not_applied_and_a_document_not_saved_are_named_differently() {
    for locale in Locale::ALL {
        let saved = t(*locale, "marker.unsaved");
        let draft = t(*locale, "marker.draft");
        let status = t(*locale, "status.unsaved");
        assert_ne!(saved, draft);
        assert_ne!(draft, status);
        assert!(!draft.is_empty() && !saved.is_empty());
    }
}

// ── RFC-080 §5.4.8: what needs the reader stays until it is dismissed or acted on ──

thread_local! {
    static KEY: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

fn status_bar_saying() -> Element {
    let session = Signal::new(EditorSession::open("# One\nbody\n".to_string(), None).unwrap());
    let status = Signal::new(KEY.with(|k| k.borrow().clone()));
    let locale = Signal::new(Locale::En);
    rsx! {
        // What waits stands in the region, and the bar keeps the routine line (RFC-080 §15.1 item 4).
        crate::MessageProvider {
            session,
            locale,
            status,
            notices: Signal::new(Vec::new()),
            on_dismiss_notice: |_: String| {},
            on_save_as: |()| {},
            crate::MessageRegion {}
            StatusBar {
                session,
                locale,
                status,
                draft: Signal::new(String::new()),
            }
        }
    }
}

fn buttons_when_saying(key: &str) -> Vec<String> {
    KEY.with(|k| *k.borrow_mut() = key.to_string());
    texts_of(status_bar_saying)
}

#[test]
fn a_failed_save_an_unconfirmed_save_and_every_error_can_be_dismissed_and_a_routine_message_cannot()
{
    let dismiss = t(Locale::En, "status.dismiss");
    for key in [
        "error.save_failed",
        "error.save.storage_full",
        "error.stale_edit",
        "status.saved_unconfirmed",
    ] {
        let shown = buttons_when_saying(key);
        assert!(shown.iter().any(|s| s == dismiss), "{key}: {shown:?}");
    }
    for key in ["status.ready", "status.saved", "status.reloaded"] {
        let shown = buttons_when_saying(key);
        assert!(!shown.iter().any(|s| s == dismiss), "{key}: {shown:?}");
    }
}

#[test]
fn a_failed_save_names_the_way_out_and_does_not_blame() {
    // Rule 8: the message says how to fix it ("try Save As") and never accuses (no "you did", "invalid", "illegal").
    for locale in [Locale::En, Locale::Ja] {
        for key in [
            "error.save_failed",
            "error.save.folder_missing",
            "error.save.permission_denied",
            "error.save.read_only",
            "error.save.storage_full",
        ] {
            let said = t(locale, key);
            let lower = said.to_lowercase();
            for blame in [
                "your fault",
                "you did",
                "you must have",
                "invalid",
                "illegal",
                "wrong",
            ] {
                assert!(!lower.contains(blame), "{locale:?} {key}: {said}");
            }
        }
    }
    assert!(t(Locale::En, "error.save_failed").contains("Save As"));
    assert!(t(Locale::En, "error.save.storage_full").contains("free some space"));
}

#[test]
fn the_search_and_settings_buttons_say_their_names_in_words() {
    // RFC-080 §5.4.2: a tooltip is never the only place a name appears.
    let shown = texts_of(toolbar_app).join("|");
    assert!(shown.contains(t(Locale::En, "search.title")), "{shown}");
    assert!(shown.contains(t(Locale::En, "menu.settings")), "{shown}");
}

thread_local! {
    static STATUS: std::cell::Cell<Option<Signal<String>>> = const { std::cell::Cell::new(None) };
}

fn status_bar_remembering() -> Element {
    let session = Signal::new(EditorSession::open("# One\nbody\n".to_string(), None).unwrap());
    let status = Signal::new(KEY.with(|k| k.borrow().clone()));
    STATUS.with(|s| s.set(Some(status)));
    let locale = Signal::new(Locale::En);
    rsx! {
        // What waits stands in the region, and the bar keeps the routine line (RFC-080 §15.1 item 4).
        crate::MessageProvider {
            session,
            locale,
            status,
            notices: Signal::new(Vec::new()),
            on_dismiss_notice: |_: String| {},
            on_save_as: |()| {},
            crate::MessageRegion {}
            StatusBar {
                session,
                locale,
                status,
                draft: Signal::new(String::new()),
            }
        }
    }
}

#[test]
fn pressing_dismiss_clears_what_was_said_and_nothing_else_does() {
    use dioxus::dioxus_core::NoOpMutations;
    for key in ["error.stale_edit", "status.saved_unconfirmed"] {
        KEY.with(|k| *k.borrow_mut() = key.to_string());
        let mut dom = VirtualDom::new(status_bar_remembering);
        dom.rebuild_in_place();
        for _ in 0..3 {
            dom.render_immediate(&mut NoOpMutations);
        }
        let status = STATUS.with(|s| s.get()).expect("mounted");
        // Time does not clear it: it is still said after the page has rendered again.
        assert_eq!(*status.peek(), key);
        let button = crate::test_texts::elements_in(&dom)
            .into_iter()
            .find(|e| e.attr("class") == Some("status-action"))
            .and_then(|e| e.id)
            .unwrap_or_else(|| panic!("{key}: no Dismiss button to press"));
        crate::test_keys::click(&mut dom, button);
        assert_eq!(*status.peek(), "status.ready", "{key}");
    }
}

/// What the status bar shows now, each element's text joined, after the effects have run.
fn shown_by(dom: &mut VirtualDom) -> Vec<(String, String)> {
    use dioxus::dioxus_core::NoOpMutations;
    for _ in 0..3 {
        dom.render_immediate(&mut NoOpMutations);
    }
    crate::test_texts::elements_in(dom)
        .into_iter()
        .map(|e| (e.attr("class").unwrap_or("").to_string(), e.text))
        .collect()
}

/// RFC-081 §13 item 1: **a message that waits for the reader is never replaced.** A failed save, then a key the
/// program refuses (Alt+Left with nowhere to go, a text size step, a count): the failure is still shown, with its
/// Dismiss button, and the routine message is on a line of its own beside it.
#[test]
fn a_failed_save_is_still_shown_when_a_routine_message_comes_after_it() {
    use dioxus::dioxus_core::NoOpMutations;
    let failed = t(Locale::En, "error.save_failed");
    let dismiss = t(Locale::En, "status.dismiss");
    for routine in [
        "palette.why.nowhere_back",
        "palette.why.nothing_to_undo",
        "palette.why.largest_text",
        "status.no_level_above",
        "status.ready",
    ] {
        KEY.with(|k| *k.borrow_mut() = "error.save_failed".to_string());
        let mut dom = VirtualDom::new(status_bar_remembering);
        dom.rebuild_in_place();
        dom.render_immediate(&mut NoOpMutations);
        let mut status = STATUS.with(|s| s.get()).expect("mounted");
        let before = shown_by(&mut dom);
        assert!(
            before.iter().any(|(_, text)| text.contains(failed)),
            "{before:?}"
        );
        status.set(routine.to_string());
        let after = shown_by(&mut dom);
        assert!(
            after
                .iter()
                .any(|(class, text)| class.contains("status-error") && text.contains(failed)),
            "{routine}: the failed save is not shown any more: {after:?}"
        );
        assert!(
            after
                .iter()
                .any(|(class, text)| class == "status-action" && text == dismiss),
            "{routine}: no Dismiss: {after:?}"
        );
        let said = after
            .iter()
            .find(|(class, _)| class == "status-routine")
            .map(|(_, text)| text.as_str())
            .unwrap_or("");
        if routine != "status.ready" {
            assert_eq!(
                said,
                t(Locale::En, routine),
                "{routine}: the routine message has its own line"
            );
        }
    }
}

/// A message that waits is replaced by a newer one that waits, goes when it is dismissed, and goes when a save
/// succeeds; no other message does it.
#[test]
fn a_waiting_message_goes_when_dismissed_when_a_save_succeeds_or_when_another_waits() {
    use dioxus::dioxus_core::NoOpMutations;
    KEY.with(|k| *k.borrow_mut() = "error.save_failed".to_string());
    let mut dom = VirtualDom::new(status_bar_remembering);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    let mut status = STATUS.with(|s| s.get()).expect("mounted");
    let failed = t(Locale::En, "error.save_failed");
    let stale = t(Locale::En, "error.stale_edit");
    let has = |shown: &[(String, String)], text: &str| shown.iter().any(|(_, t)| t.contains(text));
    // Another message that waits replaces it.
    shown_by(&mut dom);
    status.set("error.stale_edit".into());
    let shown = shown_by(&mut dom);
    assert!(has(&shown, stale) && !has(&shown, failed), "{shown:?}");
    // A routine one, then the save that succeeds: it is settled.
    status.set("palette.why.nowhere_back".into());
    let shown = shown_by(&mut dom);
    assert!(has(&shown, stale), "{shown:?}");
    status.set("status.saved".into());
    let shown = shown_by(&mut dom);
    assert!(
        !has(&shown, stale),
        "a save that succeeded settles it: {shown:?}"
    );
    assert!(!has(&shown, failed), "{shown:?}");
}

// ── RFC-081 §3.3a: the door to Quick Actions, and the keys for a screen reader ──

#[test]
fn the_toolbar_has_a_quick_actions_button_with_its_word_and_it_is_the_last() {
    let shown = elements_of_settled(toolbar_app);
    let at = shown
        .iter()
        .position(|e| e.attr("id") == Some("toolbar-quick-actions-btn"))
        .expect("a Quick Actions button");
    assert_eq!(shown[at].tag, "button");
    assert!(
        texts_of(toolbar_app)
            .iter()
            .any(|t| t.trim() == t_en("palette.title"))
    );
    // Beside Settings, and after it: the last of the toolbar's buttons.
    let settings = shown
        .iter()
        .position(|e| e.attr("id") == Some("toolbar-settings-btn"))
        .expect("Settings");
    assert!(settings < at);
    assert!(shown[at + 1..].iter().all(|e| e.tag != "button"));
}

#[test]
fn the_buttons_with_a_key_carry_it_from_the_table_for_screen_readers() {
    let shown = elements_of_settled(toolbar_app);
    let keys: Vec<&str> = shown
        .iter()
        .filter(|e| e.tag == "button")
        .filter_map(|e| e.attr("aria-keyshortcuts"))
        .collect();
    for want in [
        "Control+O",
        "Control+S",
        "Control+Shift+S",
        "Control+Z",
        "Control+Y Control+Shift+Z",
        "Alt+ArrowLeft",
        "Alt+ArrowRight",
        "Control+F",
        "Control+P",
    ] {
        assert!(keys.contains(&want), "{want} in {keys:?}");
    }
    // Every key a button carries is one the table has (derived, not written by hand).
    for key in keys {
        let from_table = omriss_ui::Command::ALL
            .iter()
            .filter_map(|c| omriss_ui::aria_keyshortcuts(*c, omriss_ui::Platform::Other))
            .any(|k| k == key);
        assert!(from_table, "{key}");
    }
}

#[test]
fn aria_keyshortcuts_use_the_names_a_screen_reader_knows() {
    use omriss_ui::{Command, Platform, aria_keyshortcuts};
    assert_eq!(
        aria_keyshortcuts(Command::Save, Platform::Other).as_deref(),
        Some("Control+S")
    );
    assert_eq!(
        aria_keyshortcuts(Command::Save, Platform::Mac).as_deref(),
        Some("Meta+S")
    );
    assert_eq!(
        aria_keyshortcuts(Command::ToggleRaw, Platform::Other).as_deref(),
        Some("Control+`")
    );
    assert_eq!(
        aria_keyshortcuts(Command::UpOneLevel, Platform::Other).as_deref(),
        Some("Escape")
    );
    assert_eq!(
        aria_keyshortcuts(Command::Settings, Platform::Other).as_deref(),
        Some("Control+,")
    );
    assert_eq!(aria_keyshortcuts(Command::New, Platform::Other), None);
}
