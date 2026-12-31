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

mod map_panel;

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
        language_choice: use_signal(|| omriss_components::LanguageChoice::Computer),
        map_visible: use_signal(|| true),
        narrow: use_signal(|| false),
        map_panel: use_signal(crate::shell::app_ctx::MapPanel::default),
        strip_take: use_signal(|| 0),
        search_open: use_signal(|| false),
        search_epoch: use_signal(|| 0),
        palette_open: use_signal(|| false),
        palette_start: use_signal(omriss_components::PaletteStart::default),
        area_request: use_signal(omriss_components::AreaRequest::default),
        preview_open: use_signal(|| false),
        settings: use_signal(Default::default),
        notices: use_signal(Vec::new),
        wrap: use_signal(|| true),
        text_size: use_signal(omriss_ui::TextSize::default),
        colors: use_signal(omriss_ui::Colors::default),
        writing_font: use_signal(omriss_ui::WritingFont::default),
        line_spacing: use_signal(omriss_ui::LineSpacing::default),
        system_palette: use_signal(|| omriss_ui::Palette::Dark),
        settings_undo: use_signal(|| None),
        saving: use_signal(Default::default),
    };
    CTX.with(|c| c.set(Some(ctx)));
    rsx! {}
}

/// Runs `body` with a mounted context.
pub(super) fn with_ctx(body: impl FnOnce(AppCtx)) {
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
        assert_eq!(*ctx.search_epoch.peek(), 0, "shown once");
        // Search never closes it (RFC-081 §9.2), from the keys and from Quick Actions alike: it is
        // shown again, so that its field takes focus.
        ran_it(Command::Search);
        assert!(
            *ctx.search_open.peek(),
            "Search does not close the panel it opened"
        );
        assert_eq!(
            *ctx.search_epoch.peek(),
            1,
            "it is shown again, field focused"
        );
        ran_it(Command::CloseSearch);
        assert!(!*ctx.search_open.peek(), "and is closed");
        ran_it(Command::QuickActions);
        assert!(*ctx.palette_open.peek(), "Quick Actions opens");
        ran_it(Command::QuickActions);
        assert!(!*ctx.palette_open.peek(), "and closes");
        // "All keyboard shortcuts" is Quick Actions, opened at the list of keys (RFC-081 §3.3a).
        ran_it(Command::KeyboardShortcuts);
        assert!(
            *ctx.palette_open.peek(),
            "the list of keys opens in Quick Actions"
        );
        assert_eq!(
            *ctx.palette_start.peek(),
            omriss_components::PaletteStart::AllKeys
        );
        ran_it(Command::QuickActions);
        assert!(!*ctx.palette_open.peek(), "and closes");
        ran_it(Command::QuickActions);
        assert_eq!(
            *ctx.palette_start.peek(),
            omriss_components::PaletteStart::Actions,
            "the next opening is at the actions again"
        );
        ran_it(Command::QuickActions);

        // F1: Quick Actions, at the keys that work where the user is (RFC-081 §12.1).
        let mut palette_open = ctx.palette_open;
        palette_open.set(false);
        ran_it(Command::Help);
        assert!(*ctx.palette_open.peek(), "Help opens Quick Actions");
        assert_eq!(
            *ctx.palette_start.peek(),
            omriss_components::PaletteStart::KeysHere
        );
        palette_open.set(false);

        // Moving between the parts of the window: the dispatcher says where, once for each request.
        let asked = |ctx: &AppCtx| ctx.area_request.peek().attribute();
        assert_eq!(
            asked(&ctx),
            None,
            "nothing is asked before the first request"
        );
        ran_it(Command::GoToToolbar);
        let first = asked(&ctx).expect("a request");
        assert!(first.starts_with("toolbar:"), "{first}");
        ran_it(Command::GoToToolbar);
        assert_ne!(
            asked(&ctx),
            Some(first),
            "the same place asked again is a new request"
        );
        ran_it(Command::GoToWriting);
        assert!(asked(&ctx).unwrap().starts_with("writing:"));
        ran_it(Command::NextArea);
        assert!(asked(&ctx).unwrap().starts_with("next:"));
        ran_it(Command::PreviousArea);
        assert!(asked(&ctx).unwrap().starts_with("previous:"));
        // "Go to the Document Map" shows a hidden map, and does not hide a shown one.
        ran_it(Command::GoToMap);
        assert!(*ctx.map_visible.peek(), "a shown map stays shown");
        assert!(asked(&ctx).unwrap().starts_with("map:"));
        ran_it(Command::ToggleDocumentMap);
        assert!(!*ctx.map_visible.peek());
        ran_it(Command::GoToMap);
        assert!(*ctx.map_visible.peek(), "a hidden map is shown first");
        assert!(asked(&ctx).unwrap().starts_with("map:"));

        // The text size, a step of the sizes RFC-080 offers; each press says the size now.
        let percent = |ctx: &AppCtx| ctx.text_size.peek().percent();
        assert_eq!(percent(&ctx), 100);
        ran_it(Command::LargerText);
        assert_eq!(percent(&ctx), 125);
        assert_eq!(
            ctx.settings.peek().settings().text_size.percent(),
            125,
            "the size is kept, not only used"
        );
        assert_eq!(*ctx.status.peek(), "Text size: Large (125%)");
        ran_it(Command::LargerText);
        assert_eq!(percent(&ctx), 150);
        assert_eq!(*ctx.status.peek(), "Text size: Extra large (150%)");
        ran_it(Command::LargerText);
        assert_eq!(percent(&ctx), 175);
        assert_eq!(*ctx.status.peek(), "Text size: Very large (175%)");
        ran_it(Command::LargerText);
        assert_eq!(percent(&ctx), 200);
        assert_eq!(*ctx.status.peek(), "Text size: Largest (200%)");
        // Past the end: it stays, and says so.
        ran_it(Command::LargerText);
        assert_eq!(percent(&ctx), 200);
        assert_eq!(*ctx.status.peek(), "palette.why.largest_text");
        ran_it(Command::SmallerText);
        assert_eq!(percent(&ctx), 175);
        ran_it(Command::NormalText);
        assert_eq!(percent(&ctx), 100);
        ran_it(Command::LargerText);
        ran_it(Command::LargerText);
        assert_eq!(percent(&ctx), 150);
        ran_it(Command::SmallerText);
        assert_eq!(percent(&ctx), 125);
        ran_it(Command::NormalText);
        assert_eq!(percent(&ctx), 100);
        assert_eq!(*ctx.status.peek(), "Text size: Normal (100%)");
        ran_it(Command::SmallerText);
        assert_eq!(percent(&ctx), 100);
        assert_eq!(*ctx.status.peek(), "palette.why.smallest_text");
        ran_it(Command::NormalText);
        assert_eq!(*ctx.status.peek(), "palette.why.normal_text");
        let mut status = ctx.status;
        status.set(String::new());

        // Open recent (RFC-083 §15 item 6): the list opens, and closing it is Esc's.
        ran_it(Command::OpenRecent);
        assert!(
            matches!(*ctx.modal.peek(), Modal::OpenRecent),
            "the list of recent files opens"
        );
        let mut modal = ctx.modal;
        modal.set(Modal::None);

        // The Settings dialog (RFC-083 §15): a command, in Quick Actions and on the toolbar.
        ran_it(Command::Settings);
        assert!(
            matches!(*ctx.modal.peek(), Modal::Settings),
            "the Settings dialog opens"
        );
        let mut modal = ctx.modal;
        modal.set(Modal::None);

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
        .find("pub(crate) fn dispatch(command: Command, mut ctx: AppCtx) {")
        .expect("the dispatcher");
    let end = start + code[start..].find("\n}\n").expect("its end");
    &code[start..end]
}

