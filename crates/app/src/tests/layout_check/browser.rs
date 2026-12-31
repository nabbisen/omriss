//! A page measured in headless Chromium: written to a file, loaded, its measurements read back with
//! `--dump-dom`. No driver, no network.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use omriss_ui::i18n::Locale;
use serde_json::Value;

const MEASURE: &str = include_str!("measure.js");
const MATRIX: &str = include_str!("matrix.js");
pub(super) const TOOLBAR_WIDTHS: &str = include_str!("toolbar_widths.js");
pub(super) const TOOLBAR_ROWS: &str = include_str!("toolbar_rows.js");
pub(super) const MAP_PANEL: &str = include_str!("map_panel.js");
pub(super) const MESSAGE_REGION: &str = include_str!("message_region.js");
/// The page's own script that says where the region of messages ends (the panel starts there), the same one the application runs.
pub(super) const MESSAGE_ROOM: &str = include_str!("../../../../components/src/message_room.js");
/// Whether a message that waits, and the panel's Close, are covered by anything (RFC-080 section 15.10).
pub(super) const MESSAGE_COVERED: &str = include_str!("message_covered.js");
pub(super) const PAGE_SCROLL: &str = include_str!("page_scroll.js");
/// Where the layout check leaves what it read, and how it ends. The result is a `<script type="application/json">`, never an element
/// with a box: the page it measured is then exactly the page (RFC-080 section 15.6, PR 1f). The dump keeps a script's text as it is.
const RESULT: &str = "<script type=\"application/json\" id=\"omriss-layout\">";
const MATRIX_RESULT: &str = "<script type=\"application/json\" id=\"omriss-matrix\">";
const RESULT_END: &str = "</script>";

/// The JS that leaves `expression` (a string) in the page under `id`, as a script that holds data. A `<` becomes `\u003c`, which JSON
/// reads as it was and which cannot end the script.
fn leave(id: &str, expression: &str) -> String {
    format!(
        "{{ const r = document.createElement('script'); r.type = 'application/json'; r.id = '{id}'; \
         r.textContent = ({expression}).replace(/</g, '\\\\u003c'); document.body.appendChild(r); }}"
    )
}

/// What lies between `open` and the end of the script in `dom`.
fn left<'a>(dom: &'a str, open: &str, what: &str) -> &'a str {
    let at = dom.find(open).unwrap_or_else(|| panic!("{what}")) + open.len();
    &dom[at..at + dom[at..].find(RESULT_END).expect("their end")]
}

/// What `measure.js` found.
pub(super) struct Report {
    pub(super) width: u64,
    pub(super) height: u64,
    pub(super) boxes: Vec<String>,
    pub(super) findings: Vec<String>,
    /// What overflows and is allowed to, with the reason in `measure.js`.
    pub(super) excused: Vec<String>,
    pub(super) small: Vec<String>,
    /// The least a target may be on this page, in px: 32 at 100 %, growing with the text size (RFC-080 §5.4.7).
    pub(super) least: f64,
}

/// The desktop's page around the rendered markup, with `css` as its style sheet. The `<style>` the
/// app renders is taken out, so that a run can give the page another one.
pub(super) fn page(markup: &str, locale: Locale, css: &str) -> String {
    page_with(markup, locale, css, &[])
}

/// The same page with attributes on its root, as the application names the palette, the font and the line
/// spacing in use (`data-colors`, `data-writing-font`, `data-line-spacing`).
pub(super) fn page_with(
    markup: &str,
    locale: Locale,
    css: &str,
    attributes: &[(&str, &str)],
) -> String {
    let from = markup.find("<style>").expect("the app's style sheet");
    let to = markup.find("</style>").expect("its end") + "</style>".len();
    let body = fields_with_their_text(&format!("{}{}", &markup[..from], &markup[to..]));
    format!(
        "<!DOCTYPE html><html lang=\"{}\" dir=\"{}\"{}><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\
         <style>{css}</style></head><body><div id=\"main\">{body}</div><script>\
         window.scrollTo(0, 0); const found = {MEASURE}; {leave}</script></body></html>",
        locale.tag(),
        locale.direction(),
        attributes
            .iter()
            .map(|(name, value)| format!(" {name}=\"{value}\""))
            .collect::<String>(),
        leave = leave("omriss-layout", "found"),
    )
}

