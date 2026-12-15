//! A meeting invite in the Activity feed opens the meeting's details here, not in Teams.

use chatsvc::CalendarEvent;
use chrono::{DateTime, Duration, Utc};
use gpui_kit::Context;
use url::Url;

use crate::app_state::AppState;
use crate::runtime;

const HOSTS: [&str; 2] = ["teams.microsoft.com", "teams.cloud.microsoft"];
/// Teams names these `privateMeetingCreated` and `privateMeetingUpdated`.
const INVITE_SUBTYPE_PREFIX: &str = "privateMeeting";
const NOT_FOUND_NOTICE: &str =
    "This meeting is not in your calendar. It may have been cancelled or removed.";
const NOT_LOADED_NOTICE: &str = "The meeting could not be loaded. Try again in a moment.";

/// What an invite says about the meeting it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeetingInvite {
    event_id: Option<String>,
    thread_id: Option<String>,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
}

impl MeetingInvite {
    /// `None` unless the entry is a meeting invite or its link points at a meeting's details,
    /// and it says when the meeting is and which one.
    pub fn from_activity(
        subtype: &str,
        link: Option<&str>,
        thread_id: &str,
        range: Option<(DateTime<Utc>, DateTime<Utc>)>,
    ) -> Option<MeetingInvite> {
        let details = link.and_then(details_link);
        if details.is_none() && !subtype.starts_with(INVITE_SUBTYPE_PREFIX) {
            return None;
        }
        let event_id = details.and_then(|url| {
            url.query_pairs()
                .find(|(key, _)| key.eq_ignore_ascii_case("eventId"))
                .map(|(_, value)| value.into_owned())
                .filter(|value| !value.is_empty())
        });
        let thread_id = Some(thread_id.to_owned()).filter(|id| !id.is_empty());
        if event_id.is_none() && thread_id.is_none() {
            return None;
        }
        let (start, end) = range?;
        Some(MeetingInvite {
            event_id,
            thread_id,
            start,
            end,
        })
    }

    /// The days to ask the calendar for, wide enough for any time zone.
    fn window(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        (
            self.start - Duration::days(1),
            self.end.max(self.start) + Duration::days(1),
        )
    }

    fn has_id(&self, event: &CalendarEvent) -> bool {
        self.event_id.as_deref() == Some(event.object_id.as_str())
    }

    /// The event with the invite's ID. A series invite may carry another ID than its
    /// occurrences, so the meeting chat decides then, preferring the invite's own start.
    fn find(&self, events: &[CalendarEvent]) -> Option<CalendarEvent> {
        if let Some(event) = events.iter().find(|event| self.has_id(event)) {
            return Some(event.clone());
        }
        let thread_id = self.thread_id.as_deref()?;
        let same_chat = |event: &&CalendarEvent| {
            event.thread_id.as_deref() == Some(thread_id)
                || event.join_url.as_deref().is_some_and(|url| {
                    url.replace("%3a", ":")
                        .replace("%3A", ":")
                        .replace("%40", "@")
                        .contains(thread_id)
                })
        };
        events
            .iter()
            .filter(same_chat)
            .min_by_key(|event| (event.start - self.start).num_seconds().abs())
            .cloned()
    }
}

fn details_link(link: &str) -> Option<Url> {
    let url = Url::parse(link).ok()?;
    let path = url.path().trim_end_matches('/');
    (HOSTS.contains(&url.host_str()?) && path.eq_ignore_ascii_case("/l/meeting/details"))
        .then_some(url)
}

impl AppState {
    pub fn open_meeting_invite(&mut self, invite: MeetingInvite, cx: &mut Context<Self>) {
        self.invite_request += 1;
        let request = self.invite_request;
        let loaded: Vec<CalendarEvent> = self
            .calendar_events
            .iter()
            .chain(&self.calendar_week.events)
            .cloned()
            .collect();
        // Only an exact ID is sure without asking: the chat alone may name another occurrence.
        if let Some(event) = loaded.iter().find(|event| invite.has_id(event)) {
            self.show_invited_event(event.clone(), cx);
            return;
        }
        let launcher = self.call_launcher.clone().filter(|_| !self.mode.demo);
        let Some(launcher) = launcher else {
            match invite.find(&loaded) {
                Some(event) => self.show_invited_event(event, cx),
                None => self.raise_notice(NOT_LOADED_NOTICE.to_owned(), None, cx),
            }
            return;
        };
        let (start, end) = invite.window();
        let fetched = runtime::spawn(async move { launcher.calendar_view(start, end).await });
        cx.spawn(async move |this, cx| {
            let events = fetched.await.ok().and_then(Result::ok);
            this.update(cx, |state, cx| {
                // A later click on another invite wins.
                if state.invite_request != request {
                    return;
                }
                match events.map(|events| invite.find(&events)) {
                    Some(Some(event)) => state.show_invited_event(event, cx),
                    Some(None) => state.raise_notice(NOT_FOUND_NOTICE.to_owned(), None, cx),
                    None => state.raise_notice(NOT_LOADED_NOTICE.to_owned(), None, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    /// Kept beside the calendar's lists, so that replying works for a meeting outside them.
    fn show_invited_event(&mut self, event: CalendarEvent, cx: &mut Context<Self>) {
        self.invite_event = Some(event.clone());
        self.request_calendar_event_peek(event, cx);
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone as _;

    use super::*;

    const THREAD: &str = "19:meeting_ZGVtbw@thread.v2";

    fn at(day: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, day, 9, 0, 0).unwrap()
    }

    fn invite(link: &str) -> Option<MeetingInvite> {
        MeetingInvite::from_activity("other", Some(link), THREAD, Some((at(14), at(14))))
    }

    fn event(id: &str, day: u32, join_url: &str) -> CalendarEvent {
        CalendarEvent {
            object_id: id.to_owned(),
            start: at(day),
            join_url: Some(join_url.to_owned()),
            ..Default::default()
        }
    }

    #[test]
    fn only_a_link_to_a_meetings_details_is_an_invite() {
        let found =
            invite("https://teams.microsoft.com/l/meeting/details?eventId=AAMk%2Bx%3D&orderBy=1")
                .unwrap();
        assert_eq!(found.event_id.as_deref(), Some("AAMk+x="));
        assert!(invite("https://teams.microsoft.com/l/meeting/details/?eventId=a").is_some());
        // An invite whose link is not understood still finds its meeting by the chat.
        let by_chat = MeetingInvite::from_activity(
            "privateMeetingUpdated",
            None,
            THREAD,
            Some((at(14), at(14))),
        )
        .unwrap();
        assert_eq!(by_chat.event_id, None);
        for link in [
            "https://teams.microsoft.com/l/entity/x?eventId=a",
            "https://example.com/l/meeting/details?eventId=a",
        ] {
            assert_eq!(invite(link), None, "{link}");
        }
    }

    #[test]
    fn the_id_wins_and_the_meeting_chat_stands_in_for_it() {
        let found = invite("https://teams.microsoft.com/l/meeting/details?eventId=a").unwrap();
        let same_chat =
            "https://teams.microsoft.com/l/meetup-join/19%3ameeting_ZGVtbw%40thread.v2/0";
        let events = [
            event("other", 14, "https://teams.microsoft.com/l/meetup-join/x"),
            event("next-week", 21, same_chat),
            event("that-day", 14, same_chat),
            event("a", 2, ""),
        ];
        assert_eq!(found.find(&events).unwrap().object_id, "a");
        assert_eq!(found.find(&events[..3]).unwrap().object_id, "that-day");
        assert_eq!(found.find(&events[..1]), None);
    }
}
