//! The stage of a scene on the dock: the layers it is made of, the small things that move on it, and what it is fed with.
//!
//! The still parts are painted once (`skin`). What moves is started in the compositor, which runs it at the rate of the
//! screen on its own thread, so a stage that is alive costs the program nothing and one that is not costs nothing at all.
//! The stage hears about four things, and nothing else:
//! - the hour, which repaints the sky when it has moved by twenty minutes;
//! - the pointer, which the fish of a tank keep away from;
//! - whether music plays, which the equaliser of the speakers follows;
//! - whether it is `alive`: not while power is saved, not with animations off, not while the dock is hidden. Then everything
//!   stands where it was, at a place that was chosen for the picture.
//!
//! A stage lies in the layer of the band that is not clipped and is no part of the input window, so it never takes a click.
use crate::places;
use crate::skin::{self, Kind, Skin, SCENE};
use smooth_compose::glass::span;
use smooth_compose::{Gfx, Layer};
use smooth_core::color::{rgb, Color};
use smooth_core::Rect;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

fn v3(x: f32, y: f32) -> Vector3 {
    Vector3 { X: x, Y: y, Z: 0.0 }
}

/// The same numbers for the same stage; a repaint or a rebuild puts everything where it was.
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

/// One small thing that crosses the stage again and again, on a straight line.
struct Mover {
    holder: ContainerVisual,
    layer: Layer,
    /// Where the line begins and ends, along the way it goes, and where it lies across it. Pixels.
    from: f32,
    to: f32,
    across: f32,
    vertical: bool,
    secs: f32,
    /// Seconds before the first crossing begins, so that they do not all set out together.
    delay: f32,
    /// Where it stands when nothing moves, between `from` and `to`.
    rest: f32,
    size: (f32, f32),
    /// It keeps away from the pointer.
    shy: bool,
    /// It comes and goes while it crosses: how bright it gets at most.
    fade: Option<f32>,
    /// While it falls it swings from side to side by this much, in pixels.
    sway: f32,
    /// It moves in jumps of this many pixels, like pixel art, and not smoothly.
    steps: Option<f32>,
    scared: Cell<Option<Instant>>,
}

impl Mover {
    /// Where it is along its line `t` after the stage came alive, if it has set out.
    fn at(&self, t: Duration) -> Option<f32> {
        let t = t.as_secs_f32() - self.delay;
        (t >= 0.0).then_some(self.from + (t % self.secs) / self.secs * (self.to - self.from))
    }
    fn place(&self, along: f32) -> Result<()> {
        self.holder.SetOffset(if self.vertical { v3(self.across, along) } else { v3(along, self.across) })
    }
}

/// A bar of the equaliser.
struct Bar {
    layer: Layer,
    secs: f32,
    seed: u32,
}

pub struct Stage {
    gfx: Rc<Gfx>,
    kind: Kind,
    skin: Skin,
    scale: f32,
    /// The strip of the bar, in pixels of the screen.
    area: Rect,
    root: ContainerVisual,
    /// What does not move: the sky and the bank, or the glass of the tank.
    still: Option<Layer>,
    movers: Vec<Mover>,
    bars: Vec<Bar>,
    bucket: Cell<i32>,
    alive: Cell<bool>,
    playing: Cell<bool>,
    since: Cell<Instant>,
}

/// What a mover may have besides a line to cross.
#[derive(Default)]
struct Extra {
    /// Seconds for one crossing, if it is not left to the speed.
    period: Option<f32>,
    /// How bright it gets while it crosses.
    fade: Option<f32>,
    /// How far it swings to the sides while it falls, in pixels.
    sway: f32,
    /// The length of its jumps, in pixels, if it moves in jumps.
    steps: Option<f32>,
}

/// How to make one mover; sizes are in units of the interface, `along`, `across` and `speed` in pixels.
struct Spec {
    size: (f32, f32),
    along: (f32, f32),
    across: f32,
    speed: f32,
    rest: f32,
    shy: bool,
    vertical: bool,
}

