//! The graphic HUD: bars and numbers, a compass, a small map.
//!
//! No text lines: messages and status are the page's, in HTML. The layout is
//! for 640 × 400 and scales with the height (one unit is `height / 200`).

use crate::assets::Assets;
use crate::font;
use crate::palette::map;
use crate::render::Canvas;
use nethacked_scene::trig;
use nethacked_scene::{Dir8, Scene, Terrain, Vitals};

pub(crate) struct Pen<'a, 'b> {
    pub c: &'a mut Canvas<'b>,
    pub a: &'a Assets,
    pub unit: usize,
}

impl Pen<'_, '_> {
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, v: u8) {
        for yy in y.max(0)..(y + h).min(self.c.height as i32) {
            for xx in x.max(0)..(x + w).min(self.c.width as i32) {
                self.c.pixels[yy as usize * self.c.width + xx as usize] = v;
            }
        }
    }

    /// Dims a region, so text on it reads.
    pub fn dim(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let table = self.a.light(9);
        for yy in y.max(0)..(y + h).min(self.c.height as i32) {
            for xx in x.max(0)..(x + w).min(self.c.width as i32) {
                let i = yy as usize * self.c.width + xx as usize;
                self.c.pixels[i] = table[self.c.pixels[i] as usize];
            }
        }
    }

    pub fn text(&mut self, x: i32, y: i32, s: &str, v: u8) {
        self.text_at(x, y, self.unit as i32, s, v);
    }

    /// Text at its own pixel scale, `s` a glyph pixel's size: the font's
    /// 8 × 8 cells drawn `s` pixels wide each.
    pub fn text_at(&mut self, x: i32, y: i32, s: i32, s_str: &str, v: u8) {
        let s = s.max(1);
        for (i, ch) in s_str.chars().enumerate() {
            for (gy, row) in font::rows(ch).into_iter().enumerate() {
                for gx in 0..8 {
                    if row >> gx & 1 == 1 {
                        self.rect(x + (i as i32 * 8 + gx) * s, y + gy as i32 * s, s, s, v);
                    }
                }
            }
        }
    }

    pub fn width(&self, s: &str) -> i32 {
        font::text_width(s.chars().count(), self.unit) as i32
    }
}

fn bar(p: &mut Pen, x: i32, y: i32, label: &str, now: i32, max: i32, fill: u8) {
    let u = p.unit as i32;
    let w = 60 * u;
    p.dim(
        x - 2 * u,
        y - u,
        w + 2 * u + p.width(" 000/000") + 2 * u,
        10 * u,
    );
    p.text(x, y, label, p.a.c16[15]);
    let bx = x + p.width(label) + u * 2;
    let bw = w - p.width(label);
    p.rect(bx - 1, y, bw + 2, 8 * u, p.a.c16[8]);
    p.rect(bx, y + u, bw, 8 * u - 2 * u, 0);
    let frac = if max > 0 {
        (now.max(0) as f32 / max as f32).min(1.0)
    } else {
        0.0
    };
    p.rect(bx, y + u, (bw as f32 * frac) as i32, 8 * u - 2 * u, fill);
    p.text(bx + bw + 2 * u, y, &format!("{now}/{max}"), p.a.c16[15]);
}

fn numbers(p: &mut Pen, v: &Vitals) {
    let u = p.unit as i32;
    let s = format!("AC{} XL{} D{} ${}", v.ac, v.xl, v.depth, v.gold);
    let w = p.width(&s) + 4 * u;
    let (x, y) = (p.c.width as i32 - w - 2 * u, p.c.height as i32 - 12 * u);
    p.dim(x, y - u, w, 10 * u);
    p.text(x + 2 * u, y, &s, p.a.c16[11]);
}

fn angle_diff(a: f32, b: f32) -> f32 {
    let t = std::f32::consts::TAU;
    (a - b + std::f32::consts::PI).rem_euclid(t) - std::f32::consts::PI
}

