//! Where the hero looks when it is not straight ahead: down at what lies
//! underfoot, or at a square the player points at.

use crate::billboards::Sprite;
use crate::raycast::{cast, Layer};
use crate::render::{Camera, Canvas, Frame};
use crate::sprites;
use crate::stairs;
use nethacked_scene::{trig, Feature, Pos, Scene};
use std::f32::consts::{PI, TAU};

/// Looking down, the eye steps back, rises and sees wider, and the nearest
/// ground in the picture is `NEAR` from it: the hero's own square and the
/// next one fill the picture. The horizon moves; the picture does not tilt.
const BACK: f32 = 1.3;
const RAISED: f32 = 0.9;
const WIDE: f32 = PI / 4.0;
const NEAR: f32 = 0.8;
/// How much of that it takes to see the stairs one stands on.
const PERCHED: f32 = 0.85;

/// How far the eye leans for the stairs or the ladder it is over, 0 to 1:
/// nothing at the square's edge, all in its middle.
fn perched(scene: &Scene, x: f32, y: f32) -> f32 {
    if x < 0.0 || y < 0.0 {
        return 0.0;
    }
    let on = scene.cell(Pos::new(x as u16, y as u16));
    if !matches!(
        on.and_then(|c| c.feature),
        Some(Feature::Stairs { .. } | Feature::Ladder { .. })
    ) {
        return 0.0;
    }
    let off = |v: f32| (v - v.floor() - 0.5).abs() * 2.0;
    PERCHED * (1.0 - off(x).max(off(y)))
}

impl Camera {
    /// The eye on its way down, or over stairs, and the horizon's row.
    pub(crate) fn leaned(&self, scene: &Scene, w: usize, h: usize) -> (Camera, f32) {
        let mut c = self.clone();
        let mid = (h / 2) as f32;
        let over = perched(scene, self.x, self.y) * (1.0 - self.slump);
        let t = self.down.max(over).clamp(0.0, 1.0);
        if t == 0.0 {
            return (c, mid);
        }
        let to = |a: f32, b: f32| a + (b - a) * t;
        c.x -= trig::cos(self.angle) * BACK * t;
        c.y -= trig::sin(self.angle) * BACK * t;
        c.eye = to(self.eye, RAISED);
        c.half_fov = to(self.half_fov, WIDE.max(self.half_fov));
        let proj = (w as f32 / 2.0) / trig::tan(c.half_fov);
        c.back = BACK * t;
        c.behind = (c.back - 0.5).max(0.0);
        (c.clone(), to(mid, h as f32 - c.eye * proj / NEAR))
    }
}

/// The angle that looks as `to` does and is the least turn from `from`.
pub fn nearest(to: f32, from: f32) -> f32 {
    to + ((from - to) / TAU).round() * TAU
}

/// The square in the picture at pixel `(x, y)`: of the thing that is there,
/// else of the wall, the ground or the ceiling.
pub fn square_at(fr: &Frame, x: usize, y: usize) -> Option<Pos> {
    let cx = 2.0 * (x as f32 + 0.5) / fr.w as f32 - 1.0;
    let (r, b) = (fr.basis.ray(cx), &fr.basis);
    let shapes = stairs::Shapes::new();
    let column = cast(fr.scene, &fr.lit, b, &fr.cam.doors, &shapes, cx);
    let wall = column.opaque.dist;
    let thing = sprites::under(fr, x, y, wall).map(|(d, s): (f32, Sprite)| (d, (s.x, s.y)));
    let step = column.masked.iter().find_map(|l| match l {
        Layer::Slab(s) if stairs::covers(fr, s, y) => Some(s.near),
        _ => None,
    });
    // A little way in: the point on a face is on the square's very edge.
    let on = |d: f32| (b.px + (d + 1e-3) * r.0, b.py + (d + 1e-3) * r.1);
    let (px, py) = match (thing, step) {
        (Some((d, at)), s) if s.is_none_or(|s| d <= s) => at,
        (_, Some(s)) => on(s),
        _ => on(wall.min(fr.floor_d[y]).min(fr.ceil_d[y])),
    };
    let level = &fr.scene.level;
    let known = px >= 0.0 && py >= 0.0 && px < level.width as f32 && py < level.height as f32;
    known.then(|| Pos::new(px as u16, py as u16))
}

/// The frame round the square the player points at: its ground, or the whole
/// block of a wall. It shows through what stands before it.
pub fn mark(fr: &Frame, canvas: &mut Canvas) {
    let Some(at) = fr.cam.mark else { return };
    let ground = fr.scene.cell(at).and_then(|c| c.terrain);
    let block = ground.is_none_or(|t| t.blocks_sight());
    let unit = fr.cam.unit.unwrap_or(fr.h / 200).max(1) as i32;
    let (a, b) = (0.03, 0.97);
    let corners = [(a, a), (b, a), (b, b), (a, b)];
    let mut edges = Vec::new();
    for i in 0..4 {
        let (p, q) = (corners[i], corners[(i + 1) % 4]);
        edges.push(((p.0, p.1, 0.0), (q.0, q.1, 0.0)));
        if block {
            edges.push(((p.0, p.1, 1.0), (q.0, q.1, 1.0)));
            edges.push(((p.0, p.1, 0.0), (p.0, p.1, 1.0)));
        }
    }
    let dark = fr.assets.c16[0];
    let bright = fr.assets.c16[11];
    for (wide, colour) in [(3 * unit, dark), (unit, bright)] {
        for (p, q) in &edges {
            line(fr, canvas, at, *p, *q, wide, colour);
        }
    }
}

type Point = (f32, f32, f32);

/// Draws a line between two points of square `at`, `wide` pixels wide.
fn line(fr: &Frame, c: &mut Canvas, at: Pos, p: Point, q: Point, wide: i32, colour: u8) {
    let b = &fr.basis;
    // Depth, the way to the right, and the way down from the eye.
    let seen = |p: Point| {
        let (dx, dy) = (at.x as f32 + p.0 - b.px, at.y as f32 + p.1 - b.py);
        (
            dx * b.dir.0 + dy * b.dir.1,
            dy * b.dir.0 - dx * b.dir.1,
            fr.cam.eye - p.2,
        )
    };
    let (mut p, mut q) = (seen(p), seen(q));
    const CLOSE: f32 = 0.1;
    if p.0 < CLOSE && q.0 < CLOSE {
        return;
    }
    if p.0 < CLOSE {
        std::mem::swap(&mut p, &mut q);
    }
    if q.0 < CLOSE {
        let t = (p.0 - CLOSE) / (p.0 - q.0);
        q = (CLOSE, p.1 + (q.1 - p.1) * t, p.2 + (q.2 - p.2) * t);
    }
    let on = |p: Point| {
        let k = fr.proj / p.0;
        (fr.w as f32 / 2.0 + p.1 * k, fr.horizon + p.2 * k)
    };
    let (p, q) = (on(p), on(q));
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let steps = dx.abs().max(dy.abs()).ceil().max(1.0);
    for i in 0..=steps as i32 {
        let t = i as f32 / steps;
        let (x, y) = ((p.0 + dx * t) as i32, (p.1 + dy * t) as i32);
        for yy in y - wide / 2..y - wide / 2 + wide {
            for xx in x - wide / 2..x - wide / 2 + wide {
                if (0..fr.w as i32).contains(&xx) && (0..fr.h as i32).contains(&yy) {
                    c.pixels[yy as usize * fr.w + xx as usize] = colour;
                }
            }
        }
    }
}
