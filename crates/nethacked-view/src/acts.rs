//! What a creature does, and the picture that shows it. It is always in one
//! of a few states, as in the old games (`docs/old-engines.md`): it stands,
//! steps, strikes or hurts, and each has its pictures and its time. A state
//! with no picture of its own is made from the one there is, on its own grid,
//! a pixel at a time.

use crate::motion::Gliding;
use crate::palette::KEY;
use crate::texture::World;
use nethacked_scene::{Creature, Look, Pos};

/// How long each of the two pictures of a creature at rest shows.
const REST_MS: u32 = 290;
/// A blow at a creature is felt so long.
pub const PAIN_MS: u32 = 170;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// The first is the picture itself.
    Stands(u8),
    /// A foot down, the left one passing, a foot down, the right one.
    Steps(u8),
    /// It gathers itself for a blow.
    Draws,
    Strikes,
    /// Thrown to a side.
    Hurts(bool),
}

/// How its body goes about it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Gait {
    Walks,
    /// No feet: it draws itself together and lets go.
    Crawls,
    /// It hangs in the air and rises and falls.
    Floats,
}

/// By the class C's symbol names (defsym.h).
pub fn gait(look: &Look, flies: bool) -> Gait {
    match look.ch {
        'b' | 'j' | 'P' | 'F' | 'S' | 'w' | 'm' | 'p' => Gait::Crawls,
        'e' | 'v' | 'y' | ' ' => Gait::Floats,
        _ if flies => Gait::Floats,
        _ => Gait::Walks,
    }
}

/// What a creature does when no blow is told of it: `glide` is its way to
/// its square, if it is on one. No two keep step: each has its own time.
pub fn unhurried(c: &Creature, glide: Option<&Gliding>, time: u32) -> Act {
    let Some(g) = glide.filter(|g| g.left > 0.0) else {
        let own = c.track.unwrap_or(c.at.x as u32 * 7 + c.at.y as u32);
        let at = time.wrapping_add(own.wrapping_mul(137) % (2 * REST_MS));
        return Act::Stands((at / REST_MS % 2) as u8);
    };
    // Two pictures to a square, and the other two to the next one.
    let second = (g.left < 0.5) as u8;
    Act::Steps(second + 2 * ((c.at.x + c.at.y) & 1) as u8)
}

/// The side a blow from `eye` throws it to.
pub fn thrown(at: Pos, turn: u32) -> Act {
    Act::Hurts((at.x as u32 + at.y as u32 + turn) & 1 == 0)
}

/// A picture of `World` in an act.
#[derive(Copy, Clone)]
pub struct Posed<'a> {
    pub of: &'a World,
    pub act: Act,
    pub gait: Gait,
}

