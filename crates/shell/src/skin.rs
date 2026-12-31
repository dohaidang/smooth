//! What is painted on the strip of the bar and above it: the body (a material or a colour with a pattern) and a still scene
//! that stands on it. Everything here is drawn once with the painter into a layer; what moves is the business of `stage`.
//! The colours of a body are close to `ThemeId::body` in `core`, which is what the palette is checked against.
use crate::places::{self, Place};
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color};
use smooth_core::{rect, Rect};

/// How high the scene stands above the bar, in units of the interface.
pub const SCENE: f32 = 40.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pattern {
    Waves,
    Slate,
    Wood,
    Tile,
    Lacquer,
    Hatch,
    Filament,
    Mesh,
    Water,
    Dew,
    Rails,
    Coins,
    Knit,
    Brick,
    Grass,
}

/// What the stage puts on the scene and keeps moving.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Riverside,
    Aquarium,
    Speakers,
    Dew,
    Savanna,
    Cafe,
    Train,
    Tet,
    Sweater,
    OldTown,
    RiceField,
    /// One of the places: a landmark, a skyline, what passes, and perhaps rain.
    Place(Place),
}

#[derive(Clone, Copy, PartialEq)]
enum Landmark {
    /// The One Pillar Pagoda, towers and pavilions.
    Pagoda,
    /// A bronze drum rising from behind, and stilt houses.
    Drum,
}

/// A landscape: hills, trees and buildings.
#[derive(Clone, Copy)]
pub struct Land {
    far: Color,
    near: Color,
    tree: Color,
    wood: Color,
    roof: Color,
    sun: Color,
    landmark: Landmark,
}

#[derive(Clone, Copy)]
pub struct Skin {
    pub body: (Color, Color),
    /// The colour of the lines and dots of the pattern.
    pub tone: Color,
    pub pattern: Pattern,
    pub land: Option<Land>,
    pub stage: Option<Kind>,
}

const NONE: Skin = Skin { body: (rgb(0), rgb(0)), tone: rgb(0), pattern: Pattern::Waves, land: None, stage: None };

/// The skin of that name, if there is one.
pub fn named(name: &str) -> Option<Skin> {
    Some(match name.trim().to_lowercase().as_str() {
        "thang-long" => Skin {
            body: (rgb(0x2f8f83), rgb(0x1b5a5a)),
            tone: rgb(0xbfe9dc).alpha(0.22),
            land: Some(Land { far: rgb(0xe9b99a), near: rgb(0x8cc4a0), tree: rgb(0x2e7d4f), wood: rgb(0x6b3a2a), roof: rgb(0xb5442f), sun: rgb(0xffd27a), landmark: Landmark::Pagoda }),
            ..NONE
        },
        "trong-dong" => Skin {
            body: (rgb(0x8a6a2f), rgb(0x4e3a18)),
            tone: rgb(0xf0d58a).alpha(0.2),
            land: Some(Land { far: rgb(0xc9a45c), near: rgb(0x9a7a3a), tree: rgb(0x4f6b2f), wood: rgb(0x3b2a14), roof: rgb(0xd8b45a), sun: rgb(0xe6c36a), landmark: Landmark::Drum }),
            ..NONE
        },
        "slate" => Skin { body: (rgb(0x3a4046), rgb(0x262b30)), tone: rgb(0xffffff), pattern: Pattern::Slate, ..NONE },
        "wood" => Skin { body: (rgb(0x6f4626), rgb(0x4a2e18)), tone: rgb(0x2a170a), pattern: Pattern::Wood, ..NONE },
        "tile" => Skin { body: (rgb(0xefe3cc), rgb(0xe2d2b4)), tone: rgb(0x1f6f8b), pattern: Pattern::Tile, ..NONE },
        "lacquer" => Skin { body: (rgb(0x8e1b1b), rgb(0x4a0c10)), tone: rgb(0xe8c15a), pattern: Pattern::Lacquer, ..NONE },
        "graphite" => Skin { body: (rgb(0x44464a), rgb(0x2e3033)), tone: rgb(0xffffff), pattern: Pattern::Hatch, ..NONE },
        "filament" => Skin { body: (rgb(0x1c1510), rgb(0x120d09)), tone: rgb(0xffb347), pattern: Pattern::Filament, ..NONE },
        "speakers" => Skin { body: (rgb(0x2b2d31), rgb(0x1c1d20)), tone: rgb(0x7ce0a3), pattern: Pattern::Mesh, stage: Some(Kind::Speakers), ..NONE },
        "riverside" => Skin {
            body: (rgb(0x2d6f7a), rgb(0x1d4a55)),
            tone: rgb(0xcdeff0).alpha(0.2),
            pattern: Pattern::Water,
            // The bank, in silhouette.
            land: Some(Land { far: rgb(0x2a4a52), near: rgb(0x1d3a40), tree: rgb(0x1f4d3a), wood: rgb(0x1a2a30), roof: rgb(0x2b1f22), sun: rgb(0xffd27a), landmark: Landmark::Pagoda }),
            stage: Some(Kind::Riverside),
        },
        "aquarium" => Skin { body: (rgb(0x14515b), rgb(0x082b38)), tone: rgb(0x91e4dd).alpha(0.08), pattern: Pattern::Water, stage: Some(Kind::Aquarium), ..NONE },
        "dew" => Skin { body: (rgb(0x3a6b53), rgb(0x244a38)), tone: rgb(0xd8f5e0), pattern: Pattern::Dew, stage: Some(Kind::Dew), ..NONE },
        "savanna" => Skin { body: (rgb(0x7a5a2a), rgb(0x5a4018)), tone: rgb(0xf5d18a).alpha(0.16), pattern: Pattern::Water, stage: Some(Kind::Savanna), ..NONE },
        "cafe" => Skin { body: (rgb(0x4a3426), rgb(0x2f2018)), tone: rgb(0x1e120a), pattern: Pattern::Wood, stage: Some(Kind::Cafe), ..NONE },
        "train" => Skin { body: (rgb(0x35557a), rgb(0x233a58)), tone: rgb(0xdfe8f2), pattern: Pattern::Rails, stage: Some(Kind::Train), ..NONE },
        "tet" => Skin { body: (rgb(0xb3121a), rgb(0x7a0c12)), tone: rgb(0xffd36b), pattern: Pattern::Coins, stage: Some(Kind::Tet), ..NONE },
        "oldtown" => Skin { body: (rgb(0x6b3b33), rgb(0x4a2824)), tone: rgb(0xffffff), pattern: Pattern::Brick, stage: Some(Kind::OldTown), ..NONE },
        "ricefield" => Skin { body: (rgb(0x3b7a45), rgb(0x2a5a35)), tone: rgb(0xe6f5c0), pattern: Pattern::Grass, stage: Some(Kind::RiceField), ..NONE },
        "sweater" => Skin { body: (rgb(0x8e1f2b), rgb(0x65141e)), tone: rgb(0xfff1d6), pattern: Pattern::Knit, stage: Some(Kind::Sweater), ..NONE },
        other => return places::by_name(other).map(place_skin),
    })
}

/// The body under a place: a material that goes with it, in colours that the scene stands out against.
fn place_skin(place: Place) -> Skin {
    let (body, pattern, tone) = match place {
        Place::Hanoi => ((rgb(0x356a68), rgb(0x244a48)), Pattern::Water, rgb(0xcdeff0).alpha(0.18)),
        Place::Saigon => ((rgb(0x363c4d), rgb(0x262a37)), Pattern::Slate, rgb(0xffffff)),
        Place::HoiAn => ((rgb(0x7a5630), rgb(0x553a1e)), Pattern::Wood, rgb(0x2a170a)),
        Place::HaLong => ((rgb(0x1b7590), rgb(0x124f68)), Pattern::Water, rgb(0xdff8ff).alpha(0.18)),
        Place::Paris => ((rgb(0x424759), rgb(0x2f3342)), Pattern::Slate, rgb(0xffffff)),
        Place::London => ((rgb(0x44444c), rgb(0x303036)), Pattern::Slate, rgb(0xffffff)),
        Place::Tokyo => ((rgb(0x262a45), rgb(0x181b30)), Pattern::Rails, rgb(0xdfe8f2)),
        Place::NewYork => ((rgb(0x353840), rgb(0x25272d)), Pattern::Slate, rgb(0xffffff)),
        Place::Cyberpunk => ((rgb(0x1a1236), rgb(0x0b0818)), Pattern::Filament, rgb(0x4fd6ff)),
        Place::Space => ((rgb(0x131a3d), rgb(0x080b1c)), Pattern::Dew, rgb(0xbcd0ff)),
        Place::Empire => ((rgb(0x5a4a3a), rgb(0x3f3328)), Pattern::Slate, rgb(0xffffff)),
        Place::Dino => ((rgb(0x4f4a3a), rgb(0x353022)), Pattern::Slate, rgb(0xffffff)),
        Place::LacLong => ((rgb(0x20788c), rgb(0x15566a)), Pattern::Water, rgb(0xdff8ff).alpha(0.18)),
        Place::TrongDong => ((rgb(0x8a6a2a), rgb(0x5a4218)), Pattern::Coins, rgb(0xffd36b)),
        Place::ThanhGiong => ((rgb(0x62702f), rgb(0x434d1f)), Pattern::Dew, rgb(0xd8f5b0)),
        Place::AuLac => ((rgb(0x7a5a30), rgb(0x543c20)), Pattern::Slate, rgb(0xffffff)),
        Place::HaiBaTrung => ((rgb(0x8a3556), rgb(0x5a2038)), Pattern::Lacquer, rgb(0xe8c15a)),
        Place::BachDang => ((rgb(0x2f6a7a), rgb(0x1b4452)), Pattern::Water, rgb(0xcdeff0).alpha(0.2)),
        Place::ThangLong => ((rgb(0x2c6e60), rgb(0x1f5446)), Pattern::Lacquer, rgb(0xe8c15a)),
        Place::ChamPa => ((rgb(0x9a5430), rgb(0x6a3820)), Pattern::Slate, rgb(0xffffff)),
        Place::QuangTrung => ((rgb(0x7a3228), rgb(0x52201a)), Pattern::Slate, rgb(0xffffff)),
        Place::TrieuNguyen => ((rgb(0x86651e), rgb(0x634810)), Pattern::Coins, rgb(0xffe9a0)),
    };
    Skin { body, tone, pattern, land: None, stage: Some(Kind::Place(place)) }
}

