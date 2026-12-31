//! Skins: a body painted on the strip of the bar, and a still scene that stands on it.
//! Both are drawn once with the painter; nothing moves, so nothing costs anything while idle.
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color};
use smooth_core::{rect, Rect};

/// How high the scene stands above the bar, in units of the interface.
pub const SCENE: f32 = 40.0;

#[derive(Clone, Copy, PartialEq)]
enum Landmark {
    /// The One Pillar Pagoda, towers and pavilions.
    Pagoda,
    /// A bronze drum rising from behind, and stilt houses.
    Drum,
}

pub struct Skin {
    body: (Color, Color),
    wave: Color,
    far: Color,
    near: Color,
    tree: Color,
    wood: Color,
    roof: Color,
    sun: Color,
    landmark: Landmark,
}

/// The skin of that name, if there is one.
pub fn named(name: &str) -> Option<Skin> {
    Some(match name.trim().to_lowercase().as_str() {
        "thang-long" => Skin {
            body: (rgb(0x2f8f83), rgb(0x1b5a5a)),
            wave: rgb(0xbfe9dc).alpha(0.22),
            far: rgb(0xe9b99a),
            near: rgb(0x8cc4a0),
            tree: rgb(0x2e7d4f),
            wood: rgb(0x6b3a2a),
            roof: rgb(0xb5442f),
            sun: rgb(0xffd27a),
            landmark: Landmark::Pagoda,
        },
        "trong-dong" => Skin {
            body: (rgb(0x8a6a2f), rgb(0x4e3a18)),
            wave: rgb(0xf0d58a).alpha(0.2),
            far: rgb(0xc9a45c),
            near: rgb(0x9a7a3a),
            tree: rgb(0x4f6b2f),
            wood: rgb(0x3b2a14),
            roof: rgb(0xd8b45a),
            sun: rgb(0xe6c36a),
            landmark: Landmark::Drum,
        },
        _ => return None,
    })
}

/// The body of the bar: a colour that fades, with rows of small waves.
pub fn body(p: &Painter, s: &Skin) {
    let a = p.area();
    p.fill_gradient(a, 0.0, &[(0.0, s.body.0), (1.0, s.body.1)], false);
    const PITCH: f32 = 22.0;
    let mut row = 0;
    let mut y = 9.0;
    while y < a.h + PITCH {
        let shift = if row % 2 == 0 { 0.0 } else { PITCH / 2.0 };
        let mut x = shift - PITCH;
        while x < a.w + PITCH {
            p.arc(x, y, PITCH / 2.0, 1.0, 0.25, 0.75, s.wave);
            x += PITCH;
        }
        y += PITCH / 2.0;
        row += 1;
    }
    p.fill(rect(0.0, 0.0, a.w, 1.5), 0.0, s.wave.alpha(0.5));
}

/// What stands on the bar. It is `SCENE` high and as wide as the screen; its bottom edge is the top of the bar.
pub fn scene(p: &Painter, s: &Skin) {
    let a = p.area();
    let base = a.h;
    sun(p, s, &a);
    hills(p, &a, s.far, 14.0, 9.0, 0.011, 1.3);
    hills(p, &a, s.near, 6.0, 5.0, 0.019, 4.1);
    let mut seed = 0x9e37_79b9_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };
    // Something big every so often; the rest is trees.
    let step = 420.0;
    let mut k = 0;
    let mut x = 150.0;
    let mut marks: Vec<f32> = vec![];
    while x < a.w - 60.0 {
        let at = x + next() * 60.0;
        match (s.landmark, k % 3) {
            (Landmark::Pagoda, 0) => pillar_pagoda(p, s, at, base),
            (Landmark::Pagoda, 1) => tower(p, s, at, base),
            (Landmark::Drum, 0) => drum(p, s, at, base),
            _ => house(p, s, at, base),
        }
        marks.push(at);
        x += step;
        k += 1;
    }
    let mut x = 20.0;
    while x < a.w - 10.0 {
        x += 38.0 + next() * 46.0;
        if marks.iter().all(|m| (m - x).abs() > 46.0) {
            tree(p, s, x, base, 0.8 + next() * 0.6);
        }
    }
}

