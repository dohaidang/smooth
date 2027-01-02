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
    /// Granite flagstones in mortar, on a slab with a front edge.
    Flagstone,
    /// A wooden tray: planks, a raised rim and a front face.
    Tray,
    /// Encaustic tiles in a frame.
    Encaustic,
    /// Red lacquer with gold leaf and eggshell.
    Gold,
    /// A pencil sketch on a page of paper.
    Pencil,
    /// Dark glass with a glowing tungsten wire along its lower edge.
    Bulb,
    /// Brushed aluminium with drivers and a strip of LEDs.
    Aluminium,
    /// A river in the evening.
    River,
    /// A meadow at dawn.
    Meadow,
    /// Dry ground with cracks and pebbles.
    Sand,
    /// A cafe table of walnut.
    Counter,
    /// A railway bed.
    Ballast,
    /// The jade water and ivory rim under the Hanoi waterfront illustration (`hanoi.rs`).
    Lake,
    /// A bay of green water.
    Bay,
    /// A canal with lanterns afloat.
    Canal,
    /// A zinc roof.
    Zinc,
    /// A wet street at night.
    Street(Street),
    /// A circuit board of neon.
    Circuit,
    /// Deep space.
    Nebula,
    /// A stone rampart with torches.
    Rampart,
    /// Basalt with lava and ferns.
    Magma,
    /// The sea of scales.
    DragonSea,
    /// Bronze of a drum.
    Bronze,
    /// A village road with bamboo.
    Village,
    /// A citadel of rammed earth.
    Citadel,
    /// A war banner.
    Banner,
    /// Low tide with stakes.
    Tidal,
    /// Glazed roof tiles.
    RoofTiles,
    /// Cham brick.
    ChamBrick,
    /// A burning palisade.
    Fort,
    /// A heap of cash.
    Mint,
    Water,
    /// Red silk with gold medallions and peach blossoms.
    Silk,
    /// Knitted wool with bands of snowflakes and diamonds.
    Wool,
    /// Pixel brick wall, lit windows and cobbles.
    Cobble,
    /// Pixel rice terraces.
    Terraces,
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
        "slate" => Skin { body: (rgb(0x9a9892), rgb(0x6f6d68)), tone: rgb(0xffffff), pattern: Pattern::Flagstone, ..NONE },
        "wood" => Skin { body: (rgb(0x8a5a34), rgb(0x6a4024)), tone: rgb(0x2a170a), pattern: Pattern::Tray, ..NONE },
        "tile" => Skin { body: (rgb(0xf3e6cc), rgb(0xe8d8b6)), tone: rgb(0x1f6b66), pattern: Pattern::Encaustic, ..NONE },
        "lacquer" => Skin { body: (rgb(0x9b1c14), rgb(0x3b080b)), tone: rgb(0xe2b04a), pattern: Pattern::Gold, ..NONE },
        "graphite" => Skin { body: (rgb(0xece7db), rgb(0xd8d2c2)), tone: rgb(0x3a3836), pattern: Pattern::Pencil, ..NONE },
        "filament" => Skin { body: (rgb(0x1d1611), rgb(0x0f0b08)), tone: rgb(0xff9a3d), pattern: Pattern::Bulb, ..NONE },
        "speakers" => Skin { body: (rgb(0xd3d5d7), rgb(0x9a9da1)), tone: rgb(0xe8731c), pattern: Pattern::Aluminium, stage: Some(Kind::Speakers), ..NONE },
        "riverside" => Skin {
            body: (rgb(0x2d6f7a), rgb(0x1d4a55)),
            tone: rgb(0xcdeff0).alpha(0.2),
            pattern: Pattern::River,
            // The bank, in silhouette.
            land: Some(Land { far: rgb(0x2a4a52), near: rgb(0x1d3a40), tree: rgb(0x1f4d3a), wood: rgb(0x1a2a30), roof: rgb(0x2b1f22), sun: rgb(0xffd27a), landmark: Landmark::Pagoda }),
            stage: Some(Kind::Riverside),
        },
        "aquarium" => Skin { body: (rgb(0x14515b), rgb(0x082b38)), tone: rgb(0x91e4dd).alpha(0.08), pattern: Pattern::Water, stage: Some(Kind::Aquarium), ..NONE },
        "dew" => Skin { body: (rgb(0x3a6b53), rgb(0x244a38)), tone: rgb(0xd8f5e0), pattern: Pattern::Meadow, stage: Some(Kind::Dew), ..NONE },
        "savanna" => Skin { body: (rgb(0x7a5a2a), rgb(0x5a4018)), tone: rgb(0xf5d18a).alpha(0.16), pattern: Pattern::Sand, stage: Some(Kind::Savanna), ..NONE },
        "cafe" => Skin { body: (rgb(0x4a3426), rgb(0x2f2018)), tone: rgb(0x1e120a), pattern: Pattern::Counter, stage: Some(Kind::Cafe), ..NONE },
        "train" => Skin { body: (rgb(0x35557a), rgb(0x233a58)), tone: rgb(0xdfe8f2), pattern: Pattern::Ballast, stage: Some(Kind::Train), ..NONE },
        "tet" => Skin { body: (rgb(0xb3121a), rgb(0x7a0c12)), tone: rgb(0xffd36b), pattern: Pattern::Silk, stage: Some(Kind::Tet), ..NONE },
        "oldtown" => Skin { body: (rgb(0x6b3b33), rgb(0x4a2824)), tone: rgb(0xffffff), pattern: Pattern::Cobble, stage: Some(Kind::OldTown), ..NONE },
        "ricefield" => Skin { body: (rgb(0x3b7a45), rgb(0x2a5a35)), tone: rgb(0xe6f5c0), pattern: Pattern::Terraces, stage: Some(Kind::RiceField), ..NONE },
        "sweater" => Skin { body: (rgb(0x8e1f2b), rgb(0x65141e)), tone: rgb(0xfff1d6), pattern: Pattern::Wool, stage: Some(Kind::Sweater), ..NONE },
        other => return places::by_name(other).map(place_skin),
    })
}

/// The body under a place: a material that goes with it, in colours that the scene stands out against.
fn place_skin(place: Place) -> Skin {
    let (body, pattern, tone) = match place {
        Place::Hanoi => ((rgb(0x4b8b72), rgb(0x244e43)), Pattern::Lake, rgb(0xe1ead0).alpha(0.4)),
        Place::Saigon => ((rgb(0x363c4d), rgb(0x262a37)), Pattern::Street(Street::Saigon), rgb(0xffffff)),
        Place::HoiAn => ((rgb(0x7a5630), rgb(0x553a1e)), Pattern::Canal, rgb(0x2a170a)),
        Place::HaLong => ((rgb(0x1b7590), rgb(0x124f68)), Pattern::Bay, rgb(0xdff8ff).alpha(0.18)),
        Place::Paris => ((rgb(0x424759), rgb(0x2f3342)), Pattern::Zinc, rgb(0xffffff)),
        Place::London => ((rgb(0x44444c), rgb(0x303036)), Pattern::Street(Street::London), rgb(0xffffff)),
        Place::Tokyo => ((rgb(0x262a45), rgb(0x181b30)), Pattern::Street(Street::Tokyo), rgb(0xdfe8f2)),
        Place::NewYork => ((rgb(0x353840), rgb(0x25272d)), Pattern::Street(Street::NewYork), rgb(0xffffff)),
        Place::Cyberpunk => ((rgb(0x1a1236), rgb(0x0b0818)), Pattern::Circuit, rgb(0x4fd6ff)),
        Place::Space => ((rgb(0x131a3d), rgb(0x080b1c)), Pattern::Nebula, rgb(0xbcd0ff)),
        Place::Empire => ((rgb(0x5a4a3a), rgb(0x3f3328)), Pattern::Rampart, rgb(0xffffff)),
        Place::Dino => ((rgb(0x4f4a3a), rgb(0x353022)), Pattern::Magma, rgb(0xffffff)),
        Place::LacLong => ((rgb(0x20788c), rgb(0x15566a)), Pattern::DragonSea, rgb(0xdff8ff).alpha(0.18)),
        Place::TrongDong => ((rgb(0x8a6a2a), rgb(0x5a4218)), Pattern::Bronze, rgb(0xffd36b)),
        Place::ThanhGiong => ((rgb(0x62702f), rgb(0x434d1f)), Pattern::Village, rgb(0xd8f5b0)),
        Place::AuLac => ((rgb(0x7a5a30), rgb(0x543c20)), Pattern::Citadel, rgb(0xffffff)),
        Place::HaiBaTrung => ((rgb(0x8a3556), rgb(0x5a2038)), Pattern::Banner, rgb(0xe8c15a)),
        Place::BachDang => ((rgb(0x2f6a7a), rgb(0x1b4452)), Pattern::Tidal, rgb(0xcdeff0).alpha(0.2)),
        Place::ThangLong => ((rgb(0x2c6e60), rgb(0x1f5446)), Pattern::RoofTiles, rgb(0xe8c15a)),
        Place::ChamPa => ((rgb(0x9a5430), rgb(0x6a3820)), Pattern::ChamBrick, rgb(0xffffff)),
        Place::QuangTrung => ((rgb(0x7a3228), rgb(0x52201a)), Pattern::Fort, rgb(0xffffff)),
        Place::TrieuNguyen => ((rgb(0x86651e), rgb(0x634810)), Pattern::Mint, rgb(0xffe9a0)),
    };
    Skin { body, tone, pattern, land: None, stage: Some(Kind::Place(place)) }
}

impl Skin {
    /// A scene's logical height, shared by the live stage, window bounds and offscreen renderer.
    pub fn scene_height(&self) -> f32 {
        if self.stage == Some(Kind::Place(Place::Hanoi)) {
            crate::hanoi::HEIGHT
        } else {
            SCENE
        }
    }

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
    let mut rng = Rng(0x2545_f491);
    // The materials paint all of the strip themselves, edges included.
    match s.pattern {
        Pattern::Flagstone => return flagstone(p, &a, &mut rng),
        Pattern::Tray => return tray(p, &a, &mut rng),
        Pattern::Encaustic => return encaustic(p, &a),
        Pattern::Gold => return gold_lacquer(p, &a, &mut rng),
        Pattern::Pencil => return pencil(p, &a, &mut rng),
        Pattern::Bulb => return bulb(p, &a),
        Pattern::Aluminium => return aluminium(p, &a, &mut rng, s.tone),
        Pattern::River => return river(p, &a, &mut rng),
        Pattern::DragonSea => return dragon_sea(p, &a, &mut rng),
        Pattern::Bronze => return bronze(p, &a, &mut rng),
        Pattern::Village => return village(p, &a, &mut rng),
        Pattern::Citadel => return citadel(p, &a, &mut rng),
        Pattern::Banner => return banner(p, &a, &mut rng),
        Pattern::Tidal => return tidal(p, &a, &mut rng),
        Pattern::RoofTiles => return roof_tiles(p, &a, &mut rng),
        Pattern::ChamBrick => return cham_brick(p, &a, &mut rng),
        Pattern::Fort => return fort(p, &a, &mut rng),
        Pattern::Mint => return mint(p, &a, &mut rng),
        Pattern::Circuit => return circuit(p, &a, &mut rng),
        Pattern::Nebula => return nebula(p, &a, &mut rng),
        Pattern::Rampart => return rampart(p, &a, &mut rng),
        Pattern::Magma => return magma(p, &a, &mut rng),
        Pattern::Lake => return crate::hanoi::body(p),
        Pattern::Bay => return bay(p, &a, &mut rng),
        Pattern::Canal => return canal(p, &a, &mut rng),
        Pattern::Zinc => return zinc(p, &a, &mut rng),
        Pattern::Street(kind) => return street(p, &a, &mut rng, kind),
        Pattern::Silk => return silk(p, &a, &mut rng),
        Pattern::Wool => return wool(p, &a),
        Pattern::Cobble => return cobble(p, &a, &mut rng),
        Pattern::Terraces => return terraces(p, &a, &mut rng),
        Pattern::Meadow => return meadow(p, &a, &mut rng),
        Pattern::Sand => return sand(p, &a, &mut rng),
        Pattern::Counter => return counter(p, &a, &mut rng),
        Pattern::Ballast => return ballast(p, &a, &mut rng),
        _ => {}
    }
    p.fill_gradient(a, 0.0, &[(0.0, s.body.0), (1.0, s.body.1)], false);
    match s.pattern {
        Pattern::Waves => scales(p, &a, s.tone),
        Pattern::Flagstone
        | Pattern::Tray
        | Pattern::Encaustic
        | Pattern::Gold
        | Pattern::Pencil
        | Pattern::Bulb
        | Pattern::Aluminium
        | Pattern::River
        | Pattern::Meadow
        | Pattern::Sand
        | Pattern::Counter
        | Pattern::Ballast
        | Pattern::Silk
        | Pattern::Wool
        | Pattern::Cobble
        | Pattern::Terraces
        | Pattern::Lake
        | Pattern::Bay
        | Pattern::Canal
        | Pattern::Zinc
        | Pattern::Street(_)
        | Pattern::Circuit
        | Pattern::Nebula
        | Pattern::Rampart
        | Pattern::Magma
        | Pattern::DragonSea
        | Pattern::Bronze
        | Pattern::Village
        | Pattern::Citadel
        | Pattern::Banner
        | Pattern::Tidal
        | Pattern::RoofTiles
        | Pattern::ChamBrick
        | Pattern::Fort
        | Pattern::Mint => {}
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
    }
    p.fill(rect(0.0, 0.0, a.w, 1.5), 0.0, Color::WHITE.alpha(0.12));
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

// ----- materials ------------------------------------------------------------------------------------------------
//
// Four materials that fill the strip of the bar and are meant to be looked at: they have an edge, a thickness and a light. The
// islands keep a card of their own on them (`ThemeSpec::cards`), so that nothing here has to be quiet for the text to be read.

/// A polygon filled with a colour, in the coordinates of the painter.
fn shape(p: &Painter, pts: &[(f32, f32)], col: Color) {
    p.contours(&[pts.to_vec()], rect(0.0, 0.0, 0.0, 0.0), col);
}

/// A gradient across a rectangle from its top to its bottom.
fn shade(p: &Painter, r: Rect, top: Color, bottom: Color) {
    p.fill_gradient(r, 0.0, &[(0.0, top), (1.0, bottom)], false);
}

/// A line that wanders, for `chart`: a slow wave and a faster one on it, from 0 to 1 around the middle.
fn wander(rng: &mut Rng, n: usize, amp: f32) -> Vec<f32> {
    let (f1, f2) = (rng.between(0.08, 0.22), rng.between(0.3, 0.7));
    let (p1, p2) = (rng.between(0.0, std::f32::consts::TAU), rng.between(0.0, std::f32::consts::TAU));
    (0..n).map(|i| 0.5 + amp * (i as f32 * f1 + p1).sin() + 0.4 * amp * (i as f32 * f2 + p2).sin()).collect()
}

/// A slab of granite, seen from above and a little from the front: flagstones of every size set in dark mortar, each a little different
/// in tone, edge and grain, with clouds of tone and flecks over all of them, and the front of the slab, which shows how thick it is.
fn flagstone(p: &Painter, a: &Rect, rng: &mut Rng) {
    let edge = 5.0;
    let top = a.h - edge;
    p.fill(rect(0.0, 0.0, a.w, top), 0.0, rgb(0x46443f));
    let mut y = 0.0;
    while y < top - 2.0 {
        let h = rng.between(19.0, 30.0).min(top - y);
        let mut x = -rng.between(0.0, 60.0);
        while x < a.w {
            let w = rng.between(56.0, 160.0);
            stone(p, x + 1.0, y + 1.0, w - 2.0, h - 2.0, rng);
            x += w;
        }
        y += h;
    }
    for _ in 0..(a.w / 26.0) as usize {
        let col = if rng.next() < 0.5 { Color::WHITE } else { Color::BLACK };
        p.circle(rng.between(0.0, a.w), rng.between(0.0, top), rng.between(8.0, 24.0), col.alpha(rng.between(0.025, 0.055)));
    }
    for _ in 0..(a.w * top / 40.0) as usize {
        let col = if rng.next() < 0.5 { Color::WHITE.alpha(rng.between(0.10, 0.30)) } else { Color::BLACK.alpha(rng.between(0.10, 0.28)) };
        p.circle(rng.between(0.0, a.w), rng.between(0.0, top), rng.between(0.25, 0.7), col);
    }
    // A few veins that cross a stone, thin and soft.
    for _ in 0..(a.w / 140.0) as usize {
        let (x, y, len) = (rng.between(0.0, a.w), rng.between(2.0, (top - 12.0).max(3.0)), rng.between(30.0, 90.0));
        let line = wander(rng, 9, 0.18);
        let col = if rng.next() < 0.5 { Color::WHITE.alpha(0.16) } else { Color::BLACK.alpha(0.16) };
        p.chart(rect(x, y, len, 10.0), &line, 0.5, col, false);
    }
    // The light comes from above: lighter at the back of the slab and darker at the front.
    shade(p, rect(0.0, 0.0, a.w, top), Color::WHITE.alpha(0.10), Color::BLACK.alpha(0.12));
    // The front of the slab: its lit lip, the dark line under it, and the face that is darker towards the bottom.
    shade(p, rect(0.0, top, a.w, edge), rgb(0x8b8984), rgb(0x4d4b46));
    p.fill(rect(0.0, top, a.w, 1.0), 0.0, Color::WHITE.alpha(0.38));
    p.fill(rect(0.0, top + 1.0, a.w, 0.7), 0.0, Color::BLACK.alpha(0.25));
    p.fill(rect(0.0, a.h - 1.0, a.w, 1.0), 0.0, Color::BLACK.alpha(0.5));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, Color::WHITE.alpha(0.28));
}

/// One flagstone: a little out of square, its own tone (and a hint of warm or cool), a light edge towards the light and a dark one away from it.
fn stone(p: &Painter, x: f32, y: f32, w: f32, h: f32, rng: &mut Rng) {
    let tone = rng.between(-1.0, 1.0);
    let hue = if rng.next() < 0.5 { rgb(0xa39378) } else { rgb(0x76828c) };
    let base = rgb(0x8d8b85).mix(hue, rng.between(0.0, 0.5));
    let base = if tone > 0.0 { base.mix(Color::WHITE, tone * 0.17) } else { base.mix(Color::BLACK, -tone * 0.20) };
    // Corners knocked off a little, each by its own amount, so that no stone is a rectangle.
    let mut knock = || rng.between(0.8, 3.0);
    let (k1, k2, k3, k4) = (knock(), knock(), knock(), knock());
    let pts = [(x + k1, y), (x + w - k2, y), (x + w, y + k2), (x + w, y + h - k3), (x + w - k3, y + h), (x + k4, y + h), (x, y + h - k4), (x, y + k1)];
    shape(p, &pts, base);
    shade(p, rect(x, y, w, h), Color::WHITE.alpha(0.07), Color::BLACK.alpha(0.09));
    p.fill(rect(x + 0.6, y + 0.2, w - 1.2, 0.9), 0.0, Color::WHITE.alpha(0.20));
    p.fill(rect(x + 0.6, y + h - 1.1, w - 1.2, 0.9), 0.0, Color::BLACK.alpha(0.22));
}

