//! A chat moves to the top of the list the moment a message is sent, as in Teams. Waiting for the
//! server to confirm it takes seconds, and a sync that lags behind can move the chat back down.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::*;
use store::ChatRecord;

use crate::app_state::{AppEvent, AppState};

/// By then the server's own list has the message.
const HELD_FOR: Duration = Duration::from_secs(120);

pub struct RecentSend {
    at: DateTime<Utc>,
    /// The chat's newest time when the message left. Anything newer in the store wins.
    before: Option<DateTime<Utc>>,
    text: String,
    sent: Instant,
}

/// Puts the chats of `sends` where they belong until the store has caught up.
fn apply(chats: &mut [ChatRecord], sends: &HashMap<String, RecentSend>, me: Option<&str>) {
    let mut moved = false;
    for chat in chats.iter_mut() {
        let Some(send) = sends.get(&chat.id) else {
            continue;
        };
        if chat.last_message_at > send.before {
            continue;
        }
        chat.last_message_at = Some(send.at);
        // A picture or file has no text; its line comes with the server's answer.
        if !send.text.is_empty() {
            chat.last_message_preview = Some(send.text.clone());
            chat.last_message_sender_id = me.map(str::to_owned);
            chat.last_message_deleted = false;
        }
        moved = true;
    }
    if moved {
        // The store's order.
        chats.sort_by(|a, b| {
            b.last_message_at
                .cmp(&a.last_message_at)
                .then_with(|| a.id.cmp(&b.id))
        });
    }
}

impl AppState {
    /// A message is on its way to `chat_id`; `text` is its line in the chat list.
    pub fn note_sent(&mut self, chat_id: &str, text: String, cx: &mut Context<Self>) {
        let Some(chat) = self.sidebar.chats.iter().find(|chat| chat.id == chat_id) else {
            return;
        };
        let before = chat.last_message_at;
        let newest = self
            .sidebar
            .chats
            .iter()
            .filter_map(|chat| chat.last_message_at)
            .max();
        let now = Utc::now();
        // Ahead of every other chat even when this PC's clock is behind.
        let at = newest.map_or(now, |newest| now.max(newest + TimeDelta::milliseconds(1)));
        self.recent_sends.insert(
            chat_id.to_owned(),
            RecentSend {
                at,
                before,
                text,
                sent: Instant::now(),
            },
        );
        self.apply_recent_sends();
        cx.emit(AppEvent::Sidebar);
        cx.notify();
    }

    /// Called after every load of the chat list.
    pub(crate) fn apply_recent_sends(&mut self) {
        self.recent_sends
            .retain(|_, send| send.sent.elapsed() < HELD_FOR);
        if self.recent_sends.is_empty() {
            return;
        }
        let me = self.store.meta("me_user_id").ok().flatten();
        apply(&mut self.sidebar.chats, &self.recent_sends, me.as_deref());
    }
}

#[cfg(test)]
mod tests {
    // Named imports: a glob would pull in gpui's `test` macro.
    use std::collections::HashMap;
    use std::time::Instant;

    use chrono::{DateTime, TimeZone as _, Utc};
    use store::ChatRecord;

    use super::{RecentSend, apply};

    fn time(minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 1, 12, minute, 0).unwrap()
    }

    fn chat(id: &str, minute: u32) -> ChatRecord {
        ChatRecord {
            id: id.into(),
            last_message_at: Some(time(minute)),
            ..Default::default()
        }
    }

    fn sends() -> HashMap<String, RecentSend> {
        HashMap::from([(
            "old".to_owned(),
            RecentSend {
                at: time(30),
                before: Some(time(1)),
                text: "on my way".to_owned(),
                sent: Instant::now(),
            },
        )])
    }

    #[test]
    fn a_chat_written_to_moves_to_the_top() {
        let mut chats = vec![chat("new", 20), chat("old", 1)];
        apply(&mut chats, &sends(), Some("me"));
        assert_eq!(chats[0].id, "old");
        assert_eq!(chats[0].last_message_preview.as_deref(), Some("on my way"));
        assert_eq!(chats[0].last_message_sender_id.as_deref(), Some("me"));
    }

    #[test]
    fn a_newer_message_in_the_store_wins() {
        let mut chats = vec![chat("old", 40), chat("new", 20)];
        apply(&mut chats, &sends(), Some("me"));
        assert_eq!(chats[0].last_message_at, Some(time(40)));
        assert_eq!(chats[0].last_message_preview, None);
    }
}
