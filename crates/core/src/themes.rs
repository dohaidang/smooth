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
    /// The islands keep a card of their own on what is painted, instead of lying bare on it. The palette is then made for the card, and
    /// what is painted may be as rich as it likes: nothing has to be quiet for the text to be read.
    pub cards: bool,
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
    cards: false,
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
    ThemeSpec { id: ThemeId::Clear, name: "Clear glass", description: "Clear blue-tinted glass with a bright rim", group: SIMPLE, ..BASE },
    ThemeSpec { id: ThemeId::Frost, name: "Frost", description: "Milky white glass with cool blue accents", group: SIMPLE, ..BASE },
    ThemeSpec { id: ThemeId::Ink, name: "Ink", description: "An opaque charcoal surface with warm accents", group: SIMPLE, fill: Fill::Solid, radius: 0.72, ..BASE },
    ThemeSpec { id: ThemeId::Halo, name: "Halo", description: "Warm light follows the pointer across the dark dock", group: SIMPLE, radius: 1.1, pointer: Pointer::Light, ..BASE },
    ThemeSpec {
        id: ThemeId::Slate,
        name: "Slate",
        description: "A slab of granite with flagstones and a front edge",
        group: MATERIALS,
        fill: Fill::Solid,
        radius: 0.6,
        art: Some("slate"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Wood,
        name: "Wood tray",
        description: "A walnut tray with a raised rim and cream cards",
        group: MATERIALS,
        fill: Fill::Solid,
        radius: 0.8,
        art: Some("wood"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Tile,
        name: "Encaustic tile",
        description: "Old-house tiles in cream, teal and orange",
        group: MATERIALS,
        fill: Fill::Solid,
        radius: 0.5,
        art: Some("tile"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Lacquer,
        name: "Lacquer",
        description: "Red lacquer with gold leaf and eggshell",
        group: MATERIALS,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("lacquer"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Graphite,
        name: "Graphite",
        description: "A pencil sketch on paper, with icons in grey",
        group: MATERIALS,
        fill: Fill::Solid,
        radius: 0.7,
        icons: IconStyle::Mono,
        art: Some("graphite"),
        cards: true,
        ..BASE
    },
    ThemeSpec { id: ThemeId::Filament, name: "Filament", description: "A white-hot wire in dark glass", group: MATERIALS, fill: Fill::Solid, radius: 1.0, art: Some("filament"), cards: true, ..BASE },
    ThemeSpec {
        id: ThemeId::Speakers,
        name: "Sound system",
        description: "Brushed aluminium with speakers that move with the music",
        group: MATERIALS,
        fill: Fill::Solid,
        radius: 0.8,
        art: Some("speakers"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Riverside,
        name: "Riverside",
        description: "A river bank whose light follows the hour",
        group: SCENES,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("riverside"),
        cards: true,
        ..BASE
    },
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
    ThemeSpec { id: ThemeId::Dew, name: "Morning dew", description: "Mist and dew on a meadow at dawn", group: SCENES, fill: Fill::Solid, radius: 1.0, art: Some("dew"), cards: true, ..BASE },
    ThemeSpec { id: ThemeId::Savanna, name: "Savanna", description: "Acacia trees and animals walking by", group: SCENES, fill: Fill::Solid, radius: 0.9, art: Some("savanna"), cards: true, ..BASE },
    ThemeSpec { id: ThemeId::Cafe, name: "Morning coffee", description: "Cups with the steam rising", group: SCENES, fill: Fill::Solid, radius: 0.9, art: Some("cafe"), cards: true, ..BASE },
    ThemeSpec {
        id: ThemeId::Train,
        name: "Reunification train",
        description: "A train that crosses the dock end to end",
        group: SCENES,
        fill: Fill::Solid,
        radius: 0.8,
        art: Some("train"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Tet,
        name: "Lunar New Year",
        description: "Peach blossoms falling past red lanterns",
        group: FESTIVE,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("tet"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Sweater,
        name: "Christmas sweater",
        description: "Knitted pattern with pines and falling snow",
        group: FESTIVE,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("sweater"),
        cards: true,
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
        cards: true,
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
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Hanoi,
        name: "Hanoi",
        description: "The Turtle Tower in the rain, willows and a red bridge",
        group: PLACES,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("hanoi"),
        cards: true,
        ..BASE
    },
    ThemeSpec { id: ThemeId::Saigon, name: "Saigon", description: "Towers, a bridge and motorbikes at night", group: PLACES, fill: Fill::Solid, radius: 0.9, art: Some("saigon"), cards: true, ..BASE },
    ThemeSpec {
        id: ThemeId::HoiAn,
        name: "Hoi An",
        description: "Yellow houses, lanterns and the Japanese bridge",
        group: PLACES,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("hoian"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::HaLong,
        name: "Ha Long Bay",
        description: "Limestone islands and a junk with red sails",
        group: PLACES,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("halong"),
        cards: true,
        ..BASE
    },
    ThemeSpec { id: ThemeId::Paris, name: "Paris", description: "The Eiffel Tower sparkling over grey roofs", group: PLACES, fill: Fill::Solid, radius: 0.9, art: Some("paris"), cards: true, ..BASE },
    ThemeSpec {
        id: ThemeId::London,
        name: "London",
        description: "Big Ben, Tower Bridge, a red bus and rain",
        group: PLACES,
        fill: Fill::Solid,
        radius: 0.8,
        art: Some("london"),
        cards: true,
        ..BASE
    },
    ThemeSpec { id: ThemeId::Tokyo, name: "Tokyo", description: "Tokyo Tower, neon signs and a fast train", group: PLACES, fill: Fill::Solid, radius: 0.8, art: Some("tokyo"), cards: true, ..BASE },
    ThemeSpec {
        id: ThemeId::NewYork,
        name: "New York",
        description: "Skyscrapers, a bridge and yellow taxis",
        group: PLACES,
        fill: Fill::Solid,
        radius: 0.8,
        art: Some("newyork"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Cyberpunk,
        name: "Cyberpunk",
        description: "Neon towers, flying cars and rain",
        group: WORLDS,
        fill: Fill::Solid,
        radius: 0.6,
        art: Some("cyberpunk"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Space,
        name: "Outer space",
        description: "Planets, stars, a rocket and shooting stars",
        group: WORLDS,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("space"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::Empire,
        name: "Empire",
        description: "A castle on the hills, knights and a catapult",
        group: WORLDS,
        fill: Fill::Solid,
        radius: 0.7,
        art: Some("empire"),
        cards: true,
        ..BASE
    },
    ThemeSpec { id: ThemeId::Dino, name: "Dinosaurs", description: "A volcano, ferns and dinosaurs passing by", group: WORLDS, fill: Fill::Solid, radius: 0.9, art: Some("dino"), cards: true, ..BASE },
    ThemeSpec {
        id: ThemeId::LacLong,
        name: "Lac Long Quan",
        description: "The pouch of a hundred eggs and the dragon of the sea",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("laclong"),
        cards: true,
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
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::ThanhGiong,
        name: "Saint Giong",
        description: "The iron horse that breathes fire",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 0.9,
        art: Some("thanhgiong"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::AuLac,
        name: "Au Lac",
        description: "The citadel of Co Loa and the Golden Turtle",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 0.8,
        art: Some("aulac"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::HaiBaTrung,
        name: "Trung Sisters",
        description: "Riding elephants into battle",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 0.9,
        art: Some("haibatrung"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::BachDang,
        name: "Bach Dang",
        description: "The stakes of the river at low tide",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 0.9,
        art: Some("bachdang"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::ThangLong,
        name: "Thang Long",
        description: "The golden dragon and the One Pillar Pagoda",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 1.0,
        art: Some("thanglong"),
        cards: true,
        ..BASE
    },
    ThemeSpec { id: ThemeId::ChamPa, name: "Champa", description: "The Po Klong Garai tower and a dancer", group: HISTORY, fill: Fill::Solid, radius: 0.8, art: Some("champa"), cards: true, ..BASE },
    ThemeSpec {
        id: ThemeId::QuangTrung,
        name: "Quang Trung",
        description: "Fire at the fort of Ngoc Hoi",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 0.8,
        art: Some("quangtrung"),
        cards: true,
        ..BASE
    },
    ThemeSpec {
        id: ThemeId::TrieuNguyen,
        name: "Nguyen dynasty",
        description: "The Thai Hoa palace and its mandarins",
        group: HISTORY,
        fill: Fill::Solid,
        radius: 0.8,
        art: Some("trieunguyen"),
        cards: true,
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
            Self::Slate => (true, rgb(0xF0A070), 0.95),
            Self::Wood => (false, rgb(0x9A4E14), 0.95),
            Self::Tile => (false, rgb(0x1F6B66), 0.95),
            Self::Lacquer => (true, rgb(0xE9BC5E), 0.95),
            Self::Graphite => (false, rgb(0x3A3836), 0.95),
            Self::Filament => (true, rgb(0xFF9A3D), 0.95),
            Self::Speakers => (true, rgb(0xE8731C), 0.95),
            Self::Riverside => (true, rgb(0xFFD27A), 0.95),
            Self::Aquarium => (true, rgb(0xF5C66A), 0.95),
            Self::Dew => (false, rgb(0x2F7A52), 0.95),
            Self::Savanna => (false, rgb(0x9A5A12), 0.95),
            Self::Cafe => (false, rgb(0x8A4B1F), 0.95),
            Self::Train => (true, rgb(0xFFD35A), 0.95),
            Self::Tet => (true, rgb(0xFFD36B), 0.95),
            Self::Sweater => (false, rgb(0xA82A32), 0.95),
            Self::OldTown => (false, rgb(0xB5521F), 0.95),
            Self::RiceField => (true, rgb(0xFFE27A), 0.95),
            Self::Hanoi => (true, rgb(0xF2C94C), 0.95),
            Self::Saigon => (true, rgb(0xFFB347), 0.95),
            Self::HoiAn => (false, rgb(0xB5651D), 0.95),
            Self::HaLong => (true, rgb(0xFFE27A), 0.95),
            Self::Paris => (false, rgb(0xA5473A), 0.95),
            Self::London => (true, rgb(0xFF8A80), 0.95),
            Self::Tokyo => (true, rgb(0xFF7AB8), 0.95),
            Self::NewYork => (true, rgb(0xFFD36B), 0.95),
            Self::Cyberpunk => (true, rgb(0xFF4FA0), 0.95),
            Self::Space => (true, rgb(0x9FC4FF), 0.95),
            Self::Empire => (false, rgb(0x8A2A1E), 0.95),
            Self::Dino => (true, rgb(0xFFB347), 0.95),
            Self::LacLong => (true, rgb(0xFFE27A), 0.95),
            Self::TrongDong => (true, rgb(0xFFD36B), 0.95),
            Self::ThanhGiong => (true, rgb(0xFFB347), 0.95),
            Self::AuLac => (false, rgb(0x8A5A12), 0.95),
            Self::HaiBaTrung => (true, rgb(0xFFD36B), 0.95),
            Self::BachDang => (true, rgb(0xFFC857), 0.95),
            Self::ThangLong => (false, rgb(0x1F6B55), 0.95),
            Self::ChamPa => (false, rgb(0x9A3A1E), 0.95),
            Self::QuangTrung => (true, rgb(0xFFC857), 0.95),
            Self::TrieuNguyen => (true, rgb(0xFFF0B0), 0.95),
        };
        let mut p = Palette::new(dark, accent, tint);
        match self {
            Self::Clear => {
                p.tint = (rgb(0x7FA4C4).alpha(0.26), rgb(0x2F5470).alpha(0.38));
                p.rim = (Color::WHITE.alpha(0.6), Color::WHITE.alpha(0.2));
            }
            Self::Frost => {
                p.tint = (rgb(0xF4FAFC).alpha(0.9), rgb(0xDDEBF0).alpha(0.94));
                p.solid = rgb(0xEEF3F5);
            }
            Self::Ink => {
                p.solid = rgb(0x101114);
                p.tint = (p.solid, p.solid);
                p.rim = (rgb(0xFF917A).alpha(0.3), rgb(0xFF917A).alpha(0.08));
            }
            Self::Halo => {
                p.solid = rgb(0x17150F);
                p.tint = (p.solid.alpha(0.88), rgb(0x100F0B).alpha(0.94));
                p.rim = (accent.alpha(0.5), accent.alpha(0.14));
                p.glow = accent.alpha(0.16);
            }
            // Materials with cards: the islands keep a card of their own, so the palette is made for the card, and the body may be anything.
            Self::Slate => {
                p.solid = rgb(0x302F2D);
                p.tint = (rgb(0x393836), rgb(0x2A2927));
                p.rim = (Color::WHITE.alpha(0.18), Color::WHITE.alpha(0.05));
            }
            Self::Wood => {
                p.solid = rgb(0xEFE3C8);
                p.tint = (rgb(0xF6ECD6), rgb(0xE9DBBC));
                p.rim = (rgb(0x5B4B3E).alpha(0.55), rgb(0x5B4B3E).alpha(0.3));
            }
            Self::Tile => {
                p.solid = rgb(0xF7EBD3);
                p.tint = (rgb(0xFBF2DE), rgb(0xF1E3C6));
                p.rim = (rgb(0x1F5155).alpha(0.85), rgb(0x1F5155).alpha(0.6));
            }
            Self::Lacquer => {
                p.solid = rgb(0x2A0D0B);
                p.tint = (rgb(0x3A1412), rgb(0x220A09));
                p.rim = (rgb(0xD9A94E).alpha(0.65), rgb(0xD9A94E).alpha(0.25));
                p.text = rgb(0xF6E3B8);
                p.dim = p.text.alpha(0.72);
                p.faint = p.text.alpha(0.5);
            }
            Self::Graphite => {
                p.solid = rgb(0xF4F0E6);
                p.tint = (rgb(0xFAF7EF), rgb(0xEFE9DA));
                p.rim = (rgb(0x2E2D2B).alpha(0.75), rgb(0x2E2D2B).alpha(0.5));
            }
            Self::Filament => {
                p.solid = rgb(0x1B1511);
                p.tint = (rgb(0x241B15), rgb(0x15100C));
                p.rim = (rgb(0xFFB56B).alpha(0.45), rgb(0xFFB56B).alpha(0.15));
                p.text = rgb(0xFFD9A8);
                p.dim = p.text.alpha(0.72);
                p.faint = p.text.alpha(0.5);
            }
            Self::Speakers => {
                p.solid = rgb(0x2A2B2D);
                p.tint = (rgb(0x35373A), rgb(0x232426));
                p.rim = (Color::WHITE.alpha(0.22), Color::WHITE.alpha(0.06));
            }
            Self::Tet => {
                p.solid = rgb(0x5E0A10);
                p.tint = (rgb(0x74101A), rgb(0x4C080D));
                p.rim = (rgb(0xFFD36B).alpha(0.7), rgb(0xFFD36B).alpha(0.3));
                p.text = rgb(0xFFEFC8);
                p.dim = p.text.alpha(0.72);
                p.faint = p.text.alpha(0.5);
            }
            Self::Sweater => {
                p.solid = rgb(0xF6EEDC);
                p.tint = (rgb(0xFBF5E8), rgb(0xEFE4CC));
                p.rim = (rgb(0x8E1F2B).alpha(0.7), rgb(0x8E1F2B).alpha(0.4));
            }
            Self::OldTown => {
                p.solid = rgb(0xF2E4CA);
                p.tint = (rgb(0xF8EDD8), rgb(0xE8D6B6));
                p.rim = (rgb(0x4A2824).alpha(0.8), rgb(0x4A2824).alpha(0.5));
            }
            Self::RiceField => {
                p.solid = rgb(0x1E3A22);
                p.tint = (rgb(0x28482C), rgb(0x172D1A));
                p.rim = (rgb(0xE6F5C0).alpha(0.55), rgb(0xE6F5C0).alpha(0.2));
            }
            Self::Riverside => {
                p.solid = rgb(0x123C45);
                p.tint = (rgb(0x1A4F59), rgb(0x0E323A));
                p.rim = (rgb(0x9EDCE0).alpha(0.5), rgb(0x9EDCE0).alpha(0.18));
            }
            Self::Dew => {
                p.solid = rgb(0xEAF4E6);
                p.tint = (rgb(0xF4FAF1), rgb(0xDCECD6));
                p.rim = (rgb(0x2F5A47).alpha(0.6), rgb(0x2F5A47).alpha(0.3));
            }
            Self::Savanna => {
                p.solid = rgb(0xF3E3BE);
                p.tint = (rgb(0xF9EDCF), rgb(0xE9D4A6));
                p.rim = (rgb(0x5A3A12).alpha(0.65), rgb(0x5A3A12).alpha(0.35));
            }
            Self::Cafe => {
                p.solid = rgb(0xF3E7D3);
                p.tint = (rgb(0xF9F0E0), rgb(0xE8D8BC));
                p.rim = (rgb(0x3B2A20).alpha(0.65), rgb(0x3B2A20).alpha(0.35));
            }
            Self::Train => {
                p.solid = rgb(0x15243A);
                p.tint = (rgb(0x1E3350), rgb(0x101C2E));
                p.rim = (Color::WHITE.alpha(0.32), Color::WHITE.alpha(0.1));
            }
            Self::Hanoi => {
                p.solid = rgb(0x143C3B);
                p.tint = (rgb(0x1C4D4B), rgb(0x0F3130));
                p.rim = (rgb(0xCDEFF0).alpha(0.45), rgb(0xCDEFF0).alpha(0.15));
            }
            Self::Saigon => {
                p.solid = rgb(0x1A1D2B);
                p.tint = (rgb(0x242839), rgb(0x131521));
                p.rim = (rgb(0xFFB347).alpha(0.5), rgb(0xFFB347).alpha(0.15));
            }
            Self::HoiAn => {
                p.solid = rgb(0xF6E8C4);
                p.tint = (rgb(0xFBF0D4), rgb(0xEBD8A8));
                p.rim = (rgb(0x5A3A12).alpha(0.7), rgb(0x5A3A12).alpha(0.4));
            }
            Self::HaLong => {
                p.solid = rgb(0x0F4457);
                p.tint = (rgb(0x16566B), rgb(0x0B3646));
                p.rim = (Color::WHITE.alpha(0.42), Color::WHITE.alpha(0.14));
            }
            Self::Paris => {
                p.solid = rgb(0xEDEAE4);
                p.tint = (rgb(0xF6F4EF), rgb(0xE0DCD3));
                p.rim = (rgb(0x424759).alpha(0.65), rgb(0x424759).alpha(0.35));
            }
            Self::London => {
                p.solid = rgb(0x24262E);
                p.tint = (rgb(0x2E313B), rgb(0x1C1D24));
                p.rim = (Color::WHITE.alpha(0.25), Color::WHITE.alpha(0.07));
            }
            Self::Tokyo => {
                p.solid = rgb(0x14162B);
                p.tint = (rgb(0x1D2040), rgb(0x0E1020));
                p.rim = (rgb(0xFF7AB8).alpha(0.55), rgb(0x4FD6FF).alpha(0.3));
            }
            Self::NewYork => {
                p.solid = rgb(0x24262B);
                p.tint = (rgb(0x2E3036), rgb(0x1B1D21));
                p.rim = (rgb(0xFFD36B).alpha(0.45), rgb(0xFFD36B).alpha(0.15));
            }
            Self::Cyberpunk => {
                p.solid = rgb(0x120C26);
                p.tint = (rgb(0x1C1338), rgb(0x0C0820));
                p.rim = (rgb(0x4FD6FF).alpha(0.6), rgb(0xFF4FA0).alpha(0.3));
            }
            Self::Space => {
                p.solid = rgb(0x0B1230);
                p.tint = (rgb(0x141C42), rgb(0x070C22));
                p.rim = (rgb(0x9FC4FF).alpha(0.5), rgb(0x9FC4FF).alpha(0.15));
            }
            Self::Empire => {
                p.solid = rgb(0xEBDDBE);
                p.tint = (rgb(0xF3E8CC), rgb(0xDFCEA6));
                p.rim = (rgb(0x3F3328).alpha(0.7), rgb(0x3F3328).alpha(0.4));
            }
            Self::Dino => {
                p.solid = rgb(0x231D16);
                p.tint = (rgb(0x2E261D), rgb(0x1A1510));
                p.rim = (rgb(0xFFB347).alpha(0.5), rgb(0xFFB347).alpha(0.15));
            }
            Self::LacLong => {
                p.solid = rgb(0x0F4A5C);
                p.tint = (rgb(0x165F75), rgb(0x0A3A4A));
                p.rim = (rgb(0xE8C15A).alpha(0.6), rgb(0xE8C15A).alpha(0.2));
            }
            Self::TrongDong => {
                p.solid = rgb(0x2E2410);
                p.tint = (rgb(0x3C3016), rgb(0x231A0A));
                p.rim = (rgb(0xFFD36B).alpha(0.55), rgb(0xFFD36B).alpha(0.18));
            }
            Self::ThanhGiong => {
                p.solid = rgb(0x232A12);
                p.tint = (rgb(0x2E3718), rgb(0x1A200C));
                p.rim = (rgb(0xFFB347).alpha(0.5), rgb(0xFFB347).alpha(0.15));
            }
            Self::AuLac => {
                p.solid = rgb(0xEFE0C2);
                p.tint = (rgb(0xF6EBD2), rgb(0xE2D0A8));
                p.rim = (rgb(0x543C20).alpha(0.7), rgb(0x543C20).alpha(0.4));
            }
            Self::HaiBaTrung => {
                p.solid = rgb(0x3A1226);
                p.tint = (rgb(0x4A1A32), rgb(0x2C0C1C));
                p.rim = (rgb(0xE8C15A).alpha(0.65), rgb(0xE8C15A).alpha(0.2));
            }
            Self::BachDang => {
                p.solid = rgb(0x12303A);
                p.tint = (rgb(0x1B424F), rgb(0x0D252E));
                p.rim = (rgb(0xCDEFF0).alpha(0.45), rgb(0xCDEFF0).alpha(0.15));
            }
            Self::ThangLong => {
                p.solid = rgb(0xF4EBD2);
                p.tint = (rgb(0xFAF3DE), rgb(0xE9DDBC));
                p.rim = (rgb(0x8A6A1E).alpha(0.8), rgb(0x8A6A1E).alpha(0.5));
            }
            Self::ChamPa => {
                p.solid = rgb(0xF1DEC0);
                p.tint = (rgb(0xF8EAD0), rgb(0xE4CEA6));
                p.rim = (rgb(0x6A3820).alpha(0.7), rgb(0x6A3820).alpha(0.4));
            }
            Self::QuangTrung => {
                p.solid = rgb(0x2A0F0C);
                p.tint = (rgb(0x3A1814), rgb(0x1E0A08));
                p.rim = (rgb(0xFF8A3A).alpha(0.55), rgb(0xFF8A3A).alpha(0.18));
            }
            Self::TrieuNguyen => {
                p.solid = rgb(0x2A2008);
                p.tint = (rgb(0x382C0E), rgb(0x1E1606));
                p.rim = (rgb(0xE8C15A).alpha(0.6), rgb(0xE8C15A).alpha(0.2));
            }
            // Painted bodies: the colour here is the middle of what the shell paints, so that the text on it can be checked.
            Self::Aquarium => {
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
            Self::Graphite => 0xE2DCCE,
            Self::Filament => 0x161009,
            Self::Speakers => 0xB6B8BB,
            Self::Riverside => 0x265D68,
            Self::Aquarium => 0x0E3E4A,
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
            Self::HaLong => 0x16627C,
            Self::Paris => 0x393D4D,
            Self::London => 0x3B3B41,
            Self::Tokyo => 0x1F2339,
            Self::NewYork => 0x2D2F36,
            Self::Cyberpunk => 0x120D24,
            Self::Space => 0x0F1530,
            Self::Empire => 0x4C3E30,
            Self::Dino => 0x403A2A,
            Self::LacLong => 0x1A677B,
            Self::TrongDong => 0x724F20,
            Self::ThanhGiong => 0x525C28,
            Self::AuLac => 0x674828,
            Self::HaiBaTrung => 0x722D48,
            Self::BachDang => 0x265866,
            Self::ThangLong => 0x256153,
            Self::ChamPa => 0x824C2B,
            Self::QuangTrung => 0x662A21,
            Self::TrieuNguyen => 0x745617,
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