impl Posed<'_> {
    pub fn at(&self, u: f32, v: f32) -> u8 {
        let n = self.of.n as i32;
        let cell = |t: f32| ((t * n as f32) as i32).clamp(0, n - 1);
        let (x, y) = self.from(cell(u), cell(v));
        if (0..n).contains(&x) && (0..n).contains(&y) {
            self.of.px[(y * n + x) as usize]
        } else {
            KEY
        }
    }

    /// The middle of the pixel (`u`, `v`) is in.
    pub fn middle(&self, u: f32, v: f32) -> (f32, f32) {
        let n = self.of.n as f32;
        let mid = |t: f32| (((t * n) as i32) as f32 + 0.5) / n;
        (mid(u), mid(v))
    }

    /// The pixel of the picture that comes to (`x`, `y`).
    fn from(&self, x: i32, y: i32) -> (i32, i32) {
        let n = self.of.n as i32;
        let top = self.of.top as i32;
        let tall = (n - top).max(1);
        let up = n - 1 - y;
        let bit = (tall / 14).max(1);
        // Lower by so many rows and as much wider, the feet where they are.
        let sunk = |by: i32| {
            let high = (tall - by).max(1);
            let wide = (x - n / 2) * tall / (tall + by) + n / 2;
            (wide, n - 1 - up * tall / high)
        };
        let leaning = |by: i32, (x, y): (i32, i32)| (x + by * (n - 1 - y).max(0) / tall, y);
        match (self.act, self.gait) {
            (Act::Stands(0), _) => (x, y),
            (Act::Hurts(left), _) => {
                let by = (tall / 6).max(2);
                leaning(if left { by } else { -by }, sunk(bit))
            }
            (Act::Draws, _) => sunk(2 * bit),
            (Act::Strikes, Gait::Walks) => leaning(2 * bit, (x, y)),
            (Act::Strikes, _) => sunk(-bit.min(top)),
            (Act::Stands(_), Gait::Floats) => (x, y - 1),
            (Act::Steps(f), Gait::Floats) => (x, y - (f & 1) as i32 * bit),
            (Act::Stands(_), Gait::Crawls) => sunk(1),
            (Act::Steps(f), Gait::Crawls) => sunk((f & 1) as i32 * 2 * bit),
            // The body sinks by a row on both feet, and between breaths.
            (Act::Stands(_) | Act::Steps(0 | 2), Gait::Walks) => {
                let waist = top + tall * 6 / 10;
                (x, if y <= waist { y - 1 } else { y })
            }
            (Act::Steps(f), Gait::Walks) => {
                let waist = top + tall * 6 / 10;
                let side = if f == 1 { 1 } else { -1 };
                let lifted = (x < n / 2) == (f == 1);
                if y <= waist {
                    // the weight is over the foot that stands
                    return (x - side, y);
                }
                (x, if lifted { y + bit + 1 } else { y })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body on two legs, eight pixels wide.
    fn man() -> World {
        let px = (0..16 * 16)
            .map(|i| match (i % 16, i / 16) {
                (4..=11, 2..=10) => 0x18,
                (4..=6 | 9..=11, 11..=15) => 0x28,
                _ => KEY,
            })
            .collect();
        World { n: 16, px, top: 2 }
    }

    fn shown(act: Act, gait: Gait) -> Vec<u8> {
        let of = &man();
        let p = Posed { of, act, gait };
        let at = |k: usize| (k as f32 + 0.5) / 16.0;
        (0..256).map(|i| p.at(at(i % 16), at(i / 16))).collect()
    }

    #[test]
    fn a_step_lifts_one_foot_then_the_other() {
        let foot = |f: u8, x: usize| shown(Act::Steps(f), Gait::Walks)[15 * 16 + x] != KEY;
        assert_eq!([foot(0, 5), foot(0, 10)], [true, true]);
        assert_eq!([foot(1, 5), foot(1, 10)], [false, true]);
        assert_eq!([foot(3, 5), foot(3, 10)], [true, false]);
    }

    #[test]
    fn every_act_has_its_own_picture() {
        use Act::*;
        for gait in [Gait::Walks, Gait::Crawls, Gait::Floats] {
            let still = shown(Stands(0), gait);
            assert_eq!(still, man().px);
            for act in [Stands(1), Steps(1), Draws, Strikes, Hurts(true)] {
                let px = shown(act, gait);
                assert_ne!(px, still, "{act:?} {gait:?}");
                let n = px.iter().filter(|p| **p != KEY).count();
                assert!(n > 60, "{act:?} {gait:?} loses the body");
            }
        }
    }

    #[test]
    fn two_of_a_kind_do_not_breathe_as_one() {
        let one = |track| Creature {
            track: Some(track),
            at: Pos::new(1, 1),
            sense: nethacked_scene::Sense::Seen,
            look: None,
            pet: false,
            ridden: false,
        };
        let of = |track| {
            (0..20)
                .map(|t| unhurried(&one(track), None, t * 60))
                .collect::<Vec<_>>()
        };
        assert_ne!(of(1), of(2));
    }
}