impl Skin {
    /// Is there a still scene to put above the bar? A stage draws its own.
    pub fn has_scene(&self) -> bool {
        self.land.is_some() && self.stage.is_none()
    }
}

/// Always the same numbers for the same picture, so that a repaint changes nothing.
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

/// The body of the bar.
pub fn body(p: &Painter, s: &Skin) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, s.body.0), (1.0, s.body.1)], false);
    let mut rng = Rng(0x2545_f491);
    match s.pattern {
        Pattern::Waves => scales(p, &a, s.tone),
        Pattern::Slate => slate(p, &a, &mut rng, s.tone),
        Pattern::Wood => wood(p, &a, &mut rng, s.tone),
        Pattern::Tile => tiles(p, &a, s),
        Pattern::Lacquer => lacquer(p, &a, s.tone),
        Pattern::Hatch => hatch(p, &a, &mut rng, s.tone),
        Pattern::Filament => filament(p, &a, s.tone),
        Pattern::Mesh => mesh(p, &a, s.tone),
        Pattern::Water if s.stage == Some(Kind::Aquarium) => {
            // The quiet lower pane keeps labels legible; ornament belongs above the icons.
            for i in 0..(a.w / 120.0) as usize + 1 {
                let x = i as f32 * 120.0;
                p.contours(&[vec![(x, 0.0), (x + 15.0, 0.0), (x + 55.0, a.h), (x + 25.0, a.h)]], rect(0.0, 0.0, 0.0, 0.0), s.tone.alpha(0.035));
            }
            p.fill_gradient(rect(0.0, a.h - 5.0, a.w, 5.0), 0.0, &[(0.0, rgb(0x072b33).alpha(0.0)), (1.0, rgb(0x041b24))], false);
            p.fill(rect(0.0, a.h - 1.0, a.w, 0.6), 0.0, rgb(0x93d8d1).alpha(0.35));
        }
        Pattern::Water => water(p, &a, &mut rng, s.tone),
        Pattern::Dew => dew_body(p, &a, &mut rng, s.tone),
        Pattern::Rails => rails(p, &a, s.tone),
        Pattern::Coins => coins(p, &a, s.tone),
        Pattern::Knit => knit(p, &a, s.tone),
        Pattern::Brick => brick(p, &a, &mut rng),
        Pattern::Grass => grass(p, &a, &mut rng, s.tone),
    }
    p.fill(rect(0.0, 0.0, a.w, 1.5), 0.0, Color::WHITE.alpha(if s.pattern == Pattern::Tile { 0.5 } else { 0.12 }));
}

/// Rows of small waves.
fn scales(p: &Painter, a: &Rect, col: Color) {
    const PITCH: f32 = 22.0;
    let mut y = 9.0;
    let mut row = 0;
    while y < a.h + PITCH {
        let mut x = if row % 2 == 0 { 0.0 } else { PITCH / 2.0 } - PITCH;
        while x < a.w + PITCH {
            p.arc(x, y, PITCH / 2.0, 1.0, 0.25, 0.75, col);
            x += PITCH;
        }
        y += PITCH / 2.0;
        row += 1;
    }
}

/// Plates of stone with seams and a fine grit.
fn slate(p: &Painter, a: &Rect, rng: &mut Rng, white: Color) {
    let mut y = 0.0;
    while y < a.h {
        let h = rng.between(14.0, 22.0);
        p.fill(rect(0.0, y, a.w, 1.0), 0.0, Color::BLACK.alpha(0.28));
        let mut x = rng.between(0.0, 40.0);
        while x < a.w {
            p.fill(rect(x, y, 1.0, h), 0.0, Color::BLACK.alpha(0.22));
            p.fill(rect(x + 1.0, y + 1.0, 1.0, h - 1.0), 0.0, white.alpha(0.05));
            x += rng.between(36.0, 90.0);
        }
        y += h;
    }
    for _ in 0..(a.w * a.h / 70.0) as usize {
        p.circle(rng.between(0.0, a.w), rng.between(0.0, a.h), rng.between(0.3, 0.8), white.alpha(rng.between(0.03, 0.09)));
    }
}

/// Planks with grain and the odd knot.
fn wood(p: &Painter, a: &Rect, rng: &mut Rng, dark: Color) {
    const PLANK: f32 = 11.0;
    let mut y = 0.0;
    while y < a.h {
        for _ in 0..8 {
            let len = rng.between(40.0, 190.0);
            p.fill(rect(rng.between(-20.0, a.w), y + rng.between(1.5, PLANK - 1.5), len, 0.8), 0.0, dark.alpha(rng.between(0.08, 0.2)));
        }
        p.fill(rect(0.0, y, a.w, 1.0), 0.0, dark.alpha(0.55));
        p.fill(rect(0.0, y + 1.0, a.w, 1.0), 0.0, Color::WHITE.alpha(0.05));
        y += PLANK;
    }
    for _ in 0..(a.w / 260.0) as usize + 1 {
        let (x, y) = (rng.between(0.0, a.w), rng.between(4.0, a.h - 4.0));
        p.circle(x, y, 3.4, dark.alpha(0.35));
        p.circle(x, y, 1.8, dark.alpha(0.3));
    }
}

/// Encaustic tiles: two grounds in a chequer and a flower on each.
fn tiles(p: &Painter, a: &Rect, s: &Skin) {
    const T: f32 = 22.0;
    let (cols, rows) = ((a.w / T) as i32 + 1, (a.h / T) as i32 + 1);
    for j in 0..rows {
        for i in 0..cols {
            let (x, y) = (i as f32 * T, j as f32 * T);
            let (cx, cy) = (x + T / 2.0, y + T / 2.0);
            // Faint, so that the text of the islands on it stays easy to read.
            if (i + j) % 2 == 0 {
                p.fill(rect(x, y, T, T), 0.0, s.tone.alpha(0.07));
            }
            p.circle(cx, cy, 6.5, s.tone.alpha(0.13));
            p.circle(cx, cy, 3.4, s.body.0.alpha(0.7));
            for (dx, dy) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
                let (px, py) = (cx + dx * 9.0, cy + dy * 9.0);
                p.contours(&[vec![(0.0, -3.0), (2.5, 0.0), (0.0, 3.0), (-2.5, 0.0)]], rect(px, py, 0.0, 0.0), s.tone.alpha(0.16));
            }
            p.fill(rect(x, y, T, 0.7), 0.0, s.tone.alpha(0.14));
            p.fill(rect(x, y, 0.7, T), 0.0, s.tone.alpha(0.14));
        }
    }
}

/// A glossy surface with a gold line and slow clouds in gold.
fn lacquer(p: &Painter, a: &Rect, gold: Color) {
    let mut x = 18.0;
    let mut row = 0;
    while x < a.w + 40.0 {
        let y = if row % 2 == 0 { a.h * 0.62 } else { a.h * 0.8 };
        p.arc(x, y, 9.0, 1.0, 0.3, 0.7, gold.alpha(0.2));
        p.arc(x + 9.0, y, 6.0, 1.0, 0.3, 0.7, gold.alpha(0.2));
        x += 34.0;
        row += 1;
    }
    p.fill(rect(0.0, 2.5, a.w, 1.0), 0.0, gold.alpha(0.85));
    p.fill_gradient(rect(0.0, 0.0, a.w, a.h * 0.5), 0.0, &[(0.0, Color::WHITE.alpha(0.16)), (1.0, Color::WHITE.alpha(0.02))], false);
}

