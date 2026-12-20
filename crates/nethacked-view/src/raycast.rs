//! The ray of one screen column over the grid (DDA), with its hits.

use crate::light::Lit;
use crate::palette::map;
use crate::texture::{hash, TexId};
use nethacked_scene::trig;
use nethacked_scene::{Axis, Cell, Pos, Scene, Terrain};

/// Where the hero's eye is and which way it looks.
#[derive(Copy, Clone, Debug)]
pub struct Basis {
    pub px: f32,
    pub py: f32,
    pub dir: (f32, f32),
    pub plane: (f32, f32),
}

impl Basis {
    pub fn new(px: f32, py: f32, angle: f32, half_fov: f32) -> Basis {
        let dir = (trig::cos(angle), trig::sin(angle));
        let k = trig::tan(half_fov);
        Basis {
            px,
            py,
            dir,
            plane: (-dir.1 * k, dir.0 * k),
        }
    }

    /// The ray of column coordinate `cx` (-1 left, +1 right). Its dot with
    /// `dir` is 1, so a distance along it is the depth.
    pub fn ray(&self, cx: f32) -> (f32, f32) {
        (
            self.dir.0 + self.plane.0 * cx,
            self.dir.1 + self.plane.1 * cx,
        )
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Surf {
    Tex(TexId),
    Black,
}

/// A wall hit: depth, the texture column (0 to 1), the surface, the map, variant.
#[derive(Copy, Clone, Debug)]
pub struct Hit {
    pub dist: f32,
    pub u: f32,
    pub surf: Surf,
    pub map: usize,
    pub var: u8,
}

pub struct Column {
    pub opaque: Hit,
    /// Seen-through hits (bars), far to near.
    pub masked: Vec<Hit>,
}

impl Column {
    fn new(opaque: Hit, mut masked: Vec<Hit>) -> Column {
        masked.reverse();
        Column { opaque, masked }
    }
}

fn block_tex(t: Terrain, scene: &Scene) -> TexId {
    match t {
        Terrain::Tree => TexId::Tree,
        Terrain::Cloud => TexId::Cloud,
        Terrain::Water => TexId::Water,
        Terrain::LavaWall => TexId::LavaWall,
        _ => TexId::Wall(scene.level.theme),
    }
}

/// A door's leaf as a segment, between closed (`swing` 0) and open (1).
fn leaf(m: (i32, i32), wall: Axis, swing: f32) -> ((f32, f32), (f32, f32)) {
    let (x, y) = (m.0 as f32, m.1 as f32);
    let ((a0, b0), (a1, b1)) = match wall {
        Axis::NorthSouth => (
            ((x + 0.5, y), (x + 0.5, y + 1.0)),
            ((x, y + 0.06), (x + 1.0, y + 0.06)),
        ),
        Axis::EastWest => (
            ((x, y + 0.5), (x + 1.0, y + 0.5)),
            ((x + 0.06, y), (x + 0.06, y + 1.0)),
        ),
    };
    let l = |a: f32, b: f32| a + (b - a) * swing;
    (
        (l(a0.0, a1.0), l(a0.1, a1.1)),
        (l(b0.0, b1.0), l(b0.1, b1.1)),
    )
}

/// Where the ray meets the segment: (depth, position along it).
fn segment_hit(p: (f32, f32), r: (f32, f32), a: (f32, f32), b: (f32, f32)) -> Option<(f32, f32)> {
    let e = (b.0 - a.0, b.1 - a.1);
    let denom = r.0 * e.1 - r.1 * e.0;
    if denom.abs() < 1e-6 {
        return None;
    }
    let ap = (a.0 - p.0, a.1 - p.1);
    let t = (ap.0 * e.1 - ap.1 * e.0) / denom;
    let w = (ap.0 * r.1 - ap.1 * r.0) / denom;
    (t > 0.0 && (0.0..=1.0).contains(&w)).then_some((t, w))
}

struct Dda {
    m: (i32, i32),
    step: (i32, i32),
    side_d: (f32, f32),
    delta: (f32, f32),
}

impl Dda {
    fn new(b: &Basis, r: (f32, f32)) -> Dda {
        let m = (b.px.floor() as i32, b.py.floor() as i32);
        let delta = (
            if r.0 == 0.0 {
                f32::MAX
            } else {
                (1.0 / r.0).abs()
            },
            if r.1 == 0.0 {
                f32::MAX
            } else {
                (1.0 / r.1).abs()
            },
        );
        let axis = |p: f32, mc: i32, rc: f32, d: f32| {
            if rc < 0.0 {
                (-1, (p - mc as f32) * d)
            } else {
                (1, (mc as f32 + 1.0 - p) * d)
            }
        };
        let (sx, dx) = axis(b.px, m.0, r.0, delta.0);
        let (sy, dy) = axis(b.py, m.1, r.1, delta.1);
        Dda {
            m,
            step: (sx, sy),
            side_d: (dx, dy),
            delta,
        }
    }

    /// Steps into the next square; returns the depth of its face and
    /// whether the ray crossed an x face (the face runs north to south).
    fn advance(&mut self) -> (f32, bool) {
        if self.side_d.0 < self.side_d.1 {
            let t = self.side_d.0;
            self.side_d.0 += self.delta.0;
            self.m.0 += self.step.0;
            (t, true)
        } else {
            let t = self.side_d.1;
            self.side_d.1 += self.delta.1;
            self.m.1 += self.step.1;
            (t, false)
        }
    }
}

/// The texture column of a block face hit at depth `t`.
fn face_u(b: &Basis, r: (f32, f32), t: f32, x_face: bool) -> f32 {
    let w = if x_face {
        b.py + t * r.1
    } else {
        b.px + t * r.0
    };
    let u = w - w.floor();
    if (x_face && r.0 > 0.0) || (!x_face && r.1 < 0.0) {
        1.0 - u
    } else {
        u
    }
}

/// What a ray makes of one square it enters.
struct Entry<'a> {
    scene: &'a Scene,
    lit: &'a Lit<'a>,
    b: &'a Basis,
    r: (f32, f32),
    doors: &'a [(Pos, f32)],
}

impl Entry<'_> {
    fn door(
        &self,
        m: (i32, i32),
        cell: &Cell,
        from: Option<&Cell>,
        open: bool,
        wall: Axis,
    ) -> Option<Hit> {
        let pos = Pos::new(m.0 as u16, m.1 as u16);
        let default = if open { 1.0 } else { 0.0 };
        let swing = self
            .doors
            .iter()
            .find(|(p, _)| *p == pos)
            .map_or(default, |d| d.1);
        let (a, e) = leaf(m, wall, swing);
        let (dt, w) = segment_hit((self.b.px, self.b.py), self.r, a, e)?;
        let ns = wall == Axis::NorthSouth && swing < 0.5 || wall == Axis::EastWest && swing >= 0.5;
        let map = self.lit.face_map(cell, from, dt, ns, false);
        Some(Hit {
            dist: dt,
            u: w,
            surf: Surf::Tex(TexId::Door),
            map,
            var: (hash(m.0, m.1, 77) & 3) as u8,
        })
    }

