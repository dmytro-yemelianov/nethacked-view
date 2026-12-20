//! The hero's states drawn into the picture: engulfed, blind, underwater, flash.

use crate::assets::Assets;
use crate::palette::map;
use crate::render::{Canvas, Frame};
use crate::texture::{fbm, hash};
use nethacked_scene::trig;
use nethacked_scene::Look;

/// The inside of a creature: a pulsing wall of its colour.
pub fn engulfed(look: &Look, a: &Assets, time: u32, canvas: &mut Canvas) {
    let base = a.c16[look.color.min(15) as usize];
    let ramp = base >> 4;
    let pulse = (trig::sin(time as f32 / 400.0) * 0.5 + 0.5) * 0.25;
    let (w, h) = (canvas.width, canvas.height);
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x as f32 / w as f32 - 0.5, y as f32 / h as f32 - 0.5);
            let r = (dx * dx + dy * dy).sqrt();
            let n = fbm(x as i32 / 3 + (time / 90) as i32, y as i32 / 3, 7);
            let b = (0.2 + pulse + 0.3 * n + 0.5 * r).clamp(0.0, 1.0);
            canvas.pixels[y * w + x] = crate::palette::shade(ramp, b);
        }
    }
    // The creature's symbol, large and faint, in the middle.
    let ch = look.ch;
    let (cw, ch_h) = (w / 3, h / 2);
    let (x0, y0) = (w / 2 - cw / 2, h / 2 - ch_h / 2);
    for y in 0..ch_h {
        for x in 0..cw {
            let s = crate::font::sample(ch, x as f32 / cw as f32, y as f32 / ch_h as f32);
            if s == 1 {
                let i = (y0 + y) * w + x0 + x;
                canvas.pixels[i] = a.maps[map::LIGHT + 14][canvas.pixels[i] as usize];
            }
        }
    }
}

/// A white flare, as dither.
pub fn flash(a: &Assets, amount: f32, canvas: &mut Canvas) {
    if amount <= 0.0 {
        return;
    }
    let white = a.c16[15];
    let cut = (amount.min(1.0) * 255.0) as u32;
    let w = canvas.width;
    for y in 0..canvas.height {
        for x in 0..w {
            if hash(x as i32, y as i32, 5) & 255 < cut {
                canvas.pixels[y * w + x] = white;
            }
        }
    }
}

/// Blind: a dark vignette. Underwater: a wobble. Then the flash.
pub fn finish(fr: &Frame, canvas: &mut Canvas) {
    let (w, h) = (canvas.width, canvas.height);
    if fr.scene.hero.underwater {
        let mut row = vec![0u8; w];
        for y in 0..h {
            let sh = (trig::sin((y as f32) * 0.15 + fr.time as f32 * 0.004) * 2.0).round() as i32;
            let line = &mut canvas.pixels[y * w..(y + 1) * w];
            for (x, r) in row.iter_mut().enumerate() {
                *r = line[(x as i32 + sh).clamp(0, w as i32 - 1) as usize];
            }
            for (l, r) in line.iter_mut().zip(&row) {
                *l = fr.assets.maps[map::UNDER][*r as usize];
            }
        }
    }
    if fr.scene.hero.blind {
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x as f32 / w as f32 - 0.5, y as f32 / h as f32 - 0.5);
                let r = (dx * dx + dy * dy).sqrt();
                let level = (31.0 - r * 44.0).clamp(0.0, 31.0) as usize;
                let i = y * w + x;
                canvas.pixels[i] = fr.assets.light(level)[canvas.pixels[i] as usize];
            }
        }
    }
    flash(fr.assets, fr.cam.flash, canvas);
}