/// Pencil shading: fine slanting lines and a grain of paper.
fn hatch(p: &Painter, a: &Rect, rng: &mut Rng, white: Color) {
    let mut x = -a.h;
    while x < a.w {
        p.contours(&[vec![(x, 0.0), (x + 0.9, 0.0), (x + a.h + 0.9, a.h), (x + a.h, a.h)]], rect(0.0, 0.0, 0.0, 0.0), white.alpha(0.09));
        x += 5.0;
    }
    let mut x = 0.0;
    while x < a.w + a.h {
        p.contours(&[vec![(x, 0.0), (x - 0.7, 0.0), (x - a.h - 0.7, a.h), (x - a.h, a.h)]], rect(0.0, 0.0, 0.0, 0.0), white.alpha(0.05));
        x += rng.between(14.0, 30.0);
    }
}

/// How high the wire runs at a point `x` along the bar, from the bottom (0 to 1). It stays low, under the islands.
fn wire(x: f32) -> f32 {
    0.16 + 0.07 * (x * 0.012).sin() + 0.03 * (x * 0.041).sin()
}

/// A wire that glows: the same line drawn wide and faint, then narrow and bright, with a bead of light now and then.
fn filament(p: &Painter, a: &Rect, glow: Color) {
    let n = (a.w / 12.0) as usize + 2;
    let line: Vec<f32> = (0..n).map(|i| wire(i as f32 * 12.0)).collect();
    let band = rect(0.0, 0.0, a.w, a.h);
    for (w, k) in [(9.0, 0.05), (5.0, 0.1), (2.6, 0.25), (1.2, 0.9)] {
        p.chart(band, &line, w, glow.alpha(k), false);
    }
    let mut x = 60.0;
    while x < a.w {
        let y = a.h * (1.0 - wire(x));
        p.circle(x, y, 5.0, glow.alpha(0.18));
        p.circle(x, y, 2.0, rgb(0xfff1c9).alpha(0.95));
        x += 190.0;
    }
}

/// A speaker grille: a grid of holes, and a cone at each end.
fn mesh(p: &Painter, a: &Rect, accent: Color) {
    let mut y = 3.0;
    let mut row = 0;
    while y < a.h {
        let mut x = if row % 2 == 0 { 3.0 } else { 5.5 };
        while x < a.w {
            p.circle(x, y, 1.1, Color::BLACK.alpha(0.5));
            x += 5.0;
        }
        y += 4.5;
        row += 1;
    }
    for cx in [34.0, a.w - 34.0] {
        let cy = a.h / 2.0;
        p.circle(cx, cy, 25.0, Color::BLACK.alpha(0.55));
        p.circle(cx, cy, 22.0, rgb(0x3b3d42));
        p.circle(cx, cy, 15.0, rgb(0x2a2b2f));
        p.circle(cx, cy, 7.0, rgb(0x4a4c52));
        p.circle(cx, cy, 2.0, accent.alpha(0.8));
    }
}

/// Water: bands of light and a few ripples.
fn water(p: &Painter, a: &Rect, rng: &mut Rng, light: Color) {
    let mut y = 8.0;
    while y < a.h {
        let n = (a.w / 24.0) as usize + 2;
        let phase = rng.between(0.0, 6.0);
        let line: Vec<f32> = (0..n).map(|i| 0.5 + 0.35 * (i as f32 * 0.9 + phase).sin()).collect();
        p.chart(rect(0.0, y - 2.0, a.w, 4.0), &line, 0.9, light, false);
        y += 11.0;
    }
}

// ----- landscapes, still ---------------------------------------------------------------------------------------

/// What stands on the bar. It is `SCENE` high and as wide as the screen; its bottom edge is the top of the bar.
pub fn scene(p: &Painter, s: &Skin) {
    let (a, Some(l)) = (p.area(), s.land) else { return };
    sun(p, &l, &a, 0.74, 8.0, 1.0);
    bank(p, &a, &l);
}

/// Hills, then something big every so often, and trees between.
fn bank(p: &Painter, a: &Rect, l: &Land) {
    let base = a.h;
    hills(p, a, l.far, 14.0, 9.0, 0.011, 1.3);
    hills(p, a, l.near, 6.0, 5.0, 0.019, 4.1);
    let mut rng = Rng(0x9e37_79b9);
    let (step, mut k, mut x) = (420.0, 0, 150.0);
    let mut marks: Vec<f32> = vec![];
    while x < a.w - 60.0 {
        let at = x + rng.next() * 60.0;
        match (l.landmark, k % 3) {
            (Landmark::Pagoda, 0) => pillar_pagoda(p, l, at, base),
            (Landmark::Pagoda, 1) => tower(p, l, at, base),
            (Landmark::Drum, 0) => drum(p, l, at, base),
            _ => house(p, l, at, base),
        }
        marks.push(at);
        x += step;
        k += 1;
    }
    let mut x = 20.0;
    while x < a.w - 10.0 {
        x += 38.0 + rng.next() * 46.0;
        if marks.iter().all(|m| (m - x).abs() > 46.0) {
            tree(p, l, x, base, 0.8 + rng.next() * 0.6);
        }
    }
}

/// A sun, or a moon, with its halo. `at` is across the picture, `y` above the bottom.
fn sun(p: &Painter, l: &Land, a: &Rect, at: f32, y: f32, k: f32) {
    for (r, v) in [(30.0, 0.15), (22.0, 0.35), (15.0, 0.9)] {
        p.circle(a.w * at, a.h - y, r, l.sun.alpha(v * k));
    }
}

/// A hill line: `lift` above the ground on average, swinging by `swing`.
fn hills(p: &Painter, a: &Rect, col: Color, lift: f32, swing: f32, rate: f32, phase: f32) {
    let mut line = vec![(0.0, a.h)];
    let mut x = 0.0;
    while x <= a.w + 8.0 {
        let y = a.h - lift - swing * ((x * rate + phase).sin() * 0.6 + (x * rate * 2.7 + phase * 2.0).sin() * 0.4 + 1.0) / 2.0;
        line.push((x, y));
        x += 8.0;
    }
    line.push((a.w + 8.0, a.h));
    p.contours(&[line], rect(a.x, a.y, a.w, a.h), col);
}

fn tree(p: &Painter, l: &Land, x: f32, base: f32, k: f32) {
    p.fill(rect(x - 1.0, base - 9.0 * k, 2.0, 9.0 * k), 0.0, l.wood);
    p.circle(x, base - 12.0 * k, 6.5 * k, l.tree);
    p.circle(x - 3.5 * k, base - 9.0 * k, 4.5 * k, l.tree);
    p.circle(x + 3.5 * k, base - 9.5 * k, 4.5 * k, l.tree);
}

/// A roof with curled tips: wide at the eaves, narrow on top.
fn roof(p: &Painter, col: Color, x: f32, y: f32, w: f32, h: f32) {
    let (l, r) = (x - w / 2.0, x + w / 2.0);
    let shape = vec![(l - 3.0, y - 2.0), (l + 2.0, y + 1.0), (r - 2.0, y + 1.0), (r + 3.0, y - 2.0), (r - w * 0.18, y - h), (l + w * 0.18, y - h)];
    p.contours(&[shape], rect(0.0, 0.0, 0.0, 0.0), col);
}

/// The One Pillar Pagoda: a small hall on a single post.
fn pillar_pagoda(p: &Painter, l: &Land, x: f32, base: f32) {
    p.fill(rect(x - 2.5, base - 12.0, 5.0, 12.0), 0.0, l.wood);
    p.fill(rect(x - 10.0, base - 19.0, 20.0, 8.0), 0.0, l.wood);
    p.fill(rect(x - 7.0, base - 18.0, 14.0, 6.0), 0.0, l.roof.alpha(0.55));
    roof(p, l.roof, x, base - 19.0, 26.0, 8.0);
    roof(p, l.roof, x, base - 25.0, 16.0, 6.0);
    for dx in [-24.0, 22.0, 30.0] {
        p.circle(x + dx, base - 2.0, 2.5, rgb(0xf08fb0));
    }
}

/// A tower of stacked storeys, each smaller than the one below.
fn tower(p: &Painter, l: &Land, x: f32, base: f32) {
    let mut y = base;
    for i in 0..4 {
        let w = 16.0 - i as f32 * 3.0;
        p.fill(rect(x - w / 2.0 + 1.0, y - 7.0, w - 2.0, 7.0), 0.0, l.wood);
        roof(p, l.roof, x, y - 6.0, w + 4.0, 3.0);
        y -= 8.0;
    }
    p.fill(rect(x - 0.5, y - 5.0, 1.0, 5.0), 0.0, l.wood);
}

/// A stilt house with a broad roof.
fn house(p: &Painter, l: &Land, x: f32, base: f32) {
    for dx in [-8.0, -3.0, 3.0, 8.0] {
        p.fill(rect(x + dx - 0.7, base - 8.0, 1.4, 8.0), 0.0, l.wood);
    }
    p.fill(rect(x - 11.0, base - 14.0, 22.0, 6.0), 0.0, l.wood);
    roof(p, l.roof, x, base - 13.0, 32.0, 14.0);
}