fn sun(p: &Painter, s: &Skin, a: &Rect) {
    for (r, k) in [(30.0, 0.15), (22.0, 0.35), (15.0, 0.9)] {
        p.circle(a.w * 0.74, a.h - 8.0, r, s.sun.alpha(k));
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

fn tree(p: &Painter, s: &Skin, x: f32, base: f32, k: f32) {
    p.fill(rect(x - 1.0, base - 9.0 * k, 2.0, 9.0 * k), 0.0, s.wood);
    p.circle(x, base - 12.0 * k, 6.5 * k, s.tree);
    p.circle(x - 3.5 * k, base - 9.0 * k, 4.5 * k, s.tree);
    p.circle(x + 3.5 * k, base - 9.5 * k, 4.5 * k, s.tree);
}

/// A roof with curled tips: wide at the eaves, narrow on top.
fn roof(p: &Painter, col: Color, x: f32, y: f32, w: f32, h: f32) {
    let (l, r) = (x - w / 2.0, x + w / 2.0);
    let shape = vec![(l - 3.0, y - 2.0), (l + 2.0, y + 1.0), (r - 2.0, y + 1.0), (r + 3.0, y - 2.0), (r - w * 0.18, y - h), (l + w * 0.18, y - h)];
    p.contours(&[shape], rect(0.0, 0.0, 0.0, 0.0), col);
}

/// The One Pillar Pagoda: a small hall on a single post.
fn pillar_pagoda(p: &Painter, s: &Skin, x: f32, base: f32) {
    p.fill(rect(x - 2.5, base - 12.0, 5.0, 12.0), 0.0, s.wood);
    p.fill(rect(x - 10.0, base - 19.0, 20.0, 8.0), 0.0, s.wood);
    p.fill(rect(x - 7.0, base - 18.0, 14.0, 6.0), 0.0, s.roof.alpha(0.55));
    roof(p, s.roof, x, base - 19.0, 26.0, 8.0);
    roof(p, s.roof, x, base - 25.0, 16.0, 6.0);
    // The pond with lotus flowers.
    for dx in [-24.0, 22.0, 30.0] {
        p.circle(x + dx, base - 2.0, 2.5, rgb(0xf08fb0));
    }
}

/// A tower of stacked storeys, each smaller than the one below.
fn tower(p: &Painter, s: &Skin, x: f32, base: f32) {
    let mut y = base;
    for i in 0..4 {
        let w = 16.0 - i as f32 * 3.0;
        p.fill(rect(x - w / 2.0 + 1.0, y - 7.0, w - 2.0, 7.0), 0.0, s.wood);
        roof(p, s.roof, x, y - 6.0, w + 4.0, 3.0);
        y -= 8.0;
    }
    p.fill(rect(x - 0.5, y - 5.0, 1.0, 5.0), 0.0, s.wood);
}

/// A stilt house with a broad roof.
fn house(p: &Painter, s: &Skin, x: f32, base: f32) {
    for dx in [-8.0, -3.0, 3.0, 8.0] {
        p.fill(rect(x + dx - 0.7, base - 8.0, 1.4, 8.0), 0.0, s.wood);
    }
    p.fill(rect(x - 11.0, base - 14.0, 22.0, 6.0), 0.0, s.wood);
    roof(p, s.roof, x, base - 13.0, 32.0, 14.0);
}

/// Half of a bronze drum: rings around a star, the sun of the Dong Son drum.
fn drum(p: &Painter, s: &Skin, x: f32, base: f32) {
    let dark = s.wood;
    p.circle(x, base, SCENE - 2.0, dark.alpha(0.5));
    for (r, c) in [(SCENE - 4.0, s.roof), (32.0, dark), (28.0, s.roof), (22.0, dark), (18.0, s.roof), (11.0, dark)] {
        p.circle(x, base, r, c);
    }
    // Rays of the star.
    for i in 0..14 {
        let t = (i as f32 + 0.5) / 14.0 * std::f32::consts::PI;
        let (sn, cs) = t.sin_cos();
        let (x0, y0, x1, y1) = (x - cs * 12.0, base - sn * 12.0, x - cs * 17.0, base - sn * 17.0);
        let ray = vec![(x0 - 1.0, y0), (x1, y1), (x0 + 1.0, y0)];
        p.contours(&[ray], rect(0.0, 0.0, 0.0, 0.0), s.roof);
    }
}
