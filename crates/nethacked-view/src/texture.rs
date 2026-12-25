//! Procedural textures, 64 × 64 indexed, made from a hash of coordinates.
//!
//! No random source is used: the same call gives the same pixels everywhere.

use crate::palette::*;
use nethacked_scene::{AltarAlign, Theme};

pub const SIZE: usize = 64;
/// Deterministic variants per texture slot, picked by cell coordinates.
pub const VARIANTS: usize = 4;

/// A 64 × 64 indexed picture. A `cycle` texture animates pixels in the cyclic
/// ramps (`RAMP_LAVA`, `RAMP_WATER`) while leaving rock/mortar pixels steady.
#[derive(Clone, Debug)]
pub struct Texture {
    pub px: Vec<u8>,
    pub cycle: bool,
    /// The same at the grid of the world (`paint.rs`).
    pub world: Option<World>,
}

/// A picture at the grid of the world: `n` pixels a side, the first row that
/// is not clear being `top`.
#[derive(Clone, Debug)]
pub struct World {
    pub n: usize,
    pub px: Vec<u8>,
    pub top: usize,
}

impl Texture {
    pub fn from_fn(cycle: bool, f: impl Fn(i32, i32) -> u8) -> Texture {
        let mut px = Vec::with_capacity(SIZE * SIZE);
        for v in 0..SIZE as i32 {
            for u in 0..SIZE as i32 {
                px.push(f(u, v));
            }
        }
        Texture {
            px,
            cycle,
            world: None,
        }
    }

    /// The pixel at (u, v), both taken modulo 64.
    #[inline]
    pub fn at(&self, u: i32, v: i32) -> u8 {
        self.px[((v & 63) * 64 + (u & 63)) as usize]
    }

    /// Draws the texture over `canvas`, its top-left corner at `(x0, y0)`,
    /// scaled to `side` pixels by nearest neighbour (up or down). A `KEY`
    /// pixel stays clear. Both coordinates and the size may hang over the
    /// canvas's edges; nothing outside is touched.
    pub fn blit(&self, canvas: &mut crate::render::Canvas, x0: i32, y0: i32, side: i32) {
        if side <= 0 {
            return;
        }
        for yy in 0..side {
            let y = y0 + yy;
            if y < 0 || y >= canvas.height as i32 {
                continue;
            }
            for xx in 0..side {
                let x = x0 + xx;
                if x < 0 || x >= canvas.width as i32 {
                    continue;
                }
                let v = self.at((xx * SIZE as i32) / side, (yy * SIZE as i32) / side);
                if v != KEY {
                    canvas.pixels[y as usize * canvas.width + x as usize] = v;
                }
            }
        }
    }

    /// The pixel at (u, v) with the cycle of `phase` applied to cyclic ramps.
    #[inline]
    pub fn at_t(&self, u: i32, v: i32, phase: u32) -> u8 {
        let p = self.at(u, v);
        let ramp = p >> 4;
        if self.cycle && p != KEY && (ramp == RAMP_LAVA || ramp == RAMP_WATER) {
            (p & 0xF0) | ((p as u32 + phase) & 0x0F) as u8
        } else {
            p
        }
    }
}

/// Every texture of the built-in set.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TexId {
    Wall(Theme),
    Floor(Theme),
    Ceil(Theme),
    Corridor,
    Rock,
    Door,
    Bars,
    Tree,
    Pool,
    Lava,
    Ice,
    Cloud,
    Water,
    LavaWall,
    Sky,
    Altar(AltarAlign),
    Fountain,
    Throne,
    Sink,
    Grave,
    Ladder,
    Web,
    Portal,
    Boulder,
    DecalHole,
    DecalTrapDoor,
    DecalPit,
    DecalEngraving,
    DecalTrap,
}

pub const TEX_COUNT: usize = 45;

