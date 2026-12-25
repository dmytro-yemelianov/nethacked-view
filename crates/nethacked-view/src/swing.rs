//! How a hand strikes: a blade goes round, a point goes in, a fist goes out.
//!
//! A hand and what it holds are drawn at rest beside the picture, and laid
//! over it turned about the fist, a pixel of the hand's picture at a time: the
//! pixels keep their size and their rows.

use crate::hands::rect;
use crate::palette::KEY;
use crate::render::Canvas;
use nethacked_scene::{trig, Look};

/// How long a blow takes, and when in it the hand is there.
pub const SWING_MS: u32 = 260;
pub const SWING_LANDS_MS: u32 = 100;

/// The hands that strike, each with the milliseconds since it began.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Swings {
    pub main: Option<u32>,
    pub off: Option<u32>,
}

/// Where a hand is against its rest: turned, clockwise when positive, and
/// moved by squares of the grid.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Pose {
    pub turn: f32,
    pub dx: f32,
    pub dy: f32,
}

impl Pose {
    /// The arm's own: the wrist does most of the turning, and the elbow stays
    /// below the picture.
    pub fn of_the_arm(self) -> Pose {
        Pose {
            turn: self.turn * 0.1,
            ..self
        }
    }
}

/// A pose at a time: turn in degrees, squares aside and down.
type Key = (u32, f32, f32, f32);

const SLASH: [Key; 5] = [
    (0, 0.0, 0.0, 0.0),
    (50, 38.0, 20.0, -14.0),
    (SWING_LANDS_MS, -48.0, -4.0, -20.0),
    (140, -72.0, -20.0, -8.0),
    (SWING_MS, 0.0, 0.0, 0.0),
];
const STAB: [Key; 5] = [
    (0, 0.0, 0.0, 0.0),
    (45, 12.0, 9.0, 6.0),
    (SWING_LANDS_MS, -10.0, 0.0, -28.0),
    (135, -10.0, 0.0, -28.0),
    (SWING_MS, 0.0, 0.0, 0.0),
];
const PUNCH: [Key; 5] = [
    (0, 0.0, 0.0, 0.0),
    (40, 8.0, 6.0, 5.0),
    (SWING_LANDS_MS, -12.0, 0.0, -30.0),
    (130, -12.0, 0.0, -30.0),
    (SWING_MS, 0.0, 0.0, 0.0),
];

/// What goes in with its point.
const POINTED: [&str; 11] = [
    "dagger", "knife", "spear", "javelin", "lance", "trident", "stiletto", "athame", "scalpel",
    "partisan", "ranseur",
];

/// The pose of a hand that holds `held`, `t` milliseconds into its blow.
pub(crate) fn pose(held: Option<&Look>, t: u32) -> Pose {
    let keys = match held {
        None => &PUNCH,
        Some(l) if POINTED.iter().any(|p| l.key.contains(p)) => &STAB,
        Some(_) => &SLASH,
    };
    let i = keys.iter().position(|k| k.0 > t).unwrap_or(4).max(1);
    let (a, b) = (keys[i - 1], keys[i]);
    let f = (t.min(b.0) - a.0) as f32 / (b.0 - a.0) as f32;
    // Eased but for the blow itself, which comes at full speed.
    let f = if i == 2 { f } else { f * f * (3.0 - 2.0 * f) };
    let mid = |a: f32, b: f32| a + (b - a) * f;
    Pose {
        turn: mid(a.1, b.1).to_radians(),
        dx: mid(a.2, b.2),
        dy: mid(a.3, b.3),
    }
}

/// Lays `hand` over `c`, posed: turned about `pivot`, and moved by squares of `cell` pixels, a
/// square of `grid` at a time, mirrored for
/// the left hand. Its clear pixels are `KEY`; it may be taller than `c`.
pub(crate) fn lay(
    c: &mut Canvas,
    hand: &Canvas,
    pose: Pose,
    pivot: (i32, i32),
    (cell, grid): (i32, i32),
    left: bool,
) {
    let side = if left { -1.0 } else { 1.0 };
    let (sin, cos) = (trig::sin(pose.turn * side), trig::cos(pose.turn * side));
    // The left hand is at the picture's side, and what it strikes ahead.
    let reach = (-pose.dy / 28.0).clamp(0.0, 1.0) * c.width as f32 * 0.2;
    let reach = if left { reach } else { 0.0 };
    let (ax, ay) = (
        pivot.0 as f32 + pose.dx * side * cell as f32 + reach,
        pivot.1 as f32 + pose.dy * cell as f32,
    );
    // The grid of the hand at rest.
    let first = |p: i32| p.rem_euclid(grid) - grid;
    let mut y = first(pivot.1);
    while y < c.height as i32 {
        let mut x = first(pivot.0);
        while x < c.width as i32 {
            let half = grid as f32 / 2.0;
            let (rx, ry) = (x as f32 + half - ax, y as f32 + half - ay);
            let sx = (pivot.0 as f32 + rx * cos + ry * sin).floor() as i32;
            let sy = (pivot.1 as f32 - rx * sin + ry * cos).floor() as i32;
            let inside =
                (0..hand.width as i32).contains(&sx) && (0..hand.height as i32).contains(&sy);
            if inside {
                let v = hand.pixels[sy as usize * hand.width + sx as usize];
                if v != KEY {
                    rect(c, x, y, grid, grid, v);
                }
            }
            x += grid;
        }
        y += grid;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_blow_begins_and_ends_at_rest() {
        let rest = Pose {
            turn: 0.0,
            dx: 0.0,
            dy: 0.0,
        };
        let look = |k: &str| Look::new(k, ')', 6);
        for held in [
            None,
            Some(look("obj:weapon:long sword")),
            Some(look("obj:weapon:elven dagger")),
        ] {
            for t in [0, SWING_MS, SWING_MS + 50] {
                assert_eq!(pose(held.as_ref(), t), rest);
            }
            assert!(pose(held.as_ref(), SWING_LANDS_MS).dy < -15.0);
        }
    }

    #[test]
    fn a_blade_goes_round_and_a_point_goes_in() {
        let turn = |k: &str, t| pose(Some(&Look::new(k, ')', 6)), t).turn;
        assert!(turn("obj:weapon:axe", 50) > 0.5 && turn("obj:weapon:axe", 140) < -1.0);
        assert!(turn("obj:weapon:spear", 100).abs() < 0.3);
    }
}
