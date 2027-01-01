//! Hanoi, drawn for Smooth: one low frieze of small things along the whole width of the dock, the way an illustrated map has them. The
//! landmarks stand once each, in a fixed order, with room to breathe between them; trees, houses and people fill what is left, and a golden
//! dragon crosses above the middle. Everything is flat colour, drawn in code, at one modest scale.
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color};
use smooth_core::{rect, Rect};
use std::f32::consts::{PI, TAU};

/// How high the frieze stands above the dock, in units.
pub const HEIGHT: f32 = 64.0;
/// The line the things stand on.
const GROUND: f32 = 58.0;

/// What everything is drawn with: a painter, the size of a unit, and a magnification about a point, so that a landmark can be drawn
/// larger than the people and the trees beside it without every number in it being changed.
#[derive(Clone, Copy)]
struct Ink<'a, 'b> {
    p: &'a Painter<'b>,
    k: f32,
    origin: (f32, f32),
    m: f32,
}

impl<'a, 'b> Ink<'a, 'b> {
    fn new(p: &'a Painter<'b>, k: f32) -> Self {
        Ink { p, k, origin: (0.0, 0.0), m: 1.0 }
    }
    /// The same, with everything `m` times as large about the foot of `x`.
    fn zoomed(&self, x: f32, m: f32) -> Self {
        Ink { origin: (x, GROUND), m, ..*self }
    }
    fn at(&self, x: f32, y: f32) -> (f32, f32) {
        ((self.origin.0 + (x - self.origin.0) * self.m) * self.k, (self.origin.1 + (y - self.origin.1) * self.m) * self.k)
    }
    fn shape(&self, points: &[(f32, f32)], c: Color) {
        self.p.contours(&[points.iter().map(|&(x, y)| self.at(x, y)).collect()], rect(0.0, 0.0, 0.0, 0.0), c);
    }
    fn fill(&self, r: Rect, c: Color) {
        let (x, y) = self.at(r.x, r.y);
        self.p.fill(rect(x, y, r.w * self.m * self.k, r.h * self.m * self.k), 0.0, c);
    }
    fn oval(&self, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
        let pts: Vec<_> = (0..24)
            .map(|i| {
                let a = i as f32 * TAU / 24.0;
                (x + rx * a.cos(), y + ry * a.sin())
            })
            .collect();
        self.shape(&pts, c);
    }
    fn line(&self, a: (f32, f32), b: (f32, f32), width: f32, c: Color) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let s = width * 0.5 / dx.hypot(dy).max(0.001);
        let (nx, ny) = (-dy * s, dx * s);
        self.shape(&[(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)], c);
    }
    /// A rectangle shaded from a top colour to a bottom one, for the flat faces of a wall.
    fn grad(&self, r: Rect, top: Color, bottom: Color) {
        let (x, y) = self.at(r.x, r.y);
        self.p.fill_gradient(rect(x, y, r.w * self.m * self.k, r.h * self.m * self.k), 0.0, &[(0.0, top), (1.0, bottom)], false);
    }
    /// A soft shadow lying on the ground under a thing that stands on it.
    fn shadow(&self, cx: f32, half: f32) {
        self.oval(cx + 1.2, GROUND + 0.6, half, 1.5, rgb(0x2a4a36).alpha(0.22));
        self.oval(cx + 0.6, GROUND + 0.4, half * 0.7, 1.1, rgb(0x2a4a36).alpha(0.18));
    }
}

fn hash(n: usize, seed: f32) -> f32 {
    ((n as f32 * 17.17 + seed).sin() * 4375.13).fract().abs()
}

// ----- the parts ---------------------------------------------------------------------------------------------------

