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
use omriss_ui::i18n::{Locale, t};

use crate::notice_banner::{NoticeLine, NoticeRow};
use crate::status_bar::{settles_a_waiting_message, waits_for_the_reader};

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
    // What was seen, so that what comes later is newer.
    use_effect(move || {
        let ids: Vec<String> = messages.live().iter().map(Message::id).collect();
        let mut log = log;
        let remembered = remember(&ids, &log.peek());
        if remembered != *log.peek() {
            log.set(remembered);
        }
    });
    rsx! { {children} }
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
    let mut rows: Vec<Message> = newest_first(&ids, &messages.log.read())
        .into_iter()
        .map(|i| live[i].clone())
        .collect();
    // RFC-071: the structure notice's live region is always there, and only its content changes, because a live region inserted
    // already filled is not reliably announced. Without a notice it is the empty element at the head, which takes no room.
    if !rows.iter().any(|m| matches!(m, Message::Structure { .. })) {
        rows.insert(
            0,
            Message::Structure {
                sentences: Vec::new(),
            },
        );
    }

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
                            role: "status",
                            "aria-live": "polite",
                            "aria-atomic": "true",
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
                                        "aria-live": "assertive",
                                        "aria-atomic": "true",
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
                                    span { "aria-live": "assertive", "aria-atomic": "true", class: "status-attention",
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
