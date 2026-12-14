//! The profile card that opens while the pointer rests on a person's picture or name, as in Teams.
//! It does not take the keyboard until the reply box is clicked. A click on the picture still opens
//! the same card to stay.

use std::time::Duration;

use gpui_kit::*;

use super::profile_card::{ProfileCard, ProfileCardEvent};
use crate::app_state::AppState;

/// How long the pointer rests before the card opens.
const OPEN_AFTER: Duration = Duration::from_millis(500);
/// How long the card waits for the pointer to cross over to it, or to come back.
const CLOSE_AFTER: Duration = Duration::from_millis(300);

struct Handle(WeakEntity<HoverCard>);

impl Global for Handle {}

pub struct HoverCard {
    app: Entity<AppState>,
    card: Option<(String, Entity<ProfileCard>, Subscription)>,
    /// The person whose picture the pointer is on.
    over_source: Option<String>,
    over_card: bool,
    /// What had the keyboard when the card opened.
    focus_before: Option<FocusHandle>,
}

/// Lets `element` open the hover card of `user_id`.
pub fn hovers_profile(element: Stateful<Div>, user_id: &str) -> Stateful<Div> {
    let user_id = user_id.to_owned();
    element.on_hover(move |hovered, window, cx| {
        let Some(card) = cx.try_global::<Handle>().map(|handle| handle.0.clone()) else {
            return;
        };
        let _ = card.update(cx, |card, cx| {
            card.source_hovered(&user_id, *hovered, window, cx)
        });
    })
}

impl HoverCard {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.set_global(Handle(cx.weak_entity()));
        HoverCard {
            app,
            card: None,
            over_source: None,
            over_card: false,
            focus_before: None,
        }
    }

    fn source_hovered(
        &mut self,
        user_id: &str,
        hovered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !hovered {
            if self.over_source.as_deref() == Some(user_id) {
                self.over_source = None;
                self.close_later(window, cx);
            }
            return;
        }
        self.over_source = Some(user_id.to_owned());
        if self.card.as_ref().is_some_and(|(id, ..)| id == user_id) {
            return;
        }
        let user_id = user_id.to_owned();
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(OPEN_AFTER).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.over_source.as_deref() == Some(user_id.as_str()) && !this.in_use(cx) {
                    this.open(user_id, window, cx);
                }
            });
        })
        .detach();
    }

    fn open(&mut self, user_id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.app.update(cx, |state, cx| {
            state.request_hover_profile(&user_id, cx);
        });
        if self.card.is_none() {
            self.focus_before = window.focused(cx);
        }
        let app = self.app.clone();
        let anchor = window.mouse_position();
        let id = user_id.clone();
        let card = cx.new(|cx| ProfileCard::hovering(app, id, anchor, window, cx));
        let events = cx.subscribe_in(&card, window, |this, _, event, window, cx| match event {
            ProfileCardEvent::Close => this.close(window, cx),
            ProfileCardEvent::Hovered(hovered) => {
                this.over_card = *hovered;
                if !hovered {
                    this.close_later(window, cx);
                }
            }
        });
        self.over_card = false;
        self.card = Some((user_id, card, events));
        cx.notify();
    }

    /// A card with a message half typed stays until it is sent or clicked away.
    fn in_use(&self, cx: &App) -> bool {
        self.card
            .as_ref()
            .is_some_and(|(_, card, _)| card.read(cx).has_reply_text(cx))
    }

    fn close_later(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(CLOSE_AFTER).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.over_source.is_none() && !this.over_card && !this.in_use(cx) {
                    this.close(window, cx);
                }
            });
        })
        .detach();
    }

    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((_, card, _)) = self.card.take() else {
            return;
        };
        self.over_card = false;
        // The reply box goes away with the card; give the keyboard back.
        if card.read(cx).is_replying(window, cx)
            && let Some(focus) = self.focus_before.take()
        {
            window.focus(&focus, cx);
        }
        cx.notify();
    }
}

impl Render for HoverCard {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().children(self.card.as_ref().map(|(_, card, _)| card.clone()))
    }
}
