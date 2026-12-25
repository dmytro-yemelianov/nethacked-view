//! A box or a bag the hero looks into. The hero's square is not in the
//! picture (the nearest floor in it is a square and a half away), so while it
//! is open it stands along the picture's foot, at the left of the main hand;
//! what lies closed is seen by looking down. Over stairs the eye leans by
//! itself (`gaze.rs`), and the stairs themselves are seen.

use crate::billboards::pictured;
use crate::palette::{map, KEY};
use crate::render::{Canvas, Frame};

/// The side of an open box's picture, its middle from the frame's middle and
/// how far it goes under the frame's foot, in units of 200
/// to the frame's height.
const BOX: i32 = 104;
const BOX_X: i32 = -62;
const BOX_LOW: i32 = 6;

/// Draws the box or the bag the hero looks into (`state.open`).
pub fn draw(fr: &Frame, canvas: &mut Canvas) {
    let unit = fr.cam.unit.unwrap_or(fr.h / 200).max(1) as i32;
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