/// The grain of one board: long lines that drift and bend, cathedral figures where it was cut through the heart of the tree, a knot or
/// two, the pores, and a seam where two boards meet end to end.
fn grain(p: &Painter, r: &Rect, rng: &mut Rng) {
    let ink = rgb(0x2e1a0c);
    let n = (r.w / 9.0) as usize + 2;
    for _ in 0..((r.h / 1.4) as usize).max(3) {
        let y = r.y + rng.between(0.5, (r.h - 0.5).max(0.6));
        let amp = rng.between(0.05, 0.22);
        let line = wander(rng, n, amp);
        let (col, width) = if rng.next() < 0.7 { (ink.alpha(rng.between(0.14, 0.40)), rng.between(0.5, 1.3)) } else { (rgb(0xe0a868).alpha(rng.between(0.10, 0.24)), rng.between(0.4, 0.9)) };
        p.chart(rect(r.x, y - 1.6, r.w, 3.2), &line, width, col, false);
    }
    for _ in 0..(r.w / 520.0) as usize + 1 {
        let (x0, len) = (r.x + rng.between(0.0, (r.w - 220.0).max(1.0)), rng.between(120.0, 220.0));
        for k in 0..6 {
            let m = (k as f32 + 1.0) / 7.0;
            let arch: Vec<f32> = (0..24)
                .map(|i| {
                    let t = i as f32 / 23.0 * 2.0 - 1.0;
                    0.08 + 0.84 * m * (1.0 - t * t)
                })
                .collect();
            p.chart(rect(x0, r.y + 1.0, len, (r.h - 2.0).max(1.0)), &arch, 0.6, ink.alpha(0.16 + 0.03 * k as f32), false);
        }
    }
    for _ in 0..(r.w / 700.0) as usize + 1 {
        let (x, y) = (r.x + rng.between(20.0, (r.w - 20.0).max(21.0)), r.y + rng.between(5.0, (r.h - 5.0).max(6.0)));
        for (rad, al) in [(3.6, 0.10), (2.6, 0.18), (1.6, 0.30)] {
            p.circle(x, y, rad, ink.alpha(al));
        }
        p.circle(x - 0.3, y - 0.3, 0.7, rgb(0x180c05).alpha(0.5));
    }
    for _ in 0..(r.w * r.h / 70.0) as usize {
        p.fill(rect(rng.between(r.x, r.right()), rng.between(r.y, r.bottom()), rng.between(1.2, 4.0), 0.35), 0.0, ink.alpha(rng.between(0.08, 0.2)));
    }
    let mut x = r.x + rng.between(150.0, 450.0);
    while x < r.right() - 40.0 {
        p.fill(rect(x, r.y, 0.9, r.h), 0.0, rgb(0x24140a).alpha(0.5));
        p.fill(rect(x + 0.9, r.y, 0.5, r.h), 0.0, rgb(0xd9a066).alpha(0.14));
        x += rng.between(420.0, 800.0);
    }
}

/// A tray of walnut: two planks with grain that wanders, a raised rim all round with the shadow it throws on the floor of the tray, ends that
/// are mitred and pegged, and a front face that shows how thick the wood is.
fn tray(p: &Painter, a: &Rect, rng: &mut Rng) {
    let (cap, rim_top, rim_front) = (7.0, 5.5, 7.0);
    let floor = rect(cap, rim_top, a.w - 2.0 * cap, a.h - rim_top - rim_front);
    shade(p, *a, rgb(0x9a6a3c), rgb(0x5e3a1e));
    let tones = [rgb(0xa66d3b), rgb(0x96602f), rgb(0xb07845)];
    let planks = 2;
    let each = floor.h / planks as f32;
    for k in 0..planks {
        let r = rect(floor.x, floor.y + k as f32 * each, floor.w, each);
        let tone = tones[(k + (rng.next() * 3.0) as usize) % 3];
        shade(p, r, tone.mix(Color::WHITE, 0.06), tone.mix(Color::BLACK, 0.10));
        grain(p, &r, rng);
        if k > 0 {
            p.fill(rect(r.x, r.y - 0.6, r.w, 1.1), 0.0, rgb(0x24140a).alpha(0.6));
            p.fill(rect(r.x, r.y + 0.5, r.w, 0.6), 0.0, rgb(0xd9a066).alpha(0.16));
        }
    }
    // The shadow of the rim on the floor, and a little at the front, where the floor sinks under the front face.
    shade(p, rect(floor.x, floor.y, floor.w, 9.0), Color::BLACK.alpha(0.40), Color::BLACK.alpha(0.0));
    shade(p, rect(floor.x, floor.bottom() - 4.0, floor.w, 4.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.18));
    // The rim: its top face, lit, with grain of its own, and the dark line where it meets the floor.
    let top_face = rect(0.0, 0.0, a.w, rim_top);
    shade(p, top_face, rgb(0xcb9762), rgb(0x9f6c3d));
    grain(p, &rect(cap, 0.6, a.w - 2.0 * cap, rim_top - 1.0), rng);
    p.fill(rect(0.0, 0.0, a.w, 0.9), 0.0, Color::WHITE.alpha(0.38));
    p.fill(rect(cap, rim_top - 0.2, floor.w, 1.0), 0.0, rgb(0x24140a).alpha(0.7));
    // The front face: a bevel that catches the light, the wood, and a dark line at the bottom.
    let front = rect(0.0, a.h - rim_front, a.w, rim_front);
    shade(p, front, rgb(0x86532b), rgb(0x4a2c12));
    grain(p, &rect(cap, front.y + 1.5, a.w - 2.0 * cap, rim_front - 2.5), rng);
    p.fill(rect(0.0, front.y, a.w, 1.0), 0.0, rgb(0xd49a5c).alpha(0.55));
    p.fill(rect(cap, floor.bottom(), floor.w, 0.8), 0.0, rgb(0x24140a).alpha(0.6));
    p.fill(rect(0.0, a.h - 1.0, a.w, 1.0), 0.0, Color::BLACK.alpha(0.5));
    // The two ends, mitred at the corners and held by a peg each.
    for left in [true, false] {
        let end = if left { rect(0.0, 0.0, cap, a.h) } else { rect(a.w - cap, 0.0, cap, a.h) };
        let (c0, c1) = (rgb(0xa06838), rgb(0x6c4624));
        p.fill_gradient(end, 0.0, &[(0.0, if left { c0 } else { c1 }), (1.0, if left { c1 } else { c0 })], true);
        let fx = |x: f32| if left { x } else { a.w - x };
        shape(p, &[(fx(0.0), 0.0), (fx(0.9), 0.0), (fx(cap), rim_top), (fx(cap - 0.9), rim_top)], rgb(0x24140a).alpha(0.5));
        shape(p, &[(fx(0.0), a.h), (fx(0.9), a.h), (fx(cap), a.h - rim_front), (fx(cap - 0.9), a.h - rim_front)], rgb(0x24140a).alpha(0.5));
        p.circle(fx(cap / 2.0), a.h * 0.5, 1.7, rgb(0x2e1a0c).alpha(0.7));
        p.circle(fx(cap / 2.0 - 0.3), a.h * 0.5 - 0.3, 0.9, rgb(0xc08850).alpha(0.55));
        p.fill(rect(if left { 0.0 } else { a.w - 0.8 }, 0.0, 0.8, a.h), 0.0, Color::BLACK.alpha(0.3));
    }
}

/// A petal of a tile, a teardrop, from the middle of a flower out along `ang`.
fn tile_petal(p: &Painter, cx: f32, cy: f32, ang: f32, len: f32, half: f32, col: Color) {
    let (c, s) = (ang.cos(), ang.sin());
    let at = |d: f32, w: f32| (cx + c * d - s * w, cy + s * d + c * w);
    shape(p, &[at(len * 0.12, -half * 0.4), at(len * 0.45, -half * 1.5), at(len, 0.0), at(len * 0.45, half * 1.5), at(len * 0.12, half * 0.4)], col);
}

/// A rosette on a corner shared by four tiles: rings of mustard, teal or orange, cream, and a small heart.
fn rosette(p: &Painter, x: f32, y: f32, r: f32, swap: bool) {
    let (teal, orange, mustard, red, cream) = (rgb(0x1f6b66), rgb(0xde7b2c), rgb(0xe3a92f), rgb(0xb8321f), rgb(0xf3e6cc));
    p.circle(x, y, r, mustard);
    p.circle(x, y, r * 0.80, if swap { orange } else { teal });
    p.circle(x, y, r * 0.58, cream);
    p.circle(x, y, r * 0.40, if swap { teal } else { red });
    p.circle(x, y, r * 0.17, cream);
}

/// Encaustic tiles as they are laid in old houses: each as tall as the dock is inside its frame, with a rosette on every corner and a flower
/// in the middle, the colours changing places from one tile to the next, grout between them, and a frame of deep teal with a gold line in it.
fn encaustic(p: &Painter, a: &Rect) {
    let mut rng = Rng(0x7e11_ba5e);
    let frame = 4.5;
    let t = a.h - 2.0 * frame;
    let (cream, grout) = (rgb(0xf3e6cc), rgb(0xcdbb95));
    let (teal, orange, mustard, red) = (rgb(0x1f6b66), rgb(0xde7b2c), rgb(0xe3a92f), rgb(0xb8321f));
    p.fill(*a, 0.0, cream);
    let cols = ((a.w - 2.0 * frame) / t) as i32 + 2;
    for i in 0..cols {
        let x0 = frame + i as f32 * t;
        let petals = if i % 2 == 1 { orange } else { teal };
        let (cx, cy) = (x0 + t / 2.0, frame + t / 2.0);
        for q in 0..4 {
            let ang = q as f32 * std::f32::consts::FRAC_PI_2;
            tile_petal(p, cx, cy, ang, t * 0.34, t * 0.075, petals);
            tile_petal(p, cx, cy, ang + std::f32::consts::FRAC_PI_4, t * 0.21, t * 0.05, red);
        }
        p.circle(cx, cy, t * 0.075, mustard);
        p.circle(cx, cy, t * 0.035, cream);
        // A small diamond in the middle of each side, between two rosettes.
        for (dx, dy) in [(-0.5, 0.0), (0.5, 0.0)] {
            let (mx, my) = (cx + dx * t, cy + dy * t);
            shape(p, &[(mx, my - t * 0.07), (mx + t * 0.05, my), (mx, my + t * 0.07), (mx - t * 0.05, my)], if i % 2 == 1 { teal } else { orange });
        }
    }
    for k in 0..=cols {
        for y in [frame, frame + t] {
            rosette(p, frame + k as f32 * t, y, t * 0.40, k % 2 == 1);
        }
    }
    for i in 0..=cols {
        let x = frame + i as f32 * t;
        p.fill(rect(x - 0.5, frame, 1.0, t), 0.0, grout.alpha(0.9));
        p.fill(rect(x + 0.5, frame, 0.5, t), 0.0, Color::WHITE.alpha(0.18));
    }
    // The wear of the years: a speck here and there.
    for _ in 0..(a.w * t / 260.0) as usize {
        let col = if rng.next() < 0.5 { rgb(0xb79e73).alpha(0.16) } else { Color::WHITE.alpha(0.14) };
        p.circle(rng.between(frame, a.w - frame), rng.between(frame, a.h - frame), rng.between(0.3, 0.7), col);
    }
    // The tiles lie lower than the frame: a shadow under it.
    shade(p, rect(frame, frame, a.w - 2.0 * frame, 3.5), Color::BLACK.alpha(0.20), Color::BLACK.alpha(0.0));
    // The frame: deep teal with a lit top and a dark bottom, and a gold line just inside.
    shade(p, rect(0.0, 0.0, a.w, frame), rgb(0x2a8a83), rgb(0x1a5a5a));
    shade(p, rect(0.0, a.h - frame, a.w, frame), rgb(0x1a5a5a), rgb(0x113c40));
    for left in [true, false] {
        let x = if left { 0.0 } else { a.w - frame };
        p.fill_gradient(rect(x, 0.0, frame, a.h), 0.0, &[(0.0, if left { rgb(0x2a8a83) } else { rgb(0x1a5a5a) }), (1.0, if left { rgb(0x1a5a5a) } else { rgb(0x2a8a83) })], true);
    }
    p.stroke(rect(frame - 1.4, frame - 1.4, a.w - 2.0 * (frame - 1.4), a.h - 2.0 * (frame - 1.4)), 0.0, 0.7, rgb(0xd9a94e).alpha(0.85));
    p.fill(rect(0.0, 0.0, a.w, 0.8), 0.0, Color::WHITE.alpha(0.30));
    p.fill(rect(0.0, a.h - 1.0, a.w, 1.0), 0.0, Color::BLACK.alpha(0.45));
}

/// Red lacquer, deep and not too glossy, with a line of gold let into it, and leaf and eggshell laid in thickly at the two ends, thinning out
/// towards the middle, so that the middle stays quiet behind the islands.
fn gold_lacquer(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x9b1c14), rgb(0x3b080b));
    for _ in 0..(a.w / 70.0) as usize {
        let col = if rng.next() < 0.5 { rgb(0xd0402a) } else { Color::BLACK };
        p.circle(rng.between(0.0, a.w), rng.between(0.0, a.h), rng.between(20.0, 60.0), col.alpha(0.035));
    }
    shade(p, rect(0.0, 0.0, a.w, a.h * 0.45), Color::WHITE.alpha(0.09), Color::WHITE.alpha(0.0));
    let gold = rgb(0xe2b04a);
    p.stroke(rect(3.0, 3.0, a.w - 6.0, a.h - 6.0), 7.0, 0.8, gold.alpha(0.55));
    p.stroke(rect(5.0, 5.0, a.w - 10.0, a.h - 10.0), 5.0, 0.5, gold.alpha(0.22));
    // How likely a piece is to lie at `x`: certain at the ends, rare in the middle.
    let reach = (a.w * 0.09).clamp(18.0, 170.0);
    let near = |x: f32| (-x.min(a.w - x) / reach).exp();
    for _ in 0..(a.w / 2.2) as usize {
        let x = rng.between(0.0, a.w);
        if rng.next() > 0.02 + 0.98 * near(x) {
            continue;
        }
        let y = rng.between(2.0, a.h - 2.0);
        let size = rng.between(1.2, 6.5) * (0.7 + 0.6 * near(x));
        // An irregular shard with three to five corners.
        let sides = 3 + (rng.next() * 3.0) as usize;
        let rot = rng.between(0.0, std::f32::consts::TAU);
        let pts: Vec<(f32, f32)> = (0..sides)
            .map(|i| {
                let ang = rot + i as f32 / sides as f32 * std::f32::consts::TAU;
                let r = size * rng.between(0.55, 1.0);
                (x + ang.cos() * r, y + ang.sin() * r)
            })
            .collect();
        let col = match (rng.next() * 7.0) as usize {
            0..=2 => rgb(0xe9dcc4),
            3 => rgb(0xdccdb0),
            4 => rgb(0xc9922a),
            5 => rgb(0xe2b04a),
            _ => rgb(0xf2d27c),
        };
        let shadow: Vec<(f32, f32)> = pts.iter().map(|&(px, py)| (px + 0.4, py + 0.5)).collect();
        shape(p, &shadow, Color::BLACK.alpha(0.28));
        shape(p, &pts, col.alpha(rng.between(0.55, 0.88)));
    }
    // Gold dust where the leaf is thick.
    for _ in 0..(a.w / 5.0) as usize {
        let x = rng.between(0.0, a.w);
        if rng.next() < 0.7 * near(x) {
            p.circle(x, rng.between(2.0, a.h - 2.0), rng.between(0.3, 0.8), gold.alpha(0.5));
        }
    }
    p.fill(rect(0.0, 0.0, a.w, 0.9), 0.0, Color::WHITE.alpha(0.20));
    p.fill(rect(0.0, a.h - 1.0, a.w, 1.0), 0.0, Color::BLACK.alpha(0.40));
}

/// A stroke of a pen or a pencil from one point to another, as a thin quadrilateral.
fn pen(p: &Painter, a: (f32, f32), b: (f32, f32), width: f32, col: Color) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy).max(0.001);
    let (nx, ny) = (-dy / len * width / 2.0, dx / len * width / 2.0);
    shape(p, &[(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)], col);
}

/// A frame drawn by hand along the edge of the strip: a line that wavers a little, and does not quite close where it began.
fn frame_by_hand(p: &Painter, a: &Rect, inset: f32, width: f32, col: Color, rng: &mut Rng) {
    let (x0, y0, x1, y1) = (inset, inset, a.w - inset, a.h - inset);
    let mut pts: Vec<(f32, f32)> = vec![];
    let mut x = x0;
    while x < x1 {
        pts.push((x, y0 + rng.between(-0.45, 0.45)));
        x += 18.0;
    }
    let mut y = y0;
    while y < y1 {
        pts.push((x1 + rng.between(-0.45, 0.45), y));
        y += 18.0;
    }
    let mut x = x1;
    while x > x0 {
        pts.push((x, y1 + rng.between(-0.45, 0.45)));
        x -= 18.0;
    }
    let mut y = y1;
    while y > y0 {
        pts.push((x0 + rng.between(-0.45, 0.45), y));
        y -= 18.0;
    }
    pts.push((x0 + 1.5, y0 + 0.3));
    for w in pts.windows(2) {
        pen(p, w[0], w[1], width, col);
    }
}

/// A page of a sketchbook: warm paper with a grain of fibres, shading in pencil in clusters of slanting strokes that gather towards the
/// edges, a few smudges, and a frame drawn twice by hand.
fn pencil(p: &Painter, a: &Rect, rng: &mut Rng) {
    let lead = rgb(0x3a3836);
    shade(p, *a, rgb(0xece7db), rgb(0xd8d2c2));
    for _ in 0..(a.w * a.h / 55.0) as usize {
        let (x, y, len, ang) = (rng.between(0.0, a.w), rng.between(0.0, a.h), rng.between(1.5, 5.0), rng.between(0.0, std::f32::consts::PI));
        let col = if rng.next() < 0.6 { rgb(0x8a8272).alpha(rng.between(0.05, 0.12)) } else { Color::WHITE.alpha(rng.between(0.10, 0.22)) };
        pen(p, (x, y), (x + ang.cos() * len, y + ang.sin() * len), 0.35, col);
    }
    for _ in 0..(a.w / 38.0) as usize {
        let y0 = if rng.next() < 0.5 { rng.between(2.0, 14.0) } else { rng.between(a.h - 18.0, a.h - 3.0) };
        let (x0, len, n, slant) = (rng.between(0.0, a.w), rng.between(10.0, 26.0), 5 + (rng.next() * 6.0) as usize, rng.between(0.7, 1.3));
        for k in 0..n {
            let off = k as f32 * rng.between(1.1, 1.7);
            let from = (x0 + off, y0);
            let to = (x0 + off + len * 0.45 * slant + rng.between(-1.0, 1.0), y0 + len * 0.7 + rng.between(-1.0, 1.0));
            pen(p, from, to, rng.between(0.45, 0.8), lead.alpha(rng.between(0.10, 0.28)));
        }
    }
    for _ in 0..(a.w / 90.0) as usize {
        p.circle(rng.between(0.0, a.w), rng.between(0.0, a.h), rng.between(6.0, 16.0), rgb(0x6a655a).alpha(0.035));
    }
    for (inset, alpha, width) in [(2.2, 0.55, 0.9), (3.6, 0.35, 0.6)] {
        frame_by_hand(p, a, inset, width, lead.alpha(alpha), rng);
    }
    p.fill(rect(0.0, 0.0, a.w, 0.9), 0.0, Color::WHITE.alpha(0.55));
    p.fill(rect(0.0, a.h - 1.0, a.w, 1.0), 0.0, Color::BLACK.alpha(0.18));
}