impl Stage {
    /// `area`: the strip of the bar in pixels. `hour`: of the day, as a fraction.
    pub fn new(gfx: &Rc<Gfx>, skin: Skin, area: Rect, scale: f32, hour: f32, accent: Color) -> Result<Stage> {
        let Some(kind) = skin.stage else { return Err(Error::from(windows::Win32::Foundation::E_INVALIDARG)) };
        let root = gfx.compositor.CreateContainerVisual()?;
        let units = |px: f32| px / scale;
        let top = area.y - (skin.scene_height() * scale).round() + 1.0;
        let mut s = Stage {
            gfx: gfx.clone(),
            kind,
            skin,
            scale,
            area,
            root,
            still: None,
            movers: vec![],
            bars: vec![],
            bucket: Cell::new(-1),
            alive: Cell::new(false),
            playing: Cell::new(false),
            since: Cell::new(Instant::now()),
        };
        let mut rng = Rng(0x7f4a_7c15);
        let (left, right) = (area.x, area.right());
        match kind {
            Kind::Riverside => {
                let sky = gfx.layer()?;
                sky.paint(units(area.w), SCENE, scale, |p| skin::riverside(p, &skin, hour))?;
                sky.visual.SetOffset(v3(area.x, top))?;
                s.root.Children()?.InsertAtTop(&sky.visual)?;
                s.bucket.set((hour * 3.0) as i32);
                s.still = Some(sky);
                // Clouds high up, a boat on the river.
                for i in 0..(units(area.w) / 700.0) as usize + 1 {
                    let w = rng.between(40.0, 60.0);
                    let speed = rng.between(5.0, 9.0) * scale;
                    let sp = Spec {
                        size: (w, w * 0.36),
                        along: (left - w * scale, right),
                        across: top + rng.between(1.0, 8.0) * scale,
                        speed,
                        rest: (i as f32 * 0.37 + 0.1) % 1.0,
                        shy: false,
                        vertical: false,
                    };
                    s.add(sp, &mut rng, |p| skin::cloud(p, 0.35))?;
                }
                for i in 0..(units(area.w) / 1100.0) as usize + 1 {
                    let sp = Spec {
                        size: (28.0, 14.0),
                        along: (left - 30.0 * scale, right),
                        across: area.y - 12.0 * scale,
                        speed: 7.0 * scale,
                        rest: (0.25 + i as f32 * 0.5) % 1.0,
                        shy: false,
                        vertical: false,
                    };
                    s.add(sp, &mut rng, |p| skin::boat(p))?;
                }
            }
            Kind::Aquarium => {
                let tank = gfx.layer()?;
                tank.paint(units(area.w), SCENE, scale, |p| skin::tank(p))?;
                tank.visual.SetOffset(v3(area.x, top))?;
                s.root.Children()?.InsertAtTop(&tank.visual)?;
                s.still = Some(tank);
                let n = ((units(area.w) / 240.0) as usize + 2).min(8);
                for i in 0..n {
                    let k = rng.between(0.8, 1.1);
                    let (w, h) = (34.0 * k, 23.0 * k);
                    let flip = i % 2 == 1;
                    let col = rgb(skin::FISH_COLOURS[i % skin::FISH_COLOURS.len()]);
                    let y = top + rng.between(3.0, SCENE - 4.0 - h) * scale;
                    let speed = rng.between(10.0, 22.0) * scale;
                    let along = if flip { (right + w * scale, left - w * scale) } else { (left - w * scale, right + w * scale) };
                    let sp = Spec { size: (w, h), along, across: y, speed, rest: (i as f32 + rng.next() * 0.5) / n as f32, shy: true, vertical: false };
                    s.add(sp, &mut rng, move |p| skin::fish(p, col, flip))?;
                }
                for i in 0..((units(area.w) / 260.0) as usize + 3).min(9) {
                    let x = left + rng.between(0.05, 0.95) * area.w;
                    let speed = rng.between(7.0, 13.0) * scale;
                    let sp = Spec { size: (5.0, 5.0), along: (area.y - 8.0 * scale, top + 2.0 * scale), across: x, speed, rest: (i as f32 * 0.29 + 0.2) % 1.0, shy: false, vertical: true };
                    s.add(sp, &mut rng, |p| skin::bubble(p))?;
                }
            }
            Kind::Dew => {
                s.still(top, |p| skin::dew(p))?;
                // Mist drifting slowly, and the dew catching the light here and there.
                for i in 0..(units(area.w) / 600.0) as usize + 1 {
                    let w = rng.between(80.0, 120.0);
                    let sp = Spec {
                        size: (w, w * 0.3),
                        along: (left - w * scale, right),
                        across: top + rng.between(4.0, 14.0) * scale,
                        speed: rng.between(3.0, 6.0) * scale,
                        rest: (i as f32 * 0.43 + 0.15) % 1.0,
                        shy: false,
                        vertical: false,
                    };
                    s.add(sp, &mut rng, |p| skin::cloud(p, 0.22))?;
                }
                for _ in 0..((units(area.w) / 70.0) as usize).min(24) {
                    let x = left + rng.between(0.02, 0.98) * area.w;
                    let y = area.y - rng.between(2.0, 12.0) * scale;
                    let sp = Spec { size: (4.0, 4.0), along: (x, x), across: y, speed: 1.0, rest: 0.0, shy: false, vertical: false };
                    let period = rng.between(2.5, 5.5);
                    s.add_with(sp, Extra { period: Some(period), fade: Some(1.0), ..Default::default() }, &mut rng, |p| skin::sparkle(p))?;
                }
            }
            Kind::Savanna => {
                s.still(top, |p| skin::savanna(p))?;
                for i in 0..((units(area.w) / 380.0) as usize + 1).min(6) {
                    let k = rng.between(1.0, 1.3);
                    let (w, h) = (28.0 * k, 16.0 * k);
                    let flip = i % 2 == 1;
                    let col = rgb(if i % 3 == 0 { 0x5a3d1a } else { 0x6b4a22 });
                    let along = if flip { (right + w * scale, left - w * scale) } else { (left - w * scale, right + w * scale) };
                    let sp = Spec { size: (w, h), along, across: area.y - (h - 2.0) * scale, speed: rng.between(6.0, 11.0) * scale, rest: (i as f32 * 0.31 + 0.1) % 1.0, shy: false, vertical: false };
                    s.add(sp, &mut rng, move |p| skin::gazelle(p, col, flip))?;
                }
            }
            Kind::Cafe => {
                s.still(top, |p| skin::cafe(p))?;
                // Steam rises from every cup, three wisps each, one after the other.
                for cup in skin::cups(units(area.w)) {
                    for _ in 0..3 {
                        let x = area.x + (cup + rng.between(-3.0, 3.0)) * scale - 3.0 * scale;
                        let sp = Spec { size: (6.0, 10.0), along: (top + 19.0 * scale, top - 6.0 * scale), across: x, speed: 1.0, rest: rng.next(), shy: false, vertical: true };
                        let period = rng.between(3.2, 4.8);
                        s.add_with(sp, Extra { period: Some(period), fade: Some(0.7), ..Default::default() }, &mut rng, |p| skin::steam(p))?;
                    }
                }
            }
            Kind::Tet => {
                s.still(top, |p| skin::tet(p))?;
                // Petals of peach (pink) and apricot (yellow mai) blossom fall from the top, swinging in the wind.
                for i in 0..((units(area.w) / 38.0) as usize).min(52) {
                    let col = match i % 5 {
                        0 => rgb(0xffe3ea),
                        1 | 2 => rgb(0xff9db8),
                        3 => rgb(0xffe88a),
                        _ => rgb(0xf3c21e),
                    };
                    let x = left + rng.between(0.02, 0.98) * area.w;
                    let sp = Spec { size: (4.0, 5.0), along: (top - 6.0 * scale, area.y - 4.0 * scale), across: x, speed: 1.0, rest: rng.next(), shy: false, vertical: true };
                    let extra = Extra { period: Some(rng.between(5.0, 9.5)), fade: Some(0.95), sway: rng.between(11.0, 16.0) * scale, ..Default::default() };
                    s.add_with(sp, extra, &mut rng, move |p| skin::petal(p, col))?;
                }
            }
            Kind::Sweater => {
                s.still(top, |p| skin::sweater(p))?;
                for _ in 0..((units(area.w) / 40.0) as usize).min(50) {
                    let x = left + rng.between(0.02, 0.98) * area.w;
                    let sp = Spec { size: (4.0, 4.0), along: (top - 6.0 * scale, area.y - 4.0 * scale), across: x, speed: 1.0, rest: rng.next(), shy: false, vertical: true };
                    let extra = Extra { period: Some(rng.between(6.0, 11.0)), fade: Some(0.9), sway: 8.0 * scale, ..Default::default() };
                    s.add_with(sp, extra, &mut rng, |p| skin::sparkle(p))?;
                }
                // The lights on the pines blink, each in its own time.
                for x in skin::pines(units(area.w)) {
                    for (i, (dx, up)) in skin::PINE_LIGHTS.into_iter().enumerate() {
                        let col = rgb([0xff5a5a, 0xffd25a, 0x7fc4ff][i]);
                        let (px, py) = (area.x + (x + dx - 2.5) * scale, top + (SCENE - 2.0 - up - 2.5) * scale);
                        let sp = Spec { size: (5.0, 5.0), along: (px, px), across: py, speed: 1.0, rest: 0.0, shy: false, vertical: false };
                        let extra = Extra { period: Some(rng.between(1.2, 2.6)), fade: Some(1.0), ..Default::default() };
                        s.add_with(sp, extra, &mut rng, move |p| skin::glow(p, col))?;
                    }
                }
            }
            Kind::OldTown => {
                s.still(top, |p| skin::old_town(p))?;
                // A motorbike goes down the street, one pixel at a time.
                let (w, h) = skin::art_size(skin::BIKE, scale);
                let jump = skin::pixel(scale) * scale;
                for i in 0..(units(area.w) / 900.0) as usize + 1 {
                    let sp = Spec {
                        size: (w, h),
                        along: (left - w * scale, right),
                        across: (area.y - h * scale).round(),
                        speed: 38.0 * scale,
                        rest: (0.2 + i as f32 * 0.45) % 1.0,
                        shy: false,
                        vertical: false,
                    };
                    s.add_with(sp, Extra { steps: Some(jump), ..Default::default() }, &mut rng, |p| skin::bike(p))?;
                }
            }
            Kind::RiceField => {
                s.still(top, |p| skin::rice(p))?;
                let jump = skin::pixel(scale) * scale;
                let step = Extra { steps: Some(jump), ..Default::default() };
                let ground = |h: f32| (area.y - h * scale).round();
                let (bw, bh) = skin::art_size(skin::BUFFALO, scale);
                let sp = Spec { size: (bw, bh), along: (left - bw * scale, right), across: ground(bh), speed: 12.0 * scale, rest: 0.3, shy: false, vertical: false };
                s.add_with(sp, Extra { steps: Some(jump), ..Default::default() }, &mut rng, |p| skin::buffalo(p))?;
                let (fw, fh) = skin::art_size(skin::FARMER, scale);
                let sp = Spec { size: (fw, fh), along: (left - fw * scale, right), across: ground(fh), speed: 9.0 * scale, rest: 0.6, shy: false, vertical: false };
                s.add_with(sp, Extra { steps: Some(jump), ..Default::default() }, &mut rng, |p| skin::farmer(p))?;
                // Egrets high over the fields, and a cloud.
                let (ew, eh) = skin::art_size(skin::EGRET, scale);
                for i in 0..(units(area.w) / 700.0) as usize + 1 {
                    let y = (top + rng.between(3.0, 16.0) * scale).round();
                    let sp = Spec { size: (ew, eh), along: (left - ew * scale, right), across: y, speed: 26.0 * scale, rest: (0.15 + i as f32 * 0.4) % 1.0, shy: false, vertical: false };
                    s.add_with(sp, Extra { steps: step.steps, ..Default::default() }, &mut rng, |p| skin::egret(p))?;
                }
                let (cw, ch) = skin::art_size(skin::PIXEL_CLOUD, scale);
                let sp = Spec { size: (cw, ch), along: (left - cw * scale, right), across: (top + 3.0 * scale).round(), speed: 6.0 * scale, rest: 0.45, shy: false, vertical: false };
                s.add_with(sp, step, &mut rng, |p| skin::pixel_cloud(p))?;
            }
            Kind::Place(place) => {
                s.still(top, |p| places::scene(p, place))?;
                // Whatever passes goes both ways, in turns.
                for (kind, v) in places::vehicles(place).into_iter().enumerate() {
                    let (w, h) = v.size;
                    for i in 0..((units(area.w) / v.spacing) as usize + 1).min(8) {
                        let flip = i % 2 == 1;
                        let along = if flip { (right + w * scale, left - w * scale) } else { (left - w * scale, right + w * scale) };
                        let draw = v.draw;
                        let across = area.y - (h - 1.0 + v.height) * scale;
                        let rest = ((i + kind * 3) as f32 * 0.37 + 0.12) % 1.0;
                        let sp = Spec { size: (w, h), along, across, speed: v.speed * scale, rest, shy: false, vertical: false };
                        s.add(sp, &mut rng, move |p| draw(p, flip))?;
                    }
                }
                if places::rainy(place) {
                    for _ in 0..((units(area.w) / 16.0) as usize).min(90) {
                        let x = left + rng.between(0.0, 1.0) * area.w;
                        let sp = Spec { size: (1.0, 8.0), along: (top - 8.0 * scale, area.y - 2.0 * scale), across: x, speed: 1.0, rest: rng.next(), shy: false, vertical: true };
                        let extra = Extra { period: Some(rng.between(0.55, 0.95)), ..Default::default() };
                        s.add_with(sp, extra, &mut rng, |p| places::rain(p))?;
                    }
                }
                for (x, y, col) in places::lights(place, units(area.w)).into_iter().take(70) {
                    let (px, py) = (area.x + (x - 2.0) * scale, top + (y - 2.0) * scale);
                    let sp = Spec { size: (4.0, 4.0), along: (px, px), across: py, speed: 1.0, rest: 0.0, shy: false, vertical: false };
                    let extra = Extra { period: Some(rng.between(1.4, 4.0)), fade: Some(1.0), ..Default::default() };
                    s.add_with(sp, extra, &mut rng, move |p| skin::glow(p, col))?;
                }
            }
            Kind::Train => {
                s.still(top, |p| skin::rail_scene(p))?;
                // One train, as long as the dock lets it be, crossing from end to end.
                let carriages = ((units(area.w) * 0.4 / 40.0) as usize).clamp(3, 14);
                let len = 34.0 + 40.0 * carriages as f32;
                let sp = Spec { size: (len, 18.0), along: (left - len * scale, right), across: area.y - 18.0 * scale, speed: 55.0 * scale, rest: 0.35, shy: false, vertical: false };
                s.add(sp, &mut rng, |p| skin::train(p))?;
            }
            Kind::Speakers => {
                // Five bars on each cone, standing on the same line.
                let cy = area.y + area.h / 2.0;
                for cx in [34.0 * scale + area.x, right - 34.0 * scale] {
                    for i in 0..5 {
                        let (w, h) = (3.0, 18.0);
                        let layer = gfx.layer()?;
                        layer.paint(w, h, scale, |p| skin::bar(p, accent))?;
                        let (wp, hp) = (w * scale, h * scale);
                        layer.visual.SetOffset(v3(cx + (i as f32 - 2.0) * 5.0 * scale - wp / 2.0, cy + 9.0 * scale - hp))?;
                        layer.visual.SetCenterPoint(v3(wp / 2.0, hp))?;
                        layer.visual.SetScale(Vector3 { X: 1.0, Y: 0.12, Z: 1.0 })?;
                        s.root.Children()?.InsertAtTop(&layer.visual)?;
                        s.bars.push(Bar { layer, secs: rng.between(0.55, 1.05), seed: rng.0 });
                    }
                }
            }
        }
        for m in &s.movers {
            m.place(m.from + m.rest * (m.to - m.from))?;
            m.holder.SetIsVisible(Self::shows_at_rest(m))?;
            if let Some(peak) = m.fade {
                m.holder.SetOpacity(peak * 0.6)?;
            }
        }
        Ok(s)
    }

