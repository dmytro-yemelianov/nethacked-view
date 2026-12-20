//! Procedural sprites and floor decals, 64 × 64, masked with the key colour.

use crate::palette::*;
use crate::texture::{fbm, rnd, TexId, Texture};
use nethacked_scene::trig;
use nethacked_scene::AltarAlign;

/// Paints a texture from a function of (u, v), both in 0 to 1, v down.
fn paint(f: impl Fn(f32, f32) -> Option<u8>) -> Texture {
    Texture::from_fn(false, |x, y| {
        f((x as f32 + 0.5) / 64.0, (y as f32 + 0.5) / 64.0).unwrap_or(KEY)
    })
}

fn inside(u: f32, v: f32, u0: f32, v0: f32, u1: f32, v1: f32) -> bool {
    u >= u0 && u <= u1 && v >= v0 && v <= v1
}

fn dist(u: f32, v: f32, cu: f32, cv: f32) -> f32 {
    ((u - cu) * (u - cu) + (v - cv) * (v - cv)).sqrt()
}

fn altar(a: AltarAlign) -> Texture {
    let cloth = match a {
        AltarAlign::Lawful => RAMP_YELLOW,
        AltarAlign::Neutral => RAMP_BLUE,
        AltarAlign::Chaotic => RAMP_RED,
        AltarAlign::Unaligned => RAMP_SLATE,
        AltarAlign::Other => RAMP_PURPLE,
    };
    paint(|u, v| {
        if inside(u, v, 0.45, 0.28, 0.55, 0.5) {
            // A candle with a flame on top.
            let flame = v < 0.34;
            return Some(if flame {
                shade(RAMP_ORANGE, 0.95)
            } else {
                shade(RAMP_YELLOW, 0.8)
            });
        }
        if !inside(u, v, 0.18, 0.52, 0.82, 0.92) {
            return None;
        }
        if v < 0.6 {
            Some(shade(RAMP_SLATE, 0.8))
        } else if v < 0.72 {
            Some(shade(cloth, 0.7))
        } else {
            let n = rnd((u * 64.0) as i32, (v * 64.0) as i32, 3);
            Some(shade(RAMP_SLATE, 0.45 + 0.1 * n))
        }
    })
}

fn fountain() -> Texture {
    paint(|u, v| {
        if dist(u, v, 0.5, 0.78) < 0.34 && v > 0.62 {
            let rim = dist(u, v, 0.5, 0.78) > 0.28 || v > 0.9;
            return Some(if rim {
                shade(RAMP_SLATE, 0.7)
            } else {
                shade(RAMP_WATER, 0.5)
            });
        }
        let jet = (u - 0.5).abs() < 0.025 && (0.25..0.7).contains(&v);
        let arc = |s: f32| {
            let t = (v - 0.25) * 2.0;
            let x = 0.5 + s * (0.35 * t.max(0.0).sqrt() * (1.0 - t * 0.5));
            (u - x).abs() < 0.02 && (0.25..0.65).contains(&v)
        };
        (jet || arc(1.0) || arc(-1.0)).then(|| shade(RAMP_CYAN, 0.85))
    })
}

fn throne() -> Texture {
    paint(|u, v| {
        let gold = |b: f32| shade(RAMP_YELLOW, b);
        if inside(u, v, 0.3, 0.12, 0.7, 0.58) {
            let trim = !(0.34..=0.66).contains(&u) || v < 0.16;
            return Some(if trim {
                gold(0.85)
            } else {
                shade(RAMP_RED, 0.55)
            });
        }
        if inside(u, v, 0.26, 0.58, 0.74, 0.74) {
            return Some(shade(RAMP_RED, 0.7));
        }
        if inside(u, v, 0.26, 0.74, 0.32, 0.92) || inside(u, v, 0.68, 0.74, 0.74, 0.92) {
            return Some(gold(0.7));
        }
        None
    })
}

fn sink() -> Texture {
    paint(|u, v| {
        if inside(u, v, 0.47, 0.3, 0.53, 0.56) || inside(u, v, 0.47, 0.3, 0.62, 0.35) {
            return Some(shade(RAMP_SLATE, 0.9));
        }
        if inside(u, v, 0.2, 0.56, 0.8, 0.92) {
            return Some(if v < 0.64 {
                shade(RAMP_GRAY, 0.9)
            } else {
                shade(RAMP_GRAY, 0.6)
            });
        }
        None
    })
}

fn grave() -> Texture {
    paint(|u, v| {
        let top = dist(u, v, 0.5, 0.48) < 0.2 && v < 0.48;
        if !(top || inside(u, v, 0.3, 0.48, 0.7, 0.9)) {
            return None;
        }
        let cross = inside(u, v, 0.47, 0.34, 0.53, 0.66) || inside(u, v, 0.4, 0.42, 0.6, 0.48);
        Some(shade(RAMP_SLATE, if cross { 0.3 } else { 0.62 }))
    })
}

fn ladder() -> Texture {
    paint(|u, v| {
        let rail =
            ((u - 0.32).abs() < 0.03 || (u - 0.68).abs() < 0.03) && (0.04..0.96).contains(&v);
        let rung = (v * 100.0) as i32 % 14 < 3 && (0.32..0.68).contains(&u) && v > 0.1;
        (rail || rung).then(|| shade(RAMP_BROWN, 0.7))
    })
}

