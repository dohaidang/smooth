//! Places: a landmark or two, a skyline, and what passes in front of them. Each of them is painted once; what moves,
//! the rain and the lights that blink are left to the stage. Sizes are in units of the interface, and the scene stands
//! `skin::SCENE` high with its foot on the bottom edge.
use crate::skin::SCENE;
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color};
use smooth_core::rect;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Hanoi,
    Saigon,
    HoiAn,
    HaLong,
    Paris,
    London,
    Tokyo,
    NewYork,
}

pub const ALL: [(&str, Place); 8] = [
    ("hanoi", Place::Hanoi),
    ("saigon", Place::Saigon),
    ("hoian", Place::HoiAn),
    ("halong", Place::HaLong),
    ("paris", Place::Paris),
    ("london", Place::London),
    ("tokyo", Place::Tokyo),
    ("newyork", Place::NewYork),
];

pub fn by_name(name: &str) -> Option<Place> {
    ALL.iter().find(|(n, _)| *n == name).map(|(_, p)| *p)
}

/// The same numbers for the same picture.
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

fn poly(p: &Painter, pts: &[(f32, f32)], col: Color) {
    p.contours(&[pts.to_vec()], rect(0.0, 0.0, 0.0, 0.0), col);
}

/// A tint over the desktop, clear at the top.
fn haze(p: &Painter, top: Color, low: Color) {
    p.fill_gradient(p.area(), 0.0, &[(0.0, top.alpha(0.0)), (1.0, low)], false);
}

/// Blocks of a skyline across `width`: where each stands, how wide and how high.
fn blocks(width: f32, seed: u32, lo: f32, hi: f32) -> Vec<(f32, f32, f32)> {
    let mut rng = Rng(seed);
    let (mut x, mut v) = (0.0, vec![]);
    while x < width {
        let (w, h) = (rng.between(6.0, 14.0), rng.between(lo, hi));
        v.push((x, w, h));
        x += w + rng.between(0.0, 2.0);
    }
    v
}

fn skyline(p: &Painter, seed: u32, lo: f32, hi: f32, col: Color) {
    let a = p.area();
    for (x, w, h) in blocks(a.w, seed, lo, hi) {
        p.fill(rect(x, a.h - h, w, h), 0.0, col);
    }
}

/// Spots in the walls of a skyline where a light may burn, and in what colour: a window or two on some of the blocks.
fn windows(width: f32, seed: u32, lo: f32, hi: f32, cols: &[u32]) -> Vec<(f32, f32, Color)> {
    let mut rng = Rng(seed ^ 0x5bd1_e995);
    let mut v = vec![];
    for (x, w, h) in blocks(width, seed, lo, hi) {
        if rng.next() < 0.45 {
            let c = cols[(rng.next() * cols.len() as f32) as usize % cols.len()];
            v.push((x + rng.between(1.5, (w - 1.5).max(2.0)), SCENE - rng.between(3.0, h.max(4.0) - 1.0), rgb(c)));
        }
    }
    v
}

/// A deck that arches from `x0` to `x1`, `rise` high in the middle and `th` thick.
fn arch(p: &Painter, x0: f32, x1: f32, base: f32, rise: f32, th: f32, col: Color) {
    let n = 14;
    let top: Vec<(f32, f32)> = (0..=n).map(|i| (x0 + (x1 - x0) * i as f32 / n as f32, base - rise * (std::f32::consts::PI * i as f32 / n as f32).sin())).collect();
    let mut pts = top.clone();
    pts.extend(top.iter().rev().map(|&(x, y)| (x, y + th)));
    poly(p, &pts, col);
}

/// A tree that sheds its branches in long lines: a willow.
fn willow(p: &Painter, x: f32, base: f32, k: f32, rng: &mut Rng) {
    p.fill(rect(x - k, base - 14.0 * k, 2.0 * k, 14.0 * k), 0.0, rgb(0x4a3a26));
    for i in 0..9 {
        let dx = (i as f32 - 4.0) * 2.2 * k;
        let len = rng.between(10.0, 17.0) * k;
        poly(p, &[(x + dx * 0.4, base - 15.0 * k), (x + dx * 0.4 + 0.9, base - 15.0 * k), (x + dx + 0.5, base - 15.0 * k + len), (x + dx - 0.4, base - 15.0 * k + len)], rgb(0x6fae5a));
    }
    p.circle(x, base - 17.0 * k, 5.0 * k, rgb(0x5f9e4c));
}