/// A tiled roof with upturned eaves: `y` is where it meets the wall, `h` how high it rises. Shaded from a bright ridge to a dark eave,
/// with rounded pantiles running down it, a ridge beam, upturned tails at the ends, and a row of rafter ends beneath.
fn roof(i: &Ink, cx: f32, y: f32, w: f32, h: f32, col: Color) {
    let (l, r) = (cx - w / 2.0, cx + w / 2.0);
    let (light, dark) = (col.mix(Color::WHITE, 0.26), col.mix(Color::BLACK, 0.34));
    let slab = [(l - 3.0, y - 2.6), (l + 1.0, y), (r - 1.0, y), (r + 3.0, y - 2.6), (r - w * 0.07, y - h * 0.55), (cx + w * 0.2, y - h), (cx - w * 0.2, y - h), (l + w * 0.07, y - h * 0.55)];
    i.shape(&slab, col);
    // A band of shade along the eave and a lighter one along the ridge, so the slab is not one flat colour.
    i.shape(&[(l - 3.0, y - 2.6), (l + 1.0, y), (r - 1.0, y), (r + 3.0, y - 2.6), (r + 1.0, y - 2.6 - h * 0.26), (l - 1.0, y - 2.6 - h * 0.26)], dark.alpha(0.5));
    i.shape(&[(cx - w * 0.22, y - h + 0.4), (cx + w * 0.22, y - h + 0.4), (cx + w * 0.3, y - h * 0.74), (cx - w * 0.3, y - h * 0.74)], light.alpha(0.6));
    // Pantiles: rounded ridges running from the ridge down to the eave, a light and a dark edge each.
    let cols = (w / 2.4).max(3.0) as usize;
    for c in 0..=cols {
        let f = c as f32 / cols as f32;
        let tx = cx - w * 0.2 + w * 0.4 * f;
        let bx = l + 1.0 + (w - 2.0) * f;
        i.line((tx, y - h + 0.6), (bx, y - 0.2), 0.55, dark.alpha(0.55));
        i.line((tx - 0.5, y - h + 0.6), (bx - 0.7, y - 0.2), 0.3, light.alpha(0.5));
    }
    // A couple of courses across, the ridge beam, and the two upturned tails.
    for n in 1..3 {
        let f = n as f32 / 3.0;
        let half = w * (0.5 - 0.28 * f);
        i.line((cx - half, y - h * f - 0.6), (cx + half, y - h * f - 0.6), 0.3, dark.alpha(0.4));
    }
    i.fill(rect(cx - w * 0.23, y - h - 0.4, w * 0.46, 1.4), col.mix(Color::WHITE, 0.4));
    i.fill(rect(cx - w * 0.23, y - h - 1.4, w * 0.04, 1.4), rgb(0xd8b04a));
    i.fill(rect(cx + w * 0.19, y - h - 1.4, w * 0.04, 1.4), rgb(0xd8b04a));
    i.shape(&[(l - 3.0, y - 2.6), (l - 5.2, y - 4.8), (l - 3.4, y - 5.2), (l - 1.6, y - 3.4)], light);
    i.shape(&[(r + 3.0, y - 2.6), (r + 5.2, y - 4.8), (r + 3.4, y - 5.2), (r + 1.6, y - 3.4)], light);
    i.fill(rect(l + 1.0, y, w - 2.0, 1.1), dark);
    let mut x = l + 1.6;
    while x < r - 1.6 {
        i.fill(rect(x, y + 1.1, 0.7, 1.3), rgb(0x5a2a1e));
        x += 1.7;
    }
}

/// A hall: a low stone platform, a cream wall between red posts, a dark door, and one or two roofs.
fn hall(i: &Ink, cx: f32, w: f32, h: f32, tiers: usize) {
    let (wall, red) = (rgb(0xf0dcae), rgb(0xb8392b));
    let body = h * 0.4;
    // Two stone steps up to the platform, each with a lit top and a shaded face.
    for (s, dy) in [(3.0, 0.0), (1.4, 1.2)] {
        i.fill(rect(cx - w / 2.0 - s, GROUND - 2.0 + dy, w + s * 2.0, 2.0 - dy), rgb(0xc8bc9a).mix(rgb(0x9c9072), dy * 0.4));
        i.fill(rect(cx - w / 2.0 - s, GROUND - 2.0 + dy, w + s * 2.0, 0.5), rgb(0xe8dfc2));
    }
    // The wall, shaded from a warm top to a cooler foot, with a band of shadow under the eave.
    i.grad(rect(cx - w / 2.0, GROUND - 2.0 - body, w, body), wall.mix(Color::WHITE, 0.12), wall.mix(rgb(0x8a7a58), 0.4));
    i.fill(rect(cx - w / 2.0, GROUND - 2.0 - body, w, 1.2), wall.mix(Color::BLACK, 0.16));
    let posts = (w / 7.0) as usize + 2;
    for k in 0..=posts {
        let x = cx - w / 2.0 + w * k as f32 / posts as f32;
        i.fill(rect(x - 0.6, GROUND - 2.0 - body, 1.2, body), red);
        i.fill(rect(x + 0.2, GROUND - 2.0 - body, 0.4, body), red.mix(Color::BLACK, 0.3));
        i.fill(rect(x - 0.6, GROUND - 2.0 - body, 0.4, body), red.mix(Color::WHITE, 0.25));
    }
    // A door, dark with a bright frame, and a latticed window on each side of it.
    i.fill(rect(cx - w * 0.11, GROUND - 2.0 - body * 0.86, w * 0.22, body * 0.86), rgb(0x7a4a34));
    i.fill(rect(cx - w * 0.09, GROUND - 2.0 - body * 0.8, w * 0.18, body * 0.8), rgb(0x4a2418));
    i.fill(rect(cx - 0.3, GROUND - 2.0 - body * 0.8, 0.6, body * 0.8), rgb(0x2a140c));
    for side in [-1.0f32, 1.0] {
        let wx = cx + side * w * 0.3;
        let (ww, wh) = (w * 0.14, body * 0.5);
        i.fill(rect(wx - ww / 2.0, GROUND - 2.0 - body * 0.74, ww, wh), rgb(0x6a4a2e));
        i.fill(rect(wx - ww / 2.0 + 0.4, GROUND - 2.0 - body * 0.74 + 0.4, ww - 0.8, wh - 0.8), rgb(0x9a6a3a));
        let mut gx = wx - ww / 2.0 + 0.8;
        while gx < wx + ww / 2.0 - 0.6 {
            i.fill(rect(gx, GROUND - 2.0 - body * 0.74 + 0.4, 0.3, wh - 0.8), rgb(0x4a2e18));
            gx += 1.3;
        }
    }
    let mut y = GROUND - 2.0 - body;
    for t in 0..tiers {
        let (tw, th) = (w * (1.08 - 0.24 * t as f32), h * (0.55 / tiers as f32) + 2.0);
        roof(i, cx, y, tw, th, rgb(0xb4533a).mix(rgb(0x8a3a2a), t as f32 * 0.3));
        y -= th * 0.78;
        if t + 1 < tiers {
            i.fill(rect(cx - tw * 0.26, y - h * 0.08, tw * 0.52, h * 0.08), wall);
            y -= h * 0.08;
        }
    }
    i.oval(cx, y - 0.4, 1.3, 0.9, rgb(0xe8c15a));
}

