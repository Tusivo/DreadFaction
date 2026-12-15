use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};

use crate::app_state::AppState;
use crate::runtime;

const RECENT_CHAT_COUNT: usize = 25;

/// A chat and the time of its newest message in the chat list.
type Listed = (String, Option<DateTime<Utc>>);

#[derive(Default)]
pub struct WarmChats {
    requested: Arc<Mutex<HashMap<String, Option<DateTime<Utc>>>>>,
}

impl WarmChats {
    /// The chats not asked for yet, or with a newer message since they were.
    fn take_new(&mut self, chats: Vec<Listed>) -> Vec<Listed> {
        let mut requested = self.requested.lock().expect("warm chats");
        chats
            .into_iter()
            .filter(|(chat_id, newest)| {
                let new = requested.get(chat_id).is_none_or(|asked| newest > asked);
                if new {
                    requested.insert(chat_id.clone(), *newest);
                }
                new
            })
            .collect()
    }
}

/// Whether the cache is empty or older than what the chat list already shows.
fn is_behind(store: &store::Store, chat_id: &str, newest: Option<DateTime<Utc>>) -> bool {
    let cached = store
        .messages(chat_id, None, 1)
        .is_ok_and(|messages| !messages.is_empty());
    let seen = store
        .sync_state(chat_id)
        .ok()
        .flatten()
        .and_then(|state| state.newest_seen);
    !cached || newest > seen
}

pub fn recent_chat_ids(chats: &[store::ChatRecord], count: usize) -> Vec<String> {
    let mut recent: Vec<_> = chats.iter().collect();
    recent.sort_by(|left, right| right.last_message_at.cmp(&left.last_message_at));
    recent
        .into_iter()
        .take(count)
        .map(|chat| chat.id.clone())
        .collect()
}

impl AppState {
    /// Messages sent while the app was closed or offline are fetched before the chat is opened.
    pub(crate) fn warm_recent_chats(&mut self) {
        let chat_ids = recent_chat_ids(&self.sidebar.chats, RECENT_CHAT_COUNT);
        self.warm(chat_ids);
    }

    pub fn warm_chat(&mut self, chat_id: &str) {
        self.warm(vec![chat_id.to_owned()]);
    }

    fn warm(&mut self, chat_ids: Vec<String>) {
        let Some(engine) = self.engine.clone().filter(|_| !self.mode.demo) else {
            return;
        };
        let listed: Vec<Listed> = chat_ids
            .into_iter()
            .map(|chat_id| {
                let newest = self
                    .sidebar
                    .chats
                    .iter()
                    .find(|chat| chat.id == chat_id)
                    .and_then(|chat| chat.last_message_at);
                (chat_id, newest)
            })
            .collect();
        let listed = self.warm_chats.take_new(listed);
        if listed.is_empty() {
            return;
        }
        let store = self.store.clone();
        let requested = self.warm_chats.requested.clone();
        runtime::handle().spawn(async move {
            for (chat_id, newest) in listed {
                if is_behind(&store, &chat_id, newest)
                    && engine.fetch_newer(&chat_id).await.is_err()
                {
                    // Ask again at the next sync.
                    requested.lock().expect("warm chats").remove(&chat_id);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use store::ChatRecord;

    use super::*;

    fn chat(id: &str, hour: Option<u32>) -> ChatRecord {
        ChatRecord {
            id: id.to_owned(),
            last_message_at: hour
                .map(|hour| Utc.with_ymd_and_hms(2026, 11, 11, hour, 0, 0).unwrap()),
            ..Default::default()
        }
    }

    #[test]
    fn the_newest_chats_are_warmed_first() {
        let chats = [
            chat("old", Some(8)),
            chat("never", None),
            chat("new", Some(12)),
            chat("mid", Some(10)),
        ];
        assert_eq!(recent_chat_ids(&chats, 2), ["new", "mid"]);
    }

    #[test]
    fn a_chat_is_warmed_again_only_after_a_newer_message() {
        let mut warm = WarmChats::default();
        let at = |hour| Some(Utc.with_ymd_and_hms(2026, 11, 11, hour, 0, 0).unwrap());
        let listed = |id: &str, hour| (id.to_owned(), at(hour));
        let first = vec![listed("a", 8), listed("b", 8)];
        assert_eq!(warm.take_new(first.clone()), first);
        assert!(warm.take_new(first).is_empty());
        assert_eq!(
            warm.take_new(vec![listed("a", 9), listed("b", 8)]),
            [listed("a", 9)]
        );
    }
}