fn compass(p: &mut Pen, angle: f32) {
    let u = p.unit as i32;
    let (w, y) = (p.c.width as i32, 2 * u);
    p.dim(w / 2 - w / 6, y - u, w / 3, 12 * u);
    let names = ["W", "NW", "N", "NE", "E", "SE", "S", "SW"];
    for (d, name) in Dir8::ALL.iter().zip(names) {
        let diff = angle_diff(d.angle(), angle);
        if diff.abs() > 0.75 {
            continue;
        }
        let x = w / 2 + (diff / 0.75 * (w as f32 / 6.0)) as i32 - p.width(name) / 2;
        let color = if name == "N" { p.a.c16[1] } else { p.a.c16[15] };
        p.text(x, y, name, color);
    }
    p.rect(w / 2 - u, y + 9 * u, 2 * u, 2 * u, p.a.c16[11]);
}

fn cell_color(a: &Assets, t: Terrain, seen: bool) -> Option<u8> {
    let c = &a.c16;
    let k = match t {
        Terrain::Rock => return None,
        Terrain::Wall | Terrain::Bars | Terrain::Tree => c[7],
        Terrain::Door { .. } | Terrain::Doorway | Terrain::Drawbridge { .. } => c[3],
        Terrain::Pool | Terrain::Water => c[4],
        Terrain::Lava | Terrain::LavaWall => c[9],
        Terrain::Ice => c[14],
        Terrain::Cloud | Terrain::Air => c[8],
        Terrain::Floor | Terrain::Corridor => c[0],
    };
    Some(if seen {
        k
    } else {
        a.maps[map::MEMORY + 22][k as usize]
    })
}

fn minimap(p: &mut Pen, sc: &Scene, angle: f32, pos: (f32, f32)) {
    const R: i32 = 10;
    let u = p.unit as i32;
    let cell = 3 * u;
    let side = (2 * R + 1) * cell;
    let (ox, oy) = (p.c.width as i32 - side - 3 * u, 3 * u);
    p.dim(ox - u, oy - u, side + 2 * u, side + 2 * u);
    let (hx, hy) = (pos.0.floor() as i32, pos.1.floor() as i32);
    for dy in -R..=R {
        for dx in -R..=R {
            let (x, y) = (hx + dx, hy + dy);
            if x < 0 || y < 0 {
                continue;
            }
            let Some(c) = sc.cell(nethacked_scene::Pos::new(x as u16, y as u16)) else {
                continue;
            };
            let Some(t) = c.terrain else { continue };
            if let Some(v) = cell_color(p.a, t, c.seen) {
                p.rect(ox + (dx + R) * cell, oy + (dy + R) * cell, cell, cell, v);
            }
            let mark = c.feature.is_some() || c.objects.is_some();
            if mark {
                p.rect(
                    ox + (dx + R) * cell + u,
                    oy + (dy + R) * cell + u,
                    u,
                    u,
                    p.a.c16[11],
                );
            }
        }
    }
    for c in sc.creatures.iter().filter(|c| !c.ridden) {
        let (dx, dy) = (c.at.x as i32 - hx, c.at.y as i32 - hy);
        if dx.abs() <= R && dy.abs() <= R {
            p.rect(
                ox + (dx + R) * cell,
                oy + (dy + R) * cell,
                cell,
                cell,
                p.a.c16[1],
            );
        }
    }
    arrow(
        p,
        (ox + R * cell + cell / 2, oy + R * cell + cell / 2),
        cell as f32 * 1.6,
        angle,
    );
}

