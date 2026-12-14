//! The drag handle between the chat list and what is shown beside it.

use app_ui_kit::layout::{ISLAND_GAP, RAIL_WIDTH};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app_state::AppState;
use crate::theme;

/// Wider than the gap it sits in, so it is easy to catch.
const HANDLE_WIDTH: f32 = ISLAND_GAP + 4.;
/// What the content beside the list keeps, however far the edge is dragged.
const CONTENT_MIN_WIDTH: f32 = 420.;

struct SidebarResize;

impl Render for SidebarResize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

pub fn attach(
    islands: Stateful<Div>,
    app: &Entity<AppState>,
    show_sidebar: bool,
    width: f32,
) -> Stateful<Div> {
    if !show_sidebar {
        return islands;
    }
    let (drag_app, up_app, up_out_app) = (app.clone(), app.clone(), app.clone());
    islands
        .child(
            div()
                .id("sidebar-resize")
                .debug_selector(|| "shell/sidebar-resize".into())
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(RAIL_WIDTH + width + (ISLAND_GAP - HANDLE_WIDTH) / 2.))
                .w(px(HANDLE_WIDTH))
                .cursor_col_resize()
                .rounded_full()
                .hover(|handle| handle.bg(theme::surface_raised()))
                .on_drag(SidebarResize, |_, _, _, cx| {
                    cx.stop_propagation();
                    cx.new(|_| SidebarResize)
                }),
        )
        .on_drag_move(move |event: &DragMoveEvent<SidebarResize>, _, cx| {
            let row = event.bounds;
            let width =
                f32::from(event.event.position.x - row.left()) - RAIL_WIDTH - ISLAND_GAP / 2.;
            let room = f32::from(row.size.width) - RAIL_WIDTH - CONTENT_MIN_WIDTH;
            drag_app.update(cx, |state, cx| state.set_sidebar_width(width.min(room), cx));
        })
        .map(|row| {
            // The button can come up anywhere, also outside the row.
            row.capture_any_mouse_up(move |event, _, cx| {
                if event.button == MouseButton::Left {
                    up_app.update(cx, |state, _| state.save_sidebar_width());
                }
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                up_out_app.update(cx, |state, _| state.save_sidebar_width());
            })
        })
}
