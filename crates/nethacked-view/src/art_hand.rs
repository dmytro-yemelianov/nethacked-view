//! A generated picture of an arm on green, made into the engine's hand
//! (`fist.rs`): keyed, turned, scaled and put into the palette.

use crate::palette::{luma, palette, KEY};
use nethacked_scene::trig;

/// What to take from the picture.
#[derive(Copy, Clone, Debug)]
pub struct Cut {
    /// The middle of the fist in the picture, as drawn.
    pub fist: (f32, f32),
    /// Degrees clockwise, after the mirror.
    pub turn: f32,
    pub mirror: bool,
    /// The hand's pixels to one of the picture's.
    pub scale: f32,
    /// The ramps of the palette it is painted in.
    pub ramps: [u8; 2],
    /// How bright it is made; the dungeon is darker than most pictures.
    pub light: f32,
}

/// How far below the picture its last row goes on, for an arm that is raised.
const LONGER: f32 = 620.0;
/// How much further from the middle the light and the dark are put: a small
/// picture needs it.
const CONTRAST: f32 = 1.2;

fn is_green(p: &[u8]) -> bool {
    p[1] > p[0].saturating_add(8) && p[1] > p[2].saturating_add(12)
}

/// The nearest colour among every second shade of `ramps`, as the sprites'
/// flat patches are.
fn painted(pal: &[[u8; 3]; 256], ramps: [u8; 2], rgb: [f32; 3]) -> u8 {
    let l = luma(rgb);
    let rgb = rgb.map(|v| v + (l - 90.0) * (CONTRAST - 1.0));
    let far = |i: &u8| -> f32 {
        let c = pal[*i as usize];
        (0..3)
            .map(|k| (c[k] as f32 - rgb[k]) * (c[k] as f32 - rgb[k]))
            .sum()
    };
    let shades = ramps
        .into_iter()
        .flat_map(|r| (1..16).step_by(2).map(move |s| r * 16 + s));
    shades
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap_or(KEY)
}

/// The arm in `rgba`, packed.
pub fn hand(w: u32, h: u32, rgba: &[u8], cut: Cut) -> Vec<u8> {
    let (wf, hf) = (w as f32, h as f32);
    // a picture with clear pixels is keyed already, and may be of green skin
    let keyed = rgba.chunks_exact(4).any(|p| p[3] == 0);
    let fist_x = if cut.mirror {
        wf - cut.fist.0
    } else {
        cut.fist.0
    };
    let turn = cut.turn.to_radians();
    let (sin, cos) = (trig::sin(turn), trig::cos(turn));
    // The picture's colour at a place about the fist, in the hand's pixels.
    let sample = |x: f32, y: f32| -> Option<[f32; 3]> {
        let (x, y) = (x / cut.scale, y / cut.scale);
        let (sx, sy) = (cos * x + sin * y + fist_x, cos * y - sin * x + cut.fist.1);
        if sx < 0.0 || sx >= wf || sy < 0.0 || sy >= hf + LONGER {
            return None;
        }
        let sx = if cut.mirror { wf - 1.0 - sx } else { sx }.max(0.0);
        let sy = sy.min(hf - 2.0);
        let p = &rgba[((sy as u32 * w + sx as u32) * 4) as usize..][..4];
        let [r, g, b] = [p[0] as f32, p[1] as f32, p[2] as f32];
        if keyed {
            return (p[3] > 0).then_some([r, g, b]);
        }
        // green light on the arm's edge
        (!is_green(p)).then_some([r, g.min(r), b])
    };
    let pal = palette();
    let reach = ((hf + LONGER) * cut.scale) as i32;
    let side = (2 * reach) as usize;
    let mut px = vec![KEY; side * side];
    for (i, out) in px.iter_mut().enumerate() {
        let (x, y) = ((i % side) as i32 - reach, (i / side) as i32 - reach);
        let mut sum = [0.0f32; 3];
        let mut hits = 0;
        for k in 0..16 {
            let at = |c: i32, n: i32| c as f32 + (n as f32 + 0.5) / 4.0;
            if let Some(c) = sample(at(x, k % 4), at(y, k / 4)) {
                (0..3).for_each(|j| sum[j] += c[j]);
                hits += 1;
            }
        }
        if hits >= 8 {
            *out = painted(&pal, cut.ramps, sum.map(|v| v / hits as f32 * cut.light));
        }
    }
    trimmed(side, &px, reach as usize)
}

/// Cuts the clear edges off a square whose middle is the fist's, and packs it.
fn trimmed(side: usize, px: &[u8], mid: usize) -> Vec<u8> {
    let solid = |i: &usize| px[*i] != KEY;
    let all: Vec<usize> = (0..px.len()).filter(solid).collect();
    let x0 = all.iter().map(|i| i % side).min().unwrap_or(0);
    let x1 = all.iter().map(|i| i % side + 1).max().unwrap_or(1);
    let y0 = all.first().map_or(0, |i| i / side);
    let y1 = all.last().map_or(1, |i| i / side + 1);
    let cut: Vec<u8> = (y0..y1)
        .flat_map(|y| px[y * side + x0..y * side + x1].iter().copied())
        .collect();
    let fist = ((mid - x0) as u16, (mid - y0) as u16);
    crate::fist::pack(x1 - x0, y1 - y0, fist, &cut)
}
