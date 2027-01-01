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
}

pub const ALL: [(&str, Place); 22] = [
    ("laclong", Place::LacLong),
    ("trongdong", Place::TrongDong),
    ("thanhgiong", Place::ThanhGiong),
    ("aulac", Place::AuLac),
    ("haibatrung", Place::HaiBaTrung),
    ("bachdang", Place::BachDang),
    ("thanglong", Place::ThangLong),
    ("champa", Place::ChamPa),
    ("quangtrung", Place::QuangTrung),
    ("trieunguyen", Place::TrieuNguyen),
    ("cyberpunk", Place::Cyberpunk),
    ("space", Place::Space),
    ("empire", Place::Empire),
    ("dino", Place::Dino),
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

/// A panel of neon signage: a dark face inside a glowing frame, with rows of little bright bars for text that cannot be read, in one of
/// the neon colours.
fn billboard(p: &Painter, rng: &mut Rng, x: f32, y: f32, w: f32, h: f32, c: Color) {
    p.fill(rect(x - 1.6, y - 1.6, w + 3.2, h + 3.2), 0.0, c.alpha(0.1));
    p.fill(rect(x - 0.6, y - 0.6, w + 1.2, h + 1.2), 0.0, rgb(0x0a0618));
    p.fill(rect(x, y, w, h), 0.0, c.alpha(0.16));
    p.stroke(rect(x, y, w, h), 0.4, 0.6, c.alpha(0.9));
    let rows = ((h / 2.4) as usize).max(1);
    for r in 0..rows {
        let (mut tx, ty) = (x + 1.2, y + 1.2 + r as f32 * 2.4);
        while tx < x + w - 1.2 {
            let dw = rng.between(0.9, 2.8);
            if rng.next() < 0.78 {
                p.fill(rect(tx, ty, dw, 1.0), 0.0, c.alpha(rng.between(0.6, 1.0)));
            }
            tx += dw + rng.between(0.7, 1.3);
        }
    }
}

/// One tower of the neon city. The far layers are only lit silhouettes; the near one gets a window grid, a roof line, corner strips, a
/// setback, an antenna and now and then a billboard, all in a neon colour.
#[allow(clippy::too_many_arguments)]
fn tower(p: &Painter, rng: &mut Rng, x: f32, w: f32, h: f32, base: f32, col: Color, neon: &[Color; 4], near: bool) {
    let top = base - h;
    p.fill(rect(x, top, w, h), 0.0, col);
    p.fill(rect(x, top, 0.8, h), 0.0, col.mix(Color::WHITE, 0.12));
    let c = neon[(rng.next() * 4.0) as usize % 4];
    if !near {
        // Far: a dim roof line and a scatter of cold window dots, low in contrast so depth reads.
        p.fill(rect(x, top, w, 0.7), 0.0, c.alpha(0.4));
        for _ in 0..(w * h / 14.0) as usize {
            p.fill(rect(x + rng.between(1.0, w - 1.0), top + rng.between(1.0, h - 1.0), 1.0, 1.2), 0.0, c.alpha(rng.between(0.12, 0.4)));
        }
        return;
    }
    // A setback block on the roof of the wider towers.
    let mut roof = top;
    if rng.next() < 0.6 && w > 12.0 {
        let (w2, h2) = (w * rng.between(0.4, 0.68), rng.between(4.0, 9.0));
        let x2 = x + (w - w2) / 2.0;
        p.fill(rect(x2, top - h2, w2, h2), 0.0, col);
        p.fill(rect(x2, top - h2, w2, 0.7), 0.0, c.alpha(0.9));
        p.fill(rect(x2, top - h2, w2, 2.0), 0.0, c.alpha(0.16));
        roof = top - h2;
    }
    // The window grid, on and off, neon and a few warm.
    let (cols, rows) = (((w - 2.0) / 2.2) as usize, ((h - 2.0) / 2.6) as usize);
    for r in 0..rows {
        for cc in 0..cols {
            if rng.next() < 0.5 {
                let wc = if rng.next() < 0.4 { c } else { rgb(0xffb86a) };
                p.fill(rect(x + 1.3 + cc as f32 * 2.2, top + 1.6 + r as f32 * 2.6, 1.3, 1.6), 0.0, wc.alpha(rng.between(0.4, 0.95)));
            }
        }
    }
    // The roof line and its glow, a lit corner strip, and sometimes an antenna with a bright tip.
    p.fill(rect(x, top, w, 0.8), 0.0, c.alpha(0.95));
    p.fill(rect(x, top, w, 2.0), 0.0, c.alpha(0.16));
    if rng.next() < 0.5 {
        p.fill(rect(x + 0.3, top, 0.7, h), 0.0, c.alpha(0.6));
    }
    if rng.next() < 0.5 {
        let (ax, ah) = (x + w * rng.between(0.3, 0.7), rng.between(5.0, 10.0));
        p.fill(rect(ax - 0.3, roof - ah, 0.6, ah), 0.0, col.mix(Color::WHITE, 0.2));
        p.circle(ax, roof - ah, 2.4, c.alpha(0.3));
        p.circle(ax, roof - ah, 1.0, c);
    }
    // A vertical sign down one side, or a billboard on the face.
    if rng.next() < 0.4 {
        let sx = if rng.next() < 0.5 { x + 0.8 } else { x + w - 2.0 };
        let (sy, sh) = (top + rng.between(3.0, 7.0), rng.between(6.0, h.min(16.0)));
        billboard(p, rng, sx, sy, 1.6, sh, c);
    } else if rng.next() < 0.5 && w > 11.0 {
        let (bx, by) = (x + rng.between(1.0, 2.5), top + rng.between(3.0, 8.0));
        let (bw, bh) = (w * rng.between(0.5, 0.78), rng.between(5.0, 9.0));
        let bc = neon[(rng.next() * 4.0) as usize % 4];
        billboard(p, rng, bx, by, bw, bh, bc);
    }
}

/// A ring of neon seen edge-on, flat like a halo around a tower.
fn neon_ring(p: &Painter, x: f32, y: f32, rx: f32, c: Color) {
    let ring: Vec<(f32, f32)> = (0..22).map(|i| (x + rx * (i as f32 / 22.0 * std::f32::consts::TAU).cos(), y + rx * 0.32 * (i as f32 / 22.0 * std::f32::consts::TAU).sin())).collect();
    p.contours(&[ring], rect(0.0, 0.0, 0.0, 0.0), c.alpha(0.85));
    p.fill(rect(x - rx, y - 0.7, rx * 2.0, 1.4), 0.0, c.alpha(0.22));
}

/// A slender needle tower that reaches near the top of the scene: a tapered shaft, two halo rings, a lit spine and a beacon.
fn needle(p: &Painter, x: f32, base: f32, h: f32, c: Color) {
    let col = rgb(0x0d0820);
    poly(p, &[(x - 2.6, base), (x + 2.6, base), (x + 0.8, base - h * 0.72), (x - 0.8, base - h * 0.72)], col);
    p.fill(rect(x - 0.9, base - h, 1.8, h * 0.3), 0.0, col);
    p.fill(rect(x - 0.4, base - h * 0.72, 0.8, h * 0.72), 0.0, c.alpha(0.5));
    neon_ring(p, x, base - h * 0.66, 5.4, c);
    neon_ring(p, x, base - h * 0.8, 3.4, c);
    p.circle(x, base - h, 2.8, c.alpha(0.3));
    p.circle(x, base - h, 1.1, c);
}

/// A stepped pyramid tower: a wide base narrowing upward, each tier with a neon rim and a band of windows, an apex beacon.
fn ziggurat(p: &Painter, rng: &mut Rng, x: f32, base: f32, w: f32, h: f32, c: Color) {
    let col = rgb(0x0d0820);
    let steps = 5;
    let sh = h / steps as f32;
    for s in 0..steps {
        let sw = w * (1.0 - 0.16 * s as f32);
        let y = base - sh * (s as f32 + 1.0);
        p.fill(rect(x - sw / 2.0, y, sw, sh + 0.4), 0.0, col);
        p.fill(rect(x - sw / 2.0, y, sw, 0.8), 0.0, c.alpha(0.9));
        p.fill(rect(x - sw / 2.0, y, sw, 2.0), 0.0, c.alpha(0.14));
        let cells = ((sw - 1.0) / 2.2) as usize;
        for k in 0..cells {
            if rng.next() < 0.5 {
                p.fill(rect(x - sw / 2.0 + 1.0 + k as f32 * 2.2, y + 1.4, 1.2, sh - 2.2), 0.0, rgb(0xffb86a).alpha(rng.between(0.4, 0.9)));
            }
        }
    }
    p.circle(x, base - sh * steps as f32 - 0.5, 2.4, c.alpha(0.3));
    p.circle(x, base - sh * steps as f32 - 0.5, 1.0, c);
}

/// Two towers with a lit skybridge between them high up, and a big glowing sign on the bridge.
fn skybridge(p: &Painter, rng: &mut Rng, x: f32, base: f32, c: Color) {
    let col = rgb(0x0d0820);
    for dx in [-13.0f32, 13.0] {
        let h = 34.0 + dx.signum() * 2.0;
        p.fill(rect(x + dx - 5.0, base - h, 10.0, h), 0.0, col);
        p.fill(rect(x + dx - 5.0, base - h, 10.0, 0.8), 0.0, c.alpha(0.9));
        p.fill(rect(x + dx - 5.0, base - h, 0.7, h), 0.0, c.alpha(0.5));
        for r in 0..((h - 2.0) / 2.6) as usize {
            for k in 0..3 {
                if rng.next() < 0.5 {
                    p.fill(rect(x + dx - 3.6 + k as f32 * 2.4, base - h + 2.0 + r as f32 * 2.6, 1.3, 1.6), 0.0, if rng.next() < 0.5 { c } else { rgb(0xffb86a) }.alpha(rng.between(0.4, 0.9)));
                }
            }
        }
    }
    let by = base - 25.0;
    p.fill(rect(x - 13.0, by, 26.0, 3.4), 0.0, col);
    p.fill(rect(x - 13.0, by + 3.4, 26.0, 0.7), 0.0, c.alpha(0.8));
    let mut dx = x - 11.0;
    while dx < x + 11.0 {
        p.fill(rect(dx, by + 1.0, 1.0, 1.4), 0.0, c.alpha(rng.between(0.4, 0.9)));
        dx += 2.4;
    }
    billboard(p, rng, x - 6.0, by - 9.0, 12.0, 7.0, rgb(0xff4fa0));
}

/// The neon city at night: a smog-pink sky, a low moon and a giant faint hologram, a skyline whose height rolls in districts so it is
/// never an even row, a few signature towers that break the silhouette, billboards, beams, and the glow of the street at the foot. The
/// flying cars and blinking signs are added and moved by the stage.
fn cyber(p: &Painter) {
    let a = p.area();
    let base = a.h;
    let neon = [rgb(0x4fd6ff), rgb(0xff4fa0), rgb(0xffe14f), rgb(0x9a4fff)];
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0x2a1150)), (0.6, rgb(0x5a1e6a)), (1.0, rgb(0xff3a9a).alpha(0.55))], false);
    // A low moon, off to one side, with a soft halo; and a giant faint ring hologram near the middle.
    let mx = a.w * 0.16;
    p.circle(mx, base - a.h * 0.72, 16.0, rgb(0xffb8d0).alpha(0.16));
    p.circle(mx, base - a.h * 0.72, 9.0, rgb(0xffe0ec));
    p.circle(mx + 3.0, base - a.h * 0.72 - 2.0, 2.4, rgb(0xf2c6d8).alpha(0.6));
    for rr in [30.0f32, 22.0] {
        let y = base - a.h * 0.55;
        let ring: Vec<(f32, f32)> = (0..30).map(|i| (a.w * 0.5 + rr * (i as f32 / 30.0 * std::f32::consts::TAU).cos(), y + rr * (i as f32 / 30.0 * std::f32::consts::TAU).sin())).collect();
        p.contours(&[ring], rect(0.0, 0.0, 0.0, 0.0), rgb(0x4fd6ff).alpha(0.06));
    }
    for (at, col) in [(0.3, neon[0]), (0.52, neon[2]), (0.72, neon[1])] {
        let bx = a.w * at;
        poly(p, &[(bx, base), (bx - 6.0, base - a.h), (bx + 10.0, base - a.h)], col.alpha(0.05));
    }
    // District envelope: two slow waves so the skyline rises and falls in clusters rather than standing in an even row.
    let env = |x: f32| (0.58 + 0.3 * (x * 0.009).sin() + 0.16 * (x * 0.023 + 2.0).sin()).clamp(0.32, 1.06);
    for (seed, lo, hi, col, near) in [(0x51a1u32, 9.0, 26.0, rgb(0x2a1e58), false), (0x77c3, 14.0, 34.0, rgb(0x1a1140), false), (0xc4b3, 12.0, 40.0, rgb(0x0e0922), true)] {
        let mut rng = Rng(seed);
        let mut x = rng.between(-6.0, 4.0);
        while x < a.w + 6.0 {
            // Widths vary: mostly slim, a few broad; a rare spike shoots to full height.
            let w = if rng.next() < 0.15 { rng.between(20.0, 28.0) } else { rng.between(7.0, 17.0) };
            let spike = if rng.next() < 0.1 { 1.3 } else { 1.0 };
            let h = (rng.between(lo, hi) * env(x) * spike).min(a.h - 1.0);
            tower(p, &mut rng, x, w, h, base, col, &neon, near);
            x += w + rng.between(0.5, 4.0);
        }
    }
    // The signatures, spaced across, each only where it fits: they stand taller and odder than the towers around them.
    let mut rng = Rng(0x5164);
    if a.w > 200.0 {
        ziggurat(p, &mut rng, a.w * 0.42, base, 26.0, 30.0, neon[3]);
    }
    if a.w > 140.0 {
        needle(p, a.w * 0.83, base, (a.h - 1.0).min(44.0), neon[0]);
    }
    if a.w > 320.0 {
        skybridge(p, &mut rng, a.w * 0.62, base, neon[1]);
    }
    p.fill_gradient(rect(0.0, base - 7.0, a.w, 7.0), 0.0, &[(0.0, rgb(0xff4fa0).alpha(0.0)), (1.0, rgb(0xff4fa0).alpha(0.24))], false);
    p.fill_gradient(rect(0.0, base - 3.0, a.w, 3.0), 0.0, &[(0.0, rgb(0x4fd6ff).alpha(0.0)), (1.0, rgb(0x4fd6ff).alpha(0.22))], false);
}

