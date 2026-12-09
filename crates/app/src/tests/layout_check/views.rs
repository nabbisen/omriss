//! The views the check covers (RFC-079 §7.4), each reached in the real `App`: by the file it is
//! started with, by commands through `dispatch`, by a click on a menu's button, or (for a dialog) by
//! the state the command would set. Each names a class it must contain, so that a view that was not
//! reached is a failure and not a quiet pass.

use std::path::{Path, PathBuf};

use dioxus::dioxus_core::{Mutations, NoOpMutations};
use dioxus::prelude::*;
use omriss_components::SectionTitleAction;
use omriss_ui::Command;
use omriss_ui::i18n::{Locale, t};

use super::clicks::{click, element_with};
use crate::cli::StartupArg;
use crate::shell::app::App;
use crate::shell::app_ctx::{AppCtx, Modal};
use crate::shell::dispatch::dispatch;
use crate::shell::settings_notice::StartupNotices;
use crate::storage::settings::{SaveWhy, SettingsNotice};

const MARKDOWN: &str = "# Release notes for the quarter\n\nThe first paragraph, long enough to \
wrap in any column of an ordinary window, and then some more words so that it does.\n\n## A \
section inside with a rather long heading that does not fit the map\n\ntext\n\n# Second\n\n- one\n\
- two\n\n```\nlet a_line_of_code = \"that is long enough to be wider than a narrow window, so that the plain file text has something to scroll\";\n```\n";

const JSON: &str = "{\n  \"a name long enough that it does not fit the map\": {\n    \"port\": \
8080,\n    \"url\": \"https://example.invalid/a/very/long/path/that/goes/on/and/on/and/on\"\n  },\n  \
\"list\": [1, 2, 3]\n}\n";

/// The same, with a value first: opening a JSON file shows what comes first in it.
const JSON_VALUE: &str = "{\n  \"url\": \"https://example.invalid/a/very/long/path/that/goes/on/and/on/and/on/and/on/to/the/end\"\n}\n";

/// What the app is started with.
#[derive(Clone, Copy)]
enum File {
    None,
    Markdown,
    Json,
    JsonValue,
    BrokenJson,
    Missing,
}

#[derive(Clone)]
pub(super) enum Step {
    /// A change of the section on screen, so that the document has unsaved changes.
    Edit,
    Run(Command),
    Dialog(Modal),
}

/// The steps a render asks of the app, as launch context. Absent outside the check.
#[derive(Clone, Default)]
struct Steps(Vec<Step>);

/// In `App`, in test builds: takes the steps one at a time, once the document is open.
pub(crate) fn use_steps(ctx: AppCtx) {
    let steps = try_consume_context::<Steps>().unwrap_or_default();
    let mut taken = use_signal(|| 0usize);
    use_effect(move || {
        let at = *taken.read();
        let Some(step) = steps.0.get(at).cloned() else {
            return;
        };
        if !ctx.session.read().document_open() {
            return;
        }
        match step {
            Step::Edit => {
                let mut session = ctx.session;
                let base = session.peek().current_snapshot().expect("a section");
                let changed = format!("{}more\n", base.body);
                let _ = session.write().commit_focused_body(&base, changed.clone());
                // The field shows what was committed, as after any commit.
                let mut draft = ctx.draft;
                draft.set(changed);
            }
            Step::Run(command) => dispatch(command, ctx),
            Step::Dialog(dialog) => {
                let mut modal = ctx.modal;
                modal.set(dialog);
            }
        }
        taken.set(at + 1);
    });
}

/// A menu opened by its button, found by a dynamic attribute of it.
#[derive(Clone, Copy)]
enum Menu {
    None,
    Row,
    Settings,
}

pub(super) struct View {
    pub(super) name: &'static str,
    /// A class the page has when the view was reached.
    pub(super) marker: &'static str,
    file: File,
    steps: Vec<Step>,
    menu: Menu,
    notice: bool,
}

fn view(name: &'static str, marker: &'static str, file: File) -> View {
    View {
        name,
        marker,
        file,
        steps: Vec::new(),
        menu: Menu::None,
        notice: false,
    }
}

