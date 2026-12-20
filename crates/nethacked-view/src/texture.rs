//! Procedural textures, 64 × 64 indexed, made from a hash of coordinates.
//!
//! No random source is used: the same call gives the same pixels everywhere.

use crate::palette::*;
use nethacked_scene::trig;
use nethacked_scene::{AltarAlign, Theme};

pub const SIZE: usize = 64;

/// A 64 × 64 indexed picture. A `cycle` texture animates by turning the
/// shade of each pixel with time (ramps 13 and 14 are cyclic).
#[derive(Clone, Debug)]
pub struct Texture {
    pub px: Vec<u8>,
    pub cycle: bool,
}

impl Texture {
    pub fn from_fn(cycle: bool, f: impl Fn(i32, i32) -> u8) -> Texture {
        let mut px = Vec::with_capacity(SIZE * SIZE);
        for v in 0..SIZE as i32 {
            for u in 0..SIZE as i32 {
                px.push(f(u, v));
            }
        }
        Texture { px, cycle }
    }

    /// The pixel at (u, v), both taken modulo 64.
    #[inline]
    pub fn at(&self, u: i32, v: i32) -> u8 {
        self.px[((v & 63) * 64 + (u & 63)) as usize]
    }

    /// The pixel at (u, v) with the cycle of `phase` applied.
    #[inline]
    pub fn at_t(&self, u: i32, v: i32, phase: u32) -> u8 {
        let p = self.at(u, v);
        if self.cycle && p != KEY {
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
    StairsUp,
    Web,
    Portal,
    Boulder,
    DecalStairs,
    DecalHole,
    DecalTrapDoor,
    DecalPit,
    DecalEngraving,
    DecalTrap,
}

pub const TEX_COUNT: usize = 47;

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
            StairsUp => 37,
            Web => 38,
            Portal => 39,
            Boulder => 40,
            DecalStairs => 41,
            DecalHole => 42,
            DecalTrapDoor => 43,
            DecalPit => 44,
            DecalEngraving => 45,
            DecalTrap => 46,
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

fn bricks(ramp: u8, bh: i32, bw: i32, base: f32, var: f32, seed: u32) -> Texture {
    Texture::from_fn(false, |u, v| {
        let row = v / bh;
        let off = (row & 1) * bw / 2;
        let uu = (u + off).rem_euclid(64);
        let col = uu / bw;
        let edge = v % bh < 1 || uu % bw < 1;
        let b = base + var * (rnd(row, col, seed) - 0.5) + 0.12 * (fbm(u, v, seed) - 0.5);
        shade(ramp, if edge { b * 0.45 } else { b })
    })
}

fn rough(ramp: u8, base: f32, amp: f32, seed: u32) -> Texture {
    Texture::from_fn(false, |u, v| {
        let n = fbm(u, v, seed);
        let grit = rnd(u, v, seed + 7) - 0.5;
        shade(ramp, base + amp * (n - 0.5) + 0.06 * grit)
    })
}

fn tiles(ramp: u8, size: i32, base: f32, var: f32, seed: u32) -> Texture {
    Texture::from_fn(false, |u, v| {
        let (tx, ty) = (u / size, v / size);
        let grout = u % size < 1 || v % size < 1;
        let b = base + var * (rnd(tx, ty, seed) - 0.5) + 0.05 * (rnd(u, v, seed + 3) - 0.5);
        shade(ramp, if grout { b * 0.5 } else { b })
    })
}

fn checker(r1: u8, r2: u8, size: i32, base: f32, seed: u32) -> Texture {
    Texture::from_fn(false, |u, v| {
        let ramp = if (u / size + v / size) & 1 == 0 {
            r1
        } else {
            r2
        };
        shade(ramp, base + 0.08 * (rnd(u, v, seed) - 0.5))
    })
}

fn wall(t: Theme) -> Texture {
    match t {
        Theme::Main => bricks(RAMP_SLATE, 16, 32, 0.75, 0.25, 11),
        Theme::Mines => rough(RAMP_BROWN, 0.42, 0.5, 12),
        Theme::Gehennom => Texture::from_fn(false, |u, v| {
            let n = fbm(u, v, 13);
            let crack = (fbm(u + 20, v + 9, 14) - 0.5).abs() < 0.03;
            shade(RAMP_RED, if crack { 0.8 } else { 0.18 + 0.35 * n })
        }),
        Theme::Knox => bricks(RAMP_TAN, 32, 32, 0.7, 0.2, 15),
        Theme::Sokoban => bricks(RAMP_BROWN, 8, 16, 0.5, 0.3, 16),
    }
}

fn floor(t: Theme) -> Texture {
    match t {
        Theme::Main => tiles(RAMP_GRAY, 32, 0.55, 0.18, 21),
        Theme::Mines => rough(RAMP_TAN, 0.32, 0.4, 22),
        Theme::Gehennom => Texture::from_fn(false, |u, v| {
            let spark = rnd(u, v, 24) > 0.985;
            let t = tiles(RAMP_RED, 32, 0.22, 0.1, 23).at(u, v);
            if spark {
                shade(RAMP_ORANGE, 0.8)
            } else {
                t
            }
        }),
        Theme::Knox => checker(RAMP_TAN, RAMP_YELLOW, 16, 0.5, 25),
        Theme::Sokoban => checker(RAMP_TAN, RAMP_BROWN, 16, 0.45, 26),
    }
}

fn ceiling(t: Theme) -> Texture {
    match t {
        Theme::Main => Texture::from_fn(false, |u, v| {
            let beam = u % 32 < 3 || v % 32 < 3;
            shade(
                RAMP_GRAY,
                if beam { 0.16 } else { 0.28 } + 0.05 * fbm(u, v, 31),
            )
        }),
        Theme::Mines => rough(RAMP_BROWN, 0.2, 0.3, 32),
        Theme::Gehennom => rough(RAMP_RED, 0.14, 0.2, 33),
        Theme::Knox => tiles(RAMP_YELLOW, 32, 0.28, 0.1, 34),
        Theme::Sokoban => Texture::from_fn(false, |u, v| {
            let plank = u % 16 < 1;
            shade(
                RAMP_BROWN,
                if plank { 0.12 } else { 0.28 } + 0.1 * rnd(u / 16, v / 8, 35),
            )
        }),
    }
}

fn door() -> Texture {
    Texture::from_fn(false, |u, v| {
        let plank = u % 16 < 1;
        let band = (6..10).contains(&(v % 32)) || (22..26).contains(&(v % 32));
        let grain = fbm(u * 4, v / 2, 41);
        if band {
            shade(RAMP_SLATE, 0.35 + 0.1 * rnd(u, v, 42))
        } else {
            shade(
                RAMP_BROWN,
                if plank { 0.2 } else { 0.5 } + 0.2 * (grain - 0.5),
            )
        }
    })
}

fn bars() -> Texture {
    Texture::from_fn(false, |u, v| {
        let bar = u % 10 < 3;
        let rail = !(4..60).contains(&v);
        if bar || rail {
            shade(
                RAMP_SLATE,
                0.3 + 0.35 * (1.0 - (u % 10) as f32 / 3.0).clamp(0.0, 1.0),
            )
        } else {
            KEY
        }
    })
}

fn tree() -> Texture {
    Texture::from_fn(false, |u, v| {
        let n = fbm(u, v, 51);
        let leaf = noise(u as f32 / 5.0, v as f32 / 5.0, 12, 52);
        if v > 44 && (24..40).contains(&u) {
            shade(RAMP_BROWN, 0.3 + 0.2 * rnd(u, v / 4, 53))
        } else if leaf > 0.42 {
            shade(RAMP_GREEN, 0.15 + 0.4 * n)
        } else {
            shade(RAMP_MOSS, 0.15 + 0.3 * n)
        }
    })
}

fn waves(ramp_phase: f32, seed: u32) -> Texture {
    Texture::from_fn(true, |u, v| {
        let w = (trig::sin(u as f32 / 64.0 * std::f32::consts::TAU * 2.0)
            + trig::sin(v as f32 / 64.0 * std::f32::consts::TAU * 3.0))
            * 0.5
            + 3.0 * (fbm(u, v, seed) - 0.5);
        let s = ((w * 4.0 + ramp_phase) as i32).rem_euclid(16);
        (if ramp_phase > 100.0 {
            RAMP_LAVA
        } else {
            RAMP_WATER
        } * 16)
            + s as u8
    })
}

fn ice() -> Texture {
    Texture::from_fn(false, |u, v| {
        let crack = (fbm(u, v, 61) - 0.5).abs() < 0.025;
        shade(
            RAMP_CYAN,
            if crack {
                0.9
            } else {
                0.35 + 0.25 * fbm(u, v, 62)
            },
        )
    })
}

fn cloud() -> Texture {
    Texture::from_fn(false, |u, v| shade(RAMP_GRAY, 0.5 + 0.5 * fbm(u, v, 71)))
}

fn sky() -> Texture {
    Texture::from_fn(false, |u, v| {
        let c = noise(u as f32 / 10.0, v as f32 / 6.0, 6, 81);
        if c > 0.62 {
            shade(RAMP_GRAY, 0.7 + 0.3 * c)
        } else {
            shade(RAMP_BLUE, 0.45 + 0.4 * (v as f32 / 64.0))
        }
    })
}

/// Builds one texture of the set.
pub fn build(id: TexId) -> Texture {
    use TexId::*;
    match id {
        Wall(t) => wall(t),
        Floor(t) => floor(t),
        Ceil(t) => ceiling(t),
        Corridor => rough(RAMP_TAN, 0.26, 0.35, 91),
        Rock => rough(RAMP_SLATE, 0.14, 0.2, 92),
        Door => door(),
        Bars => bars(),
        Tree => tree(),
        Pool => waves(0.0, 93),
        Lava => waves(200.0, 94),
        Ice => ice(),
        Cloud => cloud(),
        Water => waves(3.0, 95),
        LavaWall => waves(210.0, 96),
        Sky => sky(),
        other => crate::art::build(other),
    }
}
