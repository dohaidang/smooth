//! A single, composed view of Hoan Kiem, drawn for Smooth. No repeated monuments and no external assets.
//! Coordinates below are logical units in a 96-unit-high scene. The thumbnail uses the same drawing.
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color};
use smooth_core::{rect, Rect};
use std::f32::consts::{PI, TAU};

pub const HEIGHT: f32 = 96.0;

struct Ink<'a, 'b> {
    p: &'a Painter<'b>,
    k: f32,
}

impl Ink<'_, '_> {
    fn shape(&self, points: &[(f32, f32)], c: Color) {
        self.p.contours(&[points.iter().map(|&(x, y)| (x * self.k, y * self.k)).collect()], rect(0.0, 0.0, 0.0, 0.0), c);
    }
    fn fill(&self, r: Rect, c: Color) {
        self.p.fill(rect(r.x * self.k, r.y * self.k, r.w * self.k, r.h * self.k), 0.0, c);
    }
    fn oval(&self, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
        let pts: Vec<_> = (0..32)
            .map(|i| {
                let a = i as f32 * TAU / 32.0;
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
}

fn hash(n: usize, seed: f32) -> f32 {
    ((n as f32 * 17.17 + seed).sin() * 4375.13).fract().abs()
}

/// One island and one bridge regardless of monitor width. Narrow previews keep them apart.
fn composition(width: f32) -> (f32, f32, f32) {
    (width * 0.40, width * 0.64, (width * 0.19).clamp(56.0, 210.0))
}

fn opening(i: &Ink, x: f32, y: f32, w: f32, h: f32) {
    // Semicircular masonry arch with a dark interior and a small lit reveal.
    i.oval(x + w / 2.0, y + w / 2.0, w / 2.0 + 1.1, w / 2.0 + 1.1, rgb(0xb6aa85));
    i.fill(rect(x - 1.0, y + w / 2.0, w + 2.0, h - w / 2.0), rgb(0xb6aa85));
    i.oval(x + w / 2.0, y + w / 2.0 + 0.8, w / 2.0, w / 2.0, rgb(0x35483e));
    i.fill(rect(x, y + w / 2.0 + 0.8, w, h - w / 2.0), rgb(0x35483e));
    i.fill(rect(x + w - 1.0, y + w / 2.0, 0.8, h - w / 2.0), rgb(0xe6d8b6));
}

fn tower(i: &Ink, x: f32, base: f32) {
    i.oval(x, base + 2.0, 52.0, 6.5, rgb(0x254d3e));
    i.oval(x - 2.0, base, 46.0, 5.0, rgb(0x7b985f));
    i.oval(x - 4.0, base - 1.2, 35.0, 3.3, rgb(0xa7b37b));
    // Three levels, deep reveals, cornices and a weathered stone face.
    for (w, y, h, count) in [(57.0, base - 23.0, 23.0, 3), (43.0, base - 43.0, 20.0, 3), (28.0, base - 60.0, 17.0, 2)] {
        let left = x - w / 2.0;
        i.fill(rect(left, y, w, h), rgb(0xc9c2a0));
        i.fill(rect(left + w - 7.0, y, 7.0, h), rgb(0x9eaa88));
        i.fill(rect(left + 1.0, y + 1.0, w - 9.0, 1.5), rgb(0xf0e5c4));
        for j in 0..count {
            let ax = left + 5.0 + j as f32 * (w - 12.0) / count as f32;
            opening(i, ax, y + 5.0, if count == 3 { 7.0 } else { 6.0 }, h - 7.0);
        }
        for j in 0..4 {
            let yy = y + 3.0 + j as f32 * 4.5;
            i.line((left + 1.0, yy), (left + w - 1.0, yy), 0.3, rgb(0x747f66).alpha(0.3));
        }
        i.fill(rect(left - 2.0, y - 2.0, w + 4.0, 2.5), rgb(0xe0d4af));
        i.fill(rect(left - 3.0, y - 3.0, w + 6.0, 1.0), rgb(0x687a62));
        i.fill(rect(left - 1.0, y + h - 1.8, w + 2.0, 1.8), rgb(0x718369));
    }
    i.shape(&[(x - 18.0, base - 63.0), (x - 10.0, base - 66.0), (x, base - 71.0), (x + 10.0, base - 66.0), (x + 18.0, base - 63.0)], rgb(0x596f58));
    i.line((x - 18.0, base - 63.0), (x + 18.0, base - 63.0), 1.2, rgb(0xd8c9a3));
    i.fill(rect(x - 0.8, base - 77.0, 1.6, 7.0), rgb(0xb4b28c));
    i.oval(x, base - 77.0, 1.6, 1.0, rgb(0xdfc995));
    for j in 0..17 {
        let dx = hash(j, 9.0) * 75.0 - 37.5;
        i.oval(x + dx, base + hash(j, 3.0) * 2.5, 2.3, 1.0, rgb(0xc8c793).alpha(0.65));
    }
}

fn bridge(i: &Ink, x: f32, w: f32, base: f32) {
    let deck = |t: f32| base - (PI * t).sin() * 15.0;
    // The piles and their faint reflections stand behind the curved deck.
    for n in 1..16 {
        let t = n as f32 / 16.0;
        let px = x + t * w;
        i.line((px, deck(t)), (px + 1.0, base + 5.0), 2.1, rgb(0x6e3c31));
        i.line((px + 1.0, base + 6.0), (px + 2.0, base + 9.0), 1.7, rgb(0xc15a3d).alpha(0.25));
    }
    for n in 0..40 {
        let (t, u) = (n as f32 / 40.0, (n + 1) as f32 / 40.0);
        for (up, thick, c) in [(0.0, 3.2, 0x842e25), (2.0, 1.0, 0xe38a5d), (8.0, 1.5, 0xb93e2b), (15.0, 2.0, 0xd45337)] {
            i.line((x + w * t, deck(t) - up), (x + w * u, deck(u) - up), thick, rgb(c));
        }
    }
    for n in 0..=22 {
        let t = n as f32 / 22.0;
        let px = x + w * t;
        i.line((px, deck(t) - 1.0), (px, deck(t) - 18.0), 1.8, rgb(0xc74c32));
        i.oval(px, deck(t) - 18.2, 1.4, 1.0, rgb(0xf3ac73));
    }
}

fn gate(i: &Ink, x: f32, base: f32) {
    i.fill(rect(x - 14.0, base - 22.0, 28.0, 22.0), rgb(0xc6ad79));
    i.fill(rect(x + 9.0, base - 22.0, 5.0, 22.0), rgb(0x877e53));
    opening(i, x - 5.0, base - 16.0, 10.0, 16.0);
    for side in [-1.0, 1.0] {
        i.fill(rect(x + side * 12.0 - 1.3, base - 27.0, 2.6, 27.0), rgb(0xe7cf9c));
        i.fill(rect(x + side * 12.0 - 2.2, base - 28.5, 4.4, 1.8), rgb(0x71523a));
    }
    i.shape(&[(x - 20.0, base - 23.0), (x - 14.0, base - 25.0), (x - 7.0, base - 31.0), (x + 7.0, base - 31.0), (x + 14.0, base - 25.0), (x + 20.0, base - 23.0)], rgb(0x6e3b2c));
    i.line((x - 20.0, base - 23.0), (x + 20.0, base - 23.0), 1.3, rgb(0xdb9a66));
    i.fill(rect(x - 5.0, base - 23.0, 10.0, 3.5), rgb(0x6b3c2b));
}

fn canopy(i: &Ink, x: f32, base: f32, h: f32, seed: usize, far: bool) {
    let dark = rgb(if far { 0x648d79 } else { 0x315f46 });
    let light = rgb(if far { 0xadc6a1 } else { 0x91ad68 });
    i.line((x, base), (x + 2.0, base - h * 0.7), if far { 1.0 } else { 3.0 }, rgb(0x5e6650));
    for n in 0..12 {
        let dx = (hash(n + seed, 5.0) - 0.5) * h * 0.95;
        let y = base - h * (0.45 + hash(n + seed, 9.0) * 0.5);
        let r = h * (0.14 + hash(n + seed, 2.0) * 0.12);
        i.oval(x + dx, y, r * 1.3, r, dark.mix(light, hash(n + seed, 13.0) * 0.75));
        i.oval(x + dx - r * 0.3, y - r * 0.4, r * 0.7, r * 0.4, light.alpha(0.45));
    }
}

fn willow(i: &Ink, x: f32, base: f32, h: f32) {
    i.line((x, base), (x + 5.0, base - h * 0.78), 4.0, rgb(0x685d43));
    i.line((x - 1.0, base), (x + 4.0, base - h * 0.78), 1.0, rgb(0xb6aa73));
    for n in 0..17 {
        let dx = (n as f32 - 8.0) * 3.5;
        let root = (x + 5.0 + dx * 0.65, base - h + dx.abs() * 0.35);
        i.line((x + 4.0, base - h * 0.73), root, 0.8, rgb(0x697647));
        let len = h * (0.38 + hash(n, 8.0) * 0.45);
        let mut previous = root;
        for leaf in 1..18 {
            let t = leaf as f32 / 18.0;
            let pos = (root.0 + dx * t * 0.3 + (t * PI).sin() * 3.0, root.1 + len * t);
            i.line(previous, pos, 0.5, rgb(0x749557));
            i.oval(pos.0 + if leaf % 2 == 0 { 1.1 } else { -1.1 }, pos.1, 1.2, 2.2, rgb(0x396e4b).mix(rgb(0xb3c47b), hash(leaf + n * 20, 4.0)));
            previous = pos;
        }
    }
}

/// The city behind the lake, seen through haze: rows of tube houses, the twin towers of the cathedral and the flag tower. Everything is pale
/// and low in contrast, so that it gives the scene depth and never competes with the monuments.
fn skyline(i: &Ink, width: f32) {
    let haze = rgb(0x9fb7a8);
    let mut x = -4.0;
    let mut n = 0;
    while x < width {
        let (w, h) = (7.0 + hash(n, 21.0) * 9.0, 14.0 + hash(n, 22.0) * 22.0);
        let tone = haze.mix(rgb(0x7f9a8f), hash(n, 23.0) * 0.6);
        i.fill(rect(x, 80.0 - h, w, h), tone.alpha(0.55));
        if hash(n, 24.0) > 0.5 {
            i.shape(&[(x - 0.8, 80.0 - h), (x + w / 2.0, 77.0 - h), (x + w + 0.8, 80.0 - h)], rgb(0x9a7f72).alpha(0.5));
        }
        for r in 0..(h / 5.0) as usize {
            let y = 80.0 - h + 2.0 + r as f32 * 5.0;
            i.fill(rect(x + 1.5, y, 1.2, 1.8), rgb(0xf5e2a8).alpha(0.3));
            if w > 10.0 {
                i.fill(rect(x + w - 3.2, y, 1.2, 1.8), rgb(0xf5e2a8).alpha(0.26));
            }
        }
        x += w + 0.5 + hash(n, 25.0) * 3.0;
        n += 1;
    }
    let stone = rgb(0x8ea597).alpha(0.7);
    // The cathedral: two square towers with spires, and the nave between them.
    let c = width * 0.245;
    i.fill(rect(c - 9.0, 58.0, 18.0, 22.0), stone);
    for dx in [-9.0, 6.0] {
        i.fill(rect(c + dx, 44.0, 6.0, 36.0), stone.mix(rgb(0x6f877b), 0.4));
        i.shape(&[(c + dx - 0.6, 44.0), (c + dx + 3.0, 33.0), (c + dx + 6.6, 44.0)], stone.mix(rgb(0x6f877b), 0.6));
    }
    i.oval(c, 63.0, 3.0, 3.0, rgb(0xd7e2cc).alpha(0.4));
    // The flag tower: three stepped bases, a tall shaft and a lantern on top.
    let f = width * 0.80;
    for (w, y, h) in [(26.0, 72.0, 8.0), (18.0, 65.0, 7.0), (11.0, 58.0, 7.0)] {
        i.fill(rect(f - w / 2.0, y, w, h), stone);
        i.fill(rect(f - w / 2.0 - 0.8, y, w + 1.6, 1.0), rgb(0xb8c7b4).alpha(0.6));
    }
    i.shape(&[(f - 3.2, 58.0), (f + 3.2, 58.0), (f + 2.0, 32.0), (f - 2.0, 32.0)], stone.mix(rgb(0x6f877b), 0.3));
    i.oval(f, 30.0, 3.4, 2.6, stone);
    i.fill(rect(f - 0.4, 22.0, 0.8, 8.0), rgb(0x9db3a5).alpha(0.7));
    i.shape(&[(f + 0.4, 22.0), (f + 6.0, 24.0), (f + 0.4, 26.0)], rgb(0xc8553f).alpha(0.65));
}

/// A flame tree in flower, red on the green of the bank.
fn flame_tree(i: &Ink, x: f32, base: f32, h: f32, seed: usize) {
    canopy(i, x, base, h, seed, false);
    for n in 0..26 {
        let dx = (hash(n + seed, 41.0) - 0.5) * h * 0.95;
        let y = base - h * (0.4 + hash(n + seed, 42.0) * 0.55);
        let r = h * (0.05 + hash(n + seed, 43.0) * 0.05);
        i.oval(x + dx, y, r * 1.3, r, rgb(0xe0452f).mix(rgb(0xf5864a), hash(n + seed, 44.0)));
    }
}

/// The stone pen of the Ngoc Son temple: a plinth, a tapering shaft with the three characters down its face, and a brush for a tip.
fn pen_tower(i: &Ink, x: f32, base: f32) {
    i.fill(rect(x - 7.0, base - 4.0, 14.0, 4.0), rgb(0x9d9578));
    i.fill(rect(x - 5.5, base - 7.0, 11.0, 3.0), rgb(0xb9b08f));
    i.shape(&[(x - 4.2, base - 7.0), (x + 4.2, base - 7.0), (x + 2.4, base - 44.0), (x - 2.4, base - 44.0)], rgb(0xcfc6a2));
    i.shape(&[(x + 1.0, base - 7.0), (x + 4.2, base - 7.0), (x + 2.4, base - 44.0), (x + 0.8, base - 44.0)], rgb(0x9b9a7c));
    i.fill(rect(x - 1.1, base - 36.0, 2.2, 22.0), rgb(0x3a463d));
    for j in 0..3 {
        let y = base - 34.0 + j as f32 * 7.0;
        i.line((x - 0.7, y), (x + 0.7, y + 3.0), 0.35, rgb(0xe9e0c0));
        i.line((x + 0.7, y), (x - 0.7, y + 3.0), 0.35, rgb(0xe9e0c0));
    }
    i.shape(&[(x - 2.8, base - 44.0), (x + 2.8, base - 44.0), (x + 0.2, base - 52.0)], rgb(0x2f4a43));
    i.shape(&[(x - 0.9, base - 52.0), (x + 0.9, base - 52.0), (x, base - 57.0)], rgb(0x1f2f2a));
}

/// A rowing boat on the lake: a low hull, a rower in a conical hat and a white shirt, an oar, and its reflection.
fn boat(i: &Ink, x: f32, y: f32, scale: f32, face: f32) {
    let s = scale;
    let px = |dx: f32| x + dx * s * face;
    i.oval(x, y + 2.8 * s, 13.0 * s, 1.1 * s, rgb(0x1c3a36).alpha(0.5));
    i.shape(&[(px(-12.0), y - 2.0 * s), (px(12.0), y - 2.6 * s), (px(9.0), y + s), (px(-8.5), y + 1.2 * s)], rgb(0x5a3a28));
    i.line((px(-11.5), y - 1.5 * s), (px(11.5), y - 2.0 * s), 0.7 * s, rgb(0x9a6a44));
    i.fill(rect(x - 1.8 * s, y - 8.5 * s, 3.6 * s, 6.5 * s), rgb(0xeee6d2));
    i.oval(x, y - 10.0 * s, 1.5 * s, 1.5 * s, rgb(0xd9a574));
    i.shape(&[(x - 4.2 * s, y - 10.2 * s), (x, y - 15.0 * s), (x + 4.2 * s, y - 10.2 * s)], rgb(0xd8c488));
    i.line((x - 4.2 * s, y - 10.2 * s), (x + 4.2 * s, y - 10.2 * s), 0.5 * s, rgb(0x8a7444));
    i.line((x + 1.0 * s, y - 6.0 * s), (px(9.0), y + 2.0 * s), 0.5 * s, rgb(0x6b4a2f));
}

/// A lotus pad with a flower on it, flat on the water.
fn lotus(i: &Ink, x: f32, y: f32, r: f32, flower: bool) {
    i.oval(x, y, r, r * 0.34, rgb(0x2f6b43));
    i.oval(x - r * 0.15, y - r * 0.08, r * 0.75, r * 0.24, rgb(0x4f8f58));
    if flower {
        for dx in [-1.6, 0.0, 1.6] {
            i.oval(x + dx, y - 1.6, 1.1, 1.9, rgb(0xf4a8c0));
        }
        i.oval(x, y - 1.0, 0.8, 0.7, rgb(0xffe08a));
    }
}

/// A small flock of egrets crossing the sky above the lake.
fn egrets(i: &Ink, x: f32, y: f32) {
    for (dx, dy) in [(0.0, 0.0), (9.0, 4.0), (-8.0, 5.5), (17.0, -3.0), (4.0, 9.0)] {
        let (bx, by) = (x + dx, y + dy);
        i.line((bx - 3.4, by + 1.4), (bx, by), 0.6, rgb(0xf4f1e4).alpha(0.9));
        i.line((bx, by), (bx + 3.4, by + 1.6), 0.6, rgb(0xf4f1e4).alpha(0.9));
    }
}

/// A heavy limb of willow coming in from a top corner, with strands that hang from it nearly down to the water. It stands in front of
/// everything, in stronger greens, to frame the lake the way the branches of blossom frame a dock.
fn bough(i: &Ink, width: f32, right: bool, seed: usize) {
    let mx = |x: f32| if right { width - x } else { x };
    let reach = (width * 0.2).clamp(60.0, 200.0);
    // The limb sags, then rises a little, then sags again: nothing straight about it.
    let at = |t: f32| (-6.0 + t * reach, 5.0 + 22.0 * t + 7.0 * (t * 5.5 + seed as f32).sin() * t);
    for n in 0..32 {
        let (t, u) = (n as f32 / 32.0, (n + 1) as f32 / 32.0);
        let (a, b) = (at(t), at(u));
        i.line((mx(a.0), a.1), (mx(b.0), b.1), 6.0 * (1.0 - t) + 1.2, rgb(0x4f3f2d));
        i.line((mx(a.0), a.1 - 1.2), (mx(b.0), b.1 - 1.2), (1.0 - t) * 1.2 + 0.4, rgb(0x8d7a55));
    }
    // Twigs that leave the limb and carry their own leaves, so that its upper edge is foliage and not a line.
    for s in 0..(reach / 9.0) as usize {
        let t = 0.04 + 0.92 * (s as f32 / (reach / 9.0));
        let (x0, y0) = at(t);
        let up = hash(s + seed, 51.0) > 0.4;
        let (dx, dy) = (hash(s + seed, 52.0) * 9.0 + 3.0, if up { -(4.0 + hash(s + seed, 53.0) * 6.0) } else { 3.0 + hash(s + seed, 54.0) * 4.0 });
        i.line((mx(x0), y0), (mx(x0 + dx), y0 + dy), 0.9, rgb(0x5a4a33));
        for q in 0..5 {
            let f = q as f32 / 4.0;
            let leaf = rgb(0x2f6f40).mix(rgb(0xa5c870), hash(q + s * 7 + seed, 55.0));
            i.oval(mx(x0 + dx * f + hash(q + s, 56.0) * 3.0 - 1.5), y0 + dy * f + hash(q + s, 57.0) * 3.0 - 1.5, 3.2 - f, 1.8, leaf);
        }
    }
    let strands = (reach / 2.8) as usize;
    for s in 0..strands {
        if hash(s + seed, 58.0) > 0.74 {
            continue;
        }
        let t = 0.06 + 0.94 * (s as f32 / strands as f32);
        let (x0, y0) = at(t);
        let long = if hash(s + seed, 59.0) > 0.9 { 1.5 } else { 1.0 };
        let len = (16.0 + hash(s + seed, 31.0) * 42.0) * long * (1.0 - t * 0.45);
        let sway = (hash(s + seed, 32.0) - 0.5) * 7.0;
        let steps = (len / 3.0) as usize + 2;
        let mut previous = (x0, y0);
        for k in 1..=steps {
            let f = k as f32 / steps as f32;
            let pos = (x0 + sway * f * f, y0 + len * f);
            i.line((mx(previous.0), previous.1), (mx(pos.0), pos.1), 0.55, rgb(0x6a8a48));
            let leaf = rgb(0x2f6f40).mix(rgb(0x9bc06a), hash(k + s * 40 + seed, 33.0));
            i.oval(mx(pos.0) + if k % 2 == 0 { 1.0 } else { -1.0 }, pos.1, 1.1, 2.3, leaf);
            previous = pos;
        }
    }
}

/// A walker seen from the side, a dozen units tall: a woman in an ao dai and a conical hat, or a man in a shirt. `kind` picks the clothes.
fn walker(i: &Ink, x: f32, base: f32, face: f32, kind: usize) {
    let px = |dx: f32| x + dx * face;
    let skin = rgb(0xd9a574);
    i.oval(x, base + 0.4, 3.4, 0.6, rgb(0x1c3a36).alpha(0.35));
    match kind {
        0 | 1 => {
            let (coat, trousers) = if kind == 0 { (rgb(0xf3eedd), rgb(0xf3eedd)) } else { (rgb(0xe9a1b3), rgb(0xf2ece0)) };
            i.shape(&[(px(-1.5), base - 9.0), (px(1.5), base - 9.0), (px(2.0), base - 3.0), (px(1.3), base), (px(-1.3), base)], trousers);
            i.shape(&[(px(-1.8), base - 12.4), (px(1.8), base - 12.4), (px(2.3), base - 5.6), (px(-2.3), base - 4.2)], coat);
            // The two panels of the tunic stream back as she walks.
            i.shape(&[(px(-2.0), base - 5.2), (px(-3.6), base - 0.8), (px(-0.6), base - 1.2)], coat.mix(Color::WHITE, 0.3));
            i.line((px(0.8), base - 11.0), (px(2.6), base - 7.4), 0.7, coat);
        }
        2 => {
            i.line((px(-0.6), base - 8.5), (px(-1.8), base), 1.1, rgb(0x2e2a36));
            i.line((px(0.6), base - 8.5), (px(1.8), base), 1.1, rgb(0x2e2a36));
            i.shape(&[(px(-2.0), base - 12.6), (px(2.0), base - 12.6), (px(2.2), base - 7.6), (px(-2.2), base - 7.6)], rgb(0x4a6a8a));
            i.line((px(1.0), base - 11.4), (px(2.8), base - 8.0), 0.7, rgb(0x4a6a8a));
        }
        _ => {
            i.line((px(-0.6), base - 8.5), (px(-1.6), base), 1.1, rgb(0x3a2e26));
            i.line((px(0.6), base - 8.5), (px(1.6), base), 1.1, rgb(0x3a2e26));
            i.shape(&[(px(-2.0), base - 12.6), (px(2.0), base - 12.6), (px(2.2), base - 7.6), (px(-2.2), base - 7.6)], rgb(0x8a3a2a));
        }
    }
    i.oval(px(0.2), base - 14.2, 1.5, 1.6, skin);
    if kind == 2 {
        i.oval(px(0.0), base - 15.2, 1.6, 1.0, rgb(0x1d1a18));
    } else {
        i.shape(&[(px(-4.4), base - 14.0), (px(0.2), base - 18.4), (px(4.4), base - 14.0)], rgb(0xe3cf93));
        i.line((px(-4.4), base - 14.0), (px(4.4), base - 14.0), 0.5, rgb(0x8a7444));
    }
}

/// A cyclo: the passenger sits in front, under a hood, between the front wheels, and the driver pedals behind. It faces `face`.
fn cyclo(i: &Ink, x: f32, base: f32, face: f32) {
    let px = |dx: f32| x + dx * face;
    let wheel = |cx: f32, r: f32| {
        i.oval(cx, base - r, r, r, rgb(0x1e1e22));
        i.oval(cx, base - r, r - 0.9, r - 0.9, rgb(0xb6c0c2));
        i.oval(cx, base - r, r - 1.4, r - 1.4, rgb(0x242428).alpha(0.0));
        for s in 0..6 {
            let t = s as f32 * PI / 6.0;
            i.line((cx - t.cos() * (r - 0.9), base - r - t.sin() * (r - 0.9)), (cx + t.cos() * (r - 0.9), base - r + t.sin() * (r - 0.9)), 0.25, rgb(0x6a7478));
        }
        i.oval(cx, base - r, 0.7, 0.7, rgb(0x2a2a2e));
    };
    i.oval(px(11.0), base + 0.4, 13.0, 0.8, rgb(0x1c3a36).alpha(0.3));
    wheel(px(3.6), 4.2);
    wheel(px(19.5), 4.2);
    i.line((px(3.6), base - 4.2), (px(19.5), base - 4.2), 0.8, rgb(0x2a2a2e));
    i.line((px(8.0), base - 4.2), (px(14.0), base - 8.6), 0.7, rgb(0x2a2a2e));
    // The carriage: a green cushion, a red hood folded back, and a passenger in a hat.
    i.shape(&[(px(-1.2), base - 7.4), (px(9.0), base - 7.4), (px(9.0), base - 5.2), (px(-1.2), base - 5.2)], rgb(0x2f7a4a));
    i.shape(&[(px(-1.2), base - 7.4), (px(-1.8), base - 13.0), (px(3.0), base - 15.0), (px(9.0), base - 11.8), (px(7.2), base - 7.4)], rgb(0xc0392b));
    i.line((px(-1.8), base - 13.0), (px(3.0), base - 15.0), 0.6, rgb(0xf08a6a));
    i.line((px(3.0), base - 15.0), (px(9.0), base - 11.8), 0.6, rgb(0x8a2a20));
    i.shape(&[(px(3.4), base - 7.4), (px(6.4), base - 7.4), (px(6.0), base - 11.2), (px(3.8), base - 11.2)], rgb(0xe9a1b3));
    i.oval(px(5.0), base - 12.2, 1.3, 1.4, rgb(0xd9a574));
    // The driver: a conical hat, a shirt, an arm on the handlebar and a leg on the pedal.
    i.shape(&[(px(15.4), base - 8.4), (px(18.6), base - 8.4), (px(18.8), base - 14.0), (px(16.0), base - 14.0)], rgb(0x4a6a8a));
    i.oval(px(17.4), base - 15.2, 1.4, 1.5, rgb(0xd9a574));
    i.shape(&[(px(13.6), base - 15.0), (px(17.4), base - 19.2), (px(21.2), base - 15.0)], rgb(0xe3cf93));
    i.line((px(16.4), base - 12.6), (px(12.6), base - 8.8), 0.7, rgb(0x4a6a8a));
    i.line((px(17.0), base - 8.4), (px(19.0), base - 4.0), 0.8, rgb(0x2e2a36));
    i.line((px(11.0), base - 9.0), (px(13.0), base - 8.2), 0.7, rgb(0x2a2a2e));
}

/// The cyclo as one of the things that pass along the edge of the lake. `flip` makes it go left.
pub fn cyclo_pass(p: &Painter, flip: bool) {
    let a = p.area();
    let k = (a.h / 15.0).max(0.01);
    let i = Ink { p, k };
    let (face, x) = if flip { (-1.0, a.w / k - 2.0) } else { (1.0, 2.0) };
    cyclo(&i, x, 14.6, face);
}

/// A couple, walking slowly along the water.
pub fn strollers(p: &Painter, flip: bool) {
    let a = p.area();
    let k = (a.h / 15.0).max(0.01);
    let i = Ink { p, k };
    let (face, x) = if flip { (-1.0, a.w / k - 5.0) } else { (1.0, 5.0) };
    walker(&i, x, 14.6, face, 1);
    walker(&i, x + 7.5 * face, 14.6, face, 2);
}

/// A paper lantern hanging from a string: a red body with ribs, gold caps, a tassel, and the light it throws.
fn lantern(i: &Ink, x: f32, y: f32, r: f32) {
    i.oval(x, y, r * 2.8, r * 2.8, rgb(0xffa040).alpha(0.1));
    i.oval(x, y, r * 1.7, r * 1.7, rgb(0xffa040).alpha(0.14));
    i.oval(x, y, r * 0.85, r, rgb(0xc9281f));
    i.oval(x - r * 0.2, y - r * 0.15, r * 0.5, r * 0.7, rgb(0xf05a3c).alpha(0.8));
    for dx in [-0.45, 0.0, 0.45] {
        i.line((x + dx * r, y - r * 0.9), (x + dx * r * 0.9, y + r * 0.9), 0.25, rgb(0x7a1610).alpha(0.7));
    }
    i.fill(rect(x - r * 0.45, y - r * 1.12, r * 0.9, r * 0.28), rgb(0xe8c15a));
    i.fill(rect(x - r * 0.45, y + r * 0.86, r * 0.9, r * 0.28), rgb(0xe8c15a));
    i.line((x, y + r * 1.1), (x, y + r * 1.9), 0.35, rgb(0xe8c15a));
}

/// The string between the willow and the mast: where it is and how it sags.
fn string_ends(width: f32) -> ((f32, f32), (f32, f32), f32) {
    ((width * 0.15 + 5.0, 42.0), (width * 0.31, 47.0), 9.0)
}

/// Where the lanterns hang, in the units of the scene: along a string from the willow to a mast, on the posts of the bridge, and
/// at the gate. The scene draws them and the stage lights them.
pub fn lanterns(width: f32) -> Vec<(f32, f32)> {
    let mut v = vec![];
    let (a, b, sag) = string_ends(width);
    for n in 0..9 {
        let t = (n as f32 + 0.5) / 9.0;
        v.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + sag * 4.0 * t * (1.0 - t) + 3.0));
    }
    let (_, bx, bw) = composition(width);
    for n in (1..22).step_by(3) {
        let t = n as f32 / 22.0;
        v.push((bx + bw * t, 85.0 - (PI * t).sin() * 15.0 - 22.0));
    }
    let gate = bx + bw + 17.0;
    v.push((gate - 12.0, 60.0));
    v.push((gate + 12.0, 60.0));
    v
}

pub fn scene(p: &Painter) {
    let a = p.area();
    let k = (a.h / HEIGHT).max(0.01);
    let i = Ink { p, k };
    let width = a.w / k;
    let (tx, bx, bw) = composition(width);
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0xc7decc).alpha(0.0)), (0.52, rgb(0xc7decc).alpha(0.38)), (1.0, rgb(0x819d79))], false);
    skyline(&i, width);
    // A low distant bank. Its scale and muted colours keep the monuments in front.
    for n in 0..(width / 21.0) as usize + 1 {
        let x = n as f32 * 21.0;
        canopy(&i, x, 79.0, 13.0 + hash(n, 7.0) * 12.0, n * 13, true);
    }
    // Mist lying on the far bank separates it from the near one.
    p.fill_gradient(rect(0.0, 60.0 * k, a.w, 24.0 * k), 0.0, &[(0.0, rgb(0xdbe9dc).alpha(0.0)), (1.0, rgb(0xdbe9dc).alpha(0.3))], false);
    p.fill_gradient(rect(0.0, 78.0 * k, a.w, a.h - 78.0 * k), 0.0, &[(0.0, rgb(0x688c70)), (1.0, rgb(0x3c7774))], false);
    for n in 0..(width / 16.0) as usize {
        let x = n as f32 * 16.0 + hash(n, 3.0) * 8.0;
        let y = 80.0 + hash(n, 4.0) * 15.0;
        i.line((x, y), (x + 5.0 + hash(n, 6.0) * 16.0, y), 0.45, rgb(0xd2dfb5).alpha(0.35));
    }
    // Left/right planted banks frame the uninterrupted water around the tower.
    for (at, h, seed) in [(0.035, 43.0, 7), (0.10, 35.0, 31), (0.21, 25.0, 62), (0.89, 40.0, 81)] {
        canopy(&i, width * at, 86.0, h, seed, false);
    }
    flame_tree(&i, width * 0.96, 86.0, 52.0, 15);
    willow(&i, width * 0.15, 88.0, 66.0);
    tower(&i, tx, 86.0);
    bridge(&i, bx, bw, 85.0);
    gate(&i, bx + bw + 17.0, 83.0);
    if bx + bw + 46.0 < width - 14.0 {
        pen_tower(&i, bx + bw + 46.0, 84.0);
    }
    // Life on the water: a boat on each side of the island, lotus, and egrets overhead.
    if tx + 88.0 < bx - 24.0 {
        boat(&i, tx + 88.0, 91.0, 1.0, 1.0);
    }
    boat(&i, width * 0.29, 90.0, 0.8, -1.0);
    for (at, y, r, flower) in [(-74.0, 92.0, 7.0, true), (-60.0, 94.0, 5.0, false), (62.0, 93.0, 6.0, true), (73.0, 91.5, 4.5, false)] {
        lotus(&i, tx + at, y, r, flower);
    }
    lotus(&i, width * 0.07, 93.0, 6.5, true);
    egrets(&i, width * 0.53, 24.0);
    // The paths along the water, where people walk: a kerb of pale stone with a darker face.
    let path = |x0: f32, x1: f32, y: f32| {
        i.fill(rect(x0, y, x1 - x0, 3.0), rgb(0xb4ae92));
        i.fill(rect(x0, y, x1 - x0, 0.6), rgb(0xd8d1b0));
        i.fill(rect(x0, y + 3.0, x1 - x0, 1.3), rgb(0x6f6d58));
        let mut x = x0 + 9.0;
        while x < x1 {
            i.fill(rect(x, y + 3.0, 0.4, 1.3), rgb(0x4f4d3e).alpha(0.6));
            x += 11.0;
        }
    };
    path(width * 0.06, width * 0.30, 88.5);
    path(bx + bw + 4.0, width * 0.88, 85.0);
    // People: a couple under the willow, two more coming the other way, a cyclo waiting by the gate.
    for (dx, face, kind) in [(16.0, 1.0, 1), (23.5, 1.0, 2)] {
        walker(&i, width * 0.15 + dx, 90.4, face, kind);
    }
    walker(&i, width * 0.23, 90.4, -1.0, 0);
    walker(&i, width * 0.23 + 6.5, 90.4, -1.0, 3);
    if bx + bw + 80.0 < width * 0.86 {
        cyclo(&i, bx + bw + 80.0, 86.6, -1.0);
    }
    // Lanterns on a string from the willow to a mast with a pennant, on the posts of the bridge and at the gate.
    let (from, to, sag) = string_ends(width);
    i.line((to.0, 88.5), (to.0, to.1 - 3.0), 1.3, rgb(0x5a3a28));
    i.shape(&[(to.0 + 0.6, to.1 - 3.0), (to.0 + 7.0, to.1 - 1.0), (to.0 + 0.6, to.1 + 1.0)], rgb(0xc9281f));
    let mut previous = from;
    for n in 1..=24 {
        let t = n as f32 / 24.0;
        let pos = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t + sag * 4.0 * t * (1.0 - t));
        i.line(previous, pos, 0.4, rgb(0x5a3a28));
        previous = pos;
    }
    let all = lanterns(width);
    let gate_at = all.len() - 2;
    for (n, &(x, y)) in all.iter().enumerate() {
        if n >= gate_at {
            i.line((x, 54.5), (x, y - 2.0), 0.4, rgb(0x5a3a28));
        }
        lantern(&i, x, y, if n >= gate_at { 3.0 } else { 2.1 });
    }
    // The bridge doubled in the water, broken by ripples.
    for n in 0..8 {
        let y = 88.0 + n as f32 * 0.9;
        let (x0, x1) = (bx + bw * 0.08 + n as f32 * 3.0, bx + bw * 0.92 - n as f32 * 3.0);
        i.line((x0, y), (x1, y), 0.55, rgb(0xd45337).alpha(0.3 - n as f32 * 0.03));
    }
    // Interrupted reflections, deliberately subordinate to the silhouettes.
    for n in 0..5 {
        let y = 91.0 + n as f32;
        let w = 40.0 - n as f32 * 5.0;
        i.line((tx - w * 0.5, y), (tx + w * 0.5, y), 0.6, rgb(0xd4c69d).alpha(0.28 - n as f32 * 0.04));
    }
    // The nearest things, last: a limb of willow from each top corner.
    bough(&i, width, false, 5);
    bough(&i, width, true, 77);
}

