//! Messages that wait stand beside the work (RFC-080 §15.1 item 4, §15.9).
//!
//! **One region** at the top of the Writing Area's column, under the breadcrumb, holds every message that waits, **newest first**:
//! the status line's errors and the save the disk did not confirm, the structure notice (RFC-071), and the settings notices
//! (RFC-083 §10.6). Each keeps its Dismiss, its action (Save As on a failed save), its role and its announcement as it had them in
//! the status bar and under the toolbar; only the place changes. The status bar keeps the routine line.
//!
//! The state is held above the panes (they come and go: the overview, a section, the plain text), by [`MessageProvider`]; each pane
//! puts a [`MessageRegion`] where its column begins. The region scrolls within itself when it is taller than a third of the column
//! (`style.css`), so it can never take the page.

use dioxus::prelude::*;
use omriss_ui::EditorSession;
use omriss_ui::i18n::{Locale, Piece, pieces_text, t};

use crate::notice_banner::{NoticeLine, NoticeRow};
use crate::sentence::SentenceText;
use crate::status_bar::{settles_a_waiting_message, waits_for_the_reader};

/// The page's part of "a message that waits is never covered by the Map panel" (RFC-080 §15.10): it tells the style sheet where the region
/// ends, and the panel starts there. Constant, as every script is; installed once with the messages.
pub(crate) const MESSAGE_ROOM_SCRIPT: &str = include_str!("message_room.js");

/// The page waits for it (10 s): how long a message's words stay in the announcer once they are said (its words are in the region as well, and a screen reader that reads
/// the page by itself would read them twice while both stand).
const SAID_FOR_SCRIPT: &str = "await new Promise((r) => setTimeout(r, 10000)); return 1;";

/// A message's words, once, as they are given to the announcer: **the form an engine announces** (RFC-080 §15.10). A region that is always
/// in the page, empty, takes a new element when a message arrives, so each arrival is one addition to a live region that was there; the
/// rows of the region are not live (they come and go with the view, and a live row inserted with its words is announced by one engine
/// and not by another, and again each time the view changes).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Said {
    /// Which arrival: the element is keyed by it, so the same words arriving again are a new element.
    pub n: u64,
    /// The message that said it, so that the words go when the message does.
    pub id: String,
    pub pieces: Vec<Piece>,
    /// A failed or unconfirmed save and a settings notice interrupt (an alert); the structure notice waits its turn (a status).
    pub assertive: bool,
}

/// A message as it arrives, for the shell to say from outside the page (RFC-080 §15.11): on Linux the web view sends no live-region text to
/// assistive technology (§15.10), so the window's own accessible object says it. Said **once, when the message arrives**, never again when
/// the view changes: the one place that counts arrivals is the effect below, and this is called from it and from nowhere else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spoken {
    /// The message's words, as plain text.
    pub words: String,
    /// A failed or unconfirmed save and a settings notice interrupt; the structure notice waits its turn.
    pub assertive: bool,
}

/// What the shell is told now, and what waits for the window to be heard in (RFC-080 §15.12). A message that arrives while the window is **not
/// active** cannot be heard (Orca presents an announcement only from the active application: a notice at start-up, or one that arrives while the
/// person is in another application, would be said to no one and never again). So it waits, and is said **once, when the window next becomes
/// active, if it still stands**. A message told while the window is active is never told again, whatever the window does next.
///
/// `waiting` is what waited already, `arrived` what has just come (each with its message's id), `ids` what stands now. Returns what to tell
/// now, in the order it came, and what still waits.
pub(crate) fn tell(
    heard: bool,
    waiting: &[(String, Spoken)],
    arrived: Vec<(String, Spoken)>,
    ids: &[String],
) -> (Vec<Spoken>, Vec<(String, Spoken)>) {
    let mut all: Vec<(String, Spoken)> = waiting
        .iter()
        .filter(|(id, _)| ids.contains(id))
        .cloned()
        .collect();
    all.extend(arrived);
    if heard {
        (all.into_iter().map(|(_, s)| s).collect(), Vec::new())
    } else {
        (Vec::new(), all)
    }
}