/// Dark glass, and a tungsten wire along its lower edge, under the islands: red towards its ends and white-hot in the middle, coiled the way
/// a filament is, held by a post at each end, with a halo of heat around it and the reflection of the glass above.
fn bulb(p: &Painter, a: &Rect) {
    shade(p, *a, rgb(0x1d1611), rgb(0x0f0b08));
    let y = a.h - 8.5;
    // The halo: wide bands of heat that are strongest in the middle of the wire.
    for (half, col, al) in [(22.0, rgb(0xff6a1a), 0.13), (13.0, rgb(0xff8a2a), 0.18), (6.0, rgb(0xffa040), 0.28)] {
        // Across the strip: fading above and below the wire; along it: strongest in the middle.
        p.fill_gradient(rect(0.0, y - half, a.w, half), 0.0, &[(0.0, col.alpha(0.0)), (1.0, col.alpha(al))], false);
        p.fill_gradient(rect(0.0, y, a.w, half), 0.0, &[(0.0, col.alpha(al)), (1.0, col.alpha(0.0))], false);
    }
    // The wire: a hot line with the coil drawn over it in short slanting turns. The colour goes with the heat along its length.
    let heat = |x: f32| 1.0 - ((2.0 * x / a.w - 1.0).abs()).powf(1.6);
    let tone = |h: f32| rgb(0xb02a0c).mix(rgb(0xff8a2a), (h * 1.6).min(1.0)).mix(rgb(0xfff0c0), ((h - 0.55) * 2.2).clamp(0.0, 1.0));
    let mut x = 0.0;
    while x < a.w {
        let col = tone(heat(x));
        p.fill(rect(x, y - 0.8, 3.0, 1.6), 0.0, col);
        pen(p, (x, y - 2.6), (x + 1.3, y + 2.6), 1.0, col);
        x += 2.6;
    }
    // A bloom where it is whitest.
    p.fill_gradient(rect(a.w * 0.25, y - 8.0, a.w * 0.5, 16.0), 8.0, &[(0.0, rgb(0xfff0c0).alpha(0.0)), (0.5, rgb(0xfff0c0).alpha(0.10)), (1.0, rgb(0xfff0c0).alpha(0.0))], true);
    // The posts at the ends, with a hook each.
    for x in [14.0, a.w - 14.0] {
        p.fill(rect(x - 0.7, y - 1.0, 1.4, a.h - y + 1.0), 0.0, rgb(0x7a6a58));
        p.circle(x, y, 1.7, rgb(0x9a8a76));
        p.circle(x - 0.4, y - 0.4, 0.7, Color::WHITE.alpha(0.5));
    }
    // The reflection in the glass, and the lips of the strip.
    shade(p, rect(0.0, 0.0, a.w, a.h * 0.32), Color::WHITE.alpha(0.07), Color::WHITE.alpha(0.0));
    p.fill(rect(0.0, 0.0, a.w, 0.9), 0.0, Color::WHITE.alpha(0.22));
    p.fill(rect(0.0, a.h - 1.0, a.w, 1.0), 0.0, Color::BLACK.alpha(0.5));
}

// ----- scenes ---------------------------------------------------------------------------------------------------
//
// The ground of five scenes. Like the materials they are made to be looked at, and the islands keep their cards on them.

/// A rotated ellipse as a polygon.
fn blob(p: &Painter, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, col: Color) {
    let (c, s) = (rot.cos(), rot.sin());
    let pts: Vec<(f32, f32)> = (0..14)
        .map(|i| {
            let t = i as f32 / 14.0 * std::f32::consts::TAU;
            let (x, y) = (t.cos() * rx, t.sin() * ry);
            (cx + x * c - y * s, cy + x * s + y * c)
        })
        .collect();
    shape(p, &pts, col);
}

/// A river in the evening. Under the bank the water is dark; it lightens towards the front, where the ripples are wider and the
/// reflection of the sky breaks into glitter. Lotus leaves float at both ends, and a flower in each.
fn river(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x31798a), rgb(0x113543));
    shade(p, rect(0.0, 0.0, a.w, 12.0), rgb(0x0b2228).alpha(0.6), rgb(0x0b2228).alpha(0.0));
    for _ in 0..(a.w / 150.0) as usize + 1 {
        let (x, w) = (rng.between(0.0, a.w), rng.between(16.0, 44.0));
        p.fill_gradient(rect(x - w / 2.0, 0.0, w, a.h * 0.85), 0.0, &[(0.0, rgb(0xffd27a).alpha(0.0)), (0.3, rgb(0xffd27a).alpha(0.12)), (1.0, rgb(0xffd27a).alpha(0.0))], false);
    }
    let (mut y, mut k) = (5.0f32, 0.0f32);
    while y < a.h {
        let n = (a.w / (22.0 + k * 3.0)) as usize + 2;
        let phase = rng.between(0.0, 6.0);
        let line: Vec<f32> = (0..n).map(|i| 0.5 + 0.3 * (i as f32 * 0.8 + phase).sin()).collect();
        p.chart(rect(0.0, y - 2.0, a.w, 4.0), &line, 0.6 + k * 0.08, rgb(0xcdeff0).alpha(0.08 + 0.025 * k.min(5.0)), false);
        y += 5.0 + k * 1.5;
        k += 1.0;
    }
    for _ in 0..(a.w * a.h / 700.0) as usize {
        let (x, y) = (rng.between(0.0, a.w), rng.between(1.0, a.h - 1.0));
        p.fill(rect(x, y, rng.between(2.5, 9.0), 0.7), 0.0, Color::WHITE.alpha(rng.between(0.10, 0.34)));
    }
    for side in [0.0, 1.0] {
        let edge = |d: f32| if side == 0.0 { d } else { a.w - d };
        for _ in 0..4 {
            let (cx, cy, r) = (edge(rng.between(6.0, 170.0)), rng.between(a.h * 0.3, a.h - 8.0), rng.between(7.0, 13.0));
            blob(p, cx, cy + 1.2, r, r * 0.42, 0.0, Color::BLACK.alpha(0.25));
            blob(p, cx, cy, r, r * 0.42, 0.0, rgb(0x2a6a45));
            blob(p, cx - 1.0, cy - 0.8, r * 0.82, r * 0.3, 0.0, rgb(0x419060));
            pen(p, (cx, cy), (cx + r, cy - 0.5), 0.7, rgb(0x113543).alpha(0.8));
        }
        let (fx, fy) = (edge(34.0), a.h * 0.5);
        blob(p, fx, fy + 1.4, 10.0, 4.0, 0.0, rgb(0x2a6a45));
        for i in 0..5 {
            let t = i as f32 / 5.0 * std::f32::consts::TAU;
            blob(p, fx + t.cos() * 3.4, fy - 2.4 + t.sin() * 1.2, 3.8, 1.5, t.cos() * 0.9, rgb(0xf4a6c0));
        }
        p.circle(fx, fy - 2.2, 1.5, rgb(0xffd27a));
    }
    shade(p, rect(0.0, a.h - 6.0, a.w, 6.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.35));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xcdeff0).alpha(0.45));
}

/// A meadow at dawn: a mist above, three layers of grass from dark to light, daisies, and drops of dew that hold a point of light.
fn meadow(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x447359), rgb(0x1c3d2d));
    shade(p, rect(0.0, 0.0, a.w, a.h * 0.5), Color::WHITE.alpha(0.14), Color::WHITE.alpha(0.0));
    for i in 0..(a.w / 220.0) as usize + 1 {
        let x = i as f32 * 220.0 + rng.between(0.0, 120.0);
        shape(p, &[(x, 0.0), (x + 22.0, 0.0), (x + 74.0, a.h), (x + 32.0, a.h)], rgb(0xfff2c0).alpha(0.04));
    }
    for (col, tall) in [(rgb(0x173626), 0.62), (rgb(0x2a5a3c), 0.46), (rgb(0x4f8d5c), 0.3)] {
        let mut x = rng.between(0.0, 5.0);
        while x < a.w {
            let h = rng.between(a.h * tall * 0.45, a.h * tall);
            let (lean, w) = (rng.between(-4.0, 4.0), rng.between(1.4, 2.6));
            shape(p, &[(x, a.h), (x + w, a.h), (x + lean, a.h - h)], col);
            x += rng.between(2.6, 6.5);
        }
    }
    for _ in 0..(a.w / 55.0) as usize {
        let (x, y) = (rng.between(4.0, a.w - 4.0), rng.between(a.h * 0.45, a.h - 5.0));
        for i in 0..6 {
            let t = i as f32 / 6.0 * std::f32::consts::TAU;
            p.circle(x + t.cos() * 1.9, y + t.sin() * 1.9, 1.2, Color::WHITE.alpha(0.92));
        }
        p.circle(x, y, 1.0, rgb(0xf6c945));
    }
    for _ in 0..(a.w * a.h / 1500.0) as usize {
        let (x, y, r) = (rng.between(0.0, a.w), rng.between(2.0, a.h - 2.0), rng.between(1.2, 2.6));
        p.circle(x, y + 0.5, r + 0.5, Color::BLACK.alpha(0.2));
        p.circle(x, y, r, rgb(0xd8f5e0).alpha(0.24));
        p.circle(x - r * 0.3, y - r * 0.3, r * 0.38, Color::WHITE.alpha(0.9));
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.3));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, Color::WHITE.alpha(0.3));
}

/// Dry ground of the savanna: dust above, wind ripples, cracks that fork, pebbles with a shadow, and tufts of dead grass.
fn sand(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x9c7637), rgb(0x543d1a));
    shade(p, rect(0.0, 0.0, a.w, a.h * 0.45), rgb(0xf5d18a).alpha(0.2), rgb(0xf5d18a).alpha(0.0));
    let mut y = 6.0;
    while y < a.h {
        let n = (a.w / 34.0) as usize + 2;
        let ph = rng.between(0.0, 6.0);
        let line: Vec<f32> = (0..n).map(|i| 0.5 + 0.3 * (i as f32 * 0.55 + ph).sin() + 0.12 * (i as f32 * 1.7).sin()).collect();
        p.chart(rect(0.0, y - 2.0, a.w, 4.0), &line, 0.8, rgb(0xf5d18a).alpha(0.16), false);
        p.chart(rect(0.0, y - 0.5, a.w, 4.0), &line, 0.6, rgb(0x2a1a08).alpha(0.16), false);
        y += 8.5;
    }
    for _ in 0..(a.w / 55.0) as usize + 1 {
        let (mut x, mut y) = (rng.between(0.0, a.w), rng.between(2.0, a.h - 8.0));
        let mut ang = rng.between(0.0, std::f32::consts::TAU);
        for step in 0..rng.between(6.0, 13.0) as usize {
            ang += rng.between(-0.7, 0.7);
            let (dx, dy) = (rng.between(3.0, 7.0), rng.between(2.0, 4.0));
            let (nx, ny) = (x + ang.cos() * dx, (y + ang.sin() * dy).clamp(1.0, a.h - 1.0));
            pen(p, (x, y), (nx, ny), 0.8, rgb(0x241505).alpha(0.4));
            pen(p, (x, y + 0.8), (nx, ny + 0.8), 0.4, rgb(0xf5d18a).alpha(0.16));
            if step % 4 == 3 {
                let (fx, fy) = (rng.between(-5.0, 5.0), rng.between(2.0, 5.0));
                pen(p, (nx, ny), (nx + fx, (ny + fy).min(a.h)), 0.6, rgb(0x241505).alpha(0.3));
            }
            (x, y) = (nx, ny);
        }
    }
    for _ in 0..(a.w * a.h / 1300.0) as usize {
        let (x, y, r) = (rng.between(0.0, a.w), rng.between(3.0, a.h - 3.0), rng.between(1.0, 2.8));
        blob(p, x + 0.6, y + 0.8, r * 1.2, r * 0.8, 0.0, Color::BLACK.alpha(0.28));
        blob(p, x, y, r, r * 0.7, rng.between(0.0, 3.0), rgb(0xb89a68).mix(rgb(0x6a5430), rng.next()));
        p.circle(x - r * 0.3, y - r * 0.3, r * 0.25, Color::WHITE.alpha(0.35));
    }
    for _ in 0..(a.w / 80.0) as usize {
        let (x, base) = (rng.between(4.0, a.w - 4.0), rng.between(a.h * 0.5, a.h - 2.0));
        for i in 0..7 {
            let t = (i as f32 - 3.0) / 3.0;
            pen(p, (x, base), (x + t * 6.0, base - rng.between(6.0, 12.0)), 0.6, rgb(0xd9b25a).alpha(rng.between(0.45, 0.8)));
        }
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.3));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xfbe3a8).alpha(0.4));
}

/// A café table of walnut: boards of different tones, grain, a varnish that reflects a window, the rings that cups leave and a few beans.
fn counter(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x5d3f2c), rgb(0x28180f));
    const BOARD: f32 = 21.0;
    let mut y = 0.0;
    while y < a.h {
        let tone = rgb(0x6a4631).mix(rgb(0x3e2619), rng.next());
        p.fill(rect(0.0, y, a.w, BOARD), 0.0, tone.alpha(0.55));
        for _ in 0..(a.w / 22.0) as usize {
            let (x, gy, len) = (rng.between(-20.0, a.w), y + rng.between(1.5, BOARD - 1.5), rng.between(30.0, 220.0));
            let col = if rng.next() < 0.6 { rgb(0x1e1008).alpha(rng.between(0.12, 0.3)) } else { rgb(0xc89a6a).alpha(rng.between(0.05, 0.12)) };
            p.fill(rect(x.max(0.0), gy, len.min(a.w - x.max(0.0)).max(0.0), 0.7), 0.0, col);
        }
        let seam = y + BOARD;
        p.fill(rect(0.0, seam - 1.0, a.w, 1.0), 0.0, rgb(0x120a05).alpha(0.7));
        p.fill(rect(0.0, seam, a.w, 0.8), 0.0, Color::WHITE.alpha(0.07));
        y += BOARD;
    }
    for i in 0..(a.w / 260.0) as usize + 1 {
        let x = i as f32 * 260.0 + rng.between(0.0, 120.0);
        shape(p, &[(x, 0.0), (x + 34.0, 0.0), (x + 34.0 - a.h * 0.6, a.h), (x - a.h * 0.6, a.h)], rgb(0xffe2b0).alpha(0.03));
    }
    for _ in 0..(a.w / 130.0) as usize + 1 {
        let (x, y, r) = (rng.between(10.0, a.w - 10.0), rng.between(10.0, a.h - 10.0), rng.between(8.0, 13.0));
        p.arc(x, y, r, 1.3, 0.0, 0.88, rgb(0x2a160a).alpha(0.3));
        p.arc(x, y, r - 1.6, 0.8, 0.1, 0.6, rgb(0x2a160a).alpha(0.16));
    }
    for _ in 0..(a.w / 80.0) as usize {
        let (x, y, rot) = (rng.between(4.0, a.w - 4.0), rng.between(5.0, a.h - 5.0), rng.between(0.0, 3.1));
        blob(p, x + 0.8, y + 1.2, 3.4, 2.3, rot, Color::BLACK.alpha(0.35));
        blob(p, x, y, 3.3, 2.2, rot, rgb(0x3b2216));
        blob(p, x - 0.4, y - 0.5, 1.9, 1.0, rot, rgb(0x6a4128));
        pen(p, (x - rot.cos() * 2.6, y - rot.sin() * 2.6), (x + rot.cos() * 2.6, y + rot.sin() * 2.6), 0.5, rgb(0x120904));
    }
    shade(p, rect(0.0, 0.0, a.w, 6.0), Color::BLACK.alpha(0.3), Color::BLACK.alpha(0.0));
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.4));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xe0a265).alpha(0.7));
}

/// A railway bed: gravel, a sleeper every few strides, and two steel rails with a bolt where each one crosses a sleeper.
fn ballast(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x3b5b7f), rgb(0x1b2f4a));
    for _ in 0..(a.w * a.h / 40.0) as usize {
        let (x, y, r) = (rng.between(0.0, a.w), rng.between(0.0, a.h), rng.between(0.9, 2.3));
        let col = if rng.next() < 0.55 { rgb(0x8ea4bf).alpha(rng.between(0.1, 0.3)) } else { rgb(0x0f1d30).alpha(rng.between(0.25, 0.55)) };
        blob(p, x, y, r, r * rng.between(0.6, 0.9), rng.between(0.0, 3.1), col);
    }
    let (r1, r2) = (a.h * 0.3, a.h * 0.7);
    let mut x = 6.0;
    while x < a.w {
        p.fill(rect(x - 2.0, 0.0, 15.0, a.h), 0.0, Color::BLACK.alpha(0.28));
        p.fill(rect(x, 0.0, 11.0, a.h), 0.0, rgb(0x54402f));
        for g in 0..4 {
            p.fill(rect(x + 1.5 + g as f32 * 2.6, 0.0, 0.6, a.h), 0.0, rgb(0x20140a).alpha(rng.between(0.2, 0.45)));
        }
        p.fill(rect(x, 0.0, 1.0, a.h), 0.0, rgb(0xc89a6a).alpha(0.25));
        p.fill(rect(x + 10.0, 0.0, 1.0, a.h), 0.0, Color::BLACK.alpha(0.35));
        x += 22.0;
    }
    for ry in [r1, r2] {
        p.fill(rect(0.0, ry + 1.5, a.w, 3.0), 0.0, Color::BLACK.alpha(0.35));
        p.fill_gradient(rect(0.0, ry - 1.8, a.w, 3.6), 0.0, &[(0.0, rgb(0xd6dfe8)), (0.5, rgb(0x9aa8b8)), (1.0, rgb(0x5c6a7c))], false);
        p.fill(rect(0.0, ry - 1.8, a.w, 0.7), 0.0, Color::WHITE.alpha(0.6));
        let mut x = 11.0;
        while x < a.w {
            p.circle(x, ry, 0.9, rgb(0x2b3644));
            p.circle(x - 0.2, ry - 0.2, 0.35, Color::WHITE.alpha(0.5));
            x += 22.0;
        }
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.35));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, Color::WHITE.alpha(0.22));
}

// ----- festive and pixel grounds ---------------------------------------------------------------------------------

/// Red silk for the new year: a weave with a sheen that runs across it, gold medallions in rows, a scalloped gold edge, and peach blossoms
/// stitched in at both ends.
fn silk(p: &Painter, a: &Rect, rng: &mut Rng) {
    let gold = rgb(0xffd36b);
    shade(p, *a, rgb(0xb3121a), rgb(0x6c0a10));
    let mut x = 0.0;
    while x < a.w {
        p.fill(rect(x, 0.0, 0.6, a.h), 0.0, Color::BLACK.alpha(0.07));
        x += 2.2;
    }
    let mut y = 0.0;
    while y < a.h {
        p.fill(rect(0.0, y, a.w, 0.5), 0.0, Color::WHITE.alpha(0.04));
        y += 2.2;
    }
    for i in 0..(a.w / 170.0) as usize + 1 {
        let x = i as f32 * 170.0 + rng.between(0.0, 80.0);
        shape(p, &[(x, 0.0), (x + 46.0, 0.0), (x + 46.0 - a.h * 0.9, a.h), (x - a.h * 0.9, a.h)], rgb(0xff9a8a).alpha(0.07));
    }
    let (mut y, mut row) = (a.h * 0.3, 0);
    while y < a.h + 10.0 {
        let mut x = if row % 2 == 0 { 14.0 } else { 32.0 };
        while x < a.w + 14.0 {
            p.circle(x, y, 8.0, Color::BLACK.alpha(0.12));
            p.stroke(rect(x - 7.0, y - 7.0, 14.0, 14.0), 7.0, 1.0, gold.alpha(0.5));
            p.stroke(rect(x - 4.0, y - 4.0, 8.0, 8.0), 4.0, 0.8, gold.alpha(0.32));
            p.fill(rect(x - 1.2, y - 1.2, 2.4, 2.4), 0.0, gold.alpha(0.55));
            x += 36.0;
        }
        y += 18.0;
        row += 1;
    }
    for side in [0.0, 1.0] {
        let edge = |d: f32| if side == 0.0 { d } else { a.w - d };
        for i in 0..3 {
            let (cx, cy) = (edge(26.0 + i as f32 * 62.0), a.h * (0.5 + 0.18 * (i as f32 - 1.0)));
            for k in 0..5 {
                let t = k as f32 / 5.0 * std::f32::consts::TAU + 0.3;
                blob(p, cx + t.cos() * 4.6, cy + t.sin() * 4.6, 3.8, 2.7, t, rgb(0xf7a8bd));
                blob(p, cx + t.cos() * 4.9, cy + t.sin() * 4.9, 2.2, 1.3, t, rgb(0xffd9e2).alpha(0.8));
            }
            p.circle(cx, cy, 2.0, gold);
            for k in 0..5 {
                let t = k as f32 / 5.0 * std::f32::consts::TAU;
                p.circle(cx + t.cos() * 1.3, cy + t.sin() * 1.3, 0.35, rgb(0x8a2a10));
            }
        }
    }
    let mut x = 0.0;
    while x < a.w {
        p.arc(x + 5.0, 1.5, 5.0, 1.0, 0.0, 1.0, gold.alpha(0.8));
        x += 10.0;
    }
    p.fill(rect(0.0, 6.5, a.w, 1.2), 0.0, gold.alpha(0.85));
    p.fill(rect(0.0, a.h - 3.0, a.w, 1.0), 0.0, gold.alpha(0.6));
    shade(p, rect(0.0, a.h - 6.0, a.w, 6.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.3));
}

