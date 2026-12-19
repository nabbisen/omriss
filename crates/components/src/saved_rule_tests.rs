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
    rsx! { StatusBar { session, locale, status, draft, on_save_as: move |()| {} } }
}

fn footer_app() -> Element {
    let (session, draft, _status, locale) = scenario();
    rsx! { SaveStatusLabel { session, locale, draft } }
}

fn toolbar_app() -> Element {
    let (session, draft, status, locale) = scenario();
    rsx! {
        Toolbar {
            session, locale, draft, status,
            on_open: move |()| {},
            on_save: move |()| {},
            on_save_as: move |()| {},
            search_available: true,
            on_search: move |()| {},
            on_settings: move |()| {},
            on_open_recent: move |()| {},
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
        rsx! { StatusBar { session, locale, status, draft, on_save_as: move |()| {} } }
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
    assert!(rule(".statusbar .file-name").contains("flex: none"));
    assert!(
        !css.contains("direction: rtl"),
        "no direction trick (RFC-082)"
    );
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
