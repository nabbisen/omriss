//! RFC-093 §4.6, Level 2: the settings writer, with a real runtime, a window-less VirtualDom, a real settings file and
//! a write that can be held, made to fail and released from the test.
//!
//! What is checked: a change is used at once and the call returns before the write (the window is not held); changes made
//! while a write runs are written by **one** next write, in order, the latest value of a setting winning; a failed write
//! is said and tried again by the next change; the close waits for a write and writes what the window is itself.

use std::cell::Cell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use dioxus::dioxus_core::NoOpMutations;
use omriss_ui::EditorSession;
use omriss_ui::i18n::Locale;

use super::*;
use crate::shell::app_ctx::Modal;
use crate::shell::save_flow::{CLOSE_WAITS, Saving, wait_for_saves};
use crate::storage::settings::{Begun, SettingsNotice, SettingsStore, WindowSize};

// ── the write, held, failed and released by the test ─────────────────────────

struct Wire {
    /// Writes that have begun.
    started: usize,
    /// While true a write waits before it writes.
    hold: bool,
    /// The next write that is let through fails with this.
    fail_next: Option<io::ErrorKind>,
    /// What each write was given, in order.
    texts: Vec<String>,
}

static WIRE: Mutex<Wire> = Mutex::new(Wire {
    started: 0,
    hold: false,
    fail_next: None,
    texts: Vec::new(),
});
static WIRE_MOVED: Condvar = Condvar::new();
/// The tests share the wire and the close gate: one at a time.
static SERIAL: Mutex<()> = Mutex::new(());

fn wire() -> MutexGuard<'static, Wire> {
    WIRE.lock().unwrap_or_else(|e| e.into_inner())
}

fn held_write(path: &Path, text: &str) -> io::Result<()> {
    let mut w = wire();
    w.started += 1;
    w.texts.push(text.to_string());
    WIRE_MOVED.notify_all();
    while w.hold {
        w = WIRE_MOVED.wait(w).unwrap_or_else(|e| e.into_inner());
    }
    if let Some(kind) = w.fail_next.take() {
        return Err(io::Error::from(kind));
    }
    drop(w);
    crate::file::durable_write::write_durably(path, text.as_bytes()).map(|_| ())
}

fn panicking_write(_: &Path, _: &str) -> io::Result<()> {
    panic!("a test: the writer's thread stops");
}

fn release() {
    wire().hold = false;
    WIRE_MOVED.notify_all();
}

// ── the stand ────────────────────────────────────────────────────────────────

/// How a test's store writes.
type Writer = fn(&Path, &str) -> io::Result<()>;

thread_local! {
    static CTX: Cell<Option<AppCtx>> = const { Cell::new(None) };
    static STORE: Cell<Option<(PathBuf, Writer)>> = const { Cell::new(None) };
}

fn host() -> Element {
    let (path, writer) = STORE.with(Cell::take).expect("a store to hold");
    let ctx = AppCtx {
        session: use_signal(EditorSession::new_document),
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
        settings: use_signal(move || SettingsStore::writing_with(path, writer)),
        notices: use_signal(Vec::new),
        wrap: use_signal(|| true),
        text_size: use_signal(omriss_ui::TextSize::default),
        colors: use_signal(omriss_ui::Colors::default),
        writing_font: use_signal(omriss_ui::WritingFont::default),
        line_spacing: use_signal(omriss_ui::LineSpacing::default),
        system_palette: use_signal(|| omriss_ui::Palette::Dark),
        settings_undo: use_signal(|| None),
        saving: use_signal(Saving::default),
    };
    CTX.with(|c| c.set(Some(ctx)));
    rsx! {}
}

struct Dir(PathBuf);

