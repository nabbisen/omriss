//! RFC-081 §8.2: one dispatcher, and no command in it that does nothing.
//!
//! Every command is run through [`dispatch`] against a mounted application context and the
//! change it makes is read. A listed command that did nothing would be a row in Quick
//! Actions that fails silently (0.18.0 found Back, Forward and "Up one level" so).

use std::cell::Cell;
use std::collections::HashSet;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_ui::i18n::Locale;
use omriss_ui::{Command, EditorSession, ViewMode};

use super::{command_for_key, dispatch};
use crate::shell::app_ctx::{AppCtx, Modal};

thread_local! {
    static CTX: Cell<Option<AppCtx>> = const { Cell::new(None) };
}

const DOCUMENT: &str = "# One\n\nfirst\n\n# Two\n\nsecond\n";

fn host() -> Element {
    let ctx = AppCtx {
        session: use_signal(|| EditorSession::open(DOCUMENT.to_string(), None).unwrap()),
        draft: use_signal(String::new),
        status: use_signal(String::new),
        selected_card: use_signal(|| 0),
        modal: use_signal(Modal::default),
        recent_files: use_signal(Vec::new),
        locale: use_signal(|| Locale::En),
        map_visible: use_signal(|| true),
        search_open: use_signal(|| false),
        palette_open: use_signal(|| false),
        preview_open: use_signal(|| false),
        settings: use_signal(Default::default),
        notices: use_signal(Vec::new),
    };
    CTX.with(|c| c.set(Some(ctx)));
    rsx! {}
}

/// Runs `body` with a mounted context.
fn with_ctx(body: impl FnOnce(AppCtx)) {
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    let ctx = CTX.with(Cell::get).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || body(ctx));
}

/// The commands that need what a test of this kind has not got: a file dialog of the system
/// (Open, Save As) or the page, which a save asks for the text of the box it is writing
/// (Save, RFC-088). Their arm is held to call the handler the toolbar's button calls
/// (below), and Save is run for real in the GUI run, `scripts/gui/regress-commands.sh`.
const NEEDS_A_SYSTEM_DIALOG: &[Command] = &[Command::Open, Command::Save, Command::SaveAs];

#[test]
fn every_command_changes_something_you_can_see() {
    let mut ran: HashSet<Command> = HashSet::new();
    with_ctx(|ctx| {
        let mut ran_it = |c: Command| {
            dispatch(c, ctx);
            ran.insert(c);
        };

        // The overview's own keys.
        assert_eq!(*ctx.selected_card.peek(), 0);
        ran_it(Command::NextCard);
        assert_eq!(*ctx.selected_card.peek(), 1, "Down selects the next card");
        ran_it(Command::PreviousCard);
        assert_eq!(*ctx.selected_card.peek(), 0, "Up selects the one before");
        assert_eq!(ctx.session.peek().view_mode(), ViewMode::Outline);
        ran_it(Command::OpenCard);
        assert!(
            matches!(ctx.session.peek().view_mode(), ViewMode::Focus(_)),
            "Enter opens the selected card"
        );

        // Back and Forward, and up one level.
        ran_it(Command::Back);
        assert!(
            ctx.session.peek().can_go_forward(),
            "Back goes back along the history"
        );
        ran_it(Command::Forward);
        assert!(
            matches!(ctx.session.peek().view_mode(), ViewMode::Focus(_)),
            "Forward comes back to the section"
        );
        ran_it(Command::UpOneLevel);
        assert_eq!(
            ctx.session.peek().view_mode(),
            ViewMode::Outline,
            "Up one level leaves the section for the overview"
        );
        ran_it(Command::OpenCard);

        // The views.
        ran_it(Command::ToggleRaw);
        assert!(ctx.session.peek().is_raw(), "the plain file text opens");
        ran_it(Command::ToggleRaw);
        assert!(!ctx.session.peek().is_raw(), "and leaves again");
        ran_it(Command::TogglePreview);
        assert!(*ctx.preview_open.peek(), "the preview opens");
        ran_it(Command::TogglePreview);
        assert!(!*ctx.preview_open.peek(), "and closes");
        ran_it(Command::ToggleDocumentMap);
        assert!(!*ctx.map_visible.peek(), "the map is hidden");
        ran_it(Command::ToggleDocumentMap);
        assert!(*ctx.map_visible.peek(), "and shown");

        // The panels.
        ran_it(Command::Search);
        assert!(*ctx.search_open.peek(), "the search panel opens");
        ran_it(Command::CloseSearch);
        assert!(!*ctx.search_open.peek(), "and is closed");
        ran_it(Command::QuickActions);
        assert!(*ctx.palette_open.peek(), "Quick Actions opens");
        ran_it(Command::QuickActions);
        assert!(!*ctx.palette_open.peek(), "and closes");

        // The statistics are words in the status bar.
        assert!(ctx.status.peek().is_empty());
        ran_it(Command::DocumentStatistics);
        assert!(!ctx.status.peek().is_empty(), "the status bar says");
        assert!(ctx.status.peek().contains('2'), "{}", ctx.status.peek());

        // Undo and Redo: typing not yet applied is a step, and Undo takes it back.
        let before = ctx.session.peek().source().to_string();
        let mut draft = ctx.draft;
        draft.set("changed words".to_string());
        ran_it(Command::Undo);
        assert!(ctx.session.peek().can_redo(), "Undo took a step back");
        assert_eq!(ctx.session.peek().source(), before, "to what it was");
        ran_it(Command::Redo);
        assert!(!ctx.session.peek().can_redo(), "Redo brings it back");
        assert!(ctx.session.peek().source().contains("changed words"));
    });

    // New: a document that is not the one that was open.
    with_ctx(|ctx| {
        assert_eq!(ctx.session.peek().source(), DOCUMENT);
        dispatch(Command::New, ctx);
        ran.insert(Command::New);
        assert_ne!(ctx.session.peek().source(), DOCUMENT, "a new document");
    });

    // Nothing is left out: a command added without a line in this test fails here.
    for &c in NEEDS_A_SYSTEM_DIALOG {
        ran.insert(c);
    }
    for c in Command::ALL {
        assert!(ran.contains(c), "{c:?} has no case in this test");
    }
}

