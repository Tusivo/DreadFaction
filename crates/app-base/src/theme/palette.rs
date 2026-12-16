//! The DreadFaction themes. The default is pure black for OLED panels, with soft off-white text so
//! nothing glares and a single muted accent. A light theme, a choice of accent colors and softer
//! surfaces are built from it, and can be changed while the app runs.

use std::sync::{Arc, LazyLock, RwLock};

use crate::appearance::{Accent, AppearanceSettings, Preset, Scheme};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub light: bool,
    pub background: u32,
    pub surface: u32,
    pub surface_raised: u32,
    /// The chat list on the left, a step apart from the message pane beside it.
    pub sidebar: u32,
    pub sidebar_hover: u32,
    pub sidebar_selected: u32,
    /// The one color behind initials when they are not varied.
    pub initials: u32,
    pub varied_initials: bool,
    pub square_bubbles: bool,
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
    sidebar: 0x111114,
    sidebar_hover: 0x1b1b1f,
    sidebar_selected: 0x202026,
    initials: 0x2a3650,
    varied_initials: false,
    square_bubbles: false,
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
    surface: 0xffffff,
    surface_raised: 0xebebef,
    sidebar: 0xeeeef2,
    sidebar_hover: 0xe3e3e9,
    sidebar_selected: 0xffffff,
    initials: 0xc9d6f2,
    varied_initials: false,
    square_bubbles: false,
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
    let mut palette = if settings.preset == Preset::Standard {
        build(settings.scheme, settings.accent, settings.soft)
    } else {
        let light = settings.scheme == Scheme::Light && settings.preset.has_light();
        preset_palette(settings.preset, light)
    };
    palette.initials = initials_color(&palette);
    palette.varied_initials = settings.varied_initials;
    palette.square_bubbles = settings.square_bubbles;
    if settings.flat_chat_list {
        palette.sidebar = palette.surface;
        palette.sidebar_hover = palette.row_hover;
        palette.sidebar_selected = palette.surface_raised;
    }
    palette
}

/// The lowest opacity, in percent, at which this palette can still be read through a see-through
/// window, whatever is behind it. The worst cases are a plain white and a plain black backdrop:
/// text must stay clear of its own background on both, and the backdrop itself must stay faint
/// enough that writing behind the window does not compete with the writing in it.
pub fn readable_opacity_floor(palette: &Palette) -> u8 {
    (60..100)
        .step_by(5)
        .find(|percent| readable_at(palette, f64::from(*percent) / 100.))
        .unwrap_or(100)
}

/// Text against its background, as contrast ratios.
const SEEN_THROUGH_TEXT: f64 = 7.;
const SEEN_THROUGH_MUTED: f64 = 3.;
/// Black against white behind the window, as it shows through the background.
const SEEN_THROUGH_GHOST: f64 = 1.6;

fn readable_at(palette: &Palette, opacity: f64) -> bool {
    const BLACK: u32 = 0x000000;
    const WHITE: u32 = 0xffffff;
    let seen = |color: u32, behind: u32| mix(behind, color, opacity);
    [palette.surface, palette.sidebar]
        .into_iter()
        .all(|ground| {
            contrast(seen(ground, WHITE), seen(ground, BLACK)) <= SEEN_THROUGH_GHOST
                && [BLACK, WHITE].into_iter().all(|behind| {
                    let ground = seen(ground, behind);
                    contrast(seen(palette.foreground, behind), ground) >= SEEN_THROUGH_TEXT
                        && contrast(seen(palette.text_muted, behind), ground) >= SEEN_THROUGH_MUTED
                })
        })
}

/// The accent, muted into the background far enough that the initials stay readable on it.
fn initials_color(palette: &Palette) -> u32 {
    let amount = if palette.light { 0.25 } else { 0.3 };
    mix(palette.background, palette.accent, amount)
}

/// The colors a ready-made theme is made of: the message pane, the chat list beside it, the
/// raised rows, three text strengths, the accent and the signal colors. Values come from each
/// theme's own published palette, with the dimmest text nudged where it was too faint to read.
struct Colors {
    base: u32,
    sidebar: u32,
    raised: u32,
    text: u32,
    soft: u32,
    muted: u32,
    faint: u32,
    accent: u32,
    green: u32,
    red: u32,
    amber: u32,
}