/// The words a message says when it arrives.
pub(crate) fn words_of(message: &Message, lang: Locale) -> (Vec<Piece>, bool) {
    match message {
        Message::Waiting { key } => (vec![Piece::Words(t(lang, key.as_str()).to_string())], true),
        Message::Structure { sentences } => (vec![Piece::Words(sentences.join(" "))], false),
        Message::Settings(line) => (line.text.clone(), true),
    }
}

/// The arrivals: what is in `live` that was not in `known`, in the order `live` lists them, as the next `Said`, numbered from `first`.
pub(crate) fn arrivals(live: &[Message], known: &[String], lang: Locale, first: u64) -> Vec<Said> {
    live.iter()
        .filter(|m| !known.contains(&m.id()))
        .zip(first..)
        .map(|(m, n)| {
            let (pieces, assertive) = words_of(m, lang);
            Said {
                n,
                id: m.id(),
                pieces,
                assertive,
            }
        })
        .collect()
}

/// One message that waits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Message {
    /// What the status line said that waits for the reader: an error, or a save the disk did not confirm.
    Waiting { key: String },
    /// The outline change the last edit did not intend (RFC-071).
    Structure { sentences: Vec<String> },
    /// A notice about the user's settings (RFC-083 §10.6).
    Settings(NoticeLine),
}

impl Message {
    /// What makes it the same message from one render to the next: its place in the order is kept while this stays.
    pub(crate) fn id(&self) -> String {
        match self {
            Message::Waiting { key } => format!("w:{key}"),
            Message::Structure { sentences } => format!("s:{}", sentences.join("\n")),
            Message::Settings(line) => format!("n:{}", line.key),
        }
    }
}

/// The places of `live` (the messages as the sources give them now) in the region, **newest first**, as indexes into `live`.
///
/// A message the log has seen keeps the number it was given when it first appeared; one it has not seen yet is newer than all that
/// it has (the page is drawn before the effect that remembers it has run), and of several that are new together the earlier in `live`
/// is the newer, so that what a source lists first is shown first.
pub(crate) fn newest_first(live: &[String], log: &[(String, u64)]) -> Vec<usize> {
    let mut places: Vec<(usize, u64)> = live
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let seen = log.iter().find(|(known, _)| known == id).map(|(_, n)| *n);
            (i, seen.unwrap_or(u64::MAX - i as u64))
        })
        .collect();
    places.sort_by_key(|&(i, n)| (std::cmp::Reverse(n), i));
    places.into_iter().map(|(i, _)| i).collect()
}

/// The log after `live` was seen: what is gone is forgotten (a message that comes back is new again), what is new is numbered after
/// all that was there, the earlier in `live` the newer.
pub(crate) fn remember(live: &[String], log: &[(String, u64)]) -> Vec<(String, u64)> {
    let mut next = log.iter().map(|(_, n)| *n).max().map_or(1, |n| n + 1);
    let mut kept: Vec<(String, u64)> = log
        .iter()
        .filter(|(id, _)| live.contains(id))
        .cloned()
        .collect();
    for id in live.iter().rev() {
        if !kept.iter().any(|(known, _)| known == id) {
            kept.push((id.clone(), next));
            next += 1;
        }
    }
    kept
}

/// What the messages are made of, shared with every pane's region.
#[derive(Clone, Copy)]
pub(crate) struct Messages {
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    status: Signal<String>,
    /// The key of the message that waits, kept while routine messages come and go in the one status slot (RFC-081 §13 item 1).
    waiting: Signal<Option<String>>,
    log: Signal<Vec<(String, u64)>>,
    notices: ReadSignal<Vec<NoticeLine>>,
    on_dismiss_notice: EventHandler<String>,
    on_save_as: EventHandler<()>,
}

impl Messages {
    /// The message that waits now: what is said as the page is drawn counts before the effect has run.
    fn waiting_key(&self) -> Option<String> {
        let said = self.status.read().clone();
        if waits_for_the_reader(&said) {
            Some(said)
        } else if settles_a_waiting_message(&said) {
            None
        } else {
            self.waiting.read().clone()
        }
    }

    /// Every message that waits, in the order the sources list them (a waiting one, the structure notice, the settings notices).
    pub(crate) fn live(&self) -> Vec<Message> {
        let lang = *self.locale.read();
        let mut live = Vec::new();
        if let Some(key) = self.waiting_key() {
            live.push(Message::Waiting { key });
        }
        let sentences = self
            .session
            .read()
            .structure_change()
            .map(|change| change.sentences(lang))
            .unwrap_or_default();
        if !sentences.is_empty() {
            live.push(Message::Structure { sentences });
        }
        live.extend(self.notices.read().iter().cloned().map(Message::Settings));
        live
    }
}