/// A tiered tower with a tiled roof on each tier.
fn tiers(p: &Painter, x: f32, base: f32, wall: Color, roof: Color) {
    for (i, w) in [11.0, 8.5, 6.0].into_iter().enumerate() {
        let y = base - 5.0 * (i as f32 + 1.0) - i as f32 * 1.4;
        p.fill(rect(x - w / 2.0 + 1.0, y, w - 2.0, 4.0), 0.0, wall);
        poly(p, &[(x - w / 2.0 - 1.4, y + 0.6), (x + w / 2.0 + 1.4, y + 0.6), (x + w / 2.0 - 1.0, y - 1.6), (x - w / 2.0 + 1.0, y - 1.6)], roof);
    }
    p.fill(rect(x - 0.4, base - 24.0, 0.8, 4.0), 0.0, roof);
}

/// A hull and sails: a junk with red battens, standing on the water at `base`.
fn sails(p: &Painter, x: f32, base: f32, k: f32, col: Color) {
    poly(p, &[(x - 11.0 * k, base - 4.0 * k), (x + 11.0 * k, base - 4.0 * k), (x + 8.0 * k, base), (x - 8.0 * k, base)], rgb(0x3b2a22));
    for (dx, h) in [(-5.0, 14.0), (2.0, 18.0)] {
        p.fill(rect(x + dx * k, base - (4.0 + h) * k, 0.8 * k, (h + 1.0) * k), 0.0, rgb(0x3b2a22));
        poly(p, &[(x + (dx + 0.8) * k, base - (4.0 + h) * k), (x + (dx + 8.0) * k, base - (2.0 + h * 0.55) * k), (x + (dx + 7.0) * k, base - 5.0 * k), (x + (dx + 0.8) * k, base - 5.0 * k)], col);
    }
}