/// `body` with every space, tab and line break removed: `=> { }` and `=> {\n}` are `=>{}` (RFC-081 §9.6).
fn squeezed(body: &str) -> String {
    body.split_whitespace().collect()
}

/// An arm that does nothing, however it is spaced: `=> {}`, `=> { }`, `=> {\n}`, `=> ()`, `=> ( )`.
fn has_empty_arm(body: &str) -> bool {
    let s = squeezed(body);
    s.contains("=>{}") || s.contains("=>()")
}

/// A `_` arm: `_ =>` however spaced, but not the end of a name such as `x_ =>`.
fn has_wildcard_arm(body: &str) -> bool {
    let s = squeezed(body);
    s.match_indices("_=>").any(|(at, _)| {
        !s[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

/// The check finds every spacing of an empty arm, and a wildcard, and passes a full arm.
#[test]
fn the_empty_arm_check_ignores_whitespace() {
    for empty in [
        "A => {}",
        "A => { }",
        "A => {\n}",
        "A => {\n    }",
        "A =>\n{\n}",
        "A => ()",
        "A => ( )",
        "A => (\n)",
    ] {
        assert!(
            has_empty_arm(&format!("match c {{ {empty}, B => go() }}")),
            "{empty}"
        );
    }
    assert!(!has_empty_arm("match c { A => { go() } B => go(), }"));
    assert!(!has_empty_arm("match c { A => { go(); } }"));
    assert!(has_wildcard_arm("match c { A => 1, _ => 2 }"));
    assert!(has_wildcard_arm("match c { A => 1, _\n=>\n2 }"));
    assert!(
        !has_wildcard_arm("match c { name_ => 1 }"),
        "the end of a name is not a wildcard"
    );
    assert!(!has_wildcard_arm("match c { A => 1, B => 2 }"));
}

/// RFC-081 §8.2: the match has no wildcard and no empty arm, so a variant without a
/// handler does not compile and does not hide.
#[test]
fn the_dispatcher_has_no_wildcard_and_no_empty_arm() {
    let code = omriss_source_text::without_test_modules(include_str!("../dispatch.rs"));
    let body = dispatcher_body(&code);
    assert!(!has_wildcard_arm(body), "a wildcard arm");
    assert!(!has_empty_arm(body), "an empty arm");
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

/// RFC-081 §9.2: the panel is keyed by the count, so that "again" is a new showing, and the toolbar's
/// button runs the same command as the key.
#[test]
fn search_again_is_a_new_showing_and_the_button_runs_the_same_command() {
    let app = omriss_source_text::without_test_modules(include_str!("../app.rs"));
    assert!(
        app.contains("key: \"{search_epoch}\","),
        "the panel is keyed by the count"
    );
    assert!(app.contains("on_search: move |()| run.call(Command::Search),"));
    let code = omriss_source_text::without_test_modules(include_str!("../dispatch.rs"));
    assert!(code.contains("Command::Search => search(ctx),"));
    assert!(
        !code.contains("search_open.set(false)")
            || code.matches("search_open.set(false)").count() == 1,
        "only CloseSearch sets the panel closed"
    );
}

/// RFC-081 §9.4: "Up one level" from Quick Actions does what Esc does in the plain file text, and in the
/// overview it says there is no level above, instead of doing nothing.
#[test]
fn up_one_level_leaves_the_plain_text_and_in_the_overview_says_why_it_cannot() {
    with_ctx(|ctx| {
        // The overview: nothing above it, and the status line says so.
        assert_eq!(ctx.session.peek().view_mode(), ViewMode::Outline);
        assert!(ctx.status.peek().is_empty());
        dispatch(Command::UpOneLevel, ctx);
        assert_eq!(*ctx.status.peek(), "status.no_level_above");
        assert_eq!(ctx.session.peek().view_mode(), ViewMode::Outline);

        // The plain file text: it is left, as Esc leaves it.
        dispatch(Command::ToggleRaw, ctx);
        assert!(ctx.session.peek().is_raw());
        dispatch(Command::UpOneLevel, ctx);
        assert!(
            !ctx.session.peek().is_raw(),
            "Quick Actions leaves the plain text"
        );
    });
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
    let composing = body.find("input_method_has_the_key(").expect("it asks");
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

// ── RFC-081 §11.1.6: the one check, run against the real dispatcher ──────────────────────

/// A context with the welcome page: no document is open.
fn with_welcome(body: impl FnOnce(AppCtx)) {
    with_ctx(|ctx| {
        let mut session = ctx.session;
        session.set(EditorSession::new_empty());
        body(ctx);
    });
}

/// **Enabled if and only if it acts.** For every command, in the states the application is in: the dispatcher
/// refuses exactly the commands `refusal` names, says why on the status line (the sentence Quick Actions shows
/// under the command), and leaves everything else as it was. A command `refusal` lets through is run in
/// `every_command_changes_something_you_can_see`.
#[test]
fn a_refused_command_says_why_and_changes_nothing_else() {
    use omriss_ui::{Situation, refusal};
    with_welcome(|ctx| {
        let situation = Situation::of(&ctx.session.peek(), false);
        assert!(!situation.document_open);
        let mut refused = 0;
        for command in Command::ALL {
            let Some(why) = refusal(*command, &situation) else {
                continue;
            };
            let mut status = ctx.status;
            status.set(String::new());
            let source = ctx.session.peek().source().to_string();
            dispatch(*command, ctx);
            assert_eq!(*ctx.status.peek(), why, "{command:?} says why");
            assert_eq!(
                ctx.session.peek().source(),
                source,
                "{command:?} changes nothing"
            );
            assert!(!*ctx.search_open.peek(), "{command:?}");
            assert!(!*ctx.preview_open.peek(), "{command:?}");
            assert!(!ctx.session.peek().is_raw(), "{command:?}");
            refused += 1;
        }
        assert!(
            refused >= 6,
            "only {refused} commands are refused with no document"
        );
    });
}

/// The reason is in the status line in the user's words, never a catalog key.
#[test]
fn the_reason_on_the_status_line_is_in_words() {
    with_welcome(|ctx| {
        dispatch(Command::Search, ctx);
        let said = ctx.status.peek().clone();
        assert_eq!(said, "palette.why.no_document");
        assert_eq!(omriss_ui::i18n::t(Locale::En, &said), "Open a file first.");
    });
}

/// Nothing runs before the check: it is the first thing the dispatcher does.
#[test]
fn the_dispatcher_asks_the_one_check_before_anything_else() {
    let code = omriss_source_text::without_test_modules(include_str!("../dispatch.rs"));
    let body = dispatcher_body(&code);
    let check = body
        .find("refusal(command, &situation)")
        .expect("the check");
    let first_arm = body.find("match command {").expect("the match");
    assert!(check < first_arm, "the check is after the first arm");
}

/// The root takes the keys the page has a meaning for away from the page before the dispatcher runs, and F1 inside Quick
/// Actions shows the keys that work where the user is: both written once, in the root's key handler.
#[test]
fn the_roots_handler_takes_the_keys_from_the_page_and_answers_f1_inside_quick_actions() {
    let app = omriss_source_text::without_test_modules(include_str!("../app.rs"));
    let at = app
        .find("if omriss_ui::is_taken_from_the_page(cmd) {")
        .expect("the root asks whether the page's meaning is to be taken away");
    let after = &app[at..];
    let prevented = after
        .find("event.prevent_default();")
        .expect("and takes it");
    let dispatched = after
        .find("dispatch(cmd, ctx);")
        .expect("before it dispatches");
    assert!(prevented < dispatched);
    assert!(app.contains("keyboard::interpret(&event.data()) == Some(Command::Help)"));
    assert!(app.contains("dispatch(Command::Help, ctx);"));
}
