use store::Store;

const META_KEY: &str = "appearance.settings";
const APP_ICON_KEY: &str = "app_icon";
const ZOOM_KEY: &str = "zoom";
const SCHEME_KEY: &str = "scheme";
const ACCENT_KEY: &str = "accent";
const SOFT_KEY: &str = "soft";
const PRESET_KEY: &str = "preset";
const VARIED_INITIALS_KEY: &str = "varied_initials";
const FLAT_LIST_KEY: &str = "flat_chat_list";
const SQUARE_BUBBLES_KEY: &str = "square_bubbles";
const OPACITY_KEY: &str = "opacity";
const SOLID_IN_USE_KEY: &str = "solid_in_use";
pub const ZOOM_STEPS: [f32; 14] = [
    0.5, 0.67, 0.75, 0.8, 0.9, 1., 1.1, 1.25, 1.5, 1.75, 2., 2.5, 3., 4.,
];
pub const DEFAULT_ZOOM: f32 = 1.;
const DREADFACTION_ICON_PNG: &[u8] = include_bytes!("../../app/assets/icon/dreadfaction-256.png");
const EMBER_ICON_PNG: &[u8] = include_bytes!("../../app/assets/icon/dreadfaction-ember-256.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppIcon {
    #[default]
    DreadFaction,
    Ember,
}

impl AppIcon {
    pub const ALL: [AppIcon; 2] = [AppIcon::DreadFaction, AppIcon::Ember];

    pub fn key(self) -> &'static str {
        match self {
            AppIcon::DreadFaction => "dreadfaction",
            AppIcon::Ember => "ember",
        }
    }

    pub fn from_key(key: &str) -> Option<AppIcon> {
        AppIcon::ALL.into_iter().find(|icon| icon.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            AppIcon::DreadFaction => "DreadFaction",
            AppIcon::Ember => "Ember",
        }
    }

    pub fn png(self) -> &'static [u8] {
        match self {
            AppIcon::DreadFaction => DREADFACTION_ICON_PNG,
            AppIcon::Ember => EMBER_ICON_PNG,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scheme {
    #[default]
    Dark,
    Light,
}

impl Scheme {
    pub const ALL: [Scheme; 2] = [Scheme::Dark, Scheme::Light];

    pub fn key(self) -> &'static str {
        match self {
            Scheme::Dark => "dark",
            Scheme::Light => "light",
        }
    }

    pub fn from_key(key: &str) -> Option<Scheme> {
        Scheme::ALL.into_iter().find(|scheme| scheme.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Scheme::Dark => "Dark",
            Scheme::Light => "Light",
        }
    }
}

/// The accent colors the theme can wear: buttons, links, selections and your own messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Accent {
    #[default]
    Blue,
    Violet,
    Pink,
    Red,
    Orange,
    Green,
    Teal,
    Gray,
}

impl Accent {
    pub const ALL: [Accent; 8] = [
        Accent::Blue,
        Accent::Violet,
        Accent::Pink,
        Accent::Red,
        Accent::Orange,
        Accent::Green,
        Accent::Teal,
        Accent::Gray,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Accent::Blue => "blue",
            Accent::Violet => "violet",
            Accent::Pink => "pink",
            Accent::Red => "red",
            Accent::Orange => "orange",
            Accent::Green => "green",
            Accent::Teal => "teal",
            Accent::Gray => "gray",
        }
    }

    pub fn from_key(key: &str) -> Option<Accent> {
        Accent::ALL.into_iter().find(|accent| accent.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Accent::Blue => "Blue",
            Accent::Violet => "Violet",
            Accent::Pink => "Pink",
            Accent::Red => "Red",
            Accent::Orange => "Orange",
            Accent::Green => "Green",
            Accent::Teal => "Teal",
            Accent::Gray => "Gray",
        }
    }
}

/// A ready-made look, with its own colors for the window, the chat list and the accent.
/// The standard look is the black or white theme with the accent and softness chosen below.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Preset {
    #[default]
    Standard,
    Catppuccin,
    TokyoNight,
    RosePine,
    Nord,
    Dracula,
    Synthwave,
    Gruvbox,
}