impl TexId {
    pub fn index(self) -> usize {
        use TexId::*;
        match self {
            Wall(t) => t as usize,
            Floor(t) => 5 + t as usize,
            Ceil(t) => 10 + t as usize,
            Corridor => 15,
            Rock => 16,
            Door => 17,
            Bars => 18,
            Tree => 19,
            Pool => 20,
            Lava => 21,
            Ice => 22,
            Cloud => 23,
            Water => 24,
            LavaWall => 25,
            Sky => 26,
            Altar(a) => 27 + a as usize,
            Fountain => 32,
            Throne => 33,
            Sink => 34,
            Grave => 35,
            Ladder => 36,
            Web => 37,
            Portal => 38,
            Boulder => 39,
            DecalHole => 40,
            DecalTrapDoor => 41,
            DecalPit => 42,
            DecalEngraving => 43,
            DecalTrap => 44,
        }
    }
}

pub const THEMES: [Theme; 5] = [
    Theme::Main,
    Theme::Mines,
    Theme::Gehennom,
    Theme::Knox,
    Theme::Sokoban,
];

/// A hash of (x, y, seed).
pub fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// A hash as a float in [0, 1).
pub fn rnd(x: i32, y: i32, seed: u32) -> f32 {
    (hash(x, y, seed) >> 8) as f32 / (1u32 << 24) as f32
}

/// Value noise in [0, 1) that tiles with `period` lattice squares.
pub fn noise(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    let (x0, y0) = (u.floor(), v.floor());
    let (fx, fy) = (u - x0, v - y0);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let p = |dx: i32, dy: i32| {
        rnd(
            (x0 as i32 + dx).rem_euclid(period),
            (y0 as i32 + dy).rem_euclid(period),
            seed,
        )
    };
    let a = p(0, 0) + (p(1, 0) - p(0, 0)) * sx;
    let b = p(0, 1) + (p(1, 1) - p(0, 1)) * sx;
    a + (b - a) * sy
}

/// Three octaves of tiling noise over a 64 × 64 texture, in [0, 1).
pub fn fbm(u: i32, v: i32, seed: u32) -> f32 {
    let (uf, vf) = (u as f32, v as f32);
    0.55 * noise(uf / 16.0, vf / 16.0, 4, seed)
        + 0.3 * noise(uf / 8.0, vf / 8.0, 8, seed + 1)
        + 0.15 * noise(uf / 4.0, vf / 4.0, 16, seed + 2)
}

/// Seamless periodic 2D Worley cellular noise over 64 × 64.
/// Returns `(d1, d2, cell_hash)` where distances are in cell units.
pub fn worley(u: i32, v: i32, cells: i32, seed: u32) -> (f32, f32, u32) {
    let fx = (u.rem_euclid(64) as f32 + 0.5) * cells as f32 / 64.0;
    let fy = (v.rem_euclid(64) as f32 + 0.5) * cells as f32 / 64.0;
    let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
    let (mut d1, mut d2, mut id) = (f32::MAX, f32::MAX, 0u32);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let cx = (ix + dx).rem_euclid(cells);
            let cy = (iy + dy).rem_euclid(cells);
            let px = (ix + dx) as f32 + 0.15 + 0.7 * rnd(cx, cy, seed);
            let py = (iy + dy) as f32 + 0.15 + 0.7 * rnd(cx, cy, seed + 17);
            let (ex, ey) = (px - fx, py - fy);
            let d = (ex * ex + ey * ey).sqrt();
            if d < d1 {
                d2 = d1;
                d1 = d;
                id = hash(cx, cy, seed + 31);
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    (d1, d2, id)
}

/// Builds variant `variant` (0..`VARIANTS`) of `id`.
pub fn build_variant(id: TexId, variant: usize) -> Texture {
    crate::proc_tex::build_variant(id, variant)
}

/// Builds variant 0 of `id`.
pub fn build(id: TexId) -> Texture {
    build_variant(id, 0)
}