/// A tower of seven roofs, each a little smaller, each with its band of wall, ending in a spire.
fn pagoda(i: &Ink, cx: f32, h: f32) {
    let th = h / 8.0;
    i.fill(rect(cx - 6.5, GROUND - 1.6, 13.0, 1.6), rgb(0xb8ac8c));
    for t in 0..7 {
        let f = t as f32 / 7.0;
        let (w, y) = (10.0 - 5.4 * f, GROUND - 1.6 - t as f32 * th);
        i.fill(rect(cx - w / 2.0 + 0.8, y - th * 0.62, w - 1.6, th * 0.62), rgb(0xe2cf9c).mix(rgb(0xc4b384), f));
        i.fill(rect(cx + w * 0.12, y - th * 0.62, w * 0.2, th * 0.62), rgb(0xa8986a).alpha(0.5));
        roof(i, cx, y - th * 0.5, w + 2.8, th * 0.8, rgb(0xa8503a).mix(rgb(0x7a4034), f * 0.6));
    }
    let top = GROUND - 1.6 - 7.0 * th - th * 0.2;
    i.line((cx, top), (cx, top - 5.0), 0.7, rgb(0xd8b04a));
    i.oval(cx, top - 5.4, 1.0, 1.2, rgb(0xd8b04a));
}

fn lotus(i: &Ink, x: f32, y: f32, r: f32, flower: bool) {
    i.oval(x, y, r, r * 0.34, rgb(0x2f6b43));
    i.oval(x - r * 0.15, y - r * 0.08, r * 0.75, r * 0.24, rgb(0x4f8f58));
    if flower {
        for dx in [-1.3, 0.0, 1.3] {
            i.oval(x + dx, y - 1.5, 0.9, 1.7, rgb(0xf4a8c0));
        }
        i.oval(x, y - 0.9, 0.7, 0.6, rgb(0xffe08a));
    }
}

/// The One Pillar Pagoda: a small shrine on a single stone pillar standing in a pond of lotus.
fn one_pillar(i: &Ink, cx: f32) {
    i.oval(cx, GROUND - 0.5, 30.0, 4.6, rgb(0xd9a8b4));
    i.oval(cx - 2.0, GROUND - 1.2, 24.0, 2.6, rgb(0xf1cdd0).alpha(0.8));
    i.oval(cx + 3.0, GROUND - 0.2, 16.0, 1.6, rgb(0x9fd0c4).alpha(0.7));
    i.shape(&[(cx - 1.9, GROUND - 0.6), (cx + 1.9, GROUND - 0.6), (cx + 1.4, GROUND - 12.0), (cx - 1.4, GROUND - 12.0)], rgb(0xbfb08e));
    i.fill(rect(cx + 0.4, GROUND - 12.0, 1.0, 11.0), rgb(0x9a8d70));
    i.fill(rect(cx - 5.0, GROUND - 18.0, 10.0, 6.0), rgb(0xf0dcae));
    for dx in [-4.6, -1.6, 1.6, 4.6] {
        i.fill(rect(cx + dx - 0.4, GROUND - 18.0, 0.8, 6.0), rgb(0xb8392b));
    }
    i.fill(rect(cx - 1.4, GROUND - 16.4, 2.8, 4.4), rgb(0x5a2a1e));
    roof(i, cx, GROUND - 18.0, 15.0, 7.5, rgb(0xb4533a));
    for (dx, dy, r, f) in [
        (-24.0, 0.6, 3.2, true),
        (-18.0, 1.7, 3.4, true),
        (-11.0, 0.4, 2.6, true),
        (-5.0, 1.8, 2.2, false),
        (9.0, 1.6, 2.6, true),
        (15.0, 0.4, 3.2, true),
        (21.0, 1.6, 3.0, true),
        (26.0, 0.5, 2.4, false),
    ] {
        lotus(i, cx + dx, GROUND + dy, r, f);
    }
}