/// A flat ellipse outline, for a planet's ring or a faint orbit.
fn orbit(p: &Painter, x: f32, y: f32, rx: f32, ry: f32, col: Color) {
    let ring: Vec<(f32, f32)> = (0..40).map(|i| (x + rx * (i as f32 / 40.0 * std::f32::consts::TAU).cos(), y + ry * (i as f32 / 40.0 * std::f32::consts::TAU).sin())).collect();
    p.contours(&[ring], rect(0.0, 0.0, 0.0, 0.0), col);
}

/// One world in the sky. `style` picks what it is: a ringed gas giant, a cratered moon, a cloudy marble, or a banded red planet. Each has a
/// soft glow, a lit side and a shadowed limb so it reads as a sphere, not a disc.
fn orb(p: &Painter, rng: &mut Rng, x: f32, y: f32, r: f32, body: Color, style: usize) {
    p.circle(x, y, r * 1.18, body.alpha(0.12));
    if style == 0 {
        // The ring behind the planet: a filled ellipse with an oval hole.
        let (rx, ry) = (r * 2.0, r * 0.62);
        let outer: Vec<(f32, f32)> = (0..44).map(|i| (x + rx * (i as f32 / 44.0 * std::f32::consts::TAU).cos(), y + ry * (i as f32 / 44.0 * std::f32::consts::TAU).sin())).collect();
        let inner: Vec<(f32, f32)> = (0..44).map(|i| (x + rx * 0.66 * (i as f32 / 44.0 * std::f32::consts::TAU).cos(), y + ry * 0.66 * (i as f32 / 44.0 * std::f32::consts::TAU).sin())).collect();
        p.contours(&[outer, inner], rect(0.0, 0.0, 0.0, 0.0), rgb(0xf0d6a0).alpha(0.7));
    }
    p.circle(x, y, r, body);
    p.circle(x - r * 0.24, y - r * 0.22, r * 0.82, body.mix(Color::WHITE, 0.16));
    p.circle(x + r * 0.5, y + r * 0.22, r * 0.78, rgb(0x060418).alpha(0.28));
    match style {
        0 => {
            // Bands across the gas giant, and the thin front edge of the ring crossing its foot.
            for k in -2..=2 {
                let yy = y + k as f32 * r * 0.32;
                let half = (r * r - (yy - y) * (yy - y)).max(0.0).sqrt();
                p.fill(rect(x - half, yy - 0.7, half * 2.0, 1.4), 0.0, body.mix(if k % 2 == 0 { Color::WHITE } else { Color::BLACK }, 0.14));
            }
        }
        1 => {
            for _ in 0..(r * 0.9) as usize {
                let (cx, cy, cr) = (x + rng.between(-r * 0.7, r * 0.7), y + rng.between(-r * 0.7, r * 0.7), rng.between(0.8, r * 0.18));
                if (cx - x).hypot(cy - y) < r - cr {
                    p.circle(cx, cy, cr, body.mix(Color::BLACK, 0.2));
                    p.circle(cx - cr * 0.2, cy - cr * 0.2, cr * 0.7, body.mix(Color::WHITE, 0.12));
                }
            }
        }
        2 => {
            for _ in 0..(r * 0.8) as usize {
                let (cx, cy, cr) = (x + rng.between(-r * 0.7, r * 0.7), y + rng.between(-r * 0.6, r * 0.6), rng.between(1.2, r * 0.4));
                if (cx - x).hypot(cy - y) < r - 1.0 {
                    orbit(p, cx, cy, cr, cr * 0.6, if rng.next() < 0.5 { rgb(0x4f8f5a) } else { rgb(0xe8f0ff).alpha(0.7) });
                }
            }
        }
        _ => {
            for k in -2..=2 {
                let yy = y + k as f32 * r * 0.3;
                let half = (r * r - (yy - y) * (yy - y)).max(0.0).sqrt();
                p.fill(rect(x - half, yy - 0.6, half * 2.0, 1.2), 0.0, body.mix(Color::BLACK, 0.16));
            }
        }
    }
}