/// The two that open a dialog of the system call the handler the toolbar's buttons call.
#[test]
fn the_commands_that_need_a_dialog_run_the_handlers_the_buttons_run() {
    let code = omriss_source_text::without_test_modules(include_str!("../dispatch.rs"));
    let body = dispatcher_body(&code);
    assert!(body.contains("Command::Open => handle_open_guarded(ctx),"));
    assert!(body.contains("Command::Save => handle_save(ctx, false),"));
    assert!(body.contains("Command::SaveAs => handle_save(ctx, true),"));
    // And the toolbar's buttons reach them through the dispatcher.
    let app = omriss_source_text::without_test_modules(include_str!("../app.rs"));
    for call in [
        "run.call(Command::Open)",
        "run.call(Command::Save)",
        "run.call(Command::SaveAs)",
        "run.call(Command::New)",
    ] {
        assert!(app.contains(call), "{call}");
    }
}

fn dispatcher_body(code: &str) -> &str {
    let start = code
        .find("pub(crate) fn dispatch(command: Command, ctx: AppCtx) {")
        .expect("the dispatcher");
    let end = start + code[start..].find("\n}\n").expect("its end");
    &code[start..end]
}

/// RFC-081 §8.2: the match has no wildcard and no empty arm, so a variant without a
/// handler does not compile and does not hide.
#[test]
fn the_dispatcher_has_no_wildcard_and_no_empty_arm() {
    let code = omriss_source_text::without_test_modules(include_str!("../dispatch.rs"));
    let body = dispatcher_body(&code);
    assert!(!body.contains("_ =>"), "a wildcard arm");
    assert!(!body.contains("=> {}"), "an empty arm");
    assert!(!body.contains("=> ()"), "an empty arm");
    // An arm for every command, by name.
    for c in Command::ALL {
        let name = format!("Command::{c:?} =>");
        assert!(body.contains(&name), "{name}");
    }
    // And no other dispatcher: the old two are gone, and no string id is matched.
    for gone in ["dispatch_command", "dispatch_palette", "CommandId"] {
        for (name, file) in [
            ("dispatch.rs", code.as_str()),
            (
                "app.rs",
                &omriss_source_text::without_test_modules(include_str!("../app.rs")),
            ),
        ] {
            assert!(!file.contains(gone), "{gone} in {name}");
        }
    }
    assert!(!body.contains("\"file."), "a string id in the dispatcher");
}

/// RFC-081 §8.3: Esc is context-sensitive only here, and only this far.
#[test]
fn esc_goes_up_one_level_only_when_nothing_else_is_open() {
    assert_eq!(
        command_for_key(Command::UpOneLevel, false, false),
        Command::UpOneLevel
    );
}

/// RFC-081 §8.7: the root hears no key while an input method composes, and it asks before it
/// reads any shortcut.
#[test]
fn the_root_yields_every_key_to_a_composing_input_method_before_any_shortcut() {
    let app = omriss_source_text::without_test_modules(include_str!("../app.rs"));
    let handler = app
        .find("let on_keydown = use_callback(")
        .expect("the root's handler");
    let body = &app[handler..];
    let composing = body.find("is_composing()").expect("it asks");
    let modal = body.find("let active_modal").expect("the modal's Esc");
    let shortcut = body.find("keyboard::interpret(").expect("the shortcuts");
    assert!(composing < modal && composing < shortcut);
}

/// Back and Forward: one function for the keys, the toolbar's buttons and Quick Actions. Nothing
/// else calls the session's `back` or `forward`.
#[test]
fn there_is_one_way_to_go_back_and_forward() {
    for (name, code) in [
        ("dispatch.rs", include_str!("../dispatch.rs")),
        ("app.rs", include_str!("../app.rs")),
        (
            "toolbar.rs",
            &omriss_source_text::without_test_modules(include_str!(
                "../../../../components/src/toolbar.rs"
            )),
        ),
    ] {
        for call in [".back()", ".forward()"] {
            assert!(!code.contains(call), "{name} calls {call}");
        }
    }
    let body = dispatcher_body(&omriss_source_text::without_test_modules(include_str!(
        "../dispatch.rs"
    )))
    .to_string();
    assert!(body.contains("Command::Back => go(Direction::Back,"));
    assert!(body.contains("Command::Forward => go(Direction::Forward,"));
}
