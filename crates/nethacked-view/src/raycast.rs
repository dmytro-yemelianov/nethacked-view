//! The ray of one screen column over the grid (DDA), with its hits.

use crate::corner::{self, Through};
use crate::light::Lit;
use crate::palette::map;
use crate::stairs::{self, Slab};
use crate::texture::{hash, TexId};
use nethacked_scene::trig;
use nethacked_scene::{Axis, Cell, Pos, Scene, Terrain, Theme};

/// Where the hero's eye is and which way it looks.
#[derive(Copy, Clone, Debug)]
pub struct Basis {
    pub px: f32,
    pub py: f32,
    pub dir: (f32, f32),
    pub plane: (f32, f32),
    /// `Camera::behind`.
    pub behind: f32,
    /// `Camera::back`.
    pub back: f32,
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
            behind: 0.0,
            back: 0.0,
        }
    }

    /// False when nothing that stands within a square of the point can be in
    /// the picture: it is behind the eye, or beside what the eye sees.
    pub fn may_show(&self, x: f32, y: f32) -> bool {
        let (dx, dy) = (x - self.px, y - self.py);
        let k = (self.plane.0 * self.plane.0 + self.plane.1 * self.plane.1).sqrt();
        let deep = dx * self.dir.0 + dy * self.dir.1;
        let side = (dy * self.dir.0 - dx * self.dir.1).abs();
        // The edge of the view leans: a square's reach is longer along it.
        deep > -1.0 && side < deep.max(0.0) * k + 1.0 + k
    }

    /// The square the hero is over: on the way between two it is not yet, or
    /// no more, the scene's.
    pub fn own(&self) -> (i32, i32) {
        let at = |p: f32, d: f32| (p + self.back * d).floor() as i32;
        (at(self.px, self.dir.0), at(self.py, self.dir.1))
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
    /// Dressed corner stones, of the wall's own stone.
    Dressed(TexId),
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

/// What a ray meets and goes on from.
#[derive(Copy, Clone, Debug)]
pub enum Layer {
    Bars(Hit),
    Slab(Slab),
}

impl Layer {
    pub fn dist(&self) -> f32 {
        match self {
            Layer::Bars(h) => h.dist,
            Layer::Slab(s) => s.near,
        }
    }
}

pub struct Column {
    pub opaque: Hit,
    /// What the ray went through, far to near.
    pub masked: Vec<Layer>,
}

impl Column {
    fn new(opaque: Hit, mut masked: Vec<Layer>) -> Column {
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
pub fn segment_hit(
    p: (f32, f32),
    r: (f32, f32),
    a: (f32, f32),
    b: (f32, f32),
) -> Option<(f32, f32)> {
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

fn black(dist: f32) -> Hit {
    Hit {
        dist,
        u: 0.0,
        surf: Surf::Black,
        map: map::BLACK,
        var: 0,
    }
}

impl Entry<'_> {
    /// The hit on a solid or unknown square entered at depth `t`, or `None`
    /// if the ray goes past its cut corner.
    fn solid(
        &self,
        m: (i32, i32),
        cell: Option<&Cell>,
        from: Option<&Cell>,
        t: f32,
        x_face: bool,
    ) -> Option<Hit> {
        let p = (self.b.px, self.b.py);
        let e = (p.0 + t * self.r.0, p.1 + t * self.r.1);
        let cut = match corner::enter(self.scene, m, p, self.r, e) {
            Through::Past => return None,
            Through::Face => None,
            Through::Cut(t, u) => Some((t, u)),
        };
        let t = cut.map_or(t, |c| c.0);
        let Some((cell, terrain)) = cell.and_then(|c| Some((c, c.terrain?))) else {
            return Some(black(t));
        };
        let tex = block_tex(terrain, self.scene);
        let bright = terrain == Terrain::LavaWall;
        let mut h = self.face(tex, m, cell, from, t, x_face && cut.is_none(), bright);
        if let Some((_, u)) = cut {
            h.u = u;
            if terrain == Terrain::Wall && self.scene.level.theme != Theme::Mines {
                h.surf = Surf::Dressed(tex);
            }
        }
        Some(h)
    }
}

/// Rays from an eye that stands behind the hero, in a wall: that wall is cut
/// away. A ray goes on in it till it comes out on open ground.
struct Cutaway {
    on: bool,
}

impl Cutaway {
    fn new(scene: &Scene, b: &Basis, m: (i32, i32)) -> Cutaway {
        let door = matches!(terrain_at(scene, m), Some(Terrain::Door { .. }));
        Cutaway {
            on: b.behind > 0.0 && (door || is_block(scene, m)),
        }
    }

    /// Whether the ray, going from solid square `was` into solid square `m`,
    /// is still in the wall it began in. Where the open ground beside that
    /// wall ends, another wall stands: it reaches to here.
    fn passes(&self, scene: &Scene, was: (i32, i32), m: (i32, i32), step: (i32, i32)) -> bool {
        let beside = |(x, y): (i32, i32)| {
            if was.0 == m.0 {
                (x + step.0, y)
            } else {
                (x, y + step.1)
            }
        };
        self.on && (is_block(scene, beside(was)) || !is_block(scene, beside(m)))
    }
}

fn terrain_at(scene: &Scene, m: (i32, i32)) -> Option<Terrain> {
    if m.0 < 0 || m.1 < 0 {
        return None;
    }
    scene.cell(Pos::new(m.0 as u16, m.1 as u16))?.terrain
}

fn is_block(scene: &Scene, m: (i32, i32)) -> bool {
    terrain_at(scene, m).is_none_or(blocks)
}

/// Casts the ray of column coordinate `cx`.
pub fn cast(
    scene: &Scene,
    lit: &Lit,
    b: &Basis,
    doors: &[(Pos, f32)],
    shapes: &stairs::Shapes,
    cx: f32,
) -> Column {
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
    let mut cutaway = Cutaway::new(scene, b, d.m);
    // On its way between two squares the eye may stand in a cut corner.
    if !cutaway.on {
        let eye = (b.px, b.py);
        if let Through::Cut(..) = corner::enter(scene, d.m, eye, r, eye) {
            if let Some(h) = e.solid(d.m, from, from, 0.0, false) {
                return Column::new(h, masked);
            }
        }
    }
    for _ in 0..96 {
        let was = d.m;
        let (t, x_face) = d.advance();
        let m = d.m;
        let cell = if m.0 < 0 || m.1 < 0 {
            None
        } else {
            scene.cell(Pos::new(m.0 as u16, m.1 as u16))
        };
        let terrain = cell.and_then(|c| c.terrain);
        let (Some(cell), Some(terrain), false) = (cell, terrain, terrain.is_none_or(blocks)) else {
            if cutaway.passes(scene, was, m, d.step) {
                continue;
            }
            match e.solid(m, cell, from, t, x_face) {
                Some(h) => return Column::new(h, masked),
                None => continue,
            }
        };
        cutaway.on = false;
        if t < b.behind && b.own() != m {
            from = Some(cell);
            continue;
        }
        match terrain {
            Terrain::Door { open, wall } => {
                if let Some(h) = e.door(m, cell, from, open, wall) {
                    return Column::new(h, masked);
                }
            }
            Terrain::Bars => masked.push(Layer::Bars(e.face(
                TexId::Bars,
                m,
                cell,
                from,
                t,
                x_face,
                false,
            ))),
            _ => stairs::slabs(scene, shapes, b, r, m, cell, lit, &mut masked),
        }
        from = Some(cell);
    }
    Column::new(black(96.0), masked)
}

/// Ground whose square is a block; a closed door is a leaf, not a block.
fn blocks(t: Terrain) -> bool {
    t.blocks_sight() && !matches!(t, Terrain::Door { .. })
}