/// Half of a bronze drum: rings around a star, the sun of the Dong Son drum.
fn drum(p: &Painter, l: &Land, x: f32, base: f32) {
    let dark = l.wood;
    p.circle(x, base, SCENE - 2.0, dark.alpha(0.5));
    for (r, c) in [(SCENE - 4.0, l.roof), (32.0, dark), (28.0, l.roof), (22.0, dark), (18.0, l.roof), (11.0, dark)] {
        p.circle(x, base, r, c);
    }
    for i in 0..14 {
        let t = (i as f32 + 0.5) / 14.0 * std::f32::consts::PI;
        let (sn, cs) = t.sin_cos();
        let (x0, y0, x1, y1) = (x - cs * 12.0, base - sn * 12.0, x - cs * 17.0, base - sn * 17.0);
        p.contours(&[vec![(x0 - 1.0, y0), (x1, y1), (x0 + 1.0, y0)]], rect(0.0, 0.0, 0.0, 0.0), l.roof);
    }
}

/// Drops of dew on the body, each with a spark of light.
fn dew_body(p: &Painter, a: &Rect, rng: &mut Rng, light: Color) {
    for _ in 0..(a.w * a.h / 260.0) as usize {
        let (x, y, r) = (rng.between(0.0, a.w), rng.between(2.0, a.h), rng.between(0.7, 1.9));
        p.circle(x, y, r, light.alpha(0.10));
        p.circle(x - r * 0.3, y - r * 0.3, r * 0.35, Color::WHITE.alpha(0.35));
    }
}

/// Two rails, and the sleepers between them.
fn rails(p: &Painter, a: &Rect, light: Color) {
    let mut x = 3.0;
    while x < a.w {
        p.fill(rect(x, a.h * 0.22, 4.0, a.h * 0.56), 0.0, Color::BLACK.alpha(0.25));
        x += 12.0;
    }
    for y in [a.h * 0.3, a.h * 0.7] {
        p.fill(rect(0.0, y, a.w, 1.6), 0.0, light.alpha(0.3));
        p.fill(rect(0.0, y + 1.6, a.w, 0.8), 0.0, Color::BLACK.alpha(0.3));
    }
}

// ----- scenes of the first batch: standing still, or given life by the stage -----------------------------------

/// A meadow at dawn: pale hills in the mist, a low sun, and blades of grass with a drop of dew here and there.
pub fn dew(p: &Painter) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xfde7c8).alpha(0.0)), (0.7, rgb(0xfbd9b0).alpha(0.28)), (1.0, rgb(0xcfe8c9).alpha(0.55))], false);
    for (r, v) in [(26.0, 0.12), (18.0, 0.28), (11.0, 0.7)] {
        p.circle(a.w * 0.8, a.h - 12.0, r, rgb(0xfff1c9).alpha(v));
    }
    hills(p, &a, rgb(0xa9cdb4), 12.0, 7.0, 0.009, 0.6);
    hills(p, &a, rgb(0x6fa889), 6.0, 5.0, 0.017, 2.4);
    let mut rng = Rng(0x0dd5_3a11);
    let mut x = 4.0;
    while x < a.w {
        let (h, lean) = (rng.between(5.0, 13.0), rng.between(-3.0, 3.0));
        p.contours(&[vec![(x - 0.9, a.h), (x + lean, a.h - h), (x + 0.9, a.h)]], rect(0.0, 0.0, 0.0, 0.0), rgb(0x3f8a5e).alpha(0.9));
        if rng.next() < 0.22 {
            p.circle(x + lean, a.h - h, 1.1, Color::WHITE.alpha(0.85));
        }
        x += rng.between(3.0, 7.0);
    }
}

/// Warm light over the plain, a few acacias, and the ground in two layers.
pub fn savanna(p: &Painter) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xffb45a).alpha(0.0)), (1.0, rgb(0xf4a259).alpha(0.5))], false);
    for (r, v) in [(34.0, 0.18), (24.0, 0.4), (16.0, 0.95)] {
        p.circle(a.w * 0.22, a.h - 6.0, r, rgb(0xffd27a).alpha(v));
    }
    hills(p, &a, rgb(0xb98945), 9.0, 6.0, 0.008, 0.3);
    hills(p, &a, rgb(0x8a6428), 4.0, 4.0, 0.015, 1.9);
    let mut rng = Rng(0xacac_1a01);
    let mut x = 90.0;
    while x < a.w - 40.0 {
        let k = rng.between(0.8, 1.3);
        p.fill(rect(x - k, a.h - 16.0 * k, 2.0 * k, 16.0 * k), 0.0, rgb(0x4a3216));
        let canopy = [(-16.0, -16.0), (-10.0, -21.0), (10.0, -21.0), (16.0, -16.0), (8.0, -18.0), (-8.0, -18.0)].map(|(dx, dy)| (x + dx * k, a.h + dy * k));
        p.contours(&[canopy.to_vec()], rect(0.0, 0.0, 0.0, 0.0), rgb(0x2f3d1c));
        x += rng.between(240.0, 420.0);
    }
}

/// An antelope, 28×16, looking to the right, or to the left when `flip`.
pub fn gazelle(p: &Painter, col: Color, flip: bool) {
    let a = p.area();
    let (kx, ky) = (a.w / 28.0, a.h / 16.0);
    let fx = |x: f32| if flip { a.w - x * kx } else { x * kx };
    let shape = |v: &[(f32, f32)]| v.iter().map(|&(x, y)| (fx(x), y * ky)).collect::<Vec<_>>();
    p.contours(&[shape(&[(5.0, 6.0), (19.0, 5.0), (21.0, 9.0), (5.0, 10.0)])], rect(0.0, 0.0, 0.0, 0.0), col);
    p.contours(&[shape(&[(19.0, 5.0), (24.0, 1.0), (26.0, 2.0), (22.0, 7.0)])], rect(0.0, 0.0, 0.0, 0.0), col);
    p.contours(&[shape(&[(24.0, 1.0), (28.0, 2.5), (26.0, 4.0)])], rect(0.0, 0.0, 0.0, 0.0), col);
    p.contours(&[shape(&[(5.0, 6.0), (1.0, 4.0), (5.5, 8.0)])], rect(0.0, 0.0, 0.0, 0.0), col);
    for x in [6.0, 9.0, 17.0, 20.0] {
        p.contours(&[shape(&[(x, 9.5), (x + 1.2, 9.5), (x + 0.9, 16.0), (x + 0.2, 16.0)])], rect(0.0, 0.0, 0.0, 0.0), col);
    }
    p.contours(&[shape(&[(24.5, 1.5), (24.0, -1.0), (25.2, 1.5)])], rect(0.0, 0.0, 0.0, 0.0), col);
}

/// Where the cups stand on the counter, in units from the left.
pub fn cups(width: f32) -> Vec<f32> {
    let mut v = vec![];
    let mut x = 160.0;
    while x < width - 60.0 {
        v.push(x);
        x += 300.0;
    }
    v
}

/// A counter with cups, and a plant between them.
pub fn cafe(p: &Painter) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xf6e3c8).alpha(0.0)), (1.0, rgb(0xf6e3c8).alpha(0.26))], false);
    let top = a.h - 3.0;
    p.fill(rect(0.0, top, a.w, 3.0), 0.0, rgb(0x8b5a2b));
    p.fill(rect(0.0, top, a.w, 1.0), 0.0, Color::WHITE.alpha(0.2));
    for x in cups(a.w) {
        p.contours(&[vec![(x - 9.0, top - 2.0), (x + 9.0, top - 2.0), (x + 7.0, top), (x - 7.0, top)]], rect(0.0, 0.0, 0.0, 0.0), rgb(0xf4efe6));
        p.contours(&[vec![(x - 6.0, top - 12.0), (x + 6.0, top - 12.0), (x + 5.0, top - 2.0), (x - 5.0, top - 2.0)]], rect(0.0, 0.0, 0.0, 0.0), rgb(0xfaf6ee));
        p.fill(rect(x - 5.0, top - 12.0, 10.0, 1.5), 0.0, rgb(0x5a3a22));
        p.stroke(rect(x + 5.0, top - 10.0, 4.5, 6.0), 2.2, 1.2, rgb(0xfaf6ee));
        // A plant halfway to the next cup.
        let px = x + 150.0;
        if px < a.w - 20.0 {
            p.contours(&[vec![(px - 4.0, top - 6.0), (px + 4.0, top - 6.0), (px + 3.0, top), (px - 3.0, top)]], rect(0.0, 0.0, 0.0, 0.0), rgb(0xb5603a));
            for lean in [-5.0, 0.0, 5.0] {
                p.contours(&[vec![(px - 1.0, top - 6.0), (px + lean, top - 17.0 + lean.abs() * 0.6), (px + 1.0, top - 6.0)]], rect(0.0, 0.0, 0.0, 0.0), rgb(0x3f8a5e));
            }
        }
    }
}

/// Old coins in rows: a ring with a square hole, in gold, and a gold line along the top.
fn coins(p: &Painter, a: &Rect, gold: Color) {
    let mut y = 8.0;
    let mut row = 0;
    while y < a.h + 8.0 {
        let mut x = if row % 2 == 0 { 8.0 } else { 20.0 };
        while x < a.w + 8.0 {
            p.stroke(rect(x - 6.0, y - 6.0, 12.0, 12.0), 6.0, 1.0, gold.alpha(0.2));
            p.fill(rect(x - 2.0, y - 2.0, 4.0, 4.0), 0.0, gold.alpha(0.16));
            x += 24.0;
        }
        y += 12.0;
        row += 1;
    }
    p.fill(rect(0.0, 2.5, a.w, 1.0), 0.0, gold.alpha(0.85));
}

