//! Ctrl with the mouse wheel zooms the window, like in a browser.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::*;

use super::window_zoom::{WindowZoom, change_zoom};
use crate::app_state::AppState;

/// Finger travel on a touchpad that counts as one wheel notch.
const PIXELS_PER_STEP: f32 = 40.;

/// Touchpad travel not yet turned into a zoom step.
pub type Travel = Rc<Cell<f32>>;

/// How many steps a scroll is worth; positive zooms in. A wheel notch is one step.
fn steps(delta: ScrollDelta, travel: &Cell<f32>) -> i32 {
    match delta {
        ScrollDelta::Lines(lines) => {
            travel.set(0.);
            match lines.y {
                y if y > 0. => 1,
                y if y < 0. => -1,
                _ => 0,
            }
        }
        ScrollDelta::Pixels(pixels) => {
            let total = travel.get() + f32::from(pixels.y);
            let steps = (total / PIXELS_PER_STEP).trunc();
            travel.set(total - steps * PIXELS_PER_STEP);
            steps as i32
        }
    }
}

/// An element that takes Ctrl+wheel before any list can scroll with it. `skip` leaves the wheel to
/// what is on top, such as the picture viewer with its own zoom.
pub fn probe(app: Entity<AppState>, travel: Travel, skip: bool) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            window.on_mouse_event(move |event: &ScrollWheelEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture || !event.modifiers.control || skip {
                    return;
                }
                cx.stop_propagation();
                let steps = steps(event.delta, &travel);
                let change = if steps > 0 {
                    WindowZoom::In
                } else {
                    WindowZoom::Out
                };
                for _ in 0..steps.unsigned_abs() {
                    change_zoom(&app, change, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

#[cfg(test)]
mod tests {
    use super::{Cell, ScrollDelta, point, px, steps};

    #[test]
    fn a_notch_is_one_step_and_touchpad_travel_adds_up() {
        let travel = Cell::new(0.);
        assert_eq!(steps(ScrollDelta::Lines(point(0., 3.)), &travel), 1);
        assert_eq!(steps(ScrollDelta::Lines(point(0., -3.)), &travel), -1);
        let small = ScrollDelta::Pixels(point(px(0.), px(25.)));
        assert_eq!(steps(small, &travel), 0);
        assert_eq!(steps(small, &travel), 1);
        assert_eq!(travel.get(), 10.);
    }
}