/// The hero: an arrow in the facing, centred at `at`, `size` long. A head
/// that widens behind its tip and a thin shaft, so it cannot be mistaken for
/// a triangle turned another way.
fn arrow(p: &mut Pen, at: (i32, i32), size: f32, angle: f32) {
    let (s, c) = (trig::sin(angle), trig::cos(angle));
    let r = size as i32 + 1;
    let half = size * 0.5;
    for dy in -r..=r {
        for dx in -r..=r {
            let fwd = dx as f32 * c + dy as f32 * s;
            let side = (-(dx as f32) * s + dy as f32 * c).abs();
            let head = fwd >= -0.1 * size && fwd <= half && side <= (half - fwd) * 0.8 + 0.3;
            let shaft = fwd >= -0.3 * size && fwd < -0.1 * size && side <= (0.12 * size).max(0.6);
            if head || shaft {
                p.rect(at.0 + dx, at.1 + dy, 1, 1, p.a.c16[15]);
            }
        }
    }
}

/// The compass and the map, in the picture's top corners: both layouts have
/// them.
pub(crate) fn corners(
    canvas: &mut Canvas,
    a: &Assets,
    sc: &Scene,
    angle: f32,
    pos: Option<(f32, f32)>,
    unit: usize,
) {
    let mut p = Pen { c: canvas, a, unit };
    compass(&mut p, angle);
    if let Some(pos) = pos {
        minimap(&mut p, sc, angle, pos);
    }
}

/// Draws the HUD of `scene` over the picture. `angle` and `pos` are the
/// eye's, as the view shows it now; without `pos` there is no small map.
pub fn draw(canvas: &mut Canvas, a: &Assets, sc: &Scene, angle: f32, pos: Option<(f32, f32)>) {
    let unit = (canvas.height / 200).max(1);
    corners(canvas, a, sc, angle, pos, unit);
    let mut p = Pen { c: canvas, a, unit };
    if let Some(v) = &sc.hud.vitals {
        let u = unit as i32;
        let y = p.c.height as i32 - 12 * u;
        bar(&mut p, 2 * u, y - 11 * u, "HP", v.hp, v.hp_max, a.c16[1]);
        bar(&mut p, 2 * u, y, "PW", v.pw, v.pw_max, a.c16[12]);
        numbers(&mut p, v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws the arrow for each of the eight facings: its mass lies ahead of
    /// the centre, within a quarter-turn's half of the facing, and its tip
    /// pixel is the farthest one along it.
    #[test]
    fn the_arrow_points_the_way_the_hero_faces() {
        let a = Assets::builtin();
        for size in [4.8f32, 9.6, 19.2] {
            for d in Dir8::ALL {
                let mut px = vec![0u8; 64 * 64];
                let mut c = Canvas {
                    width: 64,
                    height: 64,
                    pixels: &mut px,
                };
                let mut p = Pen {
                    c: &mut c,
                    a: &a,
                    unit: 1,
                };
                arrow(&mut p, (32, 32), size, d.angle());
                let pts: Vec<(f32, f32)> = (0..64 * 64)
                    .filter(|&i| px[i] != 0)
                    .map(|i| ((i % 64) as f32 - 32.0, (i / 64) as f32 - 32.0))
                    .collect();
                let n = pts.len() as f32;
                let (mx, my) = pts
                    .iter()
                    .fold((0.0, 0.0), |s, q| (s.0 + q.0 / n, s.1 + q.1 / n));
                let (dx, dy) = d.delta();
                let len = ((dx * dx + dy * dy) as f32).sqrt();
                let (fx, fy) = (dx as f32 / len, dy as f32 / len);
                let along = mx * fx + my * fy;
                let across = (-mx * fy + my * fx).abs();
                assert!(
                    along > 0.02 * size && along > across * 1.5,
                    "{d:?} {size}: {mx},{my}"
                );
                // The farthest pixel along the facing is near the facing axis.
                let tip = pts
                    .iter()
                    .max_by(|p, q| (p.0 * fx + p.1 * fy).total_cmp(&(q.0 * fx + q.1 * fy)))
                    .unwrap();
                let side = (-tip.0 * fy + tip.1 * fx).abs();
                assert!(side <= 1.0 + size * 0.1, "{d:?} {size}: tip {tip:?}");
            }
        }
    }
}
