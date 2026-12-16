use std::sync::Arc;

use app_base::theme::{build_for, readable_opacity_floor};
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::*;
use store::Store;

use crate::appearance::{self, AppIcon, AppearanceSettings};
use crate::notify::platform;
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
    cx.set_global(Fading::default());
    refresh_opacity_slider(cx);
}

/// The main window, which the opacity setting applies to, and the slider that sets it.
#[derive(Default)]
struct Fading {
    window: Option<AnyWindowHandle>,
    slider: Option<(u8, Entity<SliderState>)>,
    store: Option<Arc<Store>>,
    _subscription: Option<Subscription>,
    /// While the slider is held, the window shows the value being chosen.
    previewing: bool,
}

impl Global for Fading {}

pub fn opacity_slider(cx: &App) -> Option<Entity<SliderState>> {
    let (_, slider) = cx.try_global::<Fading>()?.slider.as_ref()?;
    Some(slider.clone())
}

/// The slider starts at the lowest readable value of the current theme, so it cannot be dragged
/// below it. A theme with another limit gets a new slider.
fn refresh_opacity_slider(cx: &mut App) {
    let floor = readable_opacity_floor(&build_for(&current(cx)));
    let settings = current(cx);
    let fading = cx.default_global::<Fading>();
    if fading
        .slider
        .as_ref()
        .is_some_and(|(shown, _)| *shown == floor)
    {
        return;
    }
    let value = f32::from(settings.opacity.max(floor));
    let slider = cx.new(|_| {
        SliderState::new()
            .min(f32::from(floor))
            .max(100.)
            .step(1.)
            .default_value(value)
    });
    let subscription = cx.subscribe(&slider, |_, event: &SliderEvent, cx| match event {
        SliderEvent::Change(value) => {
            cx.default_global::<Fading>().previewing = true;
            apply_opacity(Some(value.end() as u8), cx);
        }
        SliderEvent::Release(value) => {
            cx.default_global::<Fading>().previewing = false;
            let settings = AppearanceSettings {
                opacity: value.end().round() as u8,
                ..current(cx)
            };
            let store = cx.default_global::<Fading>().store.clone();
            if let Some(store) = store {
                store_settings(settings, &store, cx);
            }
            apply_opacity(None, cx);
            cx.refresh_windows();
        }
    });
    let fading = cx.default_global::<Fading>();
    fading.slider = Some((floor, slider));
    fading._subscription = Some(subscription);
}

/// Fades the main window as the settings say, or to `preview` while the slider is held.
fn apply_opacity(preview: Option<u8>, cx: &mut App) {
    let Some(handle) = cx.try_global::<Fading>().and_then(|fading| fading.window) else {
        return;
    };
    // Deferred, as this can be called from inside an update of that very window.
    cx.defer(move |cx| {
        let settings = current(cx);
        let floor = readable_opacity_floor(&build_for(&settings));
        let _ = cx.update_window(handle, |_, window, _| {
            let percent = match preview {
                Some(chosen) => chosen.max(floor),
                None if settings.solid_in_use && window.is_window_active() => 100,
                None => settings.opacity.max(floor),
            };
            if let Some(native) = platform::native_handle(window) {
                platform::set_window_opacity(native, percent);
            }
        });
    });
}

/// Called for each new main window.
pub fn track_window_opacity<T: 'static>(
    store: Arc<Store>,
    window: &mut Window,
    cx: &mut Context<T>,
) {
    let handle = window.window_handle();
    let fading = cx.default_global::<Fading>();
    fading.window = Some(handle);
    fading.store = Some(store);
    cx.observe_window_activation(window, |_, _, cx| {
        if !cx.default_global::<Fading>().previewing {
            apply_opacity(None, cx);
        }
    })
    .detach();
    apply_opacity(None, cx);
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

/// Changes the look while the app runs: every window is drawn again with the new colors.
pub fn set_look(settings: AppearanceSettings, store: &Store, cx: &mut App) -> bool {
    if current(cx) == settings {
        return false;
    }
    store_settings(settings, store, cx);
    app_base::theme::set_active(build_for(&settings));
    crate::theme::apply(cx);
    refresh_opacity_slider(cx);
    apply_opacity(None, cx);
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
