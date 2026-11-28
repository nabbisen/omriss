//! RFC-088 §3.2–§3.3, §7: the ledger, the judgement of a read-back, and what each verdict does.
//!
//! The page itself is not here: these run in a bare Dioxus `VirtualDom` (a runtime to own the
//! signals, no renderer). What the page does is proved in the GUI (`scripts/gui/`), with a
//! build whose events are lost; what is proved here is every decision Rust makes from what
//! the page said.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::*;

// ── running inside a runtime, and re-raising what fails there ───────────────

type Panic = Box<dyn std::any::Any + Send>;

thread_local! {
    static BODY: RefCell<Option<fn()>> = const { RefCell::new(None) };
    static FAILURE: RefCell<Option<Panic>> = const { RefCell::new(None) };
}

fn in_runtime(body: fn()) {
    fn root() -> Element {
        use_hook(|| {
            let body = BODY.with(|b| b.borrow().expect("body set"));
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
            FAILURE.with(|f| *f.borrow_mut() = outcome.err());
        });
        rsx! {}
    }
    BODY.with(|b| *b.borrow_mut() = Some(body));
    FAILURE.with(|f| *f.borrow_mut() = None);
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    if let Some(panic) = FAILURE.with(|f| f.borrow_mut().take()) {
        std::panic::resume_unwind(panic);
    }
}

fn read_of(count: usize, value: &str) -> PageRead {
    PageRead {
        count,
        value: value.to_string(),
        digest: wire(&digest_of(value)),
    }
}

fn wire(d: &Digest) -> String {
    format!("{}:{:x}", d.len, d.hash)
}

// ── the digest: the same function on both sides ─────────────────────────────

/// Decodes a JSON string literal (what `JSON.stringify` writes): the escapes it uses, and
/// `\uXXXX` with surrogate pairs.
fn json_string(literal: &str) -> String {
    let inner = literal
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .expect("a JSON string literal");
    let mut units: Vec<u16> = Vec::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            let mut buf = [0u16; 2];
            units.extend_from_slice(c.encode_utf16(&mut buf));
            continue;
        }
        match chars.next().expect("an escape") {
            'n' => units.push(b'\n' as u16),
            't' => units.push(b'\t' as u16),
            'r' => units.push(b'\r' as u16),
            '"' => units.push(b'"' as u16),
            '\\' => units.push(b'\\' as u16),
            '/' => units.push(b'/' as u16),
            'u' => {
                let hex: String = chars.by_ref().take(4).collect();
                units.push(u16::from_str_radix(&hex, 16).expect("four hex digits"));
            }
            other => panic!("escape \\{other} is not in the vectors"),
        }
    }
    String::from_utf16(&units).expect("valid UTF-16")
}

/// `vectors.tsv` is also read by `scripts/check-input-digest.sh`, which computes the digest
/// with the page's own function under node. Both must reach the same digests, so the page
/// and Rust agree on ASCII, Japanese, emoji (surrogate pairs) and CRLF-normalised text.
#[test]
fn the_digest_is_the_pages_digest_on_every_vector() {
    let table = include_str!("vectors.tsv");
    let mut names = Vec::new();
    for line in table.lines() {
        let mut cols = line.splitn(3, '\t');
        let (name, literal, expected) = (
            cols.next().unwrap(),
            cols.next().unwrap(),
            cols.next().unwrap(),
        );
        let text = json_string(literal);
        assert_eq!(wire(&digest_of(&text)), expected, "vector {name:?}");
        names.push(name);
    }
    for needed in ["empty", "ascii", "japanese", "emoji", "crlf"] {
        assert!(
            names.iter().any(|n| n.contains(needed)),
            "the vectors lack a {needed} case: {names:?}"
        );
    }
}

#[test]
fn the_digest_tells_apart_what_a_length_alone_would_not() {
    // Same length, one character different; and the same characters in another order.
    assert_ne!(digest_of("abc"), digest_of("abd"));
    assert_ne!(digest_of("abc"), digest_of("acb"));
    assert_eq!(digest_of("abc"), digest_of("abc"));
    // The length is in UTF-16 units, as `value.length` is in the page: an emoji is two.
    assert_eq!(digest_of("😀").len, 2);
    assert_eq!(digest_of("あ").len, 1);
}

