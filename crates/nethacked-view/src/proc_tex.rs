//! Rich procedural 64 × 64 textures with four seamless variants per slot.
//!
//! All course and slab boundaries stay aligned across variants so neighbouring
//! cells join cleanly without mismatched mortar rows. No libm calls are used.

use crate::palette::*;
use crate::texture::{fbm, noise, rnd, worley, TexId, Texture};
use nethacked_scene::{trig, Theme};

fn wobble_row(u: i32, row: i32, seed: u32) -> i32 {
    if rnd(u / 4, row, seed) > 0.86 {
        1
    } else {
        0
    }
}

fn crack_hit(u: i32, v: i32, seed: u32, thresh: f32) -> bool {
    let n = fbm(u.wrapping_add(19), v.wrapping_add(7), seed);
    (n - 0.5).abs() < thresh
}

/// Beveled ashlar stone masonry with recessed mortar, highlights, shadows,
/// optional damp moss, and variant-specific wear and cracks.
#[allow(clippy::too_many_arguments)]
fn ashlar_wall(
    ramp: u8,
    moss: bool,
    bh: i32,
    bw: i32,
    base: f32,
    var: f32,
    seed: u32,
    variant: usize,
) -> Texture {
    let vs = seed + variant as u32 * 53;
    Texture::from_fn(false, |u, v| {
        let row = v / bh;
        let off = (row & 1) * (bw / 2);
        let uu = (u + off).rem_euclid(64);
        let col = uu / bw;
        let (lu, lv) = (uu % bw, v % bh);
        let mortar = lv == 0 || lu == 0 || (lv == 1 && wobble_row(u, row, seed) == 1);
        let n = fbm(u, v, seed) - 0.5;
        let grit = rnd(u, v, vs) - 0.5;
        let b_tone = base + var * (rnd(row, col, vs) - 0.5) + 0.14 * n + 0.05 * grit;
        let damp = if v > 50 {
            0.82 - (v - 50) as f32 * 0.015
        } else if v < 4 {
            0.88 + v as f32 * 0.03
        } else {
            1.0
        };
        if mortar {
            let m_patch = moss && (v > 36 || fbm(u, v, vs + 11) > 0.58);
            return if m_patch {
                shade(RAMP_MOSS, 0.24 + 0.18 * rnd(u, v, vs + 19))
            } else {
                shade(ramp, b_tone * 0.34 * damp)
            };
        }
        let bevel = if lv == 1 || lu == 1 {
            1.18
        } else if lv == bh - 1 || lu == bw - 1 {
            0.72
        } else {
            1.0
        };
        let cracked = variant >= 2
            && lv > 2
            && lv < bh - 2
            && rnd(row, col, vs + 71) > 0.72
            && crack_hit(u, v, vs + 29, 0.012);
        let mossy = moss
            && ((v > 42 && fbm(u, v, vs + 37) > 0.56)
                || (lv >= bh - 2 && rnd(u, v, vs + 41) > 0.74));
        if mossy {
            shade(RAMP_MOSS, (0.36 + 0.22 * (n + 0.5)) * damp)
        } else if cracked {
            shade(ramp, b_tone * 0.62 * damp)
        } else {
            shade(ramp, b_tone * bevel * damp)
        }
    })
}

