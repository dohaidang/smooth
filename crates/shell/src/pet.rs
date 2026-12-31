//! The pet on the bar, as it is seen: five pictures of one animal, painted once, and the compositor that walks it along the strip.
//! What it does next is decided in `core::pet`. Whatever it does lasts seconds, and while it walks the compositor does the walking,
//! so the program is woken only when an act is over. It stands in the part of the showing window that takes no clicks, so it
//! can never be in the way of anything.
use smooth_compose::glass::span;
use smooth_compose::{Gfx, Layer, Painter};
use smooth_core::color::{rgb, Color};
use smooth_core::pet::{Act, Mind, HOP};
use smooth_core::rect;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::Vector3;

/// How big it is, in units of the interface.
const W: f32 = 18.0;
const H: f32 = 14.0;
/// How fast it walks, in units in a second.
const SPEED: f32 = 22.0;
/// How near the pointer must come to it to make it hop, in units.
const NEAR: f32 = 26.0;

fn v3(x: f32, y: f32) -> Vector3 {
    Vector3 { X: x, Y: y, Z: 0.0 }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    Stand,
    WalkA,
    WalkB,
    Sleep,
    Hop,
}

pub struct Pet {
    gfx: Rc<Gfx>,
    scale: f32,
    /// Where it may stand, from the left end to the right end, and the line it stands on. Pixels.
    lo: f32,
    hi: f32,
    floor: f32,
    root: ContainerVisual,
    frames: Vec<(Pose, Layer)>,
    mind: RefCell<Mind>,
    act: Cell<Option<Act>>,
    began: Cell<Instant>,
    until: Cell<Instant>,
    /// Where the act began.
    from: Cell<f32>,
    last_hop: Cell<Option<Instant>>,
}

impl Pet {
    /// `lo`..`hi`: where its left side may be on the screen, and `floor`: the line it stands on, in pixels.
    pub fn new(gfx: &Rc<Gfx>, scale: f32, lo: f32, hi: f32, floor: f32) -> Result<Pet> {
        let root = gfx.compositor.CreateContainerVisual()?;
        let (w, h) = (W * scale, H * scale);
        root.SetSize(windows_numerics::Vector2 { X: w, Y: h })?;
        root.SetCenterPoint(v3(w / 2.0, h / 2.0))?;
        let mut frames = vec![];
        for pose in [Pose::Stand, Pose::WalkA, Pose::WalkB, Pose::Sleep, Pose::Hop] {
            let layer = gfx.layer()?;
            layer.paint(W, H, scale, |p| cat(p, pose))?;
            layer.visual.SetIsVisible(pose == Pose::Stand)?;
            root.Children()?.InsertAtTop(&layer.visual)?;
            frames.push((pose, layer));
        }
        let x = lo + (hi - lo).max(0.0) * 0.3;
        root.SetOffset(v3(x, floor - h + 1.0))?;
        let now = Instant::now();
        Ok(Pet {
            gfx: gfx.clone(),
            scale,
            lo,
            hi,
            floor,
            root,
            frames,
            mind: RefCell::new(Mind::new(x, 0x0ca7_5eed)),
            act: Cell::new(None),
            began: Cell::new(now),
            until: Cell::new(now),
            from: Cell::new(x),
            last_hop: Cell::new(None),
        })
    }

    pub fn mount(&self, parent: &ContainerVisual) -> Result<()> {
        parent.Children()?.InsertAtTop(&self.root)
    }
    pub fn unmount(&self, parent: &ContainerVisual) -> Result<()> {
        parent.Children()?.Remove(&self.root)
    }

    /// Is it made for this strip and this scale, with its pictures from the device that is still there?
    pub fn fits(&self, scale: f32, lo: f32, hi: f32, floor: f32) -> bool {
        self.scale == scale && self.lo == lo && self.hi == hi && self.floor == floor && !self.frames.iter().any(|f| f.1.stale())
    }

    fn y(&self) -> f32 {
        self.floor - H * self.scale + 1.0
    }

    fn show(&self, poses: &[Pose]) -> Result<()> {
        for (p, l) in &self.frames {
            l.visual.SetIsVisible(poses.contains(p))?;
        }
        Ok(())
    }

    fn stop(&self) -> Result<()> {
        self.root.StopAnimation(h!("Offset.X"))?;
        self.root.StopAnimation(h!("Offset.Y"))?;
        for (_, l) in &self.frames {
            l.visual.StopAnimation(h!("Opacity"))?;
            l.visual.SetOpacity(1.0)?;
        }
        Ok(())
    }