/// Holds the messages for every pane. Wrap the part of the window that has panes; it renders only its children.
#[component]
pub fn MessageProvider(
    session: Signal<EditorSession>,
    locale: Signal<Locale>,
    status: Signal<String>,
    notices: ReadSignal<Vec<NoticeLine>>,
    on_dismiss_notice: EventHandler<String>,
    on_save_as: EventHandler<()>,
    // RFC-080 §15.11: called once for each message that arrives (not for a view change). The shell that has a way to say it from outside
    // the page does; the others leave it, and the page's announcer is what says it.
    #[props(default)] on_said: EventHandler<Spoken>,
    // RFC-080 §15.12: whether the window is the active one, so that it can be heard in. `None`: always (a window with no shell around it).
    #[props(default)] active: Option<ReadSignal<bool>>,
    children: Element,
) -> Element {
    let mut waiting: Signal<Option<String>> = use_signal(|| None);
    let log: Signal<Vec<(String, u64)>> = use_signal(Vec::new);
    // The message that waits is kept here while routine messages come and go in the one status slot: every write of the slot is
    // seen by this effect, so no writer has to know of the rule.
    use_effect(move || {
        let said = status.read().clone();
        if waits_for_the_reader(&said) {
            waiting.set(Some(said));
        } else if settles_a_waiting_message(&said) {
            waiting.set(None);
        }
    });
    let messages = use_context_provider(|| Messages {
        session,
        locale,
        status,
        waiting,
        log,
        notices,
        on_dismiss_notice,
        on_save_as,
    });
    // The panel starts where the region ends (the page's part, once).
    use_hook(|| {
        spawn(async {
            let _ = document::eval(MESSAGE_ROOM_SCRIPT).await;
        });
    });
    // What was said, once, when it arrived (RFC-080 §15.10): the announcer below holds it for a while, and until the message goes.
    let mut said: Signal<Vec<Said>> = use_signal(Vec::new);
    let mut known: Signal<Vec<String>> = use_signal(Vec::new);
    let mut next: Signal<u64> = use_signal(|| 1);
    let mut waiting_to_be_heard: Signal<Vec<(String, Spoken)>> = use_signal(Vec::new);
    use_effect(move || {
        let live = messages.live();
        let lang = *messages.locale.read();
        let ids: Vec<String> = live.iter().map(Message::id).collect();
        let arrived = arrivals(&live, &known.peek(), lang, *next.peek());
        // The shell is told what arrives while the window can be heard in, and what waited, if it still stands, when it can (read here, so that
        // the window becoming active runs this again).
        let heard = active.is_none_or(|a| *a.read());
        let (told, still_waiting) = tell(
            heard,
            &waiting_to_be_heard.peek(),
            arrived
                .iter()
                .map(|s| {
                    (
                        s.id.clone(),
                        Spoken {
                            words: pieces_text(&s.pieces),
                            assertive: s.assertive,
                        },
                    )
                })
                .collect(),
            &ids,
        );
        if *waiting_to_be_heard.peek() != still_waiting {
            waiting_to_be_heard.set(still_waiting);
        }
        for spoken in told {
            on_said.call(spoken);
        }
        if arrived.is_empty() && said.peek().iter().all(|s| ids.contains(&s.id)) {
            if *known.peek() != ids {
                known.set(ids);
            }
            return;
        }
        let numbers: Vec<u64> = arrived.iter().map(|s| s.n).collect();
        if let Some(last) = numbers.last() {
            next.set(last + 1);
        }
        let mut now: Vec<Said> = said
            .peek()
            .iter()
            .filter(|s| ids.contains(&s.id))
            .cloned()
            .collect();
        now.extend(arrived);
        said.set(now);
        known.set(ids);
        for n in numbers {
            spawn(async move {
                // Only a page that waited has the right to say that the time is up (a window with no page answers at once, with an error).
                if document::eval(SAID_FOR_SCRIPT).await.is_ok()
                    && said.peek().iter().any(|s| s.n == n)
                {
                    said.write().retain(|s| s.n != n);
                }
            });
        }
    });
    // What was seen, so that what comes later is newer.
    use_effect(move || {
        let ids: Vec<String> = messages.live().iter().map(Message::id).collect();
        let mut log = log;
        let remembered = remember(&ids, &log.peek());
        if remembered != *log.peek() {
            log.set(remembered);
        }
    });
    let (alerts, statuses): (Vec<Said>, Vec<Said>) =
        said.read().iter().cloned().partition(|s| s.assertive);
    rsx! {
        {children}
        // RFC-080 §15.10: the announcer. Always in the page, whatever the view (the panes and their regions come and go), empty until a
        // message arrives, and out of sight. An arrival is one element added to a live region that was there: that is announced once,
        // by the engines that announce a live region, and nothing is announced when the view changes.
        div { class: "announcer",
            div { role: "alert", "aria-atomic": "false", "aria-relevant": "additions text",
                for s in alerts {
                    p { key: "{s.n}", SentenceText { pieces: s.pieces.clone() } }
                }
            }
            div { role: "status", "aria-atomic": "false", "aria-relevant": "additions text",
                for s in statuses {
                    p { key: "{s.n}", SentenceText { pieces: s.pieces.clone() } }
                }
            }
        }
    }
}

