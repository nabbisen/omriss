//! RFC-088 §3.2: no commit trusts the event stream alone.
//!
//! A text area's value reaches Rust as `input` events, one per keystroke, each carrying
//! the whole value. If one never arrives (Task 030: the event encoder threw above ~624 KB;
//! on another platform the cause may differ), Rust's draft is older than the box, a commit
//! writes the old text, the status says "Saved", and the box is reset over what was typed.
//! The draft cannot tell: it only knows what arrived.
//!
//! **The page reports every input, in order with the event itself.** A capture-phase
//! listener (installed once, [`use_input_ledger`]) takes the digest of the text area's value
//! on each `input` and sends it to the hidden element [`InputReportSink`] as a tiny `input`
//! event, *before* the real event reaches the interpreter's handler. Both are synchronous
//! requests from the same task, so Rust sees the report first, always, and the report is
//! small enough to arrive when the real event is not. Each draft text area then records the
//! digest of the value it *received* ([`received`]). The two agree unless an event was lost.
//!
//! **Why not ask the page at each commit (the eval channel)?** Every commit point is
//! synchronous (about thirty of them, and most return a `bool` that blocks a navigation),
//! and a `document::eval` answer arrives later, through another queue, with no ordering
//! against the keystroke before it: a Ctrl+S sent right after the key can run first and
//! commit the old draft. The eval channel is used where an answer is waited for anyway:
//! to read the value back when the two disagree ([`recover`]).
//!
//! **Early and late.** The page also says, 300 ms after the last input (when the interpreter's
//! own handler has long finished), what the box holds. If that was never received, the text is
//! read back at once and quietly: the draft is whole before anything is done with it, and the
//! user never notices. (No render writes a text area's text, RFC-090: only `field::show_text`
//! does, and what leads to it passes the check below first.) The commit-time check is the net
//! under the early read-back, for a commit that comes sooner or a read-back that failed.
//!
//! * **They agree:** commit as before.
//! * **They differ:** the commit is refused (the draft is [pending](crate::draft_sync::is_pending)
//!   meanwhile, so the dirty marker and the unsaved-changes dialogs see it), and the value
//!   is read back through a constant script. If it matches the report it becomes the draft.
//!   Save then resumes by itself; any other action asks to be repeated. If it cannot be
//!   read, or does not match, the user is told, beside the work, that nothing was saved.
//!   **omriss never says "Saved" while an edit exists only in the page.**

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;

use crate::field::answer_of;

// Both scripts are constants, with the digest function in front of them: data reaches a
// script as data, never as source (RFC-060 §12; `eval_path_tests`).

/// The installed script: on every `input` in a draft text area (`data-draft-area`), report
/// the digest to the sink, in the capture phase, before the interpreter's own handler.
const LEDGER_SCRIPT: &str = concat!(
    include_str!("input_ledger/digest.js"),
    r#"
(() => {
  if (window.__omrissInputLedger) return;
  window.__omrissInputLedger = true;
  document.addEventListener('input', (e) => {
    const area = e.target;
    if (!area || !area.hasAttribute || !area.hasAttribute('data-draft-area')) return;
    const sink = document.getElementById('omriss-input-report');
    if (!sink) return;
    // Which field, and its generation (RFC-090 §8.1.3): `field.generation|digest`.
    const digest = (area.getAttribute('data-draft-field') || '0') + '.' +
      (area.__omrissGeneration || 0) + '|' + omrissDigest(area.value);
    sink.value = digest;
    sink.dispatchEvent(new Event('input', { bubbles: true }));
    // Once the input has been handled (the page is single-threaded: the interpreter's own
    // handler has finished by now, sent or failed), say what the box holds. If the event
    // was lost, Rust reads the text back at once, before anything can reset the box.
    clearTimeout(area.__omrissSettle);
    area.__omrissSettle = setTimeout(() => {
      // The same digest: a later input would have cancelled this timer, so the box holds what
      // it held then (and hashing a large value twice per keystroke is a cost for nothing).
      sink.value = '!' + digest;
      sink.dispatchEvent(new Event('input', { bubbles: true }));
    }, 300);
  }, true);
})();
"#
);

