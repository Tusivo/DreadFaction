//! The DreadFaction themes. The default is pure black for OLED panels, with soft off-white text so
//! nothing glares and a single muted accent. A light theme, a choice of accent colors and softer
//! surfaces are built from it, and can be changed while the app runs.

use std::sync::{Arc, LazyLock, RwLock};

use crate::appearance::{Accent, AppearanceSettings, Scheme};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub light: bool,
    pub background: u32,
    pub surface: u32,
    pub surface_raised: u32,
    pub row_hover: u32,
    pub popup: u32,
    pub popup_hover: u32,
    pub popup_nested: u32,
    pub popup_nested_hover: u32,
    pub reply_surface: u32,
    pub border: u32,
    pub border_strong: u32,
    pub foreground: u32,
    pub text_strong: u32,
    pub text_soft: u32,
    pub text_muted: u32,
    pub text_faint: u32,
    pub accent: u32,
    pub accent_text: u32,
    pub accent_soft: u32,
    pub accent_strong: u32,
    pub on_accent: u32,
    pub bubble_own: u32,
    pub bubble_other: u32,
    pub reaction_on_own: u32,
    pub mention_background: u32,
    pub mention_background_own: u32,
    pub own_meta: u32,
    pub own_read: u32,
    pub drop_background: u32,
    pub selection: u32,
    pub rule_own: u32,
    pub badge_muted: u32,
    pub toast_mention: u32,
    pub green: u32,
    pub red: u32,
    pub red_soft: u32,
    pub red_tint: u32,
    pub amber: u32,
    pub out_of_office: u32,
    pub close_button_hover: u32,
    pub close_button_pressed: u32,
    pub meeting_avatar: u32,
    pub bot_avatar: u32,
    pub avatar_palette: [u32; 6],
    pub code_surface: u32,
    pub code_header_border: u32,
    pub inline_code_fill: u32,
    pub inline_code_fill_own: u32,
    pub quote_fill: u32,
    pub inline_code_border: u32,
    pub code_frame: u32,
    pub table_header: u32,
}

pub const AMOLED: Palette = Palette {
    light: false,
    background: 0x000000,
    surface: 0x000000,
    surface_raised: 0x17171a,
    row_hover: 0x0e0e10,
    popup: 0x111113,
    popup_hover: 0x1e1e22,
    popup_nested: 0x19191c,
    popup_nested_hover: 0x26262b,
    reply_surface: 0x08080a,
    border: 0x1b1b1f,
    border_strong: 0x2f2f35,
    foreground: 0xdcdce1,
    text_strong: 0xcdcdd3,
    text_soft: 0xbfbfc6,
    text_muted: 0x92929b,
    text_faint: 0x767680,
    accent: 0x7f96c4,
    accent_text: 0x95abd6,
    accent_soft: 0xc2d0ed,
    accent_strong: 0x61759f,
    on_accent: 0x000000,
    bubble_own: 0x2a2a2e,
    bubble_other: 0x121214,
    reaction_on_own: 0x243049,
    mention_background: 0x171e2d,
    mention_background_own: 0x1b1b1f,
    own_meta: 0x9d9da6,
    own_read: 0xc2d0ed,
    drop_background: 0x7f96c414,
    selection: 0x7f96c459,
    rule_own: 0x34425f,
    badge_muted: 0x2f2f35,
    toast_mention: 0x0f1521,
    green: 0x62ad7b,
    red: 0xd46b6b,
    red_soft: 0xda8585,
    red_tint: 0xe3a6a6,
    amber: 0xcaa161,
    out_of_office: 0x9d4f93,
    close_button_hover: 0xae3a31,
    close_button_pressed: 0x93312a,
    meeting_avatar: 0x484a86,
    bot_avatar: 0x356d93,
    avatar_palette: [0x7d4a32, 0x3c5560, 0x713737, 0x45593a, 0x574468, 0x2c5a54],
    code_surface: 0xffffff08,
    code_header_border: 0xffffff0f,
    inline_code_fill: 0xffffff12,
    inline_code_fill_own: 0x00000052,
    quote_fill: 0xffffff0a,
    inline_code_border: 0xffffff17,
    code_frame: 0xffffff2e,
    table_header: 0xffffff0b,
};

