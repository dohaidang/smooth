//! Dock presets, independent of the Windows renderer and of the light/dark preference.
use crate::color::{rgb, Color, Palette};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeId {
    Glass,
    Clear,
    Frost,
    Ink,
    Halo,
    Slate,
    Wood,
    Tile,
    Lacquer,
    Graphite,
    Filament,
    Speakers,
    Riverside,
    Aquarium,
    Dew,
    Savanna,
    Cafe,
    Train,
    Tet,
    Sweater,
    OldTown,
    RiceField,
    Hanoi,
    Saigon,
    HoiAn,
    HaLong,
    Paris,
    London,
    Tokyo,
    NewYork,
    Cyberpunk,
    Space,
    Empire,
    Dino,
    LacLong,
    TrongDong,
    ThanhGiong,
    AuLac,
    HaiBaTrung,
    BachDang,
    ThangLong,
    ChamPa,
    QuangTrung,
    TrieuNguyen,
    #[default]
    #[serde(other)]
    Smooth,
}

/// What the surface of the dock is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    /// Glass as the user chose it under Look → Background: live, the wallpaper or a plain colour.
    Glass,
    /// Always a plain colour, whatever Windows or the user says about transparency.
    Solid,
}

/// How far the user can still change the colours while the theme is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tuning {
    /// Light or dark, tint, accent colour and the colour from the album cover.
    Full,
    /// Only light or dark.
    Mode,
    /// Nothing: the theme has its own colours.
    Fixed,
}

/// How the icons of apps are drawn. The icon an app has, or the one the user chose, is always what is drawn:
/// a style only changes how it is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconStyle {
    Original,
    /// In shades of one colour.
    Mono,
    /// In big square pixels, as a few of them across.
    Pixel,
}

/// How much moves, on top of what Windows and the settings already say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    /// As the settings say.
    Inherit,
    /// The calm springs, whatever the settings say.
    Calm,
}

/// What the pointer does to the dock beyond the hover of single buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    Nothing,
    /// A soft light under the pointer.
    Light,
    /// The scene on the dock answers to it.
    Stage,
}

/// Everything that makes a theme what it is. Colours are made by `ThemeId::palette`; the rest is here as data, so that
/// a new theme is one more line and the dock asks the theme instead of knowing it by name.
pub struct ThemeSpec {
    pub id: ThemeId,
    pub name: &'static str,
    pub description: &'static str,
    pub group: &'static str,
    pub fill: Fill,
    /// How round the corners are compared with the setting for them.
    pub radius: f32,
    pub icons: IconStyle,
    pub motion: Motion,
    pub pointer: Pointer,
    pub tuning: Tuning,
    /// The name of what is painted on the strip of the bar, and perhaps a scene on it; the shell knows how.
    pub art: Option<&'static str>,
}

const BASE: ThemeSpec = ThemeSpec {
    id: ThemeId::Smooth,
    name: "",
    description: "",
    group: "",
    fill: Fill::Glass,
    radius: 1.0,
    icons: IconStyle::Original,
    motion: Motion::Inherit,
    pointer: Pointer::Nothing,
    tuning: Tuning::Fixed,
    art: None,
};

const SIMPLE: &str = "Simple backgrounds";
const MATERIALS: &str = "Materials";
const SCENES: &str = "Scenes";
const FESTIVE: &str = "Festive";
const PIXEL: &str = "Pixel";
const PLACES: &str = "Places";
const WORLDS: &str = "Worlds";
const HISTORY: &str = "History";