/// The renderer writes a page-owned field's text as an `initial_value` attribute, which an engine
/// ignores: it becomes a text area's content, or an input's value.
fn fields_with_their_text(html: &str) -> String {
    const MARK: &str = " initial_value=\"";
    let mut out = String::new();
    let mut rest = html;
    while let Some(at) = rest.find(MARK) {
        out.push_str(&rest[..at]);
        let value = &rest[at + MARK.len()..];
        let end = value.find('"').expect("the end of the value");
        let (value, after) = (&value[..end], &value[end + 1..]);
        match after.find("></textarea>") {
            Some(close) if !after[..close].contains('<') => {
                out.push_str(&after[..close]);
                // The parser drops one line end right after the tag.
                out.push_str(">\n");
                out.push_str(value);
                out.push_str("</textarea>");
                rest = &after[close + "></textarea>".len()..];
            }
            _ => {
                out.push_str(&format!(" value=\"{value}\""));
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A folder of this run's own, removed when it is dropped.
pub(super) struct Work(PathBuf);

impl Work {
    pub(super) fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "omriss-layout-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("a work folder");
        Self(dir)
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn chromium() -> &'static str {
    static FOUND: OnceLock<String> = OnceLock::new();
    FOUND.get_or_init(|| {
        let named = std::env::var("OMRISS_CHROMIUM").ok();
        named
            .iter()
            .map(String::as_str)
            .chain([
                "chromium",
                "chromium-browser",
                "google-chrome",
                "google-chrome-stable",
            ])
            .find(|name| {
                Command::new(name)
                    .arg("--version")
                    .output()
                    .is_ok_and(|out| out.status.success())
            })
            .expect("Chromium or Chrome (or set OMRISS_CHROMIUM)")
            .to_string()
    })
}

/// What the computer asks for: `prefers-color-scheme`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Os {
    Dark,
    Light,
}

/// Loads `html` in a window of `size` and returns what the page holds afterwards.
fn dump(work: &Path, html: &str, size: (u32, u32)) -> String {
    dump_as(work, html, size, None, false)
}

/// [`dump`], with the computer asking for `os`'s colors when it is given.
/// `timers`: the page's timers are let run (a script that waits) before the page is dumped.
fn dump_as(work: &Path, html: &str, size: (u32, u32), os: Option<Os>, timers: bool) -> String {
    let file = work.join("page.html");
    let out = work.join("page.dom");
    let said = work.join("page.log");
    fs::write(&file, html).expect("the page");
    let mut child = Command::new(chromium())
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-first-run",
            "--disable-background-networking",
            "--disable-component-update",
            "--disable-sync",
            "--hide-scrollbars",
        ])
        .arg(format!(
            "--user-data-dir={}",
            work.join("profile").display()
        ))
        .arg(format!("--window-size={},{}", size.0, size.1))
        .args(os.map(|os| {
            // `preferredColorScheme`: 0 is dark, 1 is light.
            format!(
                "--blink-settings=preferredColorScheme={}",
                (os == Os::Light) as u8
            )
        }))
        .args(timers.then_some("--virtual-time-budget=2000"))
        .arg("--dump-dom")
        .arg(format!("file://{}", file.display()))
        .stdout(Stdio::from(fs::File::create(&out).expect("the dump")))
        .stderr(Stdio::from(fs::File::create(&said).expect("the log")))
        .spawn()
        .expect("Chromium starts");
    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().expect("Chromium's state") {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("Chromium did not finish in 60 s{}", last_words(&said));
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let dom = fs::read_to_string(&out).expect("what Chromium wrote");
    assert!(
        dom.contains(RESULT),
        "{} measured nothing ({status}){}",
        chromium(),
        last_words(&said)
    );
    dom
}

/// The end of what Chromium said, for a run that failed.
fn last_words(said: &Path) -> String {
    let all = fs::read(said).unwrap_or_default();
    let all = String::from_utf8_lossy(&all);
    let lines: Vec<&str> = all.lines().collect();
    // A crash's reason is above its stack trace.
    let reason = lines.iter().find(|l| l.contains("FATAL")).copied();
    let end = &lines[lines.len().saturating_sub(15)..];
    format!(":\n{}\n{}", reason.unwrap_or_default(), end.join("\n"))
}

fn report(dom: &str) -> Report {
    let json = left(dom, RESULT, "the page's measurements");
    let value: Value = serde_json::from_str(json).expect("JSON");
    let list = |key: &str| {
        value[key]
            .as_array()
            .expect(key)
            .iter()
            .map(|v| v.as_str().expect("a line").to_string())
            .collect()
    };
    Report {
        width: value["width"].as_u64().expect("width"),
        height: value["height"].as_u64().expect("height"),
        boxes: list("boxes"),
        findings: list("findings"),
        excused: list("excused"),
        small: list("small"),
        least: value["least"].as_f64().expect("least"),
    }
}

/// How much taller than the viewport a window has to be asked for. Asked once of this Chromium.
fn height_lost(work: &Path) -> u32 {
    static LOST: OnceLock<u32> = OnceLock::new();
    *LOST.get_or_init(|| {
        let blank = page("<style></style>", Locale::En, "");
        let seen = report(&dump(work, &blank, (800, 1000))).height;
        1000 - u32::try_from(seen).expect("a height")
    })
}

/// `html` measured in a viewport of exactly `size`.
pub(super) fn measure(work: &Path, html: &str, size: (u32, u32)) -> Report {
    let asked = (size.0, size.1 + height_lost(work));
    let found = report(&dump(work, html, asked));
    assert_eq!(
        (found.width, found.height),
        (u64::from(size.0), u64::from(size.1)),
        "the viewport asked for"
    );
    found
}

/// [`measure`], and what `matrix.js` reads from the same page (RFC-080 §15, the investigation of the layout at large sizes).
pub(super) fn measure_matrix(
    work: &Path,
    markup: &str,
    locale: Locale,
    css: &str,
    size: (u32, u32),
) -> (Report, Value) {
    measure_reading(work, markup, locale, css, size, MATRIX)
}

/// [`measure`], and the value of the expression `script`, read from the same page after the measuring. Every reading starts from a
/// page scrolled to its start (RFC-080 §15.4): a page that scrolled itself while it loaded (a field with the focus, a long line) is
/// not what is read.
pub(super) fn measure_reading(
    work: &Path,
    markup: &str,
    locale: Locale,
    css: &str,
    size: (u32, u32),
    script: &str,
) -> (Report, Value) {
    measure_reading_after(work, markup, locale, css, size, "", script)
}

/// The same, with `before` run in the page first, as something the page does by itself (a test of the start, not a reading).
pub(super) fn measure_reading_after(
    work: &Path,
    markup: &str,
    locale: Locale,
    css: &str,
    size: (u32, u32),
    before: &str,
    script: &str,
) -> (Report, Value) {
    let html = page(markup, locale, css).replace(
        "</body>",
        &format!(
            "<script>{before}</script><script>window.scrollTo(0, 0); const matrix = {script}; {leave}</script></body>",
            leave = leave("omriss-matrix", "JSON.stringify(matrix)"),
        ),
    );
    let asked = (size.0, size.1 + height_lost(work));
    let dom = dump(work, &html, asked);
    let found = report(&dom);
    assert_eq!(
        (found.width, found.height),
        (u64::from(size.0), u64::from(size.1)),
        "the viewport asked for"
    );
    let json = left(&dom, MATRIX_RESULT, "the matrix's measurements");
    (found, serde_json::from_str(json).expect("JSON"))
}

/// A picture of the page in a viewport of `size`, written to `to` (the measuring script is left out, so that its result is not
/// drawn on the page).
pub(super) fn screenshot(
    work: &Path,
    markup: &str,
    locale: Locale,
    css: &str,
    size: (u32, u32),
    to: &Path,
) {
    screenshot_after(work, markup, locale, css, size, "", to);
}

/// The same, with `before` run in the page first (the page's own script that a picture of the application shows the work of).
pub(super) fn screenshot_after(
    work: &Path,
    markup: &str,
    locale: Locale,
    css: &str,
    size: (u32, u32),
    before: &str,
    to: &Path,
) {
    let html = page(markup, locale, css);
    let from = html
        .find("<script>window.scrollTo(0, 0); const found")
        .expect("the measuring script");
    let end = from + html[from..].find("</script>").expect("its end") + "</script>".len();
    let html = format!("{}<script>{before}</script>{}", &html[..from], &html[end..]);
    let file = work.join("shot.html");
    fs::write(&file, html).expect("the page");
    // A picture is of the window as asked: its viewport is the whole of it (a page dumped is measured in a window
    // taller by `height_lost`, which a picture does not lose).
    let mut child = Command::new(chromium())
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-first-run",
            "--disable-background-networking",
            "--hide-scrollbars",
        ])
        .arg(format!(
            "--user-data-dir={}",
            work.join("shot-profile").display()
        ))
        .arg(format!("--window-size={},{}", size.0, size.1))
        .arg(format!("--screenshot={}", to.display()))
        .arg(format!("file://{}", file.display()))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("Chromium starts");
    let deadline = Instant::now() + Duration::from_secs(60);
    while child.try_wait().expect("Chromium's state").is_none() {
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("Chromium did not finish a screenshot in 60 s");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The background and the text color each swatch is drawn in, as `rgb(...)` text, in a page whose root names
/// `root` (when it does) under a computer that asks for `os`. A swatch is the Settings dialog's own element.
pub(super) fn swatch_colors(
    work: &Path,
    css: &str,
    root: Option<&str>,
    os: Os,
    swatches: &[&str],
) -> Vec<(String, String)> {
    let spans: String = swatches
        .iter()
        .map(|s| format!("<span class=\"settings-swatch\" data-colors=\"{s}\">x</span>"))
        .collect();
    let root = root.map_or(String::new(), |r| format!(" data-colors=\"{r}\""));
    let html = format!(
        "<!DOCTYPE html><html{root}><head><meta charset=\"utf-8\"><style>{css}</style></head>\
         <body><div id=\"main\">{spans}</div><script>\
         const found = Array.from(document.querySelectorAll('.settings-swatch')).map(function (e) {{\
           const s = getComputedStyle(e); return [s.backgroundColor, s.color]; }});\
         {leave}</script></body></html>",
        leave = leave("omriss-layout", "JSON.stringify(found)"),
    );
    let dom = dump_as(work, &html, (800, 600), Some(os), false);
    let json = left(&dom, RESULT, "the swatches' colors");
    let value: Vec<[String; 2]> = serde_json::from_str(json).expect("JSON");
    value.into_iter().map(|[a, b]| (a, b)).collect()
}

/// The root's font size in px as the page is first drawn: `head` (what `page_head` puts in the head) comes before
/// the style sheet, as in the application, and **no script runs** to correct it.
pub(super) fn first_paint_root_size(work: &Path, head: &str, css: &str) -> f64 {
    let html = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\">{head}<style>{css}</style></head>\
         <body><div id=\"main\"></div><script>\
         {leave}</script></body></html>",
        leave = leave(
            "omriss-layout",
            "getComputedStyle(document.documentElement).fontSize"
        ),
    );
    let dom = dump(work, &html, (800, 600));
    left(&dom, RESULT, "the root's size")
        .trim_end_matches("px")
        .parse()
        .expect("a size in px")
}

/// Runs `script` (a page script that starts with `await dioxus.recv()`) on a page that holds `body` under the sheet
/// `css`, with `message` as what it receives, then returns what `read` (JS giving a JSON value) says. `before` runs
/// first, on the page as drawn. The page's root names `root`'s attributes.
/// What a page script is run with: code to run before it, the script, what `dioxus.recv()` gives it, and the
/// expression read after.
pub(super) struct Run<'a> {
    pub(super) before: &'a str,
    pub(super) script: &'a str,
    pub(super) message: &'a str,
    pub(super) read: &'a str,
}

