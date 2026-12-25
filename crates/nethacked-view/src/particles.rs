//! What effects are made of: small blocks, worked out and not drawn by hand.
//!
//! A particle has no memory. Where it is and what colour it has follow from
//! its number, its square and the time alone, so the same moment always
//! gives the same picture. Blocks sit on a grid of 1/64 of a square, a
//! texel of the walls, and take their colours from the palette's
//! ramps, so an effect looks cut from the same stone as the world.

use crate::palette::*;
use crate::texture::rnd;
use nethacked_scene::trig;
use nethacked_scene::{Blast, Pos, Ray};

/// The side of the smallest block, in squares.
pub const GRAIN: f32 = 1.0 / 64.0;
const TAU: f32 = std::f32::consts::TAU;

/// One block of an effect, drawn as a billboard of one colour.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Fx {
    pub x: f32,
    pub y: f32,
    /// Height of the centre above the floor, in squares.
    pub float: f32,
    /// Side in squares: a whole number of [`GRAIN`]s.
    pub size: f32,
    /// Palette index.
    pub color: u8,
}

/// A place in the world: x, y and height.
type At = (f32, f32, f32);

fn block(at: At, grains: f32, color: u8) -> Fx {
    let snap = |v: f32| (v / GRAIN).floor() * GRAIN + GRAIN / 2.0;
    Fx {
        x: snap(at.0),
        y: snap(at.1),
        float: snap(at.2.clamp(GRAIN, 1.0 - GRAIN)),
        size: grains.round().max(1.0) * GRAIN,
        color,
    }
}

/// Chance number `k` of particle `i`, 0 to 1.
fn chance(i: u32, k: u32, seed: u32) -> f32 {
    rnd(i as i32, k as i32, seed)
}

/// The colour at age `f` (0 to 1) of something that cools through `ramps`,
/// bright until the last, which darkens.
fn cooled(ramps: &[u8], f: f32) -> u8 {
    let at = f.clamp(0.0, 0.999) * ramps.len() as f32;
    let i = at as usize;
    let fall = if i + 1 == ramps.len() { 9.0 } else { 3.0 };
    // The brightest purple is the key colour: 14 is as bright as it gets.
    let shade = 14.9 - (at - i as f32) * fall;
    ramps[i] * 16 + shade as u8
}

/// The colours a ray goes through from its birth to its end.
fn ray_ramps(r: Ray) -> &'static [u8] {
    match r {
        Ray::MagicMissile => &[RAMP_GRAY, RAMP_MAGENTA, RAMP_PURPLE],
        Ray::Fire => &[RAMP_YELLOW, RAMP_ORANGE, RAMP_RED],
        Ray::Cold => &[RAMP_GRAY, RAMP_CYAN, RAMP_BLUE],
        Ray::Sleep => &[RAMP_CYAN, RAMP_BLUE, RAMP_SLATE],
        Ray::Death => &[RAMP_PURPLE, RAMP_PURPLE],
        Ray::Lightning => &[RAMP_GRAY, RAMP_YELLOW],
        Ray::PoisonGas => &[RAMP_GREEN, RAMP_MOSS],
        Ray::Acid => &[RAMP_YELLOW, RAMP_GREEN, RAMP_MOSS],
    }
}

fn blast_ramps(b: Blast) -> &'static [u8] {
    match b {
        Blast::Dark => &[RAMP_PURPLE, RAMP_SLATE],
        Blast::Noxious => &[RAMP_GREEN, RAMP_MOSS],
        Blast::Muddy => &[RAMP_TAN, RAMP_BROWN],
        Blast::Wet => &[RAMP_GRAY, RAMP_CYAN, RAMP_BLUE],
        Blast::Magical => &[RAMP_GRAY, RAMP_MAGENTA, RAMP_PURPLE],
        Blast::Fiery => &[RAMP_YELLOW, RAMP_ORANGE, RAMP_RED],
        Blast::Frosty => &[RAMP_GRAY, RAMP_CYAN, RAMP_SLATE],
    }
}