/// The scene of a place over the whole width.
pub fn scene(p: &Painter, place: Place) {
    let a = p.area();
    let base = a.h;
    let mut rng = Rng(0x9ace_0001);
    match place {
        Place::Hanoi => {
            haze(p, rgb(0xb8c9c0), rgb(0xb8c9c0).alpha(0.3));
            skyline(p, 0x0a01, 6.0, 12.0, rgb(0x6a7f78).alpha(0.8));
            let mut x = 90.0;
            while x < a.w - 60.0 {
                willow(p, x, base, rng.between(0.9, 1.15), &mut rng);
                tiers(p, x + 60.0, base, rgb(0xe8d9a8), rgb(0x7a3b2a));
                arch(p, x + 100.0, x + 160.0, base - 3.0, 8.0, 1.6, rgb(0xc0392b));
                willow(p, x + 190.0, base, 0.9, &mut rng);
                x += 470.0;
            }
        }
        Place::Saigon => {
            haze(p, rgb(0x5a3a7a), rgb(0xf08a5a).alpha(0.3));
            skyline(p, 0x5a16, 8.0, 22.0, rgb(0x2a2f45));
            let mut x = 120.0;
            while x < a.w - 60.0 {
                // Landmark 81, tall and tapered, with a spire; a tower with a slanted top beside it.
                poly(p, &[(x - 5.0, base), (x + 5.0, base), (x + 3.2, base - 30.0), (x + 1.5, base - 34.0), (x - 1.5, base - 34.0), (x - 3.2, base - 30.0)], rgb(0x1d2236));
                p.fill(rect(x - 0.3, base - 40.0, 0.6, 6.0), 0.0, rgb(0x1d2236));
                for i in 0..6 {
                    p.fill(rect(x - 2.0, base - 6.0 - i as f32 * 4.5, 4.0, 1.0), 0.0, rgb(0xffd98a).alpha(0.55));
                }
                poly(p, &[(x + 12.0, base), (x + 20.0, base), (x + 20.0, base - 24.0), (x + 17.0, base - 28.0), (x + 12.0, base - 22.0)], rgb(0x232942));
                // A cable-stayed bridge: a pylon and a fan of cables down to the deck.
                let bx = x + 90.0;
                p.fill(rect(bx - 1.0, base - 26.0, 2.0, 26.0), 0.0, rgb(0x1d2236));
                for i in 1..=5 {
                    let d = i as f32 * 5.0;
                    poly(p, &[(bx, base - 25.0), (bx + 0.4, base - 25.0), (bx + d + 0.4, base - 2.0), (bx + d, base - 2.0)], rgb(0x1d2236).alpha(0.8));
                    poly(p, &[(bx, base - 25.0), (bx - 0.4, base - 25.0), (bx - d - 0.4, base - 2.0), (bx - d, base - 2.0)], rgb(0x1d2236).alpha(0.8));
                }
                p.fill(rect(bx - 30.0, base - 2.0, 60.0, 2.0), 0.0, rgb(0x1d2236));
                x += 420.0;
            }
        }
        Place::HoiAn => {
            haze(p, rgb(0xffd89a), rgb(0xffc07a).alpha(0.28));
            let mut x = 0.0;
            while x < a.w {
                // Low houses in yellow, with roofs of tile.
                let (w, h) = (rng.between(18.0, 26.0), rng.between(11.0, 16.0));
                p.fill(rect(x, base - h, w, h), 0.0, rgb(0xf2c94c));
                poly(p, &[(x - 1.5, base - h + 1.0), (x + w + 1.5, base - h + 1.0), (x + w - 2.0, base - h - 4.0), (x + 2.0, base - h - 4.0)], rgb(0xa5542f));
                p.fill(rect(x + w * 0.35, base - 7.0, w * 0.3, 7.0), 0.0, rgb(0x6b3b2a));
                x += w + rng.between(0.5, 3.0);
            }
            let mut x = 140.0;
            while x < a.w - 60.0 {
                // The Japanese covered bridge: a deck with a roof on it.
                arch(p, x, x + 44.0, base - 2.0, 6.0, 2.0, rgb(0x5a3a26));
                p.fill(rect(x + 8.0, base - 14.0, 28.0, 6.0), 0.0, rgb(0xb5442f));
                poly(p, &[(x + 5.0, base - 13.0), (x + 39.0, base - 13.0), (x + 33.0, base - 20.0), (x + 11.0, base - 20.0)], rgb(0x7a3b2a));
                x += 400.0;
            }
            for x in lanterns(a.w) {
                p.fill(rect(x - 0.3, 0.0, 0.6, lantern_drop(x)), 0.0, rgb(0x5a3a26));
            }
        }
        Place::HaLong => {
            haze(p, rgb(0xdff3f2), rgb(0xbfe3e8).alpha(0.4));
            for (seed, col, lo, hi) in [(0x1a10_u32, rgb(0x7fb2b6).alpha(0.7), 8.0, 20.0), (0x1b20, rgb(0x3f7f86), 6.0, 15.0)] {
                let mut rng = Rng(seed);
                let mut x = rng.between(0.0, 60.0);
                while x < a.w {
                    // A limestone island: a steep and rounded hump.
                    let (w, h) = (rng.between(30.0, 70.0), rng.between(lo, hi));
                    let mut pts: Vec<(f32, f32)> = (0..=12).map(|i| (x + w * i as f32 / 12.0, base - h * (std::f32::consts::PI * i as f32 / 12.0).sin().powf(0.7))).collect();
                    pts.push((x + w, base));
                    pts.push((x, base));
                    poly(p, &pts, col);
                    x += w * rng.between(0.5, 1.3);
                }
            }
            for i in 0..(a.w / 600.0) as usize + 1 {
                sails(p, 160.0 + i as f32 * 480.0, base - 1.0, 0.9, rgb(0xc0392b));
            }
        }
        Place::Paris => {
            haze(p, rgb(0xf3b6a8), rgb(0xf3b6a8).alpha(0.3));
            // Roofs of grey zinc along the whole way, each with a chimney.
            let mut x = 0.0;
            while x < a.w {
                let (w, h) = (rng.between(14.0, 24.0), rng.between(9.0, 14.0));
                p.fill(rect(x, base - h, w, h), 0.0, rgb(0xcfc7bb));
                poly(p, &[(x - 1.0, base - h), (x + w + 1.0, base - h), (x + w - 3.0, base - h - 5.0), (x + 3.0, base - h - 5.0)], rgb(0x5f6673));
                p.fill(rect(x + w * 0.7, base - h - 8.0, 1.6, 4.0), 0.0, rgb(0x4a4f5a));
                x += w;
            }
            let mut x = 150.0;
            while x < a.w - 60.0 {
                eiffel(p, x, base);
                x += 520.0;
            }
        }
        Place::London => {
            haze(p, rgb(0x9aa3ad), rgb(0xaab2bb).alpha(0.38));
            skyline(p, 0x10d0, 7.0, 15.0, rgb(0x59606b).alpha(0.9));
            let mut x = 110.0;
            while x < a.w - 60.0 {
                // Big Ben: a tall square tower with a clock and a spire; the long roof of the palace beside it.
                p.fill(rect(x - 4.0, base - 28.0, 8.0, 28.0), 0.0, rgb(0xb9a98a));
                p.fill(rect(x - 5.0, base - 32.0, 10.0, 5.0), 0.0, rgb(0xa89878));
                poly(p, &[(x - 5.0, base - 32.0), (x + 5.0, base - 32.0), (x, base - 40.0)], rgb(0x6a7a6a));
                p.circle(x, base - 22.0, 2.6, rgb(0xf4efe0));
                p.fill(rect(x - 0.3, base - 25.0, 0.6, 3.0), 0.0, rgb(0x2a2a2a));
                p.fill(rect(x - 36.0, base - 12.0, 32.0, 12.0), 0.0, rgb(0xa89878));
                for i in 0..6 {
                    p.fill(rect(x - 34.0 + i as f32 * 5.0, base - 15.0, 1.4, 3.0), 0.0, rgb(0x8a7a5a));
                }
                // Tower Bridge: two towers with pointed roofs, a high walk between them and the deck below.
                let bx = x + 150.0;
                for dx in [0.0, 44.0] {
                    p.fill(rect(bx + dx - 4.0, base - 24.0, 8.0, 24.0), 0.0, rgb(0x6f8aa8));
                    poly(p, &[(bx + dx - 5.0, base - 24.0), (bx + dx + 5.0, base - 24.0), (bx + dx, base - 33.0)], rgb(0x4a6a8a));
                }
                p.fill(rect(bx + 4.0, base - 24.0, 36.0, 2.0), 0.0, rgb(0x4a6a8a));
                p.fill(rect(bx - 30.0, base - 6.0, 104.0, 2.0), 0.0, rgb(0x4a6a8a));
                x += 480.0;
            }
        }
        Place::Tokyo => {
            haze(p, rgb(0x6a4a8a), rgb(0xe0708a).alpha(0.3));
            skyline(p, 0x70c1, 9.0, 24.0, rgb(0x1c2038));
            let mut x = 130.0;
            while x < a.w - 60.0 {
                // The tower in red and white, a lattice with a hole under each platform.
                poly(
                    p,
                    &[(x - 9.0, base), (x - 6.0, base), (x - 1.0, base - 22.0), (x - 0.5, base - 38.0), (x + 0.5, base - 38.0), (x + 1.0, base - 22.0), (x + 6.0, base), (x + 9.0, base)],
                    rgb(0xe8452f),
                );
                poly(p, &[(x - 3.0, base), (x + 3.0, base), (x + 1.6, base - 14.0), (x - 1.6, base - 14.0)], rgb(0x1c2038));
                p.fill(rect(x - 3.0, base - 22.0, 6.0, 2.0), 0.0, Color::WHITE.alpha(0.9));
                p.fill(rect(x - 1.6, base - 30.0, 3.2, 1.6), 0.0, Color::WHITE.alpha(0.9));
                x += 460.0;
            }
        }
        Place::NewYork => {
            haze(p, rgb(0x7a8cb0), rgb(0xf0a06a).alpha(0.3));
            skyline(p, 0x9e77, 8.0, 26.0, rgb(0x262a38));
            let mut x = 140.0;
            while x < a.w - 60.0 {
                // A stepped tower with a mast, and a bridge of stone towers hung with cables.
                for (w, y, h) in [(12.0, 0.0, 22.0), (9.0, 22.0, 6.0), (6.0, 28.0, 5.0), (3.0, 33.0, 3.0)] {
                    p.fill(rect(x - w / 2.0, base - y - h, w, h), 0.0, rgb(0x1c2030));
                }
                p.fill(rect(x - 0.3, base - 42.0, 0.6, 6.0), 0.0, rgb(0x1c2030));
                let bx = x + 120.0;
                for dx in [0.0, 70.0] {
                    p.fill(rect(bx + dx - 4.0, base - 26.0, 8.0, 26.0), 0.0, rgb(0x3a3f55));
                    for hole in [-2.2, 2.2] {
                        poly(
                            p,
                            &[
                                (bx + dx + hole - 1.0, base - 8.0),
                                (bx + dx + hole + 1.0, base - 8.0),
                                (bx + dx + hole + 1.0, base - 14.0),
                                (bx + dx + hole, base - 16.0),
                                (bx + dx + hole - 1.0, base - 14.0),
                            ],
                            rgb(0x1c2030),
                        );
                    }
                }
                // The cables hang between the two towers, lowest in the middle.
                for i in 0..=14 {
                    let t = i as f32 / 14.0;
                    let y = base - 24.0 + 14.0 * (2.0 * t - 1.0).powi(2);
                    p.fill(rect(bx + 70.0 * t - 0.2, y, 0.5, base - 3.0 - y), 0.0, rgb(0x3a3f55).alpha(0.8));
                }
                p.fill(rect(bx - 10.0, base - 3.0, 90.0, 2.0), 0.0, rgb(0x3a3f55));
                x += 560.0;
            }
        }
    }
}