    /// A block face (opaque or bars) at depth `t`.
    #[allow(clippy::too_many_arguments)]
    fn face(
        &self,
        tex: TexId,
        m: (i32, i32),
        cell: &Cell,
        from: Option<&Cell>,
        t: f32,
        x_face: bool,
        bright: bool,
    ) -> Hit {
        let map = self.lit.face_map(cell, from, t, x_face, bright);
        Hit {
            dist: t,
            u: face_u(self.b, self.r, t, x_face),
            surf: Surf::Tex(tex),
            map,
            var: (hash(m.0, m.1, 77) & 3) as u8,
        }
    }
}

/// Casts the ray of column coordinate `cx`.
pub fn cast(scene: &Scene, lit: &Lit, b: &Basis, doors: &[(Pos, f32)], cx: f32) -> Column {
    let r = b.ray(cx);
    let mut d = Dda::new(b, r);
    let e = Entry {
        scene,
        lit,
        b,
        r,
        doors,
    };
    let mut from = scene.cell(Pos::new(d.m.0.max(0) as u16, d.m.1.max(0) as u16));
    let mut masked = Vec::new();
    let black = |dist: f32| Hit {
        dist,
        u: 0.0,
        surf: Surf::Black,
        map: map::BLACK,
        var: 0,
    };
    for _ in 0..96 {
        let (t, x_face) = d.advance();
        let (mx, my) = d.m;
        let cell = if mx < 0 || my < 0 {
            None
        } else {
            scene.cell(Pos::new(mx as u16, my as u16))
        };
        let Some((cell, terrain)) = cell.and_then(|c| Some((c, c.terrain?))) else {
            return Column::new(black(t), masked);
        };
        match terrain {
            Terrain::Door { open, wall } => {
                if let Some(h) = e.door((mx, my), cell, from, open, wall) {
                    return Column::new(h, masked);
                }
            }
            Terrain::Bars => {
                masked.push(e.face(TexId::Bars, (mx, my), cell, from, t, x_face, false))
            }
            _ if terrain.blocks_sight() => {
                let tex = block_tex(terrain, e.scene);
                let h = e.face(
                    tex,
                    (mx, my),
                    cell,
                    from,
                    t,
                    x_face,
                    terrain == Terrain::LavaWall,
                );
                return Column::new(h, masked);
            }
            _ => {}
        }
        from = Some(cell);
    }
    Column::new(black(96.0), masked)
}
