//! Cut corners: where the hero may step on the diagonal past the corner of a
//! solid square, the corner is cut off, so that the way and what is behind it
//! show. The eye stands half a square from such a corner and looks straight
//! at its edge: whole, it hides half of the picture.
//!
//! C lets the hero pass there (hack.c `test_move`), between two corners as
//! well (`dx && dy && bad_rock` on both sides) but for Sokoban, and never by
//! a door; a doorway with no door is plain ground.

use crate::raycast::segment_hit;
use nethacked_scene::{Pos, Scene, Terrain, Theme};

/// How much of a square's side a cut takes.
const CUT: f32 = 0.36;

fn at(scene: &Scene, x: i32, y: i32) -> Option<Terrain> {
    if x < 0 || y < 0 {
        return None;
    }
    scene.cell(Pos::new(x as u16, y as u16))?.terrain
}

/// Rock, a wall, a tree, or ground the hero does not know.
fn solid(t: Option<Terrain>) -> bool {
    matches!(
        t,
        None | Some(Terrain::Rock | Terrain::Wall | Terrain::Tree)
    )
}

/// Ground a diagonal step may start from or end on.
fn open(t: Option<Terrain>) -> bool {
    t.is_some_and(|t| !t.blocks_sight() && !matches!(t, Terrain::Door { .. } | Terrain::Bars))
}

/// Whether the corner of square `m` towards `(sx, sy)` (each -1 or 1) is cut.
fn is_cut(scene: &Scene, m: (i32, i32), sx: i32, sy: i32) -> bool {
    scene.level.theme != Theme::Sokoban
        && solid(at(scene, m.0, m.1))
        && open(at(scene, m.0 + sx, m.1))
        && open(at(scene, m.0, m.1 + sy))
}

/// Whether any corner of square `m` is cut.
pub fn any_cut(scene: &Scene, m: (i32, i32)) -> bool {
    [(-1, -1), (1, -1), (-1, 1), (1, 1)]
        .iter()
        .any(|&(sx, sy)| is_cut(scene, m, sx, sy))
}

/// What a ray finds in the cut corner it enters a solid square by.
pub enum Through {
    /// No cut here: the square's face stands.
    Face,
    /// The cut's own face: depth, and the place along it in squares.
    Cut(f32, f32),
    /// Past the corner, into the next square.
    Past,
}

/// The ray `r` from `p` enters square `m` at the point `e`.
pub fn enter(scene: &Scene, m: (i32, i32), p: (f32, f32), r: (f32, f32), e: (f32, f32)) -> Through {
    let (fx, fy) = (e.0 - m.0 as f32, e.1 - m.1 as f32);
    let (sx, sy) = (if fx < 0.5 { -1 } else { 1 }, if fy < 0.5 { -1 } else { 1 });
    let off = fx.min(1.0 - fx).max(0.0) + fy.min(1.0 - fy).max(0.0);
    if off >= CUT || !is_cut(scene, m, sx, sy) {
        return Through::Face;
    }
    let corner = (
        m.0 as f32 + (sx + 1) as f32 * 0.5,
        m.1 as f32 + (sy + 1) as f32 * 0.5,
    );
    let a = (corner.0 - sx as f32 * CUT, corner.1);
    let b = (corner.0, corner.1 - sy as f32 * CUT);
    match segment_hit(p, r, a, b) {
        Some((t, w)) => Through::Cut(t, w * CUT * std::f32::consts::SQRT_2),
        None => Through::Past,
    }
}

/// The square whose ground lies at the point `(wx, wy)`: a cut corner has
/// the ground of the open square beside it.
pub fn ground_at(scene: &Scene, wx: f32, wy: f32) -> (i32, i32) {
    let m = (wx.floor() as i32, wy.floor() as i32);
    let (fx, fy) = (wx - m.0 as f32, wy - m.1 as f32);
    let (sx, sy) = (if fx < 0.5 { -1 } else { 1 }, if fy < 0.5 { -1 } else { 1 });
    let (dx, dy) = (fx.min(1.0 - fx), fy.min(1.0 - fy));
    if dx + dy >= CUT || !is_cut(scene, m, sx, sy) {
        return m;
    }
    if dx < dy {
        (m.0 + sx, m.1)
    } else {
        (m.0, m.1 + sy)
    }
}