/// Where the lanterns hang over a street of Hoi An, in units from the left.
pub fn lanterns(width: f32) -> Vec<f32> {
    (0..).map(|i| 30.0 + i as f32 * 52.0).take_while(|x| *x < width - 20.0).collect()
}

/// How far the string of the lantern at `x` reaches down, in units.
fn lantern_drop(x: f32) -> f32 {
    7.0 + (x * 0.37).sin().abs() * 5.0
}

fn eiffel(p: &Painter, x: f32, base: f32) {
    let col = rgb(0x4a3b34);
    // Legs and body in one, with an arch cut out under the first platform.
    let outer = vec![
        (x - 13.0, base),
        (x - 9.0, base),
        (x - 6.0, base - 12.0),
        (x - 3.0, base - 24.0),
        (x - 0.8, base - 38.0),
        (x + 0.8, base - 38.0),
        (x + 3.0, base - 24.0),
        (x + 6.0, base - 12.0),
        (x + 9.0, base),
        (x + 13.0, base),
    ];
    let hole: Vec<(f32, f32)> = (0..=8).map(|i| (x - 5.0 + 10.0 * i as f32 / 8.0, base - 9.0 * (std::f32::consts::PI * i as f32 / 8.0).sin())).collect();
    p.contours(&[outer, hole], rect(0.0, 0.0, 0.0, 0.0), col);
    p.fill(rect(x - 7.0, base - 13.5, 14.0, 1.4), 0.0, col);
    p.fill(rect(x - 3.6, base - 25.0, 7.2, 1.2), 0.0, col);
}