/// The Turtle Tower on its island: three small storeys with arched windows and a roof.
fn turtle_tower(i: &Ink, cx: f32) {
    i.oval(cx, GROUND, 16.0, 2.6, rgb(0x7ab46a));
    i.oval(cx - 1.0, GROUND - 0.6, 13.0, 1.6, rgb(0xa9d088));
    let mut y = GROUND - 1.2;
    for (w, h) in [(16.0, 6.5), (12.0, 5.2), (8.0, 4.4)] {
        i.fill(rect(cx - w / 2.0, y - h, w, h), rgb(0xd9d0ac));
        i.fill(rect(cx + w * 0.22, y - h, w * 0.28, h), rgb(0xb0a883));
        i.fill(rect(cx - w / 2.0 - 0.8, y - h - 0.7, w + 1.6, 0.9), rgb(0xeee6c6));
        let n = if w > 10.0 { 3 } else { 2 };
        for k in 0..n {
            let ax = cx - w / 2.0 + 1.6 + k as f32 * (w - 3.2) / n as f32;
            i.fill(rect(ax, y - h + 1.6, 1.5, h - 2.4), rgb(0x35483e));
            i.oval(ax + 0.75, y - h + 1.6, 0.75, 0.8, rgb(0x35483e));
        }
        y -= h + 0.7;
    }
    roof(i, cx, y, 10.0, 3.6, rgb(0x5f7a5a));
    i.line((cx, y - 3.6), (cx, y - 6.4), 0.6, rgb(0xd8b04a));
}

/// The Huc bridge, red and arched, and the gate of the temple behind it with the stone pen beside.
fn bridge_and_gate(i: &Ink, cx: f32) {
    let (x0, x1) = (cx - 30.0, cx - 2.0);
    let deck = |t: f32| GROUND - 1.0 - (PI * t).sin() * 9.0;
    i.oval((x0 + x1) / 2.0, GROUND + 0.8, 17.0, 2.0, rgb(0x6fb8a8).alpha(0.8));
    for n in 0..=16 {
        let t = n as f32 / 16.0;
        let px = x0 + (x1 - x0) * t;
        i.line((px, deck(t)), (px, GROUND + 1.0), 0.8, rgb(0x6e3c31));
    }
    for n in 0..28 {
        let (t, u) = (n as f32 / 28.0, (n + 1) as f32 / 28.0);
        i.line((x0 + (x1 - x0) * t, deck(t)), (x0 + (x1 - x0) * u, deck(u)), 1.7, rgb(0xb8392b));
        i.line((x0 + (x1 - x0) * t, deck(t) - 4.2), (x0 + (x1 - x0) * u, deck(u) - 4.2), 0.9, rgb(0xd45337));
    }
    for n in 0..=10 {
        let t = n as f32 / 10.0;
        i.line((x0 + (x1 - x0) * t, deck(t) - 0.6), (x0 + (x1 - x0) * t, deck(t) - 4.6), 0.7, rgb(0xc74c32));
    }
    // The gate: stone piers with a lit lintel, a dark doorway, a roof over all.
    i.fill(rect(cx + 2.0, GROUND - 13.0, 17.0, 13.0), rgb(0xd7c9a2));
    i.fill(rect(cx + 14.0, GROUND - 13.0, 5.0, 13.0), rgb(0xb2a47e));
    i.fill(rect(cx + 7.0, GROUND - 9.0, 6.0, 9.0), rgb(0x5a2a1e));
    i.oval(cx + 10.0, GROUND - 9.0, 3.0, 2.2, rgb(0x5a2a1e));
    for dx in [3.0, 17.2] {
        i.fill(rect(cx + dx - 0.7, GROUND - 16.0, 1.4, 16.0), rgb(0xe7cf9c));
        i.oval(cx + dx, GROUND - 16.4, 1.3, 1.0, rgb(0x71523a));
    }
    roof(i, cx + 10.5, GROUND - 13.0, 22.0, 6.0, rgb(0x9a4a36));
    // The pen tower: a slim shaft, a dark panel of characters, a brush for a tip.
    let px = cx + 28.0;
    i.shape(&[(px - 2.4, GROUND), (px + 2.4, GROUND), (px + 1.5, GROUND - 22.0), (px - 1.5, GROUND - 22.0)], rgb(0xcfc6a2));
    i.fill(rect(px - 0.6, GROUND - 17.0, 1.2, 9.0), rgb(0x3a463d));
    i.shape(&[(px - 1.7, GROUND - 22.0), (px + 1.7, GROUND - 22.0), (px, GROUND - 27.0)], rgb(0x2f4a43));
}