/// Knitting: rows of small stitches, with a row of snowflakes and one of diamonds in cream, faint under the text.
fn knit(p: &Painter, a: &Rect, cream: Color) {
    let mut x = 0.0;
    while x < a.w {
        p.fill(rect(x, 0.0, 1.0, a.h), 0.0, Color::BLACK.alpha(0.08));
        x += 3.0;
    }
    let mut y = 0.0;
    while y < a.h {
        p.fill(rect(0.0, y, a.w, 1.0), 0.0, Color::BLACK.alpha(0.06));
        y += 3.0;
    }
    for (row, ry) in [a.h * 0.28, a.h * 0.76].into_iter().enumerate() {
        let mut x = if row == 0 { 10.0 } else { 22.0 };
        while x < a.w {
            if row == 0 {
                p.fill(rect(x - 4.0, ry - 0.5, 8.0, 1.0), 0.0, cream.alpha(0.28));
                p.fill(rect(x - 0.5, ry - 4.0, 1.0, 8.0), 0.0, cream.alpha(0.28));
                p.circle(x, ry, 1.2, cream.alpha(0.34));
            } else {
                p.contours(&[vec![(0.0, -4.0), (4.0, 0.0), (0.0, 4.0), (-4.0, 0.0)]], rect(x, ry, 0.0, 0.0), cream.alpha(0.2));
            }
            x += 24.0;
        }
    }
    p.fill(rect(0.0, 0.0, a.w, 2.5), 0.0, cream.alpha(0.45));
}

/// Where the lanterns hang, in units from the left.
pub fn lanterns(width: f32) -> Vec<f32> {
    (0..).map(|i| 80.0 + i as f32 * 170.0).take_while(|x| *x < width - 40.0).collect()
}

/// Peach blossom, and red lanterns hanging from the top with gold at the ends.
pub fn tet(p: &Painter) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xff6a5a).alpha(0.0)), (1.0, rgb(0xff8a5a).alpha(0.22))], false);
    let mut rng = Rng(0x0007_e724);
    let mut x = 40.0;
    while x < a.w {
        let k = rng.between(0.8, 1.2);
        let base = a.h;
        let wood = rgb(0x4a2a1a);
        p.contours(&[vec![(x - 1.6 * k, base), (x + 0.4 * k, base - 14.0 * k), (x + 1.6 * k, base - 14.0 * k), (x + 1.2 * k, base)]], rect(0.0, 0.0, 0.0, 0.0), wood);
        for dir in [-1.0, 1.0] {
            let (ex, ey) = (x + dir * 10.0 * k, base - 22.0 * k);
            p.contours(&[vec![(x, base - 10.0 * k), (ex, ey), (ex, ey - 1.0), (x + dir * 0.8, base - 11.5 * k)]], rect(0.0, 0.0, 0.0, 0.0), wood);
            for (t, r) in [(0.45, 2.0), (0.75, 2.4), (1.0, 2.6)] {
                let (fx, fy) = (x + dir * 10.0 * k * t, base - (10.0 + 12.0 * t) * k);
                p.circle(fx, fy, r * k, rgb(0xff9db8).alpha(0.95));
                p.circle(fx, fy, r * k * 0.4, rgb(0xffd36b));
            }
        }
        p.circle(x, base - 15.0 * k, 2.8 * k, rgb(0xffb3c7));
        x += rng.between(230.0, 330.0);
    }
    for x in lanterns(a.w) {
        let gold = rgb(0xe8c15a);
        p.fill(rect(x - 0.4, 0.0, 0.8, 5.0), 0.0, gold.alpha(0.9));
        p.fill(rect(x - 3.0, 5.0, 6.0, 1.5), 0.0, gold);
        p.fill(rect(x - 6.0, 6.5, 12.0, 13.0), 6.0, rgb(0xd9232d));
        p.fill(rect(x - 1.0, 6.5, 2.0, 13.0), 1.0, rgb(0xb3121a));
        p.fill(rect(x - 3.0, 19.5, 6.0, 1.5), 0.0, gold);
        p.fill(rect(x - 0.4, 21.0, 0.8, 8.0), 0.0, gold.alpha(0.9));
        p.circle(x, 29.5, 1.3, gold);
    }
}

/// Where the pines stand, in units from the left.
pub fn pines(width: f32) -> Vec<f32> {
    (0..).map(|i| 120.0 + i as f32 * 260.0).take_while(|x| *x < width - 50.0).collect()
}

/// Where the lights on a pine hang, from its middle and up from its foot, in units.
pub const PINE_LIGHTS: [(f32, f32); 3] = [(-4.0, 9.0), (3.0, 16.0), (-1.0, 23.0)];

/// Snow on the ground, pines with a star on top, and presents under them. The lights on them belong to the stage.
pub fn sweater(p: &Painter) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, Color::WHITE.alpha(0.0)), (1.0, rgb(0xdfeaff).alpha(0.22))], false);
    hills(p, &a, rgb(0xf4f8ff), 4.0, 3.0, 0.02, 1.1);
    let base = a.h - 2.0;
    for x in pines(a.w) {
        p.fill(rect(x - 1.5, base - 4.0, 3.0, 4.0), 0.0, rgb(0x5a3a22));
        for (w, top, low) in [(9.0, 16.0, 4.0), (7.0, 23.0, 12.0), (5.0, 31.0, 19.0)] {
            p.contours(&[vec![(x - w, base - low), (x + w, base - low), (x, base - top)]], rect(0.0, 0.0, 0.0, 0.0), if top > 25.0 { rgb(0x2a8157) } else { rgb(0x1f6b45) });
        }
        p.circle(x, base - 32.0, 1.6, rgb(0xffd36b));
        // Presents.
        for (dx, w, h, col) in [(14.0, 7.0, 6.0, 0xd9232d), (22.0, 5.0, 4.0, 0x2a6fb8)] {
            p.fill(rect(x + dx, base - h, w, h), 0.5, rgb(col));
            p.fill(rect(x + dx + w / 2.0 - 0.5, base - h, 1.0, h), 0.0, rgb(0xffd36b));
        }
    }
}

// ----- pixel art ------------------------------------------------------------------------------------------------

/// One pixel of pixel art, in units: a whole number of pixels of the screen, so that its edges are sharp at any scaling.
pub fn pixel(scale: f32) -> f32 {
    (2.0 * scale).round().max(1.0) / scale
}

/// Draw rows of characters as pixels. A space, or a character the palette does not know, is left empty.
fn art(p: &Painter, x: f32, y: f32, rows: &[&str], pal: &[(char, Color)]) {
    let u = pixel(p.scale);
    for (j, row) in rows.iter().enumerate() {
        for (i, ch) in row.chars().enumerate() {
            if let Some((_, c)) = pal.iter().find(|(k, _)| *k == ch) {
                p.fill(rect(x + i as f32 * u, y + j as f32 * u, u, u), 0.0, *c);
            }
        }
    }
}

/// How big a picture of these rows is, in units.
pub fn art_size(rows: &[&str], scale: f32) -> (f32, f32) {
    let u = pixel(scale);
    (rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as f32 * u, rows.len() as f32 * u)
}

const HOUSE: &[&str] = &[
    "....RRRR....",
    "...RRRRRR...",
    "..RRRRRRRR..",
    ".RRRRRRRRRR.",
    "RRRRRRRRRRRR",
    "DDDDDDDDDDDD",
    "WWWWWWWWWWWW",
    "WSSWWWWWWSSW",
    "WSSWWYYWWSSW",
    "WWWWWYYWWWWW",
    "WWWWWWWWWWWW",
    "WLWWWWWWWWLW",
    "WWWWWWWWWWWW",
    "WWWWDDDDWWWW",
    "WWWWDDKDWWWW",
    "WWWWDDDDWWWW",
];
const TREE: &[&str] = &["..GGG..", ".GGGGG.", "GGGGGGG", "GGGGGGG", ".GGGGG.", "...T...", "...T...", "...T..."];
pub const BIKE: &[&str] = &["....HH........", "...HHHH.......", "..HHHHHH......", "....SS........", "...BBBB.rr....", "...BBBBBrr....", "..MMMMMMMM....", ".WWMMMMMMMWW..", "WKKW....WKKW.."];
pub const BUFFALO: &[&str] = &["........K.K...", "..GGGGGGGGGGK.", ".GGGGGGGGGGGGG", ".GGGGGGGGGGGGG", ".GGGGGGGGGGGG.", ".GG.GG..GG.GG.", ".GG.GG..GG.GG.", ".KK.KK..KK.KK."];
pub const FARMER: &[&str] = &["..HH..", ".HHHH.", "HHHHHH", "..SS..", ".BBBB.", ".BBBB.", "..BB..", "..PP..", "..PP..", "..PP.."];
pub const EGRET: &[&str] = &["..W...W..", ".WWW.WWW.", "WWWWWWWWW", "...WWW..."];
pub const PIXEL_CLOUD: &[&str] = &["....WWWW........", "..WWWWWWWW.WWW..", ".WWWWWWWWWWWWWW.", "WWWWWWWWWWWWWWWW"];