/// Reads the draft text area back. It answers how many there are and, when exactly one, its
/// value and the digest of that value, taken here. A script that fails answers with
/// something that is not a count, so the wait ends at once. Like every script that answers,
/// it stays until omriss has the answer (`field/answer.js`).
pub(crate) const READ_SCRIPT: &str = concat!(
    include_str!("input_ledger/digest.js"),
    include_str!("field/answer.js"),
    r#"
try {
  const areas = document.querySelectorAll('[data-draft-area]');
  if (areas.length === 1) {
    const value = areas[0].value;
    return answer(1, value, omrissDigest(value));
  }
  return answer(areas.length, '', '');
} catch (error) {
  return answer('the read failed');
}
"#
);

/// How long a read-back may take: after this, the user is told it failed, whatever the page
/// is doing. (A script that ends, fails or answers wrongly ends the wait at once; this is for
/// one that hangs, or whose message never arrives. The script must stay alive to be a timer:
/// an eval whose script has finished ends its `recv` too.) Thirty seconds, because the value of a very large text area crosses the eval
/// channel as one message (measured in RFC-088 PR 2's report).
pub(crate) const DEADLINE_SCRIPT: &str = concat!(
    include_str!("field/answer.js"),
    r#"
await new Promise((resolve) => setTimeout(resolve, 30000));
return answer(1);
"#
);

/// A text's length in UTF-16 code units and a 53-bit hash of them (cyrb53). The same
/// function as `digest.js`, on `encode_utf16`; `vectors.json` pins the two together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Digest {
    len: u64,
    hash: u64,
}

impl Digest {
    /// As a page spells it, for a script that compares with its own.
    pub(crate) fn wire(self) -> String {
        format!("{}:{:x}", self.len, self.hash)
    }

    /// The text a page sends: `length:hash-in-hex`.
    fn parse(wire: &str) -> Option<Self> {
        let (len, hash) = wire.split_once(':')?;
        Some(Self {
            len: len.parse().ok()?,
            hash: u64::from_str_radix(hash, 16).ok()?,
        })
    }
}

/// The digest of `text`, as the page computes it of the text area's value.
pub fn digest_of(text: &str) -> Digest {
    let (mut h1, mut h2) = (0xdead_beef_u32, 0x41c6_ce57_u32);
    let mut len = 0u64;
    for unit in text.encode_utf16() {
        len += 1;
        let c = u32::from(unit);
        h1 = (h1 ^ c).wrapping_mul(2_654_435_761);
        h2 = (h2 ^ c).wrapping_mul(1_597_334_677);
    }
    h1 = (h1 ^ (h1 >> 16)).wrapping_mul(2_246_822_507);
    h1 ^= (h2 ^ (h2 >> 13)).wrapping_mul(3_266_489_909);
    h2 = (h2 ^ (h2 >> 16)).wrapping_mul(2_246_822_507);
    h2 ^= (h1 ^ (h1 >> 13)).wrapping_mul(3_266_489_909);
    Digest {
        len,
        hash: (u64::from(h2 & 0x1f_ffff) << 32) | u64::from(h1),
    }
}

/// What the page said, and what Rust received, of the last input in a draft text area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputLedger {
    /// The digest the page sent before the last `input` event it fired.
    reported: Option<Digest>,
    /// The digest of the value the last `input` event that arrived carried.
    received: Option<Digest>,
}

impl InputLedger {
    /// True unless the page reported an input that Rust never received. Nothing reported
    /// (no input yet, or the report is not running) agrees: the guard cannot see what it
    /// was never told, and the GUI regression is what shows it is running.
    fn agrees(&self) -> bool {
        match self.reported {
            None => true,
            Some(reported) => self.received == Some(reported),
        }
    }
}