/// The first one is what an unknown theme falls back to.
pub const THEMES: &[ThemeSpec] = &[
    ThemeSpec { id: ThemeId::Smooth, name: "Smooth", description: "Your current glass and colour settings", group: "Original", tuning: Tuning::Full, ..BASE },
    ThemeSpec { id: ThemeId::Glass, name: "Glass", description: "Soft glass that follows the light and dark setting", group: SIMPLE, tuning: Tuning::Mode, ..BASE },
    ThemeSpec { id: ThemeId::Clear, name: "Clear glass", description: "A transparent dark surface with a fine bright rim", group: SIMPLE, ..BASE },
    ThemeSpec { id: ThemeId::Frost, name: "Frost", description: "Milky white glass with cool blue accents", group: SIMPLE, ..BASE },
    ThemeSpec { id: ThemeId::Ink, name: "Ink", description: "An opaque charcoal surface with warm accents", group: SIMPLE, fill: Fill::Solid, radius: 0.72, ..BASE },
    ThemeSpec { id: ThemeId::Halo, name: "Halo", description: "Warm light follows the pointer across the dark dock", group: SIMPLE, radius: 1.1, pointer: Pointer::Light, ..BASE },
    ThemeSpec { id: ThemeId::Slate, name: "Slate", description: "Cool stone plates with fine cracks", group: MATERIALS, fill: Fill::Solid, radius: 0.6, art: Some("slate"), ..BASE },
    ThemeSpec { id: ThemeId::Wood, name: "Wood tray", description: "Warm planks with the grain of oak", group: MATERIALS, fill: Fill::Solid, radius: 0.8, art: Some("wood"), ..BASE },
    ThemeSpec { id: ThemeId::Tile, name: "Encaustic tile", description: "Cream and teal tiles in a repeating pattern", group: MATERIALS, fill: Fill::Solid, radius: 0.5, art: Some("tile"), ..BASE },
    ThemeSpec { id: ThemeId::Lacquer, name: "Lacquer", description: "Deep red lacquer with a gold line", group: MATERIALS, fill: Fill::Solid, radius: 1.0, art: Some("lacquer"), ..BASE },
    ThemeSpec {
        id: ThemeId::Graphite,
        name: "Graphite",
        description: "Pencil shading, with icons in grey",
        group: MATERIALS,
        fill: Fill::Solid,
        radius: 0.7,
        icons: IconStyle::Mono,
        art: Some("graphite"),
        ..BASE
    },
    ThemeSpec { id: ThemeId::Filament, name: "Filament", description: "A glowing wire in a dark glass", group: MATERIALS, fill: Fill::Solid, radius: 1.0, art: Some("filament"), ..BASE },
    ThemeSpec {
        id: ThemeId::Speakers,
        name: "Sound system",
        description: "A speaker grille that comes alive with the music",
        group: MATERIALS,
        fill: Fill::Solid,
        radius: 0.8,
        art: Some("speakers"),
        ..BASE
    },
    ThemeSpec { id: ThemeId::Riverside, name: "Riverside", description: "A river bank whose light follows the hour", group: SCENES, fill: Fill::Solid, radius: 1.0, art: Some("riverside"), ..BASE },
    ThemeSpec {
        id: ThemeId::Aquarium,
        name: "Aquarium",
        description: "Fish that keep away from the pointer",
        group: SCENES,
        fill: Fill::Solid,
        radius: 1.0,
        pointer: Pointer::Stage,
        art: Some("aquarium"),
        ..BASE
    },
    ThemeSpec { id: ThemeId::Dew, name: "Morning dew", description: "Mist and dew on a meadow at dawn", group: SCENES, fill: Fill::Solid, radius: 1.0, art: Some("dew"), ..BASE },
    ThemeSpec { id: ThemeId::Savanna, name: "Savanna", description: "Acacia trees and animals walking by", group: SCENES, fill: Fill::Solid, radius: 0.9, art: Some("savanna"), ..BASE },
    ThemeSpec { id: ThemeId::Cafe, name: "Morning coffee", description: "Cups with the steam rising", group: SCENES, fill: Fill::Solid, radius: 0.9, art: Some("cafe"), ..BASE },
    ThemeSpec { id: ThemeId::Train, name: "Reunification train", description: "A train that crosses the dock end to end", group: SCENES, fill: Fill::Solid, radius: 0.8, art: Some("train"), ..BASE },
    ThemeSpec { id: ThemeId::Tet, name: "Lunar New Year", description: "Peach blossoms falling past red lanterns", group: FESTIVE, fill: Fill::Solid, radius: 1.0, art: Some("tet"), ..BASE },
    ThemeSpec {
        id: ThemeId::Sweater,
        name: "Christmas sweater",
        description: "Knitted pattern with pines and falling snow",
        group: FESTIVE,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("sweater"),
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::OldTown,
        name: "Pixel old quarter",
        description: "Tube houses, lanterns and a motorbike in pixels",
        group: PIXEL,
        fill: Fill::Solid,
        radius: 0.3,
        icons: IconStyle::Pixel,
        art: Some("oldtown"),
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::RiceField,
        name: "Pixel rice field",
        description: "Terraces, a farmer and a buffalo in pixels",
        group: PIXEL,
        fill: Fill::Solid,
        radius: 0.3,
        icons: IconStyle::Pixel,
        art: Some("ricefield"),
        ..BASE
    },
    ThemeSpec { id: ThemeId::Hanoi, name: "Hanoi", description: "The Turtle Tower in the rain, willows and a red bridge", group: PLACES, fill: Fill::Solid, radius: 1.0, art: Some("hanoi"), ..BASE },
    ThemeSpec { id: ThemeId::Saigon, name: "Saigon", description: "Towers, a bridge and motorbikes at night", group: PLACES, fill: Fill::Solid, radius: 0.9, art: Some("saigon"), ..BASE },
    ThemeSpec { id: ThemeId::HoiAn, name: "Hoi An", description: "Yellow houses, lanterns and the Japanese bridge", group: PLACES, fill: Fill::Solid, radius: 1.0, art: Some("hoian"), ..BASE },
    ThemeSpec { id: ThemeId::HaLong, name: "Ha Long Bay", description: "Limestone islands and a junk with red sails", group: PLACES, fill: Fill::Solid, radius: 1.0, art: Some("halong"), ..BASE },
    ThemeSpec { id: ThemeId::Paris, name: "Paris", description: "The Eiffel Tower sparkling over grey roofs", group: PLACES, fill: Fill::Solid, radius: 0.9, art: Some("paris"), ..BASE },
    ThemeSpec { id: ThemeId::London, name: "London", description: "Big Ben, Tower Bridge, a red bus and rain", group: PLACES, fill: Fill::Solid, radius: 0.8, art: Some("london"), ..BASE },
    ThemeSpec { id: ThemeId::Tokyo, name: "Tokyo", description: "Tokyo Tower, neon signs and a fast train", group: PLACES, fill: Fill::Solid, radius: 0.8, art: Some("tokyo"), ..BASE },
    ThemeSpec { id: ThemeId::NewYork, name: "New York", description: "Skyscrapers, a bridge and yellow taxis", group: PLACES, fill: Fill::Solid, radius: 0.8, art: Some("newyork"), ..BASE },
    ThemeSpec { id: ThemeId::Cyberpunk, name: "Cyberpunk", description: "Neon towers, flying cars and rain", group: WORLDS, fill: Fill::Solid, radius: 0.6, art: Some("cyberpunk"), ..BASE },
    ThemeSpec { id: ThemeId::Space, name: "Outer space", description: "Planets, stars, a rocket and shooting stars", group: WORLDS, fill: Fill::Solid, radius: 1.0, art: Some("space"), ..BASE },
    ThemeSpec { id: ThemeId::Empire, name: "Empire", description: "A castle on the hills, knights and a catapult", group: WORLDS, fill: Fill::Solid, radius: 0.7, art: Some("empire"), ..BASE },
    ThemeSpec { id: ThemeId::Dino, name: "Dinosaurs", description: "A volcano, ferns and dinosaurs passing by", group: WORLDS, fill: Fill::Solid, radius: 0.9, art: Some("dino"), ..BASE },
    ThemeSpec {
        id: ThemeId::LacLong,
        name: "Lac Long Quan",
        description: "The pouch of a hundred eggs and the dragon of the sea",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("laclong"),
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::TrongDong,
        name: "Bronze drum",
        description: "Lac birds and war boats under the sun of the drum",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 0.9,
        art: Some("trongdong"),
        ..BASE
    },
    ThemeSpec { id: ThemeId::ThanhGiong, name: "Saint Giong", description: "The iron horse that breathes fire", group: HISTORY, fill: Fill::Solid, radius: 0.9, art: Some("thanhgiong"), ..BASE },
    ThemeSpec { id: ThemeId::AuLac, name: "Au Lac", description: "The citadel of Co Loa and the Golden Turtle", group: HISTORY, fill: Fill::Solid, radius: 0.8, art: Some("aulac"), ..BASE },
    ThemeSpec { id: ThemeId::HaiBaTrung, name: "Trung Sisters", description: "Riding elephants into battle", group: HISTORY, fill: Fill::Solid, radius: 0.9, art: Some("haibatrung"), ..BASE },
    ThemeSpec { id: ThemeId::BachDang, name: "Bach Dang", description: "The stakes of the river at low tide", group: HISTORY, fill: Fill::Solid, radius: 0.9, art: Some("bachdang"), ..BASE },
    ThemeSpec {
        id: ThemeId::ThangLong,
        name: "Thang Long",
        description: "The golden dragon and the One Pillar Pagoda",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("thanglong"),
        ..BASE
    },
    ThemeSpec { id: ThemeId::ChamPa, name: "Champa", description: "The Po Klong Garai tower and a dancer", group: HISTORY, fill: Fill::Solid, radius: 0.8, art: Some("champa"), ..BASE },
    ThemeSpec { id: ThemeId::QuangTrung, name: "Quang Trung", description: "Fire at the fort of Ngoc Hoi", group: HISTORY, fill: Fill::Solid, radius: 0.8, art: Some("quangtrung"), ..BASE },
    ThemeSpec {
        id: ThemeId::TrieuNguyen,
        name: "Nguyen dynasty",
        description: "The Thai Hoa palace and its mandarins",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 0.8,
        art: Some("trieunguyen"),
        ..BASE
    },
];

