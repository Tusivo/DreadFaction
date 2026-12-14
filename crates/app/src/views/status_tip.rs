//! The mouse-over on a person's picture or name: who they are and their status. A click still
//! opens the full profile card.

use gpui_kit::component::{h_flex, tooltip::Tooltip, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use teams_core::PersonProfile;

use super::avatar::status_glyph;
use super::widgets::symbol;
use crate::app_state::{AppHandle, AppState};
use crate::data::{Directory, Presence, PresenceKind, presence_kind_of};
use crate::people::resolve_names;
use crate::profile_model::status_box;
use crate::theme;

const TIP_WIDTH: f32 = 260.;
const GLYPH: f32 = 10.;
const NOTE_LINES: usize = 3;

/// The followed presence, or the one that came with the profile while none is known.
pub fn shown_status(
    directory: &Directory,
    user_id: &str,
    profile: Option<&PersonProfile>,
) -> Presence {
    let followed = directory.presence_of(user_id);
    match (followed, profile.and_then(|profile| profile.availability)) {
        (Presence::Live(kind), _) if kind != PresenceKind::Unknown => followed,
        (_, Some(availability)) => Presence::Live(presence_kind_of(availability)),
        _ => followed,
    }
}

pub fn status_tooltip(user_id: String) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |window, cx| {
        let user_id = user_id.clone();
        let app = cx.try_global::<AppHandle>().map(|handle| handle.0.clone());
        // The status message comes with the profile, which is kept for a while once fetched.
        if let Some(app) = &app {
            app.update(cx, |state, cx| state.request_profile(&user_id, false, cx));
        }
        Tooltip::element(move |_, cx| match &app {
            Some(app) => content(app.read(cx), &user_id),
            None => v_flex(),
        })
        .build(window, cx)
    }
}

fn content(state: &AppState, user_id: &str) -> Div {
    let profile = state
        .profiles
        .get(user_id)
        .and_then(|entry| entry.profile.as_deref());
    let name = profile
        .and_then(|profile| profile.display_name.clone())
        .or_else(|| {
            resolve_names(state, std::slice::from_ref(&user_id.to_owned())).remove(user_id)
        });
    let presence = shown_status(&state.directory, user_id, profile);
    let label = state.directory.status_label(user_id, presence);
    let note = profile.and_then(status_box);
    v_flex()
        .max_w(px(TIP_WIDTH))
        .gap(px(3.))
        .children(name.map(|name| {
            div()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(name)
        }))
        .when(presence.kind() != PresenceKind::Unknown, |column| {
            column.child(
                h_flex()
                    .gap(px(6.))
                    .items_center()
                    .children(
                        status_glyph(presence.kind())
                            .map(|(name, color)| symbol(name, GLYPH, color)),
                    )
                    .child(label),
            )
        })
        .children(note.map(|note| {
            div()
                .line_clamp(NOTE_LINES)
                .text_ellipsis()
                .when(note.out_of_office, |line| line.text_color(theme::amber()))
                .child(note.text)
        }))
}