impl Dir {
    fn new(label: &str) -> Self {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "omriss-settingswriter-{}-{label}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
    fn file(&self) -> PathBuf {
        self.0.join("settings.toml")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Stand {
    rt: tokio::runtime::Runtime,
    dom: VirtualDom,
    ctx: AppCtx,
    _serial: MutexGuard<'static, ()>,
}

impl Drop for Stand {
    /// A test that fails while a write is held must not hang on the runtime waiting for it: the write is let go first.
    fn drop(&mut self) {
        release();
    }
}

fn stand(dir: &Dir, writer: Writer) -> Stand {
    let serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    *wire() = Wire {
        started: 0,
        hold: false,
        fail_next: None,
        texts: Vec::new(),
    };
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    STORE.with(|s| s.set(Some((dir.file(), writer))));
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    let ctx = CTX.with(Cell::get).expect("mounted");
    Stand {
        rt,
        dom,
        ctx,
        _serial: serial,
    }
}

impl Stand {
    /// Runs `f` as an event handler would be run: on this thread, inside the page's scope.
    fn run<R>(&mut self, f: impl FnOnce(AppCtx) -> R) -> R {
        let ctx = self.ctx;
        let _in_the_runtime = self.rt.enter();
        self.dom.in_scope(ScopeId::ROOT, || f(ctx))
    }

    /// Lets the window's thread run what is waiting for it (the continuations) until `done`, for at most 10 s.
    fn until(&mut self, what: &str, done: impl Fn(AppCtx) -> bool) {
        let ctx = self.ctx;
        let limit = Instant::now() + Duration::from_secs(10);
        let dom = &mut self.dom;
        self.rt.block_on(async {
            while !done(ctx) {
                assert!(Instant::now() < limit, "timed out waiting for: {what}");
                let _ = tokio::time::timeout(Duration::from_millis(20), dom.wait_for_work()).await;
                dom.render_immediate(&mut NoOpMutations);
            }
        });
    }

    /// Lets the page run until `n` writes have begun.
    fn began(&mut self, n: usize) {
        self.until("a write began", |_| wire().started >= n);
    }

    fn settle(&mut self) {
        self.until("no write in flight", |ctx| {
            !ctx.settings.peek().is_writing()
        });
    }

    fn change(&mut self, change: SettingChange) {
        self.run(|ctx| change_settings(ctx, change));
    }

    fn settings(&mut self) -> crate::storage::settings::AppSettings {
        self.ctx.settings.peek().settings().clone()
    }

    fn notices(&mut self) -> Vec<SettingsNotice> {
        self.ctx.notices.peek().clone()
    }
}

fn file_text(dir: &Dir) -> String {
    fs::read_to_string(dir.file()).unwrap_or_default()
}

// ── the tests ────────────────────────────────────────────────────────────────

/// §4.6: the call returns before the disk is touched, and the change is used at once.
#[test]
fn a_change_is_used_at_once_and_written_off_the_thread() {
    let dir = Dir::new("at-once");
    let mut stand = stand(&dir, held_write);
    wire().hold = true;
    stand.change(SettingChange::LineWrap(false));
    assert!(!stand.settings().line_wrap, "used at once");
    assert!(stand.ctx.settings.peek().is_writing());
    stand.began(1);
    assert_eq!(
        file_text(&dir),
        "",
        "the call returned while the write was held: nothing is on the disk yet"
    );
    release();
    stand.settle();
    assert!(file_text(&dir).contains("line_wrap = false"));
    assert!(!stand.settings().line_wrap);
}

/// §4.6: requests are written in order, and the latest value wins when several wait, in **one** write.
#[test]
fn changes_made_during_a_write_are_written_by_one_next_write_the_latest_value_winning() {
    let dir = Dir::new("queued");
    let mut stand = stand(&dir, held_write);
    wire().hold = true;
    stand.change(SettingChange::LineWrap(false));
    stand.began(1);
    // While it is held: three choices of the text size (one setting), two files opened, and the map hidden.
    stand.change(SettingChange::TextSize(omriss_ui::TextSize::NORMAL));
    stand.change(SettingChange::DocumentMap(false));
    stand.change(SettingChange::Opened("/tmp/a.md".to_string()));
    stand.change(SettingChange::Opened("/tmp/b.md".to_string()));
    stand.change(SettingChange::Colors(omriss_ui::Colors::Computer));
    assert_eq!(wire().started, 1, "no second write while one runs");
    release();
    stand.settle();
    assert_eq!(
        wire().started,
        2,
        "one next write for everything that was asked meanwhile, not one for each"
    );
    let text = file_text(&dir);
    assert!(text.contains("line_wrap = false"), "{text}");
    assert!(text.contains("document_map_visible = false"), "{text}");
    let settings = stand.settings();
    assert!(!settings.document_map_visible);
    assert_eq!(
        settings.recent_files,
        vec!["/tmp/b.md".to_string(), "/tmp/a.md".to_string()],
        "in the order they were asked"
    );
    assert!(!settings.line_wrap, "what the first write wrote stays");
}

/// What is asked for while a write runs is used at once, and is still there when that write ends: the file's answer
/// does not take it back.
#[test]
fn a_change_made_during_a_write_is_not_taken_back_by_the_end_of_it() {
    let dir = Dir::new("not-taken-back");
    let mut stand = stand(&dir, held_write);
    wire().hold = true;
    stand.change(SettingChange::LineWrap(false));
    stand.began(1);
    stand.change(SettingChange::LineWrap(true));
    assert!(stand.settings().line_wrap);
    release();
    stand.settle();
    assert!(
        stand.settings().line_wrap,
        "the first write wrote `false`, and the second `true`"
    );
    assert!(file_text(&dir).contains("line_wrap = true"));
}

/// §12 of RFC-083, unchanged: a write that fails says so, once; the change stays and the next change writes it too.
#[test]
fn a_failed_write_is_said_and_the_next_change_writes_it_too() {
    let dir = Dir::new("failed");
    let mut stand = stand(&dir, held_write);
    wire().fail_next = Some(io::ErrorKind::PermissionDenied);
    stand.change(SettingChange::LineWrap(false));
    stand.settle();
    assert!(
        stand
            .notices()
            .iter()
            .any(|n| matches!(n, SettingsNotice::CannotSave { .. })),
        "{:?}",
        stand.notices()
    );
    assert!(!stand.settings().line_wrap, "used, whatever the disk says");
    stand.change(SettingChange::DocumentMap(false));
    stand.settle();
    let text = file_text(&dir);
    assert!(text.contains("line_wrap = false"), "{text}");
    assert!(text.contains("document_map_visible = false"), "{text}");
    assert!(
        !stand
            .notices()
            .iter()
            .any(|n| matches!(n, SettingsNotice::CannotSave { .. })),
        "a write that works takes the notice away"
    );
}

/// A change made while a write that then fails runs is written by the next write, with what failed.
#[test]
fn a_change_made_during_a_write_that_fails_is_written_with_what_failed() {
    let dir = Dir::new("failed-queued");
    let mut stand = stand(&dir, held_write);
    {
        let mut w = wire();
        w.hold = true;
        w.fail_next = Some(io::ErrorKind::PermissionDenied);
    }
    stand.change(SettingChange::LineWrap(false));
    stand.began(1);
    stand.change(SettingChange::DocumentMap(false));
    release();
    stand.settle();
    assert_eq!(wire().started, 2);
    let text = file_text(&dir);
    assert!(text.contains("line_wrap = false"), "{text}");
    assert!(text.contains("document_map_visible = false"), "{text}");
}

/// A write whose thread panics is a write that failed, said in the words of any other, and the next change writes it.
#[test]
fn a_writer_that_stops_is_a_failed_write() {
    let dir = Dir::new("panic");
    let mut stand = stand(&dir, panicking_write);
    stand.change(SettingChange::LineWrap(false));
    stand.settle();
    assert!(
        stand
            .notices()
            .iter()
            .any(|n| matches!(n, SettingsNotice::CannotSave { .. })),
        "{:?}",
        stand.notices()
    );
    assert!(!stand.ctx.settings.peek().is_writing());
}

/// §4.5, for the settings: a close waits for a write that runs.
#[test]
fn the_close_waits_for_a_settings_write() {
    let dir = Dir::new("close");
    let mut stand = stand(&dir, held_write);
    wire().hold = true;
    stand.change(SettingChange::LineWrap(false));
    stand.began(1);
    assert!(
        !wait_for_saves(Duration::from_millis(150)),
        "a write is running: the close has to wait"
    );
    release();
    assert!(wait_for_saves(CLOSE_WAITS), "and it is over");
    assert!(file_text(&dir).contains("line_wrap = false"));
}

/// The close writes what the window is, there: the write behind it, if any, is over, and a task would never run.
#[test]
fn the_close_writes_the_window_where_it_is() {
    let dir = Dir::new("close-now");
    let mut stand = stand(&dir, held_write);
    wire().hold = true;
    stand.change(SettingChange::LineWrap(false));
    stand.began(1);
    release();
    assert!(wait_for_saves(CLOSE_WAITS));
    // The window's thread is blocked in the handler: its continuation has not run, and the store still thinks a write runs.
    assert!(stand.ctx.settings.peek().is_writing());
    stand.run(|ctx| {
        change_settings_now(
            ctx,
            SettingChange::WindowSize(WindowSize {
                width: 900,
                height: 700,
            }),
        )
    });
    let text = file_text(&dir);
    assert!(text.contains("line_wrap = false"), "{text}");
    assert!(text.contains("900"), "the size is in the file: {text}");
    assert!(!stand.ctx.settings.peek().is_writing());
}

/// The window's own changes are written off the thread while it is open and **there** when it closes: a task handed to
/// the runtime from a handler that blocks the window's thread is never run.
#[test]
fn the_window_state_is_written_there_when_it_closes_and_off_the_thread_otherwise() {
    let code = omriss_source_text::without_test_modules(include_str!("../window_state.rs"));
    let closing = code.find("if closing {").expect("the close is told apart");
    let now = code[closing..]
        .find("change_settings_now(ctx, change)")
        .expect("a close writes there");
    let later = code[closing..]
        .find("change_settings(ctx, change)")
        .expect("a resize writes off the thread");
    assert!(now < later);
    // And the store's blocking write has no other caller than the close and the tests.
    for (file, text) in [
        ("actions.rs", include_str!("../actions.rs")),
        ("dispatch.rs", include_str!("../dispatch.rs")),
        ("open_recent.rs", include_str!("../open_recent.rs")),
        ("settings_dialog.rs", include_str!("../settings_dialog.rs")),
    ] {
        let code = omriss_source_text::without_test_modules(text);
        assert!(
            !code.contains("change_settings_now"),
            "{file} writes the settings on the window's thread"
        );
    }
}

/// The store's three steps by hand: what a write answers is not the last word on what was asked while it ran.
#[test]
fn the_end_of_a_write_keeps_what_was_asked_while_it_ran_and_hands_back_the_next_write() {
    let dir = Dir::new("steps");
    let mut store = SettingsStore::writing_with(dir.file(), |path, text| {
        crate::file::durable_write::write_durably(path, text.as_bytes()).map(|_| ())
    });
    let Begun::Write(first) = store.begin(SettingChange::LineWrap(false)) else {
        panic!("nothing was running: this is the write");
    };
    assert!(
        matches!(
            store.begin(SettingChange::DocumentMap(false)),
            Begun::Queued
        ),
        "a write runs: this is written by the next one"
    );
    assert!(!store.settings().line_wrap && !store.settings().document_map_visible);
    let (update, next) = store.finish(first.run());
    assert!(update.saved);
    assert!(
        !store.settings().document_map_visible,
        "the file the first write read said the map is shown: what was asked since is on top of it"
    );
    assert_eq!(
        store.pending_len(),
        1,
        "only what the first write wrote is cleared"
    );
    let next = next.expect("something was asked while it ran: the next write");
    let (_, after) = store.finish(next.run());
    assert!(after.is_none(), "and nothing is left");
    assert_eq!(store.pending_len(), 0);
    assert!(file_text(&dir).contains("document_map_visible = false"));
}