/// The Temple of Literature's Khue Van Cac: four stone legs, a square pavilion with a round window, two roofs.
fn khue_van_cac(i: &Ink, cx: f32) {
    i.fill(rect(cx - 7.0, GROUND - 1.5, 14.0, 1.5), rgb(0xc8bc9a));
    for dx in [-5.0, -1.6, 1.6, 5.0] {
        i.fill(rect(cx + dx - 0.6, GROUND - 6.0, 1.2, 4.5), rgb(0xd7c9a2));
    }
    i.fill(rect(cx - 7.0, GROUND - 7.2, 14.0, 1.4), rgb(0xa88a5a));
    i.fill(rect(cx - 5.0, GROUND - 14.0, 10.0, 6.8), rgb(0xb8392b));
    i.oval(cx, GROUND - 10.6, 2.2, 2.2, rgb(0xf0dcae));
    i.oval(cx, GROUND - 10.6, 1.3, 1.3, rgb(0xb8392b));
    roof(i, cx, GROUND - 14.0, 12.0, 4.4, rgb(0xb4533a));
    roof(i, cx, GROUND - 17.4, 8.0, 3.8, rgb(0xa8503a));
    i.oval(cx, GROUND - 21.6, 1.0, 0.8, rgb(0xe8c15a));
}

fn tree(i: &Ink, x: f32, h: f32, n: usize) {
    i.oval(x + h * 0.12, GROUND + 0.5, h * 0.3, 1.2, rgb(0x2a4a36).alpha(0.2));
    i.line((x, GROUND), (x + 0.3, GROUND - h * 0.55), 1.6, rgb(0x6a4a2e));
    i.line((x - 0.5, GROUND), (x + 0.1, GROUND - h * 0.5), 0.5, rgb(0x8a6a44));
    let blossom = hash(n, 3.0) > 0.85;
    let dark = rgb(if blossom { 0x5f9050 } else { 0x2f6b3c });
    let light = rgb(if blossom { 0xa8cf7c } else { 0x7bc262 });
    for (dx, dy, r) in [(-h * 0.22, 0.6, h * 0.26), (h * 0.22, 0.64, h * 0.24), (h * 0.05, 0.84, h * 0.3), (-h * 0.05, 0.72, h * 0.28)] {
        i.oval(x + dx + r * 0.2, GROUND - h * dy + r * 0.2, r, r * 0.92, dark);
        i.oval(x + dx, GROUND - h * dy, r * 0.92, r * 0.85, dark.mix(light, 0.5 + hash(n, dx + 7.0) * 0.4));
        i.oval(x + dx - r * 0.34, GROUND - h * dy - r * 0.38, r * 0.5, r * 0.34, light.mix(Color::WHITE, 0.2).alpha(0.7));
    }
    if blossom {
        for k in 0..12 {
            i.oval(x + (hash(n + k, 5.0) - 0.5) * h * 0.72, GROUND - h * (0.52 + hash(n + k, 6.0) * 0.42), 0.8, 0.8, rgb(0xf4a8c0));
        }
    }
}

/// A house of the old quarter: two storeys, a narrow front, a tiled roof, green shutters.
fn house(i: &Ink, x: f32, n: usize) {
    let walls = [0xf3dfa8, 0xf2c6a0, 0xe9e0c8, 0xf0d29a];
    let wall = rgb(walls[n % walls.len()]);
    let w = 7.0 + hash(n, 11.0) * 3.0;
    i.fill(rect(x - w / 2.0, GROUND - 11.0, w, 11.0), wall);
    i.fill(rect(x + w * 0.3, GROUND - 11.0, w * 0.2, 11.0), wall.mix(Color::BLACK, 0.12));
    i.fill(rect(x - w * 0.3, GROUND - 9.0, w * 0.22, 3.0), rgb(0x4f8a58));
    i.fill(rect(x + w * 0.02, GROUND - 9.0, w * 0.22, 3.0), rgb(0x4f8a58));
    i.fill(rect(x - w * 0.2, GROUND - 4.5, w * 0.4, 4.5), rgb(0x6a3a2a));
    roof(i, x, GROUND - 11.0, w + 2.0, 4.0, rgb(0xb4533a));
}

/// A walker seen from the side, nine units tall: an ao dai and a conical hat, or a man in a shirt.
fn walker(i: &Ink, x: f32, face: f32, kind: usize) {
    let px = |dx: f32| x + dx * face;
    let (b, s) = (GROUND, 0.75);
    let coat = [rgb(0xf3eedd), rgb(0xe9a1b3), rgb(0x4a6a8a), rgb(0xc0392b)][kind % 4];
    i.oval(x, b + 0.3, 2.4, 0.5, rgb(0x2a4a36).alpha(0.3));
    if kind % 4 < 2 {
        i.shape(&[(px(-1.4 * s), b - 6.8 * s), (px(1.4 * s), b - 6.8 * s), (px(1.9 * s), b), (px(-1.9 * s), b)], rgb(0xf2ece0));
        i.shape(&[(px(-1.7 * s), b - 9.4 * s), (px(1.7 * s), b - 9.4 * s), (px(2.2 * s), b - 4.2 * s), (px(-2.4 * s), b - 3.0 * s)], coat);
        i.shape(&[(px(-2.0 * s), b - 4.0 * s), (px(-3.5 * s), b - 0.6 * s), (px(-0.6 * s), b - 1.0 * s)], coat.mix(Color::WHITE, 0.3));
    } else {
        i.line((px(-0.6 * s), b - 6.4 * s), (px(-1.5 * s), b), 0.9, rgb(0x2e2a36));
        i.line((px(0.6 * s), b - 6.4 * s), (px(1.5 * s), b), 0.9, rgb(0x2e2a36));
        i.shape(&[(px(-1.9 * s), b - 9.6 * s), (px(1.9 * s), b - 9.6 * s), (px(2.0 * s), b - 5.8 * s), (px(-2.0 * s), b - 5.8 * s)], coat);
    }
    i.oval(px(0.2), b - 10.6 * s, 1.2, 1.3, rgb(0xd9a574));
    i.shape(&[(px(-3.4 * s), b - 10.4 * s), (px(0.2), b - 13.8 * s), (px(3.4 * s), b - 10.4 * s)], rgb(0xe3cf93));
}