static LEDGER: GlobalSignal<InputLedger> = Signal::global(InputLedger::default);

/// True when what the page last reported is what Rust last received. A commit, or a reset
/// of a text area from the draft, goes ahead only when this holds.
pub fn agrees() -> bool {
    LEDGER.read().agrees()
}

/// Forgets the ledger: the document has been replaced, and with it the text areas. Called
/// where that happens, after the user has discarded or saved what was pending.
pub fn forget() {
    *LEDGER.write() = InputLedger::default();
}

/// What a draft text area's `oninput` does: record the digest of what arrived, and set the
/// draft. The one way a draft is fed from a text area (`text_area_sites_tests`).
pub fn received(mut draft: Signal<String>, value: String) {
    // Typing from before the field's generation is late typing for what the field showed
    // then; the write it crossed takes it there (RFC-090 §8.1).
    if !crate::field::input_arrived() {
        return;
    }
    LEDGER.write().received = Some(digest_of(&value));
    draft.set(value);
}

/// A report's field and generation, if it names them, and its digest.
fn source_of(report: &str) -> (Option<(u32, u32)>, &str) {
    let Some((source, digest)) = report.split_once('|') else {
        return (None, report);
    };
    let source = source
        .split_once('.')
        .and_then(|(field, generation)| Some((field.parse().ok()?, generation.parse().ok()?)));
    (source, digest)
}

/// The hidden element the page's reports are sent to. One, in the application's root.
/// `digest` is a report, made before the input's own event; `!digest` says the input has
/// been handled and the box holds that. A settled report that Rust has not matched is a
/// lost event: the text is read back now, quietly, so that the draft holds what the box
/// holds before anything is done with it.
#[component]
pub fn InputReportSink(draft: Signal<String>, status: Signal<String>) -> Element {
    rsx! {
        input {
            id: "omriss-input-report",
            r#type: "hidden",
            oninput: move |event| {
                let sent = event.value();
                match sent.strip_prefix('!') {
                    Some(settled) => {
                        let (_, settled) = source_of(settled);
                        let settled = Digest::parse(settled);
                        let ledger = *LEDGER.peek();
                        if settled.is_some() && ledger.reported == settled && !ledger.agrees() {
                            start(draft, status, None, Some(ledger.reported));
                        }
                    }
                    None => {
                        let (source, digest) = source_of(&sent);
                        // The ledger is about the current draft: a report of late typing
                        // is not one of its inputs.
                        if crate::field::report_arrived(source) {
                            LEDGER.write().reported = Digest::parse(digest);
                        }
                    }
                }
            },
        }
    }
}

/// Installs the page's side, once.
pub fn use_input_ledger() {
    use_hook(|| {
        spawn(async move {
            let _ = document::eval(LEDGER_SCRIPT);
        });
    });
}

/// What waits for the draft to be whole again: the action that was stopped, run once it is.
pub type Resume = Box<dyn FnOnce()>;

/// What the page answered to [`READ_SCRIPT`].
pub struct PageRead {
    count: usize,
    value: String,
    digest: String,
}

/// How a read-back ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The text area's value, which matches what the page reported: the new draft.
    Recovered(String),
    /// No draft text area is in the page, so nothing is waiting there.
    NothingThere,
    /// The value could not be read, was damaged on the way, or is not what was reported.
    Refused,
}

/// Judges a read-back against the last report. Pure, so it is tested without a page.
pub fn decide(reported: Option<Digest>, read: Option<PageRead>) -> Verdict {
    let Some(read) = read else {
        return Verdict::Refused;
    };
    match read.count {
        0 => return Verdict::NothingThere,
        1 => {}
        _ => return Verdict::Refused,
    }
    let got = digest_of(&read.value);
    // The page's own digest of what it sent: a value damaged on the way is not used.
    if Digest::parse(&read.digest) != Some(got) {
        return Verdict::Refused;
    }
    match reported {
        Some(r) if r == got => Verdict::Recovered(read.value),
        _ => Verdict::Refused,
    }
}

