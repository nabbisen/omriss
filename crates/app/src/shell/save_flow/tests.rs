//! RFC-093 §4.7, Level 2: the save off the window's thread, with a real runtime, a window-less VirtualDom, real files
//! and a write that can be held, made to fail, and released from the test.
//!
//! What is checked is what §4.8 asks for: the window is not held (the continuation, not the call, ends a save); "Saved" is
//! for the text that reached the disk, not for what was typed meanwhile; one job at a time, and no request lost; a close
//! waits; RFC-068's outcomes are the ones they were.

use std::cell::Cell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use dioxus::dioxus_core::NoOpMutations;
use omriss_components::{ExtModifiedChoice, UnsavedChoice};
use omriss_ui::EditorSession;
use omriss_ui::i18n::Locale;

use super::*;
use crate::file::file_dialog::{OpenOutcome, open_markdown_path};
use crate::shell::actions::{handle_ext_modified_choice, handle_unsaved_choice};

// ── the write, held, failed and released by the test ─────────────────────────

struct Wire {
    /// Writes that have begun.
    started: usize,
    /// While true a write waits before it writes.
    hold: bool,
    /// The next write that is let through fails with this.
    fail_next: Option<io::ErrorKind>,
}

static WIRE: Mutex<Wire> = Mutex::new(Wire {
    started: 0,
    hold: false,
    fail_next: None,
});
static WIRE_MOVED: Condvar = Condvar::new();
/// The tests share the wire and the close gate: one at a time.
static SERIAL: Mutex<()> = Mutex::new(());

fn wire() -> MutexGuard<'static, Wire> {
    WIRE.lock().unwrap_or_else(|e| e.into_inner())
}

fn held_write(path: &Path, bytes: &[u8]) -> io::Result<Durability> {
    let mut w = wire();
    w.started += 1;
    WIRE_MOVED.notify_all();
    while w.hold {
        w = WIRE_MOVED.wait(w).unwrap_or_else(|e| e.into_inner());
    }
    if let Some(kind) = w.fail_next.take() {
        return Err(io::Error::from(kind));
    }
    drop(w);
    durable_write::write_durably(path, bytes)
}

fn release() {
    wire().hold = false;
    WIRE_MOVED.notify_all();
}

// ── the stand ────────────────────────────────────────────────────────────────

thread_local! {
    static CTX: Cell<Option<AppCtx>> = const { Cell::new(None) };
}

fn host() -> Element {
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
        settings: use_signal(Default::default),
        notices: use_signal(Vec::new),
        wrap: use_signal(|| true),
        text_size: use_signal(omriss_ui::TextSize::default),
        colors: use_signal(omriss_ui::Colors::default),
        writing_font: use_signal(omriss_ui::WritingFont::default),
        line_spacing: use_signal(omriss_ui::LineSpacing::default),
        system_palette: use_signal(|| omriss_ui::Palette::Dark),
        settings_undo: use_signal(|| None),
        saving: use_signal(|| Saving {
            write: held_write,
            ..Saving::default()
        }),
    };
    CTX.with(|c| c.set(Some(ctx)));
    rsx! {}
}

struct Dir(PathBuf);

