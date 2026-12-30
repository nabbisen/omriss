//! RFC-083 §15 item 6, level 2: Open recent lists the files that can be opened, says why when it cannot,
//! and opens the one chosen through the ordinary Open: unsaved changes are asked about first, a file that
//! is gone gives the ordinary failure.

use std::cell::Cell;
use std::path::PathBuf;

use dioxus::dioxus_core::NoOpMutations;
use dioxus::prelude::*;
use omriss_components::{Disclosure, OpenRecentEvent, RecentList, UnsavedChoice};
use omriss_ui::EditorSession;
use omriss_ui::i18n::Locale;

use super::{close_recent, handle_open_recent_event, open_recent, recent_list};
use crate::file::failure::OpenFailure;
use crate::shell::actions::handle_unsaved_choice;
use crate::shell::app_ctx::{AppCtx, Modal};
use crate::storage::settings::{AppSettings, SettingsStore};

thread_local! {
    static CTX: Cell<Option<AppCtx>> = const { Cell::new(None) };
    static SETTINGS: std::cell::RefCell<Option<AppSettings>> = const { std::cell::RefCell::new(None) };
}

fn host() -> Element {
    let settings = SETTINGS.with(|s| s.borrow().clone()).expect("settings");
    let store = SettingsStore::holding(settings);
    let ctx = AppCtx {
        session: use_signal(EditorSession::new_empty),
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
        settings: use_signal(|| store),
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

fn with_settings(settings: AppSettings, body: impl FnOnce(AppCtx)) {
    SETTINGS.with(|s| *s.borrow_mut() = Some(settings));
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    let ctx = CTX.with(Cell::get).expect("mounted");
    dom.in_scope(ScopeId::ROOT, || body(ctx));
}

/// Two files that exist, and one that does not.
fn files(label: &str) -> (PathBuf, Vec<String>) {
    let dir =
        std::env::temp_dir().join(format!("omriss-open-recent-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("a.md");
    let b = dir.join("b.md");
    std::fs::write(&a, "# Alpha\n\nfirst\n").unwrap();
    std::fs::write(&b, "# Beta\n\nsecond\n").unwrap();
    let gone = dir.join("gone.md");
    let list = [&b, &gone, &a]
        .iter()
        .map(|p| p.to_str().unwrap().to_string())
        .collect();
    (dir, list)
}

fn settings(list: Vec<String>, remember: bool) -> AppSettings {
    AppSettings {
        recent_files: list,
        remember_recent: remember,
        ..AppSettings::default()
    }
}

#[test]
fn it_opens_and_closes_and_does_not_close_another_dialog() {
    with_settings(settings(Vec::new(), true), |ctx| {
        open_recent(ctx);
        assert_eq!(*ctx.modal.peek(), Modal::OpenRecent);
        close_recent(ctx);
        assert_eq!(*ctx.modal.peek(), Modal::None);
        let mut modal = ctx.modal;
        modal.set(Modal::Settings);
        close_recent(ctx);
        assert_eq!(*ctx.modal.peek(), Modal::Settings);
    });
}

#[test]
fn it_lists_the_files_that_exist_newest_first() {
    let (dir, list) = files("list");
    with_settings(settings(list.clone(), true), |ctx| {
        // The file that is gone is not offered; the others keep their order.
        assert_eq!(
            recent_list(ctx),
            RecentList::Files(vec![list[0].clone(), list[2].clone()])
        );
    });
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn nothing_to_show_is_said_and_remembering_off_is_not_the_same_as_empty() {
    let (dir, list) = files("none");
    with_settings(settings(Vec::new(), true), |ctx| {
        assert_eq!(recent_list(ctx), RecentList::Empty);
    });
    // Remembering is off: a list the file still holds is not shown, whoever wrote it.
    with_settings(settings(list, false), |ctx| {
        assert_eq!(recent_list(ctx), RecentList::NotRemembered);
    });
    // Every file that was listed is gone: empty, not "not remembered".
    with_settings(settings(vec!["/no/such/file.md".into()], true), |ctx| {
        assert_eq!(recent_list(ctx), RecentList::Empty);
    });
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn choosing_a_file_opens_it_closes_the_list_and_lists_it_first() {
    let (dir, list) = files("choose");
    with_settings(settings(list.clone(), true), |ctx| {
        open_recent(ctx);
        handle_open_recent_event(OpenRecentEvent::Open(list[2].clone()), ctx);
        assert_eq!(*ctx.modal.peek(), Modal::None);
        assert_eq!(
            ctx.session
                .peek()
                .file_path()
                .map(|p| p.to_str().unwrap().to_string()),
            Some(list[2].clone())
        );
        assert!(ctx.session.peek().source().contains("# Alpha"));
        assert_eq!(ctx.settings.peek().settings().recent_files[0], list[2]);
    });
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_file_that_is_gone_gives_the_ordinary_open_failure() {
    with_settings(settings(Vec::new(), true), |ctx| {
        handle_open_recent_event(OpenRecentEvent::Open("/no/such/file.md".into()), ctx);
        assert!(
            matches!(
                &*ctx.modal.peek(),
                Modal::OpenError {
                    failure: OpenFailure::NotFound { .. }
                }
            ),
            "{:?}",
            *ctx.modal.peek()
        );
    });
}

/// RFC-074 §16 (§8.1): a recent entry under the document portal's folder is kept when it cannot be reached
/// now, and choosing it says so and what to do; the entry stays in the list.
#[test]
fn a_portal_entry_that_cannot_be_reached_stays_and_says_what_to_do() {
    let (dir, list) = files("portal");
    let portal = "/run/user/1000/doc/no-such-id-for-a-test/notes.md".to_string();
    let mut all = list.clone();
    all.insert(1, portal.clone());
    with_settings(settings(all, true), |ctx| {
        // Listed in its place, though it is not there: the other entry that is gone is not.
        assert_eq!(
            recent_list(ctx),
            RecentList::Files(vec![list[0].clone(), portal.clone(), list[2].clone()])
        );
        open_recent(ctx);
        handle_open_recent_event(OpenRecentEvent::Open(portal.clone()), ctx);
        assert_eq!(
            *ctx.modal.peek(),
            Modal::OpenError {
                failure: OpenFailure::NotReachable
            }
        );
        // Not dropped by having failed.
        assert!(
            ctx.settings
                .peek()
                .settings()
                .recent_files
                .contains(&portal)
        );
        assert!(
            ctx.settings
                .peek()
                .settings()
                .valid_recent_files()
                .contains(&portal)
        );
    });
    // Remembering off: the list is not shown, portal or not.
    with_settings(settings(vec![portal], false), |ctx| {
        assert_eq!(recent_list(ctx), RecentList::NotRemembered);
    });
    let _ = std::fs::remove_dir_all(dir);
}

/// A document with words typed that are not in any file.
fn unsaved(ctx: AppCtx) {
    let mut session = ctx.session;
    session.set(EditorSession::open("# One\n\nfirst\n".to_string(), None).unwrap());
    session.write().settle_on_open();
    let mut draft = ctx.draft;
    draft.set("typed words".to_string());
    assert!(crate::shell::app_ctx::has_unsaved(ctx));
}

#[test]
fn with_unsaved_changes_it_asks_first_and_the_file_waits_for_the_answer() {
    let (dir, list) = files("unsaved");
    with_settings(settings(list.clone(), true), |ctx| {
        unsaved(ctx);
        handle_open_recent_event(OpenRecentEvent::Open(list[0].clone()), ctx);
        assert_eq!(
            *ctx.modal.peek(),
            Modal::UnsavedBeforeOpenRecent {
                path: list[0].clone()
            }
        );
        assert!(
            ctx.session.peek().file_path().is_none(),
            "nothing was opened yet"
        );
        // Cancel: the document stays, with its words.
        handle_unsaved_choice(UnsavedChoice::Cancel, ctx);
        assert_eq!(*ctx.modal.peek(), Modal::None);
        assert!(ctx.session.peek().file_path().is_none());
        assert_eq!(*ctx.draft.peek(), "typed words");
        // Ask again, and discard: the file opens.
        handle_open_recent_event(OpenRecentEvent::Open(list[0].clone()), ctx);
        handle_unsaved_choice(UnsavedChoice::Discard, ctx);
        assert_eq!(*ctx.modal.peek(), Modal::None);
        assert!(ctx.session.peek().source().contains("# Beta"));
    });
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_words_that_say_remembering_is_off_lead_to_settings_with_recent_files_open() {
    with_settings(settings(Vec::new(), false), |ctx| {
        open_recent(ctx);
        handle_open_recent_event(OpenRecentEvent::Settings, ctx);
        assert_eq!(*ctx.modal.peek(), Modal::Settings);
        assert_eq!(
            ctx.settings.peek().settings().open_disclosures,
            vec![Disclosure::RecentFiles.name()]
        );
    });
}
