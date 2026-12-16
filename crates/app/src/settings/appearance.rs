use gpui_kit::component::slider::Slider;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::rows::{
    Choice, ROW_INSET, caption, control_row, radio, select_with_width, titled, toggle_row,
};
use crate::active_appearance;
use crate::active_locale;
use crate::app_state::AppState;
use crate::appearance::{Accent, AppIcon, AppearanceSettings, Preset, Scheme};
use crate::i18n::tr;
use crate::theme;
use crate::views::title_bar::app_icon_image;
use app_base::ui_locale::LocalePreference;

const TILE_WIDTH: f32 = 168.;
const TILE_PADDING: f32 = 8.;
const TILE_GAP: f32 = 12.;
const TILE_RADIUS: f32 = 12.;
const PREVIEW_HEIGHT: f32 = 96.;
const PREVIEW_RADIUS: f32 = TILE_RADIUS - TILE_PADDING;
const PREVIEW_ICON_SIZE: f32 = 48.;
const LANGUAGE_SELECT_WIDTH: f32 = 240.;
const SWATCH_SIZE: f32 = 32.;

fn language_label(pref: LocalePreference) -> String {
    match pref {
        LocalePreference::Auto => tr("settings.appearance.language.follow_system"),
        LocalePreference::Fixed(code) => app_base::ui_locale::native_name(code),
    }
}
fn app_icon_detail() -> String {
    #[cfg(windows)]
    {
        tr("settings.appearance.app_icon_detail_windows")
    }
    #[cfg(not(windows))]
    {
        tr("settings.appearance.app_icon_detail")
    }
}

