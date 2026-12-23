//! Drawing billboards: sorted far to near, clipped by each column's depth.

use crate::billboards::{gather, Sprite, Tint};
use crate::manifest::Anchor;
use crate::palette::{map, KEY};
use crate::raycast::Layer;
use crate::render::{draw_hit, Frame, Tall};
use crate::stairs;

struct Placed<'a> {
    s: Sprite<'a>,
    /// Depth and the lateral coordinate (-1 left, +1 right).
    ty: f32,
    cx: f32,
}

fn project<'a>(fr: &Frame, s: Sprite<'a>) -> Option<Placed<'a>> {
    let b = &fr.basis;
    let (dx, dy) = (s.x - b.px, s.y - b.py);
    let inv = 1.0 / (b.plane.0 * b.dir.1 - b.dir.0 * b.plane.1);
    let tx = inv * (b.dir.1 * dx - b.dir.0 * dy);
    let ty = inv * (-b.plane.1 * dx + b.plane.0 * dy);
    (ty > 0.1).then(|| Placed { s, ty, cx: tx / ty })
}

fn tint_map(fr: &Frame, t: Tint, ty: f32) -> Option<usize> {
    match t {
        Tint::At(p) => Some(fr.lit.thing_map(p, ty)),
        Tint::Coming(p, lit) => Some(fr.lit.glide_map(p, lit, ty)),
        Tint::Fixed(m) => Some(m),
        Tint::Bright => None,
    }
}

/// The water's fog for a sprite whose tint does not carry it: `Tint::At`
/// and `Tint::Coming` go through `Lit::map_for`, the others are darkened here.
fn fog_map(fr: &Frame, t: Tint, ty: f32) -> Option<usize> {
    if !fr.lit.fog || matches!(t, Tint::At(_) | Tint::Coming(..)) || ty <= 1.0 {
        return None;
    }
    let level = (31.0 - (ty - 1.0) * 9.0).max(0.0);
    Some(map::LIGHT + level as usize)
}

fn draw_one(fr: &Frame, tall: &mut Tall, zbuf: &[f32], masked: &mut Masked, p: &Placed) {
    let s = &p.s;
    let k = fr.proj / p.ty;
    let (wpx, hpx) = (s.w * k, s.h * k);
    let sx = fr.w as f32 / 2.0 * (1.0 + p.cx);
    let (top, bottom) = match s.anchor {
        Anchor::BottomCenter => {
            let b = fr.horizon + (fr.cam.eye - s.float) * k;
            (b - hpx, b)
        }
        Anchor::Center => {
            let mid = fr.horizon + (fr.cam.eye - s.float - s.h * 0.5) * k;
            (mid - hpx * 0.5, mid + hpx * 0.5)
        }
        Anchor::TopCenter => {
            let t = fr.horizon + (fr.cam.eye - s.float - s.h) * k;
            (t, t + hpx)
        }
    };
    let (x0, y0) = (sx - wpx / 2.0, top);
    let ceil_clip = if s.clip_ceil {
        fr.horizon - (fr.assets.scales.ceiling - fr.cam.eye) * k
    } else {
        0.0
    };
    let table = tint_map(fr, s.tint, p.ty).map(|m| &fr.assets.maps[m]);
    let fog = fog_map(fr, s.tint, p.ty).map(|m| &fr.assets.maps[m]);
    let xa = x0.max(0.0) as usize;
    let xb = ((x0 + wpx).max(0.0) as usize).min(fr.w);
    let ya = y0.max(ceil_clip).max(0.0) as usize;
    let yb = (bottom.max(0.0) as usize).min(fr.h);
    let beat = (fr.time / 160) as usize;
    let texels = s.texels();
    for (x, &zx) in zbuf.iter().enumerate().take(xb).skip(xa) {
        if !s.nodepth && p.ty >= zx + s.slack {
            continue;
        }
        masked.flush(fr, tall, x, if s.nodepth { 0.0 } else { p.ty });
        let su = (x as f32 + 0.5 - x0) / wpx;
        let col = tall.col(x);
        for (y, out) in col.iter_mut().enumerate().take(yb).skip(ya) {
            let sv = (y as f32 + 0.5 - y0) / hpx;
            let (u, v) = if s.lying { (sv, 1.0 - su) } else { (su, sv) };
            let px = texels.at(u, v);
            if px == KEY || (s.dither && (x + y + beat) & 1 == 0) {
                continue;
            }
            let px = table.map_or(px, |t| t[px as usize]);
            *out = fog.map_or(px, |t| t[px as usize]);
        }
    }
}

struct Masked {
    hits: Vec<Vec<Layer>>,
    cursor: Vec<usize>,
}

impl Masked {
    /// Draws the column's bars and steps that lie farther than `ty`.
    fn flush(&mut self, fr: &Frame, tall: &mut Tall, x: usize, ty: f32) {
        while let Some(h) = self.hits[x].get(self.cursor[x]) {
            if h.dist() <= ty {
                break;
            }
            match h {
                Layer::Bars(h) => draw_hit(fr, tall.col(x), h),
                Layer::Slab(s) => stairs::draw(fr, tall.col(x), x, s),
            }
            self.cursor[x] += 1;
        }
    }
}

/// Draws every billboard, and the bars and steps among them.
pub fn draw_all(fr: &Frame, tall: &mut Tall, zbuf: &[f32], hits: Vec<Vec<Layer>>) {
    let mut masked = Masked {
        cursor: vec![0; hits.len()],
        hits,
    };
    let mut placed: Vec<Placed> = gather(fr)
        .into_iter()
        .filter_map(|s| project(fr, s))
        .collect();
    placed.sort_by(|a, b| {
        a.s.nodepth
            .cmp(&b.s.nodepth)
            .then(b.ty.total_cmp(&a.ty))
            .then(a.s.x.total_cmp(&b.s.x))
            .then(a.s.y.total_cmp(&b.s.y))
    });
    for p in &placed {
        draw_one(fr, tall, zbuf, &mut masked, p);
    }
    for x in 0..fr.w {
        masked.flush(fr, tall, x, 0.0);
    }
}