fn colors_of(preset: Preset, light: bool) -> Colors {
    let c = |base, sidebar, raised, text, soft, muted, faint, accent, green, red, amber| Colors {
        base,
        sidebar,
        raised,
        text,
        soft,
        muted,
        faint,
        accent,
        green,
        red,
        amber,
    };
    match (preset, light) {
        (Preset::Catppuccin, false) => c(
            0x1e1e2e, 0x181825, 0x313244, 0xcdd6f4, 0xbac2de, 0xa6adc8, 0x8087a2, 0x89b4fa,
            0xa6e3a1, 0xf38ba8, 0xf9e2af,
        ),
        (Preset::Catppuccin, true) => c(
            0xeff1f5, 0xe6e9ef, 0xdce0e8, 0x383b53, 0x414459, 0x555870, 0x666a80, 0x1a56d0,
            0x40a02b, 0xd20f39, 0xdf8e1d,
        ),
        (Preset::TokyoNight, _) => c(
            0x1a1b26, 0x16161e, 0x292e42, 0xc0caf5, 0xb5bddc, 0x9aa5ce, 0x737aa2, 0x7aa2f7,
            0x9ece6a, 0xf7768e, 0xe0af68,
        ),
        (Preset::RosePine, false) => c(
            0x191724, 0x1f1d2e, 0x26233a, 0xe0def4, 0xcfcce6, 0x9491ad, 0x7d7996, 0xc4a7e7,
            0x9ccfd8, 0xeb6f92, 0xf6c177,
        ),
        (Preset::RosePine, true) => c(
            0xfaf4ed, 0xf2e9e1, 0xe4dcd7, 0x3b3756, 0x444060, 0x625e7c, 0x6f6b88, 0x68587a,
            0x286983, 0xb4637a, 0xea9d34,
        ),
        (Preset::Nord, _) => c(
            0x2e3440, 0x272c36, 0x3b4252, 0xeceff4, 0xd8dee9, 0xa8b2c4, 0x8693ab, 0x88c0d0,
            0xa3be8c, 0xbf616a, 0xebcb8b,
        ),
        (Preset::Synthwave, _) => c(
            0x262335, 0x241b2f, 0x34294f, 0xffffff, 0xf2eef8, 0xb9b3d9, 0x9a9fc4, 0xff7edb,
            0x72f1b8, 0xfe4450, 0xfede5d,
        ),
        (Preset::Gruvbox, false) => c(
            0x282828, 0x1d2021, 0x3c3836, 0xfbf1c7, 0xe4d5b0, 0xbdae93, 0x928374, 0xfe8019,
            0xb8bb26, 0xfb4934, 0xfabd2f,
        ),
        (Preset::Gruvbox, true) => c(
            0xfbf1c7, 0xf2e5bc, 0xebdbb2, 0x32302f, 0x3c3836, 0x504945, 0x665c54, 0x8f3200,
            0x79740e, 0x9d0006, 0xb57614,
        ),
        (Preset::Dracula, _) | (Preset::Standard, _) => c(
            0x282a36, 0x21222c, 0x44475a, 0xf8f8f2, 0xe2e2dc, 0xb7bbd3, 0x959cc0, 0xc9a7f9,
            0x50fa7b, 0xff5555, 0xffb86c,
        ),
    }
}

pub fn preset_palette(preset: Preset, light: bool) -> Palette {
    let colors = colors_of(preset, light);
    let mut p = if light { LIGHT } else { AMOLED };
    let (base, text, accent) = (colors.base, colors.text, colors.accent);
    p.background = base;
    p.surface = base;
    p.surface_raised = colors.raised;
    p.sidebar = colors.sidebar;
    p.sidebar_hover = mix(colors.sidebar, text, 0.07);
    p.sidebar_selected = colors.raised;
    p.row_hover = mix(base, text, 0.05);
    p.popup = colors.sidebar;
    p.popup_hover = colors.raised;
    p.popup_nested = mix(colors.sidebar, colors.raised, 0.5);
    p.popup_nested_hover = colors.raised;
    p.reply_surface = colors.sidebar;
    p.border = mix(base, text, 0.1);
    p.border_strong = mix(base, text, 0.2);
    p.foreground = text;
    p.text_strong = text;
    p.text_soft = colors.soft;
    p.text_muted = colors.muted;
    p.text_faint = colors.faint;
    p.accent = accent;
    p.accent_text = accent;
    p.accent_soft = mix(accent, text, 0.4);
    p.accent_strong = mix(accent, base, 0.3);
    p.on_accent = base;
    p.bubble_own = mix(base, accent, 0.12);
    p.bubble_other = colors.sidebar;
    p.reaction_on_own = mix(base, accent, 0.3);
    p.mention_background = mix(base, accent, 0.12);
    p.mention_background_own = mix(base, accent, 0.18);
    p.own_meta = colors.soft;
    p.own_read = p.accent_soft;
    p.drop_background = with_alpha(accent, 0x14);
    p.selection = with_alpha(accent, 0x59);
    p.rule_own = mix(base, accent, 0.45);
    p.badge_muted = p.border_strong;
    p.toast_mention = mix(base, accent, 0.08);
    p.green = colors.green;
    p.red = colors.red;
    p.red_soft = mix(colors.red, text, 0.25);
    p.red_tint = mix(colors.red, text, 0.4);
    p.amber = colors.amber;
    p.initials = initials_color(&p);
    if preset == Preset::Synthwave {
        neon(&mut p);
    }
    p
}

