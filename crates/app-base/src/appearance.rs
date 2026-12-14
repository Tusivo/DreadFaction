use store::Store;

const META_KEY: &str = "appearance.settings";
const APP_ICON_KEY: &str = "app_icon";
const ZOOM_KEY: &str = "zoom";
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppearanceSettings {
    pub app_icon: AppIcon,
    pub zoom: f32,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        AppearanceSettings {
            app_icon: AppIcon::default(),
            zoom: DEFAULT_ZOOM,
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
        "{APP_ICON_KEY}={}\n{ZOOM_KEY}={}",
        settings.app_icon.key(),
        settings.zoom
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
