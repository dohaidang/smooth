//! Where pictures come from. A key is an app id, a path, or one of these prefixes.
use smooth_platform::image::Pixels;
use smooth_platform::{apps, image, vault, wins};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};

/// Pixels of an app icon; depends on how fine the screens are.
pub static SIZE: AtomicI32 = AtomicI32::new(64);

/// Are they seen on a light ground? Some apps have another picture for it.
pub static LIGHT: AtomicBool = AtomicBool::new(false);

/// Do full squares get round corners?
pub static ROUND: AtomicBool = AtomicBool::new(false);

/// Are they drawn in shades of grey? Whatever icon an app has, or the user chose, only its colours go.
pub static MONO: AtomicBool = AtomicBool::new(false);

/// Are they drawn in big square pixels, sixteen or so across?
pub static PIXEL: AtomicBool = AtomicBool::new(false);

/// The same picture in square pixels: every block of the picture takes the mean of what is in it. Premultiplied pixels can
/// be added up as they are.
fn pixelate(mut p: Pixels) -> Pixels {
    let (w, h) = (p.w as usize, p.h as usize);
    let cell = (w.max(h) / 16).max(2);
    for by in (0..h).step_by(cell) {
        for bx in (0..w).step_by(cell) {
            let (bw, bh) = (cell.min(w - bx), cell.min(h - by));
            let mut sum = [0u32; 4];
            for y in by..by + bh {
                for px in p.bgra[(y * w + bx) * 4..(y * w + bx + bw) * 4].as_chunks::<4>().0 {
                    sum.iter_mut().zip(px).for_each(|(s, v)| *s += *v as u32);
                }
            }
            let n = (bw * bh) as u32;
            let mean = sum.map(|s| (s / n) as u8);
            for y in by..by + bh {
                for px in p.bgra[(y * w + bx) * 4..(y * w + bx + bw) * 4].as_chunks_mut::<4>().0 {
                    *px = mean;
                }
            }
        }
    }
    p
}

/// The same picture in shades of grey. Pixels are premultiplied, so a grey that is the weighted mean of the three stays
/// within the alpha.
fn grey(mut p: Pixels) -> Pixels {
    for px in p.bgra.as_chunks_mut::<4>().0 {
        let l = (px[0] as u32 * 114 + px[1] as u32 * 587 + px[2] as u32 * 299) / 1000;
        px[..3].fill(l as u8);
    }
    p
}

/// Pictures that came with notifications.
pub const FACE: &str = "face:";

/// Pictures to look at closely: only a few of them are kept.
pub const BIG: &str = "big:";

/// Slow; runs on a worker thread. `window` is one of the app's, if it has any.
pub fn load(key: &str, window: Option<isize>) -> Option<Pixels> {
    // Windows cannot look into the pictures that were copied.
    let ours = |p, max| vault::ours(p).then(|| image::decode(&vault::read(p).ok()?, max).ok()).flatten();
    if let Some(p) = key.strip_prefix("preview:") {
        return ours(p, 256).or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix(BIG) {
        let big = crate::jobs::BIG;
        return ours(p, big).or_else(|| image::load(p, big).ok()).or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix("wall:") {
        return image::load(p, 280).ok();
    }
    if let Some(p) = key.strip_prefix(FACE) {
        return image::load(p, 128).ok();
    }
    if key.starts_with("tray:") || key.is_empty() {
        return None;
    }
    let round = |p| {
        let mut p = if ROUND.load(Relaxed) { image::round_off(p) } else { p };
        if MONO.load(Relaxed) {
            p = grey(p);
        }
        if PIXEL.load(Relaxed) {
            p = pixelate(p);
        }
        p
    };
    let ext = std::path::Path::new(key).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // An icon chosen by the user.
    if key.contains(":\\") && ["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return image::load(key, SIZE.load(Relaxed).max(96) as u32).ok().map(round);
    }
    // Without an icon in the program Windows would only give a blank one.
    let own = window.filter(|_| matches!(ext.as_str(), "exe" | "lnk") && !apps::has_icon(key)).and_then(wins::icon);
    let app = || apps::icon(key, SIZE.load(Relaxed), LIGHT.load(Relaxed));
    own.or_else(app).or_else(|| apps::sender_icon(key)).or_else(|| window.and_then(wins::icon)).map(round)
}