/// Directionally lit Worley cavern rock used for mines, unworked rock, and lava rock.
fn rock_wall(ramp: u8, cells: i32, base: f32, amp: f32, seed: u32, variant: usize) -> Texture {
    let vs = seed + variant as u32 * 41;
    Texture::from_fn(false, |u, v| {
        let (d1, d2, id) = worley(u, v, cells, seed);
        let (dx_p, _, _) = worley(u + 1, v, cells, seed);
        let (dx_m, _, _) = worley(u - 1, v, cells, seed);
        let (dy_p, _, _) = worley(u, v + 1, cells, seed);
        let (dy_m, _, _) = worley(u, v - 1, cells, seed);
        let slope = (dx_m - dx_p) * 1.4 + (dy_m - dy_p) * 1.8;
        let crevice = (d2 - d1) < 0.09;
        let n = fbm(u, v, vs) - 0.5;
        let facet = ((id & 15) as f32 / 15.0) - 0.5;
        let b = base + amp * (0.28 - d1) + 0.16 * slope + 0.12 * facet + 0.12 * n;
        let damp = if v > 52 { 0.8 } else { 1.0 };
        if crevice {
            shade(ramp, b * 0.42 * damp)
        } else if variant & 1 == 1 && ramp == RAMP_BROWN && d1 < 0.18 && rnd(u, v, vs + 9) > 0.93 {
            shade(RAMP_YELLOW, 0.72 + 0.2 * rnd(u, v, vs + 13))
        } else {
            shade(ramp, b * damp)
        }
    })
}

fn gehennom_wall(variant: usize) -> Texture {
    let seed = 130 + variant as u32 * 23;
    Texture::from_fn(true, |u, v| {
        let (d1, d2, id) = worley(u, v, 4, 131);
        let (dx_p, _, _) = worley(u + 1, v, 4, 131);
        let (dy_p, _, _) = worley(u, v + 1, 4, 131);
        let slope = (d1 - dx_p) * 1.6 + (d1 - dy_p) * 1.6;
        let vein = (d2 - d1) < 0.09 && fbm(u, v, seed) > 0.47;
        if vein {
            let s = ((fbm(u, v, seed + 5) * 16.0) as i32).rem_euclid(16) as u8;
            return RAMP_LAVA * 16 + s;
        }
        let n = fbm(u, v, seed + 3) - 0.5;
        let tone = ((id & 7) as f32 / 7.0) - 0.5;
        let b = 0.22 + 0.22 * (0.3 - d1) + 0.14 * slope + 0.08 * tone + 0.1 * n;
        if (d2 - d1) < 0.11 {
            shade(RAMP_RED, b * 0.75)
        } else {
            shade(RAMP_GRAY, b * 0.7)
        }
    })
}

fn knox_wall(variant: usize) -> Texture {
    let tex = ashlar_wall(RAMP_TAN, false, 16, 32, 0.66, 0.16, 151, variant);
    Texture::from_fn(false, |u, v| {
        let trim = (4..=6).contains(&v) || (57..=59).contains(&v);
        if trim {
            let pattern = (u / 4) & 1 == 0 || v == 5 || v == 58;
            shade(RAMP_YELLOW, if pattern { 0.68 } else { 0.45 })
        } else {
            tex.at(u, v)
        }
    })
}

fn wall(t: Theme, variant: usize) -> Texture {
    match t {
        Theme::Main => ashlar_wall(RAMP_SLATE, true, 16, 32, 0.62, 0.18, 111, variant),
        Theme::Mines => rock_wall(RAMP_BROWN, 4, 0.44, 0.48, 121, variant),
        Theme::Gehennom => gehennom_wall(variant),
        Theme::Knox => knox_wall(variant),
        Theme::Sokoban => ashlar_wall(RAMP_BROWN, false, 16, 16, 0.52, 0.2, 161, variant),
    }
}

/// Beveled square flagstones with aligned grout across all 4 variants.
fn flagstones(
    r1: u8,
    r2: u8,
    size: i32,
    base: f32,
    var: f32,
    seed: u32,
    variant: usize,
) -> Texture {
    let vs = seed + variant as u32 * 47;
    Texture::from_fn(false, |u, v| {
        let (tx, ty) = (u / size, v / size);
        let (lu, lv) = (u % size, v % size);
        let ramp = if (tx + ty) & 1 == 0 { r1 } else { r2 };
        let n = fbm(u, v, vs) - 0.5;
        let grit = rnd(u, v, vs + 5) - 0.5;
        let b = base + var * (rnd(tx, ty, vs) - 0.5) + 0.1 * n + 0.04 * grit;
        if lu == 0 || lv == 0 {
            return shade(ramp, b * 0.48);
        }
        let bevel = if lu == 1 || lv == 1 {
            1.12
        } else if lu == size - 1 || lv == size - 1 {
            0.8
        } else {
            1.0
        };
        let scuff = variant >= 2 && crack_hit(u, v, vs + 17, 0.02);
        shade(ramp, b * if scuff { 0.7 } else { bevel })
    })
}