// ----- what passes ---------------------------------------------------------------------------------------------

pub fn rainy(place: Place) -> bool {
    matches!(place, Place::Hanoi | Place::London)
}

/// A streak of rain, 1×8, faint at the top and clear at the bottom.
pub fn rain(p: &Painter) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, Color::WHITE.alpha(0.0)), (1.0, Color::WHITE.alpha(0.55))], false);
}

/// What passes in front of the place: how big it is, how fast it goes, how many units of the dock one of them has, and how it is
/// drawn, looking right or left.
pub struct Vehicle {
    pub size: (f32, f32),
    pub speed: f32,
    pub spacing: f32,
    pub draw: fn(&Painter, bool),
}

pub fn vehicle(place: Place) -> Vehicle {
    match place {
        Place::Hanoi => Vehicle { size: (14.0, 11.0), speed: 22.0, spacing: 600.0, draw: moto },
        Place::Saigon => Vehicle { size: (14.0, 11.0), speed: 30.0, spacing: 360.0, draw: moto },
        Place::HoiAn => Vehicle { size: (22.0, 7.0), speed: 8.0, spacing: 600.0, draw: sampan },
        Place::HaLong => Vehicle { size: (24.0, 22.0), speed: 6.0, spacing: 1100.0, draw: junk },
        Place::Paris => Vehicle { size: (20.0, 8.0), speed: 24.0, spacing: 700.0, draw: |p, f| car(p, f, rgb(0xe8dcc0)) },
        Place::London => Vehicle { size: (30.0, 17.0), speed: 28.0, spacing: 900.0, draw: bus },
        Place::Tokyo => Vehicle { size: (110.0, 9.0), speed: 90.0, spacing: 1800.0, draw: bullet },
        Place::NewYork => Vehicle { size: (20.0, 8.0), speed: 32.0, spacing: 520.0, draw: |p, f| car(p, f, rgb(0xf2c230)) },
    }
}