pub fn bike(p: &Painter) {
    let pal = [('H', rgb(0xe9d8a6)), ('S', rgb(0xf0c8a0)), ('B', rgb(0x2a6fb8)), ('r', rgb(0xd9232d)), ('M', rgb(0xc0392b)), ('W', rgb(0x222222)), ('K', rgb(0x9a9a9a))];
    art(p, 0.0, 0.0, BIKE, &pal);
}
pub fn buffalo(p: &Painter) {
    art(p, 0.0, 0.0, BUFFALO, &[('G', rgb(0x4a4a52)), ('K', rgb(0x2a2a30))]);
}
pub fn farmer(p: &Painter) {
    art(p, 0.0, 0.0, FARMER, &[('H', rgb(0xe9d8a6)), ('S', rgb(0xf0c8a0)), ('B', rgb(0x6b4a22)), ('P', rgb(0x2a2a30))]);
}
pub fn egret(p: &Painter) {
    art(p, 0.0, 0.0, EGRET, &[('W', Color::WHITE)]);
}
pub fn pixel_cloud(p: &Painter) {
    art(p, 0.0, 0.0, PIXEL_CLOUD, &[('W', Color::WHITE.alpha(0.85))]);
}

/// Shophouses side by side with tiled roofs, now and then a tree, in the evening light.
pub fn old_town(p: &Painter) {
    let (a, u) = (p.area(), pixel(p.scale));
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xffb36b).alpha(0.0)), (1.0, rgb(0xffb36b).alpha(0.22))], false);
    let mut rng = Rng(0x01d7_0f11);
    let walls = [0xf2d16b, 0xe8a0a0, 0x8cc6c0, 0xf4e8c8, 0xd9b38c];
    let (mut x, mut k) = (0.0, 0);
    while x < a.w {
        let wall = rgb(walls[(rng.next() * walls.len() as f32) as usize % walls.len()]);
        let pal = [('R', rgb(0xb5502f)), ('D', rgb(0x4a2f27)), ('W', wall), ('S', rgb(0x4aa3c9)), ('Y', rgb(0xf2c230)), ('L', rgb(0xd9232d)), ('K', rgb(0xf2c230))];
        art(p, x, a.h - 16.0 * u, HOUSE, &pal);
        x += 12.0 * u;
        k += 1;
        if k % 4 == 0 {
            art(p, x, a.h - 8.0 * u, TREE, &[('G', rgb(0x2f7d4f)), ('T', rgb(0x5a3a22))]);
            x += 8.0 * u;
        }
    }
}

/// A sun made of squares, blue hills and terraces of rice in steps.
pub fn rice(p: &Painter) {
    let (a, u) = (p.area(), pixel(p.scale));
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xcfe8ff).alpha(0.0)), (1.0, rgb(0xcfe8ff).alpha(0.25))], false);
    let (cx, cy) = ((a.w * 0.78 / u).round() * u, 9.0 * u);
    for j in -6_i32..=6 {
        for i in -6_i32..=6 {
            let d = i * i + j * j;
            if d <= 25 {
                p.fill(rect(cx + i as f32 * u, cy + j as f32 * u, u, u), 0.0, rgb(0xffe27a));
            } else if d <= 36 {
                p.fill(rect(cx + i as f32 * u, cy + j as f32 * u, u, u), 0.0, rgb(0xffe27a).alpha(0.3));
            }
        }
    }
    let cols = (a.w / u) as i32 + 1;
    for col in 0..cols {
        let c = col as f32;
        let hills = 6 + ((c * 0.045).sin() * 2.0 + (c * 0.13).sin()).round() as i32;
        p.fill(rect(c * u, a.h - hills as f32 * u, u, hills as f32 * u), 0.0, rgb(0x6f8fb0));
        // Terraces: the edge of each is a lighter row on top of a darker field.
        let terraces = 3 + ((c * 0.07 + 1.0).sin() * 1.5).round() as i32;
        let top = a.h - terraces as f32 * u;
        p.fill(rect(c * u, top, u, terraces as f32 * u), 0.0, rgb(0x4e9a3e));
        p.fill(rect(c * u, top, u, u), 0.0, rgb(0x9ad06a));
        if terraces > 2 {
            p.fill(rect(c * u, top + 2.0 * u, u, u), 0.0, rgb(0x5fae4a));
        }
    }
}

/// Bricks of the street, three pixels high and six long, each a shade of its own.
fn brick(p: &Painter, a: &Rect, rng: &mut Rng) {
    let u = pixel(p.scale);
    let shades = [rgb(0x6b3b33), rgb(0x5e332d), rgb(0x73423a), rgb(0x7a4a40)];
    p.fill(*a, 0.0, rgb(0x3f221e));
    let (mut y, mut row) = (0.0, 0);
    while y < a.h {
        let mut x = if row % 2 == 0 { 0.0 } else { -3.0 * u };
        while x < a.w {
            p.fill(rect(x + u, y + u, 5.0 * u, 2.0 * u), 0.0, shades[(rng.next() * shades.len() as f32) as usize % shades.len()]);
            x += 6.0 * u;
        }
        y += 3.0 * u;
        row += 1;
    }
}

/// Grass in pixels: a lighter or darker square here and there, and a yellow flower now and then.
fn grass(p: &Painter, a: &Rect, rng: &mut Rng, light: Color) {
    let u = pixel(p.scale);
    let (cols, rows) = ((a.w / u) as i32 + 1, (a.h / u) as i32 + 1);
    for j in 0..rows {
        for i in 0..cols {
            let r = rng.next();
            let (x, y) = (i as f32 * u, j as f32 * u);
            if r < 0.02 {
                p.fill(rect(x, y, u, u), 0.0, rgb(0xf2c230));
            } else if r < 0.14 {
                p.fill(rect(x, y, u, u), 0.0, light.alpha(0.16));
            } else if r < 0.26 {
                p.fill(rect(x, y, u, u), 0.0, Color::BLACK.alpha(0.1));
            }
        }
    }
}

/// A petal, 4×5, as the shape of a heart without a dent.
pub fn petal(p: &Painter, col: Color) {
    let a = p.area();
    let (kx, ky) = (a.w / 5.0, a.h / 6.0);
    let pts = [(2.5, 0.0), (5.0, 2.5), (3.0, 6.0), (2.5, 5.2), (2.0, 6.0), (0.0, 2.5)].map(|(x, y)| (x * kx, y * ky));
    p.contours(&[pts.to_vec()], rect(0.0, 0.0, 0.0, 0.0), col);
}

/// A dot of light with a halo, for lights on a tree.
pub fn glow(p: &Painter, col: Color) {
    let a = p.area();
    p.circle(a.w / 2.0, a.h / 2.0, a.w * 0.5, col.alpha(0.3));
    p.circle(a.w / 2.0, a.h / 2.0, a.w * 0.22, col);
}

/// A spark of light on a drop: a point with a cross through it.
pub fn sparkle(p: &Painter) {
    let a = p.area();
    p.circle(a.w / 2.0, a.h / 2.0, a.w * 0.2, Color::WHITE);
    p.fill(rect(a.w / 2.0 - 0.3, 0.0, 0.6, a.h), 0.0, Color::WHITE.alpha(0.85));
    p.fill(rect(0.0, a.h / 2.0 - 0.3, a.w, 0.6), 0.0, Color::WHITE.alpha(0.85));
}

/// A puff of steam, as a few circles that fade into each other.
pub fn steam(p: &Painter) {
    let a = p.area();
    for (x, y, r) in [(0.5, 0.75, 0.26), (0.4, 0.5, 0.3), (0.6, 0.28, 0.24)] {
        p.circle(a.w * x, a.h * y, a.w * r, Color::WHITE.alpha(0.5));
    }
}

/// Hills, the sea of the coast far off, and the rails the train runs on.
pub fn rail_scene(p: &Painter) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xbfe0ff).alpha(0.0)), (1.0, rgb(0xbfe0ff).alpha(0.3))], false);
    hills(p, &a, rgb(0x5d7aa0), 17.0, 12.0, 0.006, 0.9);
    hills(p, &a, rgb(0x3f7a5a), 6.0, 5.0, 0.016, 2.2);
    p.fill(rect(0.0, a.h - 1.2, a.w, 1.2), 0.0, rgb(0x2a2a2a).alpha(0.85));
    let mut x = 2.0;
    while x < a.w {
        p.fill(rect(x, a.h - 2.6, 3.0, 1.4), 0.0, rgb(0x4a3a2a).alpha(0.8));
        x += 7.0;
    }
}

