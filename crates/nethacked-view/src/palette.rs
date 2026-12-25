//! The 256-colour palette and the colour maps.
//!
//! The palette is 16 ramps of 16 shades; index = ramp * 16 + shade. Ramps 13
//! (lava) and 14 (water) are cyclic: the renderer cycles their shades for
//! animation. Index 255 is the key colour of masked art, never drawn.
//! A colour map takes an index to an index: light, memory, stone and the rest.

use nethacked_scene::trig;

/// The index that means "nothing here" in masked art.
pub const KEY: u8 = 255;

/// The colour maps, by position in `Assets::maps`.
pub mod map {
    /// 32 light levels: 0 is dark, 31 is full.
    pub const LIGHT: usize = 0;
    /// 32 levels of memory: dim and cool.
    pub const MEMORY: usize = 32;
    pub const STONE: usize = 64;
    pub const SENSED: usize = 65;
    pub const DARK: usize = 66;
    pub const GAS: usize = 67;
    pub const UNDER: usize = 68;
    pub const BLACK: usize = 69;
    pub const COUNT: usize = 70;
}

pub const RAMP_GRAY: u8 = 0;
pub const RAMP_BROWN: u8 = 1;
pub const RAMP_RED: u8 = 2;
pub const RAMP_GREEN: u8 = 3;
pub const RAMP_BLUE: u8 = 4;
pub const RAMP_YELLOW: u8 = 5;
pub const RAMP_MAGENTA: u8 = 6;
pub const RAMP_CYAN: u8 = 7;
pub const RAMP_ORANGE: u8 = 8;
pub const RAMP_SLATE: u8 = 9;
pub const RAMP_TAN: u8 = 10;
pub const RAMP_FLESH: u8 = 11;
pub const RAMP_MOSS: u8 = 12;
pub const RAMP_LAVA: u8 = 13;
pub const RAMP_WATER: u8 = 14;
pub const RAMP_PURPLE: u8 = 15;

const BASE: [[f32; 3]; 16] = [
    [240.0, 240.0, 240.0],
    [200.0, 130.0, 60.0],
    [240.0, 50.0, 40.0],
    [60.0, 220.0, 70.0],
    [60.0, 90.0, 240.0],
    [250.0, 230.0, 60.0],
    [230.0, 60.0, 220.0],
    [60.0, 230.0, 230.0],
    [250.0, 140.0, 30.0],
    [150.0, 160.0, 190.0],
    [230.0, 200.0, 150.0],
    [240.0, 180.0, 150.0],
    [110.0, 150.0, 60.0],
    [90.0, 10.0, 0.0],
    [10.0, 40.0, 120.0],
    [150.0, 70.0, 220.0],
];
const CYCLE_TO: [[f32; 3]; 2] = [[255.0, 200.0, 40.0], [90.0, 170.0, 255.0]];

/// The palette: 16 ramps of 16 shades.
pub fn palette() -> [[u8; 3]; 256] {
    let mut p = [[0u8; 3]; 256];
    for ramp in 0..16usize {
        for s in 0..16usize {
            let mut c = [0.0f32; 3];
            if (13..=14).contains(&ramp) {
                let t = 1.0 - (s as f32 - 8.0).abs() / 8.0;
                let to = CYCLE_TO[ramp - 13];
                for (k, ck) in c.iter_mut().enumerate() {
                    *ck = BASE[ramp][k] + (to[k] - BASE[ramp][k]) * t;
                }
            } else {
                let f = trig::powf(s as f32 / 15.0, 1.15);
                for (k, ck) in c.iter_mut().enumerate() {
                    *ck = BASE[ramp][k] * f;
                }
            }
            p[ramp * 16 + s] = [c[0] as u8, c[1] as u8, c[2] as u8];
        }
    }
    p[0] = [0, 0, 0];
    p[KEY as usize] = [255, 0, 255];
    p
}