pub fn thumbnail(p: &mut Painter) {
    let a = p.area();
    let top = a.h * 0.77;
    p.inner(rect(0.0, 0.0, a.w, top), |q| scene(q));
    p.fill_gradient(rect(0.0, top, a.w, a.h - top), 0.0, &[(0.0, rgb(0x3c7774)), (1.0, rgb(0x143f3e))], false);
    for x in [0.15, 0.34, 0.61, 0.79] {
        p.fill(rect(a.w * x, top + 2.0, 6.0, (a.h - top - 4.0).max(2.0)), 1.0, rgb(0xe8d9a8).alpha(0.8));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn monuments_stay_separate_and_on_screen() {
        for width in [320.0, 480.0, 768.0, 1366.0, 1920.0, 3840.0] {
            let (tower, bridge, span) = composition(width);
            assert!(tower - 52.0 > 0.0);
            assert!(tower + 52.0 < bridge);
            assert!(bridge + span + 37.0 < width);
        }
    }

    #[test]
    fn lanterns_hang_inside_the_scene() {
        for width in [320.0, 768.0, 1366.0, 1920.0, 3840.0] {
            let all = lanterns(width);
            assert!(all.len() > 10);
            for (x, y) in all {
                assert!((0.0..width).contains(&x) && (30.0..HEIGHT - 20.0).contains(&y), "{width}: {x},{y}");
            }
        }
    }
}