/// Knitted wool, a stitch at a time: columns of V's whose light side faces up, a band of snowflakes and one of diamonds in cream wool, and
/// a ribbed hem.
fn wool(p: &Painter, a: &Rect) {
    shade(p, *a, rgb(0x93212d), rgb(0x66141f));
    let (sw, sh) = (3.4, 3.6);
    let mut y = 0.0;
    let mut row = 0;
    while y < a.h {
        let mut x = if row % 2 == 0 { 0.0 } else { sw / 2.0 };
        while x < a.w {
            p.fill(rect(x, y, 1.0, sh), 0.0, Color::WHITE.alpha(0.07));
            p.fill(rect(x + 1.2, y + 0.4, 1.0, sh - 0.4), 0.0, Color::BLACK.alpha(0.14));
            x += sw;
        }
        y += sh;
        row += 1;
    }
    let snow: [&str; 7] = ["...#...", "#..#..#", ".#.#.#.", "#######", ".#.#.#.", "#..#..#", "...#..."];
    let diamond: [&str; 5] = ["..#..", ".#.#.", "#...#", ".#.#.", "..#.."];
    let cell = 3.6;
    for (band, top) in [(&snow[..], a.h * 0.16), (&diamond[..], a.h * 0.62)] {
        let n = band.len() as f32;
        let (pitch, start) = if band.len() > 6 { (36.0, 12.0) } else { (28.0, 26.0) };
        p.fill(rect(0.0, top - 2.5, a.w, 0.8), 0.0, rgb(0xf3e6c8).alpha(0.4));
        p.fill(rect(0.0, top + n * cell + 1.5, a.w, 0.8), 0.0, rgb(0xf3e6c8).alpha(0.4));
        let mut x = start;
        while x < a.w {
            for (j, line) in band.iter().enumerate() {
                for (i, c) in line.chars().enumerate() {
                    if c == '#' {
                        let (cx, cy) = (x + i as f32 * cell, top + j as f32 * cell);
                        p.fill(rect(cx, cy, cell - 0.4, cell - 0.4), 0.0, rgb(0xf3e6c8));
                        p.fill(rect(cx + 0.5, cy + 0.4, 1.0, cell - 1.4), 0.0, Color::WHITE.alpha(0.35));
                        p.fill(rect(cx + 1.9, cy + 0.6, 0.9, cell - 1.4), 0.0, Color::BLACK.alpha(0.13));
                    }
                }
            }
            x += pitch + n * cell;
        }
    }
    let mut x = 0.0;
    while x < a.w {
        p.fill(rect(x, a.h - 8.0, 3.0, 8.0), 0.0, Color::BLACK.alpha(0.22));
        p.fill(rect(x + 3.0, a.h - 8.0, 3.0, 8.0), 0.0, Color::WHITE.alpha(0.07));
        x += 6.0;
    }
    p.fill(rect(0.0, a.h - 8.2, a.w, 0.8), 0.0, Color::BLACK.alpha(0.35));
    p.fill(rect(0.0, 0.0, a.w, 2.5), 0.0, rgb(0xf3e6c8).alpha(0.55));
    shade(p, rect(0.0, 2.5, a.w, 6.0), Color::BLACK.alpha(0.18), Color::BLACK.alpha(0.0));
}

/// An old quarter in pixels: a brick wall with a light on each brick and a shadow under it, moss in the corners, a window of warm light at
/// each end and, along the foot of the wall, a kerb and cobbles.
fn cobble(p: &Painter, a: &Rect, rng: &mut Rng) {
    let u = pixel(p.scale);
    let shades = [rgb(0x7a4538), rgb(0x6b3b33), rgb(0x84503f), rgb(0x5e332d)];
    p.fill(*a, 0.0, rgb(0x34191a));
    let wall = (a.h * 0.68 / (3.0 * u)).floor() * 3.0 * u;
    let (mut y, mut row) = (0.0, 0);
    while y < wall {
        let mut x = if row % 2 == 0 { 0.0 } else { -3.0 * u };
        while x < a.w {
            let c = shades[(rng.next() * shades.len() as f32) as usize % shades.len()];
            p.fill(rect(x + u, y + u, 5.0 * u, 2.0 * u), 0.0, c);
            p.fill(rect(x + u, y + u, 5.0 * u, u), 0.0, Color::WHITE.alpha(0.1));
            p.fill(rect(x + u, y + 2.0 * u, 5.0 * u, u), 0.0, Color::BLACK.alpha(0.16));
            if rng.next() < 0.05 {
                p.fill(rect(x + u + u * (rng.next() * 4.0).floor(), y + u, u, 2.0 * u), 0.0, rgb(0x2b1412).alpha(0.7));
            }
            x += 6.0 * u;
        }
        y += 3.0 * u;
        row += 1;
    }
    for side in [0.0, 1.0] {
        let edge = |d: f32| if side == 0.0 { d } else { a.w - d };
        let (wx, wy) = (edge(46.0) - 5.0 * u, a.h * 0.12);
        let inner = (wall - wy - 6.0 * u).max(2.0 * u);
        p.fill(rect(wx - 4.0 * u, wy, 18.0 * u, inner + 2.0 * u), 0.0, rgb(0x2b1412));
        p.fill(rect(wx - 3.0 * u, wy + u, 16.0 * u, inner), 0.0, rgb(0xf2b950));
        p.fill(rect(wx - 3.0 * u, wy + u, 16.0 * u, 3.0 * u), 0.0, rgb(0xffe08a));
        p.fill(rect(wx + 4.0 * u, wy + u, u, inner), 0.0, rgb(0x2b1412));
        p.fill(rect(wx - 5.0 * u, wy + inner + 2.0 * u, 20.0 * u, u), 0.0, rgb(0xb8a58a));
    }
    for _ in 0..(a.w / 40.0) as usize {
        let (x, h) = ((rng.next() * a.w / u).floor() * u, (rng.next() * 3.0).floor() + 1.0);
        for j in 0..h as usize {
            p.fill(rect(x, wall - (j as f32 + 1.0) * u, u, u), 0.0, rgb(0x4f7a3a).alpha(0.85 - j as f32 * 0.2));
        }
    }
    p.fill(rect(0.0, wall, a.w, u), 0.0, rgb(0xb8a58a));
    p.fill(rect(0.0, wall + u, a.w, u), 0.0, rgb(0x6e5e4c));
    let street = wall + 2.0 * u;
    p.fill(rect(0.0, street, a.w, a.h - street), 0.0, rgb(0x4a4038));
    let (mut y, mut row) = (street, 0);
    while y < a.h {
        let mut x = if row % 2 == 0 { 0.0 } else { -2.0 * u };
        while x < a.w {
            let c = rgb(0x8a7c6c).mix(rgb(0x5c5246), rng.next());
            p.fill(rect(x + u, y, 3.0 * u, 2.0 * u), 0.0, c);
            p.fill(rect(x + u, y, 3.0 * u, u), 0.0, Color::WHITE.alpha(0.12));
            x += 4.0 * u;
        }
        y += 2.0 * u;
        row += 1;
    }
    shade(p, rect(0.0, 0.0, a.w, 3.0 * u), Color::BLACK.alpha(0.3), Color::BLACK.alpha(0.0));
}

/// Rice terraces in pixels: three steps, each with a stone face, a bright lip and rows of seedlings in two greens; the middle one is flooded
/// and holds the sky. Yellow flowers grow on the lip.
fn terraces(p: &Painter, a: &Rect, rng: &mut Rng) {
    let u = pixel(p.scale);
    let step = (a.h / 3.0 / u).floor() * u;
    p.fill(*a, 0.0, rgb(0x2a5a35));
    for tier in 0..3 {
        let top = tier as f32 * step;
        let flooded = tier == 1;
        let (base, row) = if flooded { (rgb(0x6ea0b8), rgb(0x89b9cc)) } else { (rgb(0x3b7a45), rgb(0x4f9a52)) };
        p.fill(rect(0.0, top, a.w, step - 2.0 * u), 0.0, base);
        if flooded {
            let cols = (a.w / u) as i32 + 1;
            for j in 0..((step - 2.0 * u) / u) as i32 {
                for i in 0..cols {
                    let r = rng.next();
                    if r < 0.12 {
                        p.fill(rect(i as f32 * u, top + j as f32 * u, u * (1.0 + (rng.next() * 3.0).floor()), u), 0.0, Color::WHITE.alpha(0.4));
                    } else if r < 0.2 {
                        p.fill(rect(i as f32 * u, top + j as f32 * u, u, u), 0.0, rgb(0x3d6f86).alpha(0.5));
                    }
                }
            }
            let mut x = 2.0 * u;
            while x < a.w {
                p.fill(rect(x, top + u * 2.0, u, u * 2.0), 0.0, rgb(0x2f6a3c));
                p.fill(rect(x - u, top + u, u, u), 0.0, rgb(0x4f9a52));
                x += rng.between(7.0, 13.0) * u;
            }
        } else {
            let mut j = 0;
            while (j as f32) * 2.0 * u < step - 3.0 * u {
                let mut x = if j % 2 == 0 { 0.0 } else { 2.0 * u };
                while x < a.w {
                    p.fill(rect(x, top + u + j as f32 * 2.0 * u, u, u), 0.0, row);
                    p.fill(rect(x + u, top + 2.0 * u + j as f32 * 2.0 * u, u, u), 0.0, rgb(0x2a6a38));
                    x += 4.0 * u;
                }
                j += 1;
            }
        }
        p.fill(rect(0.0, top, a.w, u), 0.0, if flooded { rgb(0xcfe6ee) } else { rgb(0x8fcf6a) });
        p.fill(rect(0.0, top + step - 2.0 * u, a.w, u), 0.0, rgb(0x8a7a5c));
        p.fill(rect(0.0, top + step - u, a.w, u), 0.0, rgb(0x5a4c38));
        let mut x = 0.0;
        while x < a.w {
            if rng.next() < 0.5 {
                p.fill(rect(x, top + step - 2.0 * u, 2.0 * u, u), 0.0, rgb(0xa8996f));
            }
            x += 2.0 * u;
        }
        for _ in 0..(a.w / 70.0) as usize {
            let x = (rng.next() * a.w / u).floor() * u;
            p.fill(rect(x, top + step - 3.0 * u, u, u), 0.0, rgb(0xf2c230));
            p.fill(rect(x, top + step - 4.0 * u, u, u), 0.0, rgb(0xfff3a0));
        }
    }
    p.fill(rect(0.0, a.h - 2.0, a.w, 2.0), 0.0, Color::BLACK.alpha(0.25));
}

// ----- places ---------------------------------------------------------------------------------------------------

/// A ring on the water or on a wet road, seen at a slant.
fn ring(p: &Painter, cx: f32, cy: f32, rx: f32, ry: f32, width: f32, col: Color) {
    let n = 18;
    let pt = |i: usize| {
        let t = i as f32 / n as f32 * std::f32::consts::TAU;
        (cx + t.cos() * rx, cy + t.sin() * ry)
    };
    for i in 0..n {
        pen(p, pt(i), pt(i + 1), width, col);
    }
}

/// A smear of light on wet ground: a column that fades downwards and is cut into short bright pieces.
fn smear(p: &Painter, x: f32, w: f32, h: f32, col: Color, rng: &mut Rng) {
    p.fill_gradient(rect(x - w / 2.0, 0.0, w, h), 0.0, &[(0.0, col.alpha(0.0)), (0.25, col.alpha(0.22)), (1.0, col.alpha(0.0))], false);
    let mut y = 4.0;
    while y < h - 4.0 {
        let len = rng.between(w * 0.4, w * 1.4);
        p.fill(rect(x - len / 2.0, y, len, 0.8), 0.0, col.alpha(0.5 * (1.0 - y / h)));
        y += rng.between(3.0, 6.0);
    }
}

/// The bay: green water with short wavelets in chevrons, foam in lines, and the dark reflections of the islands.
fn bay(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x27a4b6), rgb(0x0e5570));
    for _ in 0..(a.w / 160.0) as usize + 1 {
        let (x, w) = (rng.between(0.0, a.w), rng.between(30.0, 90.0));
        p.fill_gradient(rect(x - w / 2.0, 0.0, w, a.h * 0.8), 0.0, &[(0.0, rgb(0x0a3f50).alpha(0.0)), (0.25, rgb(0x0a3f50).alpha(0.3)), (1.0, rgb(0x0a3f50).alpha(0.0))], false);
    }
    let mut y = 6.0;
    let mut row = 0.0;
    while y < a.h {
        let mut x = rng.between(0.0, 14.0);
        while x < a.w {
            let s = 2.5 + row * 0.5;
            pen(p, (x - s, y + s * 0.3), (x, y), 0.7, Color::WHITE.alpha(0.2 + 0.05 * row.min(4.0)));
            pen(p, (x, y), (x + s, y + s * 0.3), 0.7, Color::WHITE.alpha(0.2 + 0.05 * row.min(4.0)));
            x += rng.between(10.0, 22.0) + row * 2.0;
        }
        y += 6.5;
        row += 1.0;
    }
    for _ in 0..(a.w / 45.0) as usize {
        let (x, y, len) = (rng.between(0.0, a.w), rng.between(4.0, a.h - 4.0), rng.between(8.0, 30.0));
        p.fill(rect(x, y, len, 0.9), 0.0, Color::WHITE.alpha(rng.between(0.18, 0.4)));
    }
    for _ in 0..(a.w * a.h / 800.0) as usize {
        p.circle(rng.between(0.0, a.w), rng.between(0.0, a.h), 0.5, rgb(0xfff8d0).alpha(rng.between(0.3, 0.8)));
    }
    shade(p, rect(0.0, 0.0, a.w, 7.0), rgb(0x063848).alpha(0.5), rgb(0x063848).alpha(0.0));
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.3));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, Color::WHITE.alpha(0.3));
}

/// The canal at dusk: dark water, the colours of the lanterns standing in it, paper lanterns afloat with a candle, and the stone of the
/// quay along the top.
fn canal(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x2f4c4b), rgb(0x112628));
    let lamps = [rgb(0xff5a2a), rgb(0xffc247), rgb(0xff8a3a), rgb(0xffe08a)];
    for i in 0..(a.w / 70.0) as usize {
        let x = i as f32 * 70.0 + rng.between(0.0, 50.0);
        smear(p, x, rng.between(6.0, 12.0), a.h, lamps[i % lamps.len()], rng);
    }
    let mut y = 10.0;
    while y < a.h {
        let n = (a.w / 26.0) as usize + 2;
        let ph = rng.between(0.0, 6.0);
        let line: Vec<f32> = (0..n).map(|i| 0.5 + 0.3 * (i as f32 * 0.8 + ph).sin()).collect();
        p.chart(rect(0.0, y - 2.0, a.w, 4.0), &line, 0.6, rgb(0xffe08a).alpha(0.07), false);
        y += 8.0;
    }
    for i in 0..(a.w / 150.0) as usize + 1 {
        let (x, y) = (rng.between(6.0, a.w - 6.0), rng.between(a.h * 0.35, a.h - 7.0));
        let col = lamps[i % lamps.len()];
        p.circle(x, y, 11.0, col.alpha(0.14));
        p.circle(x, y, 6.0, col.alpha(0.22));
        blob(p, x, y + 1.6, 7.0, 2.2, 0.0, Color::BLACK.alpha(0.35));
        for k in 0..5 {
            let t = (k as f32 - 2.0) * 0.5;
            blob(p, x + t * 4.0, y - 0.4 - (1.0 - t.abs()) * 0.4, 2.4, 3.0, t * 0.6, rgb(0xf0647a).mix(col, 0.35));
        }
        p.circle(x, y - 1.0, 1.5, rgb(0xfff2b0));
    }
    shade(p, rect(0.0, 0.0, a.w, 9.0), rgb(0x8a6a2c), rgb(0x5f4519));
    let mut x = 0.0;
    while x < a.w {
        let w = rng.between(14.0, 28.0);
        p.fill(rect(x, 0.0, 0.8, 9.0), 0.0, Color::BLACK.alpha(0.4));
        p.fill(rect(x + 1.0, 0.0, w - 1.0, 0.8), 0.0, Color::WHITE.alpha(0.2));
        x += w;
    }
    shade(p, rect(0.0, 9.0, a.w, 8.0), Color::BLACK.alpha(0.35), Color::BLACK.alpha(0.0));
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.3));
}

/// A zinc roof of Paris: standing seams, sheets that overlap, a bright ridge along the top, a round window of warm light at each end.
fn zinc(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x5d667f), rgb(0x2f3549));
    const PITCH: f32 = 26.0;
    let mut x = 0.0;
    while x < a.w {
        let tone = rng.between(-0.05, 0.07);
        p.fill(rect(x + 1.0, 0.0, PITCH - 2.0, a.h), 0.0, if tone > 0.0 { Color::WHITE.alpha(tone) } else { Color::BLACK.alpha(-tone) });
        p.fill_gradient(rect(x + 1.0, 0.0, PITCH - 2.0, a.h), 0.0, &[(0.0, Color::WHITE.alpha(0.0)), (0.5, Color::WHITE.alpha(0.06)), (1.0, Color::WHITE.alpha(0.0))], true);
        p.fill(rect(x, 0.0, 1.2, a.h), 0.0, Color::BLACK.alpha(0.45));
        p.fill(rect(x + 1.2, 0.0, 0.8, a.h), 0.0, Color::WHITE.alpha(0.3));
        let mut y = rng.between(10.0, 30.0);
        while y < a.h {
            p.fill(rect(x + 2.0, y, PITCH - 4.0, 0.9), 0.0, Color::BLACK.alpha(0.3));
            p.fill(rect(x + 2.0, y + 0.9, PITCH - 4.0, 0.6), 0.0, Color::WHITE.alpha(0.12));
            y += rng.between(34.0, 52.0);
        }
        x += PITCH;
    }
    for _ in 0..(a.w / 50.0) as usize {
        let x = rng.between(2.0, a.w - 4.0);
        p.fill_gradient(rect(x, 6.0, rng.between(1.0, 3.0), a.h - 10.0), 0.0, &[(0.0, Color::BLACK.alpha(0.2)), (1.0, Color::BLACK.alpha(0.0))], false);
    }
    for side in [0.0, 1.0] {
        let cx = if side == 0.0 { 30.0 } else { a.w - 30.0 };
        let cy = a.h * 0.55;
        p.circle(cx, cy, 11.0, rgb(0x1c2030));
        p.circle(cx, cy, 9.0, rgb(0xd0d4de));
        p.circle(cx, cy, 7.4, rgb(0xffd68a));
        p.circle(cx - 1.5, cy - 1.8, 2.6, rgb(0xfff2c8).alpha(0.8));
        pen(p, (cx - 7.4, cy), (cx + 7.4, cy), 0.9, rgb(0x1c2030));
        pen(p, (cx, cy - 7.4), (cx, cy + 7.4), 0.9, rgb(0x1c2030));
    }
    shade(p, rect(0.0, 0.0, a.w, 6.0), rgb(0xaab2c6), rgb(0x7b849c));
    let mut x = 4.0;
    while x < a.w {
        p.circle(x, 3.0, 0.8, rgb(0x3a4054));
        x += 14.0;
    }
    p.fill(rect(0.0, 0.0, a.w, 0.9), 0.0, Color::WHITE.alpha(0.6));
    p.fill(rect(0.0, 6.0, a.w, 1.0), 0.0, Color::BLACK.alpha(0.4));
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.3));
}