/// Lights that blink in a place, as (units from the left, units from the top of the scene, colour).
pub fn lights(place: Place, width: f32) -> Vec<(f32, f32, Color)> {
    match place {
        Place::Saigon => windows(width, 0x5a16, 8.0, 22.0, &[0xffd98a, 0xffb347, 0xfff1c9]),
        Place::NewYork => windows(width, 0x9e77, 8.0, 26.0, &[0xffd98a, 0xfff1c9]),
        Place::Tokyo => windows(width, 0x70c1, 9.0, 24.0, &[0xff4fa0, 0x4fd6ff, 0xffe14f, 0xff7a4f]),
        Place::HoiAn => lanterns(width).into_iter().enumerate().map(|(i, x)| (x, lantern_drop(x) + 1.0, rgb([0xff5a4a, 0xffb347, 0xff7a9a][i % 3]))).collect(),
        Place::Paris => {
            let mut v = vec![];
            let mut x = 150.0;
            while x < width - 60.0 {
                for (dx, dy) in [(-1.0, 6.0), (1.0, 14.0), (-2.0, 22.0), (2.0, 28.0), (0.0, 34.0)] {
                    v.push((x + dx, SCENE - dy, rgb(0xffe9a8)));
                }
                x += 520.0;
            }
            v
        }
        _ => vec![],
    }
}

/// A motorbike with its rider, 14×11, in a conical hat.
pub fn moto(p: &Painter, flip: bool) {
    let a = p.area();
    let fx = |x: f32| if flip { a.w - x } else { x };
    let r = |x: f32, y: f32, w: f32, h: f32| rect(if flip { a.w - x - w } else { x }, y, w, h);
    poly(p, &[(fx(5.0), 1.8), (fx(8.0), 0.0), (fx(11.0), 1.8)], rgb(0xe9d8a6));
    p.circle(fx(8.0), 3.0, 1.6, rgb(0xf0c8a0));
    p.fill(r(6.2, 4.6, 3.6, 3.6), 0.8, rgb(0x2a6fb8));
    p.fill(r(2.0, 5.8, 10.0, 2.4), 1.0, rgb(0xc0392b));
    p.fill(r(10.0, 4.6, 1.2, 3.0), 0.0, rgb(0x2a2a2a));
    wheels(p, &[fx(4.1), fx(11.6)], 9.2, 1.9);
}

pub fn sampan(p: &Painter, flip: bool) {
    let a = p.area();
    let fx = |x: f32| if flip { a.w - x } else { x };
    poly(p, &[(fx(0.0), 3.0), (fx(22.0), 3.0), (fx(19.0), 7.0), (fx(3.0), 7.0)], rgb(0x6b3b2a));
    p.fill(rect(a.w * 0.35, 0.0, a.w * 0.3, 3.0), 1.2, rgb(0xe9d8a6));
    p.fill(rect(a.w * 0.35, 3.0, a.w * 0.3, 0.8), 0.0, rgb(0xb5442f));
}