    fn add(&mut self, sp: Spec, rng: &mut Rng, draw: impl FnOnce(&mut smooth_compose::Painter)) -> Result<()> {
        self.add_with(sp, Extra::default(), rng, draw)
    }

    fn add_with(&mut self, sp: Spec, extra: Extra, rng: &mut Rng, draw: impl FnOnce(&mut smooth_compose::Painter)) -> Result<()> {
        let layer = self.gfx.layer()?;
        layer.paint(sp.size.0, sp.size.1, self.scale, draw)?;
        let holder = self.gfx.compositor.CreateContainerVisual()?;
        holder.Children()?.InsertAtTop(&layer.visual)?;
        self.root.Children()?.InsertAtTop(&holder)?;
        let (from, to) = sp.along;
        let secs = extra.period.unwrap_or_else(|| ((to - from).abs() / sp.speed).max(4.0));
        self.movers.push(Mover {
            holder,
            layer,
            from,
            to,
            across: sp.across,
            vertical: sp.vertical,
            secs,
            delay: rng.between(0.0, secs),
            rest: sp.rest,
            size: (sp.size.0 * self.scale, sp.size.1 * self.scale),
            shy: sp.shy,
            fade: extra.fade,
            sway: extra.sway,
            steps: extra.steps,
            scared: Cell::new(None),
        });
        Ok(())
    }