/// Which city a wet street belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Street {
    Saigon,
    Tokyo,
    London,
    NewYork,
}

/// A wet street at night. The same rain and the same smears of light, but each city has its ground: Saigon a lane with dashes, Tokyo a
/// crossing, London paving and a kerb, New York asphalt, a double line and a cover that steams.
fn street(p: &Painter, a: &Rect, rng: &mut Rng, kind: Street) {
    let (top, bottom, lights): (Color, Color, [Color; 3]) = match kind {
        Street::Saigon => (rgb(0x3a4152), rgb(0x1a1d28), [rgb(0xffb347), rgb(0xff6a8a), rgb(0x4fd6c8)]),
        Street::Tokyo => (rgb(0x2a2d4a), rgb(0x10122a), [rgb(0xff4fa0), rgb(0x4fd6ff), rgb(0xb06aff)]),
        Street::London => (rgb(0x4a4a54), rgb(0x24252c), [rgb(0xff6a5a), rgb(0xffc247), rgb(0xdfe8f2)]),
        Street::NewYork => (rgb(0x3a3d45), rgb(0x1c1e23), [rgb(0xffd36b), rgb(0xff5a4a), rgb(0xdfe8f2)]),
    };
    shade(p, *a, top, bottom);
    if kind == Street::London {
        let slab_h = 14.0;
        let mut y = 10.0;
        let mut row = 0;
        while y < a.h {
            let mut x = if row % 2 == 0 { 0.0 } else { -14.0 };
            while x < a.w {
                let t = rng.between(-0.06, 0.08);
                p.fill(rect(x + 0.6, y + 0.6, 27.0, slab_h - 1.2), 0.0, if t > 0.0 { Color::WHITE.alpha(t) } else { Color::BLACK.alpha(-t) });
                x += 28.0;
            }
            p.fill(rect(0.0, y, a.w, 0.8), 0.0, Color::BLACK.alpha(0.4));
            y += slab_h;
            row += 1;
        }
    } else {
        for _ in 0..(a.w * a.h / 30.0) as usize {
            let col = if rng.next() < 0.5 { Color::WHITE.alpha(rng.between(0.03, 0.1)) } else { Color::BLACK.alpha(rng.between(0.08, 0.2)) };
            p.fill(rect(rng.between(0.0, a.w), rng.between(0.0, a.h), 0.9, 0.9), 0.0, col);
        }
    }
    match kind {
        Street::Saigon => {
            let mut x = 0.0;
            while x < a.w {
                p.fill(rect(x, a.h * 0.55, 26.0, 1.6), 0.0, Color::WHITE.alpha(0.55));
                x += 52.0;
            }
        }
        Street::Tokyo => {
            for end in [0.0, 1.0] {
                let x0 = if end == 0.0 { 0.0 } else { a.w - 230.0 };
                let mut x = x0 + 6.0;
                while x < x0 + 224.0 {
                    p.fill(rect(x, 0.0, 10.0, a.h), 0.0, Color::WHITE.alpha(0.3));
                    p.fill(rect(x, 0.0, 1.0, a.h), 0.0, Color::WHITE.alpha(0.15));
                    for _ in 0..4 {
                        p.fill(rect(x + rng.between(0.0, 9.0), rng.between(0.0, a.h), 1.5, 1.0), 0.0, Color::BLACK.alpha(0.3));
                    }
                    x += 19.0;
                }
            }
        }
        Street::London => {
            shade(p, rect(0.0, 0.0, a.w, 10.0), rgb(0x9c9aa0), rgb(0x6c6a72));
            p.fill(rect(0.0, 0.0, a.w, 0.9), 0.0, Color::WHITE.alpha(0.5));
            p.fill(rect(0.0, 9.0, a.w, 1.4), 0.0, Color::BLACK.alpha(0.5));
            let mut x = 0.0;
            while x < a.w {
                p.fill(rect(x, 0.0, 0.8, 10.0), 0.0, Color::BLACK.alpha(0.4));
                x += rng.between(40.0, 70.0);
            }
        }
        Street::NewYork => {
            for yy in [a.h * 0.5 - 2.0, a.h * 0.5 + 1.0] {
                let mut x = 0.0;
                while x < a.w {
                    p.fill(rect(x, yy, 34.0, 1.3), 0.0, rgb(0xf2c230).alpha(0.8));
                    x += 40.0;
                }
            }
            let cx = a.w * 0.08;
            p.circle(cx, a.h * 0.5, 9.0, rgb(0x14161a));
            p.stroke(rect(cx - 9.0, a.h * 0.5 - 9.0, 18.0, 18.0), 9.0, 0.8, rgb(0x70747c));
            for k in -2..=2 {
                pen(p, (cx - 7.0, a.h * 0.5 + k as f32 * 3.0), (cx + 7.0, a.h * 0.5 + k as f32 * 3.0), 0.6, rgb(0x4a4d55));
            }
            for k in 0..3 {
                let kf = k as f32;
                p.circle(cx + (kf - 1.0) * 5.0, a.h * 0.5 - 11.0 - kf * 5.0, 5.0 + kf * 2.0, Color::WHITE.alpha(0.07));
            }
        }
    }
    for i in 0..(a.w / 55.0) as usize {
        smear(p, rng.between(0.0, a.w), rng.between(5.0, 13.0), a.h, lights[i % lights.len()], rng);
    }
    for _ in 0..(a.w * a.h / 1800.0) as usize {
        let (x, y, r) = (rng.between(0.0, a.w), rng.between(2.0, a.h - 2.0), rng.between(2.0, 6.0));
        ring(p, x, y, r, r * 0.4, 0.5, Color::WHITE.alpha(0.22));
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.35));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, Color::WHITE.alpha(0.18));
}

// ----- worlds ---------------------------------------------------------------------------------------------------

/// A line that glows: a wide faint band, a narrower one, and a bright core.
fn neon(p: &Painter, from: (f32, f32), to: (f32, f32), col: Color) {
    pen(p, from, to, 4.0, col.alpha(0.08));
    pen(p, from, to, 2.0, col.alpha(0.22));
    pen(p, from, to, 0.9, col.mix(Color::WHITE, 0.45));
}

/// A circuit board for a city of neon: traces that run straight and bend at right angles, each ending in a via, chips with pins, scan
/// lines, and reflections of signs.
fn circuit(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x1c1338), rgb(0x090615));
    let cols = [rgb(0x4fd6ff), rgb(0xff4fa0), rgb(0xb06aff)];
    let mut x = 0.0;
    while x < a.w {
        p.fill(rect(x, 0.0, 0.5, a.h), 0.0, rgb(0x6a5aff).alpha(0.07));
        x += 12.0;
    }
    let mut y = 0.0;
    while y < a.h {
        p.fill(rect(0.0, y, a.w, 0.5), 0.0, rgb(0x6a5aff).alpha(0.07));
        y += 12.0;
    }
    for i in 0..(a.w / 38.0) as usize {
        let col = cols[i % cols.len()];
        let (mut x, mut y) = ((rng.between(0.0, a.w) / 12.0).floor() * 12.0, (rng.between(0.0, a.h) / 12.0).floor() * 12.0);
        let (mut dx, mut dy) = if rng.next() < 0.5 { (12.0, 0.0) } else { (0.0, 12.0) };
        for _ in 0..rng.between(3.0, 8.0) as usize {
            let len = rng.between(1.0, 4.0).floor();
            let (nx, ny) = (x + dx * len, (y + dy * len).clamp(0.0, a.h));
            neon(p, (x, y), (nx, ny), col);
            (x, y) = (nx, ny);
            if rng.next() < 0.5 {
                let sign = if rng.next() < 0.5 { 1.0 } else { -1.0 };
                let bend = if dx != 0.0 { (0.0, 12.0 * sign) } else { (12.0 * sign, 0.0) };
                let (bx, by) = (x + bend.0, (y + bend.1).clamp(0.0, a.h));
                neon(p, (x, y), (bx, by), col);
                (x, y, dx, dy) = (bx, by, bend.0, bend.1);
            }
        }
        p.circle(x, y, 2.6, col.alpha(0.25));
        p.circle(x, y, 1.6, rgb(0x090615));
        p.stroke(rect(x - 1.6, y - 1.6, 3.2, 3.2), 1.6, 0.7, col.mix(Color::WHITE, 0.4));
    }
    for _ in 0..(a.w / 150.0) as usize + 1 {
        let (x, y) = ((rng.between(10.0, a.w - 40.0) / 6.0).floor() * 6.0, (rng.between(6.0, a.h - 30.0) / 6.0).floor() * 6.0);
        p.fill(rect(x, y, 30.0, 18.0), 1.5, rgb(0x0e0a22));
        p.stroke(rect(x, y, 30.0, 18.0), 1.5, 0.8, rgb(0x6a5aff).alpha(0.6));
        for k in 0..6 {
            let px = x + 3.0 + k as f32 * 4.6;
            p.fill(rect(px, y - 2.5, 1.2, 2.5), 0.0, rgb(0xb7a8ff).alpha(0.7));
            p.fill(rect(px, y + 18.0, 1.2, 2.5), 0.0, rgb(0xb7a8ff).alpha(0.7));
        }
        p.circle(x + 5.0, y + 5.0, 1.2, cols[0].alpha(0.9));
    }
    for i in 0..(a.w / 90.0) as usize {
        smear(p, rng.between(0.0, a.w), rng.between(5.0, 12.0), a.h, cols[i % cols.len()], rng);
    }
    let mut y = 0.0;
    while y < a.h {
        p.fill(rect(0.0, y, a.w, 1.0), 0.0, Color::BLACK.alpha(0.16));
        y += 3.0;
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.4));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, cols[0].alpha(0.7));
    p.fill(rect(0.0, 1.0, a.w, 3.0), 0.0, cols[0].alpha(0.1));
}

/// Deep space: clouds of dust in three colours laid over one another, a dark lane across them, thousands of stars of different sizes and
/// warmth, a few bright ones with four points, and meteors.
fn nebula(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x141b40), rgb(0x04061a));
    let dust = [rgb(0x5a3ea8), rgb(0x2a5ad0), rgb(0xa83a8a)];
    for i in 0..(a.w / 60.0) as usize + 2 {
        let (x, y) = (rng.between(0.0, a.w), rng.between(0.0, a.h));
        let r = rng.between(24.0, 70.0);
        let col = dust[i % dust.len()];
        for (k, m) in [1.0f32, 0.66, 0.36].into_iter().enumerate() {
            p.circle(x + k as f32 * 3.0, y, r * m, col.alpha(0.05 + 0.02 * k as f32));
        }
    }
    for _ in 0..(a.w / 280.0) as usize + 1 {
        let (x, y) = (rng.between(0.0, a.w), rng.between(4.0, a.h - 4.0));
        let len = rng.between(60.0, 200.0);
        p.fill_gradient(rect(x, y, len, rng.between(4.0, 9.0)), 0.0, &[(0.0, Color::BLACK.alpha(0.0)), (0.5, Color::BLACK.alpha(0.35)), (1.0, Color::BLACK.alpha(0.0))], true);
    }
    for _ in 0..(a.w * a.h / 120.0) as usize {
        let (x, y, r) = (rng.between(0.0, a.w), rng.between(0.0, a.h), rng.between(0.3, 0.9));
        let warm = rng.next();
        let col = if warm < 0.25 {
            rgb(0xffd9a8)
        } else if warm < 0.5 {
            rgb(0xb8d0ff)
        } else {
            Color::WHITE
        };
        p.circle(x, y, r, col.alpha(rng.between(0.25, 0.95)));
    }
    for _ in 0..(a.w / 120.0) as usize + 1 {
        let (x, y) = (rng.between(6.0, a.w - 6.0), rng.between(5.0, a.h - 5.0));
        p.circle(x, y, 4.0, rgb(0xb8d0ff).alpha(0.12));
        p.circle(x, y, 1.2, Color::WHITE);
        pen(p, (x - 6.0, y), (x + 6.0, y), 0.5, Color::WHITE.alpha(0.55));
        pen(p, (x, y - 6.0), (x, y + 6.0), 0.5, Color::WHITE.alpha(0.55));
    }
    for _ in 0..(a.w / 500.0) as usize + 1 {
        let (x, y) = (rng.between(40.0, a.w - 40.0), rng.between(4.0, a.h * 0.6));
        for k in 0..14 {
            let f = k as f32 / 14.0;
            pen(p, (x - f * 34.0, y + f * 13.0), (x - (f + 0.07) * 34.0, y + (f + 0.07) * 13.0), 1.2 * (1.0 - f) + 0.2, Color::WHITE.alpha(0.8 * (1.0 - f)));
        }
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.4));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0x9fc4ff).alpha(0.35));
}

/// A rampart: courses of dressed stone with a light on each block, mortar, patches of moss, shadows of the battlements along the top, and a
/// torch in a bracket at each end.
fn rampart(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x6a5b4b), rgb(0x3e342a));
    let mut y = 8.0;
    while y < a.h {
        let h = rng.between(13.0, 17.0);
        let mut x = -rng.between(0.0, 40.0);
        while x < a.w {
            let w = rng.between(28.0, 60.0);
            let tone = rgb(0x84735f).mix(rgb(0x5a4c3e), rng.next());
            p.fill(rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0), 1.0, tone.alpha(0.75));
            p.fill(rect(x + 1.0, y + 1.0, w - 2.0, 1.0), 0.0, Color::WHITE.alpha(0.16));
            p.fill(rect(x + 1.0, y + 1.0, 1.0, h - 2.0), 0.0, Color::WHITE.alpha(0.08));
            p.fill(rect(x + 1.0, y + h - 2.0, w - 2.0, 1.0), 0.0, Color::BLACK.alpha(0.28));
            p.fill(rect(x + w - 2.0, y + 1.0, 1.0, h - 2.0), 0.0, Color::BLACK.alpha(0.2));
            for _ in 0..4 {
                p.circle(x + rng.between(2.0, w - 2.0), y + rng.between(2.0, h - 2.0), rng.between(0.3, 0.8), Color::BLACK.alpha(0.25));
            }
            if rng.next() < 0.08 {
                for _ in 0..8 {
                    p.circle(x + rng.between(1.0, w - 1.0), y + h - rng.between(1.0, 4.0), rng.between(0.8, 1.8), rgb(0x56783a).alpha(0.7));
                }
            }
            x += w;
        }
        p.fill(rect(0.0, y, a.w, 1.0), 0.0, rgb(0x1e1812).alpha(0.7));
        y += h;
    }
    let mut x = 6.0;
    while x < a.w {
        p.fill(rect(x, 0.0, 14.0, 8.0), 0.0, rgb(0x2a231b).alpha(0.65));
        p.fill(rect(x, 0.0, 14.0, 1.0), 0.0, Color::WHITE.alpha(0.2));
        x += 28.0;
    }
    shade(p, rect(0.0, 8.0, a.w, 8.0), Color::BLACK.alpha(0.3), Color::BLACK.alpha(0.0));
    for side in [0.0, 1.0] {
        let tx = if side == 0.0 { 22.0 } else { a.w - 22.0 };
        let ty = a.h * 0.45;
        p.circle(tx, ty - 4.0, 26.0, rgb(0xff8a2a).alpha(0.1));
        p.circle(tx, ty - 4.0, 14.0, rgb(0xff8a2a).alpha(0.16));
        p.fill(rect(tx - 1.2, ty, 2.4, 12.0), 0.0, rgb(0x211a14));
        p.fill(rect(tx - 4.0, ty + 3.0, 8.0, 1.6), 0.0, rgb(0x211a14));
        blob(p, tx, ty - 4.0, 3.2, 6.0, 0.0, rgb(0xff7a1a));
        blob(p, tx, ty - 3.0, 1.8, 4.0, 0.0, rgb(0xffd070));
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.35));
}

/// A frond of fern: a curved stem and a pair of leaflets at every joint, shorter towards the tip.
fn fern(p: &Painter, x: f32, y: f32, len: f32, lean: f32, col: Color) {
    let n = 9;
    let mut prev = (x, y);
    for i in 1..=n {
        let f = i as f32 / n as f32;
        let cur = (x + lean * f * f * len, y - f * len);
        pen(p, prev, cur, 0.8, col);
        let l = (1.0 - f) * len * 0.35 + 2.0;
        pen(p, cur, (cur.0 - l, cur.1 + l * 0.35), 0.7, col.alpha(0.9));
        pen(p, cur, (cur.0 + l, cur.1 + l * 0.35), 0.7, col.alpha(0.9));
        prev = cur;
    }
}

/// Volcanic ground of the dinosaurs: dark basalt, cracks with lava in them, three-toed prints, ferns at the ends and sparks in the air.
fn magma(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x433c31), rgb(0x16110c));
    for _ in 0..(a.w * a.h / 45.0) as usize {
        let col = if rng.next() < 0.5 { Color::WHITE.alpha(rng.between(0.03, 0.09)) } else { Color::BLACK.alpha(rng.between(0.1, 0.25)) };
        p.fill(rect(rng.between(0.0, a.w), rng.between(0.0, a.h), rng.between(0.8, 2.0), rng.between(0.6, 1.4)), 0.0, col);
    }
    for _ in 0..(a.w / 60.0) as usize + 1 {
        let (mut x, mut y) = (rng.between(0.0, a.w), rng.between(2.0, a.h - 2.0));
        let mut ang = rng.between(0.0, std::f32::consts::TAU);
        for step in 0..rng.between(6.0, 14.0) as usize {
            ang += rng.between(-0.8, 0.8);
            let (dx, dy) = (rng.between(4.0, 9.0), rng.between(3.0, 6.0));
            let (nx, ny) = (x + ang.cos() * dx, (y + ang.sin() * dy).clamp(1.0, a.h - 1.0));
            pen(p, (x, y), (nx, ny), 5.0, rgb(0xff5a14).alpha(0.1));
            pen(p, (x, y), (nx, ny), 2.0, rgb(0xff7a1a).alpha(0.4));
            pen(p, (x, y), (nx, ny), 0.8, rgb(0xffd070));
            if step % 3 == 2 {
                let (fx, fy) = (rng.between(-8.0, 8.0), rng.between(-5.0, 5.0));
                pen(p, (nx, ny), (nx + fx, (ny + fy).clamp(1.0, a.h - 1.0)), 1.2, rgb(0xff8a2a).alpha(0.5));
            }
            (x, y) = (nx, ny);
        }
    }
    for _ in 0..(a.w / 160.0) as usize + 1 {
        let (x, y, rot) = (rng.between(10.0, a.w - 10.0), rng.between(8.0, a.h - 8.0), rng.between(-0.5, 0.5));
        let (c, s) = (rot.cos(), rot.sin());
        for (ox, oy) in [(-3.4f32, -2.0f32), (0.0, -3.4), (3.4, -2.0)] {
            blob(p, x + ox * c - oy * s, y + ox * s + oy * c, 1.1, 2.6, rot + ox * 0.15, Color::BLACK.alpha(0.4));
        }
        blob(p, x, y + 1.6, 3.4, 2.4, rot, Color::BLACK.alpha(0.4));
    }
    for side in [0.0, 1.0] {
        let edge = |d: f32| if side == 0.0 { d } else { a.w - d };
        for k in 0..6 {
            let lean = if side == 0.0 { 0.5 } else { -0.5 };
            fern(p, edge(6.0 + k as f32 * 22.0), a.h, rng.between(26.0, 44.0), lean * rng.between(0.4, 1.0), rgb(0x4f8a3a).mix(rgb(0x2a5a28), rng.next()));
        }
    }
    for _ in 0..(a.w / 30.0) as usize {
        let (x, y) = (rng.between(0.0, a.w), rng.between(0.0, a.h));
        p.circle(x, y, 0.9, rgb(0xff9a3a).alpha(rng.between(0.3, 0.9)));
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.4));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xff9a3a).alpha(0.3));
}

