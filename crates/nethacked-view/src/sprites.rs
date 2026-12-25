//! Drawing billboards: sorted far to near, clipped by each column's depth.

use crate::billboards::{gather, Sprite, Tint};
use crate::manifest::Anchor;
use crate::palette::{map, KEY};
use crate::raycast::Layer;
use crate::render::{draw_hit, Frame, Tall};
use crate::stairs;
use crate::texture::rnd;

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
    (ty > b.behind.max(0.1)).then(|| Placed { s, ty, cx: tx / ty })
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

/// Where a billboard is in the picture: its left, its top, its width and its
/// height in pixels.
fn bounds(fr: &Frame, p: &Placed) -> (f32, f32, f32, f32) {
    let s = &p.s;
    let k = fr.proj / p.ty;
    let (wpx, hpx) = (s.w * k, s.h * k);
    let sx = fr.w as f32 / 2.0 * (1.0 + p.cx);
    let foot = fr.horizon + (fr.cam.eye - s.float) * k;
    let top = match s.anchor {
        Anchor::BottomCenter => foot - hpx,
        Anchor::Center => foot - s.h * 0.5 * k - hpx * 0.5,
        Anchor::TopCenter => foot - s.h * k,
    };
    (sx - wpx / 2.0, top, wpx, hpx)
}

/// The nearest billboard with a point at pixel `(x, y)`, and its depth.
/// `wall` is the depth of the column's wall.
pub fn under<'a>(fr: &Frame<'a>, x: usize, y: usize, wall: f32) -> Option<(f32, Sprite<'a>)> {
    let hit = |p: &Placed| {
        let (x0, y0, w, h) = bounds(fr, p);
        let (u, v) = ((x as f32 + 0.5 - x0) / w, (y as f32 + 0.5 - y0) / h);
        (p.s.nodepth || p.ty < wall + p.s.slack)
            && (0.0..1.0).contains(&u)
            && (0.0..1.0).contains(&v)
            && p.s
                .point(u, v)
                .is_some_and(|(u, v)| p.s.texels().at(u, v) != KEY)
    };
    gather(fr)
        .into_iter()
        .filter_map(|s| project(fr, s))
        .filter(hit)
        .min_by(|a, b| a.ty.total_cmp(&b.ty))
        .map(|p| (p.ty, p.s))
}

fn draw_one(fr: &Frame, tall: &mut Tall, zbuf: &[f32], masked: &mut Masked, p: &Placed) {
    let s = &p.s;
    let k = fr.proj / p.ty;
    let (x0, y0, wpx, hpx) = bounds(fr, p);
    let ceil_clip = if s.clip_ceil {
        fr.horizon - (fr.assets.scales.ceiling - fr.cam.eye) * k
    } else {
        0.0
    };
    let table = tint_map(fr, s.tint, p.ty).map(|m| &fr.assets.maps[m]);
    let fog = fog_map(fr, s.tint, p.ty).map(|m| &fr.assets.maps[m]);
    let xa = x0.max(0.0) as usize;
    let xb = ((x0 + wpx).max(0.0) as usize).min(fr.w);
    let bottom = y0 + hpx;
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
            let Some((u, v)) = s.point(su, sv) else {
                continue;
            };
            if s.thin > 0.0 && rnd((u * 64.0) as i32, (v * 64.0) as i32, 9) < s.thin {
                continue;
            }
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