#[test]
fn a_digest_survives_the_wire() {
    for text in ["", "typed", "日本語 😀"] {
        let d = digest_of(text);
        assert_eq!(Digest::parse(&wire(&d)), Some(d));
    }
    for bad in ["", "12", "x:1", "1:zz", "-1:2", "1:2:3"] {
        // `1:2:3` splits at the first colon and fails on the hash.
        assert_eq!(Digest::parse(bad), None, "{bad:?}");
    }
}

// ── the ledger: what agrees ─────────────────────────────────────────────────

#[test]
fn a_ledger_agrees_unless_a_reported_input_was_never_received() {
    let d = digest_of("typed");
    let other = digest_of("typed more");
    let l = |reported, received| InputLedger { reported, received };
    assert!(l(None, None).agrees(), "nothing typed yet");
    assert!(
        l(None, Some(d)).agrees(),
        "no report is running: nothing to compare"
    );
    assert!(l(Some(d), Some(d)).agrees(), "the event arrived");
    assert!(!l(Some(d), None).agrees(), "the very first event was lost");
    assert!(!l(Some(d), Some(other)).agrees(), "the last event was lost");
}

#[test]
fn the_ledger_follows_what_arrives_in_order() {
    in_runtime(|| {
        let draft = Signal::new(String::new());
        assert!(agrees());

        // A keystroke whose event arrives: the report first, then the event.
        report("a");
        assert!(
            !agrees(),
            "reported, not yet received: the real event follows"
        );
        received(draft, "a".into());
        assert!(agrees());
        assert_eq!(*draft.read(), "a");

        // The next keystroke's event is lost.
        report("ab");
        assert!(!agrees());
        assert_eq!(*draft.read(), "a", "Rust's draft is behind the box");

        // A later event carries the whole value: the loss is healed, nothing is missing.
        report("abc");
        received(draft, "abc".into());
        assert!(agrees());
        assert_eq!(*draft.read(), "abc");
    });
}

#[test]
fn a_draft_set_by_rust_does_not_disagree_with_the_page() {
    in_runtime(|| {
        let mut draft = Signal::new(String::new());
        report("typed");
        received(draft, "typed".into());
        // A commit resyncs the box to what the section holds: no `input` event follows,
        // and the ledger must not call that a loss.
        draft.set("typed\n".into());
        assert!(agrees());
    });
}

#[test]
fn forgetting_clears_a_disagreement() {
    in_runtime(|| {
        report("typed");
        assert!(!agrees());
        forget();
        assert!(agrees());
    });
}

// ── judging a read-back ─────────────────────────────────────────────────────

#[test]
fn a_value_that_matches_the_report_is_recovered() {
    let reported = Some(digest_of("typed text"));
    assert_eq!(
        decide(reported, Some(read_of(1, "typed text"))),
        Verdict::Recovered("typed text".into())
    );
    // Japanese and emoji go through the same path: the digest is over UTF-16 units.
    let value = "日本語 😀\n";
    assert_eq!(
        decide(Some(digest_of(value)), Some(read_of(1, value))),
        Verdict::Recovered(value.into())
    );
}

#[test]
fn a_read_that_cannot_be_trusted_is_refused() {
    let reported = Some(digest_of("typed text"));
    // Nothing came back.
    assert_eq!(decide(reported, None), Verdict::Refused);
    // The page holds something else than it reported.
    assert_eq!(
        decide(reported, Some(read_of(1, "something else"))),
        Verdict::Refused
    );
    // Nothing was reported to check it against.
    assert_eq!(
        decide(None, Some(read_of(1, "typed text"))),
        Verdict::Refused
    );
    // Damaged on the way: the value is not what the page digested.
    let mut damaged = read_of(1, "typed text");
    damaged.value = "typed tex".into();
    assert_eq!(decide(reported, Some(damaged)), Verdict::Refused);
    // The page's digest is itself unreadable.
    let mut garbled = read_of(1, "typed text");
    garbled.digest = "not a digest".into();
    assert_eq!(decide(reported, Some(garbled)), Verdict::Refused);
    // More than one draft text area: which one is the draft is not known.
    assert_eq!(
        decide(reported, Some(read_of(2, "typed text"))),
        Verdict::Refused
    );
}

#[test]
fn no_text_area_in_the_page_means_nothing_is_waiting_there() {
    assert_eq!(
        decide(Some(digest_of("typed")), Some(read_of(0, ""))),
        Verdict::NothingThere
    );
}

// ── what each verdict does ──────────────────────────────────────────────────

fn resume_counter() -> (Rc<Cell<u32>>, Option<Resume>) {
    let n = Rc::new(Cell::new(0));
    let seen = n.clone();
    (n, Some(Box::new(move || seen.set(seen.get() + 1))))
}