/// The point `s` squares along a path, and the way it goes there.
pub fn along(path: &[Pos], s: f32) -> ((f32, f32), (f32, f32)) {
    let last = path.len().saturating_sub(1);
    let i = (s.max(0.0) as usize).min(last);
    let (a, b) = (path[i], path[(i + 1).min(last)]);
    let f = (s - i as f32).clamp(0.0, 1.0);
    let d = (b.x as f32 - a.x as f32, b.y as f32 - a.y as f32);
    let at = (a.x as f32 + 0.5 + d.0 * f, a.y as f32 + 0.5 + d.1 * f);
    // At the end, and where a ray bounced, the way is the last one's.
    let from = path[i.saturating_sub(1)];
    let way = if d == (0.0, 0.0) {
        (a.x as f32 - from.x as f32, a.y as f32 - from.y as f32)
    } else {
        d
    };
    (at, way)
}

/// How many blocks a ray leaves in a square.
const PER_SQUARE: u32 = 56;

/// A ray whose head has gone `t` ms at `step` ms a square; what it leaves
/// behind lives `life` ms.
pub fn beam(ray: Ray, path: &[Pos], t: u32, step: u32, life: u32) -> Vec<Fx> {
    let ramps = ray_ramps(ray);
    let mut out = Vec::new();
    for i in 0..path.len() as u32 * PER_SQUARE {
        let s = i as f32 / PER_SQUARE as f32;
        let age = t as f32 - s * step as f32;
        let f = age / life as f32;
        if !(0.0..1.0).contains(&f) {
            continue;
        }
        let ((x, y), way) = along(path, s);
        let (side, z, grains) = shape(ray, i, s, f, t);
        let at = (x - way.1 * side, y + way.0 * side, z);
        // Death is a hole in the light with a purple rim.
        let color = if ray == Ray::Death && i % 3 != 0 {
            0
        } else {
            cooled(ramps, f)
        };
        out.push(block(at, grains, color));
    }
    out
}

/// Where block `i` of a ray is across its path and over the floor at age
/// `f`, and how many grains wide.
fn shape(ray: Ray, i: u32, s: f32, f: f32, t: u32) -> (f32, f32, f32) {
    let r = |k| chance(i, k, 7);
    let (a, b) = (r(0) * 2.0 - 1.0, r(1) * 2.0 - 1.0);
    match ray {
        // Tongues that climb and thin out.
        Ray::Fire => (
            a * 0.14 * (1.0 + f),
            0.42 + b * 0.1 + f * (0.15 + 0.35 * r(2)),
            5.0 * (1.0 - f) + 1.0,
        ),
        // Splinters that hang, then drop.
        Ray::Cold => (
            a * 0.2,
            0.5 + b * 0.16 - f * f * 0.3,
            if i % 5 == 0 { 4.0 } else { 1.0 + r(4) },
        ),
        // One jagged line, another every few moments.
        Ray::Lightning => {
            let beat = t / 45;
            let knot = |k: f32, n| chance(k as u32, n + beat * 2, 31) - 0.5;
            let (k, g) = ((s * 4.0).floor(), (s * 4.0).fract());
            let bend = |n| knot(k, n) * (1.0 - g) + knot(k + 1.0, n) * g;
            (bend(0) * 0.42, 0.5 + bend(1) * 0.42, 2.0 - f)
        }
        // Slow waves, one over the other.
        Ray::Sleep => {
            let turn = s * TAU * 0.75 + (i % 2) as f32 * TAU / 2.0 - f;
            (
                trig::cos(turn) * 0.08,
                0.5 + trig::sin(turn) * (0.1 + 0.12 * f),
                3.0 - 2.0 * f,
            )
        }
        Ray::Death => (
            a * 0.12 * (1.0 - f),
            0.5 + b * 0.13 * (1.0 - f),
            5.0 - 3.0 * f,
        ),
        // Puffs that swell.
        Ray::PoisonGas => (
            a * (0.12 + 0.2 * f),
            0.42 + b * (0.12 + 0.15 * f),
            3.0 + 5.0 * f * r(2),
        ),
        // Drops that fall to the floor.
        Ray::Acid => (a * 0.1, 0.5 + b * 0.06 - f * f * 0.48 * r(2), 2.0 + r(3)),
        // Two threads wound round the path.
        Ray::MagicMissile => {
            let turn = s * TAU + (i % 2) as f32 * TAU / 2.0 + t as f32 * 0.01;
            let wide = 0.13 + 0.05 * f;
            (
                trig::cos(turn) * wide,
                0.5 + trig::sin(turn) * wide,
                3.0 - 2.0 * f,
            )
        }
    }
}

