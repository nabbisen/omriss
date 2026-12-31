//! The views the check covers (RFC-079 §7.4), each reached in the real `App`: by the file it is
//! started with, by commands through `dispatch`, by a click on a menu's button, or (for a dialog) by
//! the state the command would set. Each names a class it must contain, so that a view that was not
//! reached is a failure and not a quiet pass.

use std::path::{Path, PathBuf};

use dioxus::dioxus_core::{Mutations, NoOpMutations};
use dioxus::prelude::*;
use omriss_components::{Disclosure, SectionTitleAction, SettingsEvent};
use omriss_ui::Command;
use omriss_ui::i18n::Locale;

use super::clicks::{click, element_with};
use crate::cli::StartupArg;
use crate::shell::app::App;
use crate::shell::app_ctx::{AppCtx, Modal};
use crate::shell::dispatch::dispatch;
use crate::shell::settings_dialog::handle_settings_event;
use crate::shell::settings_notice::StartupNotices;
use crate::storage::settings::{
    AppSettings, SaveWhy, SettingsNotice, SettingsStore, UnreadableWhy,
};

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
    /// A section with nothing in it yet but the blank line before the next heading (what an empty section is in a
    /// file): the field shows its hint, and the page says how to begin (RFC-079 §10, §11).
    EmptySection,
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
    /// Something said on the status line, as a refused save does: `error.save_failed`, the line a failed save leaves.
    Say(&'static str),
    /// An edit that hides a heading (a comment opened above it): the structure notice (RFC-071).
    HideAHeading,
    /// What a person in a narrow window does before the Map's rows are there: opens the panel. In a window that is not narrow the Map
    /// is already open, and this does nothing (a toggle would hide it).
    Panel,
    Dialog(Modal),
    /// A choice made in the Settings dialog (RFC-083 §15), as its button would.
    Settings(SettingsEvent),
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
            Step::Say(key) => {
                let mut status = ctx.status;
                status.set(key.to_string());
            }
            Step::HideAHeading => {
                let mut session = ctx.session;
                let base = session.peek().current_snapshot().expect("a section");
                let _ = session
                    .write()
                    .commit_focused_body(&base, "<!--".to_string());
                let mut draft = ctx.draft;
                draft.set("<!--".to_string());
            }
            Step::Panel => {
                if *ctx.narrow.peek() {
                    dispatch(Command::ToggleDocumentMap, ctx);
                }
            }
            Step::Dialog(dialog) => {
                let mut modal = ctx.modal;
                modal.set(dialog);
            }
            Step::Settings(event) => handle_settings_event(event, ctx),
        }
        taken.set(at + 1);
    });
}

