//! Floors and ceilings, a column at a time. They are most of a frame's
//! pixels, so what holds for a whole row (the light at its depth) or for a
//! whole square (its texture, its cut corners) is worked out once.

use crate::corner;
use crate::ground::Ground;
use crate::render::Frame;
use std::ops::Range;

/// The map of each row for ground in sight and lit, in sight and dark, and
/// remembered.
pub struct Rows(Vec<[usize; 3]>);

impl Rows {
    pub fn new(fr: &Frame, ceil: bool) -> Rows {
        let depths = if ceil { &fr.ceil_d } else { &fr.floor_d };
        Rows(depths.iter().map(|&d| fr.lit.maps_at(d)).collect())
    }
}

/// The square a column's walk is on.
struct Square<'a> {
    at: (i32, i32),
    ground: Ground<'a>,
    /// A corner of it is cut: some of its ground is a neighbour's.
    cut: bool,
}

/// Draws the ground of rows `ys` into `col`, one column of the frame.
pub fn draw(
    fr: &Frame,
    rows: &Rows,
    col: &mut [u8],
    x: usize,
    ray: (f32, f32),
    ys: Range<usize>,
    ceil: bool,
) {
    let depths = if ceil { &fr.ceil_d } else { &fr.floor_d };
    let mut sq = Square {
        at: (i32::MIN, 0),
        ground: Ground::empty(),
        cut: false,
    };
    let mut plain = None;
    let span = ys.clone();
    let lines = col[span.clone()]
        .iter_mut()
        .zip(&depths[span.clone()])
        .zip(&rows.0[span]);
    for (y, ((out, &d), light)) in ys.zip(lines) {
        let (wx, wy) = (fr.basis.px + d * ray.0, fr.basis.py + d * ray.1);
        let m = (wx.floor() as i32, wy.floor() as i32);
        if sq.at != m {
            sq = Square {
                at: m,
                ground: Ground::load(fr.scene, m.0, m.1),
                cut: corner::any_cut(fr.scene, m),
            };
            plain = if sq.cut {
                None
            } else {
                sq.ground.plain(fr, ceil)
            };
        }
        let (fx, fy) = (wx - m.0 as f32, wy - m.1 as f32);
        if let Some((tex, class)) = plain {
            let p = tex.at((fx * 64.0) as i32, (fy * 64.0) as i32);
            *out = fr.assets.maps[light[class]][p as usize];
            continue;
        }
        let at = if sq.cut {
            corner::ground_at(fr.scene, wx, wy)
        } else {
            m
        };
        if sq.ground.pos != at {
            sq.ground = Ground::load(fr.scene, at.0, at.1);
        }
        let g = &sq.ground;
        let (fx, fy) = (wx - at.0 as f32, wy - at.1 as f32);
        *out = g.hole(fr, ray, (fx, fy), d, ceil).unwrap_or_else(|| {
            g.shade(fr, (fx * 64.0) as i32, (fy * 64.0) as i32, d, ceil, (x, y))
        });
    }
}
