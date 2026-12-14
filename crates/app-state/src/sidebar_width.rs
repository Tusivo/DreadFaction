//! The chat list's width: dragged by its right edge and kept for the next start.

use app_ui_kit::layout::{SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, SIDEBAR_WIDTH};
use gpui_kit::*;
use store::Store;

use crate::app_state::AppState;

const META_KEY: &str = "sidebar_width";

pub(crate) fn load(store: &Store) -> f32 {
    store
        .meta(META_KEY)
        .ok()
        .flatten()
        .and_then(|value| value.parse::<f32>().ok())
        .filter(|width| width.is_finite())
        .map_or(SIDEBAR_WIDTH, clamp)
}

fn clamp(width: f32) -> f32 {
    width.round().clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH)
}

impl AppState {
    /// Follows the drag; [`AppState::save_sidebar_width`] stores it when the drag ends.
    pub fn set_sidebar_width(&mut self, width: f32, cx: &mut Context<Self>) {
        let width = clamp(width);
        if self.sidebar_width != width {
            self.sidebar_width = width;
            self.sidebar_width_unsaved = true;
            cx.notify();
        }
    }

    pub fn save_sidebar_width(&mut self) {
        if std::mem::take(&mut self.sidebar_width_unsaved)
            && let Err(error) = self
                .store
                .set_meta(META_KEY, &self.sidebar_width.to_string())
        {
            crate::diagnostics::record(format!("sidebar width not saved: {error}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, clamp};

    #[test]
    fn a_width_stays_within_its_limits() {
        assert_eq!(clamp(10.), SIDEBAR_MIN_WIDTH);
        assert_eq!(clamp(333.4), 333.);
        assert_eq!(clamp(9000.), SIDEBAR_MAX_WIDTH);
    }
}