pub fn render(app: &Entity<AppState>, cx: &App) -> Div {
    let current = active_appearance::current(cx);
    let locale_pref = active_locale::current_preference(cx);
    let mut preferences = vec![LocalePreference::Auto];
    preferences.extend(
        app_base::ui_locale::available_locales()
            .iter()
            .copied()
            .map(LocalePreference::Fixed),
    );
    let language_choices = preferences
        .into_iter()
        .map(|pref| {
            let app = app.clone();
            Choice::new(language_label(pref), pref == locale_pref, move |cx| {
                let store = app.read(cx).store.clone();
                active_locale::set_preference(pref, &store, cx);
            })
        })
        .collect();
    let icon_tiles = AppIcon::ALL.into_iter().map(|icon| {
        let app = app.clone();
        tile(
            SharedString::from(format!("settings-app-icon-{}", icon.key())),
            icon.label(),
            icon == current.app_icon,
            icon_preview(icon),
        )
        .on_click(move |_, _, cx| {
            let store = app.read(cx).store.clone();
            active_appearance::set_app_icon(icon, &store, cx);
            #[cfg(target_os = "linux")]
            if !app.read(cx).mode.demo {
                active_appearance::show_app_icon_on_desktop(cx);
            }
        })
    });
    let scheme_tiles = Scheme::ALL.into_iter().map(|scheme| {
        let app = app.clone();
        tile(
            SharedString::from(format!("settings-scheme-{}", scheme.key())),
            scheme.label(),
            scheme == current.scheme,
            preview_of(&AppearanceSettings { scheme, ..current }),
        )
        .on_click(move |_, _, cx| {
            let store = app.read(cx).store.clone();
            let now = active_appearance::current(cx);
            active_appearance::set_look(AppearanceSettings { scheme, ..now }, &store, cx);
        })
    });
    let preset_tiles = Preset::ALL.into_iter().map(|preset| {
        let app = app.clone();
        tile(
            SharedString::from(format!("settings-preset-{}", preset.key())),
            preset.label(),
            preset == current.preset,
            preview_of(&AppearanceSettings { preset, ..current }),
        )
        .on_click(move |_, _, cx| {
            let store = app.read(cx).store.clone();
            let now = active_appearance::current(cx);
            active_appearance::set_look(AppearanceSettings { preset, ..now }, &store, cx);
        })
    });
    let accent_swatches = Accent::ALL.into_iter().map(|accent| {
        let app = app.clone();
        swatch(
            SharedString::from(format!("settings-accent-{}", accent.key())),
            accent,
            theme::color(app_base::theme::build(current.scheme, accent, current.soft).accent),
            accent == current.accent,
        )
        .on_click(move |_, _, cx| {
            let store = app.read(cx).store.clone();
            let now = active_appearance::current(cx);
            active_appearance::set_look(AppearanceSettings { accent, ..now }, &store, cx);
        })
    });
    let softer = {
        let app = app.clone();
        toggle_row(
            "settings-soft-surfaces",
            tr("settings.appearance.soft_surfaces"),
            tr("settings.appearance.soft_surfaces_detail"),
            theme::text_muted(),
            current.soft,
        )
        .on_click(move |_, _, cx| {
            let store = app.read(cx).store.clone();
            let now = active_appearance::current(cx);
            active_appearance::set_look(
                AppearanceSettings {
                    soft: !now.soft,
                    ..now
                },
                &store,
                cx,
            );
        })
    };
    let look_toggles = [
        (
            "settings-varied-initials",
            "settings.appearance.varied_initials",
            current.varied_initials,
            (|now: AppearanceSettings| AppearanceSettings {
                varied_initials: !now.varied_initials,
                ..now
            }) as fn(AppearanceSettings) -> AppearanceSettings,
        ),
        (
            "settings-flat-chat-list",
            "settings.appearance.flat_chat_list",
            current.flat_chat_list,
            |now| AppearanceSettings {
                flat_chat_list: !now.flat_chat_list,
                ..now
            },
        ),
        (
            "settings-square-bubbles",
            "settings.appearance.square_bubbles",
            current.square_bubbles,
            |now| AppearanceSettings {
                square_bubbles: !now.square_bubbles,
                ..now
            },
        ),
    ]
    .map(|(id, key, on, flip)| {
        let app = app.clone();
        toggle_row(
            id,
            tr(key),
            tr(&format!("{key}_detail")),
            theme::text_muted(),
            on,
        )
        .on_click(move |_, _, cx| {
            let store = app.read(cx).store.clone();
            let now = active_appearance::current(cx);
            active_appearance::set_look(flip(now), &store, cx);
        })
    });
    v_flex()
        .w_full()
        .child(caption(&tr("settings.caption.language")))
        .child(control_row(
            &tr("settings.appearance.language.title"),
            &tr("settings.appearance.language.detail"),
            select_with_width(
                "settings-language",
                language_label(locale_pref),
                LANGUAGE_SELECT_WIDTH,
                false,
                language_choices,
            ),
        ))
        .child(caption(tr("settings.caption.theme")))
        // Four tiles to a row, so the eight themes make two even rows.
        .child(
            choice_group(
                tr("settings.appearance.preset"),
                tr("settings.appearance.preset_detail"),
                preset_tiles,
            )
            .max_w(px(4. * TILE_WIDTH + 3. * TILE_GAP + 2. * ROW_INSET)),
        )
        // A theme that has no light version stays dark, so the choice would do nothing.
        .when(current.preset.has_light(), |page| {
            page.child(choice_group(
                tr("settings.appearance.scheme"),
                tr("settings.appearance.scheme_detail"),
                scheme_tiles,
            ))
        })
        // The ready-made themes bring their own accent and surfaces.
        .when(current.preset == Preset::Standard, |page| {
            page.child(choice_group(
                tr("settings.appearance.accent"),
                tr("settings.appearance.accent_detail"),
                accent_swatches,
            ))
            .child(softer)
        })
        .children(look_toggles)
        .children(opacity_rows(app, &current, cx))
        .child(caption(tr("settings.caption.regional_format")))
        .children(super::regional::rows(app, cx))
        .child(caption(tr("settings.caption.app_icon")))
        .child(choice_group(
            tr("settings.appearance.app_icon"),
            app_icon_detail(),
            icon_tiles,
        ))
}

