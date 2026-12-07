//! RFC-064 §9e.4: remote images wait for the reader, per document, for this session only.

use std::path::{Path, PathBuf};

use crate::EditorSession;
use crate::i18n::Locale;

const SOURCE: &str = "# One\n![a diagram](https://example.com/d.png) ![mine](pics/a.png)\n";

fn session() -> EditorSession {
    let mut s = EditorSession::open(SOURCE.into(), None).unwrap();
    let one = s.outline_items()[0].id;
    s.focus(one).unwrap();
    s
}

#[test]
fn a_new_session_waits_and_says_how_many() {
    let s = session();
    assert!(!s.remote_images_loaded());
    let p = s.preview(Locale::En);
    assert_eq!(p.remote_images, 1);
    assert!(
        !p.html.contains("https://example.com/d.png\""),
        "{}",
        p.html
    );
    assert!(!p.html.contains("<img src=\"https:"), "{}", p.html);
    assert!(p.html.contains("Remote image not loaded"), "{}", p.html);
    assert!(
        p.html.contains("<img src=\"pics/a.png\""),
        "a local image is shown at once: {}",
        p.html
    );
}

#[test]
fn the_placeholder_speaks_the_readers_language() {
    let p = session().preview(Locale::Ja);
    assert!(
        p.html.contains("リモート画像は読み込まれていません"),
        "{}",
        p.html
    );
    assert!(!p.html.contains("Remote image not loaded"), "{}", p.html);
}

#[test]
fn asking_loads_the_images_and_the_count_stays() {
    let mut s = session();
    s.load_remote_images();
    assert!(s.remote_images_loaded());
    let p = s.preview(Locale::En);
    assert!(
        p.html.contains("<img src=\"https://example.com/d.png\""),
        "{}",
        p.html
    );
    assert!(!p.html.contains("Remote image not loaded"), "{}", p.html);
    assert_eq!(p.remote_images, 1);
}

#[test]
fn opening_the_same_text_again_starts_with_images_waiting() {
    let mut first = session();
    first.load_remote_images();
    let again = session();
    assert!(!again.remote_images_loaded());
    assert!(
        again
            .preview(Locale::En)
            .html
            .contains("Remote image not loaded")
    );
}

#[test]
fn editing_the_document_does_not_forget_the_choice() {
    // It belongs to the open document, not to the section on show: an edit of the text, a move to
    // another section and back, and an undo all leave it.
    let mut s = EditorSession::open(
        "# One\n![a diagram](https://example.com/d.png)\n\n# Two\nbody\n".into(),
        None,
    )
    .unwrap();
    let one = s.outline_items()[0].id;
    let snapshot = s.focus(one).unwrap();
    s.load_remote_images();
    assert!(s.remote_images_loaded());

    // The document changes: the section's body is edited and committed.
    let edited = format!("{}more words\n", snapshot.body);
    s.commit_focused_body(&snapshot, edited).unwrap();
    assert!(
        s.current_snapshot().unwrap().body.contains("more words"),
        "the edit was made"
    );
    assert!(s.remote_images_loaded(), "after the edit");
    let p = s.preview(Locale::En);
    assert!(
        p.html.contains("<img src=\"https://example.com/d.png\""),
        "{}",
        p.html
    );

    // Another section, and back.
    let two = s.outline_items()[1].id;
    s.focus(two).unwrap();
    s.focus(one).unwrap();
    assert!(s.remote_images_loaded(), "after moving between sections");

    // And the edit undone: still this document.
    s.undo().unwrap();
    assert!(
        !s.current_snapshot().unwrap().body.contains("more words"),
        "the edit was undone"
    );
    assert!(s.remote_images_loaded(), "after undo");
}

// ── where the choice may and may not go (source tests) ──────────────────────

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Every non-test source in the workspace, without its test modules (code after one is read).
fn workspace_code() -> Vec<(PathBuf, String)> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for member in std::fs::read_dir(&crates).unwrap() {
        let src = member.unwrap().path().join("src");
        if src.is_dir() {
            sources(&src, &mut files);
        }
    }
    files
        .into_iter()
        .filter(|f| {
            let name = f.file_name().unwrap().to_string_lossy().into_owned();
            !name.ends_with("tests.rs") && !name.ends_with("_tests.rs") && name != "tests.rs"
        })
        .filter(|f| !f.components().any(|c| c.as_os_str() == "tests"))
        .map(|f| {
            let code =
                omriss_source_text::without_test_modules(&std::fs::read_to_string(&f).unwrap());
            (f, code)
        })
        .collect()
}

fn files_containing(needle: &str) -> Vec<String> {
    workspace_code()
        .into_iter()
        .filter(|(_, code)| {
            code.lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .any(|l| l.contains(needle))
        })
        .map(|(f, _)| {
            f.components()
                .rev()
                .take(3)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect()
}

#[test]
fn only_the_session_calls_the_preview_renderer_and_only_the_pane_injects_its_html() {
    // Every caller of the renderer must pass the choice (RFC-064 §9e.5). There is one, and it is
    // listed here: a second caller is a second place a remote image could be let through.
    for call in ["section_html(", "section_preview(", "document_html("] {
        let found: Vec<_> = files_containing(call)
            .into_iter()
            .filter(|f| !f.ends_with("doc/preview.rs") && !f.ends_with("core/src/lib.rs"))
            .collect();
        assert!(
            found.iter().all(|f| f.ends_with("ui/src/session.rs")),
            "{call} is called outside the session: {found:?}"
        );
    }
    let injecting = files_containing("dangerous_inner_html");
    assert!(
        injecting.len() == 1 && injecting[0].ends_with("preview_pane.rs"),
        "the preview's HTML is injected in one place: {injecting:?}"
    );
}

#[test]
fn the_choice_is_made_in_one_place_and_is_written_nowhere() {
    let mut loads: Vec<String> = files_containing("RemoteImages::Load");
    loads.retain(|f| !f.ends_with("doc/preview.rs"));
    assert_eq!(loads.len(), 1, "{loads:?}");
    assert!(loads[0].ends_with("ui/src/session.rs"), "{loads:?}");

    let session = workspace_code()
        .into_iter()
        .find(|(f, _)| f.ends_with("ui/src/session.rs"))
        .unwrap()
        .1;
    // It becomes true in `load_remote_images` and nowhere else, and starts false.
    assert_eq!(session.matches("remote_images_loaded = true").count(), 1);
    assert_eq!(session.matches("remote_images_loaded: false").count(), 1);

    // Not in settings, not in a file, not in the recent list: RFC-036's invariant. A stored list
    // of trusted documents would be a record of what the reader reads.
    let stored: Vec<_> = workspace_code()
        .into_iter()
        .filter(|(f, _)| !f.ends_with("ui/src/session.rs") && !f.ends_with("doc/preview.rs"))
        .filter(|(_, code)| code.contains("remote_images"))
        .map(|(f, _)| f)
        .collect();
    assert!(
        stored.iter().all(|f| f.ends_with("preview_pane.rs")),
        "the choice is read outside the pane or session: {stored:?}"
    );
}
