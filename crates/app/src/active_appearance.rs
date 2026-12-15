use gpui_kit::*;
use store::Store;

use crate::appearance::{self, AppIcon, AppearanceSettings};
use crate::zoom;

#[derive(Default)]
pub struct ActiveAppearance {
    settings: AppearanceSettings,
}

impl Global for ActiveAppearance {}

pub fn install(store: &Store, cx: &mut App) {
    let settings = appearance::load(store);
    zoom::set_factor(settings.zoom);
    app_base::theme::set_active(app_base::theme::build_for(&settings));
    cx.set_global(ActiveAppearance { settings });
}

pub fn current(cx: &App) -> AppearanceSettings {
    cx.try_global::<ActiveAppearance>()
        .map(|active| active.settings)
        .unwrap_or_default()
}

fn store_settings(settings: AppearanceSettings, store: &Store, cx: &mut App) {
    appearance::save(store, &settings);
    cx.set_global(ActiveAppearance { settings });
}

pub fn set_app_icon(icon: AppIcon, store: &Store, cx: &mut App) {
    let settings = AppearanceSettings {
        app_icon: icon,
        ..current(cx)
    };
    store_settings(settings, store, cx);
    cx.refresh_windows();
}

/// The dock and app grid show the `.desktop` icon; it follows the chosen app icon.
#[cfg(target_os = "linux")]
pub fn show_app_icon_on_desktop(cx: &App) {
    static ALTERNATIVES: std::sync::LazyLock<Vec<&'static [u8]>> = std::sync::LazyLock::new(|| {
        AppIcon::ALL
            .into_iter()
            .filter(|icon| *icon != AppIcon::default())
            .map(AppIcon::png)
            .collect()
    });
    let icon = current(cx).app_icon;
    app_base::linux_desktop::show_app_icon(
        icon.png(),
        icon == AppIcon::default(),
        ALTERNATIVES.as_slice(),
    );
}

/// Changes the theme while the app runs: every window is drawn again with the new colors.
pub fn set_theme(
    scheme: appearance::Scheme,
    accent: appearance::Accent,
    soft: bool,
    preset: appearance::Preset,
    store: &Store,
    cx: &mut App,
) -> bool {
    let current = current(cx);
    if (current.scheme, current.accent, current.soft, current.preset)
        == (scheme, accent, soft, preset)
    {
        return false;
    }
    let settings = AppearanceSettings {
        scheme,
        accent,
        soft,
        preset,
        ..current
    };
    store_settings(settings, store, cx);
    app_base::theme::set_active(app_base::theme::build_for(&settings));
    crate::theme::apply(cx);
    cx.refresh_windows();
    true
}

pub fn set_zoom(zoom: f32, store: &Store, cx: &mut App) -> bool {
    let current = current(cx);
    if (current.zoom - zoom).abs() < f32::EPSILON {
        return false;
    }
    let settings = AppearanceSettings { zoom, ..current };
    store_settings(settings, store, cx);
    zoom::set_factor(zoom);
    cx.refresh_windows();
    true
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TestAppContext, WindowAppearance};
    use store::Store;

    use super::{install, set_zoom};
    use crate::appearance;

    #[gpui_kit::test]
    fn zoom_is_saved_and_unchanged_steps_report_nothing(cx: &mut TestAppContext) {
        let store = Store::open_in_memory().expect("in-memory store");
        cx.update(|cx| {
            gpui_kit::init(cx);
            install(&store, cx);
            assert!(set_zoom(1.25, &store, cx));
            assert!(!set_zoom(1.25, &store, cx));
            assert_eq!(appearance::load(&store).zoom, 1.25);
            assert!(set_zoom(1., &store, cx));
        });
    }
}