pub(super) fn run_script(work: &Path, css: &str, root: &str, body: &str, run: &Run) -> String {
    let Run {
        before,
        script,
        message,
        read,
    } = run;
    let html = format!(
        "<!DOCTYPE html><html{root}><head><meta charset=\"utf-8\"><style>{css}</style></head>\
         <body><div id=\"main\">{body}</div><script>\
         (async () => {{ {before}; \
           const dioxus = {{ recv: async () => {message} }}; \
           {script}; \
           {leave} }})();\
         </script></body></html>",
        leave = leave("omriss-layout", &format!("JSON.stringify({read})")),
    );
    let dom = dump_as(work, &html, (900, 700), None, true);
    left(&dom, RESULT, "what the script left").to_string()
}

/// Without Chromium: a field measured empty would let its text overflow unseen.
#[test]
fn a_page_owned_fields_text_is_in_the_page() {
    let html = page(
        "<style></style><textarea class=\"a\" initial_value=\"two words\"></textarea>\
         <input class=\"b\" initial_value=\"one\">",
        Locale::En,
        "",
    );
    assert!(
        html.contains("<textarea class=\"a\">\ntwo words</textarea>"),
        "{html}"
    );
    assert!(html.contains("<input class=\"b\" value=\"one\">"), "{html}");
}
