//! The compass: a brass one in the bar, or at the picture's top without it. Its card turns under a
//! fixed mark, so what is at the mark is the way the hero looks, and the
//! needle's red half always points north.

use crate::hud::Pen;
use crate::palette::{RAMP_GRAY, RAMP_RED, RAMP_SLATE, RAMP_TAN};
use nethacked_scene::{trig, Dir8};

/// The dial's radius, and the space over it, in units.
const RADIUS: i32 = 17;
const TOP: i32 = 2;
/// The first unit under the compass, with a little air.
pub(crate) const UNDER: i32 = TOP + 2 * RADIUS + 3;
/// The card's colour at a point, in the card's own directions: `n` to the
/// north, `e` to the east, both in radii.
fn card(n: f32, e: f32) -> u8 {
    let r2 = n * n + e * e;
    // The needle: each half has a light and a dark side.
    let long = 0.5 - n.abs();
    if long >= 0.0 && e.abs() <= long * 0.38 {
        let lit = if e < 0.0 { 11 } else { 8 };
        return if n > 0.0 { RAMP_RED } else { RAMP_SLATE } * 16 + lit;
    }
    // The rose behind it: points to the east and the west, small ones between.
    let (a, b) = ((n + e) * 0.707, (n - e) * 0.707);
    let point = |along: f32, off: f32, len: f32| off.abs() <= (len - along.abs()) * 0.25;
    if point(e, n, 0.45) || point(a, b, 0.34) || point(b, a, 0.34) {
        return RAMP_TAN * 16 + 8;
    }
    // A mark at each of the eight ways.
    let tick = |along: f32, off: f32| along.abs() > 0.7 && off.abs() < 0.035;
    if r2 > 0.74 && (tick(n, e) || tick(e, n) || tick(a, b) || tick(b, a)) {
        return RAMP_GRAY * 16 + 2;
    }
    RAMP_TAN * 16 + 14
}

/// Draws it over the picture's top; `angle` is the eye's.
pub(crate) fn draw(p: &mut Pen, angle: f32) {
    let u = p.unit as i32;
    let r = (RADIUS * u).min(p.c.width as i32 / 6);
    dial(p, angle, (p.c.width as i32 / 2, TOP * u + r), r);
}

/// Draws it round a point, `r` pixels to its rim.
pub(crate) fn dial(p: &mut Pen, angle: f32, (cx, cy): (i32, i32), r: i32) {
    let u = p.unit as i32;
    // North on the screen, where up is the way the eye looks.
    let up = |way: f32| way - angle - std::f32::consts::FRAC_PI_2;
    let north = up(Dir8::N.angle());
    let (s, c) = (trig::sin(north), trig::cos(north));
    for y in -r..=r {
        for x in -r..=r {
            let (fx, fy) = (x as f32 / r as f32, y as f32 / r as f32);
            let d2 = fx * fx + fy * fy;
            if d2 > 1.0 {
                continue;
            }
            let v = if d2 > 0.76 {
                // The brass rim: light from the top left, a dark line inside.
                let lit = if d2 < 0.8 { 3.0 } else { 9.0 - 3.5 * (fx + fy) };
                RAMP_TAN * 16 + lit as u8
            } else {
                let k = 1.0 / 0.87;
                card((fx * c + fy * s) * k, (fy * c - fx * s) * k)
            };
            p.rect(cx + x, cy + y, 1, 1, v);
        }
    }
    let size = (u / 2).max(1);
    // A small dial has no room for letters: the red end is the north.
    let names = if r < 14 * size { 0 } else { 4 };
    for (way, name) in [
        (Dir8::N, "N"),
        (Dir8::E, "E"),
        (Dir8::S, "S"),
        (Dir8::W, "W"),
    ]
    .into_iter()
    .take(names)
    {
        let at = up(way.angle());
        let far = r as f32 * 0.62;
        let x = cx + (trig::cos(at) * far).round() as i32 - 7 * size / 2;
        let y = cy + (trig::sin(at) * far).round() as i32 - 7 * size / 2;
        let ink = if way == Dir8::N { RAMP_RED * 16 + 7 } else { 1 };
        p.text_at(x, y, size, name, ink);
    }
    // The fixed mark, on the rim's top.
    for i in 0..3 * u {
        let half = (3 * u - i) / 2;
        p.rect(cx - half, cy - r - u + i, 2 * half + 1, 1, p.a.c16[15]);
    }
}