// ----- history --------------------------------------------------------------------------------------------------

/// The sea of the Dragon Lord: deep water with rows of scales in it, each a little lighter at its rim, and glints of pearl.
fn dragon_sea(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x23809a), rgb(0x0d3a52));
    let pitch = 18.0;
    let (mut y, mut row) = (6.0, 0);
    while y < a.h + pitch {
        let mut x = if row % 2 == 0 { 0.0 } else { pitch / 2.0 } - pitch;
        while x < a.w + pitch {
            let lift = 0.04 + 0.06 * (y / a.h).clamp(0.0, 1.0);
            p.arc(x, y, pitch / 2.0, 1.4, 0.0, 0.5, Color::BLACK.alpha(0.18));
            p.arc(x, y - 0.8, pitch / 2.0, 1.0, 0.0, 0.5, rgb(0x9fe6e8).alpha(0.16 + lift));
            p.arc(x, y - 0.8, pitch / 2.0 - 2.5, 0.7, 0.05, 0.45, rgb(0x9fe6e8).alpha(0.08));
            x += pitch;
        }
        y += pitch / 2.0;
        row += 1;
    }
    for _ in 0..(a.w * a.h / 900.0) as usize {
        p.circle(rng.between(0.0, a.w), rng.between(0.0, a.h), rng.between(0.4, 0.9), rgb(0xfff2c8).alpha(rng.between(0.3, 0.8)));
    }
    shade(p, rect(0.0, 0.0, a.w, 8.0), rgb(0x062a3a).alpha(0.45), rgb(0x062a3a).alpha(0.0));
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.35));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xe8c15a).alpha(0.6));
}

/// The face of a bronze drum: patina in green, a band of concentric circles joined by tangents along the top, a zigzag below, and rivets.
fn bronze(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x98762f), rgb(0x4a3616));
    for _ in 0..(a.w * a.h / 60.0) as usize {
        let col = match (rng.next() * 3.0) as i32 {
            0 => rgb(0x3f7a5a).alpha(rng.between(0.1, 0.3)),
            1 => rgb(0xe6c36a).alpha(rng.between(0.05, 0.14)),
            _ => Color::BLACK.alpha(rng.between(0.08, 0.2)),
        };
        p.circle(rng.between(0.0, a.w), rng.between(0.0, a.h), rng.between(0.4, 1.4), col);
    }
    let relief = |x: f32, y: f32, w: f32, h: f32| {
        p.fill(rect(x, y + 0.8, w, h), 0.0, Color::BLACK.alpha(0.3));
        p.fill(rect(x, y, w, h), 0.0, rgb(0xd8b45a).alpha(0.7));
        p.fill(rect(x, y, w, 0.7), 0.0, Color::WHITE.alpha(0.3));
    };
    let mut x = 11.0;
    while x < a.w {
        for r in [6.0, 3.8, 1.8] {
            p.circle(x, 14.0, r + 0.8, Color::BLACK.alpha(0.3));
            p.circle(x, 14.0, r, if r > 3.0 { rgb(0xc9a24a) } else { rgb(0x8a6a2a) });
        }
        p.circle(x - 0.8, 13.0, 0.8, Color::WHITE.alpha(0.5));
        if x + 22.0 < a.w {
            pen(p, (x + 6.0, 11.0), (x + 16.0, 11.0), 0.9, rgb(0xd8b45a));
            pen(p, (x + 6.0, 17.0), (x + 16.0, 17.0), 0.9, rgb(0xd8b45a));
        }
        x += 22.0;
    }
    let mut x = 0.0;
    while x < a.w {
        let (y0, y1) = (a.h - 12.0, a.h - 5.0);
        pen(p, (x, y1), (x + 5.0, y0), 1.4, Color::BLACK.alpha(0.3));
        pen(p, (x + 5.0, y0), (x + 10.0, y1), 1.4, Color::BLACK.alpha(0.3));
        pen(p, (x, y1 - 0.8), (x + 5.0, y0 - 0.8), 1.0, rgb(0xd8b45a).alpha(0.8));
        pen(p, (x + 5.0, y0 - 0.8), (x + 10.0, y1 - 0.8), 1.0, rgb(0xd8b45a).alpha(0.8));
        x += 10.0;
    }
    relief(0.0, 4.0, a.w, 1.4);
    relief(0.0, 24.0, a.w, 1.2);
    relief(0.0, a.h - 3.2, a.w, 1.4);
    let mut x = 5.0;
    while x < a.w {
        p.circle(x, 4.7, 1.2, rgb(0xf0d27a));
        x += 22.0;
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.3));
}

/// A village road the day the horse of iron came: olive earth, bamboo at the ends, hoof prints, ash and embers.
fn village(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x6c7a34), rgb(0x3a4420));
    for _ in 0..(a.w * a.h / 40.0) as usize {
        let col = if rng.next() < 0.5 { rgb(0xc9c070).alpha(rng.between(0.04, 0.12)) } else { Color::BLACK.alpha(rng.between(0.08, 0.2)) };
        p.fill(rect(rng.between(0.0, a.w), rng.between(0.0, a.h), rng.between(0.8, 2.4), 0.8), 0.0, col);
    }
    for _ in 0..(a.w / 24.0) as usize {
        let (x, base) = (rng.between(0.0, a.w), rng.between(a.h * 0.4, a.h));
        for i in 0..5 {
            let t = (i as f32 - 2.0) / 2.0;
            pen(p, (x, base), (x + t * 3.0, base - rng.between(4.0, 10.0)), 0.6, rgb(0x9cb450).alpha(0.7));
        }
    }
    for _ in 0..(a.w / 120.0) as usize + 1 {
        let (x, y) = (rng.between(10.0, a.w - 10.0), rng.between(10.0, a.h - 8.0));
        for k in 0..2 {
            let ox = k as f32 * 9.0;
            pen(p, (x + ox - 3.0, y), (x + ox - 1.0, y - 3.0), 1.1, Color::BLACK.alpha(0.35));
            pen(p, (x + ox - 1.0, y - 3.0), (x + ox + 1.0, y - 3.0), 1.1, Color::BLACK.alpha(0.35));
            pen(p, (x + ox + 1.0, y - 3.0), (x + ox + 3.0, y), 1.1, Color::BLACK.alpha(0.35));
        }
    }
    for side in [0.0, 1.0] {
        let edge = |d: f32| if side == 0.0 { d } else { a.w - d };
        for k in 0..7 {
            let x = edge(5.0 + k as f32 * 9.0 + rng.between(-2.0, 2.0));
            let top = rng.between(2.0, 10.0);
            p.fill_gradient(rect(x - 1.8, top, 3.6, a.h - top), 1.6, &[(0.0, rgb(0x7da83a)), (1.0, rgb(0x3d5a1c))], true);
            let mut y = top + 8.0;
            while y < a.h {
                p.fill(rect(x - 2.2, y, 4.4, 1.0), 0.0, rgb(0x2a3d12));
                pen(p, (x, y), (x + 9.0, y - 4.0), 0.9, rgb(0x6f9a32));
                pen(p, (x, y), (x - 9.0, y - 4.5), 0.9, rgb(0x5d8a2a));
                y += rng.between(9.0, 14.0);
            }
            p.fill(rect(x - 1.2, top, 0.8, a.h - top), 0.0, Color::WHITE.alpha(0.18));
        }
    }
    for _ in 0..(a.w / 26.0) as usize {
        let (x, y) = (rng.between(0.0, a.w), rng.between(0.0, a.h));
        p.circle(x, y, 2.6, rgb(0xff7a1a).alpha(0.1));
        p.circle(x, y, 0.8, rgb(0xffb347).alpha(rng.between(0.5, 1.0)));
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.35));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xe8e090).alpha(0.3));
}

/// The citadel of the snail: layers of rammed earth in wavy bands, each with its own colour, the golden shell of a turtle in scutes at both
/// ends, and the moat in front.
fn citadel(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x8a6a3c), rgb(0x4a3620));
    let layers = [rgb(0xb88f55), rgb(0x946e3e), rgb(0xa57d49), rgb(0x7a5a32)];
    let moat = a.h - 10.0;
    let (mut y, mut i) = (0.0, 0);
    while y < moat {
        let h = rng.between(8.0, 14.0);
        let n = (a.w / 22.0) as usize + 2;
        let ph = rng.between(0.0, 6.0);
        let line: Vec<f32> = (0..n).map(|k| 0.5 + 0.28 * (k as f32 * 0.6 + ph).sin()).collect();
        p.chart(rect(0.0, y, a.w, h), &line, h * 0.8, layers[i % layers.len()].alpha(0.55), false);
        p.chart(rect(0.0, y, a.w, h), &line, 0.8, Color::BLACK.alpha(0.3), false);
        y += h;
        i += 1;
    }
    for _ in 0..(a.w * a.h / 50.0) as usize {
        let col = if rng.next() < 0.5 { rgb(0xf0d9a0).alpha(rng.between(0.05, 0.14)) } else { Color::BLACK.alpha(rng.between(0.08, 0.2)) };
        p.circle(rng.between(0.0, a.w), rng.between(0.0, moat), rng.between(0.4, 1.1), col);
    }
    for side in [0.0, 1.0] {
        let edge = |d: f32| if side == 0.0 { d } else { a.w - d };
        for j in 0..3 {
            for k in 0..4 {
                let cx = edge(20.0 + k as f32 * 15.0 + if j % 2 == 0 { 0.0 } else { 7.5 });
                let cy = 8.0 + j as f32 * 13.0;
                let pts: Vec<(f32, f32)> = (0..6)
                    .map(|q| {
                        let t = q as f32 / 6.0 * std::f32::consts::TAU + 0.52;
                        (cx + t.cos() * 7.0, cy + t.sin() * 7.0)
                    })
                    .collect();
                shape(p, &pts, rgb(0xe6c15a).alpha(0.8));
                let inner: Vec<(f32, f32)> = pts.iter().map(|(x, y)| (cx + (x - cx) * 0.62, cy + (y - cy) * 0.62)).collect();
                shape(p, &inner, rgb(0xb88f2a).alpha(0.9));
                p.circle(cx - 1.2, cy - 1.4, 1.0, Color::WHITE.alpha(0.4));
            }
        }
    }
    shade(p, rect(0.0, moat, a.w, a.h - moat), rgb(0x2f6a7a), rgb(0x143e4c));
    let n = (a.w / 24.0) as usize + 2;
    let line: Vec<f32> = (0..n).map(|k| 0.5 + 0.3 * (k as f32 * 0.9).sin()).collect();
    p.chart(rect(0.0, moat + 1.0, a.w, 6.0), &line, 0.7, rgb(0xcdeff0).alpha(0.3), false);
    p.fill(rect(0.0, moat, a.w, 1.0), 0.0, Color::BLACK.alpha(0.5));
    shade(p, rect(0.0, moat - 6.0, a.w, 6.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.3));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xf0d9a0).alpha(0.4));
}

/// A war banner: crimson cloth, woven, with a gold border cut in pennants, medallions with a sun of eight rays, and feathers.
fn banner(p: &Painter, a: &Rect, rng: &mut Rng) {
    let gold = rgb(0xe8c15a);
    shade(p, *a, rgb(0x9a3a5e), rgb(0x4e1a30));
    let mut x = 0.0;
    while x < a.w {
        p.fill(rect(x, 0.0, 0.6, a.h), 0.0, Color::BLACK.alpha(0.08));
        x += 2.4;
    }
    let mut y = 0.0;
    while y < a.h {
        p.fill(rect(0.0, y, a.w, 0.5), 0.0, Color::WHITE.alpha(0.04));
        y += 2.4;
    }
    for i in 0..(a.w / 200.0) as usize + 1 {
        let x = i as f32 * 200.0 + rng.between(0.0, 90.0);
        shape(p, &[(x, 0.0), (x + 40.0, 0.0), (x + 40.0 - a.h, a.h), (x - a.h, a.h)], rgb(0xff9ab8).alpha(0.06));
    }
    let mut x = 20.0 + rng.between(0.0, 10.0);
    while x < a.w {
        if x < 90.0 || x > a.w - 90.0 {
            x += 52.0;
            continue;
        }
        let y = a.h * 0.55;
        p.circle(x, y, 11.0, Color::BLACK.alpha(0.2));
        p.stroke(rect(x - 10.0, y - 10.0, 20.0, 20.0), 10.0, 1.0, gold.alpha(0.8));
        for k in 0..8 {
            let t = k as f32 / 8.0 * std::f32::consts::TAU;
            pen(p, (x + t.cos() * 3.5, y + t.sin() * 3.5), (x + t.cos() * 8.0, y + t.sin() * 8.0), 1.2, gold.alpha(0.85));
        }
        p.circle(x, y, 3.0, gold);
        p.circle(x, y, 1.4, rgb(0x6a1f3c));
        x += 52.0;
    }
    for side in [0.0, 1.0] {
        let edge = |d: f32| if side == 0.0 { d } else { a.w - d };
        for k in 0..4 {
            let bx = edge(12.0 + k as f32 * 18.0);
            let lean = if side == 0.0 { 1.0 } else { -1.0 };
            blob(p, bx + lean * 4.0, a.h * 0.55, 3.0, 10.0, lean * 0.5, rgb(0xf0e6d0).alpha(0.85));
            pen(p, (bx - lean * 2.0, a.h * 0.55 + 9.0), (bx + lean * 5.0, a.h * 0.55 - 9.0), 0.6, rgb(0x9a3a5e));
        }
    }
    let mut x = 0.0;
    while x < a.w {
        shape(p, &[(x, 0.0), (x + 8.0, 0.0), (x + 4.0, 7.0)], gold.alpha(0.9));
        shape(p, &[(x, a.h), (x + 8.0, a.h), (x + 4.0, a.h - 6.0)], gold.alpha(0.7));
        x += 8.0;
    }
    p.fill(rect(0.0, 8.0, a.w, 1.0), 0.0, gold.alpha(0.7));
    p.fill(rect(0.0, a.h - 8.0, a.w, 1.0), 0.0, gold.alpha(0.5));
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.3));
}

/// The river at low tide, with the stakes of the Bach Dang: dark water, banks of mud, rows of sharpened stakes that stand in it and are
/// doubled by their reflections, and mist.
fn tidal(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x3a7686), rgb(0x143846));
    let mut y = 8.0;
    while y < a.h {
        let n = (a.w / 28.0) as usize + 2;
        let ph = rng.between(0.0, 6.0);
        let line: Vec<f32> = (0..n).map(|i| 0.5 + 0.3 * (i as f32 * 0.8 + ph).sin()).collect();
        p.chart(rect(0.0, y - 2.0, a.w, 4.0), &line, 0.7, rgb(0xcdeff0).alpha(0.12), false);
        y += 8.0;
    }
    for row in 0..3 {
        let base = 12.0 + row as f32 * 14.0;
        let scale = 0.7 + row as f32 * 0.3;
        let mut x = rng.between(0.0, 12.0);
        while x < a.w {
            let (h, w) = (rng.between(9.0, 14.0) * scale, 2.6 * scale);
            shape(p, &[(x - w, base), (x + w, base), (x + w * 0.5, base - h), (x, base - h - 3.0), (x - w * 0.5, base - h)], rgb(0x2a1f18));
            shape(p, &[(x + w * 0.1, base), (x + w, base), (x + w * 0.5, base - h), (x + w * 0.1, base - h - 2.0)], rgb(0x1a120d));
            p.fill(rect(x - w + 0.4, base - h, 0.6, h), 0.0, rgb(0x8a7458).alpha(0.7));
            p.fill_gradient(rect(x - w, base, w * 2.0, h * 0.7), 0.0, &[(0.0, rgb(0x1a120d).alpha(0.5)), (1.0, rgb(0x1a120d).alpha(0.0))], false);
            p.fill(rect(x - w - 1.0, base, w * 2.0 + 2.0, 0.8), 0.0, Color::WHITE.alpha(0.3));
            x += rng.between(11.0, 20.0) * scale;
        }
    }
    shade(p, rect(0.0, 0.0, a.w, a.h * 0.6), Color::WHITE.alpha(0.1), Color::WHITE.alpha(0.0));
    shade(p, rect(0.0, a.h - 8.0, a.w, 8.0), rgb(0x5a4a36).alpha(0.0), rgb(0x5a4a36).alpha(0.65));
    for _ in 0..(a.w / 12.0) as usize {
        p.circle(rng.between(0.0, a.w), rng.between(a.h - 8.0, a.h), rng.between(0.6, 1.6), rgb(0x2e2418).alpha(0.5));
    }
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xcdeff0).alpha(0.4));
}

/// The roof of the palace of Thang Long: glazed tiles in jade, in overlapping rows, each with a gold edge, and the round tile of the eaves
/// with a sun on it at the end of every column.
fn roof_tiles(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x2f8a76), rgb(0x1a5446));
    let gold = rgb(0xe8c15a);
    let (w, h) = (16.0, 11.0);
    let (mut y, mut row) = (4.0, 0);
    while y < a.h + h {
        let mut x = if row % 2 == 0 { 0.0 } else { w / 2.0 } - w;
        while x < a.w + w {
            let t = rng.between(-0.05, 0.06);
            p.arc(x + w / 2.0, y, w / 2.0, 6.0, 0.0, 0.5, if t > 0.0 { Color::WHITE.alpha(t) } else { Color::BLACK.alpha(-t) });
            p.arc(x + w / 2.0, y, w / 2.0, 1.2, 0.0, 0.5, Color::BLACK.alpha(0.32));
            p.arc(x + w / 2.0, y - 1.0, w / 2.0, 0.9, 0.05, 0.45, gold.alpha(0.7));
            p.arc(x + w / 2.0, y - 1.6, w / 2.0 - 3.0, 0.7, 0.1, 0.4, Color::WHITE.alpha(0.16));
            x += w;
        }
        y += h / 2.0;
        row += 1;
    }
    for side in [0.0, 1.0] {
        let edge = |d: f32| if side == 0.0 { d } else { a.w - d };
        for k in 0..3 {
            let (cx, cy) = (edge(14.0 + k as f32 * 28.0), a.h * 0.72 - (k % 2) as f32 * 4.0);
            p.circle(cx, cy + 1.0, 10.5, Color::BLACK.alpha(0.3));
            p.circle(cx, cy, 10.0, gold);
            p.circle(cx, cy, 8.2, rgb(0x1f6b55));
            for q in 0..8 {
                let t = q as f32 / 8.0 * std::f32::consts::TAU;
                pen(p, (cx + t.cos() * 2.5, cy + t.sin() * 2.5), (cx + t.cos() * 6.5, cy + t.sin() * 6.5), 1.0, gold);
            }
            p.circle(cx, cy, 2.2, gold);
            p.circle(cx - 3.0, cy - 3.4, 1.2, Color::WHITE.alpha(0.4));
        }
    }
    shade(p, rect(0.0, 0.0, a.w, 5.0), gold.alpha(0.9), rgb(0xb8932f).alpha(0.9));
    p.fill(rect(0.0, 0.0, a.w, 0.9), 0.0, Color::WHITE.alpha(0.5));
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.35));
}