    /// Where it is, in pixels from the left of the screen.
    fn x_now(&self, now: Instant) -> f32 {
        match self.act.get() {
            Some(Act::Walk { to, secs }) => {
                let t = (now.saturating_duration_since(self.began.get()).as_secs_f32() / secs.max(0.001)).clamp(0.0, 1.0);
                self.from.get() + (to - self.from.get()) * t
            }
            _ => self.mind.borrow().x(),
        }
    }

    /// Stands still where it is, in its first picture, and does nothing more until it is asked again.
    pub fn rest(&self, now: Instant) -> Result<()> {
        if self.act.get().is_none() {
            return Ok(());
        }
        let x = self.x_now(now);
        self.stop()?;
        self.mind.borrow_mut().arrive(x);
        self.root.SetOffset(v3(x, self.y()))?;
        self.show(&[Pose::Stand])?;
        self.act.set(None);
        Ok(())
    }

    /// Moves on, if what it did is over. Returns how long until it is to be asked again.
    pub fn step(&self, now: Instant) -> Result<Duration> {
        let act = self.act.get();
        if act.is_some() && now < self.until.get() {
            return Ok(self.until.get() - now);
        }
        if let Some(Act::Walk { to, .. }) = act {
            self.mind.borrow_mut().arrive(to);
        }
        self.stop()?;
        let next = self.mind.borrow_mut().next(self.lo, self.hi, SPEED * self.scale, act);
        self.begin(next, now)
    }

    fn begin(&self, act: Act, now: Instant) -> Result<Duration> {
        let c = &self.gfx.compositor;
        let x = self.mind.borrow().x();
        self.root.SetOffset(v3(x, self.y()))?;
        let secs = match act {
            Act::Stand(s) => {
                self.show(&[Pose::Stand])?;
                s
            }
            Act::Sleep(s) => {
                self.show(&[Pose::Sleep])?;
                s
            }
            Act::Hop => {
                self.show(&[Pose::Hop])?;
                let a = c.CreateScalarKeyFrameAnimation()?;
                let up = self.y() - 9.0 * self.scale;
                a.InsertKeyFrame(0.0, self.y())?;
                a.InsertKeyFrame(0.35, up)?;
                a.InsertKeyFrame(1.0, self.y())?;
                a.SetDuration(span(Duration::from_secs_f32(HOP)))?;
                self.root.StartAnimation(h!("Offset.Y"), &a)?;
                HOP
            }
            Act::Walk { to, secs } => {
                // It looks the way it goes.
                self.root.SetScale(Vector3 { X: if to < x { -1.0 } else { 1.0 }, Y: 1.0, Z: 1.0 })?;
                self.show(&[Pose::WalkA, Pose::WalkB])?;
                // The two pictures of its steps take turns, in jumps, a few times a second.
                let step = c.CreateStepEasingFunction()?.cast::<CompositionEasingFunction>()?;
                for (pose, from) in [(Pose::WalkA, 1.0), (Pose::WalkB, 0.0)] {
                    let o = c.CreateScalarKeyFrameAnimation()?;
                    o.InsertKeyFrame(0.0, from)?;
                    o.InsertKeyFrameWithEasingFunction(0.5, 1.0 - from, &step)?;
                    o.InsertKeyFrameWithEasingFunction(1.0, from, &step)?;
                    o.SetDuration(span(Duration::from_millis(420)))?;
                    o.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
                    if let Some((_, l)) = self.frames.iter().find(|f| f.0 == pose) {
                        l.visual.StartAnimation(h!("Opacity"), &o)?;
                    }
                }
                let a = c.CreateScalarKeyFrameAnimation()?;
                a.InsertKeyFrame(0.0, x)?;
                a.InsertKeyFrameWithEasingFunction(1.0, to, &c.CreateLinearEasingFunction()?)?;
                a.SetDuration(span(Duration::from_secs_f32(secs)))?;
                self.root.StartAnimation(h!("Offset.X"), &a)?;
                secs
            }
        };
        self.act.set(Some(act));
        self.began.set(now);
        self.until.set(now + Duration::from_secs_f32(secs));
        self.from.set(x);
        Ok(Duration::from_secs_f32(secs))
    }

    /// Is the pointer, at a point of the screen in pixels, near enough to touch it?
    pub fn near(&self, (px, py): (f32, f32), now: Instant) -> bool {
        let centre = self.x_now(now) + W * self.scale / 2.0;
        (centre - px).abs() < NEAR * self.scale && py > self.floor - 40.0 * self.scale && py < self.floor + 20.0 * self.scale
    }