/// A blast over the squares round `at`, at `f` of its time: a ball that
/// swells fast and slows, and leaves smoke.
pub fn explosion(blast: Blast, at: Pos, f: f32) -> Vec<Fx> {
    const BLOCKS: u32 = 700;
    let ramps = blast_ramps(blast);
    let (cx, cy) = (at.x as f32 + 0.5, at.y as f32 + 0.5);
    let reach = 1.45 * (1.0 - (1.0 - f) * (1.0 - f));
    let wet = matches!(blast, Blast::Wet | Blast::Muddy);
    (0..BLOCKS)
        .filter_map(|i| {
            let r = |k| chance(i, k, 53);
            // Each block has a life of its own, so the ball frays.
            let age = f / (0.55 + 0.45 * r(3));
            if age >= 1.0 {
                return None;
            }
            let (turn, up) = (r(0) * TAU, r(1) * 2.0 - 1.0);
            let far = reach * (0.35 + 0.65 * r(2));
            let flat = (1.0 - up * up).max(0.0).sqrt();
            let drift = if wet { -0.5 * f * f } else { 0.25 * f * f };
            let place = (
                cx + trig::cos(turn) * flat * far,
                cy + trig::sin(turn) * flat * far,
                0.45 + up * far * 0.45 + drift,
            );
            let smoke = i % 5 == 0 && age > 0.5;
            let color = if smoke {
                RAMP_GRAY * 16 + 6 - (age * 4.0) as u8
            } else {
                cooled(ramps, age * 0.8 + 0.2 * r(4))
            };
            let grains = if smoke { 6.0 } else { 7.0 * (1.0 - age) + 1.0 };
            Some(block(place, grains, color))
        })
        .collect()
}

/// Chips of rock from a digging beam: each square's fly when the head gets
/// there and fall.
pub fn dig(path: &[Pos], t: u32, step: u32, life: u32) -> Vec<Fx> {
    const CHIPS: u32 = 30;
    let mut out = Vec::new();
    for i in 0..path.len() as u32 * CHIPS {
        let s = i / CHIPS;
        let f = (t as f32 - (s * step) as f32) / life as f32;
        if !(0.0..1.0).contains(&f) {
            continue;
        }
        let r = |k| chance(i, k, 97);
        let ((x, y), _) = along(path, s as f32);
        let ramp = if i % 3 == 0 { RAMP_TAN } else { RAMP_SLATE };
        out.push(block(
            (
                x + (r(0) - 0.5) * (0.3 + 0.7 * f),
                y + (r(1) - 0.5) * (0.3 + 0.7 * f),
                0.3 + 0.4 * r(2) + f * 0.3 - f * f * 0.9,
            ),
            1.0 + 2.0 * r(3),
            ramp * 16 + 6 + (r(4) * 8.0) as u8,
        ));
    }
    out
}

/// A resistance's sparkle: two rings that go round the square, one up and
/// one down.
pub fn shield(at: Pos, f: f32) -> Vec<Fx> {
    const BLOCKS: u32 = 48;
    (0..BLOCKS)
        .map(|i| {
            let ring = i % 2;
            let turn = i as f32 / BLOCKS as f32 * TAU + f * 3.0;
            let z = if ring == 0 { f } else { 1.0 - f };
            let lit = (i / 2 + (f * 12.0) as u32) % 4 == 0;
            block(
                (
                    at.x as f32 + 0.5 + trig::cos(turn) * 0.36,
                    at.y as f32 + 0.5 + trig::sin(turn) * 0.36,
                    0.1 + 0.75 * z,
                ),
                if lit { 2.0 } else { 1.0 },
                if lit { RAMP_GRAY } else { RAMP_CYAN } * 16 + 14,
            )
        })
        .collect()
}