/// A train, 14 high, going to the right: a locomotive of 32 and as many carriages of 38 as the width has room for.
pub fn train(p: &Painter) {
    let a = p.area();
    let carriages = ((a.w - 32.0) / 38.0).max(0.0) as usize;
    for i in 0..carriages {
        let x = i as f32 * 38.0;
        p.fill(rect(x + 1.0, 2.0, 36.0, 9.0), 1.2, rgb(0x2b5fa8));
        p.fill(rect(x + 1.0, 6.4, 36.0, 1.6), 0.0, rgb(0xf2c230));
        for w in 0..5 {
            p.fill(rect(x + 4.0 + w as f32 * 6.6, 3.2, 4.2, 2.6), 0.5, rgb(0xcfe8ff));
        }
        p.fill(rect(x + 1.0, 1.4, 36.0, 1.0), 0.0, rgb(0x6c7a89));
        for wx in [6.0, 11.0, 26.0, 31.0] {
            p.circle(x + wx, 12.4, 1.6, rgb(0x1c1c1c));
        }
        p.fill(rect(x + 37.0, 9.0, 1.4, 0.8), 0.0, rgb(0x1c1c1c));
    }
    let x = carriages as f32 * 38.0;
    p.fill(rect(x + 1.0, 4.0, 22.0, 7.0), 1.0, rgb(0xc0392b));
    p.fill(rect(x + 17.0, 1.2, 9.0, 10.0), 1.0, rgb(0xa8301f));
    p.fill(rect(x + 18.5, 2.6, 4.5, 3.0), 0.5, rgb(0xcfe8ff));
    p.fill(rect(x + 5.0, 0.4, 3.0, 4.0), 0.0, rgb(0x2a2a2a));
    p.circle(x + 5.0, 0.2, 1.8, Color::WHITE.alpha(0.45));
    p.circle(x + 27.0, 8.0, 1.0, rgb(0xffe27a));
    for wx in [6.0, 12.0, 19.0, 26.0] {
        p.circle(x + wx, 12.4, 1.8, rgb(0x1c1c1c));
    }
}

/// What stands above the bar in a picture of it: the scene, or what a stage shows when nothing moves. For `--render`.
pub fn preview(p: &mut Painter, s: &Skin, hour: f32) {
    match s.stage {
        None => scene(p, s),
        Some(Kind::Riverside) => riverside(p, s, hour),
        Some(Kind::Aquarium) => {
            tank(p);
            let a = p.area();
            for (i, (at, y)) in [(0.13, 5.0), (0.33, 13.0), (0.52, 6.0), (0.72, 11.0), (0.90, 4.0)].into_iter().enumerate() {
                if a.w < 180.0 && i != 0 && i != 3 {
                    continue;
                }
                let at = if a.w < 180.0 {
                    if i == 0 {
                        0.28
                    } else {
                        0.74
                    }
                } else {
                    at
                };
                let col = rgb(FISH_COLOURS[i]);
                p.inner(rect(a.w * at - 16.0, y, 34.0, 23.0), |q| fish(q, col, i % 2 == 1));
            }
            for i in 0..(a.w / 170.0) as usize + 1 {
                for j in 0..3 {
                    let d = 2.0 + j as f32 * 0.6;
                    p.inner(rect(i as f32 * 170.0 + 60.0 + (j as f32 * 2.1).sin() * 3.0, 8.0 + j as f32 * 8.0, d, d), |q| bubble(q));
                }
            }
        }
        Some(Kind::Speakers) => {}
        Some(Kind::Dew) => dew(p),
        Some(Kind::Savanna) => {
            savanna(p);
            let a = p.area();
            for (at, flip) in [(0.3, false), (0.62, true)] {
                p.inner(rect(a.w * at, a.h - 17.0, 28.0, 16.0), |q| gazelle(q, rgb(0x5a3d1a), flip));
            }
        }
        Some(Kind::Cafe) => cafe(p),
        Some(Kind::Place(place)) => {
            places::scene(p, place);
            let a = p.area();
            for (i, v) in places::vehicles(place).into_iter().enumerate() {
                p.inner(rect(a.w * (0.3 + i as f32 * 0.18), a.h - v.size.1 - v.height, v.size.0, v.size.1), |q| (v.draw)(q, false));
            }
        }
        Some(Kind::Tet) => tet(p),
        Some(Kind::Sweater) => sweater(p),
        Some(Kind::OldTown) => {
            old_town(p);
            let (w, h) = art_size(BIKE, p.scale);
            let a = p.area();
            p.inner(rect(a.w * 0.35, a.h - h, w, h), |q| bike(q));
        }
        Some(Kind::RiceField) => {
            rice(p);
            let a = p.area();
            let (bw, bh) = art_size(BUFFALO, p.scale);
            p.inner(rect(a.w * 0.3, a.h - bh, bw, bh), |q| buffalo(q));
            let (fw, fh) = art_size(FARMER, p.scale);
            p.inner(rect(a.w * 0.55, a.h - fh, fw, fh), |q| farmer(q));
        }
        Some(Kind::Train) => {
            rail_scene(p);
            let a = p.area();
            let len = (a.w * 0.8).min(184.0);
            p.inner(rect(a.w * 0.1, a.h - 15.0, len, 14.0), |q| train(q));
        }
    }
}

// ----- scenes the stage keeps moving ---------------------------------------------------------------------------

/// The colours of the sky at an hour (0..24): the top and the horizon, and how dark it is (0 day, 1 night).
pub fn sky(hour: f32) -> (Color, Color, f32) {
    const KEYS: [(f32, u32, u32, f32); 7] = [
        (0.0, 0x0b1530, 0x1c2a52, 1.0),
        (5.0, 0x2a3a6a, 0xf2a07a, 0.6),
        (7.5, 0x7fc4f0, 0xcfe9f7, 0.0),
        (16.5, 0x6fa8e0, 0xf6d08a, 0.0),
        (19.0, 0x3b3a7a, 0xf08a5a, 0.5),
        (21.0, 0x0b1530, 0x1c2a52, 1.0),
        (24.0, 0x0b1530, 0x1c2a52, 1.0),
    ];
    let h = hour.rem_euclid(24.0);
    let i = KEYS.iter().rposition(|k| k.0 <= h).unwrap_or(0).min(KEYS.len() - 2);
    let (a, b) = (KEYS[i], KEYS[i + 1]);
    let t = ((h - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    (rgb(a.1).mix(rgb(b.1), t), rgb(a.2).mix(rgb(b.2), t), a.3 + (b.3 - a.3) * t)
}

/// The bank by the river at an hour: a sky that fades into the desktop, the sun or the moon, the bank, lamps when dark.
pub fn riverside(p: &Painter, s: &Skin, hour: f32) {
    let (a, Some(l)) = (p.area(), s.land) else { return };
    let (top, low, night) = sky(hour);
    p.fill_gradient(a, 0.0, &[(0.0, top.alpha(0.0)), (0.55, top.mix(low, 0.6).alpha(0.35)), (1.0, low.alpha(0.7))], false);
    // The sun walks from the left to the right between six and eighteen; the moon takes the rest of the day.
    let day = hour.rem_euclid(24.0);
    let (at, k, col) = if (6.0..18.0).contains(&day) { ((day - 6.0) / 12.0, 1.0 - night * 0.6, l.sun) } else { ((day + 6.0).rem_euclid(24.0) / 12.0, 0.9, rgb(0xe9eefb)) };
    let moon = Land { sun: col, ..l };
    sun(p, &moon, &a, 0.1 + at * 0.8, 10.0 + (at * std::f32::consts::PI).sin() * 14.0, k);
    bank(p, &a, &l);
    if night > 0.45 {
        let mut x = 90.0;
        while x < a.w {
            p.fill(rect(x - 0.5, a.h - 14.0, 1.0, 14.0), 0.0, l.wood);
            for (r, v) in [(9.0, 0.10), (5.5, 0.22), (2.4, 0.95)] {
                p.circle(x, a.h - 15.0, r, rgb(0xffd98a).alpha(v * night));
            }
            x += 170.0;
        }
    }
}

/// Warm fish are the focal point against the cool, planted tank. Shared by the preview and live stage.
pub const FISH_COLOURS: [u32; 6] = [0xf5a439, 0xe9eddf, 0xe87342, 0x78bfc5, 0xf1c85b, 0xdbe8dc];

/// A softly edged leaf; all geometry is cached in the still layer, never rebuilt per frame.
fn water_leaf(p: &Painter, start: (f32, f32), end: (f32, f32), width: f32, col: Color) {
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    let len = dx.hypot(dy).max(0.001);
    let mut points = Vec::with_capacity(18);
    for side in [-1.0, 1.0] {
        for step in 0..=8 {
            let t = if side < 0.0 { step as f32 / 8.0 } else { 1.0 - step as f32 / 8.0 };
            let swell = (t * std::f32::consts::PI).sin() * width * side;
            points.push((start.0 + dx * t - dy / len * swell, start.1 + dy * t + dx / len * swell));
        }
    }
    p.contours(&[points], rect(0.0, 0.0, 0.0, 0.0), col);
}

/// A planted glass aquarium: clear water, layered foliage and a fine gravel bed.
pub fn tank(p: &Painter) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0x387e87).alpha(0.94)), (0.35, rgb(0x226671)), (1.0, rgb(0x13444b))], false);
    // Slanting shafts of light, not repeated horizontal stripes.
    for i in 0..(a.w / 180.0) as usize + 1 {
        let x = i as f32 * 180.0 + 35.0;
        p.contours(&[vec![(x, 1.0), (x + 20.0, 1.0), (x + 62.0, a.h), (x + 33.0, a.h)]], rect(0.0, 0.0, 0.0, 0.0), rgb(0xb5efe2).alpha(0.055));
    }
    let mut rng = Rng(0x51ed_270b);
    let mut x = 8.0;
    while x < a.w {
        let base = a.h - 3.0;
        // Unequal clusters give the fish open water between planted islands.
        for stem in 0..5 {
            let sx = x + stem as f32 * 5.0;
            let h = rng.between(13.0, 33.0).min(a.h - 4.0);
            let lean = rng.between(-9.0, 9.0);
            let col = rgb([0x267f73, 0x559d76, 0x8bbd80, 0x366f62, 0xb29779][stem]);
            water_leaf(p, (sx, base), (sx + lean, base - h), 0.55, col);
            for leaf in 1..=5 {
                let t = leaf as f32 / 6.0;
                let root = (sx + lean * t, base - h * t);
                for side in [-1.0, 1.0] {
                    let span = (1.0 - t * 0.65) * 7.0;
                    let tip = (root.0 + side * span, root.1 - span * 0.8);
                    water_leaf(p, root, tip, span * 0.28, col);
                    water_leaf(p, root, tip, 0.18, rgb(0xd6e9a1).alpha(0.35));
                }
            }
        }
        // Subdued stone shoulders anchor the plants to the substrate.
        p.fill_gradient(rect(x + 7.0, base - 5.0, 17.0, 7.0), 3.0, &[(0.0, rgb(0x718d80)), (1.0, rgb(0x304d49))], false);
        x += rng.between(65.0, 125.0);
    }
    p.fill_gradient(rect(0.0, a.h - 3.0, a.w, 3.0), 0.0, &[(0.0, rgb(0x8d9b79)), (1.0, rgb(0x334d45))], false);
    for _ in 0..(a.w * 1.2) as usize {
        p.circle(rng.between(0.0, a.w), rng.between(a.h - 2.8, a.h - 0.4), rng.between(0.25, 0.65), rgb(0xe1d4a6).alpha(rng.between(0.15, 0.6)));
    }
    p.fill(rect(0.0, 0.0, a.w, 0.8), 0.0, rgb(0xd0fff4).alpha(0.8));
    p.fill(rect(0.0, 2.0, a.w, 0.5), 0.0, Color::WHITE.alpha(0.2));
    for i in 0..(a.w / 75.0) as usize {
        p.fill(rect(i as f32 * 75.0 + 12.0, 1.0, 24.0, 0.5), 0.0, Color::WHITE.alpha(0.45));
    }
}