/// The brick of a Cham tower: fine courses of red brick laid with almost no mortar, bands of carved flames in sandstone, and a pointed niche
/// at each end.
fn cham_brick(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0xb4623a), rgb(0x6a3320));
    let mut y = 0.0;
    let mut row = 0;
    while y < a.h {
        let mut x = if row % 2 == 0 { 0.0 } else { -7.0 };
        while x < a.w {
            let w = 14.0;
            let t = rng.between(-0.08, 0.08);
            p.fill(rect(x + 0.5, y + 0.5, w - 1.0, 5.0), 0.0, if t > 0.0 { Color::WHITE.alpha(t) } else { Color::BLACK.alpha(-t) });
            p.fill(rect(x + 0.5, y + 0.5, w - 1.0, 0.8), 0.0, Color::WHITE.alpha(0.1));
            x += w;
        }
        p.fill(rect(0.0, y + 5.4, a.w, 0.7), 0.0, rgb(0x3a1a10).alpha(0.5));
        y += 6.0;
        row += 1;
    }
    for band in [a.h * 0.2, a.h * 0.78] {
        p.fill(rect(0.0, band - 1.0, a.w, 9.0), 0.0, rgb(0xd7b484));
        p.fill(rect(0.0, band - 1.0, a.w, 1.0), 0.0, Color::WHITE.alpha(0.4));
        p.fill(rect(0.0, band + 7.0, a.w, 1.0), 0.0, Color::BLACK.alpha(0.35));
        let mut x = 3.0;
        while x < a.w {
            shape(p, &[(x, band + 7.0), (x + 2.4, band + 1.0), (x + 4.8, band + 7.0)], rgb(0x8a6a3e));
            shape(p, &[(x + 0.8, band + 6.0), (x + 2.4, band + 2.4), (x + 4.0, band + 6.0)], rgb(0xe6cfa6));
            x += 7.0;
        }
    }
    for side in [0.0, 1.0] {
        let cx = if side == 0.0 { 36.0 } else { a.w - 36.0 };
        let (top, bottom) = (a.h * 0.28, a.h * 0.72);
        shape(p, &[(cx - 12.0, bottom), (cx - 12.0, top + 14.0), (cx, top - 4.0), (cx + 12.0, top + 14.0), (cx + 12.0, bottom)], rgb(0xd7b484));
        shape(p, &[(cx - 9.0, bottom), (cx - 9.0, top + 15.0), (cx, top), (cx + 9.0, top + 15.0), (cx + 9.0, bottom)], rgb(0x2a1710));
        shape(p, &[(cx - 7.0, bottom), (cx - 7.0, top + 16.0), (cx, top + 4.0), (cx + 7.0, top + 16.0), (cx + 7.0, bottom)], rgb(0x4a2a1a));
        p.circle(cx, bottom - 8.0, 2.4, rgb(0xe8c15a).alpha(0.9));
    }
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.35));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, Color::WHITE.alpha(0.25));
}

/// A flame as a polygon: a wide base, a bent tip, and a lick at its side.
fn flame(p: &Painter, x: f32, y: f32, w: f32, h: f32, lean: f32, col: Color) {
    shape(
        p,
        &[(x - w, y), (x - w * 0.7, y - h * 0.45), (x - w * 0.2 + lean * 0.4, y - h * 0.7), (x + lean, y - h), (x + w * 0.3 + lean * 0.5, y - h * 0.62), (x + w * 0.8, y - h * 0.35), (x + w, y)],
        col,
    );
}

/// The fort of Ngoc Hoi, burning: a palisade of logs, the glow of fire on them, flames along the foot, arrows that have missed, and smoke.
fn fort(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x5a2a22), rgb(0x1e0d0a));
    let mut x = 0.0;
    while x < a.w {
        let w = rng.between(9.0, 12.0);
        let tone = rgb(0x6a4026).mix(rgb(0x3a2214), rng.next());
        p.fill(rect(x + 0.4, 0.0, w - 0.8, a.h), 1.5, tone);
        p.fill(rect(x + 0.4, 0.0, 1.2, a.h), 0.0, Color::WHITE.alpha(0.12));
        p.fill(rect(x + w - 1.8, 0.0, 1.4, a.h), 0.0, Color::BLACK.alpha(0.3));
        for _ in 0..3 {
            let gx = x + rng.between(1.5, w - 1.5);
            p.fill(rect(gx, rng.between(0.0, a.h * 0.6), 0.5, rng.between(8.0, 24.0)), 0.0, Color::BLACK.alpha(0.28));
        }
        if rng.next() < 0.2 {
            p.circle(x + w / 2.0, rng.between(10.0, a.h - 10.0), 1.8, Color::BLACK.alpha(0.35));
        }
        x += w;
    }
    for _ in 0..(a.w / 100.0) as usize + 1 {
        let (fx, w) = (rng.between(0.0, a.w), rng.between(30.0, 70.0));
        p.fill_gradient(rect(fx - w, 0.0, w * 2.0, a.h), 0.0, &[(0.0, rgb(0xff6a1a).alpha(0.0)), (0.5, rgb(0xff6a1a).alpha(0.22)), (1.0, rgb(0xff6a1a).alpha(0.0))], true);
    }
    p.fill_gradient(rect(0.0, a.h - 16.0, a.w, 16.0), 0.0, &[(0.0, rgb(0xff5a14).alpha(0.0)), (1.0, rgb(0xff5a14).alpha(0.5))], false);
    let mut x = rng.between(0.0, 8.0);
    while x < a.w {
        let h = rng.between(7.0, 15.0);
        flame(p, x, a.h, rng.between(3.0, 5.0), h, rng.between(-2.0, 2.0), rgb(0xff5a14).alpha(0.75));
        flame(p, x, a.h, 2.2, h * 0.6, 0.0, rgb(0xffb347).alpha(0.9));
        x += rng.between(7.0, 14.0);
    }
    for _ in 0..(a.w / 90.0) as usize {
        let (x, y, ang) = (rng.between(10.0, a.w - 10.0), rng.between(6.0, a.h - 14.0), rng.between(-0.9, -0.3));
        let (dx, dy) = (ang.cos() * 18.0, ang.sin() * 18.0);
        pen(p, (x, y), (x + dx, y + dy), 0.8, rgb(0xc8a878));
        shape(p, &[(x + dx, y + dy), (x + dx * 1.2 - dy * 0.08, y + dy * 1.2 + dx * 0.08), (x + dx * 1.2 + dy * 0.08, y + dy * 1.2 - dx * 0.08)], rgb(0x7a7a80));
        for k in 0..3 {
            pen(p, (x, y), (x - dx * 0.2 + dy * 0.15, y - dy * 0.2 - dx * 0.15 + k as f32), 0.6, rgb(0xe8dcc0));
        }
    }
    shade(p, rect(0.0, 0.0, a.w, a.h * 0.5), Color::BLACK.alpha(0.35), Color::BLACK.alpha(0.0));
    shade(p, rect(0.0, 0.0, a.w, 4.0), Color::BLACK.alpha(0.5), Color::BLACK.alpha(0.0));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xff8a3a).alpha(0.45));
}

/// A heap of cash: round bronze coins with a square hole, laid in rows that overlap, each with a rim and a mark of letters, a little gold
/// on the ones that catch the light.
fn mint(p: &Painter, a: &Rect, rng: &mut Rng) {
    shade(p, *a, rgb(0x6a4f16), rgb(0x2e2008));
    let r = 9.0;
    let (mut y, mut row) = (r * 0.6, 0);
    while y < a.h + r {
        let mut x = if row % 2 == 0 { r } else { r * 2.0 };
        while x < a.w + r {
            let (cx, cy) = (x + rng.between(-1.0, 1.0), y + rng.between(-1.0, 1.0));
            let gold = rng.next() < 0.25;
            let body = if gold { rgb(0xe0b84e) } else { rgb(0xa8812c).mix(rgb(0x7a5a1c), rng.next()) };
            p.circle(cx + 0.6, cy + 1.2, r, Color::BLACK.alpha(0.4));
            p.circle(cx, cy, r, rgb(0x3a2a0a));
            p.circle(cx, cy, r - 0.9, body);
            p.circle(cx, cy, r - 2.4, body.mix(Color::BLACK, 0.18));
            p.circle(cx, cy, r - 3.0, body);
            p.fill(rect(cx - 2.6, cy - 2.6, 5.2, 5.2), 0.0, rgb(0x1a1204));
            p.fill(rect(cx - 2.6, cy - 2.6, 5.2, 0.8), 0.0, Color::BLACK.alpha(0.4));
            for (ox, oy, w, h) in [(0.0, -5.6, 1.4, 2.2), (0.0, 4.4, 1.4, 2.2), (-5.6, 0.0, 2.2, 1.4), (4.4, 0.0, 2.2, 1.4)] {
                p.fill(rect(cx + ox - w / 2.0, cy + oy - h / 2.0 + 0.6, w, h), 0.0, Color::BLACK.alpha(0.35));
                p.fill(rect(cx + ox - w / 2.0, cy + oy - h / 2.0, w, h), 0.0, body.mix(Color::WHITE, 0.35));
            }
            p.arc(cx, cy, r - 1.4, 0.8, 0.55, 0.8, Color::WHITE.alpha(if gold { 0.6 } else { 0.3 }));
            x += r * 2.0 - 1.0;
        }
        y += r * 1.55;
        row += 1;
    }
    let mut x = 0.0;
    while x < a.w {
        pen(p, (x, a.h * 0.3), (x + 20.0, a.h * 0.3 + 1.0), 1.2, rgb(0xc0392b).alpha(0.8));
        x += 60.0;
    }
    shade(p, rect(0.0, 0.0, a.w, 6.0), Color::BLACK.alpha(0.4), Color::BLACK.alpha(0.0));
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.4));
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xffe9a0).alpha(0.5));
}

/// A driver seen from the front: a rubber surround, a cone in rings, a dust cap and a ring of the accent colour. The equaliser bars of the
/// stage stand on these two, so they stay where `stage.rs` expects them.
fn cone(p: &Painter, cx: f32, cy: f32, accent: Color) {
    p.circle(cx, cy + 1.2, 26.5, Color::BLACK.alpha(0.28));
    p.circle(cx, cy, 25.5, rgb(0x1a1b1d));
    p.circle(cx, cy, 24.0, rgb(0x5d6064));
    p.circle(cx, cy, 22.0, rgb(0x232427));
    p.circle(cx, cy, 20.0, rgb(0x2f3033));
    p.circle(cx, cy, 15.0, rgb(0x26272a));
    p.circle(cx, cy, 13.5, rgb(0x34363a));
    p.circle(cx, cy, 8.0, rgb(0x1d1e20));
    p.circle(cx - 1.2, cy - 1.4, 6.0, rgb(0x4a4c52));
    p.circle(cx - 2.0, cy - 2.4, 2.0, Color::WHITE.alpha(0.35));
    p.arc(cx, cy, 23.0, 1.0, 0.55, 0.8, Color::WHITE.alpha(0.20));
    p.arc(cx, cy, 14.5, 1.0, 0.0, 1.0, accent.alpha(0.55));
}

/// A speaker bar: brushed aluminium, a bevelled top lip, a darker front, a grille of holes at each end, two drivers, and a row of small
/// LED slots that wait along the top lip.
fn aluminium(p: &Painter, a: &Rect, rng: &mut Rng, accent: Color) {
    shade(p, *a, rgb(0xd3d5d7), rgb(0x9a9da1));
    // Brushing: long, faint, horizontal lines of different lengths.
    for _ in 0..(a.h * a.w / 160.0) as usize {
        let (x, y, len) = (rng.between(-10.0, a.w), rng.between(0.0, a.h), rng.between(20.0, 160.0));
        let col = if rng.next() < 0.5 { Color::WHITE.alpha(rng.between(0.06, 0.20)) } else { Color::BLACK.alpha(rng.between(0.03, 0.09)) };
        p.fill(rect(x.max(0.0), y, len.min(a.w - x.max(0.0)).max(0.0), 0.5), 0.0, col);
    }
    // The grille at each end: staggered holes, and the metal drawn back around them.
    let reach = 78.0f32.min(a.w / 2.0);
    for side in [0.0, 1.0] {
        let x0 = if side == 0.0 { 4.0 } else { a.w - reach };
        let mut y = 8.0;
        let mut row = 0;
        while y < a.h - 6.0 {
            let mut x = x0 + if row % 2 == 0 { 0.0 } else { 2.4 };
            while x < x0 + reach - 4.0 {
                p.circle(x, y, 0.95, Color::BLACK.alpha(0.55));
                p.circle(x, y + 0.5, 0.95, Color::WHITE.alpha(0.18));
                p.circle(x, y, 0.8, Color::BLACK.alpha(0.5));
                x += 4.8;
            }
            y += 4.2;
            row += 1;
        }
    }
    for cx in [34.0, a.w - 34.0] {
        cone(p, cx, a.h / 2.0, accent);
    }
    // The LED slots: dim, in the middle, between the drivers.
    let n = (((a.w - 160.0) / 9.0) as i32).max(0);
    let x0 = (a.w - n as f32 * 9.0) / 2.0;
    for i in 0..n {
        let x = x0 + i as f32 * 9.0;
        p.fill(rect(x, 3.0, 5.0, 1.8), 0.9, Color::BLACK.alpha(0.35));
        p.fill(rect(x + 0.4, 3.3, 4.2, 1.0), 0.5, accent.alpha(0.28));
    }
    // The lips: a bright bevel along the top and a dark one along the front.
    p.fill(rect(0.0, 0.0, a.w, 1.4), 0.0, Color::WHITE.alpha(0.75));
    p.fill(rect(0.0, 1.4, a.w, 0.8), 0.0, Color::BLACK.alpha(0.08));
    shade(p, rect(0.0, a.h - 5.0, a.w, 5.0), Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.30));
    p.fill(rect(0.0, a.h - 1.0, a.w, 1.0), 0.0, Color::BLACK.alpha(0.5));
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

/// Where the lanterns hang, in units from the left.
pub fn lanterns(width: f32) -> Vec<f32> {
    (0..).map(|i| 80.0 + i as f32 * 170.0).take_while(|x| *x < width - 40.0).collect()
}

/// A tapering limb, wide at one end and narrow at the other.
#[allow(clippy::too_many_arguments)]
fn limb(p: &Painter, x0: f32, y0: f32, x1: f32, y1: f32, w0: f32, w1: f32, col: Color) {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let len = dx.hypot(dy).max(0.001);
    let (nx, ny) = (-dy / len, dx / len);
    p.contours(&[vec![(x0 + nx * w0, y0 + ny * w0), (x1 + nx * w1, y1 + ny * w1), (x1 - nx * w1, y1 - ny * w1), (x0 - nx * w0, y0 - ny * w0)]], rect(0.0, 0.0, 0.0, 0.0), col);
}

/// A blossom of five round petals, a heart and a few stamens, with one bright petal to the light; or a bud with a green calyx. Peach is pink
/// (`mai` false), apricot is yellow (`mai` true).
fn blossom(p: &Painter, x: f32, y: f32, r: f32, open: bool, mai: bool) {
    use std::f32::consts::TAU;
    let (petal, bright, heart, stamen) = if mai { (rgb(0xf3c21e), rgb(0xffe88a), rgb(0xb5651d), rgb(0x8a3a10)) } else { (rgb(0xff9db8), rgb(0xffc7d6), rgb(0xffd36b), rgb(0xb3121a)) };
    if !open {
        p.circle(x, y, r * 0.6, petal.mix(rgb(0xff6a8a), 0.3));
        p.circle(x, y + r * 0.5, r * 0.3, rgb(0x5a8a3a));
        return;
    }
    for k in 0..5 {
        let t = k as f32 / 5.0 * TAU;
        p.circle(x + t.cos() * r * 0.72, y + t.sin() * r * 0.72, r * 0.52, petal);
        p.circle(x + t.cos() * r * 0.72 - r * 0.12, y + t.sin() * r * 0.72 - r * 0.12, r * 0.3, bright.alpha(0.8));
    }
    p.circle(x, y, r * 0.44, heart);
    for k in 0..5 {
        let t = k as f32 / 5.0 * TAU + 0.3;
        p.circle(x + t.cos() * r * 0.34, y + t.sin() * r * 0.34, r * 0.08, stamen);
    }
}

/// A firework burst: a ring of trails radiating from a bright core, fading outward, with a gleam at each tip.
fn firework(p: &Painter, x: f32, y: f32, r: f32, col: Color) {
    use std::f32::consts::TAU;
    p.circle(x, y, r * 1.05, col.alpha(0.07));
    let n = 18;
    for k in 0..n {
        let t = k as f32 / n as f32 * TAU;
        for s in 1..6 {
            let f = s as f32 / 6.0;
            p.circle(x + t.cos() * r * f, y + t.sin() * r * f, (1.0 - f) * 0.9 + 0.3, col.alpha(0.9 - f * 0.6));
        }
        p.circle(x + t.cos() * r, y + t.sin() * r, 1.1, col.mix(Color::WHITE, 0.5));
    }
    p.circle(x, y, 1.8, rgb(0xfff2c8));
    for k in 0..6 {
        let t = k as f32 / 6.0 * TAU + 0.4;
        p.circle(x + t.cos() * r * 0.5, y + t.sin() * r * 0.5 + r * 0.5, 0.7, col.alpha(0.5));
    }
}

/// A branch of peach blossom that forks again and again, thinner each time, carrying blossoms and buds, with a spray of them at every tip.
#[allow(clippy::too_many_arguments)]
fn peach(p: &Painter, rng: &mut Rng, x: f32, y: f32, ang: f32, len: f32, th: f32, depth: u32, mai: bool) {
    let (ex, ey) = (x + ang.cos() * len, y + ang.sin() * len);
    limb(p, x, y, ex, ey, th, th * 0.6, rgb(0x4a2a1a));
    limb(p, x, y, ex, ey, th * 0.4, th * 0.2, rgb(0x6a4028));
    // Blossoms run along the limb, a little off to each side, so the branch is flowered rather than bare.
    for t in [0.3, 0.55, 0.8] {
        if rng.next() < 0.8 {
            let (bx, by) = (x + ang.cos() * len * t - ang.sin() * rng.between(-2.0, 2.0), y + ang.sin() * len * t + ang.cos() * rng.between(-2.0, 2.0));
            let (r, open) = (rng.between(1.7, 2.6), rng.next() < 0.72);
            blossom(p, bx, by, r, open, mai);
        }
    }
    if depth == 0 || len < 7.0 {
        for _ in 0..6 {
            let (dx, dy, r) = (rng.between(-3.0, 3.0), rng.between(-3.0, 3.0), rng.between(1.6, 2.6));
            let open = rng.next() < 0.72;
            blossom(p, ex + dx, ey + dy, r, open, mai);
        }
        return;
    }
    let n = 2 + (rng.next() < 0.45) as u32;
    for _ in 0..n {
        let na = ang + rng.between(-0.95, 0.95);
        let nl = len * rng.between(0.52, 0.76);
        peach(p, rng, ex, ey, na, nl, th * 0.66, depth - 1, mai);
    }
    let r = rng.between(1.8, 2.4);
    blossom(p, ex, ey, r, true, mai);
}