/// A golden dragon in the air: a body that rolls like a wave, scales on its back, a lion's mane and whiskers, clouds under it.
fn dragon(i: &Ink, x0: f32, x1: f32, y0: f32) {
    let path = |t: f32| (x0 + (x1 - x0) * t, y0 + 5.4 * (t * TAU * 1.7).sin() - 3.0 * t);
    for (cx, cy, r) in [(0.28, 6.0, 7.0), (0.52, 8.0, 9.0), (0.76, 5.0, 6.0), (0.9, 7.0, 7.5)] {
        let (x, y) = path(cx);
        i.oval(x, y + cy, r, r * 0.34, Color::WHITE.alpha(0.55));
        i.oval(x - r * 0.4, y + cy - 1.0, r * 0.6, r * 0.28, rgb(0xfde6e0).alpha(0.7));
    }
    let n = 70;
    for s in 0..n {
        let t = s as f32 / n as f32;
        let (x, y) = path(t);
        let th = 1.2 + 4.0 * (0.3 + 0.7 * t);
        let col = rgb(0xe07a2a).mix(rgb(0xf6c03c), (t * 1.4).min(1.0));
        i.oval(x, y, th * 1.15, th, col);
        i.oval(x, y + th * 0.4, th * 0.9, th * 0.42, rgb(0xf8e0a0));
        if s % 4 == 0 {
            i.shape(&[(x - 1.0, y - th * 0.9), (x + 1.0, y - th * 0.9), (x, y - th - 1.9)], rgb(0xd8452a));
        }
    }
    for t in [0.36, 0.7] {
        let (x, y) = path(t);
        i.line((x, y + 2.0), (x + 1.2, y + 5.0), 0.8, rgb(0xd8452a));
        for dx in [-0.9, 0.0, 0.9] {
            i.line((x + 1.2, y + 5.0), (x + 1.2 + dx * 1.3, y + 6.4), 0.4, rgb(0xd8452a));
        }
    }
    let (tx, ty) = path(0.0);
    i.shape(&[(tx, ty), (tx - 5.0, ty - 2.2), (tx - 3.0, ty + 0.4), (tx - 5.6, ty + 2.4)], rgb(0xd8452a));
    // The head: a long jaw, an eye, horns, a mane that streams back, whiskers that trail.
    let (hx, hy) = path(1.0);
    let g = 1.45;
    for k in 0..8 {
        let a = -0.7 + k as f32 * 0.2;
        i.line((hx - 2.0 * g, hy - 1.0 * g), (hx - 2.0 * g - 7.0 * g * a.cos(), hy - g - 5.0 * g * a.sin() - g), 1.5, rgb(0xd8452a).mix(rgb(0xf6c03c), k as f32 / 8.0));
    }
    i.oval(hx + g, hy, 4.6 * g, 3.0 * g, rgb(0xf6c03c));
    i.shape(&[(hx + 3.0 * g, hy - g), (hx + 8.0 * g, hy - 0.2 * g), (hx + 7.2 * g, hy + 1.6 * g), (hx + 3.0 * g, hy + 2.0 * g)], rgb(0xf0a830));
    i.oval(hx + 2.6 * g, hy - g, 0.9 * g, 0.9 * g, rgb(0x2a1a10));
    i.line((hx, hy - 2.4 * g), (hx - 2.4 * g, hy - 6.0 * g), 1.2, rgb(0xd8452a));
    i.line((hx + 1.6 * g, hy - 2.6 * g), (hx + 0.4 * g, hy - 6.2 * g), 1.2, rgb(0xd8452a));
    i.line((hx + 7.0 * g, hy + 0.8 * g), (hx + 10.0 * g, hy + 3.6 * g), 0.5, rgb(0xfff0c0));
    i.line((hx + 7.0 * g, hy + g), (hx + 9.0 * g, hy + 5.0 * g), 0.5, rgb(0xfff0c0));
    i.oval(hx + 7.6 * g, hy - 0.4 * g, 0.7 * g, 0.5 * g, rgb(0x2a1a10));
}

// ----- the layout --------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    Bridge,
    Tower,
    Hall,
    Pillar,
    Khue,
    Pagoda,
    Temples,
    SideHall,
}