#[test]
fn a_recovered_value_becomes_the_draft_and_the_waiting_action_goes_on() {
    in_runtime(|| {
        let mut draft = Signal::new("old".to_string());
        let mut status = Signal::new(String::new());
        report("typed");
        assert!(!agrees());
        let (n, resume) = resume_counter();

        apply(
            Verdict::Recovered("typed".into()),
            draft,
            status,
            resume,
            false,
        );

        assert_eq!(*draft.read(), "typed", "what was typed is the draft");
        assert!(agrees(), "and the ledger is whole again");
        assert_eq!(*status.read(), "status.input_recovered");
        assert_eq!(n.get(), 1, "Save goes on by itself");
        draft.set(String::new());
        status.set(String::new());
    });
}

#[test]
fn a_refusal_keeps_everything_and_says_nothing_was_saved() {
    in_runtime(|| {
        let draft = Signal::new("old".to_string());
        let status = Signal::new(String::new());
        report("typed");
        let (n, resume) = resume_counter();

        apply(Verdict::Refused, draft, status, resume, false);

        assert_eq!(*draft.read(), "old", "the draft is not touched");
        assert!(!agrees(), "the next commit is refused again");
        assert_eq!(*status.read(), "error.input_not_received");
        assert_eq!(n.get(), 0, "no action goes on, and so nothing says Saved");
    });
}

#[test]
fn nothing_there_clears_the_ledger_and_lets_the_action_go_on() {
    in_runtime(|| {
        let draft = Signal::new("old".to_string());
        let status = Signal::new(String::new());
        report("typed");
        let (n, resume) = resume_counter();

        apply(Verdict::NothingThere, draft, status, resume, false);

        assert!(agrees());
        assert_eq!(n.get(), 1);
        assert_eq!(*draft.read(), "old");
    });
}

// ── the gate ────────────────────────────────────────────────────────────────

#[test]
fn the_gate_lets_an_agreeing_draft_through_and_stops_a_disagreeing_one() {
    in_runtime(|| {
        let draft = Signal::new(String::new());
        let status = Signal::new(String::new());
        assert!(gate(draft, status, None));
        report("typed");
        assert!(!gate(draft, status, None), "a lost input stops the commit");
        assert!(!agrees());
    });
}

// ── the words ───────────────────────────────────────────────────────────────

#[test]
fn the_words_exist_in_both_locales_and_say_what_to_do() {
    use omriss_ui::i18n::{Locale, t};
    for lang in [Locale::En, Locale::Ja] {
        for key in ["error.input_not_received", "status.input_recovered"] {
            assert_ne!(t(lang, key), key, "{key} missing in {lang:?}");
        }
    }
    // The refusal says that nothing was saved and what to do: copy the text.
    let en = t(Locale::En, "error.input_not_received");
    assert!(en.contains("nothing was saved"), "{en}");
    assert!(en.contains("Ctrl+C"), "{en}");
    let ja = t(Locale::Ja, "error.input_not_received");
    assert!(
        ja.contains("保存されていません") && ja.contains("Ctrl+C"),
        "{ja}"
    );
    // Not blaming the user.
    assert!(!en.to_lowercase().contains("you did"), "{en}");
    // A refusal is an error; a recovery is not one.
    assert!("error.input_not_received".starts_with("error."));
    assert!(!"status.input_recovered".starts_with("error."));
}

#[test]
fn a_quiet_recovery_puts_the_text_in_the_draft_and_says_nothing() {
    in_runtime(|| {
        let draft = Signal::new("old".to_string());
        let status = Signal::new(String::new());
        report("typed");
        assert!(!agrees());

        apply(
            Verdict::Recovered("typed".into()),
            draft,
            status,
            None,
            true,
        );

        assert_eq!(*draft.read(), "typed");
        assert!(agrees());
        assert_eq!(
            *status.read(),
            "",
            "nobody was waiting: nothing to announce"
        );
    });
}

#[test]
fn a_quiet_read_back_is_dropped_when_a_newer_input_was_reported() {
    in_runtime(|| {
        report("typed");
        let seen = LEDGER.peek().reported;
        let stale = is_stale;
        assert!(!stale(Some(seen)), "nothing newer yet");
        report("typed more");
        assert!(stale(Some(seen)), "a newer report has its own check coming");
        assert!(
            !stale(None),
            "a read-back someone waits for is never dropped"
        );
    });
}
