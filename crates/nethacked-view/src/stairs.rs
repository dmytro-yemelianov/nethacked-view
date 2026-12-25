//! Stairs and ladders as things with a volume: a flight of steps that climbs
//! into a hole in the ceiling, a flight that goes down into the floor.
//!
//! All is worked out for a flight that runs north, its foot at the south;
//! `flight.rs` says where the foot is, and the ray is turned to suit.

use crate::flight::Foot;
use crate::palette::{map, shade, KEY, RAMP_GRAY, RAMP_TAN, RAMP_YELLOW};
use crate::raycast::{Basis, Layer};
use crate::render::Frame;
use crate::texture::{hash, TexId};
use nethacked_scene::{Cell, Feature, Scene};

/// West, north, east and south edges, in parts of the square.
type Rect = (f32, f32, f32, f32);

const FLIGHT: Rect = (0.14, 0.03, 0.86, 0.97);
const STEPS: usize = 7;
/// The hole over the upper end of a flight, and over a ladder.
const HOLE_UP: Rect = (0.14, 0.03, 0.86, 0.62);
const HOLE_LADDER: Rect = (0.2, 0.2, 0.8, 0.8);
/// How far up a hole shows its walls before it is all light.
const HIGH: f32 = 0.45;
/// How deep a ladder's hole is before it is all dark.
const DEEP: f32 = 0.9;
/// How much a step goes down. It is little: from two squares away, the
/// nearest the floor shows, a steep flight would hide behind its first step.
const DROP: f32 = 0.028;

/// The flight up the hero is on hides nothing that is before the hero.
/// Whoever looks up the flight sees it as it is; seen from its upper end it
/// is sunk to this part of its height, and across it is in between. In the
/// open, where somebody may stand beyond it, it is as low from every side.
const LOW: f32 = 0.3;

/// A box in a square, cut by one column's ray.
#[derive(Copy, Clone, Debug)]
pub struct Slab {
    pub near: f32,
    far: f32,
    z: (f32, f32),
    /// The texture column of the near face, and whether that face runs
    /// north to south.
    u: f32,
    side: bool,
    map: usize,
    wood: bool,
    branch: bool,
    /// Of a step of a flight up: its square, where the foot is, and the
    /// step's front edge.
    tread: Option<((i32, i32), Foot, f32)>,
}

struct Shape {
    r: Rect,
    z: (f32, f32),
    wood: bool,
}

/// The boxes of a feature.
fn shapes(f: Feature) -> Vec<Shape> {
    let stone = |r, z| Shape { r, z, wood: false };
    let wood = |r, z| Shape { r, z, wood: true };
    match f {
        Feature::Stairs { up: true, .. } => (0..STEPS)
            .map(|k| {
                let d = (FLIGHT.3 - FLIGHT.1) / STEPS as f32;
                let south = FLIGHT.3 - d * k as f32;
                let top = (k + 1) as f32 / STEPS as f32;
                stone(
                    (FLIGHT.0, south - d, FLIGHT.2, south),
                    ((top - 0.24).max(0.0), top),
                )
            })
            .collect(),
        Feature::Stairs { .. } => well(),
        Feature::Ladder { up: false, .. } => {
            let mut v = vec![
                wood((0.3, 0.2, 0.37, 0.27), (0.0, 0.42)),
                wood((0.63, 0.2, 0.7, 0.27), (0.0, 0.42)),
            ];
            v.extend([0.1, 0.27].map(|z| wood((0.37, 0.22, 0.63, 0.25), (z, z + 0.05))));
            v
        }
        _ => Vec::new(),
    }
}

/// A low kerb round a flight down, with posts and a rail; the south is open.
fn well() -> Vec<Shape> {
    let stone = |r, z| Shape { r, z, wood: false };
    let (w, n, e, s) = FLIGHT;
    let sides = [
        (w - 0.08, n, w, s),
        (e, n, e + 0.08, s),
        (w, n, e, n + 0.08),
    ];
    let mut v: Vec<Shape> = sides.map(|r| stone(r, (0.0, 0.06))).into();
    v.extend(sides.map(|r| Shape {
        r,
        z: (0.34, 0.39),
        wood: true,
    }));
    for x in [w - 0.09, e - 0.01] {
        for y in [n - 0.01, (n + s) / 2.0 - 0.05, s - 0.09] {
            v.push(stone((x, y, x + 0.1, y + 0.1), (0.06, 0.44)));
        }
    }
    v
}

/// Smooth worn stone: nothing else in a level looks so, and the steps read.
pub fn stone(u: i32, v: i32, light: f32) -> u8 {
    let grain = (hash(u >> 1, v >> 1, 91) & 7) as f32 / 7.0 - 0.5;
    shade(RAMP_TAN, light + 0.09 * grain)
}

