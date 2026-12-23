use crate::state::{AppState, Theme};
use gtk::glib;
use gtk::prelude::*;
use std::cell::RefCell;
use std::path::PathBuf;

const TEMPLATE: &str = include_str!("styles/rovarch.css");
const ACCENT_ALPHAS: [&str; 9] = ["12", "14", "18", "22", "28", "32", "35", "38", "48"];
const DEFAULT_ACCENT: Rgb = Rgb::new(0xef, 0x44, 0x44);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

impl Default for Rgb {
    fn default() -> Self {
        Self::new(0, 0, 0)
    }
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let hex = text.trim().trim_start_matches('#');
        if hex.len() != 6 {
            return None;
        }
        Some(Self::new(
            u8::from_str_radix(&hex[0..2], 16).ok()?,
            u8::from_str_radix(&hex[2..4], 16).ok()?,
            u8::from_str_radix(&hex[4..6], 16).ok()?,
        ))
    }

    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    pub fn components(self) -> [f32; 3] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
        ]
    }

    fn rgba(self, alpha: &str) -> String {
        format!("rgba({}, {}, {}, {alpha})", self.r, self.g, self.b)
    }

    fn hsl(self) -> (f32, f32, f32) {
        let (r, g, b) = (
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
        );
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let lightness = (max + min) / 2.0;
        if max == min {
            return (0.0, 0.0, lightness);
        }
        let difference = max - min;
        let saturation = if lightness > 0.5 {
            difference / (2.0 - max - min)
        } else {
            difference / (max + min)
        };
        let hue = if max == r {
            ((g - b) / difference).rem_euclid(6.0)
        } else if max == g {
            (b - r) / difference + 2.0
        } else {
            (r - g) / difference + 4.0
        };
        (hue * 60.0, saturation, lightness)
    }

    fn from_hsl(hue: f32, saturation: f32, lightness: f32) -> Self {
        let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
        let hue = hue.rem_euclid(360.0) / 60.0;
        let x = chroma * (1.0 - (hue % 2.0 - 1.0).abs());
        let (r, g, b) = match hue as u32 {
            0 => (chroma, x, 0.0),
            1 => (x, chroma, 0.0),
            2 => (0.0, chroma, x),
            3 => (0.0, x, chroma),
            4 => (x, 0.0, chroma),
            _ => (chroma, 0.0, x),
        };
        let m = lightness - chroma / 2.0;
        let channel = |value: f32| ((value + m) * 255.0).round().clamp(0.0, 255.0) as u8;
        Self::new(channel(r), channel(g), channel(b))
    }

    fn shifted(self, saturation: f32, lightness: f32) -> Self {
        let (hue, s, l) = self.hsl();
        Self::from_hsl(
            hue,
            (s + saturation).clamp(0.0, 1.0),
            (l + lightness).clamp(0.0, 1.0),
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Palette {
    pub accent: Rgb,
    pub background: Rgb,
    pub surface: Rgb,
    pub surface_elevated: Rgb,
    pub floating: Rgb,
    pub foreground: Rgb,
    pub foreground_muted: Rgb,
}

impl Palette {
    pub const fn rovarch() -> Self {
        Self {
            accent: Rgb::new(0xef, 0x44, 0x44),
            background: Rgb::new(0x0b, 0x0d, 0x12),
            surface: Rgb::new(0x14, 0x18, 0x21),
            surface_elevated: Rgb::new(0x1c, 0x22, 0x30),
            floating: Rgb::new(0x11, 0x13, 0x18),
            foreground: Rgb::new(0xf8, 0xfa, 0xfc),
            foreground_muted: Rgb::new(0x94, 0xa3, 0xb8),
        }
    }

    fn catppuccin() -> Self {
        Self {
            accent: Rgb::new(0x89, 0xb4, 0xfa),
            background: Rgb::new(0x1e, 0x1e, 0x2e),
            surface: Rgb::new(0x30, 0x2d, 0x41),
            surface_elevated: Rgb::new(0x45, 0x47, 0x5a),
            floating: Rgb::new(0x18, 0x18, 0x25),
            foreground: Rgb::new(0xcd, 0xd6, 0xf4),
            foreground_muted: Rgb::new(0xa6, 0xad, 0xc8),
        }
    }

    fn tokyo_night() -> Self {
        Self {
            accent: Rgb::new(0x7a, 0xa2, 0xf7),
            background: Rgb::new(0x1a, 0x1b, 0x26),
            surface: Rgb::new(0x1f, 0x23, 0x35),
            surface_elevated: Rgb::new(0x29, 0x2e, 0x42),
            floating: Rgb::new(0x16, 0x16, 0x1e),
            foreground: Rgb::new(0xc0, 0xca, 0xf5),
            foreground_muted: Rgb::new(0x56, 0x5f, 0x89),
        }
    }

    fn nord() -> Self {
        Self {
            accent: Rgb::new(0x88, 0xc0, 0xd0),
            background: Rgb::new(0x2e, 0x34, 0x40),
            surface: Rgb::new(0x3b, 0x42, 0x52),
            surface_elevated: Rgb::new(0x43, 0x4c, 0x5e),
            floating: Rgb::new(0x29, 0x2e, 0x39),
            foreground: Rgb::new(0xec, 0xef, 0xf4),
            foreground_muted: Rgb::new(0xd8, 0xde, 0xe9),
        }
    }

    fn dracula() -> Self {
        Self {
            accent: Rgb::new(0xbd, 0x93, 0xf9),
            background: Rgb::new(0x28, 0x2a, 0x36),
            surface: Rgb::new(0x21, 0x22, 0x2c),
            surface_elevated: Rgb::new(0x34, 0x37, 0x46),
            floating: Rgb::new(0x1e, 0x1f, 0x29),
            foreground: Rgb::new(0xf8, 0xf8, 0xf2),
            foreground_muted: Rgb::new(0x62, 0x72, 0xa4),
        }
    }

    fn gruvbox() -> Self {
        Self {
            accent: Rgb::new(0xfa, 0xbd, 0x2f),
            background: Rgb::new(0x28, 0x28, 0x28),
            surface: Rgb::new(0x32, 0x30, 0x2f),
            surface_elevated: Rgb::new(0x3c, 0x38, 0x36),
            floating: Rgb::new(0x1d, 0x20, 0x21),
            foreground: Rgb::new(0xeb, 0xdb, 0xb2),
            foreground_muted: Rgb::new(0x92, 0x83, 0x74),
        }
    }

    fn everforest() -> Self {
        Self {
            accent: Rgb::new(0xa7, 0xc0, 0x80),
            background: Rgb::new(0x2d, 0x35, 0x3b),
            surface: Rgb::new(0x34, 0x3f, 0x44),
            surface_elevated: Rgb::new(0x3d, 0x48, 0x4d),
            floating: Rgb::new(0x23, 0x2a, 0x2e),
            foreground: Rgb::new(0xd3, 0xc6, 0xaa),
            foreground_muted: Rgb::new(0x85, 0x92, 0x89),
        }
    }

    fn rose_pine() -> Self {
        Self {
            accent: Rgb::new(0xc4, 0xa7, 0xe7),
            background: Rgb::new(0x23, 0x21, 0x36),
            surface: Rgb::new(0x2a, 0x27, 0x3f),
            surface_elevated: Rgb::new(0x39, 0x35, 0x52),
            floating: Rgb::new(0x1f, 0x1d, 0x2e),
            foreground: Rgb::new(0xe0, 0xde, 0xf4),
            foreground_muted: Rgb::new(0x90, 0x8c, 0xaa),
        }
    }
}

pub fn accent_of(state: &AppState) -> Rgb {
    palette(state).accent
}

pub fn crimson_of(accent: Rgb) -> Rgb {
    shades(accent).0
}

pub fn palette(state: &AppState) -> Palette {
    match state.theme() {
        Theme::Rovarch => Palette::rovarch(),
        Theme::Catppuccin => Palette::catppuccin(),
        Theme::TokyoNight => Palette::tokyo_night(),
        Theme::Nord => Palette::nord(),
        Theme::Dracula => Palette::dracula(),
        Theme::Gruvbox => Palette::gruvbox(),
        Theme::Everforest => Palette::everforest(),
        Theme::RosePine => Palette::rose_pine(),
        Theme::Omarchy => omarchy_palette().unwrap_or_else(Palette::rovarch),
    }
}

/// The default accent keeps its hand-tuned shades; any other accent gets
/// shades derived from its hue. Returns crimson, light, pale and dark.
fn shades(accent: Rgb) -> (Rgb, Rgb, Rgb, Rgb) {
    if accent == DEFAULT_ACCENT {
        (
            Rgb::new(0xdc, 0x26, 0x26),
            Rgb::new(0xf8, 0x71, 0x71),
            Rgb::new(0xfc, 0xa5, 0xa5),
            Rgb::new(0xb9, 0x1c, 0x1c),
        )
    } else {
        (
            accent.shifted(0.15, -0.10),
            accent.shifted(0.35, 0.10),
            accent.shifted(0.20, 0.21),
            accent.shifted(0.10, -0.25),
        )
    }
}

fn accent_values(accent: Rgb) -> Vec<(String, String)> {
    let (crimson, light, pale, dark) = shades(accent);

    let mut values = vec![
        ("accent".to_owned(), accent.hex()),
        ("accent_crimson".to_owned(), crimson.hex()),
        ("accent_light".to_owned(), light.hex()),
        ("accent_pale".to_owned(), pale.hex()),
        ("accent_dark".to_owned(), dark.hex()),
        ("crimson_28".to_owned(), crimson.rgba("0.28")),
    ];
    for alpha in ACCENT_ALPHAS {
        values.push((
            format!("accent_{alpha}"),
            accent.rgba(&format!("0.{alpha}")),
        ));
    }
    values
}

pub fn stylesheet(palette: &Palette) -> String {
    let mut values = vec![
        ("background".to_owned(), palette.background.hex()),
        ("surface".to_owned(), palette.surface.hex()),
        (
            "surface_elevated".to_owned(),
            palette.surface_elevated.hex(),
        ),
        ("floating".to_owned(), palette.floating.hex()),
        ("foreground".to_owned(), palette.foreground.hex()),
        (
            "foreground_muted".to_owned(),
            palette.foreground_muted.hex(),
        ),
    ];
    values.extend(accent_values(palette.accent));

    let mut css = TEMPLATE.to_owned();
    for (name, value) in values {
        css = css.replace(&format!("{{{{{name}}}}}"), &value);
    }
    debug_assert!(
        !css.contains("{{"),
        "unfilled placeholder in the stylesheet"
    );
    css
}

fn omarchy_palette() -> Option<Palette> {
    let text = omarchy_theme_files()
        .into_iter()
        .find_map(|path| std::fs::read_to_string(path).ok())?;
    let colors: toml::Value = toml::from_str(&text).ok()?;
    let color = |name: &str| {
        colors
            .get(name)
            .and_then(toml::Value::as_str)
            .and_then(Rgb::parse)
    };

    let background = color("background")?;
    let foreground = color("foreground")?;
    Some(Palette {
        accent: color("accent")?,
        background,
        surface: color("lighter_background").unwrap_or(background),
        surface_elevated: color("selection").unwrap_or_else(|| background.shifted(0.0, 0.06)),
        floating: color("dark_background").unwrap_or(background),
        foreground,
        foreground_muted: color("muted").unwrap_or_else(|| foreground.shifted(0.0, -0.2)),
    })
}

fn omarchy_theme_files() -> Vec<PathBuf> {
    let state_home = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("state"))
        });
    let mut files = Vec::new();
    if let Some(state_home) = state_home {
        files.push(state_home.join("omarchy/current/theme/colors.toml"));
    }
    files.push(glib::user_config_dir().join("omarchy/current/theme/colors.toml"));
    files
}