fn stairs_up() -> Texture {
    paint(|u, v| {
        for k in 0..5 {
            let k = k as f32;
            let top = 0.88 - 0.14 * (k + 1.0);
            if u >= 0.12 + 0.13 * k && u <= 0.88 && v >= top && v <= 0.9 {
                let face = v > top + 0.03;
                return Some(shade(RAMP_SLATE, if face { 0.35 } else { 0.8 - 0.05 * k }));
            }
        }
        None
    })
}

fn web() -> Texture {
    paint(|u, v| {
        let (du, dv) = (u - 0.5, v - 0.5);
        let r = (du * du + dv * dv).sqrt();
        let a = trig::atan2(dv, du) * 8.0 / std::f32::consts::TAU;
        let spoke = (a - a.round()).abs() * r < 0.012;
        let ring = r < 0.46 && ((r * 40.0) % 8.0) < 0.5 && r > 0.08;
        ((spoke && r < 0.47) || ring).then(|| shade(RAMP_GRAY, 0.85))
    })
}

fn portal() -> Texture {
    paint(|u, v| {
        let (du, dv) = ((u - 0.5) / 0.3, (v - 0.55) / 0.42);
        let r = (du * du + dv * dv).sqrt();
        if r > 1.0 {
            return None;
        }
        let swirl = trig::sin(trig::atan2(dv, du) * 3.0 + r * 9.0) * 0.5 + 0.5;
        if r > 0.8 {
            return Some(shade(RAMP_MAGENTA, 0.9));
        }
        let (x, y) = ((u * 64.0) as i32, (v * 64.0) as i32);
        ((x + y) & 1 == 0).then(|| shade(RAMP_PURPLE, 0.3 + 0.7 * swirl))
    })
}

fn boulder() -> Texture {
    paint(|u, v| {
        let r = dist(u, v, 0.5, 0.55);
        if r > 0.42 {
            return None;
        }
        let light = 0.55 - (u - 0.4) * 0.5 - (v - 0.4) * 0.5;
        let n = fbm((u * 64.0) as i32, (v * 64.0) as i32, 101);
        Some(shade(RAMP_SLATE, light * 0.8 + 0.25 * n))
    })
}

fn decal_stairs() -> Texture {
    paint(|u, v| {
        let d = (u - 0.5).abs().max((v - 0.5).abs());
        (d < 0.4).then(|| shade(RAMP_SLATE, 0.08 + 0.12 * (d / 0.1).floor()))
    })
}

fn decal_hole() -> Texture {
    paint(|u, v| {
        let r = dist(u, v, 0.5, 0.5);
        if r < 0.3 {
            Some(0)
        } else if r < 0.37 {
            Some(shade(RAMP_BROWN, 0.35))
        } else {
            None
        }
    })
}

fn decal_trap_door() -> Texture {
    paint(|u, v| {
        if !inside(u, v, 0.14, 0.14, 0.86, 0.86) {
            return None;
        }
        let edge = !inside(u, v, 0.2, 0.2, 0.8, 0.8);
        let plank = ((u * 64.0) as i32 % 12) < 1;
        Some(if edge || plank {
            0
        } else {
            shade(RAMP_BROWN, 0.28)
        })
    })
}

fn decal_pit() -> Texture {
    paint(|u, v| {
        let r = dist(u, v, 0.5, 0.5);
        if r < 0.34 {
            Some(shade(RAMP_BROWN, 0.07))
        } else if r < 0.43 {
            Some(shade(RAMP_BROWN, 0.5))
        } else {
            None
        }
    })
}

fn decal_engraving() -> Texture {
    paint(|u, v| {
        let row = ((v - 0.3) / 0.14).floor();
        let on = (0.0..3.0).contains(&row) && ((v - 0.3) % 0.14) < 0.03;
        let x0 = 0.2 + 0.05 * row;
        let x1 = 0.8 - 0.05 * ((row as i32 * 7) % 3) as f32;
        let gap = rnd((u * 12.0) as i32, row as i32, 111) < 0.2;
        (on && u > x0 && u < x1 && !gap).then(|| shade(RAMP_SLATE, 0.22))
    })
}

fn decal_trap() -> Texture {
    paint(|u, v| {
        // A triangle outline, in the red ramp; the renderer recolours it.
        let (top, bot) = (0.2, 0.8);
        if !(top..=bot).contains(&v) {
            return None;
        }
        let half = (v - top) / (bot - top) * 0.36;
        let edge = (u - 0.5).abs();
        let on = (edge - half).abs() < 0.04 || (v > bot - 0.05 && edge < half);
        on.then(|| shade(RAMP_RED, 0.95))
    })
}

/// Builds a sprite or a decal of the set.
pub fn build(id: TexId) -> Texture {
    use TexId::*;
    match id {
        Altar(a) => altar(a),
        Fountain => fountain(),
        Throne => throne(),
        Sink => sink(),
        Grave => grave(),
        Ladder => ladder(),
        StairsUp => stairs_up(),
        Web => web(),
        Portal => portal(),
        Boulder => boulder(),
        DecalStairs => decal_stairs(),
        DecalHole => decal_hole(),
        DecalTrapDoor => decal_trap_door(),
        DecalPit => decal_pit(),
        DecalEngraving => decal_engraving(),
        DecalTrap => decal_trap(),
        _ => Texture::from_fn(false, |_, _| KEY),
    }
}