pub const LIGHT: Palette = Palette {
    light: true,
    background: 0xffffff,
    surface: 0xf5f5f7,
    surface_raised: 0xebebef,
    row_hover: 0xf0f0f3,
    popup: 0xffffff,
    popup_hover: 0xededf1,
    popup_nested: 0xf7f7f9,
    popup_nested_hover: 0xe9e9ee,
    reply_surface: 0xf3f3f6,
    border: 0xe3e3e8,
    border_strong: 0xcbcbd2,
    foreground: 0x1f1f24,
    text_strong: 0x15151a,
    text_soft: 0x38383f,
    text_muted: 0x5a5a64,
    text_faint: 0x6f6f79,
    accent: 0x3a58a0,
    accent_text: 0x2e4a8c,
    accent_soft: 0x1f3a75,
    accent_strong: 0x2c4686,
    on_accent: 0xffffff,
    bubble_own: 0xdde5f7,
    bubble_other: 0xf0f0f4,
    reaction_on_own: 0xc9d6f2,
    mention_background: 0xe3eafa,
    mention_background_own: 0xc8d3ee,
    own_meta: 0x4d5670,
    own_read: 0x2e4a8c,
    drop_background: 0x3a58a014,
    selection: 0x3a58a040,
    rule_own: 0x9fb3de,
    badge_muted: 0xc4c4cc,
    toast_mention: 0xe9effc,
    green: 0x2a7d47,
    red: 0xc23b3b,
    red_soft: 0xb03030,
    red_tint: 0xa02828,
    amber: 0x9a6200,
    out_of_office: 0xa13d94,
    close_button_hover: 0xc42b1c,
    close_button_pressed: 0xa82418,
    meeting_avatar: 0x484a86,
    bot_avatar: 0x356d93,
    avatar_palette: [0x7d4a32, 0x3c5560, 0x713737, 0x45593a, 0x574468, 0x2c5a54],
    code_surface: 0x00000008,
    code_header_border: 0x0000000f,
    inline_code_fill: 0x00000012,
    inline_code_fill_own: 0xffffff99,
    quote_fill: 0x0000000a,
    inline_code_border: 0x00000017,
    code_frame: 0x0000002e,
    table_header: 0x0000000b,
};

/// The palette for these choices. The default choices give the original black theme unchanged.
pub fn build(scheme: Scheme, accent: Accent, soft: bool) -> Palette {
    let mut palette = match scheme {
        Scheme::Dark => AMOLED,
        Scheme::Light => LIGHT,
    };
    if soft {
        soften(&mut palette);
    }
    if accent != Accent::Blue {
        recolor(&mut palette, accent);
    }
    palette
}

pub fn build_for(settings: &AppearanceSettings) -> Palette {
    build(settings.scheme, settings.accent, settings.soft)
}

fn soften(palette: &mut Palette) {
    if palette.light {
        palette.background = 0xf3f3f6;
        palette.surface = 0xeaeaee;
        palette.surface_raised = 0xdedee4;
        palette.row_hover = 0xe8e8ec;
        palette.popup = 0xf8f8fa;
        palette.popup_hover = 0xe4e4ea;
        palette.popup_nested = 0xefeff3;
        palette.popup_nested_hover = 0xdcdce3;
        palette.reply_surface = 0xecedf1;
        palette.border = 0xd9d9e0;
        palette.border_strong = 0xc0c0c9;
        palette.bubble_other = 0xe6e6ec;
        palette.badge_muted = 0xbdbdc7;
        palette.text_faint = 0x666670;
    } else {
        palette.background = 0x121214;
        palette.surface = 0x161618;
        palette.surface_raised = 0x25252b;
        palette.row_hover = 0x1b1b1f;
        palette.popup = 0x1c1c20;
        palette.popup_hover = 0x2a2a30;
        palette.popup_nested = 0x24242a;
        palette.popup_nested_hover = 0x30303a;
        palette.reply_surface = 0x17171a;
        palette.border = 0x2a2a30;
        palette.border_strong = 0x3d3d45;
        palette.bubble_other = 0x1c1c20;
        palette.bubble_own = 0x2d2d33;
        palette.text_soft = 0xcacad1;
        palette.foreground = 0xe4e4e9;
        palette.badge_muted = 0x3d3d45;
        palette.text_faint = 0x8a8a94;
        palette.text_muted = 0x9d9da6;
    }
}