impl Dir {
    fn new(label: &str) -> Self {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "omriss-saveflow-{}-{label}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    /// What is in the folder besides `keep`: a temporary file left behind would be here.
    fn others(&self, keep: &str) -> Vec<String> {
        fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n != keep)
            .collect()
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

fn stand() -> Stand {
    let serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    *wire() = Wire {
        started: 0,
        hold: false,
        fail_next: None,
    };
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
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

    /// Lets the page run until `n` writes have begun: the job is a task of the page, which starts when the page is polled.
    fn began(&mut self, n: usize) {
        self.until("a write began", |_| wire().started >= n);
    }

    fn settle(&mut self) {
        self.until("no job in flight", |ctx| !ctx.saving.peek().in_flight);
    }

    /// Opens `path` as the application does on Open: its text, profile and stamp.
    fn open(&mut self, path: &Path) {
        let OpenOutcome::Loaded {
            text,
            path,
            profile,
            stamp,
        } = open_markdown_path(path)
        else {
            panic!("could not open {}", path.display());
        };
        self.run(|mut ctx| {
            let mut session = EditorSession::open_with_profile(text, Some(path), profile).unwrap();
            session.set_disk_stamp(Some(stamp));
            ctx.session.set(session);
        });
    }

    /// Types `body` into the first section and commits it, as a blur does.
    fn type_body(&mut self, body: &str) {
        self.run(|mut ctx| {
            let mut session = ctx.session.write();
            let id = session.outline_items()[0].id;
            let base = session.focus(id).unwrap();
            session
                .commit_focused_body(&base, body.to_string())
                .unwrap();
            // The field shows what was committed, as it does in the page: a draft that differed would be committed over it.
            ctx.draft.set(body.to_string());
        });
    }

    fn source(&self) -> String {
        self.ctx.session.peek().source().to_string()
    }

    fn unsaved(&self) -> bool {
        self.ctx.session.peek().is_dirty()
    }

    fn status(&self) -> String {
        self.ctx.status.peek().clone()
    }
}

fn start(label: &str, text: &str) -> (Stand, Dir, PathBuf) {
    let dir = Dir::new(label);
    let path = dir.file("a.md");
    fs::write(&path, text).unwrap();
    let mut stand = stand();
    stand.open(&path);
    (stand, dir, path)
}

// ── the window is not held, and "Saved" is for what was written (§4.2) ───────

/// Text typed while the write runs is not saved by "Saved": the file has the text before the typing, the document is
/// still unsaved, and a second save writes the rest.
#[test]
fn typing_during_a_slow_write_stays_unsaved_and_a_second_save_writes_it() {
    let (mut stand, dir, path) = start("typing", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    let before_the_typing = stand.source();
    wire().hold = true;
    stand.run(|ctx| handle_save(ctx, false));
    // The call has returned with the write still held: the window's thread was not.
    stand.began(1);
    assert!(stand.ctx.saving.peek().in_flight);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "# A\n\none\n",
        "nothing written yet"
    );

    stand.type_body("\nthree\n");
    let after_the_typing = stand.source();
    assert_ne!(before_the_typing, after_the_typing);
    release();
    stand.settle();

    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        before_the_typing,
        "the file has the text before the typing"
    );
    assert_eq!(stand.source(), after_the_typing);
    assert!(
        stand.unsaved(),
        "what was typed during the write is not saved"
    );

    stand.run(|ctx| handle_save(ctx, false));
    stand.settle();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        after_the_typing,
        "a second save writes the rest"
    );
    assert!(!stand.unsaved());
    assert_eq!(stand.status(), "status.saved");
    assert_eq!(
        dir.others("a.md"),
        Vec::<String>::new(),
        "no temporary file is left"
    );
}