    /// The part of the scene that stands still, painted over the whole width above the bar.
    fn still(&mut self, top: f32, draw: impl FnOnce(&mut smooth_compose::Painter)) -> Result<()> {
        let layer = self.gfx.layer()?;
        layer.paint(self.area.w / self.scale, self.skin.scene_height(), self.scale, draw)?;
        layer.visual.SetOffset(v3(self.area.x, top))?;
        self.root.Children()?.InsertAtTop(&layer.visual)?;
        self.still = Some(layer);
        Ok(())
    }

    /// Does it show while nothing moves? Bubbles that do not rise are only dots on the glass.
    fn shows_at_rest(m: &Mover) -> bool {
        m.shy || !m.vertical || m.fade.is_some()
    }

    pub fn mount(&self, above: &ContainerVisual) -> Result<()> {
        above.Children()?.InsertAtTop(&self.root)
    }
    pub fn unmount(&self, above: &ContainerVisual) -> Result<()> {
        above.Children()?.Remove(&self.root)
    }

    /// The device was replaced since something of it was painted.
    pub fn stale(&self) -> bool {
        self.still.as_ref().is_some_and(Layer::stale) || self.movers.iter().any(|m| m.layer.stale()) || self.bars.iter().any(|b| b.layer.stale())
    }

    /// Everything moves, or everything stands still.
    pub fn set_alive(&self, on: bool) -> Result<()> {
        if self.alive.replace(on) == on {
            return Ok(());
        }
        self.since.set(Instant::now());
        let c = &self.gfx.compositor;
        for m in &self.movers {
            let axis = if m.vertical { h!("Offset.Y") } else { h!("Offset.X") };
            let (duration, delay) = (span(Duration::from_secs_f32(m.secs)), span(Duration::from_secs_f32(m.delay)));
            if on {
                m.place(m.from)?;
                // Something that only comes and goes, where it stands, has no way to go.
                if (m.to - m.from).abs() > 0.5 {
                    let a = c.CreateScalarKeyFrameAnimation()?;
                    a.InsertKeyFrame(0.0, m.from)?;
                    let easing = match m.steps {
                        Some(step) => c.CreateStepEasingFunctionWithStepCount((((m.to - m.from).abs() / step).round() as i32).max(1))?.cast::<CompositionEasingFunction>()?,
                        None => c.CreateLinearEasingFunction()?.cast::<CompositionEasingFunction>()?,
                    };
                    a.InsertKeyFrameWithEasingFunction(1.0, m.to, &easing)?;
                    a.SetDuration(duration)?;
                    a.SetDelayTime(delay)?;
                    a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
                    m.holder.StartAnimation(axis, &a)?;
                }
                if m.sway != 0.0 && m.vertical {
                    // Two swings to every fall.
                    let x = c.CreateScalarKeyFrameAnimation()?;
                    for (t, dx) in [(0.0, 0.0), (0.25, m.sway), (0.5, 0.0), (0.75, -m.sway), (1.0, 0.0)] {
                        x.InsertKeyFrame(t, m.across + dx)?;
                    }
                    x.SetDuration(span(Duration::from_secs_f32(m.secs * 0.5)))?;
                    x.SetDelayTime(delay)?;
                    x.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
                    m.holder.StartAnimation(h!("Offset.X"), &x)?;
                }
                if let Some(peak) = m.fade {
                    // Dark until its turn, then up to `peak` and slowly out again.
                    m.holder.SetOpacity(0.0)?;
                    let o = c.CreateScalarKeyFrameAnimation()?;
                    o.InsertKeyFrame(0.0, 0.0)?;
                    o.InsertKeyFrame(0.25, peak)?;
                    o.InsertKeyFrameWithEasingFunction(1.0, 0.0, &c.CreateLinearEasingFunction()?)?;
                    o.SetDuration(duration)?;
                    o.SetDelayTime(delay)?;
                    o.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
                    m.holder.StartAnimation(h!("Opacity"), &o)?;
                }
                m.holder.SetIsVisible(true)?;
            } else {
                m.holder.StopAnimation(axis)?;
                m.place(m.from + m.rest * (m.to - m.from))?;
                if let Some(peak) = m.fade {
                    m.holder.StopAnimation(h!("Opacity"))?;
                    m.holder.SetOpacity(peak * 0.6)?;
                }
                m.holder.SetIsVisible(Self::shows_at_rest(m))?;
            }
        }
        self.equalise()
    }