fn mines_floor(variant: usize) -> Texture {
    let vs = 221 + variant as u32 * 37;
    Texture::from_fn(false, |u, v| {
        let (d1, d2, id) = worley(u, v, 6, 223);
        let n = fbm(u, v, vs) - 0.5;
        let pebble = d1 < 0.24 && (id & 3) == 0;
        if pebble {
            shade(RAMP_SLATE, 0.34 + 0.22 * (0.24 - d1))
        } else if (d2 - d1) < 0.08 && rnd(u, v, vs + 7) > 0.5 {
            shade(RAMP_BROWN, 0.24 + 0.1 * n)
        } else {
            shade(RAMP_TAN, 0.3 + 0.2 * n + 0.08 * (rnd(u, v, vs + 3) - 0.5))
        }
    })
}

fn gehennom_floor(variant: usize) -> Texture {
    let vs = 231 + variant as u32 * 29;
    Texture::from_fn(true, |u, v| {
        let (lu, lv) = (u % 32, v % 32);
        let ember = (lu == 0 || lv == 0) && fbm(u, v, vs) > 0.54;
        if ember {
            let s = ((fbm(u, v, vs + 11) * 16.0) as i32).rem_euclid(16) as u8;
            return RAMP_LAVA * 16 + s;
        }
        let n = fbm(u, v, vs + 3) - 0.5;
        let b = 0.2 + 0.14 * n + 0.06 * (rnd(u / 32, v / 32, vs) - 0.5);
        if lu == 0 || lv == 0 {
            shade(RAMP_RED, 0.14)
        } else if lu == 1 || lv == 1 {
            shade(RAMP_GRAY, b * 1.15)
        } else {
            shade(RAMP_GRAY, b)
        }
    })
}

/// Floor stones are rolled so the middle of a square is the middle of a stone,
/// not a grout crossing: things stand at the middle of their square. `size` is
/// the stone's edge, and the grout of the raw texture lies at multiples of it.
fn centred(raw: Texture, size: i32) -> Texture {
    let o = (32 - size / 2).rem_euclid(size);
    Texture::from_fn(raw.cycle, |u, v| raw.at(u - o, v - o))
}

fn floor(t: Theme, variant: usize) -> Texture {
    match t {
        Theme::Main => centred(
            flagstones(RAMP_GRAY, RAMP_SLATE, 32, 0.46, 0.12, 211, variant),
            32,
        ),
        Theme::Mines => mines_floor(variant),
        Theme::Gehennom => centred(gehennom_floor(variant), 32),
        Theme::Knox => centred(
            flagstones(RAMP_TAN, RAMP_YELLOW, 16, 0.5, 0.1, 251, variant),
            16,
        ),
        Theme::Sokoban => centred(
            flagstones(RAMP_TAN, RAMP_BROWN, 16, 0.44, 0.12, 261, variant),
            16,
        ),
    }
}