/// Undo during the write is the same: what the document is now is not what was written.
#[test]
fn an_edit_that_is_undone_during_the_write_leaves_the_text_that_was_written_marked_saved() {
    let (mut stand, _dir, path) = start("undo", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    let written = stand.source();
    wire().hold = true;
    stand.run(|ctx| handle_save(ctx, false));
    stand.began(1);
    stand.type_body("\nthree\n");
    // Back to what is being written: the document and the file agree, so it is not unsaved.
    stand.run(|mut ctx| {
        let _ = ctx.session.write().undo();
    });
    assert_eq!(stand.source(), written);
    release();
    stand.settle();
    assert_eq!(fs::read_to_string(&path).unwrap(), written);
    assert!(!stand.unsaved(), "the text is the text that was written");
}

// ── one job at a time, and a save asked during one (§4.3) ────────────────────

#[test]
fn a_save_asked_for_during_a_job_is_remembered_once_and_runs_after_it_with_the_text_as_it_then_is()
{
    let (mut stand, _dir, path) = start("followup", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    wire().hold = true;
    stand.run(|ctx| handle_save(ctx, false));
    stand.began(1);
    // Asked for three times, and the text moves on: one follow-up is remembered, and none runs at once.
    stand.run(|ctx| handle_save(ctx, false));
    stand.type_body("\nthree\n");
    stand.run(|ctx| handle_save(ctx, false));
    stand.run(|ctx| handle_save(ctx, false));
    assert_eq!(stand.ctx.saving.peek().follow_up, Some(false));
    assert_eq!(
        wire().started,
        1,
        "no second write began while the first is running"
    );
    release();
    stand.settle();
    assert_eq!(wire().started, 2, "one follow-up, not three");
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        stand.source(),
        "it wrote the text as it then was"
    );
    assert!(!stand.unsaved());
}

/// RFC-093 §5 decision 1: a Save As is a different request from a Save, and dropping it silently would mislead. It
/// replaces a waiting Save; a Save behind a waiting Save As adds nothing, because the Save As saves the text.
#[test]
fn a_save_as_replaces_a_waiting_save_and_a_save_behind_a_save_as_adds_nothing() {
    let (mut stand, _dir, path) = start("save-as-follow-up", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    wire().hold = true;
    stand.run(|ctx| handle_save(ctx, false));
    stand.began(1);
    // Only remembered: no dialog opens while the job runs.
    stand.run(|ctx| handle_save(ctx, false));
    assert_eq!(stand.ctx.saving.peek().follow_up, Some(false));
    stand.run(|ctx| handle_save(ctx, true));
    assert_eq!(
        stand.ctx.saving.peek().follow_up,
        Some(true),
        "the Save As replaced the Save"
    );
    stand.run(|ctx| handle_save(ctx, false));
    assert_eq!(
        stand.ctx.saving.peek().follow_up,
        Some(true),
        "a Save behind a waiting Save As adds nothing"
    );
    stand.run(|ctx| handle_save(ctx, true));
    assert_eq!(stand.ctx.saving.peek().follow_up, Some(true));
    assert_eq!(wire().started, 1, "no second write began");
    // The Save As would open the file dialog, which is a native modal: it is taken back before the job ends.
    stand.ctx.saving.write().follow_up = None;
    release();
    stand.settle();
    assert_eq!(wire().started, 1);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "# A\n\ntwo\n",
        "the first job wrote the text it was given"
    );
}

#[test]
fn a_failed_job_drops_the_follow_up_and_says_why() {
    let (mut stand, _dir, path) = start("failed", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    {
        let mut w = wire();
        w.hold = true;
        w.fail_next = Some(io::ErrorKind::PermissionDenied);
    }
    stand.run(|ctx| handle_save(ctx, false));
    stand.began(1);
    stand.run(|ctx| handle_save(ctx, false));
    release();
    stand.settle();
    assert_eq!(
        wire().started,
        1,
        "a save after a failure is the user's choice: the follow-up did not run"
    );
    assert_eq!(stand.status(), "error.save.permission_denied");
    assert!(stand.unsaved());
    assert_eq!(fs::read_to_string(&path).unwrap(), "# A\n\none\n");
}

/// New, and the others that replace the document, wait for the job and then run as they would.
#[test]
fn new_waits_for_the_job_and_then_runs() {
    let (mut stand, _dir, _path) = start("new", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    wire().hold = true;
    stand.run(|ctx| handle_save(ctx, false));
    stand.began(1);
    stand.run(handle_new_guarded);
    assert!(
        stand.ctx.session.peek().file_path().is_some(),
        "the document is not replaced under the job"
    );
    assert_eq!(stand.ctx.saving.peek().deferred, Some(Deferred::New));
    release();
    stand.settle();
    stand.until("the new document", |ctx| {
        ctx.session.peek().file_path().is_none()
    });
    assert!(stand.ctx.saving.peek().deferred.is_none());
}

#[test]
fn open_open_recent_and_reload_are_remembered_during_a_job_and_the_last_one_asked_for_wins() {
    let (mut stand, _dir, _path) = start("deferred", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    wire().hold = true;
    stand.run(|ctx| handle_save(ctx, false));
    stand.began(1);
    stand.run(handle_open_guarded);
    assert_eq!(stand.ctx.saving.peek().deferred, Some(Deferred::Open));
    stand.run(|ctx| open_recent_path(ctx, "b.md".into()));
    assert_eq!(
        stand.ctx.saving.peek().deferred,
        Some(Deferred::OpenRecent("b.md".into()))
    );
    stand.run(handle_reload);
    assert_eq!(stand.ctx.saving.peek().deferred, Some(Deferred::Reload));
    assert_eq!(
        *stand.ctx.modal.peek(),
        Modal::None,
        "no dialog is asked while the job runs"
    );
    release();
    stand.settle();
}

// ── the unsaved-changes dialog goes on from the continuation (§4.3) ──────────

#[test]
fn save_then_new_goes_on_when_saved_and_nothing_is_unsaved() {
    let (mut stand, _dir, path) = start("then-new", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    let text = stand.source();
    stand.run(|mut ctx| ctx.modal.set(Modal::UnsavedBeforeNew));
    wire().hold = true;
    stand.run(|ctx| handle_unsaved_choice(UnsavedChoice::Save, ctx));
    stand.began(1);
    assert_eq!(
        *stand.ctx.modal.peek(),
        Modal::None,
        "the dialog is out of the way while the save runs"
    );
    assert!(
        stand.ctx.session.peek().file_path().is_some(),
        "and nothing read the result on the line after"
    );
    release();
    stand.settle();
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
    assert!(
        stand.ctx.session.peek().file_path().is_none(),
        "the new document is open"
    );
}

#[test]
fn save_then_new_stays_and_the_dialog_comes_back_when_the_save_failed() {
    let (mut stand, _dir, _path) = start("then-failed", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    stand.run(|mut ctx| ctx.modal.set(Modal::UnsavedBeforeNew));
    {
        let mut w = wire();
        w.hold = true;
        w.fail_next = Some(io::ErrorKind::StorageFull);
    }
    stand.run(|ctx| handle_unsaved_choice(UnsavedChoice::Save, ctx));
    stand.began(1);
    release();
    stand.settle();
    assert_eq!(*stand.ctx.modal.peek(), Modal::UnsavedBeforeNew);
    assert_eq!(stand.status(), "error.save.storage_full");
    assert!(
        stand.ctx.session.peek().file_path().is_some(),
        "the document was not replaced"
    );
}

#[test]
fn save_then_new_asks_again_when_text_was_typed_while_the_save_ran() {
    let (mut stand, _dir, _path) = start("then-typed", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    stand.run(|mut ctx| ctx.modal.set(Modal::UnsavedBeforeNew));
    wire().hold = true;
    stand.run(|ctx| handle_unsaved_choice(UnsavedChoice::Save, ctx));
    stand.began(1);
    stand.type_body("\nthree\n");
    release();
    stand.settle();
    assert_eq!(
        *stand.ctx.modal.peek(),
        Modal::UnsavedBeforeNew,
        "what is unsaved must not be replaced unseen"
    );
    assert!(stand.ctx.session.peek().file_path().is_some());
}

// ── the file changed on disk (§4.1) ──────────────────────────────────────────

#[test]
fn a_changed_file_raises_the_question_and_overwrite_is_the_same_job_without_the_check() {
    let (mut stand, _dir, path) = start("changed", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    fs::write(&path, "# A\n\nwritten elsewhere\n").unwrap();
    stand.run(|ctx| handle_save(ctx, false));
    stand.settle();
    assert_eq!(*stand.ctx.modal.peek(), Modal::ExternalModified);
    assert_eq!(wire().started, 0, "nothing was written");
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "# A\n\nwritten elsewhere\n"
    );
    assert!(stand.unsaved());

    stand.run(|ctx| handle_ext_modified_choice(ExtModifiedChoice::Overwrite, ctx));
    stand.settle();
    assert_eq!(fs::read_to_string(&path).unwrap(), stand.source());
    assert!(!stand.unsaved());
    assert_eq!(stand.status(), "status.saved");
}

// ── what the user sees (§4.4) ────────────────────────────────────────────────

#[test]
fn saving_is_said_only_when_the_job_has_run_for_250_ms() {
    let (mut stand, _dir, _path) = start("saying", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    // A fast disk: "Saved", and "Saving…" was never there.
    stand.run(|ctx| handle_save(ctx, false));
    stand.settle();
    assert_eq!(stand.status(), "status.saved");

    stand.type_body("\nthree\n");
    wire().hold = true;
    stand.run(|ctx| handle_save(ctx, false));
    stand.began(2);
    stand.rt.block_on(async {
        tokio::time::sleep(Duration::from_millis(100)).await;
    });
    stand.until("pumped", |_| true);
    assert_ne!(stand.status(), "status.saving", "not before 250 ms");
    stand.until("Saving…", |ctx| {
        ctx.status.peek().as_str() == "status.saving"
    });
    release();
    stand.settle();
    assert_eq!(stand.status(), "status.saved", "\"Saved\" replaces it");
}

// ── a close waits (§4.5) ─────────────────────────────────────────────────────

#[test]
fn a_close_waits_for_the_save_and_the_file_is_whole_and_no_temporary_file_is_left() {
    let (mut stand, dir, path) = start("close", "# A\n\none\n");
    stand.type_body("\ntwo\n");
    let text = stand.source();
    wire().hold = true;
    stand.run(|ctx| handle_save(ctx, false));
    stand.began(1);
    assert!(
        !wait_for_saves(Duration::from_millis(100)),
        "a save is running: the close has to wait"
    );
    let t = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(150));
        release();
    });
    let began = Instant::now();
    assert!(
        wait_for_saves(Duration::from_secs(10)),
        "the save ended within the limit"
    );
    assert!(
        began.elapsed() >= Duration::from_millis(100),
        "it waited for the release"
    );
    t.join().unwrap();
    // The process would end here, with the continuation never run: the file is whole and nothing is left beside it.
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
    assert_eq!(dir.others("a.md"), Vec::<String>::new());
    stand.settle();
}

#[test]
fn a_close_with_no_save_running_does_not_wait() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let began = Instant::now();
    assert!(wait_for_saves(Duration::from_secs(10)));
    assert!(began.elapsed() < Duration::from_secs(1));
}

/// The close handler waits for the save **before** it writes the window's state, and the wait is the one the RFC bounds.
#[test]
fn the_close_handler_waits_for_a_save_first() {
    let code = omriss_source_text::without_test_modules(include_str!("../window_state.rs"));
    let close = code
        .find("WindowEvent::CloseRequested")
        .expect("the close handler");
    let body = &code[close..];
    let wait = body.find("wait_for_saves(").expect("it waits for a save");
    let save = body
        .find("save(ctx, monitor")
        .expect("it saves the window state");
    assert!(wait < save);
    assert!(
        include_str!("../save_flow.rs").contains("CLOSE_WAITS: Duration = Duration::from_secs(30)")
    );
}

// ── nothing replaces the document under a job ────────────────────────────────

/// Each way to replace the document that a person can start asks first whether a save is running.
#[test]
fn every_entry_that_replaces_the_document_waits_for_a_running_save() {
    let actions = omriss_source_text::without_test_modules(include_str!("../actions.rs"));
    let recent = omriss_source_text::without_test_modules(include_str!("../open_recent.rs"));
    for (code, name, what) in [
        (&actions, "handle_open_guarded", "Deferred::Open"),
        (&actions, "handle_new_guarded", "Deferred::New"),
        (&actions, "handle_reload", "Deferred::Reload"),
        (&recent, "open_recent_path", "Deferred::OpenRecent"),
    ] {
        let start = code
            .find(&format!("fn {name}("))
            .unwrap_or_else(|| panic!("{name}"));
        let body = &code[start..start + code[start..].find("\n}\n").expect("its end")];
        assert!(
            body.contains(&format!("defer_while_saving(ctx, {what}")),
            "{name}"
        );
    }
}

/// Nothing reads the result of a save on the line after asking for it.
#[test]
fn nothing_reads_the_result_of_a_save_on_the_line_after_asking() {
    let actions = omriss_source_text::without_test_modules(include_str!("../actions.rs"));
    assert!(!actions.contains("handle_save(ctx, false);\n            // The one rule"));
    assert!(actions.contains("handle_save_then(ctx, pending.clone())"));
}