/// How high a thing stands on the feature's middle.
pub fn lift(f: Option<Feature>) -> f32 {
    match f {
        Some(Feature::Stairs { up: true, .. }) => 0.5,
        _ => 0.0,
    }
}

/// Where the ray is inside the rectangle: (in, out, came in by an x face).
fn cross(p: (f32, f32), r: (f32, f32), q: Rect) -> Option<(f32, f32, bool)> {
    let span = |p: f32, r: f32, a: f32, b: f32| {
        if r.abs() < 1e-6 {
            return if p > a && p < b {
                (f32::MIN, f32::MAX)
            } else {
                (f32::MAX, f32::MIN)
            };
        }
        let (s, t) = ((a - p) / r, (b - p) / r);
        (s.min(t), s.max(t))
    };
    let (x0, x1) = span(p.0, r.0, q.0, q.2);
    let (y0, y1) = span(p.1, r.1, q.1, q.3);
    let (a, b) = (x0.max(y0), x1.min(y1));
    (a < b).then_some((a, b, x0 > y0))
}

/// The boxes of each kind of flight, made once a frame.
pub struct Shapes {
    up: Vec<Shape>,
    down: Vec<Shape>,
    ladder: Vec<Shape>,
}

impl Shapes {
    pub fn new() -> Shapes {
        let of = |ladder, up| {
            shapes(if ladder {
                Feature::Ladder { up, branch: false }
            } else {
                Feature::Stairs { up, branch: false }
            })
        };
        Shapes {
            up: of(false, true),
            down: of(false, false),
            ladder: of(true, false),
        }
    }

    fn of(&self, f: Feature) -> &[Shape] {
        match f {
            Feature::Stairs { up: true, .. } => &self.up,
            Feature::Stairs { .. } => &self.down,
            Feature::Ladder { up: false, .. } => &self.ladder,
            _ => &[],
        }
    }
}

/// Adds the slabs of square `m`'s feature on the ray `r`, near to far.
#[allow(clippy::too_many_arguments)]
pub fn slabs(
    scene: &Scene,
    shapes: &Shapes,
    b: &Basis,
    r: (f32, f32),
    m: (i32, i32),
    cell: &Cell,
    lit: &crate::light::Lit,
    out: &mut Vec<Layer>,
) {
    let Some(f) = cell.feature else { return };
    let shapes = shapes.of(f);
    if shapes.is_empty() {
        return;
    }
    let foot = Foot::of(scene, m);
    let p = foot.point((b.px - m.0 as f32, b.py - m.1 as f32));
    let r = foot.ray(r);
    let from = out.len();
    let rises = matches!(f, Feature::Stairs { up: true, .. });
    let tall = if rises && b.back > 0.0 && b.own() == m {
        let climbs = -foot.ray(b.dir).1;
        // As the eye steps back the flight sinks, and is not low at once.
        let sunk = if foot.open_beyond(scene, m) {
            1.0
        } else {
            0.5 * (1.0 - climbs)
        };
        1.0 - (1.0 - LOW) * sunk * b.back.min(1.0)
    } else {
        1.0
    };
    for s in shapes {
        let Some((near, far, side)) = cross(p, r, s.r).filter(|c| c.0 > 0.02) else {
            continue;
        };
        let at = if side {
            p.1 + near * r.1
        } else {
            p.0 + near * r.0
        };
        out.push(Layer::Slab(Slab {
            near,
            far,
            // Sunk, the steps close below: their backs are one with the ground.
            z: (s.z.0 * (tall - LOW) / (1.0 - LOW), s.z.1 * tall),
            u: at,
            side: side != foot.across(),
            map: lit.cell_map(cell, near),
            wood: s.wood,
            branch: is_branch(f),
            tread: rises.then_some((m, foot, s.r.3)),
        }));
    }
    out[from..].sort_by(|a, b| a.dist().total_cmp(&b.dist()));
}

fn is_branch(f: Feature) -> bool {
    matches!(
        f,
        Feature::Stairs { branch: true, .. } | Feature::Ladder { branch: true, .. }
    )
}

/// The colour map `by` levels lighter or darker, within its own kind.
pub fn step(m: usize, by: i32) -> usize {
    let base = match m {
        _ if m < map::MEMORY => map::LIGHT,
        _ if m < map::STONE => map::MEMORY,
        _ => return m,
    };
    base + (m as i32 - base as i32 + by).clamp(0, 31) as usize
}

/// Rows `a` to `b` of the picture, clamped.
fn rows(fr: &Frame, a: f32, b: f32) -> std::ops::Range<usize> {
    let a = (a.max(0.0) as usize).min(fr.h);
    a..(b.max(0.0) as usize).min(fr.h).max(a)
}

