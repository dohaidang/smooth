//! The pet that lives on the bar. What it does next is decided from numbers alone, so that it can be tested: it stands on a
//! strip, walks along it, sleeps, and hops when it is touched. It never goes past either end of the strip, and whatever it does
//! lasts a while, so that nothing has to wake the program often.

/// What the pet does for a while.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Stands, for so many seconds.
    Stand(f32),
    /// Walks to a place on the strip, and takes so many seconds to get there.
    Walk { to: f32, secs: f32 },
    /// Sleeps, for so many seconds.
    Sleep(f32),
    /// A short jump on the spot, after it was touched.
    Hop,
}

/// How long a hop takes, in seconds.
pub const HOP: f32 = 0.7;

/// How short a walk may be, in the units of the strip; a shorter one is not worth it.
const LEAST: f32 = 20.0;

pub struct Mind {
    x: f32,
    seed: u32,
}

impl Mind {
    /// A pet at `x` on its strip. The same seed makes the same life.
    pub fn new(x: f32, seed: u32) -> Mind {
        Mind { x, seed: seed | 1 }
    }
    pub fn x(&self) -> f32 {
        self.x
    }
    /// It is at `x` now: it got there, or it was stopped on the way.
    pub fn arrive(&mut self, x: f32) {
        self.x = x;
    }
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.rand()
    }

    /// What to do next on a strip that runs from `lo` to `hi`, when it walks `speed` units in a second. `after` is what it has
    /// just done, if anything.
    pub fn next(&mut self, lo: f32, hi: f32, speed: f32, after: Option<Act>) -> Act {
        let (lo, hi) = (lo.min(hi), lo.max(hi));
        let speed = speed.max(1.0);
        // Beyond an end of the strip, because it was made narrower: go back to it first.
        if self.x < lo || self.x > hi {
            let to = self.x.clamp(lo, hi);
            return Act::Walk { to, secs: ((to - self.x).abs() / speed).max(0.2) };
        }
        let r = self.rand();
        match after {
            Some(Act::Sleep(_)) => Act::Stand(self.between(2.0, 4.0)),
            Some(Act::Walk { .. }) if r < 0.4 => Act::Sleep(self.between(10.0, 30.0)),
            Some(Act::Walk { .. }) => Act::Stand(self.between(2.0, 5.0)),
            _ if r < 0.55 => self.walk(lo, hi, speed),
            _ if r < 0.8 => Act::Sleep(self.between(10.0, 30.0)),
            _ => Act::Stand(self.between(2.0, 6.0)),
        }
    }

    /// A walk of some length to the left or the right, kept on the strip.
    fn walk(&mut self, lo: f32, hi: f32, speed: f32) -> Act {
        let reach = self.between(60.0, 400.0) * if self.rand() < 0.5 { -1.0 } else { 1.0 };
        let mut to = (self.x + reach).clamp(lo, hi);
        if (to - self.x).abs() < LEAST {
            // Against an end: the other way.
            to = (self.x - reach).clamp(lo, hi);
        }
        if (to - self.x).abs() < LEAST {
            return Act::Stand(self.between(2.0, 4.0));
        }
        Act::Walk { to, secs: (to - self.x).abs() / speed }
    }

    /// Somebody came near, or touched it: it hops, whatever it was doing, and wakes up if it slept.
    pub fn touched(&self) -> Act {
        Act::Hop
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A long life on a strip: every walk stays on it, takes the time its length needs, and nothing lasts no time at all.
    #[test]
    fn a_pet_stays_on_its_strip_and_walks_at_its_speed() {
        for (lo, hi) in [(0.0, 1000.0), (50.0, 120.0), (300.0, 310.0), (10.0, 10.0)] {
            let mut m = Mind::new((lo + hi) / 2.0, 7);
            let mut after = None;
            for _ in 0..2000 {
                let act = m.next(lo, hi, 22.0, after);
                match act {
                    Act::Walk { to, secs } => {
                        assert!((lo..=hi).contains(&to), "{to} outside {lo}..{hi}");
                        assert!((secs - (to - m.x()).abs() / 22.0).abs() < 0.01, "{act:?}");
                        m.arrive(to);
                    }
                    Act::Stand(s) | Act::Sleep(s) => assert!(s >= 2.0, "{act:?}"),
                    Act::Hop => unreachable!("it only hops when touched"),
                }
                after = Some(act);
            }
        }
    }

    #[test]
    fn the_same_seed_is_the_same_life_and_another_is_not() {
        let life = |seed| {
            let mut m = Mind::new(100.0, seed);
            let mut after = None;
            (0..20)
                .map(|_| {
                    let a = m.next(0.0, 800.0, 22.0, after);
                    if let Act::Walk { to, .. } = a {
                        m.arrive(to);
                    }
                    after = Some(a);
                    a
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(life(3), life(3));
        assert_ne!(life(3), life(4));
    }

    #[test]
    fn a_strip_that_shrinks_brings_it_back() {
        let mut m = Mind::new(900.0, 1);
        match m.next(0.0, 500.0, 25.0, None) {
            Act::Walk { to, secs } => {
                assert_eq!(to, 500.0);
                assert!((secs - 16.0).abs() < 0.01);
            }
            other => panic!("{other:?}"),
        }
        let mut m = Mind::new(-40.0, 1);
        assert!(matches!(m.next(0.0, 500.0, 25.0, None), Act::Walk { to, .. } if to == 0.0));
    }

    #[test]
    fn it_sleeps_and_walks_and_stands_over_a_day() {
        let mut m = Mind::new(400.0, 9);
        let (mut walks, mut sleeps, mut stands) = (0, 0, 0);
        let mut after = None;
        for _ in 0..600 {
            let a = m.next(0.0, 1000.0, 22.0, after);
            match a {
                Act::Walk { to, .. } => {
                    walks += 1;
                    m.arrive(to);
                }
                Act::Sleep(_) => sleeps += 1,
                Act::Stand(_) => stands += 1,
                Act::Hop => {}
            }
            after = Some(a);
        }
        assert!(walks > 100 && sleeps > 50 && stands > 50, "{walks} {sleeps} {stands}");
        assert_eq!(m.touched(), Act::Hop);
    }
}