impl Preset {
    pub const ALL: [Preset; 8] = [
        Preset::Standard,
        Preset::Catppuccin,
        Preset::TokyoNight,
        Preset::RosePine,
        Preset::Nord,
        Preset::Dracula,
        Preset::Synthwave,
        Preset::Gruvbox,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Preset::Standard => "standard",
            Preset::Catppuccin => "catppuccin",
            Preset::TokyoNight => "tokyo-night",
            Preset::RosePine => "rose-pine",
            Preset::Nord => "nord",
            Preset::Dracula => "dracula",
            Preset::Synthwave => "synthwave",
            Preset::Gruvbox => "gruvbox",
        }
    }

    pub fn from_key(key: &str) -> Option<Preset> {
        Preset::ALL.into_iter().find(|preset| preset.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Preset::Standard => "Standard",
            Preset::Catppuccin => "Catppuccin",
            Preset::TokyoNight => "Tokyo Night",
            Preset::RosePine => "Rosé Pine",
            Preset::Nord => "Nord",
            Preset::Dracula => "Dracula",
            Preset::Synthwave => "Synthwave '84",
            Preset::Gruvbox => "Gruvbox",
        }
    }

    /// Whether the preset has a light version. The others stay dark when Light is chosen.
    pub fn has_light(self) -> bool {
        matches!(
            self,
            Preset::Standard | Preset::Catppuccin | Preset::RosePine | Preset::Gruvbox
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppearanceSettings {
    pub app_icon: AppIcon,
    pub zoom: f32,
    pub scheme: Scheme,
    pub accent: Accent,
    /// Dark gray instead of pure black, or light gray instead of white.
    pub soft: bool,
    pub preset: Preset,
    /// Initial pictures in many colors. Off gives them all one color that suits the theme.
    pub varied_initials: bool,
    /// The chat list in the same color as the messages, without the gray step between them.
    pub flat_chat_list: bool,
    pub square_bubbles: bool,
    /// How solid the main window is, in percent. The theme may require more than this.
    pub opacity: u8,
    /// Whether the window turns fully solid while it is the one being used.
    pub solid_in_use: bool,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        AppearanceSettings {
            app_icon: AppIcon::default(),
            zoom: DEFAULT_ZOOM,
            scheme: Scheme::default(),
            accent: Accent::default(),
            soft: false,
            preset: Preset::default(),
            varied_initials: false,
            flat_chat_list: false,
            square_bubbles: false,
            opacity: 100,
            solid_in_use: true,
        }
    }
}

pub fn nearest_zoom_step(zoom: f32) -> f32 {
    ZOOM_STEPS
        .into_iter()
        .min_by(|first, second| (first - zoom).abs().total_cmp(&(second - zoom).abs()))
        .unwrap_or(DEFAULT_ZOOM)
}

pub fn zoom_in(zoom: f32) -> f32 {
    ZOOM_STEPS
        .into_iter()
        .find(|step| *step > zoom + f32::EPSILON)
        .unwrap_or(ZOOM_STEPS[ZOOM_STEPS.len() - 1])
}

pub fn zoom_out(zoom: f32) -> f32 {
    ZOOM_STEPS
        .into_iter()
        .rev()
        .find(|step| *step < zoom - f32::EPSILON)
        .unwrap_or(ZOOM_STEPS[0])
}

pub fn zoom_percent(zoom: f32) -> u32 {
    (zoom * 100. - 0.001).ceil().max(0.) as u32
}

pub fn load(store: &Store) -> AppearanceSettings {
    store
        .meta(META_KEY)
        .ok()
        .flatten()
        .map(|text| parse(&text))
        .unwrap_or_default()
}

pub fn save(store: &Store, settings: &AppearanceSettings) {
    let _ = store.set_meta(META_KEY, &serialize(settings));
}

fn serialize(settings: &AppearanceSettings) -> String {
    format!(
        "{APP_ICON_KEY}={}\n{ZOOM_KEY}={}\n{SCHEME_KEY}={}\n{ACCENT_KEY}={}\n{SOFT_KEY}={}\n{PRESET_KEY}={}\n{VARIED_INITIALS_KEY}={}\n{FLAT_LIST_KEY}={}\n{SQUARE_BUBBLES_KEY}={}\n{OPACITY_KEY}={}\n{SOLID_IN_USE_KEY}={}",
        settings.app_icon.key(),
        settings.zoom,
        settings.scheme.key(),
        settings.accent.key(),
        settings.soft,
        settings.preset.key(),
        settings.varied_initials,
        settings.flat_chat_list,
        settings.square_bubbles,
        settings.opacity,
        settings.solid_in_use
    )
}

fn parse(text: &str) -> AppearanceSettings {
    let mut settings = AppearanceSettings::default();
    for line in text.lines() {
        match line.split_once('=') {
            Some((APP_ICON_KEY, value)) => {
                if let Some(icon) = AppIcon::from_key(value) {
                    settings.app_icon = icon;
                }
            }
            Some((ZOOM_KEY, value)) => {
                if let Ok(zoom) = value.parse::<f32>() {
                    settings.zoom = nearest_zoom_step(zoom);
                }
            }
            Some((SCHEME_KEY, value)) => {
                if let Some(scheme) = Scheme::from_key(value) {
                    settings.scheme = scheme;
                }
            }
            Some((ACCENT_KEY, value)) => {
                if let Some(accent) = Accent::from_key(value) {
                    settings.accent = accent;
                }
            }
            Some((SOFT_KEY, value)) => {
                if let Ok(soft) = value.parse::<bool>() {
                    settings.soft = soft;
                }
            }
            Some((PRESET_KEY, value)) => {
                if let Some(preset) = Preset::from_key(value) {
                    settings.preset = preset;
                }
            }
            Some((VARIED_INITIALS_KEY, value)) => {
                settings.varied_initials = value == "true";
            }
            Some((FLAT_LIST_KEY, value)) => {
                settings.flat_chat_list = value == "true";
            }
            Some((SQUARE_BUBBLES_KEY, value)) => {
                settings.square_bubbles = value == "true";
            }
            Some((OPACITY_KEY, value)) => {
                if let Ok(percent) = value.parse::<u8>() {
                    settings.opacity = percent.min(100);
                }
            }
            Some((SOLID_IN_USE_KEY, value)) => {
                settings.solid_in_use = value != "false";
            }
            _ => {}
        }
    }
    settings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_field() {
        let settings = AppearanceSettings {
            app_icon: AppIcon::Ember,
            zoom: 1.25,
            scheme: Scheme::Light,
            accent: Accent::Teal,
            soft: true,
            preset: Preset::Nord,
            varied_initials: true,
            flat_chat_list: true,
            square_bubbles: true,
            opacity: 85,
            solid_in_use: false,
        };
        assert_eq!(parse(&serialize(&settings)), settings);
    }

    #[test]
    fn unknown_and_retired_values_fall_back_to_defaults() {
        assert_eq!(parse(""), AppearanceSettings::default());
        assert_eq!(
            parse("color_scheme=teams\napp_icon=clippy\ntheme=light\nzoom=big\njunk"),
            AppearanceSettings::default()
        );
    }

    #[test]
    fn persists_in_store() {
        let store = Store::open_in_memory().unwrap();
        assert_eq!(load(&store), AppearanceSettings::default());
        let changed = AppearanceSettings {
            app_icon: AppIcon::Ember,
            zoom: 0.9,
            scheme: Scheme::Light,
            accent: Accent::Violet,
            soft: true,
            preset: Preset::Dracula,
            varied_initials: true,
            flat_chat_list: true,
            square_bubbles: true,
            opacity: 85,
            solid_in_use: false,
        };
        save(&store, &changed);
        assert_eq!(load(&store), changed);
    }

    #[test]
    fn zoom_walks_the_steps_and_stops_at_both_ends() {
        assert_eq!(zoom_in(1.), 1.1);
        assert_eq!(zoom_out(1.), 0.9);
        assert_eq!(zoom_in(4.), 4.);
        assert_eq!(zoom_out(0.5), 0.5);
        assert_eq!(zoom_out(zoom_in(1.25)), 1.25);
        assert_eq!(zoom_percent(0.67), 67);
        assert_eq!(zoom_percent(1.1), 110);
        assert_eq!(zoom_percent(1.), 100);
    }

    #[test]
    fn both_icons_are_png() {
        for icon in AppIcon::ALL {
            assert!(icon.png().starts_with(b"\x89PNG"), "{}", icon.key());
        }
    }
}