/// A fish, looking to the right, or to the left when `flip`; it fills the area of the painter.
pub fn fish(p: &Painter, col: Color, flip: bool) {
    let a = p.area();
    let (w, h) = (a.w, a.h);
    let fx = |x: f32| if flip { w - x * w / 34.0 } else { x * w / 34.0 };
    let fy = |y: f32| y * h / 23.0;
    let polygon = |pts: &[(f32, f32)], c| p.contours(&[pts.iter().map(|&(x, y)| (fx(x), fy(y))).collect()], rect(0.0, 0.0, 0.0, 0.0), c);
    let cream = rgb(0xfff0cb);
    // Translucent fan tail, dorsal and ventral fins, each with fine rays.
    polygon(&[(12.0, 11.0), (7.0, 8.0), (1.0, 3.0), (2.5, 9.0), (4.0, 11.5), (2.0, 15.0), (1.0, 20.0), (8.0, 16.0), (12.0, 13.0)], col.mix(cream, 0.35).alpha(0.85));
    polygon(&[(13.0, 9.0), (12.0, 3.0), (17.0, 1.0), (23.0, 7.0)], col.mix(cream, 0.2));
    polygon(&[(13.0, 15.0), (15.0, 21.0), (20.0, 19.0), (24.0, 15.0)], col.mix(cream, 0.4).alpha(0.8));
    for y in [5.0, 8.0, 12.0, 16.0, 18.0] {
        water_leaf(p, (fx(11.0), fy(12.0)), (fx(2.5), fy(y)), 0.16 * h / 23.0, col.mix(Color::BLACK, 0.22).alpha(0.6));
    }
    // Horizontal chords form a smooth shaded body without new raster assets.
    for row in 0..24 {
        let t = row as f32 / 24.0;
        let y = 6.2 + t * 11.5;
        let half = (1.0 - (t * 2.0 - 1.0).powi(2)).max(0.0).sqrt() * 10.4;
        let shade = col.mix(cream, (t * 0.7).min(0.55));
        polygon(&[(21.0 - half, y), (21.0 + half, y), (21.0 + half, y + 0.6), (21.0 - half, y + 0.6)], shade);
    }
    for row in 0..3 {
        for c in 0..4 {
            let x = 14.0 + c as f32 * 2.8 + (row % 2) as f32;
            let y = 9.0 + row as f32 * 2.5;
            p.arc(fx(x), fy(y), h * 0.055, 0.35, 0.1, 0.45, col.mix(Color::BLACK, 0.22).alpha(0.45));
        }
    }
    water_leaf(p, (fx(25.0), fy(8.0)), (fx(24.0), fy(16.0)), w * 0.016, col.mix(Color::BLACK, 0.32).alpha(0.65));
    polygon(&[(22.0, 12.0), (17.0, 14.0), (16.0, 18.0), (21.0, 16.0)], cream.alpha(0.7));
    p.circle(fx(28.0), fy(10.4), h * 0.075, cream);
    p.circle(fx(28.4), fy(10.4), h * 0.046, rgb(0x172a2b));
    p.circle(fx(28.6), fy(10.0), h * 0.015, Color::WHITE);
}

pub fn boat(p: &Painter) {
    let a = p.area();
    let k = a.w / 28.0;
    let pts = |v: &[(f32, f32)]| v.iter().map(|(x, y)| (x * k, y * k)).collect::<Vec<_>>();
    p.contours(&[pts(&[(0.0, 8.0), (28.0, 8.0), (23.0, 13.0), (4.0, 13.0)])], rect(0.0, 0.0, 0.0, 0.0), rgb(0x3b2a22));
    p.contours(&[pts(&[(13.0, 0.0), (13.0, 7.0), (23.0, 7.0)])], rect(0.0, 0.0, 0.0, 0.0), rgb(0xf3e6c8).alpha(0.95));
    p.fill(rect(12.4 * k, 0.0, 0.8 * k, 8.0 * k), 0.0, rgb(0x3b2a22));
}

pub fn cloud(p: &Painter, alpha: f32) {
    let a = p.area();
    let (w, h) = (a.w, a.h);
    for (x, y, r) in [(0.22, 0.62, 0.3), (0.45, 0.45, 0.42), (0.68, 0.6, 0.32), (0.85, 0.7, 0.22)] {
        p.circle(w * x, h * y, h * r, Color::WHITE.alpha(alpha));
    }
}

pub fn bubble(p: &Painter) {
    let a = p.area();
    p.circle(a.w / 2.0, a.h / 2.0, a.w / 2.0 - 0.5, Color::WHITE.alpha(0.35));
    p.stroke(rect(0.5, 0.5, a.w - 1.0, a.h - 1.0), a.w / 2.0, 0.8, Color::WHITE.alpha(0.7));
}

/// A bar of the equaliser, standing on its bottom edge.
pub fn bar(p: &Painter, col: Color) {
    let a = p.area();
    p.fill_gradient(a, a.w / 2.0, &[(0.0, col), (1.0, col.alpha(0.55))], false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::themes::THEMES;

    /// What is painted is what the palette was checked against: the middle of the body is the colour `core` made the palette
    /// for, and the text of the palette is readable at both ends of it, however the theme is lit.
    #[test]
    fn every_painted_body_is_what_its_palette_was_checked_against() {
        let mut bad = vec![];
        for theme in THEMES {
            let Some(art) = theme.art else { continue };
            let skin = named(art).unwrap_or_else(|| panic!("{art} is not painted"));
            let pal = theme.id.palette(true, rgb(0x70bfff), 0.62);
            let mid = skin.body.0.mix(skin.body.1, 0.5);
            let near = |a: f32, b: f32| (a - b).abs() < 0.06;
            if !(near(mid.r, pal.solid.r) && near(mid.g, pal.solid.g) && near(mid.b, pal.solid.b)) {
                bad.push(format!("{art}: painted {} but checked on {}", mid.hex(), pal.solid.hex()));
            }
            for end in [skin.body.0, skin.body.1] {
                if pal.text.contrast(end) < 4.5 {
                    bad.push(format!("{art}: text on {} is only {:.2}", end.hex(), pal.text.contrast(end)));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn the_places_are_named_once() {
        let mut names: Vec<_> = places::ALL.iter().map(|(n, _)| *n).collect();
        names.sort_unstable();
        assert!(names.windows(2).all(|w| w[0] != w[1]), "{names:?}");
        for (name, _) in places::ALL {
            assert!(named(name).is_some(), "{name}");
        }
    }
}