/// The region: where a pane's column begins, under its breadcrumb if it has one. Not in a window without a [`MessageProvider`].
///
/// The rows are in the order they are read and tabbed: **newest first**, in the page as well as to the eye.
#[component]
pub fn MessageRegion() -> Element {
    let Some(messages) = try_use_context::<Messages>() else {
        return rsx! {};
    };
    let lang = *messages.locale.read();
    let live = messages.live();
    let ids: Vec<String> = live.iter().map(Message::id).collect();
    let rows: Vec<Message> = newest_first(&ids, &messages.log.read())
        .into_iter()
        .map(|i| live[i].clone())
        .collect();
    let mut status = messages.status;
    let mut waiting = messages.waiting;
    let mut session = messages.session;
    let on_save_as = messages.on_save_as;
    let on_dismiss_notice = messages.on_dismiss_notice;
    let dismiss = t(lang, "status.dismiss");
    let structure_key = "structure";

    rsx! {
        div { class: "message-region",
            for row in rows {
                match row {
                    Message::Structure { sentences } => rsx! {
                        div {
                            key: "{structure_key}",
                            class: "structure-notice",
                            for sentence in sentences.iter() {
                                span { "{sentence}" }
                            }
                            // It stays until it is dismissed or acted on (RFC-080 §5.4.8): Undo is the action, closing is the other.
                            if !sentences.is_empty() {
                                button {
                                    class: "status-action",
                                    onclick: move |_| session.write().dismiss_structure_change(),
                                    {dismiss}
                                }
                            }
                        }
                    },
                    Message::Waiting { key } => {
                        let is_error = key.starts_with("error.");
                        let is_save_error = key == "error.save_failed";
                        let words = t(lang, key.as_str()).to_string();
                        rsx! {
                            div {
                                key: "w:{key}",
                                class: if is_error { "message message-error" } else { "message message-attention" },
                                if is_error {
                                    span {
                                        class: "status-error",
                                        {words}
                                        if is_save_error {
                                            " "
                                            button {
                                                class: "status-action",
                                                onclick: move |_| on_save_as.call(()),
                                                {t(lang, "menu.file.save_as")}
                                            }
                                        }
                                        // A failed save, a refused edit: it stays until it is dismissed or acted on (RFC-080 §5.4.8).
                                        button {
                                            class: "status-action",
                                            onclick: move |_| {
                                                waiting.set(None);
                                                status.set("status.ready".into());
                                            },
                                            {dismiss}
                                        }
                                    }
                                } else {
                                    span { class: "status-attention",
                                        {words}
                                        button {
                                            class: "status-action",
                                            onclick: move |_| {
                                                waiting.set(None);
                                                status.set("status.ready".into());
                                            },
                                            {dismiss}
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Message::Settings(line) => rsx! {
                        NoticeRow {
                            key: "n:{line.key}",
                            line: line.clone(),
                            dismiss_label: t(lang, "settings.notice.dismiss").to_string(),
                            on_dismiss: move |key: String| on_dismiss_notice.call(key),
                        }
                    },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