fn ceiling(t: Theme, variant: usize) -> Texture {
    let vs = 311 + variant as u32 * 31;
    match t {
        Theme::Main => Texture::from_fn(false, |u, v| {
            let (lu, lv) = (u % 32, v % 32);
            let beam = lu < 3 || lv < 3;
            let edge = lu == 3 || lv == 3;
            let n = fbm(u, v, vs) - 0.5;
            if beam {
                shade(RAMP_BROWN, 0.18 + 0.06 * (rnd(u / 2, v, vs + 5) - 0.5))
            } else if edge {
                shade(RAMP_GRAY, 0.15)
            } else {
                shade(RAMP_SLATE, 0.28 + 0.08 * n)
            }
        }),
        Theme::Mines => Texture::from_fn(false, |u, v| {
            let (d1, d2, _) = worley(u, v, 5, 321);
            if u < 5 {
                let grain = fbm(u * 2, v / 2, vs + 3);
                return shade(RAMP_BROWN, 0.26 + 0.12 * grain);
            }
            let b = 0.22 + 0.2 * (0.3 - d1) + 0.08 * (fbm(u, v, vs) - 0.5);
            shade(RAMP_BROWN, if d2 - d1 < 0.08 { b * 0.5 } else { b })
        }),
        Theme::Gehennom => rock_wall(RAMP_RED, 5, 0.18, 0.24, 331, variant),
        Theme::Knox => flagstones(RAMP_YELLOW, RAMP_TAN, 32, 0.3, 0.08, 341, variant),
        Theme::Sokoban => Texture::from_fn(false, |u, v| {
            let plank = u % 16;
            let nail = (plank == 3 || plank == 12) && (v == 4 || v == 60);
            if nail {
                return shade(RAMP_SLATE, 0.48);
            }
            let seam = plank == 0;
            let b = 0.28 + 0.09 * (rnd(u / 16, v / 16, vs) - 0.5) + 0.06 * (fbm(u, v, vs) - 0.5);
            shade(RAMP_BROWN, if seam { 0.12 } else { b })
        }),
    }
}

fn corridor(variant: usize) -> Texture {
    let vs = 901 + variant as u32 * 43;
    Texture::from_fn(false, |u, v| {
        let (d1, d2, id) = worley(u, v, 6, 907);
        let gap = (d2 - d1) < 0.11;
        let ramp = if (id & 3) == 0 { RAMP_BROWN } else { RAMP_TAN };
        let b = 0.28 + 0.16 * (0.32 - d1) + 0.09 * (fbm(u, v, vs) - 0.5);
        if gap {
            shade(RAMP_BROWN, 0.15)
        } else {
            shade(ramp, b)
        }
    })
}

fn door() -> Texture {
    Texture::from_fn(false, |u, v| {
        let plank = u % 16;
        let grain = fbm(u * 3, v / 2, 411) - 0.5;
        let band = (10..15).contains(&v) || (49..54).contains(&v);
        let rivet = band && ((u % 16 == 8) && (v == 12 || v == 51));
        let ring = {
            let (dx, dy) = (u - 50, v - 34);
            let r2 = dx * dx + dy * dy;
            (16..=36).contains(&r2)
        };
        if rivet {
            shade(RAMP_SLATE, 0.78)
        } else if ring {
            shade(RAMP_SLATE, 0.58)
        } else if band {
            let bev = if v == 10 || v == 49 {
                0.48
            } else if v == 14 || v == 53 {
                0.22
            } else {
                0.34
            };
            shade(RAMP_SLATE, bev + 0.06 * (rnd(u, v, 421) - 0.5))
        } else if plank == 0 {
            shade(RAMP_BROWN, 0.14)
        } else {
            let bev = if plank == 1 {
                1.14
            } else if plank == 15 {
                0.78
            } else {
                1.0
            };
            shade(RAMP_BROWN, (0.44 + 0.16 * grain) * bev)
        }
    })
}

fn bars() -> Texture {
    Texture::from_fn(false, |u, v| {
        let bar_u = u % 10;
        let rail = !(5..59).contains(&v);
        if rail {
            let bev = if v == 4 || v == 59 { 0.25 } else { 0.44 };
            let rivet = (u % 10 == 1) && (v == 2 || v == 61);
            shade(RAMP_SLATE, if rivet { 0.8 } else { bev })
        } else if bar_u < 3 {
            let shade_bar = [0.68, 0.48, 0.26][bar_u as usize];
            shade(RAMP_SLATE, shade_bar)
        } else {
            KEY
        }
    })
}

