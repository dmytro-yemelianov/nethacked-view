//! Stairs and ladders under the hero's own feet. The hero's square is not in
//! the picture (the nearest floor in it is a square and a half away), so what
//! the hero stands on is drawn along the picture's foot, behind the hands:
//! steps up into light, or a kerbed way down into the dark. It is low, so
//! that it hides floor and not what comes at the hero.
//!
//! A box or a bag the hero looks into stands there too, at the left of the
//! main hand, while it is open; what lies closed is seen by looking down.

use crate::billboards::pictured;
use crate::palette::{map, shade, KEY, RAMP_BROWN, RAMP_YELLOW};
use crate::render::{Canvas, Frame};
use crate::stairs::{step, stone};
use nethacked_scene::Feature;

/// The drawing's height, and half its width at the foot and at the top, in
/// units of 200 to the frame's height.
const HIGH: f32 = 34.0;
const FOOT: f32 = 118.0;
const TOP: f32 = 84.0;
const STEPS: f32 = 5.0;

/// The side of an open box's picture, its middle from the frame's middle and
/// how far it goes under the frame's foot, in the same units.
const BOX: i32 = 104;
const BOX_X: i32 = -62;
const BOX_LOW: i32 = 6;

/// The row of the `i`th edge from the foot, 0 to 1 of the height: edges
/// draw together as they go away.
fn edge(i: f32) -> f32 {
    let t = i / STEPS;
    t * (1.5 - 0.5 * t)
}

/// The colour `up` of the way to the top (0 to 1) and `side` of the way to
/// the edge (-1 to 1), at the unit `(x, y)`; `None` leaves the picture.
fn pixel(f: Feature, up: f32, side: f32, (x, y): (i32, i32), fr: &Frame, m: usize) -> Option<u8> {
    let maps = &fr.assets.maps;
    let k = (0..STEPS as i32)
        .rev()
        .find(|&k| edge(k as f32) <= up)
        .unwrap_or(0);
    let (a, b) = (edge(k as f32), edge(k as f32 + 1.0));
    let in_step = (up - a) / (b - a);
    let kerb = side.abs() > 0.94;
    let lit = |by: i32, v: u8| Some(maps[step(m, by)][v as usize]);
    match f {
        Feature::Stairs { up: true, branch } => {
            // Each step is narrower than the one before.
            if side.abs() > 1.0 - 0.09 * (k as f32 - 4.0 * up).max(0.0) - 0.02 * k as f32 {
                return None;
            }
            // A riser, then the tread's bright edge over it.
            let light = 0.36 + 0.05 * k as f32;
            if in_step < 0.62 {
                lit(-2, stone(x, y, light))
            } else if branch && in_step < 0.75 {
                lit(4, shade(RAMP_YELLOW, 0.8))
            } else {
                lit(4, stone(x, y, light + 0.42))
            }
        }
        Feature::Stairs { branch, .. } => {
            if kerb {
                return lit(4, stone(x, y, 0.85));
            }
            // A tread, its bright edge, and less light with every step.
            let light = (0.72 - 0.17 * k as f32).max(0.0);
            if in_step < 0.7 {
                lit(-4 * k, stone(x, y, light * 0.6))
            } else if branch {
                lit(-4 * k, shade(RAMP_YELLOW, light + 0.1))
            } else {
                lit(-4 * k, stone(x, y, light + 0.2))
            }
        }
        Feature::Ladder { up: rises, .. } => {
            // A third as wide as a flight, and beside the main hand.
            let s = (side - 0.64) * 3.0;
            let rail = (0.62..0.8).contains(&s.abs());
            let rung = s.abs() < 0.62 && in_step > 0.7;
            if s.abs() > 1.0 {
                None
            } else if rail || rung {
                let dark = if rises { 0 } else { -5 * k };
                lit(dark, shade(RAMP_BROWN, if rung { 0.75 } else { 0.55 }))
            } else {
                (!rises).then_some(0)
            }
        }
        _ => None,
    }
}

/// Draws the box or the bag the hero looks into (`state.open`).
fn open_box(fr: &Frame, canvas: &mut Canvas, unit: i32) {
    let Some(cell) = fr.scene.cell(fr.scene.hero.at) else {
        return;
    };
    let Some(look) = cell.objects.as_ref().map(|o| &o.top) else {
        return;
    };
    let m = fr.lit.cell_map(cell, 0.5);
    if !look.state.open || m == map::BLACK {
        return;
    }
    let art = pictured(fr.assets, look);
    let (w, h) = (fr.w as i32, fr.h as i32);
    let side = BOX * unit;
    let (left, top) = (w / 2 + BOX_X * unit - side / 2, h + BOX_LOW * unit - side);
    for y in top.max(0)..h {
        for x in left.max(0)..(left + side).min(w) {
            let at = |k: i32| (k as f32 + 0.5) / side as f32;
            let v = art.at(at(x - left), at(y - top));
            if v != KEY {
                canvas.pixels[(y * w + x) as usize] = fr.assets.maps[m][v as usize];
            }
        }
    }
}

/// Draws what the hero stands on, and the box she looks into over it.
pub fn draw(fr: &Frame, canvas: &mut Canvas) {
    let unit = fr.cam.unit.unwrap_or(fr.h / 200).max(1) as i32;
    stands_on(fr, canvas, unit);
    open_box(fr, canvas, unit);
}

/// Draws the stairs or the ladder underfoot. It comes up as the eye comes to the
/// square's middle.
fn stands_on(fr: &Frame, canvas: &mut Canvas, unit: i32) {
    let at = fr.scene.hero.at;
    let Some(cell) = fr.scene.cell(at).filter(|c| c.terrain.is_some()) else {
        return;
    };
    let Some(f) = cell.feature else { return };
    if !matches!(f, Feature::Stairs { .. } | Feature::Ladder { .. }) {
        return;
    }
    let (dx, dy) = (fr.cam.x - at.x as f32 - 0.5, fr.cam.y - at.y as f32 - 0.5);
    let come = 1.0 - (dx * dx + dy * dy).sqrt().min(1.0);
    let m = fr.lit.cell_map(cell, 0.5);
    if m == map::BLACK {
        return;
    }
    let (w, h) = (fr.w as i32, fr.h as i32);
    let high = (HIGH * unit as f32) as i32;
    let sunk = ((1.0 - come) * high as f32) as i32;
    for py in 0..high - sunk {
        let row = h - 1 - py;
        if row < 0 {
            break;
        }
        let up = (py + sunk) as f32 / high as f32;
        let half = ((FOOT + (TOP - FOOT) * up) * unit as f32) as i32;
        for px in (w / 2 - half).max(0)..(w / 2 + half).min(w) {
            let side = (px - w / 2) as f32 / half as f32;
            let at = ((px - w / 2).div_euclid(unit), (py + sunk) / unit);
            if let Some(v) = pixel(f, up, side, at, fr, m) {
                canvas.pixels[(row * w + px) as usize] = v;
            }
        }
    }
}