/// Deep space: a nebula, a thick field of stars with a few bright crosses, a scatter of distinct worlds, and the grey regolith of a moon
/// in the foreground with craters and a small flag. Rockets and shooting stars are added and moved by the stage.
fn space(p: &Painter) {
    let a = p.area();
    let base = a.h;
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0x0a0922)), (0.6, rgb(0x141033)), (1.0, rgb(0x2a1e4a))], false);
    let mut rng = Rng(0x5ace_1234);
    // Clouds of dust, laid over one another in a few colours.
    for (col, n) in [(rgb(0x5a3ea8), 3usize), (rgb(0x2a5ad0), 3), (rgb(0xa83a8a), 2)] {
        for _ in 0..n {
            let (x, y, r) = (rng.between(0.0, a.w), rng.between(2.0, base * 0.7), rng.between(26.0, 70.0));
            for k in 0..3 {
                p.circle(x + k as f32 * 3.0, y, r * (1.0 - 0.3 * k as f32), col.alpha(0.05 + 0.02 * k as f32));
            }
        }
    }
    // Stars of different sizes and warmth.
    for _ in 0..(a.w * base / 20.0) as usize {
        let (x, y, rr) = (rng.between(0.0, a.w), rng.between(0.0, base - 2.0), rng.between(0.3, 1.0));
        let warm = rng.next();
        let c = if warm < 0.25 {
            rgb(0xffd9a8)
        } else if warm < 0.5 {
            rgb(0xb8d0ff)
        } else {
            Color::WHITE
        };
        p.circle(x, y, rr, c.alpha(rng.between(0.25, 0.95)));
    }
    // A few bright stars with four points.
    for _ in 0..(a.w / 150.0) as usize + 1 {
        let (x, y) = (rng.between(8.0, a.w - 8.0), rng.between(4.0, base * 0.6));
        p.circle(x, y, 3.0, rgb(0xbfe0ff).alpha(0.12));
        p.circle(x, y, 1.0, Color::WHITE);
        p.fill(rect(x - 5.0, y - 0.3, 10.0, 0.6), 0.0, Color::WHITE.alpha(0.5));
        p.fill(rect(x - 0.3, y - 5.0, 0.6, 10.0), 0.0, Color::WHITE.alpha(0.5));
    }
    // A scatter of distinct worlds, their positions and sizes spread across the width.
    let worlds = [(0.7, 24.0, rgb(0xe0905a), 0usize), (0.28, 16.0, rgb(0xc86a5a), 3), (0.5, 9.0, rgb(0xcfd3dc), 1), (0.12, 11.0, rgb(0x4f8fd6), 2), (0.9, 13.0, rgb(0xd0a84a), 0)];
    for (frac, r, body, style) in worlds {
        let x = a.w * frac;
        if x - r * 2.0 > -20.0 && x + r * 2.0 < a.w + 20.0 {
            let y = base * 0.42 + rng.between(-6.0, 4.0);
            orb(p, &mut rng, x, y, r, body, style);
        }
    }
    // The regolith in front: a low grey ridge, craters, stones, and a small red flag with a star.
    let surf = base - 2.0;
    let mut pts: Vec<(f32, f32)> = (0..=(a.w / 6.0) as usize).map(|i| (i as f32 * 6.0, surf - 2.0 * ((i as f32 * 0.9).sin() + (i as f32 * 0.31).sin()).abs())).collect();
    pts.push((a.w, base));
    pts.push((0.0, base));
    poly(p, &pts, rgb(0x2a2e44));
    p.fill(rect(0.0, surf - 0.4, a.w, 0.6), 0.0, rgb(0x4a5068).alpha(0.5));
    for _ in 0..(a.w / 40.0) as usize {
        let (cx, cr) = (rng.between(0.0, a.w), rng.between(2.0, 6.0));
        orbit(p, cx, base - 1.0, cr, cr * 0.4, rgb(0x14162a));
        orbit(p, cx, base - 1.2, cr, cr * 0.4, rgb(0x525a78).alpha(0.6));
    }
    let fx = a.w * 0.5;
    p.fill(rect(fx - 0.3, base - 9.0, 0.6, 8.0), 0.0, rgb(0xcfd3dc));
    p.fill(rect(fx + 0.3, base - 9.0, 5.0, 3.4), 0.0, rgb(0xd9232d));
    p.circle(fx + 2.8, base - 7.3, 1.0, rgb(0xffdd00));
}

/// A tapering leaf or frond, a triangle from a stem point to a tip, with a paler midrib.
fn frond(p: &Painter, x: f32, y: f32, ex: f32, ey: f32, wdt: f32, col: Color) {
    let (dx, dy) = (ex - x, ey - y);
    let len = dx.hypot(dy).max(0.001);
    let (nx, ny) = (-dy / len * wdt, dx / len * wdt);
    poly(p, &[(x + nx, y + ny), (ex, ey), (x - nx, y - ny)], col);
    poly(p, &[(x + nx * 0.4, y + ny * 0.4), (ex, ey), (x - nx * 0.4, y - ny * 0.4)], col.mix(Color::WHITE, 0.18));
}

/// A tree fern: a slim trunk and a crown of arching fronds, drooping at the tips.
fn treefern(p: &Painter, x: f32, base: f32, h: f32, dark: Color, light: Color) {
    p.fill(rect(x - 0.8, base - h * 0.55, 1.6, h * 0.55), 0.0, rgb(0x4a3624));
    p.fill(rect(x - 0.8, base - h * 0.55, 0.6, h * 0.55), 0.0, rgb(0x6a4e32));
    let cy = base - h * 0.55;
    for k in -4..=4 {
        let s = k as f32 / 4.0;
        let fl = h * 0.52 * (1.0 - 0.18 * s.abs());
        let (ex, ey) = (x + s * fl * 1.05, cy - fl * (0.75 - 0.5 * s.abs()) + s.abs() * 2.0);
        frond(p, x, cy, ex, ey, 1.6, dark.mix(light, 0.4 + 0.3 * (1.0 - s.abs())));
    }
}

/// A cycad: a short fat trunk and a low fan of stiff fronds.
fn cycad(p: &Painter, x: f32, base: f32, h: f32, col: Color) {
    p.fill(rect(x - 1.4, base - h * 0.3, 2.8, h * 0.3), 0.0, rgb(0x5a4026));
    let cy = base - h * 0.3;
    for k in -4..=4 {
        let s = k as f32 / 4.0;
        frond(p, x, cy, x + s * h * 0.6, cy - h * 0.66 * (1.0 - 0.5 * s.abs()), 1.3, col.mix(Color::WHITE, 0.1 * (1.0 - s.abs())));
    }
}

/// A volcano: a dark cone with a sunlit and a shadowed face, a glowing crater, and — when it erupts — a lava flow, an ash plume that
/// rises and widens, and a few embers.
fn volcano(p: &Painter, rng: &mut Rng, x: f32, base: f32, w: f32, h: f32, erupting: bool) {
    poly(p, &[(x - w, base), (x - w * 0.16, base - h), (x + w * 0.16, base - h), (x + w, base)], rgb(0x352a22));
    poly(p, &[(x - w, base), (x - w * 0.16, base - h), (x - w * 0.04, base - h), (x - w * 0.42, base)], rgb(0x463628));
    poly(p, &[(x + w * 0.42, base), (x + w * 0.04, base - h), (x + w * 0.16, base - h), (x + w, base)], rgb(0x241b15));
    p.circle(x, base - h, w * 0.2, rgb(0xff6a2a).alpha(0.4));
    p.fill(rect(x - w * 0.16, base - h - 0.4, w * 0.32, 1.4), 0.0, rgb(0xffa02a));
    if erupting {
        // Lava creeping down the near face.
        let (mut lx, mut ly) = (x + w * 0.06, base - h + 1.0);
        while ly < base - 1.0 {
            let nx = lx + rng.between(1.0, 3.0);
            let ny = (ly + rng.between(2.0, 4.0)).min(base);
            poly(p, &[(lx - 0.8, ly), (lx + 0.8, ly), (nx + 0.8, ny), (nx - 0.8, ny)], rgb(0xff7a1a).alpha(0.9));
            poly(p, &[(lx - 0.3, ly), (lx + 0.3, ly), (nx + 0.3, ny), (nx - 0.3, ny)], rgb(0xffe06a));
            (lx, ly) = (nx, ny);
        }
        // The ash plume: circles rising and widening, warm at the base and grey above.
        for k in 0..8 {
            let kf = k as f32;
            let yy = base - h - 2.0 - kf * 3.6;
            let rr = 3.0 + kf * 1.7;
            let col = rgb(0x6a5a52).mix(rgb(0xff7a2a), (1.0 - kf / 8.0) * 0.5);
            p.circle(x + (kf * 0.7).sin() * 4.0, yy, rr, col.alpha(0.5 - kf * 0.04));
        }
        for _ in 0..12 {
            p.circle(x + rng.between(-4.0, 4.0), base - h - rng.between(0.0, 22.0), rng.between(0.5, 1.0), rgb(0xffb347).alpha(rng.between(0.5, 1.0)));
        }
    } else {
        for k in 0..4 {
            p.circle(x + (k as f32 * 0.8).sin() * 3.0, base - h - 3.0 - k as f32 * 3.0, 3.0 + k as f32 * 1.2, rgb(0x6a6a72).alpha(0.4 - k as f32 * 0.06));
        }
    }
}

/// A long-necked sauropod as a dark silhouette: a deep body, four legs, a long neck to a small head, and a tapering tail.
fn sauropod(p: &Painter, x: f32, base: f32, s: f32, col: Color) {
    let e = |cx: f32, cy: f32, rx: f32, ry: f32| -> Vec<(f32, f32)> {
        (0..20).map(|i| (cx + rx * (i as f32 / 20.0 * std::f32::consts::TAU).cos(), cy + ry * (i as f32 / 20.0 * std::f32::consts::TAU).sin())).collect()
    };
    for dx in [-8.0, -4.0, 4.0, 8.0] {
        p.fill(rect(x + dx * s - 1.0 * s, base - 6.0 * s, 2.0 * s, 6.0 * s), 0.0, col);
    }
    p.contours(&[e(x, base - 8.0 * s, 11.0 * s, 5.5 * s)], rect(0.0, 0.0, 0.0, 0.0), col);
    // Tail sweeping down to the right.
    poly(p, &[(x + 9.0 * s, base - 9.0 * s), (x + 26.0 * s, base - 2.0 * s), (x + 26.0 * s, base - 0.6 * s), (x + 8.0 * s, base - 6.0 * s)], col);
    // Neck rising to the left, and a small head.
    poly(p, &[(x - 9.0 * s, base - 9.0 * s), (x - 16.0 * s, base - 22.0 * s), (x - 14.0 * s, base - 22.5 * s), (x - 6.0 * s, base - 10.0 * s)], col);
    p.contours(&[e(x - 15.5 * s, base - 23.0 * s, 2.6 * s, 1.8 * s)], rect(0.0, 0.0, 0.0, 0.0), col);
}