/// A blow that landed on `at`, seen from `eye`: sparks off the near side of
/// what stands there. One that killed throws more, and dust
/// off the floor, under what falls (`fall.rs`).
pub fn strike(at: Pos, lethal: bool, eye: (f32, f32), f: f32) -> Vec<Fx> {
    let (cx, cy) = (at.x as f32 + 0.5, at.y as f32 + 0.5);
    let (dx, dy) = (eye.0 - cx, eye.1 - cy);
    let d = (dx * dx + dy * dy).sqrt().max(0.01);
    let near = 0.3f32.min(d * 0.5);
    let (ux, uy) = (dx / d, dy / d);
    (0..if lethal { 130 } else { 48 })
        .filter_map(|i: u32| {
            let r = |k| chance(i, k, 11 + at.x as u32 * 80 + at.y as u32);
            let age = f / (0.6 + 0.4 * r(3));
            if age >= 1.0 {
                return None;
            }
            let dust = i >= 70;
            let (out, up) = ((r(0) - 0.5) * age, (r(1) - 0.2) * age);
            let place = (
                cx + ux * near - uy * out,
                cy + uy * near + ux * out,
                if dust {
                    0.02 + 0.1 * r(2) + r(1) * age * 0.12
                } else {
                    0.42 + up * 0.7 - age * age * 0.45
                },
            );
            let color = if dust {
                RAMP_SLATE * 16 + 10 - (age * 6.0) as u8
            } else {
                cooled(&[RAMP_YELLOW, RAMP_ORANGE, RAMP_RED], age)
            };
            let grains = if dust {
                1.0 + 1.5 * age
            } else {
                3.0 - 2.0 * age
            };
            Some(block(place, grains, color))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAYS: [Ray; 8] = [
        Ray::MagicMissile,
        Ray::Fire,
        Ray::Cold,
        Ray::Sleep,
        Ray::Death,
        Ray::Lightning,
        Ray::PoisonGas,
        Ray::Acid,
    ];
    const BLASTS: [Blast; 7] = [
        Blast::Dark,
        Blast::Noxious,
        Blast::Muddy,
        Blast::Wet,
        Blast::Magical,
        Blast::Fiery,
        Blast::Frosty,
    ];

    /// Every block of every effect is on the grid, in the room, and of a
    /// colour that is drawn.
    #[test]
    fn blocks_keep_to_the_grid_and_the_palette() {
        let path: Vec<Pos> = [3, 4, 5, 5, 4].map(|x| Pos::new(x, 2)).to_vec();
        let at = Pos::new(4, 4);
        for k in 0..20u32 {
            let f = k as f32 / 20.0;
            let mut all = shield(at, f);
            all.extend(dig(&path, k * 20, 20, 240));
            all.extend(strike(at, k % 2 == 0, (4.5, 7.5), f));
            for r in RAYS {
                all.extend(beam(r, &path, k * 20, 25, 240));
            }
            for b in BLASTS {
                all.extend(explosion(b, at, f));
            }
            for p in all {
                let on = |v: f32| ((v / GRAIN - 0.5) - (v / GRAIN - 0.5).round()).abs() < 1e-3;
                assert!(on(p.x) && on(p.y) && on(p.float), "{p:?}");
                assert!((p.size / GRAIN).fract() == 0.0 && p.size > 0.0, "{p:?}");
                assert!((0.0..=1.0).contains(&p.float), "{p:?}");
                assert_ne!(p.color, KEY);
            }
        }
    }

    #[test]
    fn a_ray_is_nothing_before_it_starts_and_after_it_fades() {
        let path = [Pos::new(1, 1), Pos::new(2, 1)];
        for r in RAYS {
            assert!(beam(r, &path, 30, 25, 200).len() > 10, "{r:?}");
            assert!(beam(r, &path, 2 * 25 + 200, 25, 200).is_empty(), "{r:?}");
        }
    }
}