    /// The hour of the day, as a fraction. The sky is painted again every twenty minutes.
    pub fn set_hour(&self, hour: f32) -> Result<()> {
        let bucket = (hour * 3.0) as i32;
        let (Some(sky), Kind::Riverside) = (&self.still, self.kind) else { return Ok(()) };
        if self.bucket.replace(bucket) != bucket {
            sky.paint(self.area.w / self.scale, SCENE, self.scale, |p| skin::riverside(p, &self.skin, hour))?;
        }
        Ok(())
    }

    pub fn set_playing(&self, on: bool) -> Result<()> {
        if self.playing.replace(on) == on {
            return Ok(());
        }
        self.equalise()
    }

    /// The bars dance while music plays and the stage is alive, and lie low otherwise.
    fn equalise(&self) -> Result<()> {
        let c = &self.gfx.compositor;
        let dance = self.alive.get() && self.playing.get();
        for b in &self.bars {
            let v = &b.layer.visual;
            if dance {
                let mut rng = Rng(b.seed);
                let a = c.CreateScalarKeyFrameAnimation()?;
                let first = rng.between(0.25, 1.0);
                a.InsertKeyFrame(0.0, first)?;
                for t in [0.25, 0.5, 0.75] {
                    a.InsertKeyFrame(t, rng.between(0.15, 1.0))?;
                }
                a.InsertKeyFrame(1.0, first)?;
                a.SetDuration(span(Duration::from_secs_f32(b.secs)))?;
                a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
                v.StartAnimation(h!("Scale.Y"), &a)?;
            } else {
                v.StopAnimation(h!("Scale.Y"))?;
                v.SetScale(Vector3 { X: 1.0, Y: 0.12, Z: 1.0 })?;
            }
        }
        Ok(())
    }