pub(super) fn views() -> Vec<View> {
    use File::{BrokenJson, Json, JsonValue, Markdown, Missing};
    let run = |name, marker, file, command| View {
        steps: vec![Step::Run(command)],
        ..view(name, marker, file)
    };
    let dialog = |name, state| View {
        steps: vec![Step::Dialog(state)],
        ..view(name, "modal", Markdown)
    };
    // These two are only ever shown over a document with unsaved changes.
    let unsaved = |name, state| View {
        steps: vec![Step::Edit, Step::Dialog(state)],
        ..view(name, "dirty-indicator", Markdown)
    };
    let title = "Release notes for the quarter".to_string();
    vec![
        view("welcome", "welcome", File::None),
        view("writing", "body-editor", Markdown),
        run("overview", "overview-cards", Markdown, Command::UpOneLevel),
        run("preview", "preview-pane", Markdown, Command::TogglePreview),
        run("file-text", "raw-pre", Markdown, Command::ToggleRaw),
        run("search", "search-input", Markdown, Command::Search),
        run(
            "quick-actions",
            "palette-list",
            Markdown,
            Command::QuickActions,
        ),
        run(
            "map-hidden",
            "map-strip",
            Markdown,
            Command::ToggleDocumentMap,
        ),
        view("json-group", "structured-group-summary", Json),
        view("json-value", "structured-kind-label", JsonValue),
        view("unreadable-file-text", "raw-pre", BrokenJson),
        run(
            "unreadable",
            "unreadable-pane",
            BrokenJson,
            Command::ToggleRaw,
        ),
        View {
            menu: Menu::Row,
            ..view("row-menu", "row-menu-item", Markdown)
        },
        View {
            menu: Menu::Settings,
            ..view("settings-menu", "toolbar-settings-menu", Markdown)
        },
        View {
            notice: true,
            ..view("notice", "settings-notice", Markdown)
        },
        unsaved("dialog-unsaved", Modal::UnsavedBeforeNew),
        unsaved("dialog-changed-outside", Modal::ExternalModified),
        dialog(
            "dialog-delete",
            Modal::ConfirmDelete {
                title: title.clone(),
                child_count: 1,
            },
        ),
        dialog(
            "dialog-title",
            Modal::SectionTitle {
                action: SectionTitleAction::Rename,
                initial_title: title,
            },
        ),
        view("dialog-open-error", "modal", Missing),
    ]
}

/// The files the views open, written into `dir`.
fn write(dir: &Path, file: File) -> Option<PathBuf> {
    let (name, text) = match file {
        File::None => return None,
        File::Markdown => ("release-notes.md", Some(MARKDOWN)),
        File::Json => ("settings.json", Some(JSON)),
        File::JsonValue => ("value.json", Some(JSON_VALUE)),
        File::BrokenJson => ("broken.json", Some("{ \"a\": 1,\n  oops\n}\n")),
        File::Missing => (
            "a-folder-name-that-is-long-enough-to-need-wrapping-in-a-dialog/and-the-file-in-it-is-gone.md",
            None,
        ),
    };
    let path = dir.join(name);
    if let Some(text) = text {
        std::fs::write(&path, text).expect("the view's file");
    }
    Some(path)
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..20 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

/// The view's markup as the server-side renderer writes it.
pub(super) fn render(view: &View, locale: Locale, dir: &Path) -> String {
    let start = write(dir, view.file).map_or(StartupArg::None, StartupArg::Path);
    let notices = if view.notice {
        StartupNotices(vec![SettingsNotice::CannotSave {
            why: SaveWhy::NoFolder,
        }])
    } else {
        StartupNotices::default()
    };
    let mut dom = VirtualDom::new(App)
        .with_root_context(start)
        .with_root_context(locale)
        .with_root_context(notices)
        .with_root_context(Steps(view.steps.clone()));
    let mut edits = Mutations::default();
    dom.rebuild(&mut edits);
    for _ in 0..20 {
        dom.render_immediate(&mut edits);
    }
    let button = match view.menu {
        Menu::None => None,
        Menu::Row => Some(element_with(&edits, "id", "row-actions-")),
        Menu::Settings => Some(element_with(&edits, "title", t(locale, "menu.settings"))),
    };
    if let Some(button) = button {
        click(&mut dom, button.expect("the menu's button"));
        settle(&mut dom);
    }
    dioxus_ssr::render(&dom)
}