/// A dinosaur world at dusk: a red sky and low sun, ranges of hazy hills, volcanoes (one erupting with an ash plume), the silhouettes of
/// sauropods grazing and pterosaurs overhead, and a dense jungle of tree ferns and cycads along the foot. The moving dinosaurs are added
/// by the stage.
fn dino(p: &Painter) {
    let a = p.area();
    let base = a.h;
    p.fill_gradient(a, 0.0, &[(0.0, rgb(0x5a2016)), (0.5, rgb(0xb0441e)), (1.0, rgb(0xf4a84a))], false);
    let (sx, sy) = (a.w * 0.7, base - a.h * 0.46);
    p.circle(sx, sy, 15.0, rgb(0xffd98a).alpha(0.3));
    p.circle(sx, sy, 8.5, rgb(0xffeab0));
    let mut rng = Rng(0xd1_0a);
    // Two ranges of hazy hills, the far one paler.
    for (col, amp, yb) in [(rgb(0x8a3a24).alpha(0.5), 5.0f32, 0.42f32), (rgb(0x5a2418).alpha(0.8), 9.0, 0.26)] {
        let y0 = base - a.h * yb;
        let mut pts: Vec<(f32, f32)> = (0..=(a.w / 7.0) as usize).map(|i| (i as f32 * 7.0, y0 - amp * ((i as f32 * 0.06).sin() * 0.6 + (i as f32 * 0.17).sin() * 0.4 + 1.0) / 2.0)).collect();
        pts.push((a.w, base));
        pts.push((0.0, base));
        poly(p, &pts, col);
    }
    // Volcanoes: the widest one erupts.
    let vs = volcanoes(a.w);
    let big = vs.iter().cloned().fold(0.0f32, f32::max);
    for (i, x) in vs.iter().enumerate() {
        let w = 22.0 + (i % 3) as f32 * 6.0;
        volcano(p, &mut rng, *x, base, w, 26.0 + (i % 2) as f32 * 8.0, (*x - big).abs() < 1.0);
    }
    // Pterosaurs far off: small open Vs.
    for _ in 0..(a.w / 180.0) as usize + 1 {
        let (x, y) = (rng.between(0.0, a.w), rng.between(3.0, a.h * 0.4));
        p.fill_gradient(rect(x - 3.5, y, 3.5, 0.7), 0.0, &[(0.0, rgb(0x2a1810).alpha(0.0)), (1.0, rgb(0x2a1810).alpha(0.7))], true);
        p.fill_gradient(rect(x, y, 3.5, 0.7), 0.0, &[(0.0, rgb(0x2a1810).alpha(0.7)), (1.0, rgb(0x2a1810).alpha(0.0))], true);
    }
    // Sauropods grazing in the mid-ground.
    if a.w > 180.0 {
        sauropod(p, a.w * 0.26, base - 1.0, 0.8, rgb(0x2a1710).alpha(0.85));
    }
    if a.w > 90.0 {
        sauropod(p, a.w * 0.56, base - 1.0, 1.0, rgb(0x20120c));
    }
    // The jungle along the foot: cycads and tree ferns, close together, dark against the fire.
    let mut x = 4.0;
    let mut n = 0;
    while x < a.w - 4.0 {
        match n % 3 {
            0 => treefern(p, x, base, rng.between(18.0, 28.0), rgb(0x173a20), rgb(0x2f7d3f)),
            1 => cycad(p, x, base, rng.between(10.0, 16.0), rgb(0x1c4426)),
            _ => {
                for k in -3..=3 {
                    frond(p, x, base, x + k as f32 * 2.2, base - rng.between(6.0, 11.0), 1.2, rgb(0x214d2a));
                }
            }
        }
        x += rng.between(10.0, 20.0);
        n += 1;
    }
    p.fill(rect(0.0, base - 1.4, a.w, 1.4), 0.0, rgb(0x10220f));
}