impl ThemeId {
    pub fn spec(self) -> &'static ThemeSpec {
        THEMES.iter().find(|t| t.id == self).unwrap_or(&THEMES[0])
    }

    pub fn solid(self) -> bool {
        self.spec().fill == Fill::Solid
    }

    pub fn reactive(self) -> bool {
        self.spec().pointer == Pointer::Light
    }

    pub fn radius_scale(self) -> f32 {
        self.spec().radius
    }

    pub fn palette(self, dark: bool, accent: Color, tint: f32) -> Palette {
        let (dark, accent, tint) = match self {
            Self::Smooth => return Palette::new(dark, accent, tint),
            Self::Glass => (dark, accent, 0.48),
            Self::Clear => (true, rgb(0xBDE9FF), 0.3),
            Self::Frost => (false, rgb(0x2F7F97), 0.78),
            Self::Ink => (true, rgb(0xFF917A), 0.95),
            Self::Halo => (true, rgb(0xFFDF9A), 0.8),
            Self::Slate => (true, rgb(0x9FD3C7), 0.95),
            Self::Wood => (true, rgb(0xF2C48D), 0.95),
            Self::Tile => (false, rgb(0x1F6F8B), 0.95),
            Self::Lacquer => (true, rgb(0xFFD36B), 0.95),
            Self::Graphite => (true, rgb(0xDADADA), 0.95),
            Self::Filament => (true, rgb(0xFFB347), 0.95),
            Self::Speakers => (true, rgb(0x7CE0A3), 0.95),
            Self::Riverside => (true, rgb(0xFFD27A), 0.95),
            Self::Aquarium => (true, rgb(0x8BE3FF), 0.95),
            Self::Dew => (true, rgb(0xCFF5C2), 0.95),
            Self::Savanna => (true, rgb(0xFFD58A), 0.95),
            Self::Cafe => (true, rgb(0xF0C48D), 0.95),
            Self::Train => (true, rgb(0xFFD35A), 0.95),
            Self::Tet => (true, rgb(0xFFD36B), 0.95),
            Self::Sweater => (true, rgb(0xFFE9A8), 0.95),
            Self::OldTown => (true, rgb(0xFFC857), 0.95),
            Self::RiceField => (true, rgb(0xFFE27A), 0.95),
            Self::Hanoi => (true, rgb(0xF2C94C), 0.95),
            Self::Saigon => (true, rgb(0xFFB347), 0.95),
            Self::HoiAn => (true, rgb(0xFFD35A), 0.95),
            Self::HaLong => (true, rgb(0xFFE27A), 0.95),
            Self::Paris => (true, rgb(0xFFC7B8), 0.95),
            Self::London => (true, rgb(0xFF8A80), 0.95),
            Self::Tokyo => (true, rgb(0xFF7AB8), 0.95),
            Self::NewYork => (true, rgb(0xFFD36B), 0.95),
            Self::Cyberpunk => (true, rgb(0xFF4FA0), 0.95),
            Self::Space => (true, rgb(0x9FC4FF), 0.95),
            Self::Empire => (true, rgb(0xFFD36B), 0.95),
            Self::Dino => (true, rgb(0xFFB347), 0.95),
            Self::LacLong => (true, rgb(0xFFE27A), 0.95),
            Self::TrongDong => (true, rgb(0xFFD36B), 0.95),
            Self::ThanhGiong => (true, rgb(0xFFB347), 0.95),
            Self::AuLac => (true, rgb(0xFFD35A), 0.95),
            Self::HaiBaTrung => (true, rgb(0xFFD36B), 0.95),
            Self::BachDang => (true, rgb(0xFFC857), 0.95),
            Self::ThangLong => (true, rgb(0xFFD35A), 0.95),
            Self::ChamPa => (true, rgb(0xFFD27A), 0.95),
            Self::QuangTrung => (true, rgb(0xFFC857), 0.95),
            Self::TrieuNguyen => (true, rgb(0xFFF0B0), 0.95),
        };
        let mut p = Palette::new(dark, accent, tint);
        match self {
            Self::Clear => {
                p.tint = (rgb(0x101820).alpha(0.32), rgb(0x0A1018).alpha(0.42));
                p.rim = (Color::WHITE.alpha(0.38), Color::WHITE.alpha(0.16));
            }
            Self::Frost => {
                p.tint = (rgb(0xF4FAFC).alpha(0.9), rgb(0xDDEBF0).alpha(0.94));
                p.solid = rgb(0xEEF3F5);
            }
            Self::Ink => {
                p.solid = rgb(0x101114);
                p.tint = (p.solid, p.solid);
                p.rim = (Color::WHITE.alpha(0.08), Color::WHITE.alpha(0.04));
            }
            Self::Halo => {
                p.solid = rgb(0x17150F);
                p.tint = (p.solid.alpha(0.88), rgb(0x100F0B).alpha(0.94));
                p.rim = (accent.alpha(0.24), accent.alpha(0.08));
                p.glow = accent.alpha(0.09);
            }
            // Painted bodies: the colour here is the middle of what the shell paints, so that the text on it can be checked.
            Self::Slate
            | Self::Wood
            | Self::Tile
            | Self::Lacquer
            | Self::Graphite
            | Self::Filament
            | Self::Speakers
            | Self::Riverside
            | Self::Aquarium
            | Self::Dew
            | Self::Savanna
            | Self::Cafe
            | Self::Train
            | Self::Tet
            | Self::Sweater
            | Self::OldTown
            | Self::RiceField
            | Self::Hanoi
            | Self::Saigon
            | Self::HoiAn
            | Self::HaLong
            | Self::Paris
            | Self::London
            | Self::Tokyo
            | Self::NewYork
            | Self::Cyberpunk
            | Self::Space
            | Self::Empire
            | Self::Dino
            | Self::LacLong
            | Self::TrongDong
            | Self::ThanhGiong
            | Self::AuLac
            | Self::HaiBaTrung
            | Self::BachDang
            | Self::ThangLong
            | Self::ChamPa
            | Self::QuangTrung
            | Self::TrieuNguyen => {
                p.solid = self.body();
                p.tint = (p.solid, p.solid);
                p.rim = (Color::WHITE.alpha(0.14), Color::WHITE.alpha(0.05));
            }
            _ => {}
        }
        p
    }

    /// The middle colour of a painted body, which the palette must be readable on.
    fn body(self) -> Color {
        rgb(match self {
            Self::Slate => 0x30363B,
            Self::Wood => 0x5E3B21,
            Self::Tile => 0xE9DCC2,
            Self::Lacquer => 0x6A1216,
            Self::Graphite => 0x38393D,
            Self::Filament => 0x19120D,
            Self::Speakers => 0x232427,
            Self::Riverside => 0x265D68,
            Self::Aquarium => 0x17608A,
            Self::Dew => 0x2F5A47,
            Self::Savanna => 0x6B4E22,
            Self::Cafe => 0x3B2A20,
            Self::Train => 0x2B4A6A,
            Self::Tet => 0x8A1118,
            Self::Sweater => 0x7A1A24,
            Self::OldTown => 0x55322C,
            Self::RiceField => 0x336E3E,
            Self::Hanoi => 0x2C5A58,
            Self::Saigon => 0x2E3340,
            Self::HoiAn => 0x69461F,
            Self::HaLong => 0x1B7290,
            Self::Paris => 0x393D4D,
            Self::London => 0x3B3B41,
            Self::Tokyo => 0x1F2339,
            Self::NewYork => 0x2D2F36,
            Self::Cyberpunk => 0x120D24,
            Self::Space => 0x0F1530,
            Self::Empire => 0x4C3E30,
            Self::Dino => 0x403A2A,
            Self::LacLong => 0x266F82,
            Self::TrongDong => 0x724F20,
            Self::ThanhGiong => 0x525C28,
            Self::AuLac => 0x674828,
            Self::HaiBaTrung => 0x722D48,
            Self::BachDang => 0x265866,
            Self::ThangLong => 0x2D6D5E,
            Self::ChamPa => 0x824C2B,
            Self::QuangTrung => 0x662A21,
            Self::TrieuNguyen => 0x82601C,
            _ => 0x202020,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, Theme};

    #[test]
    fn old_and_unknown_presets_keep_user_settings() {
        for preset in ["", "preset = 'future-theme'"] {
            let c = Config::parse(&format!("[look]\ntheme = 'light'\ntint = 0.7\n{preset}"));
            assert_eq!(c.look.preset, ThemeId::Smooth);
            assert_eq!(c.look.theme, Theme::Light);
            assert_eq!(c.look.tint, 0.7);
        }
    }

    #[test]
    fn a_preset_of_the_wrong_kind_keeps_the_rest() {
        for preset in ["preset = 5", "preset = true", "preset = ['halo']"] {
            let c = Config::parse(&format!("[look]\ntheme = 'light'\ntint = 0.7\n{preset}"));
            assert_eq!((c.look.preset, c.look.theme, c.look.tint), (ThemeId::Smooth, Theme::Light, 0.7), "{preset}");
        }
    }

    #[test]
    fn every_theme_is_listed_once_and_described() {
        // A theme that is not in the list would be shown as Smooth, so each one is named here.
        use ThemeId::*;
        let all = [
            Smooth,
            Glass,
            Clear,
            Frost,
            Ink,
            Halo,
            Slate,
            Wood,
            Tile,
            Lacquer,
            Graphite,
            Filament,
            Speakers,
            Riverside,
            Aquarium,
            Dew,
            Savanna,
            Cafe,
            Train,
            Tet,
            Sweater,
            OldTown,
            RiceField,
            Hanoi,
            Saigon,
            HoiAn,
            HaLong,
            Paris,
            London,
            Tokyo,
            NewYork,
            Cyberpunk,
            Space,
            Empire,
            Dino,
            LacLong,
            TrongDong,
            ThanhGiong,
            AuLac,
            HaiBaTrung,
            BachDang,
            ThangLong,
            ChamPa,
            QuangTrung,
            TrieuNguyen,
        ];
        assert_eq!(THEMES.len(), all.len());
        assert_eq!(THEMES[0].id, ThemeId::Smooth, "the first one is the fallback");
        for id in all {
            assert_eq!(THEMES.iter().filter(|t| t.id == id).count(), 1, "{id:?}");
            let t = id.spec();
            assert_eq!(t.id, id);
            assert!(!t.name.is_empty() && !t.description.is_empty() && !t.group.is_empty(), "{id:?}");
            // Pixel art has square corners, so a theme may go nearly all the way down.
            assert!((0.2..=1.5).contains(&t.radius), "{id:?}");
        }
        // Only the one that has its own colours for nothing but itself is the original, and it may be tuned in full.
        assert_eq!(THEMES.iter().filter(|t| t.tuning == Tuning::Full).map(|t| t.id).collect::<Vec<_>>(), [ThemeId::Smooth]);
    }

    #[test]
    fn the_questions_of_the_dock_are_answered_by_the_data() {
        assert!(ThemeId::Ink.solid() && !ThemeId::Glass.solid());
        assert!(ThemeId::Halo.reactive() && !ThemeId::Clear.reactive());
        assert_eq!((ThemeId::Smooth.radius_scale(), ThemeId::Ink.radius_scale(), ThemeId::Halo.radius_scale()), (1.0, 0.72, 1.1));
    }

    #[test]
    fn presets_round_trip_and_have_readable_solid_fallbacks() {
        for theme in THEMES {
            let mut c = Config::default();
            c.look.preset = theme.id;
            assert_eq!(Config::parse(&toml::to_string(&c).unwrap()).look.preset, theme.id);
            for dark in [false, true] {
                let p = theme.id.palette(dark, rgb(0x70BFFF), 0.62);
                assert!(p.text.contrast(p.solid) >= 4.5, "{}", theme.name);
                assert!(p.accent.contrast(p.on_accent) >= 4.5, "{}", theme.name);
            }
        }
        let p = ThemeId::Ink.palette(false, Color::WHITE, 0.3);
        assert_eq!(p.tint, (p.solid, p.solid));
    }
}