/// The palette entry nearest to `rgb`, never the key colour.
pub fn nearest(pal: &[[u8; 3]; 256], rgb: [f32; 3]) -> u8 {
    let mut best = 0usize;
    let mut best_d = f32::MAX;
    for (i, c) in pal.iter().enumerate().take(255) {
        let d: f32 = (0..3)
            .map(|k| {
                let e = c[k] as f32 - rgb[k];
                e * e
            })
            .sum();
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best as u8
}

pub(crate) fn luma(c: [f32; 3]) -> f32 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

fn scaled(c: [f32; 3], f: [f32; 3]) -> [f32; 3] {
    [c[0] * f[0], c[1] * f[1], c[2] * f[2]]
}

/// What colour `c` becomes under colour map `m`.
fn transform(m: usize, c: [f32; 3]) -> [f32; 3] {
    let l = luma(c);
    match m {
        0..=31 => {
            let f = trig::powf(m as f32 / 31.0, 1.1);
            scaled(c, [f, f, f])
        }
        32..=63 => {
            let f = ((m - 32) as f32 / 31.0) * 0.6;
            let g = [
                c[0] * 0.35 + l * 0.65,
                c[1] * 0.35 + l * 0.65,
                c[2] * 0.35 + l * 0.65,
            ];
            scaled(g, [f * 0.8, f * 0.95, f * 1.25])
        }
        map::STONE => [l * 0.8 + 25.0, l * 0.8 + 25.0, l * 0.8 + 30.0],
        map::SENSED => [c[0] * 0.5, c[1] * 0.5 + 90.0, c[2] * 0.5 + 110.0],
        map::DARK => scaled(c, [0.38, 0.3, 0.24]),
        map::GAS => [c[0] * 0.5 + 15.0, c[1] * 0.5 + 110.0, c[2] * 0.5 + 15.0],
        map::UNDER => scaled(c, [0.35, 0.8, 1.25]),
        _ => [0.0; 3],
    }
}

/// All the colour maps, index to index.
pub fn build_maps(pal: &[[u8; 3]; 256]) -> Vec<[u8; 256]> {
    let mut maps = vec![[0u8; 256]; map::COUNT];
    for (m, table) in maps.iter_mut().enumerate() {
        for i in 0..255usize {
            let c = [pal[i][0] as f32, pal[i][1] as f32, pal[i][2] as f32];
            let t = transform(m, c);
            table[i] = if m == map::BLACK { 0 } else { nearest(pal, t) };
        }
        table[KEY as usize] = KEY;
    }
    maps
}

/// C's sixteen colours (`CLR_BLACK` to `CLR_WHITE`) as palette indices.
pub fn c16(pal: &[[u8; 3]; 256]) -> [u8; 16] {
    const RGB: [[f32; 3]; 16] = [
        [60.0, 60.0, 100.0],
        [190.0, 30.0, 30.0],
        [30.0, 170.0, 40.0],
        [170.0, 100.0, 30.0],
        [50.0, 70.0, 220.0],
        [180.0, 40.0, 180.0],
        [30.0, 170.0, 170.0],
        [170.0, 170.0, 170.0],
        [110.0, 110.0, 110.0],
        [250.0, 120.0, 40.0],
        [90.0, 250.0, 90.0],
        [250.0, 240.0, 60.0],
        [110.0, 140.0, 255.0],
        [250.0, 110.0, 250.0],
        [100.0, 250.0, 250.0],
        [255.0, 255.0, 255.0],
    ];
    let mut out = [0u8; 16];
    for (o, rgb) in out.iter_mut().zip(RGB) {
        *o = nearest(pal, rgb);
    }
    out
}

/// The palette index of shade `b` (0 to 1) in `ramp`.
pub fn shade(ramp: u8, b: f32) -> u8 {
    ramp * 16 + (b.clamp(0.0, 1.0) * 15.0 + 0.5) as u8
}

/// The palette with its hues turned by `phase` (0 to 1), for hallucination.
pub fn hue_turned(pal: &[[u8; 3]; 256], phase: f32) -> [[u8; 3]; 256] {
    let a = phase * std::f32::consts::TAU;
    let (s, c) = (trig::sin(a), trig::cos(a));
    let mut out = *pal;
    let k = 1.0 / 3.0;
    let v = (1.0 - c) * k;
    let w = 0.57735 * s;
    for (o, p) in out.iter_mut().zip(pal.iter()).take(255) {
        let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
        let nr = r * (c + v) + g * (v - w) + b * (v + w);
        let ng = r * (v + w) + g * (c + v) + b * (v - w);
        let nb = r * (v - w) + g * (v + w) + b * (c + v);
        *o = [
            nr.clamp(0.0, 255.0) as u8,
            ng.clamp(0.0, 255.0) as u8,
            nb.clamp(0.0, 255.0) as u8,
        ];
    }
    out
}