/// The scene of a place over the whole width.
pub fn scene(p: &Painter, place: Place) {
    let a = p.area();
    let base = a.h;
    let mut rng = Rng(0x9ace_0001);
    match place {
        Place::Hanoi => crate::hanoi::scene(p),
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
        Place::Cyberpunk => cyber(p),
        Place::Space => space(p),
        Place::Empire => {
            haze(p, rgb(0xf3c58a), rgb(0xf3a76a).alpha(0.3));
            let hills: Vec<(f32, f32)> = (0..=(a.w / 8.0) as usize).map(|i| (i as f32 * 8.0, base - 9.0 - 6.0 * ((i as f32 * 0.07).sin() * 0.6 + (i as f32 * 0.19).sin() * 0.4 + 1.0) / 2.0)).collect();
            let mut pts = hills;
            pts.push((a.w, base));
            pts.push((0.0, base));
            poly(p, &pts, rgb(0x8a7a5a).alpha(0.85));
            for x in castles(a.w) {
                let stone = rgb(0x8f8a82);
                p.fill(rect(x - 10.0, base - 20.0, 20.0, 20.0), 0.0, stone);
                for i in 0..5 {
                    p.fill(rect(x - 10.0 + i as f32 * 4.4, base - 23.0, 2.6, 3.0), 0.0, stone);
                }
                p.fill(rect(x - 3.0, base - 9.0, 6.0, 9.0), 3.0, rgb(0x2a2418));
                for dx in [-17.0, 17.0] {
                    p.fill(rect(x + dx - 3.5, base - 26.0, 7.0, 26.0), 0.0, rgb(0x9d978d));
                    poly(p, &[(x + dx - 5.0, base - 26.0), (x + dx + 5.0, base - 26.0), (x + dx, base - 36.0)], rgb(0xb0332a));
                    p.fill(rect(x + dx - 0.2, base - 41.0, 0.5, 5.0), 0.0, rgb(0x3a3a3a));
                    poly(p, &[(x + dx + 0.3, base - 41.0), (x + dx + 4.5, base - 39.5), (x + dx + 0.3, base - 38.0)], rgb(0x2a4fb8));
                }
                // Tents beside the walls.
                for (dx, col) in [(36.0, 0xd9d2b8), (46.0, 0xb0332a), (56.0, 0xd9d2b8)] {
                    poly(p, &[(x + dx - 5.0, base), (x + dx + 5.0, base), (x + dx, base - 8.0)], rgb(col));
                }
            }
        }
        Place::Dino => dino(p),
        Place::LacLong => {
            haze(p, rgb(0xcdeef0), rgb(0x9fd8e0).alpha(0.35));
            islands(p, a.w, base, 0x2a11, rgb(0x7fb2b6).alpha(0.7), rgb(0x3f7f86));
            for x0 in dragons(a.w) {
                sea_dragon(p, x0, base);
                // The pouch of a hundred eggs.
                let ex = x0 + 330.0;
                p.circle(ex, base - 8.0, 7.5, rgb(0xf4b6c2));
                let mut eggs = Rng(0xe995);
                for _ in 0..22 {
                    p.circle(ex + eggs.between(-5.5, 5.5), base - 8.0 + eggs.between(-5.0, 5.0), 1.2, rgb(0xfff4ec));
                }
            }
        }
        Place::TrongDong => {
            haze(p, rgb(0xe8c777), rgb(0xd4a24a).alpha(0.3));
            for x in drums(a.w) {
                drum_sun(p, x, base);
                for dx in [-88.0, 88.0] {
                    stilt_house(p, x + dx, base);
                }
            }
        }
        Place::ThanhGiong => {
            haze(p, rgb(0xcfe6b8), rgb(0xa8cf86).alpha(0.3));
            for x in castles(a.w) {
                // A hut with a thatched roof, behind the bamboo.
                p.fill(rect(x - 8.0, base - 7.0, 16.0, 7.0), 0.0, rgb(0xb08a5a));
                poly(p, &[(x - 11.0, base - 6.0), (x + 11.0, base - 6.0), (x, base - 16.0)], rgb(0x8a6a2a));
            }
            let mut x = 6.0;
            while x < a.w {
                let h = rng.between(18.0, 36.0);
                p.fill(rect(x, base - h, 1.5, h), 0.0, rgb(0x4f8f3a));
                for k in 1..4 {
                    p.fill(rect(x - 0.3, base - h * k as f32 / 4.0, 2.1, 0.6), 0.0, rgb(0x2f6f2a));
                }
                poly(p, &[(x + 0.7, base - h), (x + 7.0, base - h - 1.0), (x + 0.7, base - h + 1.8)], rgb(0x5fae4a));
                poly(p, &[(x + 0.7, base - h * 0.7), (x - 5.0, base - h * 0.7 - 1.0), (x + 0.7, base - h * 0.7 + 1.6)], rgb(0x5fae4a));
                x += rng.between(7.0, 14.0);
            }
        }
        Place::AuLac => {
            haze(p, rgb(0xe9d8b0), rgb(0xd8b878).alpha(0.3));
            for x in castles(a.w) {
                // The citadel of Co Loa: rampart inside rampart, with a watchtower on the highest.
                for (w, h, c) in [(76.0, 8.0, 0x8a6a3a), (54.0, 16.0, 0x7a5a2a), (32.0, 24.0, 0x6a4a1a)] {
                    poly(p, &[(x - w / 2.0, base), (x + w / 2.0, base), (x + w / 2.0 - 4.0, base - h), (x - w / 2.0 + 4.0, base - h)], rgb(c));
                }
                p.fill(rect(x - 4.0, base - 33.0, 8.0, 9.0), 0.0, rgb(0x5a3a22));
                poly(p, &[(x - 6.0, base - 33.0), (x + 6.0, base - 33.0), (x, base - 39.0)], rgb(0xb5442f));
            }
        }
        Place::HaiBaTrung => {
            haze(p, rgb(0xf0b0a8), rgb(0xe08a7a).alpha(0.3));
            let mut pts: Vec<(f32, f32)> =
                (0..=(a.w / 8.0) as usize).map(|i| (i as f32 * 8.0, base - 10.0 - 8.0 * ((i as f32 * 0.06).sin() * 0.6 + (i as f32 * 0.17).sin() * 0.4 + 1.0) / 2.0)).collect();
            pts.push((a.w, base));
            pts.push((0.0, base));
            poly(p, &pts, rgb(0x8a5a7a).alpha(0.8));
            let (mut x, mut k) = (70.0, 0);
            while x < a.w {
                p.fill(rect(x - 0.3, base - 30.0, 0.7, 30.0), 0.0, rgb(0x4a3a2a));
                poly(p, &[(x + 0.4, base - 30.0), (x + 11.0, base - 28.0 + (k % 2) as f32), (x + 0.4, base - 24.0)], rgb(0xc0392b));
                if k % 3 == 2 {
                    // A bronze drum on its stand.
                    p.fill(rect(x + 20.0, base - 8.0, 8.0, 8.0), 2.0, rgb(0xb08a3a));
                    p.fill(rect(x + 20.0, base - 8.0, 8.0, 1.2), 0.0, rgb(0x6a4a1c));
                }
                x += 85.0;
                k += 1;
            }
        }
        Place::BachDang => {
            haze(p, rgb(0xb8c8d0), rgb(0x8aa0ac).alpha(0.4));
            islands(p, a.w, base, 0x3b21, rgb(0x8aa0ac).alpha(0.7), rgb(0x586e7a));
            // The stakes in the riverbed, with their points just out of the water.
            let mut x = 0.0;
            while x < a.w {
                let h = rng.between(5.0, 9.0);
                poly(p, &[(x, base), (x + 1.8, base), (x + 0.9, base - h)], rgb(0x4a3828));
                x += rng.between(3.0, 6.0);
            }
        }
        Place::ThangLong => {
            haze(p, rgb(0xf6d8a0), rgb(0xf0c070).alpha(0.3));
            for x in castles(a.w) {
                // The One Pillar Pagoda in its pond of lotus, and a pavilion of storeys beside it.
                p.fill(rect(x - 2.5, base - 12.0, 5.0, 12.0), 0.0, rgb(0x6b3a2a));
                p.fill(rect(x - 10.0, base - 19.0, 20.0, 8.0), 0.0, rgb(0x8a4a2a));
                poly(p, &[(x - 13.0, base - 18.0), (x + 13.0, base - 18.0), (x + 7.0, base - 25.0), (x - 7.0, base - 25.0)], rgb(0xc0392b));
                for dx in [-24.0, 22.0, 30.0] {
                    p.circle(x + dx, base - 2.0, 2.5, rgb(0xf08fb0));
                }
                tiers(p, x + 110.0, base, rgb(0xb5442f), rgb(0xd9a52a));
            }
        }
        Place::ChamPa => {
            haze(p, rgb(0xffd0a0), rgb(0xf0a070).alpha(0.3));
            for x in castles(a.w) {
                // A tower of red brick that narrows in steps to a point.
                for (w, y, h) in [(16.0, 0.0, 10.0), (13.0, 10.0, 8.0), (10.0, 18.0, 7.0), (7.0, 25.0, 6.0)] {
                    p.fill(rect(x - w / 2.0, base - y - h, w, h), 0.0, rgb(0xb5532f));
                    poly(p, &[(x - w / 2.0 - 1.0, base - y - h + 1.0), (x + w / 2.0 + 1.0, base - y - h + 1.0), (x, base - y - h - 2.5)], rgb(0x8a3a22));
                }
                poly(p, &[(x - 3.0, base - 31.0), (x + 3.0, base - 31.0), (x, base - 40.0)], rgb(0x8a3a22));
                p.fill(rect(x - 1.8, base - 7.0, 3.6, 7.0), 3.0, rgb(0x3a1a10));
                for dx in [-26.0, 24.0, 34.0] {
                    palm(p, x + dx, base);
                }
            }
        }
        Place::QuangTrung => {
            haze(p, rgb(0xf0a070), rgb(0xe0603a).alpha(0.35));
            for x in castles(a.w) {
                // A fort of stakes with a tower at each end, flags and fire.
                let mut sx = x - 40.0;
                while sx < x + 40.0 {
                    poly(p, &[(sx, base), (sx + 2.4, base), (sx + 1.2, base - 15.0)], rgb(0x4a3020));
                    sx += 2.8;
                }
                for dx in [-44.0, 44.0] {
                    p.fill(rect(x + dx - 4.0, base - 26.0, 8.0, 26.0), 0.0, rgb(0x5a3a22));
                    poly(p, &[(x + dx - 6.0, base - 26.0), (x + dx + 6.0, base - 26.0), (x + dx, base - 32.0)], rgb(0x3a2418));
                    p.fill(rect(x + dx - 0.2, base - 40.0, 0.5, 8.0), 0.0, rgb(0x3a3a3a));
                    poly(p, &[(x + dx + 0.3, base - 40.0), (x + dx + 6.0, base - 38.5), (x + dx + 0.3, base - 36.5)], rgb(0xc0392b));
                    poly(p, &[(x + dx - 3.0, base - 26.0), (x + dx - 1.0, base - 31.0), (x + dx, base - 28.0), (x + dx + 1.5, base - 33.0), (x + dx + 3.0, base - 26.0)], rgb(0xff8a2a));
                    p.circle(x + dx + 2.0, base - 37.0, 4.0, rgb(0x5a5a62).alpha(0.4));
                }
            }
        }
        Place::TrieuNguyen => {
            haze(p, rgb(0xffe6a0), rgb(0xf0c860).alpha(0.3));
            for x in castles(a.w) {
                // The Thai Hoa palace: red columns, two roofs of yellow tile, and mandarins in a row before it.
                p.fill(rect(x - 32.0, base - 3.0, 64.0, 3.0), 0.0, rgb(0xb8b2a6));
                for i in 0..9 {
                    p.fill(rect(x - 28.0 + i as f32 * 7.0, base - 14.0, 1.6, 11.0), 0.0, rgb(0xb02a2a));
                }
                p.fill(rect(x - 30.0, base - 15.0, 60.0, 1.4), 0.0, rgb(0x7a1a1a));
                poly(p, &[(x - 38.0, base - 14.0), (x + 38.0, base - 14.0), (x + 30.0, base - 20.0), (x - 30.0, base - 20.0)], rgb(0xe0b030));
                poly(p, &[(x - 27.0, base - 20.0), (x + 27.0, base - 20.0), (x + 19.0, base - 27.0), (x - 19.0, base - 27.0)], rgb(0xd9a52a));
                p.fill(rect(x - 19.0, base - 28.0, 38.0, 1.2), 0.0, rgb(0xb08a1a));
                for dx in [-19.0, 19.0] {
                    p.circle(x + dx, base - 29.0, 1.6, rgb(0xe0b030));
                }
                for i in 0..11 {
                    let mx = x - 25.0 + i as f32 * 5.0;
                    poly(p, &[(mx - 1.4, base), (mx + 1.4, base), (mx + 0.8, base - 5.0), (mx - 0.8, base - 5.0)], rgb(if i % 2 == 0 { 0x6a3a9a } else { 0x2a4fb8 }));
                    p.circle(mx, base - 6.2, 1.0, rgb(0xf0c8a0));
                }
                for dx in [-46.0, 46.0] {
                    p.fill(rect(x + dx - 0.25, base - 30.0, 0.5, 30.0), 0.0, rgb(0x4a3a2a));
                    poly(p, &[(x + dx + 0.3, base - 30.0), (x + dx + 8.0, base - 28.0), (x + dx + 0.3, base - 25.0)], rgb(0xc0392b));
                }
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
    matches!(place, Place::London | Place::Cyberpunk)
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
    /// How far above the street it goes, in units: nothing, or high up for what flies.
    pub height: f32,
    pub draw: fn(&Painter, bool),
}

const fn on_ground(size: (f32, f32), speed: f32, spacing: f32, draw: fn(&Painter, bool)) -> Vehicle {
    Vehicle { size, speed, spacing, height: 0.0, draw }
}

const fn flying(size: (f32, f32), speed: f32, spacing: f32, height: f32, draw: fn(&Painter, bool)) -> Vehicle {
    Vehicle { size, speed, spacing, height, draw }
}

/// What passes in front of a place: one or more kinds, each at its own height and speed.
pub fn vehicles(place: Place) -> Vec<Vehicle> {
    match place {
        // The illustrated waterfront is not a continuous road for procedural vehicles.
        Place::Hanoi => vec![],
        Place::Saigon => vec![on_ground((14.0, 11.0), 30.0, 360.0, moto)],
        Place::HoiAn => vec![on_ground((22.0, 7.0), 8.0, 600.0, sampan)],
        Place::HaLong => vec![on_ground((24.0, 22.0), 6.0, 1100.0, junk)],
        Place::Paris => vec![on_ground((20.0, 8.0), 24.0, 700.0, |p, f| car(p, f, rgb(0xe8dcc0)))],
        Place::London => vec![on_ground((30.0, 17.0), 28.0, 900.0, bus)],
        Place::Tokyo => vec![on_ground((110.0, 9.0), 90.0, 1800.0, bullet)],
        Place::NewYork => vec![on_ground((20.0, 8.0), 32.0, 520.0, |p, f| car(p, f, rgb(0xf2c230)))],
        Place::LacLong => vec![on_ground((22.0, 7.0), 8.0, 600.0, sampan)],
        Place::TrongDong => vec![on_ground((40.0, 12.0), 14.0, 700.0, war_boat), flying((22.0, 14.0), 30.0, 900.0, 20.0, lac_bird)],
        Place::ThanhGiong => vec![on_ground((36.0, 22.0), 46.0, 800.0, fire_horse)],
        Place::AuLac => vec![on_ground((20.0, 9.0), 6.0, 900.0, turtle), flying((18.0, 2.0), 120.0, 800.0, 14.0, streak)],
        Place::HaiBaTrung => vec![on_ground((34.0, 24.0), 16.0, 700.0, |p, f| elephant(p, f, rgb(0xc0392b)))],
        Place::BachDang => vec![on_ground((30.0, 22.0), 8.0, 900.0, burning_ship), on_ground((18.0, 6.0), 20.0, 500.0, light_boat)],
        Place::ThangLong => vec![flying((64.0, 16.0), 18.0, 1400.0, 18.0, golden_dragon)],
        Place::ChamPa => vec![on_ground((8.0, 16.0), 10.0, 400.0, dancer)],
        Place::QuangTrung => vec![on_ground((34.0, 24.0), 18.0, 800.0, |p, f| elephant(p, f, rgb(0xb02a2a))), on_ground((30.0, 14.0), 20.0, 600.0, |p, f| procession(p, f, rgb(0x2a4fb8), true))],
        Place::TrieuNguyen => vec![on_ground((30.0, 14.0), 8.0, 500.0, |p, f| procession(p, f, rgb(0x6a3a9a), false)), on_ground((34.0, 24.0), 6.0, 1200.0, |p, f| elephant(p, f, rgb(0xd9a52a)))],
        Place::Cyberpunk => vec![flying((24.0, 7.0), 40.0, 700.0, 8.0, |p, f| hovercar(p, f, rgb(0x4fd6ff))), flying((24.0, 7.0), 70.0, 1100.0, 20.0, |p, f| hovercar(p, f, rgb(0xff4fa0)))],
        Place::Space => vec![flying((26.0, 8.0), 36.0, 1200.0, 12.0, rocket), flying((18.0, 2.0), 160.0, 800.0, 26.0, streak)],
        Place::Empire => vec![on_ground((18.0, 14.0), 26.0, 650.0, knight), on_ground((16.0, 12.0), 10.0, 1200.0, catapult)],
        Place::Dino => vec![on_ground((26.0, 16.0), 14.0, 900.0, trex), on_ground((40.0, 20.0), 8.0, 1400.0, bronto), flying((22.0, 9.0), 42.0, 1000.0, 20.0, ptero)],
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
        Place::Cyberpunk => windows(width, 0xc4b3, 12.0, 34.0, &[0x4fd6ff, 0xff4fa0, 0xffe14f, 0x9a4fff]),
        Place::Space => {
            // Stars, each in its place and of its own colour.
            let mut rng = Rng(0x57a2);
            (0..((width / 18.0) as usize).min(70)).map(|_| (rng.between(0.0, width), rng.between(2.0, 30.0), rgb([0xffffff, 0xbcd0ff, 0xfff1c9][(rng.next() * 3.0) as usize % 3]))).collect()
        }
        Place::Empire => castles(width).into_iter().flat_map(|x| [(x - 6.0, SCENE - 11.0, rgb(0xffb347)), (x + 6.0, SCENE - 11.0, rgb(0xffb347)), (x - 17.0, SCENE - 20.0, rgb(0xffd98a))]).collect(),
        Place::Dino => volcanoes(width).into_iter().flat_map(|x| [(x - 1.0, SCENE - 29.0, rgb(0xff6a2a)), (x + 2.0, SCENE - 30.0, rgb(0xffb347))]).collect(),
        Place::LacLong => dragons(width).into_iter().flat_map(|x| [(-3.0, -3.0), (2.0, -1.0), (0.0, 2.0), (3.0, -4.0)].map(|(dx, dy)| (x + 330.0 + dx, SCENE - 8.0 + dy, rgb(0xffe9a8)))).collect(),
        Place::AuLac => castles(width).into_iter().map(|x| (x, SCENE - 34.0, rgb(0xffb347))).collect(),
        Place::QuangTrung => castles(width).into_iter().flat_map(|x| [-44.0, 44.0].map(|dx| (x + dx, SCENE - 30.0, rgb(0xffb347)))).collect(),
        Place::TrieuNguyen => castles(width).into_iter().flat_map(|x| [-30.0, 30.0].map(|dx| (x + dx, SCENE - 13.0, rgb(0xff5a4a)))).collect(),
        Place::Hanoi => vec![],
        Place::HaLong | Place::London | Place::TrongDong | Place::ThanhGiong | Place::HaiBaTrung | Place::BachDang | Place::ThangLong | Place::ChamPa => vec![],
    }
}

/// Where the castles stand, in units from the left.
pub fn castles(width: f32) -> Vec<f32> {
    (0..).map(|i| 130.0 + i as f32 * 520.0).take_while(|x| *x < width - 70.0).collect()
}

/// Where the volcanoes stand, in units from the left.
pub fn volcanoes(width: f32) -> Vec<f32> {
    (0..).map(|i| 140.0 + i as f32 * 600.0).take_while(|x| *x < width - 90.0).collect()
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

// ----- history ------------------------------------------------------------------------------------------------

/// Islands of limestone along the horizon, in two layers.
fn islands(p: &Painter, width: f32, base: f32, seed: u32, far: Color, near: Color) {
    for (s, col, lo, hi) in [(seed, far, 8.0, 20.0), (seed + 0x100, near, 6.0, 15.0)] {
        let mut rng = Rng(s);
        let mut x = rng.between(0.0, 60.0);
        while x < width {
            let (w, h) = (rng.between(30.0, 70.0), rng.between(lo, hi));
            let mut pts: Vec<(f32, f32)> = (0..=12).map(|i| (x + w * i as f32 / 12.0, base - h * (std::f32::consts::PI * i as f32 / 12.0).sin().powf(0.7))).collect();
            pts.push((x + w, base));
            pts.push((x, base));
            poly(p, &pts, col);
            x += w * rng.between(0.5, 1.3);
        }
    }
}

/// Where the sea dragons begin, in units from the left; the pouch of eggs lies 330 units further on.
pub fn dragons(width: f32) -> Vec<f32> {
    (0..).map(|i| 60.0 + i as f32 * 700.0).take_while(|x| *x < width - 380.0).collect()
}

/// Where the bronze drums stand, in units from the left.
pub fn drums(width: f32) -> Vec<f32> {
    (0..).map(|i| 150.0 + i as f32 * 520.0).take_while(|x| *x < width - 60.0).collect()
}

/// The dragon of the sea: a chain of scales that rises and dips, a head with horns, and spikes along its back.
fn sea_dragon(p: &Painter, x0: f32, base: f32) {
    let y = |x: f32| base - 11.0 - 7.0 * ((x - x0) * 0.05).sin();
    let mut x = x0;
    while x < x0 + 220.0 {
        let r = 3.0 + 1.4 * ((x - x0) * 0.05).sin().abs();
        p.circle(x, y(x), r, rgb(0x2f9a8a));
        p.circle(x, y(x) + 1.2, r * 0.55, rgb(0xcdeccb));
        if ((x - x0) / 4.5) as i32 % 2 == 0 {
            poly(p, &[(x - 1.0, y(x) - r), (x + 1.0, y(x) - r), (x, y(x) - r - 2.4)], rgb(0x1f6f66));
        }
        x += 4.5;
    }
    let hx = x0 + 224.0;
    p.circle(hx, y(hx), 5.0, rgb(0x2f9a8a));
    poly(p, &[(hx + 1.0, y(hx) - 4.0), (hx + 6.0, y(hx) - 10.0), (hx + 3.0, y(hx) - 3.0)], rgb(0xf2c230));
    poly(p, &[(hx - 1.0, y(hx) - 4.0), (hx - 5.0, y(hx) - 9.0), (hx - 2.0, y(hx) - 3.0)], rgb(0xf2c230));
    p.circle(hx + 1.5, y(hx) - 1.0, 0.9, Color::WHITE);
}

/// Half of a bronze drum: rings around a star, and rays.
fn drum_sun(p: &Painter, x: f32, base: f32) {
    let (light, dark) = (rgb(0xb08a3a), rgb(0x6a4a1c));
    for (r, c) in [(37.0, dark), (34.0, light), (30.0, dark), (26.0, light), (20.0, dark), (15.0, light), (9.0, dark)] {
        p.circle(x, base, r, c);
    }
    for i in 0..14 {
        let t = (i as f32 + 0.5) / 14.0 * std::f32::consts::PI;
        let (sn, cs) = t.sin_cos();
        poly(p, &[(x - cs * 9.0 - 1.0, base - sn * 9.0), (x - cs * 14.0, base - sn * 14.0), (x - cs * 9.0 + 1.0, base - sn * 9.0)], light);
    }
}

/// A house on stilts with a roof curved like a boat.
fn stilt_house(p: &Painter, x: f32, base: f32) {
    for dx in [-9.0, -3.0, 3.0, 9.0] {
        p.fill(rect(x + dx - 0.7, base - 9.0, 1.4, 9.0), 0.0, rgb(0x4a3216));
    }
    p.fill(rect(x - 12.0, base - 14.0, 24.0, 5.0), 0.0, rgb(0x6a4a22));
    poly(p, &[(x - 20.0, base - 21.0), (x - 14.0, base - 15.0), (x + 14.0, base - 15.0), (x + 20.0, base - 21.0), (x + 12.0, base - 18.0), (x - 12.0, base - 18.0)], rgb(0x8a5a22));
}

/// A palm with its fronds.
fn palm(p: &Painter, x: f32, base: f32) {
    p.fill(rect(x - 0.7, base - 12.0, 1.4, 12.0), 0.0, rgb(0x5a3a22));
    for lean in [-7.0, -3.5, 0.0, 3.5, 7.0] {
        poly(p, &[(x, base - 12.0), (x + lean, base - 13.0 + lean.abs() * 0.5), (x + lean * 1.3, base - 10.0 + lean.abs() * 0.4), (x, base - 11.0)], rgb(0x2f7d4f));
    }
}

/// A war elephant with a howdah, a rider and a banner, 34×24, looking to the right.
pub fn elephant(p: &Painter, flip: bool, banner: Color) {
    let w = p.area().w;
    let grey = rgb(0x8a8a90);
    poly(p, &turned(&[(6.0, 8.0), (26.0, 7.0), (30.0, 12.0), (28.0, 18.0), (6.0, 18.0), (3.0, 12.0)], w, flip), grey);
    poly(p, &turned(&[(26.0, 7.0), (32.0, 8.0), (33.0, 14.0), (29.0, 14.0)], w, flip), grey);
    poly(p, &turned(&[(31.0, 12.0), (34.0, 17.0), (33.0, 22.0), (31.0, 22.0), (31.0, 17.0), (29.0, 14.0)], w, flip), grey.mix(Color::BLACK, 0.1));
    for x in [8.0, 13.0, 20.0, 25.0] {
        p.fill(box_at(w, flip, x, 17.0, 3.4, 7.0), 0.0, grey.mix(Color::BLACK, 0.2));
    }
    p.fill(box_at(w, flip, 12.0, 5.0, 10.0, 3.0), 0.8, banner);
    p.circle(if flip { w - 17.0 } else { 17.0 }, 3.2, 1.5, rgb(0xf0c8a0));
    p.fill(box_at(w, flip, 21.0, 0.0, 0.5, 5.0), 0.0, rgb(0x4a3a2a));
    poly(p, &turned(&[(21.5, 0.0), (26.0, 1.2), (21.5, 2.5)], w, flip), banner);
    p.circle(if flip { w - 28.0 } else { 28.0 }, 10.0, 0.6, Color::WHITE);
}

/// The iron horse of Giong, 36×22, at a gallop with a rider, and fire from its mouth.
pub fn fire_horse(p: &Painter, flip: bool) {
    let w = p.area().w;
    let iron = rgb(0x4a4a52);
    poly(p, &turned(&[(8.0, 9.0), (22.0, 8.0), (26.0, 12.0), (22.0, 15.0), (8.0, 15.0), (5.0, 12.0)], w, flip), iron);
    poly(p, &turned(&[(22.0, 8.0), (27.0, 2.0), (30.0, 3.0), (26.0, 9.0)], w, flip), iron);
    poly(p, &turned(&[(27.0, 2.0), (31.0, 1.0), (32.0, 4.0), (28.0, 4.5)], w, flip), iron);
    for leg in [
        [(21.0, 14.0), (27.0, 18.0), (25.0, 19.0), (19.0, 15.0)],
        [(19.0, 14.0), (23.0, 19.0), (22.0, 20.0), (17.0, 15.0)],
        [(9.0, 14.0), (4.0, 19.0), (6.0, 20.0), (11.0, 15.0)],
        [(11.0, 14.0), (8.0, 20.0), (10.0, 20.0), (13.0, 15.0)],
    ] {
        poly(p, &turned(&leg, w, flip), iron.mix(Color::BLACK, 0.2));
    }
    poly(p, &turned(&[(5.0, 10.0), (0.0, 12.0), (1.0, 14.0), (5.0, 12.0)], w, flip), iron);
    p.fill(box_at(w, flip, 13.0, 4.0, 3.0, 5.0), 0.8, rgb(0xb02a2a));
    p.circle(if flip { w - 14.5 } else { 14.5 }, 3.0, 1.3, rgb(0xc9ccd2));
    poly(p, &turned(&[(31.0, 2.0), (36.0, 0.5), (34.0, 3.0), (36.0, 4.5), (31.0, 4.0)], w, flip), rgb(0xff8a2a));
    poly(p, &turned(&[(31.5, 2.6), (34.0, 2.0), (33.0, 3.4), (31.5, 3.8)], w, flip), rgb(0xffd25a));
}

/// A golden dragon of the Ly, 64×16, in coils, with its head to the right.
pub fn golden_dragon(p: &Painter, flip: bool) {
    let w = p.area().w;
    let gold = rgb(0xe0a82a);
    let fx = |x: f32| if flip { w - x } else { x };
    for i in 0..14 {
        let (x, y) = (4.0 + i as f32 * 4.0, 8.0 + 4.0 * (i as f32 * 0.7).sin());
        p.circle(fx(x), y, 2.8 + i as f32 * 0.1, gold);
        p.circle(fx(x), y + 1.0, 1.2, rgb(0xfff0b0));
    }
    let hy = 8.0 + 4.0 * (14.0_f32 * 0.7).sin();
    p.circle(fx(59.0), hy, 4.0, gold);
    poly(p, &turned(&[(57.0, hy - 3.0), (54.0, hy - 8.0), (59.0, hy - 3.5)], w, flip), rgb(0xc0792a));
    poly(p, &turned(&[(61.0, hy - 3.0), (63.0, hy - 7.0), (63.0, hy - 2.0)], w, flip), rgb(0xc0792a));
    p.circle(fx(60.5), hy - 1.0, 0.8, Color::BLACK);
}

/// The Golden Turtle, 20×9, with a shell like a dome.
pub fn turtle(p: &Painter, flip: bool) {
    let w = p.area().w;
    let gold = rgb(0xe0b030);
    poly(p, &turned(&[(2.0, 8.0), (4.0, 3.0), (10.0, 1.0), (16.0, 3.0), (18.0, 8.0)], w, flip), gold);
    p.circle(if flip { w - 19.0 } else { 19.0 }, 6.0, 1.8, gold);
    for x in [5.0, 14.0] {
        p.fill(box_at(w, flip, x, 7.0, 2.0, 2.0), 0.0, gold.mix(Color::BLACK, 0.2));
    }
}

/// A war boat of the Dong Son drums, 40×12, with paddlers along it.
pub fn war_boat(p: &Painter, flip: bool) {
    let w = p.area().w;
    poly(p, &turned(&[(0.0, 5.0), (40.0, 5.0), (36.0, 11.0), (4.0, 11.0)], w, flip), rgb(0x5a3a22));
    for i in 0..6 {
        let x = 5.0 + i as f32 * 5.5;
        p.circle(if flip { w - x } else { x }, 2.6, 1.1, rgb(0xf0c8a0));
        p.fill(box_at(w, flip, x - 1.0, 3.6, 2.0, 3.0), 0.0, rgb(0xb02a2a));
        poly(p, &turned(&[(x, 6.0), (x + 1.0, 6.0), (x + 4.0, 11.0), (x + 3.0, 11.0)], w, flip), rgb(0x8a6a3a));
    }
}

/// A bird of the Lac, 22×14: a crane in flight, with long red legs.
pub fn lac_bird(p: &Painter, flip: bool) {
    let w = p.area().w;
    poly(p, &turned(&[(8.0, 5.0), (16.0, 5.0), (18.0, 7.0), (10.0, 8.0)], w, flip), Color::WHITE);
    poly(p, &turned(&[(16.0, 5.5), (20.0, 2.0), (21.0, 3.0), (17.5, 6.5)], w, flip), Color::WHITE);
    poly(p, &turned(&[(20.0, 2.0), (22.0, 2.5), (20.5, 3.2)], w, flip), rgb(0xf2c230));
    poly(p, &turned(&[(11.0, 5.0), (4.0, 0.5), (8.0, 5.0)], w, flip), rgb(0xe8eef4));
    for x in [9.0, 11.0] {
        p.fill(box_at(w, flip, x, 8.0, 0.5, 6.0), 0.0, rgb(0xc0392b));
    }
    p.circle(if flip { w - 20.0 } else { 20.0 }, 2.7, 0.4, Color::BLACK);
}

/// A ship of the invaders on fire, 30×22.
pub fn burning_ship(p: &Painter, flip: bool) {
    let w = p.area().w;
    poly(p, &turned(&[(1.0, 17.0), (29.0, 17.0), (26.0, 21.5), (4.0, 21.5)], w, flip), rgb(0x3b2a22));
    p.fill(box_at(w, flip, 14.0, 3.0, 0.7, 14.0), 0.0, rgb(0x3b2a22));
    poly(p, &turned(&[(14.7, 4.0), (25.0, 8.0), (23.0, 16.0), (14.7, 16.0)], w, flip), rgb(0x6a4a3a));
    poly(p, &turned(&[(15.0, 16.0), (17.0, 9.0), (19.0, 13.0), (21.0, 6.0), (23.0, 12.0), (25.0, 8.0), (26.0, 16.0)], w, flip), rgb(0xff6a2a));
    poly(p, &turned(&[(17.0, 16.0), (19.0, 11.0), (21.0, 15.0)], w, flip), rgb(0xffd25a));
    p.circle(if flip { w - 20.0 } else { 20.0 }, 3.0, 3.0, rgb(0x5a5a62).alpha(0.4));
}

/// A light boat with a warrior, 18×6.
pub fn light_boat(p: &Painter, flip: bool) {
    let w = p.area().w;
    poly(p, &turned(&[(0.0, 3.0), (18.0, 3.0), (15.0, 6.0), (3.0, 6.0)], w, flip), rgb(0x4a3a2a));
    p.circle(if flip { w - 9.0 } else { 9.0 }, 1.2, 1.0, rgb(0xf0c8a0));
    p.fill(box_at(w, flip, 8.0, 2.0, 2.0, 1.5), 0.0, rgb(0xb02a2a));
}

/// A dancer of Champa, 8×16, with a high headdress and a skirt.
pub fn dancer(p: &Painter, flip: bool) {
    let w = p.area().w;
    poly(p, &turned(&[(4.0, 0.0), (6.5, 3.0), (1.5, 3.0)], w, flip), rgb(0xe0b030));
    p.circle(if flip { w - 4.0 } else { 4.0 }, 4.4, 1.4, rgb(0xf0c8a0));
    poly(p, &turned(&[(2.5, 6.0), (5.5, 6.0), (8.0, 14.0), (0.0, 14.0)], w, flip), rgb(0xd9a52a));
    p.fill(rect(0.0, 6.2, w, 0.7), 0.0, rgb(0xf0c8a0));
    p.fill(box_at(w, flip, 2.8, 14.0, 2.4, 2.0), 0.0, rgb(0xf0c8a0));
}

/// A line of five people in robes, 30×14, with spears if `spears`.
pub fn procession(p: &Painter, flip: bool, robe: Color, spears: bool) {
    let w = p.area().w;
    for i in 0..5 {
        let x = 3.0 + i as f32 * 5.6;
        let fx = if flip { w - x } else { x };
        p.circle(fx, 3.0, 1.4, rgb(0xf0c8a0));
        poly(p, &turned(&[(x - 2.0, 13.0), (x + 2.0, 13.0), (x + 1.4, 5.0), (x - 1.4, 5.0)], w, flip), robe);
        if spears {
            p.fill(box_at(w, flip, x + 2.0, 0.0, 0.5, 14.0), 0.0, rgb(0x8a8a8a));
        }
    }
}

/// Points of a picture looking right, turned to look left when `flip`.
fn turned(pts: &[(f32, f32)], w: f32, flip: bool) -> Vec<(f32, f32)> {
    pts.iter().map(|&(x, y)| (if flip { w - x } else { x }, y)).collect()
}

/// A rectangle of a picture looking right, turned to look left when `flip`.
fn box_at(w: f32, flip: bool, x: f32, y: f32, bw: f32, bh: f32) -> smooth_core::Rect {
    rect(if flip { w - x - bw } else { x }, y, bw, bh)
}

/// A flying car, 24×7, with a canopy and a light under it.
pub fn hovercar(p: &Painter, flip: bool, col: Color) {
    let w = p.area().w;
    poly(p, &turned(&[(1.0, 4.5), (5.0, 2.5), (10.0, 1.0), (16.0, 1.0), (21.0, 3.0), (23.0, 4.5), (20.0, 5.2), (3.0, 5.2)], w, flip), rgb(0x2a2a44));
    poly(p, &turned(&[(9.0, 1.3), (15.0, 1.3), (18.0, 3.0), (8.0, 3.0)], w, flip), rgb(0xaef0ff).alpha(0.8));
    p.fill(box_at(w, flip, 2.0, 5.5, 20.0, 0.9), 0.0, col.alpha(0.9));
    p.fill(box_at(w, flip, 1.0, 6.3, 22.0, 0.7), 0.0, col.alpha(0.3));
    p.fill(box_at(w, flip, 21.0, 3.6, 2.0, 0.8), 0.0, col);
}

/// A rocket, 26×8, flying to the right with a flame behind it.
pub fn rocket(p: &Painter, flip: bool) {
    let w = p.area().w;
    poly(p, &turned(&[(6.0, 3.0), (0.0, 4.0), (6.0, 5.0)], w, flip), rgb(0xffb347));
    poly(p, &turned(&[(6.0, 3.4), (2.5, 4.0), (6.0, 4.6)], w, flip), rgb(0xfff1a8));
    p.fill(box_at(w, flip, 6.0, 2.0, 16.0, 4.0), 2.0, rgb(0xf4f4f8));
    poly(p, &turned(&[(22.0, 2.0), (26.0, 4.0), (22.0, 6.0)], w, flip), rgb(0xe04030));
    poly(p, &turned(&[(6.0, 2.0), (2.0, 0.0), (9.0, 2.0)], w, flip), rgb(0xe04030));
    poly(p, &turned(&[(6.0, 6.0), (2.0, 8.0), (9.0, 6.0)], w, flip), rgb(0xe04030));
    p.circle(if flip { w - 14.0 } else { 14.0 }, 4.0, 1.0, rgb(0x4fd6ff));
}

/// A shooting star: a streak that is bright at its head and fades behind.
pub fn streak(p: &Painter, flip: bool) {
    let a = p.area();
    p.fill_gradient(a, a.h / 2.0, &[(0.0, Color::WHITE.alpha(if flip { 0.95 } else { 0.0 })), (1.0, Color::WHITE.alpha(if flip { 0.0 } else { 0.95 }))], true);
}

/// A knight on a horse, 18×14, with a lance and a shield.
pub fn knight(p: &Painter, flip: bool) {
    let w = p.area().w;
    let horse = rgb(0x5a3a22);
    p.fill(box_at(w, flip, 4.0, 6.0, 10.0, 4.0), 1.5, horse);
    poly(p, &turned(&[(13.0, 6.0), (16.0, 2.0), (18.0, 3.0), (17.0, 6.0)], w, flip), horse);
    for x in [5.0, 7.5, 11.0, 13.0] {
        p.fill(box_at(w, flip, x, 9.0, 1.2, 5.0), 0.0, horse);
    }
    p.fill(box_at(w, flip, 8.0, 1.5, 3.0, 5.0), 0.8, rgb(0xb02a2a));
    p.circle(if flip { w - 9.5 } else { 9.5 }, 0.8, 1.3, rgb(0xc9ccd2));
    p.fill(box_at(w, flip, 10.0, 3.0, 8.0, 0.5), 0.0, rgb(0x8a8a8a));
    poly(p, &turned(&[(16.0, 2.2), (18.0, 3.2), (16.0, 3.4)], w, flip), rgb(0xb02a2a));
    p.circle(if flip { w - 7.5 } else { 7.5 }, 4.0, 1.6, rgb(0x2a4fb8));
}

/// A catapult on two wheels, 16×12, with its arm up.
pub fn catapult(p: &Painter, flip: bool) {
    let w = p.area().w;
    let wood = rgb(0x5a3a22);
    p.fill(box_at(w, flip, 1.0, 7.0, 13.0, 1.5), 0.0, wood);
    poly(p, &turned(&[(4.0, 7.0), (5.2, 7.0), (13.0, 1.0), (11.8, 0.4)], w, flip), wood);
    p.circle(if flip { w - 12.5 } else { 12.5 }, 1.0, 1.2, rgb(0x777777));
    for x in [3.0, 12.0] {
        p.circle(if flip { w - x } else { x }, 10.0, 2.0, rgb(0x3a2a1a));
        p.circle(if flip { w - x } else { x }, 10.0, 0.7, rgb(0x9a9a9a));
    }
}

/// A tyrannosaur, 26×16, looking to the right.
pub fn trex(p: &Painter, flip: bool) {
    let w = p.area().w;
    let col = rgb(0x4f7a3a);
    poly(p, &turned(&[(0.0, 9.0), (7.0, 5.0), (13.0, 4.0), (16.0, 5.0), (18.0, 2.0), (25.0, 1.0), (26.0, 4.0), (22.0, 5.5), (19.0, 6.5), (17.0, 10.0), (12.0, 11.0), (6.0, 11.0)], w, flip), col);
    for x in [9.0, 13.0] {
        p.fill(box_at(w, flip, x, 10.0, 2.4, 5.5), 0.0, col.mix(Color::BLACK, 0.15));
    }
    p.fill(box_at(w, flip, 18.0, 7.0, 2.0, 1.0), 0.0, col);
    p.circle(if flip { w - 22.5 } else { 22.5 }, 2.6, 0.7, Color::WHITE);
    for x in [20.0, 22.0, 24.0] {
        p.fill(box_at(w, flip, x, 4.6, 0.8, 1.0), 0.0, Color::WHITE.alpha(0.85));
    }
}

/// A long-necked dinosaur, 40×20, looking to the right.
pub fn bronto(p: &Painter, flip: bool) {
    let w = p.area().w;
    let col = rgb(0x6b8a4a);
    poly(p, &turned(&[(4.0, 10.0), (10.0, 7.0), (22.0, 7.0), (30.0, 9.0), (31.0, 12.0), (24.0, 14.0), (10.0, 14.0), (4.0, 12.0)], w, flip), col);
    poly(p, &turned(&[(26.0, 9.0), (32.0, 3.0), (35.0, 1.0), (36.0, 2.5), (34.0, 5.0), (30.0, 11.0)], w, flip), col);
    poly(p, &turned(&[(4.0, 10.0), (0.0, 13.0), (1.0, 14.0), (6.0, 12.0)], w, flip), col);
    p.circle(if flip { w - 36.5 } else { 36.5 }, 2.2, 1.6, col);
    for x in [9.0, 14.0, 21.0, 26.0] {
        p.fill(box_at(w, flip, x, 13.0, 3.0, 6.5), 0.0, col.mix(Color::BLACK, 0.18));
    }
}

/// A flying reptile, 22×9, with wings spread and a crest on its head.
pub fn ptero(p: &Painter, flip: bool) {
    let w = p.area().w;
    let col = rgb(0x7a5a6a);
    poly(p, &turned(&[(11.0, 4.0), (0.0, 0.0), (6.0, 4.0), (11.0, 6.0), (16.0, 4.0), (22.0, 0.0), (16.0, 3.0)], w, flip), col.mix(Color::BLACK, 0.12));
    poly(p, &turned(&[(8.0, 4.0), (14.0, 4.0), (18.0, 5.5), (14.0, 6.5), (8.0, 6.0)], w, flip), col);
    poly(p, &turned(&[(18.0, 5.5), (22.0, 5.0), (18.0, 4.0)], w, flip), col);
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