/// A red lucky-money envelope on a short string: a gold top band, a shaded spine and a gold coin.
fn lixi(p: &Painter, x: f32, top: f32, drop: f32) {
    let (red, gold) = (rgb(0xd9232d), rgb(0xe8c15a));
    p.fill(rect(x - 0.2, top, 0.4, drop), 0.0, gold.alpha(0.8));
    p.fill(rect(x - 2.6, top + drop, 5.2, 7.2), 0.6, red);
    p.fill(rect(x - 2.6, top + drop, 0.8, 7.2), 0.0, rgb(0xb3121a));
    p.fill(rect(x - 2.6, top + drop, 5.2, 1.6), 0.0, gold);
    p.circle(x, top + drop + 4.6, 1.4, gold);
    p.fill(rect(x - 0.5, top + drop + 3.8, 1.0, 1.6), 0.0, rgb(0xb3121a));
}

/// A banh chung: a square cake of glutinous rice wrapped in a green leaf, tied across both ways with pale lat, a red label in the middle.
fn banh_chung(p: &Painter, x: f32, base: f32, s: f32) {
    let leaf = rgb(0x3a6b2a);
    p.fill(rect(x - 5.2 * s, base + 0.6 * s, 10.4 * s, 1.0 * s), 0.0, rgb(0x14240f).alpha(0.4));
    p.fill(rect(x - 5.0 * s, base - 10.0 * s, 10.0 * s, 10.0 * s), 0.6, leaf);
    p.fill(rect(x - 5.0 * s, base - 10.0 * s, 10.0 * s, 1.4 * s), 0.0, leaf.mix(Color::WHITE, 0.18));
    p.fill(rect(x - 5.0 * s, base - 2.2 * s, 10.0 * s, 2.2 * s), 0.0, leaf.mix(Color::BLACK, 0.28));
    for dx in [-2.3f32, 2.3] {
        p.fill(rect(x + dx * s - 0.5 * s, base - 10.0 * s, 1.0 * s, 10.0 * s), 0.0, rgb(0xd9c98a));
        p.fill(rect(x + dx * s + 0.3 * s, base - 10.0 * s, 0.3 * s, 10.0 * s), 0.0, rgb(0xb5a36a));
    }
    for dy in [-2.3f32, 2.3] {
        p.fill(rect(x - 5.0 * s, base - 5.0 * s + dy * s - 0.5 * s, 10.0 * s, 1.0 * s), 0.0, rgb(0xd9c98a));
    }
    p.fill(rect(x - 1.7 * s, base - 6.7 * s, 3.4 * s, 3.4 * s), 0.4 * s, rgb(0xd9232d));
    p.circle(x, base - 5.0 * s, 0.9 * s, rgb(0xe8c15a));
}

/// A couplet banner: a slim red scroll with a gold edge and a column of gold marks for the characters.
fn couplet(p: &Painter, x: f32, top: f32, h: f32) {
    let gold = rgb(0xe8c15a);
    p.fill(rect(x - 2.6, top - 1.0, 5.2, 1.2), 0.0, rgb(0x8a1410));
    p.fill(rect(x - 3.0, top, 6.0, h), 0.6, rgb(0xd9232d));
    p.fill(rect(x - 3.0, top, 0.7, h), 0.0, gold.alpha(0.8));
    p.fill(rect(x + 2.3, top, 0.7, h), 0.0, gold.alpha(0.8));
    let mut y = top + 3.0;
    while y < top + h - 2.0 {
        p.fill(rect(x - 1.4, y, 2.8, 2.4), 0.3, gold.alpha(0.85));
        y += 5.0;
    }
}

/// Peach blossom framing the scene from the top corners, red lanterns on a string, and a pair of couplet banners.
pub fn tet(p: &Painter) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xff6a5a).alpha(0.0)), (1.0, rgb(0xff8a5a).alpha(0.22))], false);
    let mut rng = Rng(0x0007_e724);
    // Fireworks high in the sky, a few across the width, in festive colours.
    let cols = [rgb(0xffd23a), rgb(0xff5a7a), rgb(0x5ad6ff), rgb(0xff9a3a), rgb(0xffffff)];
    let mut fx = a.w * 0.14;
    let mut fi = 0;
    while fx < a.w - 20.0 {
        firework(p, fx, a.h * (0.2 + 0.12 * (fi % 3) as f32), a.h * (0.2 + 0.05 * (fi % 2) as f32), cols[fi % cols.len()]);
        fx += rng.between(200.0, 320.0);
        fi += 1;
    }
    if a.w > 260.0 {
        couplet(p, 22.0, 3.0, a.h * 0.62);
        couplet(p, a.w - 22.0, 3.0, a.h * 0.62);
    }
    for x in lanterns(a.w) {
        let gold = rgb(0xe8c15a);
        p.fill(rect(x - 0.4, 0.0, 0.8, 5.0), 0.0, gold.alpha(0.9));
        p.circle(x, 13.0, 11.0, rgb(0xff8a3a).alpha(0.12));
        p.fill(rect(x - 3.2, 5.0, 6.4, 1.6), 0.0, gold);
        p.fill(rect(x - 6.0, 6.5, 12.0, 13.0), 6.0, rgb(0xd9232d));
        p.fill(rect(x - 5.2, 7.2, 2.0, 11.6), 2.0, rgb(0xff6a5a).alpha(0.6));
        for rib in [-3.0, 0.0, 3.0] {
            p.fill(rect(x + rib - 0.3, 6.5, 0.6, 13.0), 0.0, rgb(0x8a1410).alpha(0.6));
        }
        p.fill(rect(x - 3.2, 19.0, 6.4, 1.6), 0.0, gold);
        p.fill(rect(x - 0.4, 20.6, 0.8, 4.0), 0.0, gold.alpha(0.9));
        for t in [-1.2, 0.0, 1.2] {
            p.fill(rect(x + t - 0.2, 24.0, 0.4, 5.0), 0.0, rgb(0xd9232d));
        }
        p.circle(x, 24.0, 1.1, gold);
    }
    // Peach (pink) frames one corner, apricot (yellow mai) the other; the sprigs between alternate the two.
    let reach = (a.w * 0.15).clamp(34.0, 100.0);
    peach(p, &mut rng, -4.0, 1.0, 0.5, reach, 3.4, 4, false);
    peach(p, &mut rng, a.w + 4.0, 1.0, std::f32::consts::PI - 0.5, reach, 3.4, 4, true);
    // Smaller flowering sprigs hang from the top across the width, so on a wide bar the blossom is everywhere, not only in the corners.
    let mut sx = 150.0;
    let mut i = 0;
    while sx < a.w - 40.0 {
        let ang = std::f32::consts::FRAC_PI_2 + if i % 2 == 0 { 0.5 } else { -0.5 };
        peach(p, &mut rng, sx, -3.0, ang, reach * 0.4, 2.1, 2, i % 2 == 0);
        sx += rng.between(170.0, 250.0);
        i += 1;
    }
    for _ in 0..(a.w / 80.0) as usize {
        let (bx, by, r) = (rng.between(0.0, a.w), rng.between(4.0, a.h - 6.0), rng.between(1.2, 2.0));
        let (open, mai) = (rng.next() < 0.6, rng.next() < 0.5);
        blossom(p, bx, by, r, open, mai);
    }
    // Lucky-money envelopes hanging from the top, between the lanterns.
    let mut lx = 165.0;
    while lx < a.w - 30.0 {
        lixi(p, lx, 2.0, rng.between(4.0, 9.0));
        lx += rng.between(150.0, 230.0);
    }
    // A small stack of banh chung standing at each bottom corner.
    if a.w > 140.0 {
        for cx in [34.0, a.w - 34.0] {
            banh_chung(p, cx, a.h, 1.0);
            banh_chung(p, cx, a.h - 9.5, 0.78);
        }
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
/// A coconut palm: a leaning trunk with rings and a crown of arching fronds.
fn palm(p: &Painter, x: f32, base: f32, h: f32) {
    let lean = h * 0.16;
    for k in 0..(h / 2.0) as usize {
        let t = k as f32 / (h / 2.0);
        p.fill(rect(x + lean * t * t - 0.7, base - h * t, 1.4, 1.6), 0.0, rgb(0x6a4a2e).mix(rgb(0x8a6a44), (k % 2) as f32));
    }
    let (cx, cy) = (x + lean, base - h);
    for k in 0..7 {
        let ang = std::f32::consts::PI * (0.12 + 0.76 * k as f32 / 6.0);
        let (ex, ey) = (cx - ang.cos() * h * 0.5, cy - ang.sin() * h * 0.38);
        let col = rgb(0x2f7d3f).mix(rgb(0x5aa85a), (k % 2) as f32 * 0.4);
        p.contours(&[vec![(cx, cy - 0.6), (ex, ey), (ex + 0.6, ey + 2.6), (cx, cy + 1.0)]], rect(0.0, 0.0, 0.0, 0.0), col);
    }
    p.circle(cx - 1.4, cy + 1.2, 0.9, rgb(0x6a4a2e));
    p.circle(cx + 1.2, cy + 1.6, 0.9, rgb(0x6a4a2e));
}

/// A telegraph pole beside the line, with a crossarm, insulators and a wire that sags to the next.
fn pole(p: &Painter, x: f32, base: f32, h: f32, wire_to: f32) {
    p.fill(rect(x - 0.4, base - h, 0.8, h), 0.0, rgb(0x3a2e24));
    p.fill(rect(x - 3.0, base - h + 1.0, 6.0, 0.8), 0.0, rgb(0x3a2e24));
    for dx in [-2.4, 2.4] {
        p.fill(rect(x + dx - 0.3, base - h - 0.4, 0.6, 1.2), 0.0, rgb(0x2a2018));
    }
    let span = (wire_to - x).max(1.0);
    let mut px = x;
    while px < wire_to {
        let t0 = (px - x) / span;
        let t1 = ((px + 4.0).min(wire_to) - x) / span;
        let sag = |t: f32| base - h + 0.6 + 3.0 * (t - t * t);
        p.contours(&[vec![(px, sag(t0)), (px + 4.0, sag(t1)), (px + 4.0, sag(t1) + 0.3), (px, sag(t0) + 0.3)]], rect(0.0, 0.0, 0.0, 0.0), rgb(0x2a2018).alpha(0.7));
        px += 4.0;
    }
}

/// A country railway station: a cream hall with a tiled roof, a lit sign, a door and windows, and a short platform.
fn station(p: &Painter, x: f32, base: f32) {
    p.fill(rect(x - 16.0, base - 4.0, 34.0, 4.0), 0.0, rgb(0xb8ac90));
    p.fill(rect(x - 14.0, base - 16.0, 28.0, 12.0), 0.0, rgb(0xf0e0b8));
    p.fill(rect(x - 14.0, base - 16.0, 28.0, 1.4), 0.0, rgb(0xfff2d0));
    p.fill(rect(x - 14.0, base - 5.0, 28.0, 1.2), 0.0, rgb(0xcab58a));
    p.contours(&[vec![(x - 17.0, base - 16.0), (x + 17.0, base - 16.0), (x + 13.0, base - 21.0), (x - 13.0, base - 21.0)]], rect(0.0, 0.0, 0.0, 0.0), rgb(0xb5442f));
    p.fill(rect(x - 17.0, base - 16.0, 34.0, 1.0), 0.0, rgb(0xd9684a));
    p.fill(rect(x - 6.0, base - 14.5, 12.0, 2.6), 0.4, rgb(0x2a6a7a));
    p.fill(rect(x - 3.0, base - 11.0, 6.0, 7.0), 0.0, rgb(0x6a3a2a));
    for dx in [-10.0, 8.0] {
        p.fill(rect(x + dx, base - 11.0, 4.0, 4.0), 0.4, rgb(0xaedfff));
        p.fill(rect(x + dx + 1.8, base - 11.0, 0.4, 4.0), 0.0, rgb(0x6a3a2a));
    }
}

/// The countryside the Reunification train runs through: hazy mountains, rice paddies stepping down to the line, coconut palms, telegraph
/// poles with wires, a little station, and the ballasted track with two steel rails at the foot.
pub fn rail_scene(p: &Painter) {
    let a = p.area();
    let base = a.h;
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xdceeff)), (0.55, rgb(0xcfe6f0)), (1.0, rgb(0xe8dcc0))], false);
    let mut rng = Rng(0x7a11_0c0d);
    hills(p, &a, rgb(0x8aa8c4), 20.0, 12.0, 0.005, 0.9);
    hills(p, &a, rgb(0x5d8a78), 12.0, 8.0, 0.011, 2.2);
    for (yf, col) in [(base - 20.0, rgb(0x7bbf5e)), (base - 15.0, rgb(0x68ae4e)), (base - 10.0, rgb(0x569a40))] {
        p.fill(rect(0.0, yf, a.w, 5.4), 0.0, col);
        p.fill(rect(0.0, yf, a.w, 0.8), 0.0, rgb(0xd8e8a0));
        for _ in 0..(a.w / 26.0) as usize {
            p.fill(rect(rng.between(0.0, a.w), yf + rng.between(1.5, 4.5), rng.between(3.0, 9.0), 0.6), 0.0, rgb(0xeafbff).alpha(0.4));
        }
    }
    for _ in 0..(a.w / 180.0) as usize + 1 {
        palm(p, rng.between(0.0, a.w), base - 9.0, rng.between(14.0, 20.0));
    }
    let gap = (a.w / (a.w / 90.0).floor().max(1.0)).max(40.0);
    let mut px = gap * 0.4;
    while px < a.w {
        pole(p, px, base - 5.5, 12.0, px + gap);
        px += gap;
    }
    if a.w > 260.0 {
        station(p, a.w * 0.8, base - 5.5);
    }
    p.fill(rect(0.0, base - 5.5, a.w, 5.5), 0.0, rgb(0x7a6a50));
    p.fill(rect(0.0, base - 5.5, a.w, 0.8), 0.0, rgb(0x9a8a6c));
    let mut x = 1.0;
    while x < a.w {
        p.fill(rect(x, base - 4.0, 4.0, 4.0), 0.0, rgb(0x4a3422));
        x += 7.0;
    }
    for (y, col) in [(base - 4.0, rgb(0x98a0aa)), (base - 1.4, rgb(0x8a929c))] {
        p.fill(rect(0.0, y - 0.2, a.w, 1.1), 0.0, rgb(0x20242a).alpha(0.4));
        p.fill(rect(0.0, y, a.w, 0.9), 0.0, col);
        p.fill(rect(0.0, y, a.w, 0.35), 0.0, Color::WHITE.alpha(0.5));
    }
}

/// The Reunification train, 18 high, going to the right: carriages of 40 in a blue-and-cream livery with passengers at the windows, and a
/// diesel locomotive of 34 with a red front, a cab, roof fans and headlights.
pub fn train(p: &Painter) {
    let a = p.area();
    let (body, cream, dark, red) = (rgb(0x2b5fa8), rgb(0xf0e6cc), rgb(0x1a3f72), rgb(0xc0392b));
    let carriages = ((a.w - 34.0) / 40.0).max(0.0) as usize;
    let wheels = |p: &Painter, cx: f32, r: f32| {
        p.circle(cx, 16.2, r, rgb(0x14141a));
        p.circle(cx, 16.2, r * 0.45, rgb(0x4a4a54));
        p.circle(cx - r * 0.3, 16.2 - r * 0.3, r * 0.2, rgb(0x8a8a92));
    };
    for i in 0..carriages {
        let x = i as f32 * 40.0;
        p.fill(rect(x + 0.6, 16.6, 39.0, 1.2), 0.0, rgb(0x14141a).alpha(0.3));
        p.fill(rect(x + 1.0, 3.0, 38.0, 11.2), 1.4, body);
        p.fill(rect(x + 1.0, 3.0, 38.0, 2.0), 0.0, dark);
        p.fill(rect(x + 3.0, 2.2, 34.0, 1.2), 1.0, rgb(0x8a98aa));
        p.fill(rect(x + 1.0, 5.6, 38.0, 4.6), 0.0, cream);
        for w in 0..6 {
            let wx = x + 3.6 + w as f32 * 6.1;
            p.fill(rect(wx, 6.1, 4.6, 3.4), 0.5, rgb(0x26394c));
            p.fill(rect(wx, 6.1, 4.6, 1.0), 0.0, rgb(0x9fd0ef).alpha(0.7));
            p.circle(wx + 2.3, 8.4, 1.0, rgb(0xd9a574));
        }
        p.fill(rect(x + 1.0, 11.6, 38.0, 1.4), 0.0, red);
        p.fill(rect(x + 1.0, 13.0, 38.0, 1.6), 0.0, dark);
        wheels(p, x + 7.0, 1.8);
        wheels(p, x + 13.0, 1.8);
        wheels(p, x + 27.0, 1.8);
        wheels(p, x + 33.0, 1.8);
        p.fill(rect(x + 38.6, 13.4, 2.0, 1.0), 0.0, rgb(0x2a2a2a));
    }
    let x = carriages as f32 * 40.0;
    p.fill(rect(x + 0.6, 16.6, 33.0, 1.2), 0.0, rgb(0x14141a).alpha(0.3));
    p.fill(rect(x + 1.0, 2.6, 31.0, 11.6), 1.6, body);
    p.fill(rect(x + 23.0, 2.6, 9.0, 11.6), 1.4, red);
    p.fill(rect(x + 1.0, 2.6, 31.0, 2.0), 0.0, dark);
    for fx in [8.0, 16.0] {
        p.circle(x + fx, 2.4, 1.7, rgb(0x34485c));
        p.circle(x + fx, 2.4, 0.9, rgb(0x22303e));
    }
    p.fill(rect(x + 1.0, 6.2, 22.0, 2.6), 0.0, cream);
    p.fill(rect(x + 24.0, 4.2, 5.2, 3.6), 0.7, rgb(0x26394c));
    p.fill(rect(x + 24.0, 4.2, 5.2, 1.1), 0.0, rgb(0x9fd0ef).alpha(0.7));
    p.fill(rect(x + 2.0, 9.6, 20.0, 1.4), 0.0, rgb(0xf2c230));
    p.circle(x + 30.0, 8.6, 2.4, rgb(0xfff0a0).alpha(0.3));
    p.circle(x + 30.0, 8.6, 1.2, rgb(0xfff0a0));
    p.circle(x + 29.6, 11.6, 1.0, rgb(0xfff0a0));
    p.fill(rect(x + 5.0, 0.8, 2.6, 2.0), 0.0, rgb(0x2a2a2a));
    p.fill(rect(x + 1.0, 13.2, 31.0, 1.6), 0.0, dark);
    wheels(p, x + 7.0, 2.0);
    wheels(p, x + 12.5, 2.0);
    wheels(p, x + 18.0, 2.0);
    wheels(p, x + 27.0, 1.8);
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

    #[test]
    fn only_hanoi_uses_the_taller_scene() {
        for theme in THEMES {
            let Some(skin) = theme.art.and_then(named) else { continue };
            let expected = if theme.id == smooth_core::themes::ThemeId::Hanoi { crate::hanoi::HEIGHT } else { SCENE };
            assert_eq!(skin.scene_height(), expected, "{}", theme.name);
        }
    }

    const _: () = assert!(crate::hanoi::HEIGHT > SCENE);

    /// What is painted is what the palette was checked against: the middle of the body is the colour `core` made the palette
    /// for, and the text of the palette is readable at both ends of it, however the theme is lit.
    #[test]
    fn every_painted_body_is_what_its_palette_was_checked_against() {
        let mut bad = vec![];
        for theme in THEMES {
            let Some(art) = theme.art else { continue };
            let skin = named(art).unwrap_or_else(|| panic!("{art} is not painted"));
            let pal = theme.id.palette(true, rgb(0x70bfff), 0.62);
            if theme.cards {
                // The text lies on the card of its island, whatever is painted under it.
                if pal.text.contrast(pal.solid) < 4.5 {
                    bad.push(format!("{art}: text on its card {} is only {:.2}", pal.solid.hex(), pal.text.contrast(pal.solid)));
                }
                continue;
            }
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