pub fn apply(state: &AppState) {
    let provider = PROVIDER.with_borrow_mut(|slot| {
        slot.get_or_insert_with(|| {
            let provider = gtk::CssProvider::new();
            gtk::style_context_add_provider_for_display(
                &gtk::gdk::Display::default().unwrap(),
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
            provider
        })
        .clone()
    });
    reload(&provider, state);

    state.connect_notify_local(
        Some("theme"),
        glib::clone!(
            #[weak]
            state,
            move |_, _| reload(&provider, &state)
        ),
    );
}

fn reload(provider: &gtk::CssProvider, state: &AppState) {
    provider.load_from_string(&stylesheet(&palette(state)));
}

thread_local! {
    static PROVIDER: RefCell<Option<gtk::CssProvider>> = const { RefCell::new(None) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_palette_keeps_the_tuned_colors() {
        let css = stylesheet(&Palette::rovarch());
        assert!(!css.contains("{{"));
        assert!(css.contains("#ef4444"));
        assert!(css.contains("#0b0d12"));
        assert!(css.contains("#141821"));
        assert!(css.contains("#f8fafc"));
        assert!(css.contains("rgba(239, 68, 68, 0.32)"));
    }

    #[test]
    fn every_theme_fills_every_placeholder() {
        for theme in [
            Palette::catppuccin(),
            Palette::tokyo_night(),
            Palette::nord(),
            Palette::dracula(),
            Palette::gruvbox(),
            Palette::everforest(),
            Palette::rose_pine(),
        ] {
            let css = stylesheet(&theme);
            assert!(!css.contains("{{"));
            assert!(
                !css.contains("#ef4444"),
                "{theme:?} kept the default accent"
            );
            assert!(!css.contains("239, 68, 68"));
        }
    }

    #[test]
    fn parses_hex_colors() {
        assert_eq!(Rgb::parse("#EF4444"), Some(DEFAULT_ACCENT));
        assert_eq!(Rgb::parse("ef4444"), Some(DEFAULT_ACCENT));
        assert_eq!(Rgb::parse("#fff"), None);
        assert_eq!(Rgb::parse("nope"), None);
    }

    #[test]
    fn hsl_round_trips() {
        for color in [
            DEFAULT_ACCENT,
            Rgb::new(0x10, 0xb9, 0x81),
            Rgb::new(0xf5, 0x9e, 0x0b),
            Rgb::new(0xff, 0xff, 0xff),
        ] {
            let (h, s, l) = color.hsl();
            assert_eq!(Rgb::from_hsl(h, s, l), color);
        }
    }
}