    /// The pointer is at a point of the screen, in pixels, or has left it. Fish near it dart out of its way.
    pub fn pointer(&self, at: Option<(f32, f32)>) -> Result<()> {
        let (Some((px, py)), Kind::Aquarium, true) = (at, self.kind, self.alive.get()) else { return Ok(()) };
        let top = self.area.y - (SCENE + 24.0) * self.scale;
        if py < top || py > self.area.bottom() {
            return Ok(());
        }
        let (now, c) = (Instant::now(), &self.gfx.compositor);
        let t = now.duration_since(self.since.get());
        let (floor, ceiling) = (self.area.y - 4.0 * self.scale, self.area.y - (SCENE - 2.0) * self.scale);
        for m in self.movers.iter().filter(|m| m.shy) {
            if m.scared.get().is_some_and(|s| now.duration_since(s) < Duration::from_millis(1100)) {
                continue;
            }
            let Some(x) = m.at(t) else { continue };
            let centre = (x + m.size.0 / 2.0, m.across + m.size.1 / 2.0);
            if (centre.0 - px).abs() > 90.0 * self.scale {
                continue;
            }
            m.scared.set(Some(now));
            // Away from the pointer, as far as the glass lets it.
            let room = if centre.1 < py { ceiling - m.across } else { floor - (m.across + m.size.1) };
            let dodge = room.clamp(-18.0 * self.scale, 18.0 * self.scale);
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrame(0.0, 0.0)?;
            a.InsertKeyFrameWithEasingFunction(0.3, dodge, &c.CreateCubicBezierEasingFunction(Vector2 { X: 0.1, Y: 0.9 }, Vector2 { X: 0.3, Y: 1.0 })?)?;
            a.InsertKeyFrame(1.0, 0.0)?;
            a.SetDuration(span(Duration::from_millis(1000)))?;
            m.layer.visual.StartAnimation(h!("Offset.Y"), &a)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sky_goes_round_the_clock() {
        let (_, _, midnight) = skin::sky(0.0);
        let (_, _, noon) = skin::sky(12.0);
        let (_, _, dusk) = skin::sky(19.0);
        assert_eq!((midnight, noon), (1.0, 0.0));
        assert!(dusk > 0.0 && dusk < 1.0);
        // The end of the day meets its beginning.
        assert_eq!(skin::sky(24.0).2, skin::sky(0.0).2);
    }

    #[test]
    fn every_name_of_core_is_known_to_the_shell() {
        for theme in smooth_core::themes::THEMES {
            if let Some(art) = theme.art {
                assert!(skin::named(art).is_some(), "{art}");
            }
        }
    }
}