/// A menu opened by its button, found by a dynamic attribute of it.
#[derive(Clone, Copy)]
enum Menu {
    None,
    Row,
    /// A button of the Settings dialog, found by its `id`: what asks a question there.
    Press(&'static str),
}

pub(super) struct View {
    pub(super) name: &'static str,
    /// A class the page has when the view was reached.
    pub(super) marker: &'static str,
    file: File,
    steps: Vec<Step>,
    menu: Menu,
    notice: bool,
    /// Notices that name a file of the user's: a settings file set aside, and one that could not be read
    /// (RFC-079 §9 item 2). Long paths, which must wrap.
    notices_naming_files: bool,
    /// The settings the app starts with; the defaults when absent.
    settings: Option<AppSettings>,
    /// Recent files that exist, with long names in a long folder: the list the Open recent dialog can show.
    recent_on_disk: bool,
    /// The Document Map as a panel (RFC-080 §15.1 item 3), drawn as if the window were narrow in whatever window it is measured in, so
    /// that the panel is always open in it. Any other view is narrow when the window is, by the one rule (`omriss_ui::is_narrow`).
    panel: bool,
}

fn view(name: &'static str, marker: &'static str, file: File) -> View {
    View {
        name,
        marker,
        file,
        steps: Vec::new(),
        menu: Menu::None,
        notice: false,
        notices_naming_files: false,
        settings: None,
        recent_on_disk: false,
        panel: false,
    }
}

/// Six files that exist, with long names, in a folder with a long name: the longest rows the list has.
fn recent_on_disk(dir: &Path) -> Vec<String> {
    let folder = dir
        .join("a-folder-with-a-rather-long-name")
        .join("and-another-one-inside-it");
    std::fs::create_dir_all(&folder).expect("the recent files' folder");
    (0..6)
        .map(|n| {
            let file = folder.join(format!(
                "a-file-with-a-long-name-to-open-again-number-{n}.md"
            ));
            std::fs::write(&file, "# Recent\n").expect("a recent file");
            file.to_string_lossy().into_owned()
        })
        .collect()
}

/// Ten recent files with long names: the longest list the dialog can say it will forget.
fn long_recent_list() -> Vec<String> {
    (0..10)
        .map(|n| format!("/home/someone/a-folder-with-a-long-name/another-one/file-number-{n}.md"))
        .collect()
}

/// The settings of a person who has left everything open and changed what can be changed.
fn all_open(settings: AppSettings) -> AppSettings {
    AppSettings {
        recent_files: long_recent_list(),
        open_disclosures: vec![
            "display".into(),
            "line_wrapping".into(),
            "recent_files".into(),
        ],
        ..settings
    }
}

fn map_hidden() -> Option<AppSettings> {
    Some(AppSettings {
        document_map_visible: false,
        ..AppSettings::default()
    })
}

fn no_wrap() -> Option<AppSettings> {
    Some(AppSettings {
        line_wrap: false,
        ..AppSettings::default()
    })
}

pub(super) fn views() -> Vec<View> {
    use File::{BrokenJson, Json, JsonValue, Markdown, Missing};
    let run = |name, marker, file, command| View {
        steps: vec![Step::Run(command)],
        ..view(name, marker, file)
    };
    let steps_view = |name, marker, file, commands: &[Command]| View {
        steps: commands.iter().map(|c| Step::Run(*c)).collect(),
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
        // The settings notices the app starts with, on the welcome page: the region is above it, in the window's column (RFC-080 §15.1 item 4).
        View {
            notices_naming_files: true,
            ..view("welcome-notices", "settings-notice", File::None)
        },
        view("writing", "body-editor", Markdown),
        // An empty section: the hint stands over the field, in both languages and at every size (RFC-079 §10).
        view("writing-empty", "field-hint", File::EmptySection),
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
        // Quick Actions with "Keys here" in each area (RFC-081 §11.2): the overview (where Up, Back, Undo and the
        // rest are shown disabled with their reasons), the plain file text, with the search panel open, and the
        // list of every key.
        steps_view(
            "quick-actions-overview",
            "palette-list",
            Markdown,
            &[Command::UpOneLevel, Command::QuickActions],
        ),
        steps_view(
            "quick-actions-file-text",
            "palette-list",
            Markdown,
            &[Command::ToggleRaw, Command::QuickActions],
        ),
        steps_view(
            "quick-actions-search",
            "palette-list",
            Markdown,
            &[Command::Search, Command::QuickActions],
        ),
        // The Document Map hidden: Keys here has no map to speak of, and a key that shows it. Hidden by the saved choice, which is what
        // a wide window shows hidden; a narrow window has it closed whatever was saved.
        View {
            settings: map_hidden(),
            ..steps_view(
                "quick-actions-map-hidden",
                "palette-list",
                Markdown,
                &[Command::QuickActions],
            )
        },
        steps_view(
            "quick-actions-keys",
            "palette-list",
            Markdown,
            &[Command::KeyboardShortcuts],
        ),
        View {
            settings: map_hidden(),
            ..view("map-hidden", "map-strip", Markdown)
        },
        // RFC-080 §15.1 item 3: the panel, open over the Writing Area, in a window that is narrow.
        View {
            panel: true,
            ..run(
                "map-panel",
                "as-panel",
                Markdown,
                Command::ToggleDocumentMap,
            )
        },
        // RFC-080 §15.1 item 4: what waits for the reader stands beside the work. A failed save, alone; every kind at once, the notices
        // naming long paths (the region at its tallest: it scrolls within itself); and a failed save while the Map is a panel.
        View {
            steps: vec![Step::Say("error.save_failed")],
            ..view("message-failed-save", "message-error", Markdown)
        },
        View {
            notices_naming_files: true,
            steps: vec![Step::HideAHeading, Step::Say("error.save_failed")],
            ..view("messages-all", "message-error", Markdown)
        },
        View {
            panel: true,
            steps: vec![
                Step::Say("error.save_failed"),
                Step::Run(Command::ToggleDocumentMap),
            ],
            ..view("message-with-panel", "as-panel", Markdown)
        },
        // RFC-080 §15.10: every kind at once, the region at its tallest, while the Map is a panel.
        View {
            panel: true,
            notices_naming_files: true,
            steps: vec![
                Step::HideAHeading,
                Step::Say("error.save_failed"),
                Step::Run(Command::ToggleDocumentMap),
            ],
            ..view("messages-all-with-panel", "as-panel", Markdown)
        },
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
            steps: vec![Step::Panel],
            ..view("row-menu", "row-menu-item", Markdown)
        },
        // The Settings dialog (RFC-083 §15): closed, with every disclosure open, with each question it
        // asks, and with what it says after a choice. The questions are asked of a person whose
        // settings all differ from the default, so that every line there is is in the view.
        run("settings", "settings-modal", Markdown, Command::Settings),
        View {
            settings: Some(all_open(AppSettings::default())),
            ..run(
                "settings-open",
                "settings-modal",
                Markdown,
                Command::Settings,
            )
        },
        // The font and the line spacing chosen: each sample is in its own font, the sample lines at the spacing.
        View {
            settings: Some(all_open(AppSettings {
                writing_font: omriss_ui::WritingFont::Serif,
                line_spacing: omriss_ui::LineSpacing::Loose,
                ..AppSettings::default()
            })),
            ..run(
                "settings-writing",
                "settings-modal",
                Markdown,
                Command::Settings,
            )
        },
        // At the largest size offered, where each sample is a part of the page's own size.
        View {
            settings: Some(all_open(AppSettings {
                text_size: omriss_ui::TextSize::OFFERED[2],
                ..AppSettings::default()
            })),
            ..run(
                "settings-largest",
                "settings-modal",
                Markdown,
                Command::Settings,
            )
        },
        View {
            settings: Some(all_open(AppSettings::default())),
            menu: Menu::Press("settings-clear"),
            ..run(
                "settings-clear-ask",
                "settings-question",
                Markdown,
                Command::Settings,
            )
        },
        View {
            settings: Some(all_open(AppSettings::default())),
            menu: Menu::Press("settings-remember"),
            ..run(
                "settings-off-ask",
                "settings-question",
                Markdown,
                Command::Settings,
            )
        },
        View {
            settings: Some(all_open(AppSettings {
                language: Some("ja".into()),
                text_size: omriss_ui::TextSize::OFFERED[2],
                ..AppSettings::default()
            })),
            menu: Menu::Press("settings-reset"),
            steps: vec![
                Step::Run(Command::Settings),
                Step::Settings(SettingsEvent::Wrap(false)),
                Step::Settings(SettingsEvent::RememberOff),
                Step::Settings(SettingsEvent::Disclosure(Disclosure::RecentFiles, true)),
            ],
            ..view("settings-reset-ask", "settings-question", Markdown)
        },
        View {
            settings: Some(all_open(AppSettings::default())),
            steps: vec![
                Step::Run(Command::Settings),
                Step::Settings(SettingsEvent::ClearRecent),
            ],
            ..view("settings-done", "settings-done", Markdown)
        },
        // The Open recent list (RFC-083 §15 item 6): with long names, with nothing, and with remembering off.
        View {
            recent_on_disk: true,
            ..run(
                "open-recent",
                "open-recent-modal",
                Markdown,
                Command::OpenRecent,
            )
        },
        // Nothing in the list: the file the view opens is forgotten first.
        View {
            steps: vec![
                Step::Settings(SettingsEvent::ClearRecent),
                Step::Run(Command::OpenRecent),
            ],
            ..view("open-recent-empty", "open-recent-none", Markdown)
        },
        View {
            settings: Some(AppSettings {
                remember_recent: false,
                recent_files: long_recent_list(),
                ..AppSettings::default()
            }),
            ..run(
                "open-recent-off",
                "open-recent-none",
                Markdown,
                Command::OpenRecent,
            )
        },
        // "Wrap long lines" off: the fields scroll sideways, and the page never does.
        View {
            settings: no_wrap(),
            ..view("writing-no-wrap", "body-editor", Markdown)
        },
        View {
            settings: no_wrap(),
            ..run("file-text-no-wrap", "raw-pre", Markdown, Command::ToggleRaw)
        },
        View {
            settings: no_wrap(),
            ..view("json-value-no-wrap", "structured-kind-label", JsonValue)
        },
        View {
            notice: true,
            ..view("notice", "settings-notice", Markdown)
        },
        View {
            notices_naming_files: true,
            ..view("notice-naming-files", "settings-notice", Markdown)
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
        // The same dialog asking for a title that is not there yet: the field is empty, and its name is in sight
        // (RFC-079 §10).
        dialog(
            "dialog-title-new",
            Modal::SectionTitle {
                action: SectionTitleAction::AddInside,
                initial_title: String::new(),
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
        File::EmptySection => (
            "release-notes.md",
            Some("# Release notes for the quarter\n\n# Next\n\nx\n"),
        ),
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

/// The view as the application draws it with `size` in its settings: the toolbar's gate, `data-text-size`, is drawn by the toolbar
/// from that size (RFC-080 §15.3), so the markup is the one the size makes, as the first render of a window that opens at it.
///
/// `window` is the window the page is to be measured in, as `(width in CSS pixels, text size in percent)`: the page is then narrow when
/// `omriss_ui::is_narrow` says it is, which is what the page's own script says to the application (RFC-080 §15.1 item 3), and the
/// panel's view is narrow in any. With `None` the window is not narrow. **Private: a check gets a page from [`markup_in`] alone**
/// (RFC-080 §15.8 item 4), so that none can measure markup that is not its window's.
fn render_at(
    view: &View,
    locale: Locale,
    dir: &Path,
    size: Option<omriss_ui::TextSize>,
    window: Option<(u32, u16)>,
) -> String {
    let start = write(dir, view.file).map_or(StartupArg::None, StartupArg::Path);
    let notices = if view.notices_naming_files {
        let folder = dir.join("a-folder-name-that-is-long-enough-to-need-wrapping-in-a-notice");
        StartupNotices(vec![
            SettingsNotice::Unreadable {
                why: UnreadableWhy::NotToml,
                file: folder.join("settings.toml"),
                kept_as: Some(folder.join("settings.toml.bak")),
                at_start: true,
            },
            SettingsNotice::Unreadable {
                why: UnreadableWhy::CannotRead(std::io::ErrorKind::PermissionDenied),
                file: folder.join("other-settings.toml"),
                kept_as: None,
                at_start: false,
            },
        ])
    } else if view.notice {
        StartupNotices(vec![SettingsNotice::CannotSave {
            why: SaveWhy::NoFolder,
        }])
    } else {
        StartupNotices::default()
    };
    let mut settings = view.settings.clone();
    if view.recent_on_disk {
        settings = Some(AppSettings {
            recent_files: recent_on_disk(dir),
            ..settings.unwrap_or_default()
        });
    }
    if let Some(text_size) = size {
        settings = Some(AppSettings {
            text_size,
            ..settings.unwrap_or_default()
        });
    }
    let store = settings.map(SettingsStore::holding).unwrap_or_default();
    let narrow = view.panel
        || window.is_some_and(|(width, percent)| {
            omriss_ui::is_narrow(f64::from(width), 16.0 * f64::from(percent) / 100.0)
        });
    let mut dom = VirtualDom::new(App)
        .with_root_context(omriss_components::NarrowAtStart(narrow))
        .with_root_context(start)
        .with_root_context(store)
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
        Menu::Press(id) => Some(element_with(&edits, "id", id)),
    };
    if let Some(button) = button {
        click(&mut dom, button.expect("the menu's button"));
        settle(&mut dom);
    }
    dioxus_ssr::render(&dom)
}

/// The view's markup as the application draws it **for the window it is to be measured in** (`window`, in CSS pixels) at `percent` of the
/// text size: the page is narrow, and the Document Map a panel, when `omriss_ui::is_narrow` says so for that width at that size, as the
/// page's own script says it to the application (RFC-080 §15.1 item 3). **The one way a check gets a page** (§15.8 item 4: every check
/// renders each window's own markup): no other function of the check renders a view, so there is no markup to measure in a window that is
/// not that window's. For a size the application offers it is the application's own render with that size in its settings: the toolbar
/// has drawn its gate in the first render. A size that is not yet a `TextSize` (175 and 200 %, until RFC-080 §15.1 PR 4 offers them and
/// this goes) is rendered at the normal size (whatever size the view's own settings have) and the gate is set by this one function, on the
/// toolbar, to the value the toolbar would draw.
pub(super) fn markup_in(
    view: &View,
    locale: Locale,
    dir: &Path,
    percent: u16,
    window: (u32, u32),
) -> String {
    let window = Some((window.0, percent));
    match omriss_ui::TextSize::from_percent(i64::from(percent)) {
        Some(size) => render_at(view, locale, dir, Some(size), window),
        None => {
            let markup = render_at(view, locale, dir, Some(omriss_ui::TextSize::NORMAL), window);
            // The page's own style sheet is in the markup and names the gate; the toolbar is after it.
            let (sheet, page) = markup.split_once("</style>").expect("the style sheet");
            let normal = "data-text-size=\"100\"";
            assert_eq!(
                page.matches(normal).count(),
                1,
                "the toolbar's gate in {}",
                view.name
            );
            format!(
                "{sheet}</style>{}",
                page.replacen(normal, &format!("data-text-size=\"{percent}\""), 1)
            )
        }
    }
}