/// Puts a verdict into effect; returns whether the draft is now what the page holds (or the
/// page holds nothing), so a waiting action may go on.
fn apply(
    verdict: Verdict,
    mut draft: Signal<String>,
    mut status: Signal<String>,
    resume: Option<Resume>,
    quiet: bool,
) {
    match verdict {
        Verdict::Recovered(value) => {
            let mut ledger = LEDGER.write();
            ledger.received = ledger.reported;
            drop(ledger);
            draft.set(value);
            // A recovery nobody was waiting for (the page said at once that an event was
            // lost) is not announced: the text is where it should be.
            if !quiet {
                status.set("status.input_recovered".into());
            }
            if let Some(resume) = resume {
                resume();
            }
        }
        Verdict::NothingThere => {
            forget();
            if let Some(resume) = resume {
                resume();
            }
        }
        Verdict::Refused => status.set("error.input_not_received".into()),
    }
}

/// Reads the draft text area back through the eval channel and acts on it. `resume` runs
/// when the draft is whole again (Save passes itself); `None` leaves the user to repeat
/// what they did. The commit that called this has already been refused.
pub fn recover(draft: Signal<String>, status: Signal<String>, resume: Option<Resume>) {
    start(draft, status, resume, None);
}

/// True for a quiet read-back whose report is no longer the latest.
fn is_stale(since: Option<Option<Digest>>) -> bool {
    since.is_some_and(|s| s != LEDGER.peek().reported)
}

/// [`recover`], and what the quiet form is for. `since` is `Some(the report that showed the
/// loss)` for a read-back nobody asked for: it ends without a word if a newer input has
/// been reported meanwhile, which has its own check coming.
fn start(
    draft: Signal<String>,
    status: Signal<String>,
    resume: Option<Resume>,
    since: Option<Option<Digest>>,
) {
    let quiet = since.is_some();
    let stale = move || is_stale(since);
    // Whichever of the read and the deadline comes first decides; the other finds it done.
    let done = Rc::new(Cell::new(false));
    let resume = Rc::new(RefCell::new(resume));
    let (read_done, read_resume) = (done.clone(), resume.clone());
    spawn(async move {
        let read = read_page().await;
        if read_done.replace(true) || stale() {
            return;
        }
        let reported = LEDGER.peek().reported;
        apply(
            decide(reported, read),
            draft,
            status,
            read_resume.take(),
            quiet,
        );
    });
    spawn(async move {
        let timer = document::eval(DEADLINE_SCRIPT);
        let _ = answer_of::<(u8,)>(timer).await;
        if done.replace(true) || stale() {
            return;
        }
        apply(Verdict::Refused, draft, status, resume.take(), quiet);
    });
}

async fn read_page() -> Option<PageRead> {
    let eval = document::eval(READ_SCRIPT);
    let (count, value, digest) = answer_of::<(usize, String, String)>(eval).await.ok()?;
    Some(PageRead {
        count,
        value,
        digest,
    })
}

/// The guard in front of a commit: `true` when it may go ahead. When not, starts the
/// read-back and returns `false`; the caller stops, as for any refused commit. `resume`
/// is what to run once the draft is whole.
pub fn gate(draft: Signal<String>, status: Signal<String>, resume: Option<Resume>) -> bool {
    if agrees() {
        return true;
    }
    recover(draft, status, resume);
    false
}

/// Test support: the page reports `text` as the value of a draft text area (and the real
/// `input` event may or may not follow, through [`received`]).
#[cfg(test)]
pub(crate) fn report(text: &str) {
    LEDGER.write().reported = Some(digest_of(text));
}

#[cfg(test)]
mod tests;