fn tree() -> Texture {
    Texture::from_fn(false, |u, v| {
        let n = fbm(u, v, 511);
        let leaf = noise(u as f32 / 5.0, v as f32 / 5.0, 12, 521);
        if v > 42 && (24..40).contains(&u) {
            let bark = fbm(u * 4, v / 2, 531);
            shade(RAMP_BROWN, 0.22 + 0.26 * bark)
        } else if leaf > 0.42 {
            shade(RAMP_GREEN, 0.16 + 0.4 * n)
        } else {
            shade(RAMP_MOSS, 0.14 + 0.3 * n)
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
        let ramp = if ramp_phase > 100.0 {
            RAMP_LAVA
        } else {
            RAMP_WATER
        };
        ramp * 16 + s as u8
    })
}

fn ice() -> Texture {
    Texture::from_fn(false, |u, v| {
        let (d1, d2, _) = worley(u, v, 4, 611);
        let crack = (d2 - d1) < 0.06;
        shade(
            RAMP_CYAN,
            if crack {
                0.92
            } else {
                0.38 + 0.26 * (0.35 - d1) + 0.12 * fbm(u, v, 621)
            },
        )
    })
}

fn cloud() -> Texture {
    Texture::from_fn(false, |u, v| shade(RAMP_GRAY, 0.5 + 0.5 * fbm(u, v, 711)))
}

fn sky() -> Texture {
    Texture::from_fn(false, |u, v| {
        let c = noise(u as f32 / 10.0, v as f32 / 6.0, 6, 811);
        if c > 0.62 {
            shade(RAMP_GRAY, 0.7 + 0.3 * c)
        } else {
            shade(RAMP_BLUE, 0.45 + 0.4 * (v as f32 / 64.0))
        }
    })
}

/// Builds variant `variant` (0..`VARIANTS`) of any built-in texture.
pub fn build_variant(id: TexId, variant: usize) -> Texture {
    use TexId::*;
    match id {
        Wall(t) => wall(t, variant),
        Floor(t) => floor(t, variant),
        Ceil(t) => ceiling(t, variant),
        Corridor => corridor(variant),
        Rock => rock_wall(RAMP_SLATE, 4, 0.22, 0.24, 921, variant),
        Door => door(),
        Bars => bars(),
        Tree => tree(),
        Pool => waves(0.0, 931),
        Lava => waves(200.0, 941),
        Ice => ice(),
        Cloud => cloud(),
        Water => waves(3.0, 951),
        LavaWall => waves(210.0, 961),
        Sky => sky(),
        other => crate::art::build(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Things stand at the middle of a square, so the middle of every floor
    /// must be the middle of a stone and never a grout crossing.
    #[test]
    fn the_middle_of_a_floor_square_is_not_grout() {
        for (theme, size) in [
            (Theme::Main, 32_i32),
            (Theme::Knox, 16),
            (Theme::Sokoban, 16),
            (Theme::Gehennom, 32),
        ] {
            let grout = (32 - size / 2).rem_euclid(size);
            for variant in 0..crate::texture::VARIANTS {
                let tex = build_variant(TexId::Floor(theme), variant);
                let level = |u: i32, v: i32| i32::from(tex.at(u, v) & 15);
                let ramp = |u: i32, v: i32| tex.at(u, v) >> 4;
                for d in -3..=3 {
                    assert_eq!(ramp(32 + d, 32), ramp(32, 32), "{theme:?} v{variant}");
                    assert_eq!(ramp(32, 32 + d), ramp(32, 32), "{theme:?} v{variant}");
                }
                if theme != Theme::Gehennom {
                    let middle: i32 = (-3..=3).map(|d| level(32 + d, 32 + d)).sum();
                    let seam: i32 = (-3..=3).map(|d| level(grout, 32 + d)).sum();
                    assert!(middle > seam, "{theme:?} v{variant}: {middle} vs {seam}");
                }
            }
        }
    }
}