    /// It was touched: it hops where it is, and then goes on. Returns how long until it is to be asked again, or nothing if it
    /// is hopping already, or did so a moment ago.
    pub fn touched(&self, now: Instant) -> Result<Option<Duration>> {
        if matches!(self.act.get(), Some(Act::Hop)) || self.last_hop.get().is_some_and(|t| now.saturating_duration_since(t) < Duration::from_secs(3)) {
            return Ok(None);
        }
        let x = self.x_now(now);
        self.stop()?;
        self.mind.borrow_mut().arrive(x);
        self.last_hop.set(Some(now));
        let act = self.mind.borrow().touched();
        self.begin(act, now).map(Some)
    }
}

/// One of its five pictures: 18×14 units, looking to the right.
pub fn cat(p: &Painter, pose: Pose) {
    let fur = rgb(0xd9893a);
    let (belly, dark, pink) = (rgb(0xf4d9b0), rgb(0x9a5a1f), rgb(0xf0a0a0));
    let poly = |pts: &[(f32, f32)], col: Color| p.contours(&[pts.to_vec()], rect(0.0, 0.0, 0.0, 0.0), col);
    let head = |x: f32, y: f32| {
        p.circle(x, y, 3.3, fur);
        poly(&[(x - 2.2, y - 2.0), (x - 1.6, y - 5.0), (x + 0.2, y - 3.0)], fur);
        poly(&[(x + 0.6, y - 3.0), (x + 2.4, y - 5.0), (x + 2.8, y - 1.8)], fur);
        poly(&[(x - 1.6, y - 2.6), (x - 1.3, y - 4.0), (x - 0.4, y - 3.0)], pink);
        p.circle(x + 1.3, y - 0.4, 0.5, Color::BLACK);
        p.circle(x + 3.0, y + 0.6, 0.35, pink);
    };
    match pose {
        Pose::Stand | Pose::WalkA | Pose::WalkB => {
            poly(&[(3.0, 8.0), (1.0, 5.0), (0.4, 1.5), (1.8, 1.2), (2.4, 4.5), (4.5, 7.0)], fur);
            p.fill(rect(3.0, 6.5, 10.0, 5.0), 2.5, fur);
            p.fill(rect(4.5, 9.0, 7.0, 2.2), 1.0, belly);
            for x in [6.0, 8.6, 11.0] {
                p.fill(rect(x, 6.5, 0.9, 2.2), 0.0, dark);
            }
            // Four legs: straight when it stands, in a stride when it walks, the other way round in the second picture.
            for (i, x) in [4.0, 6.6, 9.4, 11.6].into_iter().enumerate() {
                let stride = match pose {
                    Pose::Stand => 0.0,
                    Pose::WalkA => 1.4,
                    _ => -1.4,
                };
                let lean = if i % 2 == 0 { stride } else { -stride };
                poly(&[(x, 10.5), (x + 1.7, 10.5), (x + 1.7 + lean, 13.8), (x + lean, 13.8)], fur);
                poly(&[(x + lean, 13.0), (x + 1.7 + lean, 13.0), (x + 1.7 + lean, 13.8), (x + lean, 13.8)], belly);
            }
            head(14.2, 5.0);
        }
        Pose::Sleep => {
            p.fill(rect(2.0, 8.0, 13.0, 5.8), 2.9, fur);
            p.fill(rect(3.0, 11.6, 10.0, 1.8), 0.9, belly);
            for x in [5.0, 7.4, 9.8] {
                p.fill(rect(x, 8.0, 0.9, 2.4), 0.0, dark);
            }
            p.fill(rect(1.5, 11.6, 9.0, 2.2), 1.1, dark);
            p.circle(13.5, 10.0, 2.8, fur);
            poly(&[(11.8, 8.6), (12.2, 6.2), (13.8, 8.0)], fur);
            poly(&[(14.0, 8.0), (15.6, 6.2), (16.0, 8.6)], fur);
            p.fill(rect(13.6, 10.0, 1.6, 0.4), 0.0, Color::BLACK);
            p.circle(16.0, 10.8, 0.35, pink);
        }
        Pose::Hop => {
            poly(&[(3.0, 6.0), (11.0, 3.5), (14.0, 6.5), (12.0, 10.0), (4.0, 10.0)], fur);
            poly(&[(12.0, 7.5), (17.0, 9.5), (17.0, 11.0), (11.5, 9.5)], fur);
            poly(&[(4.0, 9.0), (0.5, 12.0), (1.5, 13.2), (5.5, 10.5)], fur);
            poly(&[(3.5, 6.5), (1.5, 2.5), (2.8, 2.0), (4.5, 5.5)], fur);
            head(14.0, 3.6);
        }
    }
}