/// Whether a slab's column covers row `y`.
pub fn covers(fr: &Frame, s: &Slab, y: usize) -> bool {
    let row = |z: f32, t: f32| fr.horizon + (fr.cam.eye - z) * fr.proj / t.max(0.01);
    let top = row(s.z.1, s.near).min(row(s.z.1, s.far));
    let bot = row(s.z.0, s.near).max(row(s.z.0, s.far));
    (top..bot).contains(&(y as f32 + 0.5))
}

/// Draws one slab's column: its near face, and its top or its underside.
pub fn draw(fr: &Frame, col: &mut [u8], x: usize, s: &Slab) {
    let y_of = |z: f32, t: f32| fr.horizon + (fr.cam.eye - z) * fr.proj / t.max(0.01);
    let wood = fr.assets.tex(TexId::Door);
    let face = &fr.assets.maps[step(s.map, if s.side { -5 } else { -1 })];
    let edge = &fr.assets.maps[step(s.map, 4)];
    let under = &fr.assets.maps[step(s.map, -14)];
    let (top, bot) = (y_of(s.z.1, s.near), y_of(s.z.0, s.near));
    let tu = (s.u * 64.0) as i32;
    for y in rows(fr, top, bot) {
        let z = s.z.1 - (y as f32 + 0.5 - top) / (bot - top).max(0.01) * (s.z.1 - s.z.0);
        let nosing = !s.wood && s.z.1 - z < 0.03;
        let tv = ((1.0 - z) * 64.0) as i32;
        col[y] = if s.wood {
            face[wood.at(tu, tv) as usize]
        } else if nosing && s.branch {
            edge[shade(RAMP_YELLOW, 0.8) as usize]
        } else if nosing {
            edge[stone(tu, tv, 0.95) as usize]
        } else if z - s.z.0 < 0.03 && s.z.0 > 0.1 {
            // The seam under a step, seen from behind the flight.
            face[stone(tu, tv, 0.15) as usize]
        } else {
            face[stone(tu, tv, 0.42) as usize]
        };
    }
    let (z, ys, table) = if s.z.1 < fr.cam.eye {
        (s.z.1, rows(fr, y_of(s.z.1, s.far), top), edge)
    } else if s.z.0 > fr.cam.eye {
        (s.z.0, rows(fr, bot, y_of(s.z.0, s.far)), under)
    } else {
        return;
    };
    let ray = fr.basis.ray(2.0 * (x as f32 + 0.5) / fr.w as f32 - 1.0);
    for y in ys {
        let d = (fr.cam.eye - z) * fr.proj / (y as f32 + 0.5 - fr.horizon);
        let (wx, wy) = (fr.basis.px + d * ray.0, fr.basis.py + d * ray.1);
        let (u, v) = ((wx * 64.0).floor() as i32, (wy * 64.0).floor() as i32);
        let v = if s.wood {
            wood.at(u, v)
        } else {
            stone(u, v, s.tread.map_or(0.75, |t| worn(t, wx, wy)))
        };
        col[y] = table[v as usize];
    }
}

/// The light on a step at a point of the map: its front edge is bright, and
/// the next step's shadow is at its back, so that a flight reads from above.
fn worn((m, foot, front): ((i32, i32), Foot, f32), x: f32, y: f32) -> f32 {
    let (_, v) = foot.point((x - m.0 as f32, y - m.1 as f32));
    let run = (FLIGHT.3 - FLIGHT.1) / STEPS as f32;
    match (front - v) / run {
        d if d < 0.2 => 0.95,
        d if d > 0.8 => 0.35,
        _ => 0.68,
    }
}

/// What shows through a hole in the ground or the ceiling of a square.
pub struct Hole {
    foot: Foot,
    r: Rect,
    steps: usize,
    ladder: bool,
    high: bool,
}

/// The hole of square `m`, whose feature is `f`.
pub fn hole(scene: &Scene, m: (i32, i32), f: Option<Feature>, ceil: bool) -> Option<Hole> {
    let (up, ladder) = match f? {
        Feature::Stairs { up, .. } => (up, false),
        Feature::Ladder { up, .. } => (up, true),
        _ => return None,
    };
    (up == ceil).then(|| Hole {
        foot: Foot::of(scene, m),
        r: match (ladder, up) {
            (true, _) => HOLE_LADDER,
            (false, true) => HOLE_UP,
            (false, false) => FLIGHT,
        },
        steps: if ladder || up { 0 } else { STEPS },
        ladder,
        high: up,
    })
}

/// A point the ray meets in a hole: the depth under the floor (or over the
/// ceiling) and what is there.
enum Met {
    /// A wall: the place along it, and whether it is the north one.
    Side(f32, bool),
    /// The top of step `k`, and whether at its edge.
    Tread(i32, bool),
    /// The front of step `k`.
    Riser(i32),
    Bottom,
}