pub fn junk(p: &Painter, flip: bool) {
    let a = p.area();
    let kx = a.w / 24.0;
    let fx = |x: f32| if flip { a.w - x * kx } else { x * kx };
    poly(p, &[(fx(1.0), 17.0), (fx(23.0), 17.0), (fx(20.0), 21.5), (fx(4.0), 21.5)], rgb(0x3b2a22));
    for (dx, top) in [(7.0, 2.0), (14.0, 5.0)] {
        p.fill(rect(fx(dx).min(fx(dx + 0.6)), top, 0.6 * kx, 16.0 - top), 0.0, rgb(0x3b2a22));
        poly(p, &[(fx(dx + 0.6), top), (fx(dx + 6.5), top + 5.0), (fx(dx + 6.0), 16.0), (fx(dx + 0.6), 16.0)], rgb(0xc0392b));
        for k in 1..4 {
            p.fill(rect(fx(dx + 0.6).min(fx(dx + 6.0)), top + k as f32 * 3.0, 5.0 * kx, 0.35), 0.0, rgb(0x7a1a14).alpha(0.7));
        }
    }
}

fn wheels(p: &Painter, xs: &[f32], y: f32, r: f32) {
    for &x in xs {
        p.circle(x, y, r, rgb(0x1c1c1c));
        p.circle(x, y, r * 0.4, rgb(0x9a9a9a));
    }
}

pub fn car(p: &Painter, flip: bool, col: Color) {
    let a = p.area();
    let fx = |x: f32| if flip { a.w - x } else { x };
    poly(p, &[(fx(1.0), 5.0), (fx(19.0), 5.0), (fx(19.0), 3.0), (fx(15.0), 2.4), (fx(12.0), 0.0), (fx(6.0), 0.0), (fx(3.5), 2.4), (fx(1.0), 3.0)], col);
    poly(p, &[(fx(6.6), 0.9), (fx(11.4), 0.9), (fx(13.5), 2.6), (fx(5.0), 2.6)], rgb(0xcfe8ff));
    p.fill(rect(0.0, 5.0, a.w, 1.0), 0.0, col.mix(Color::BLACK, 0.25));
    wheels(p, &[fx(5.0), fx(15.0)], 6.2, 1.8);
}

pub fn bus(p: &Painter, flip: bool) {
    let a = p.area();
    let fx = |x: f32| if flip { a.w - x } else { x };
    let r = |x: f32, y: f32, w: f32, h: f32| rect(if flip { a.w - x - w } else { x }, y, w, h);
    p.fill(r(0.0, 1.0, 30.0, 13.0), 1.5, rgb(0xd9232d));
    p.fill(r(0.0, 8.0, 30.0, 0.8), 0.0, rgb(0xf4efe0));
    for i in 0..5 {
        p.fill(r(2.0 + i as f32 * 5.4, 2.6, 3.6, 3.4), 0.5, rgb(0xcfe8ff));
        p.fill(r(2.0 + i as f32 * 5.4, 9.6, 3.6, 3.0), 0.5, rgb(0xcfe8ff));
    }
    p.fill(r(0.0, 14.0, 30.0, 0.8), 0.0, rgb(0x1c1c1c));
    wheels(p, &[fx(6.0), fx(24.0)], 15.0, 2.0);
}

/// A bullet train, long and low, white with a blue stripe and a pointed nose.
pub fn bullet(p: &Painter, flip: bool) {
    let a = p.area();
    let r = |x: f32, w: f32, y: f32, h: f32| rect(if flip { a.w - x - w } else { x }, y, w, h);
    p.fill(r(0.0, a.w - 12.0, 1.0, 6.0), 1.5, rgb(0xf4f6fa));
    let nose = [(a.w - 12.0, 1.0), (a.w - 3.0, 3.5), (a.w, 6.0), (a.w - 12.0, 7.0)];
    poly(p, &nose.map(|(x, y)| (if flip { a.w - x } else { x }, y)), rgb(0xf4f6fa));
    p.fill(r(0.0, a.w - 3.0, 4.0, 1.3), 0.0, rgb(0x2a6fb8));
    for i in 0..((a.w - 20.0) / 7.0) as usize {
        p.fill(r(4.0 + i as f32 * 7.0, 3.0, 4.0, 1.3), 0.4, rgb(0x2a3550));
    }
    p.fill(r(0.0, a.w - 2.0, 7.0, 1.2), 0.0, rgb(0x1c1c1c));
}