/// Synthwave is the loud one: a second and third neon color beside the pink, so links, your own
/// messages, mentions and outlines glow instead of sharing one accent.
fn neon(p: &mut Palette) {
    const CYAN: u32 = 0x36f9f6;
    const YELLOW: u32 = 0xfede5d;
    const PURPLE: u32 = 0x614d85;
    p.accent_text = CYAN;
    p.accent_soft = CYAN;
    p.own_read = CYAN;
    p.bubble_own = mix(p.background, p.accent, 0.2);
    p.bubble_other = mix(p.background, PURPLE, 0.45);
    p.rule_own = CYAN;
    p.border = mix(p.background, PURPLE, 0.6);
    p.border_strong = PURPLE;
    p.mention_background = mix(p.background, YELLOW, 0.14);
    p.mention_background_own = mix(p.background, YELLOW, 0.2);
    p.toast_mention = mix(p.background, YELLOW, 0.1);
}

fn soften(palette: &mut Palette) {
    if palette.light {
        palette.background = 0xf3f3f6;
        palette.surface = 0xeaeaee;
        palette.surface_raised = 0xdedee4;
        palette.sidebar = 0xdcdce2;
        palette.sidebar_hover = 0xd3d3da;
        palette.sidebar_selected = 0xf3f3f6;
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
        palette.sidebar = 0x1e1e22;
        palette.sidebar_hover = 0x28282d;
        palette.sidebar_selected = 0x2c2c33;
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
            palette.sidebar,
            palette.sidebar_hover,
            palette.sidebar_selected,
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
    fn the_chat_list_stands_apart_from_the_message_pane() {
        assert_eq!(AMOLED.surface, 0x000000);
        assert_eq!(LIGHT.surface, 0xffffff);
        for scheme in Scheme::ALL {
            for soft in [false, true] {
                let palette = build(scheme, Accent::Blue, soft);
                assert_ne!(palette.sidebar, palette.surface, "{scheme:?} soft {soft}");
                assert!(
                    contrast(palette.sidebar, palette.surface) >= 1.05,
                    "{scheme:?} soft {soft}: {:.3}",
                    contrast(palette.sidebar, palette.surface)
                );
                assert_ne!(palette.sidebar_hover, palette.sidebar);
            }
        }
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
    fn every_theme_stays_readable_and_keeps_its_chat_list_apart() {
        for preset in Preset::ALL.into_iter().filter(|p| *p != Preset::Standard) {
            for light in [false, true] {
                let palette = preset_palette(preset, light && preset.has_light());
                let label = format!("{preset:?} light {light}");
                checked(&palette, &label);
                assert!(
                    contrast(palette.sidebar, palette.surface) >= 1.05,
                    "{label}: chat list {:.3}",
                    contrast(palette.sidebar, palette.surface)
                );
            }
        }
    }

    #[test]
    fn initials_are_readable_on_their_one_color_in_every_look() {
        for preset in Preset::ALL {
            for scheme in [Scheme::Dark, Scheme::Light] {
                for accent in Accent::ALL {
                    for soft in [false, true] {
                        let palette = build_for(&AppearanceSettings {
                            preset,
                            scheme,
                            accent,
                            soft,
                            ..AppearanceSettings::default()
                        });
                        let ratio = contrast(palette.foreground, palette.initials);
                        assert!(ratio >= 4.5, "{preset:?} {scheme:?} {accent:?} {ratio:.2}");
                    }
                }
            }
        }
    }

    #[test]
    fn every_look_can_be_faded_a_little_and_stays_readable_at_its_floor() {
        for preset in Preset::ALL {
            for scheme in [Scheme::Dark, Scheme::Light] {
                let palette = build_for(&AppearanceSettings {
                    preset,
                    scheme,
                    ..AppearanceSettings::default()
                });
                let floor = readable_opacity_floor(&palette);
                assert!((60..=95).contains(&floor), "{preset:?} {scheme:?} {floor}");
                assert!(readable_at(&palette, f64::from(floor) / 100.));
                assert!(!readable_at(&palette, 0.3), "{preset:?} {scheme:?}");
            }
        }
    }

    #[test]
    fn a_flat_chat_list_matches_the_message_pane() {
        let palette = build_for(&AppearanceSettings {
            flat_chat_list: true,
            ..AppearanceSettings::default()
        });
        assert_eq!(palette.sidebar, palette.surface);
    }

    #[test]
    fn a_theme_only_goes_light_when_it_has_a_light_version() {
        let mut settings = AppearanceSettings {
            scheme: Scheme::Light,
            preset: Preset::Nord,
            ..AppearanceSettings::default()
        };
        assert!(!build_for(&settings).light);
        settings.preset = Preset::Catppuccin;
        assert!(build_for(&settings).light);
        settings.scheme = Scheme::Dark;
        assert!(!build_for(&settings).light);
        settings.preset = Preset::Standard;
        assert_eq!(build_for(&settings).background, AMOLED.background);
    }

    #[test]
    fn a_light_palette_is_light_and_a_dark_one_is_not() {
        assert!(build(Scheme::Light, Accent::Teal, true).light);
        assert!(!build(Scheme::Dark, Accent::Teal, true).light);
        assert!(contrast(LIGHT.background, LIGHT.foreground) > 12.);
    }
}