fn mix(base: u32, over: u32, amount: f64) -> u32 {
    let channel = |shift: u32| {
        let from = f64::from((base >> shift) & 0xff);
        let to = f64::from((over >> shift) & 0xff);
        ((from + (to - from) * amount).round() as u32).min(255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

fn with_alpha(color: u32, alpha: u32) -> u32 {
    (color << 8) | alpha
}

fn hue_of(accent: Accent) -> (f64, f64) {
    match accent {
        Accent::Blue => (220., 1.),
        Accent::Violet => (265., 1.),
        Accent::Pink => (325., 1.),
        Accent::Red => (4., 1.),
        Accent::Orange => (26., 1.),
        Accent::Green => (140., 0.8),
        Accent::Teal => (176., 0.9),
        Accent::Gray => (230., 0.08),
    }
}

fn hsl(hue: f64, saturation: f64, lightness: f64) -> u32 {
    let chroma = (1. - (2. * lightness - 1.).abs()) * saturation;
    let sector = (hue / 60.) % 6.;
    let second = chroma * (1. - (sector % 2. - 1.).abs());
    let (red, green, blue) = match sector as u32 {
        0 => (chroma, second, 0.),
        1 => (second, chroma, 0.),
        2 => (0., chroma, second),
        3 => (0., second, chroma),
        4 => (second, 0., chroma),
        _ => (chroma, 0., second),
    };
    let offset = lightness - chroma / 2.;
    let byte = |value: f64| ((value + offset) * 255.).round().clamp(0., 255.) as u32;
    (byte(red) << 16) | (byte(green) << 8) | byte(blue)
}

fn channel(hex: u32, shift: u32) -> f64 {
    let value = f64::from((hex >> shift) & 0xff) / 255.;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(hex: u32) -> f64 {
    0.2126 * channel(hex, 16) + 0.7152 * channel(hex, 8) + 0.0722 * channel(hex, 0)
}

pub fn contrast(first: u32, second: u32) -> f64 {
    let (first, second) = (luminance(first), luminance(second));
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

/// The lightest (dark theme) or darkest (light theme) shade of the hue that still reads on `ground`.
fn readable(hue: f64, saturation: f64, start: f64, light: bool, ground: u32, minimum: f64) -> u32 {
    let mut lightness = start;
    for _ in 0..40 {
        let shade = hsl(hue, saturation, lightness);
        if contrast(shade, ground) >= minimum {
            return shade;
        }
        lightness += if light { -0.02 } else { 0.02 };
    }
    hsl(hue, saturation, lightness.clamp(0., 1.))
}

fn recolor(palette: &mut Palette, accent: Accent) {
    let (hue, tone) = hue_of(accent);
    let light = palette.light;
    let ground = palette.background;
    if light {
        palette.accent = readable(hue, 0.5 * tone, 0.42, true, 0xffffff, 4.8);
        palette.accent_text = readable(hue, 0.55 * tone, 0.38, true, ground, 6.8);
        palette.accent_soft = readable(hue, 0.58 * tone, 0.28, true, ground, 8.);
        palette.accent_strong = readable(hue, 0.55 * tone, 0.32, true, 0xffffff, 6.);
        palette.on_accent = 0xffffff;
        palette.bubble_own = mix(ground, palette.accent, 0.16);
        palette.mention_background = mix(ground, palette.accent, 0.13);
        palette.mention_background_own = mix(palette.bubble_own, palette.accent, 0.2);
        palette.reaction_on_own = mix(ground, palette.accent, 0.26);
        palette.rule_own = mix(ground, palette.accent, 0.45);
        palette.toast_mention = mix(palette.popup, palette.accent, 0.1);
        palette.own_read = palette.accent_text;
        palette.own_meta = mix(0x4d5670, palette.accent_text, 0.35);
        palette.selection = with_alpha(palette.accent, 0x40);
    } else {
        palette.accent = hsl(hue, 0.36 * tone, 0.64);
        palette.accent_text = readable(hue, 0.45 * tone, 0.72, false, ground, 7.);
        palette.accent_soft = hsl(hue, 0.55 * tone, 0.86);
        palette.accent_strong = hsl(hue, 0.30 * tone, 0.48);
        palette.on_accent = 0x000000;
        palette.mention_background = mix(ground, palette.accent, 0.17);
        palette.reaction_on_own = mix(ground, palette.accent, 0.28);
        palette.rule_own = mix(ground, palette.accent, 0.38);
        palette.toast_mention = mix(palette.popup, palette.accent, 0.08);
        palette.own_read = palette.accent_soft;
        palette.selection = with_alpha(palette.accent, 0x59);
    }
    palette.drop_background = with_alpha(palette.accent, 0x14);
}

static ACTIVE: LazyLock<RwLock<Arc<Palette>>> = LazyLock::new(|| RwLock::new(Arc::new(AMOLED)));

/// The palette in use. Colors are read from it each time something is drawn, so a change shows on
/// the next frame.
pub fn active_palette() -> Arc<Palette> {
    ACTIVE.read().map_or_else(
        |poisoned| poisoned.into_inner().clone(),
        |active| active.clone(),
    )
}

pub fn set_active(palette: Palette) {
    let next = Arc::new(palette);
    match ACTIVE.write() {
        Ok(mut active) => *active = next,
        Err(poisoned) => *poisoned.into_inner() = next,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checked(palette: &Palette, label: &str) {
        let grounds = [
            palette.background,
            palette.surface,
            palette.reply_surface,
            palette.row_hover,
            palette.surface_raised,
            palette.popup,
            palette.bubble_other,
            palette.bubble_own,
        ];
        let checks = [
            ("foreground", palette.foreground, 7.),
            ("text_soft", palette.text_soft, 7.),
            ("text_muted", palette.text_muted, 4.5),
            ("text_faint", palette.text_faint, 3.),
            ("accent_text", palette.accent_text, 4.5),
        ];
        for (name, text, minimum) in checks {
            for ground in grounds {
                let ratio = contrast(text, ground);
                assert!(
                    ratio >= minimum,
                    "{label}: {name} #{text:06x} on #{ground:06x} is {ratio:.2}"
                );
            }
        }
        assert!(
            contrast(palette.on_accent, palette.accent) >= 4.5,
            "{label}: text on the accent is {:.2}",
            contrast(palette.on_accent, palette.accent)
        );
        assert!(
            contrast(palette.own_meta, palette.bubble_own) >= 4.5,
            "{label}: own meta is {:.2}",
            contrast(palette.own_meta, palette.bubble_own)
        );
    }

    #[test]
    fn the_window_and_its_panels_are_pure_black() {
        assert_eq!(AMOLED.background, 0x000000);
        assert_eq!(AMOLED.surface, 0x000000);
    }

    #[test]
    fn the_default_choices_keep_the_original_theme() {
        assert_eq!(build(Scheme::Dark, Accent::Blue, false), AMOLED);
        assert_eq!(build(Scheme::Light, Accent::Blue, false), LIGHT);
    }

    #[test]
    fn text_stays_readable_without_glaring() {
        checked(&AMOLED, "black");
        assert!(contrast(AMOLED.foreground, AMOLED.background) < 16.);
    }

    #[test]
    fn every_combination_of_scheme_accent_and_softness_stays_readable() {
        for scheme in Scheme::ALL {
            for accent in Accent::ALL {
                for soft in [false, true] {
                    let label = format!("{scheme:?} {accent:?} soft {soft}");
                    checked(&build(scheme, accent, soft), &label);
                }
            }
        }
    }

    #[test]
    fn a_light_palette_is_light_and_a_dark_one_is_not() {
        assert!(build(Scheme::Light, Accent::Teal, true).light);
        assert!(!build(Scheme::Dark, Accent::Teal, true).light);
        assert!(contrast(LIGHT.background, LIGHT.foreground) > 12.);
    }
}
