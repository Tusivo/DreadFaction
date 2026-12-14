//! The one DreadFaction theme: pure black for OLED panels, soft off-white text so nothing
//! glares, and a single muted accent.

#[derive(Debug, PartialEq, Eq)]
pub struct Palette {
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
    bubble_own: 0x141b29,
    bubble_other: 0x121214,
    reaction_on_own: 0x243049,
    mention_background: 0x171e2d,
    mention_background_own: 0x0e1420,
    own_meta: 0x8f9bb4,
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

pub fn active_palette() -> &'static Palette {
    &AMOLED
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn contrast(first: u32, second: u32) -> f64 {
        let (first, second) = (luminance(first), luminance(second));
        (first.max(second) + 0.05) / (first.min(second) + 0.05)
    }

    #[test]
    fn the_window_and_its_panels_are_pure_black() {
        assert_eq!(AMOLED.background, 0x000000);
        assert_eq!(AMOLED.surface, 0x000000);
    }

    #[test]
    fn text_stays_readable_without_glaring() {
        let palette = &AMOLED;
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
                    "{name} #{text:06x} on #{ground:06x} is {ratio:.2}"
                );
            }
        }
        assert!(contrast(palette.foreground, palette.background) < 16.);
        assert!(contrast(palette.on_accent, palette.accent) >= 4.5);
        assert!(contrast(palette.own_meta, palette.bubble_own) >= 4.5);
    }
}
