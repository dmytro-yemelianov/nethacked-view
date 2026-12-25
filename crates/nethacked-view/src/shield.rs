//! A shield on the hero's arm, as its bearer sees it: from within. The front
//! picture gives its shape; the boards or the hollow of the metal, the rim,
//! the grip in the fist and the strap about the forearm are drawn here.

use crate::hands::rect;
use crate::palette::{KEY, RAMP_BROWN, RAMP_GRAY, RAMP_SLATE, RAMP_TAN};
use crate::render::Canvas;
use crate::texture::{Texture, SIZE};
use nethacked_scene::Look;

const N: i32 = SIZE as i32;
/// The rim's width, in the picture's pixels.
const RIM: i32 = 3;

/// The shield a look names, if it is one: what follows `obj:armor:`.
pub(crate) fn name(item: &Look) -> Option<&str> {
    let name = item.key.strip_prefix("obj:armor:")?;
    name.contains("shield").then_some(name)
}

/// What a shield is made of (objects.h `SHIELD`).
#[derive(Copy, Clone, PartialEq)]
enum Made {
    Wood,
    Iron,
    Silver,
}

fn made(name: &str) -> Made {
    match name {
        "polished silver shield" | "shield of reflection" => Made::Silver,
        "large shield" | "large round shield" | "dwarvish roundshield" => Made::Iron,
        "white-handed shield" | "Uruk-hai shield" => Made::Iron,
        "red-eyed shield" | "orcish shield" => Made::Iron,
        _ => Made::Wood,
    }
}

/// A shield's inside, ready to be drawn.
pub(crate) struct Within<'a> {
    front: Option<&'a Texture>,
    made: Made,
    /// The middle of the fist and a picture's side, on the canvas.
    at: (i32, i32),
    side: i32,
}

impl<'a> Within<'a> {
    pub fn new(name: &str, front: Option<&'a Texture>, at: (i32, i32), side: i32) -> Within<'a> {
        Within {
            // the silver one is a plain round mirror
            front: front.filter(|_| made(name) != Made::Silver),
            made: made(name),
            at,
            side,
        }
    }

    /// Whether the shield is there: seen from behind, its left is its right.
    fn solid(&self, u: i32, v: i32) -> bool {
        if !(0..N).contains(&u) || !(0..N).contains(&v) {
            return false;
        }
        match self.front {
            Some(t) => t.at(N - 1 - u, v) != KEY,
            None => (u - N / 2).pow(2) + (v - N / 2).pow(2) < (N / 2 - 2).pow(2),
        }
    }

    fn pixel(&self, u: i32, v: i32) -> u8 {
        if !self.solid(u, v) {
            return KEY;
        }
        let near = |r: i32| {
            [(r, 0), (-r, 0), (0, r), (0, -r)]
                .iter()
                .any(|(x, y)| !self.solid(u + x, v + y))
        };
        let (iron, dark) = (RAMP_SLATE * 16, 1);
        if near(1) {
            return iron + dark;
        }
        // The rim turns to the eye: lit from above.
        if near(RIM) {
            let up = !self.solid(u, v - RIM) || !self.solid(u - RIM, v);
            return iron + if up { 9 } else { 5 };
        }
        // The hollow is in the rim's shadow above and on the left.
        let deep = near(RIM + 2) && (!self.solid(u, v - RIM - 2) || !self.solid(u - RIM - 2, v));
        let fall = (u + 2 * v) * 5 / (3 * N);
        let grain = (u * 5 + (u + 3) / 9 * 3 + v / 17) % 11;
        match self.made {
            Made::Wood => {
                let board = (u + 3) / 9;
                let seam = (u + 3) % 9 == 0;
                let shade = match (deep || seam, grain) {
                    (true, _) => 2,
                    (_, 0) => 4,
                    _ => 5 + board % 2 * 2 + fall / 3,
                };
                RAMP_BROWN * 16 + shade as u8
            }
            // the rivets that hold the grip and the rim
            _ if self.rivet(u, v) => iron + 10,
            Made::Iron => iron + if deep { 2 } else { (3 + fall) as u8 },
            Made::Silver => RAMP_GRAY * 16 + if deep { 5 } else { (7 + fall) as u8 },
        }
    }

    /// Eight round the middle; wood has none.
    fn rivet(&self, u: i32, v: i32) -> bool {
        let (x, y) = ((u - N / 2).abs(), (v - N / 2).abs());
        let near = |a: i32, b: i32| (a..a + 2).contains(&x) && (b..b + 2).contains(&y);
        near(20, 0) || near(14, 14) || near(0, 20)
    }

    /// The shield behind the arm, and the grip the fist is closed on.
    pub fn draw(&self, c: &mut Canvas) {
        let (x0, y0) = (self.at.0 - self.side / 2, self.at.1 - self.side / 2);
        for yy in 0..self.side {
            for xx in 0..self.side {
                let v = self.pixel(xx * N / self.side, yy * N / self.side);
                if v != KEY {
                    rect(c, x0 + xx, y0 + yy, 1, 1, v);
                }
            }
        }
        self.strip(c, (0, -17), (0, 17), 4);
    }

    /// The strap about the forearm, over it.
    pub fn strap(&self, c: &mut Canvas) {
        self.strip(c, (-24, 7), (-6, 24), 7);
    }

    /// A strip of leather between two places, from the fist's middle in the
    /// picture's pixels, `wide` across, held by a stud at each end.
    fn strip(&self, c: &mut Canvas, a: (i32, i32), b: (i32, i32), wide: i32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx * dx + dy * dy;
        let cell = (self.side + N - 1) / N;
        let reach = wide + dx.abs().max(dy.abs());
        for y in -reach..=reach {
            for x in -reach..=reach {
                let (px, py) = (x - a.0, y - a.1);
                let along = px * dx + py * dy;
                let across = px * dy - py * dx;
                if along < 0 || along > long || 4 * across * across > wide * wide * long {
                    continue;
                }
                let edge = 4 * across * across > (wide - 2) * (wide - 2) * long;
                let end = along.min(long - along);
                let stud =
                    end * end < 16 * long && end * end > 2 * long && 2 * across.abs() < 3 * wide;
                let v = match (edge, stud) {
                    (true, _) => RAMP_BROWN * 16 + 1,
                    (_, true) => RAMP_TAN * 16 + 11,
                    _ if across > 0 => RAMP_BROWN * 16 + 7,
                    _ => RAMP_BROWN * 16 + 4,
                };
                let at = |k: i32| k * self.side / N;
                rect(c, self.at.0 + at(x), self.at.1 + at(y), cell, cell, v);
            }
        }
    }
}