impl Hole {
    /// The pixel at `(u, v)` of the square, whose floor or ceiling is `d`
    /// away on the ray `r`; `None` beside the hole. `rise` is the eye's
    /// height over the floor (or under the ceiling), `m` the square's light.
    pub fn shade(
        &self,
        fr: &Frame,
        r: (f32, f32),
        (u, v): (f32, f32),
        d: f32,
        ceil: bool,
        m: usize,
    ) -> Option<u8> {
        let (r, (u, v)) = (self.foot.ray(r), self.foot.point((u, v)));
        let q = self.r;
        if u <= q.0 || u >= q.2 || v <= q.1 || v >= q.3 {
            return None;
        }
        let rise = if ceil { 1.0 - fr.cam.eye } else { fr.cam.eye };
        let (deep, met) = self.trace(r, (u, v), rise / d.max(0.01));
        let maps = &fr.assets.maps;
        let (a, b) = ((u * 64.0) as i32, (v * 64.0) as i32);
        Some(match met {
            Met::Bottom if ceil => maps[step(m, 8)][shade(RAMP_YELLOW, 0.9) as usize],
            Met::Bottom => 0,
            // Light falls into the way up, and dies away in the way down.
            Met::Side(w, _) if ceil => {
                let v = stone((w * 64.0) as i32, (deep * 64.0) as i32, 0.5 + deep);
                maps[step(m, 6)][v as usize]
            }
            Met::Side(w, north) => {
                let (w, z) = ((w * 64.0) as i32, (deep * 64.0) as i32);
                let rung = fr.assets.tex(TexId::Ladder).at(w, z);
                let dark = &maps[step(m, -(deep * 110.0) as i32)];
                if self.ladder && north && rung != KEY {
                    maps[step(m, -(deep * 20.0) as i32)][rung as usize]
                } else {
                    dark[shade(RAMP_GRAY, 0.35) as usize]
                }
            }
            Met::Tread(k, edge) => {
                let light = (0.85 - 0.12 * k as f32).max(0.0);
                maps[step(m, 2)]
                    [stone(a, b, if edge { light + 0.15 } else { light * 0.7 }) as usize]
            }
            Met::Riser(k) => maps[step(m, -2)][stone(a, b, 0.5 - 0.07 * k as f32) as usize],
        })
    }

    /// Follows the ray from the hole's mouth; it sinks `slope` a unit.
    fn trace(&self, r: (f32, f32), p: (f32, f32), slope: f32) -> (f32, Met) {
        let q = self.r;
        let limit = if self.high { HIGH } else { DEEP };
        let Some((_, out, _)) = cross(p, r, q) else {
            return (0.0, Met::Bottom);
        };
        let end = |t: f32| (p.0 + t * r.0, p.1 + t * r.1);
        if self.steps > 0 {
            if let Some(hit) = self.on_steps(r, p, slope, out) {
                return hit;
            }
        }
        let deep = out * slope;
        // The north end of a flight down is the dark way on.
        let on = self.steps > 0 && r.1 < 0.0 && p.1 + out * r.1 < q.1 + 1e-3;
        if deep > limit || on {
            return (deep, Met::Bottom);
        }
        let e = end(out);
        let x_side = (e.0 - q.0).abs().min((e.0 - q.2).abs()) < 1e-3;
        (
            deep,
            if x_side {
                Met::Side(e.1, false)
            } else {
                Met::Side(e.0, r.1 < 0.0)
            },
        )
    }

    /// The first step the ray meets before it leaves the hole at `out`.
    fn on_steps(&self, r: (f32, f32), p: (f32, f32), slope: f32, out: f32) -> Option<(f32, Met)> {
        let run = (self.r.3 - self.r.1) / self.steps as f32;
        let mut k = (((self.r.3 - p.1) / run) as i32).clamp(0, self.steps as i32 - 1);
        loop {
            let tread = (k + 1) as f32 * DROP;
            // Where the ray leaves this step, and to which.
            let (edge, next) = if r.1 < 0.0 {
                (self.r.3 - (k + 1) as f32 * run, k + 1)
            } else {
                (self.r.3 - k as f32 * run, k - 1)
            };
            let t = if r.1.abs() < 1e-6 {
                f32::MAX
            } else {
                ((edge - p.1) / r.1).max(0.0)
            };
            let leave = t.min(out);
            if tread <= leave * slope {
                let v = p.1 + tread / slope * r.1;
                let edge = v - (self.r.3 - (k + 1) as f32 * run) < 0.03;
                return Some((tread, Met::Tread(k, edge)));
            }
            if t >= out || next < 0 || next >= self.steps as i32 {
                return None;
            }
            let deep = t * slope;
            if deep > (next + 1) as f32 * DROP {
                return Some((deep, Met::Riser(next)));
            }
            k = next;
        }
    }
}