/// Where the landmarks go, as (what, centre, half its width), for a frieze `width` units wide. They are claimed in order of importance, and
/// one that would touch another is left out, so that a narrow frieze shows fewer things and never crowds them.
fn layout(width: f32) -> Vec<(Mark, f32, f32)> {
    let wanted = [
        (Mark::Bridge, 0.885, 68.0),
        (Mark::Hall, 0.29, 50.0),
        (Mark::Pillar, 0.48, 36.0),
        (Mark::Pagoda, 0.155, 14.0),
        (Mark::Tower, 0.68, 22.0),
        (Mark::Khue, 0.775, 17.0),
        (Mark::SideHall, 0.585, 27.0),
        (Mark::Temples, 0.05, 40.0),
    ];
    let mut taken: Vec<(Mark, f32, f32)> = vec![];
    for (mark, at, half) in wanted {
        let x = (width * at).clamp(half + 2.0, (width - half - 2.0).max(half + 2.0));
        if x + half <= width - 1.0 && x - half >= 1.0 && taken.iter().all(|&(_, c, h)| (c - x).abs() >= h + half + 3.0) {
            taken.push((mark, x, half));
        }
    }
    taken
}

pub fn scene(p: &Painter) {
    let a = p.area();
    if a.w <= 0.0 || a.h <= 0.0 {
        return;
    }
    let k = a.h / HEIGHT;
    let i = Ink::new(p, k);
    let width = a.w / k;
    // The morning behind everything: a haze of peach, a low sun, and hills that are only a tint.
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xf6d9c0).alpha(0.0)), (0.55, rgb(0xf6d9c0).alpha(0.3)), (1.0, rgb(0xf6d9c0).alpha(0.55))], false);
    // A bloom of pink and peach light behind the middle, where the hall and the dragon are, and a low sun in it.
    for (r, al) in [(1.0f32, 0.10f32), (0.78, 0.12), (0.55, 0.14), (0.34, 0.16)] {
        i.oval(width * 0.42, GROUND - 14.0, width * 0.26 * r, 40.0 * r, rgb(0xffc7b0).alpha(al));
    }
    i.oval(width * 0.57, 21.0, 13.0, 13.0, rgb(0xfff0b8).alpha(0.4));
    i.oval(width * 0.57, 21.0, 6.5, 6.5, rgb(0xfff6d0).alpha(0.95));
    for n in 0..(width / 70.0) as usize + 2 {
        let (x, r) = (n as f32 * 70.0 + hash(n, 2.0) * 30.0, 30.0 + hash(n, 4.0) * 30.0);
        i.oval(x, GROUND + 6.0, r, 10.0 + hash(n, 6.0) * 8.0, rgb(0xb9d8b0).alpha(0.4));
    }
    // A second bank far behind, only a tint: round crowns and the odd small roof, so that the frieze has depth.
    for n in 0..(width / 11.0) as usize + 1 {
        let (x, h) = (n as f32 * 11.0 + hash(n, 31.0) * 7.0, 5.0 + hash(n, 32.0) * 7.0);
        i.oval(x, GROUND - h * 0.6, h * 0.7, h * 0.6, rgb(0xa9cca0).alpha(0.55));
        if n % 6 == 3 {
            i.shape(&[(x - 4.0, GROUND - 6.0), (x, GROUND - 10.0), (x + 4.0, GROUND - 6.0)], rgb(0xc9a08a).alpha(0.5));
            i.fill(rect(x - 3.0, GROUND - 6.0, 6.0, 6.0), rgb(0xe9dcc0).alpha(0.5));
        }
    }
    let marks = layout(width);
    let free = |x: f32, need: f32| marks.iter().all(|&(_, c, h)| (c - x).abs() >= h + need);
    // Between the landmarks stand trees, in twos and threes and bigger than a house, with a path-side walker now and then; an old house
    // is rare. What is left empty is left empty.
    let (mut x, mut n) = (8.0, 0);
    while x < width - 8.0 {
        if free(x, 9.0) {
            let z = i.zoomed(x, 1.25);
            match (hash(n, 1.0) * 12.0) as usize {
                0..=5 => {
                    tree(&z, x, 13.0 + hash(n, 9.0) * 6.0, n);
                    if hash(n, 2.0) > 0.4 {
                        tree(&z, x + 9.0, 10.0 + hash(n, 8.0) * 6.0, n + 40);
                    }
                }
                6 => house(&i, x, n),
                7..=8 => {
                    tree(&z, x, 14.0, n);
                    walker(&i, x + 8.0, if n % 2 == 0 { 1.0 } else { -1.0 }, n);
                }
                9 => {
                    walker(&i, x, 1.0, n);
                    walker(&i, x + 6.0, 1.0, n + 1);
                }
                _ => {}
            }
        }
        x += 16.0 + hash(n, 13.0) * 18.0;
        n += 1;
    }
    for &(mark, cx, half) in &marks {
        if mark != Mark::Bridge && mark != Mark::Pillar {
            i.shadow(cx, half * 0.8);
        }
        match mark {
            Mark::Bridge => bridge_and_gate(&i.zoomed(cx, 1.6), cx + 8.0),
            Mark::Tower => turtle_tower(&i.zoomed(cx, 1.3), cx),
            Mark::Hall => {
                // The long hall: wide and low, two roofs, and the people of the day at its door.
                hall(&i, cx, 72.0, 30.0, 2);
                walker(&i, cx - 12.0, 1.0, 3);
                walker(&i, cx - 5.0, 1.0, 2);
                walker(&i, cx + 14.0, -1.0, 1);
                walker(&i, cx + half - 1.0, -1.0, 0);
            }
            Mark::SideHall => {
                hall(&i, cx, 46.0, 21.0, 1);
                walker(&i, cx + 10.0, -1.0, 1);
            }
            Mark::Pillar => one_pillar(&i.zoomed(cx, 1.3), cx),
            Mark::Khue => khue_van_cac(&i.zoomed(cx, 1.3), cx),
            Mark::Pagoda => pagoda(&i.zoomed(cx, 1.1), cx, 46.0),
            Mark::Temples => {
                hall(&i, cx - 18.0, 42.0, 17.0, 1);
                hall(&i, cx + 22.0, 34.0, 15.0, 1);
                walker(&i, cx + 2.0, 1.0, 2);
            }
        }
    }
    // The dragon crosses over the hall and the pond when there is room for it.
    if width >= 640.0 {
        let span = (width * 0.27).clamp(190.0, 440.0);
        let start = width * 0.29 - span * 0.35;
        dragon(&i, start.max(10.0), start.max(10.0) + span, 19.0);
    }
    // A path of pale grass along the foot, so that everything stands on something.
    p.fill_gradient(rect(0.0, GROUND * k, a.w, a.h - GROUND * k), 0.0, &[(0.0, rgb(0xcfe3a8)), (1.0, rgb(0x9cc488))], false);
    p.fill(rect(0.0, GROUND * k, a.w, 0.8 * k), 0.0, rgb(0xe8f2c8).alpha(0.8));
    for n in 0..(width / 9.0) as usize {
        let x = n as f32 * 9.0 + hash(n, 21.0) * 6.0;
        i.line((x, HEIGHT - 0.4), (x + 0.6, HEIGHT - 2.4 - hash(n, 22.0) * 1.6), 0.4, rgb(0x6fa55c));
        if hash(n, 23.0) > 0.86 {
            i.oval(x, HEIGHT - 2.8, 0.7, 0.7, rgb(0xf4a8c0));
        }
    }
}