/// The see-through slider with its current value, and whether the window turns solid in use.
fn opacity_rows(app: &Entity<AppState>, current: &AppearanceSettings, cx: &App) -> Vec<AnyElement> {
    let Some(slider) = active_appearance::opacity_slider(cx) else {
        return Vec::new();
    };
    let floor = app_base::theme::readable_opacity_floor(&app_base::theme::build_for(current));
    let shown = current.opacity.max(floor);
    let detail = tr("settings.appearance.opacity_detail").replace("{floor}", &floor.to_string());
    let title = format!("{}: {shown}%", tr("settings.appearance.opacity"));
    let row = control_row(
        &title,
        &detail,
        div()
            .w(px(LANGUAGE_SELECT_WIDTH))
            .child(Slider::new(&slider)),
    );
    let solid = {
        let app = app.clone();
        toggle_row(
            "settings-solid-in-use",
            tr("settings.appearance.solid_in_use"),
            tr("settings.appearance.solid_in_use_detail"),
            theme::text_muted(),
            current.solid_in_use,
        )
        .on_click(move |_, _, cx| {
            let store = app.read(cx).store.clone();
            let now = active_appearance::current(cx);
            let next = AppearanceSettings {
                solid_in_use: !now.solid_in_use,
                ..now
            };
            active_appearance::set_look(next, &store, cx);
        })
    };
    vec![row.into_any_element(), solid.into_any_element()]
}

fn choice_group(
    title: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    tiles: impl Iterator<Item = Stateful<Div>>,
) -> Div {
    v_flex()
        .w_full()
        .px(px(ROW_INSET))
        .py(px(12.))
        .gap(px(12.))
        .child(titled(title, detail, theme::text_muted()))
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap(px(TILE_GAP))
                .children(tiles),
        )
}

fn tile(id: SharedString, label: &'static str, selected: bool, preview: Div) -> Stateful<Div> {
    v_flex()
        .id(id)
        .w(px(TILE_WIDTH))
        .flex_none()
        .p(px(TILE_PADDING))
        .gap(px(TILE_PADDING))
        .rounded(px(TILE_RADIUS))
        .bg(theme::surface_raised())
        .cursor_pointer()
        .hover(|tile| tile.bg(theme::popup_hover()))
        .child(preview)
        .child(
            h_flex()
                .w_full()
                .px(px(TILE_PADDING / 2.))
                .pb(px(TILE_PADDING / 2.))
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .text_color(theme::text())
                        .child(label),
                )
                .child(radio(selected)),
        )
}

fn preview_frame(background: Hsla) -> Div {
    div()
        .w_full()
        .h(px(PREVIEW_HEIGHT))
        .rounded(px(PREVIEW_RADIUS))
        .overflow_hidden()
        .bg(background)
}

/// A small picture of the theme these settings would give.
fn preview_of(settings: &AppearanceSettings) -> Div {
    let palette = app_base::theme::build_for(settings);
    preview_frame(theme::color(palette.background))
        .flex()
        .gap(px(6.))
        .p(px(8.))
        .child(
            div()
                .w(px(36.))
                .h_full()
                .rounded(px(4.))
                .bg(theme::color(palette.sidebar)),
        )
        .child(
            v_flex()
                .flex_1()
                .gap(px(6.))
                .child(
                    div()
                        .h(px(14.))
                        .w(px(64.))
                        .rounded(px(7.))
                        .bg(theme::color(palette.bubble_other)),
                )
                .child(
                    div()
                        .h(px(14.))
                        .w(px(52.))
                        .ml_auto()
                        .rounded(px(7.))
                        .bg(theme::color(palette.bubble_own)),
                )
                .child(
                    div()
                        .h(px(8.))
                        .w(px(34.))
                        .rounded(px(4.))
                        .bg(theme::color(palette.accent)),
                ),
        )
}

fn swatch(id: SharedString, accent: Accent, fill: Hsla, selected: bool) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(SWATCH_SIZE))
        .flex_none()
        .rounded(px(SWATCH_SIZE / 2.))
        .border_2()
        .border_color(if selected {
            theme::text()
        } else {
            theme::surface_raised()
        })
        .p(px(2.))
        .cursor_pointer()
        .tooltip(move |window, cx| {
            gpui_kit::component::tooltip::Tooltip::new(accent.label()).build(window, cx)
        })
        .child(div().size_full().rounded(px(SWATCH_SIZE / 2.)).bg(fill))
}

fn icon_preview(icon: AppIcon) -> Div {
    preview_frame(theme::background())
        .flex()
        .items_center()
        .justify_center()
        .child(img(app_icon_image(icon)).size(px(PREVIEW_ICON_SIZE)))
}