/// Quiet jade enamel under real interactive widgets, with an ivory rim.
pub fn body(p: &Painter) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0x82b895)), (0.14, rgb(0x4b8b72)), (0.65, rgb(0x346958)), (1.0, rgb(0x244e43))], false);
    p.fill(rect(0.0, 0.0, a.w, 1.0), 0.0, rgb(0xe1ead0).alpha(0.8));
    p.fill(rect(0.0, 2.0, a.w, 0.7), 0.0, rgb(0xb5d6ac).alpha(0.4));
    p.fill(rect(0.0, (a.h - 2.0).max(0.0), a.w, 0.8), 0.0, rgb(0xd5dca1).alpha(0.55));
}

pub fn thumbnail(p: &mut Painter) {
    let a = p.area();
    let top = a.h * 0.77;
    p.inner(rect(0.0, 0.0, a.w, top), |q| scene(q));
    p.inner(rect(0.0, top, a.w, a.h - top), |q| body(q));
    for x in [0.25, 0.39, 0.53, 0.67] {
        p.fill(rect(a.w * x, top + 2.0, 5.0, (a.h - top - 4.0).max(2.0)), 1.0, rgb(0xe8d9a8).alpha(0.85));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landmarks_never_touch_and_stay_on_screen() {
        for width in [60.0, 120.0, 231.0, 360.0, 768.0, 1366.0, 1920.0, 3840.0] {
            let all = layout(width);
            for (n, &(_, c, h)) in all.iter().enumerate() {
                assert!(c - h >= 0.0 && c + h <= width, "{width}: {c} ± {h}");
                for &(_, d, g) in &all[n + 1..] {
                    assert!((c - d).abs() >= h + g, "{width}: {c} and {d} touch");
                }
            }
        }
    }

    #[test]
    fn a_wide_frieze_shows_every_landmark_once() {
        for width in [1366.0, 1920.0, 3840.0] {
            let all = layout(width);
            for mark in [Mark::Bridge, Mark::Tower, Mark::Hall, Mark::Pillar, Mark::Khue, Mark::Pagoda, Mark::Temples, Mark::SideHall] {
                assert_eq!(all.iter().filter(|m| m.0 == mark).count(), 1, "{width}: {mark:?}");
            }
        }
    }

    #[test]
    fn a_narrow_frieze_keeps_the_bridge_first() {
        let all = layout(231.0);
        assert!(all.iter().any(|m| m.0 == Mark::Bridge));
        assert!(all.len() < 8);
    }
}
