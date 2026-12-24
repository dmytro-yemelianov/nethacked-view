//! Where a blow at the hero came from: the picture's edge on that side is
//! red. One from nobody the scene names reddens all four.

use nethacked_scene::trig;
use nethacked_scene::{Effect, Pos, Scene};

/// Further than a polearm reaches, the one who struck has moved since.
const REACH: u16 = 2;

/// How freshly the hero was hit, 1 to 0, at each edge of the picture: the
/// top is ahead of the hero, the bottom behind them.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Hurt {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Hurt {
    pub fn all(f: f32) -> Hurt {
        Hurt {
            left: f,
            right: f,
            top: f,
            bottom: f,
        }
    }

    /// From `angle` off the way the hero looks, clockwise. A slanting blow
    /// reddens both edges it lies between.
    pub fn from(angle: f32, f: f32) -> Hurt {
        let share = |s: f32| f * (s * std::f32::consts::SQRT_2).clamp(0.0, 1.0);
        // A hair to a side is not that side.
        let part = |s: f32| if s < 0.1 { 0.0 } else { share(s) };
        let (sin, cos) = (trig::sin(angle), trig::cos(angle));
        Hurt {
            left: part(-sin),
            right: part(sin),
            top: part(cos),
            bottom: part(-cos),
        }
    }

    /// Of blows that overlap, the fresher counts at each edge.
    pub fn and(self, o: Hurt) -> Hurt {
        Hurt {
            left: self.left.max(o.left),
            right: self.right.max(o.right),
            top: self.top.max(o.top),
            bottom: self.bottom.max(o.bottom),
        }
    }

    pub fn none(&self) -> bool {
        self.left.max(self.right).max(self.top).max(self.bottom) <= 0.0
    }

    /// At (u, v) of the picture, -1 to 1 each way: how likely a block is
    /// red, and how near its edge it is.
    pub fn at(&self, u: f32, v: f32) -> (f32, f32) {
        let near = |d: f32| (d - 0.7).max(0.0) / 0.3;
        let across = if u < 0.0 { self.left } else { self.right };
        let along = if v < 0.0 { self.top } else { self.bottom };
        let (a, b) = (near(u.abs()), near(v.abs()));
        let (p, q) = (a * across.min(1.0), b * along.min(1.0));
        if p > q || p == q && a > b {
            (p, a)
        } else {
            (q, b)
        }
    }
}

/// What a blow came from.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The creature with this `track`.
    Who(u32),
    /// Over this square.
    Over(Pos),
}

/// Where the last of `effects`, a blow, came from, by what is told before
/// it: a creature's lunge, a thing in flight, or a ray, which hurts all on
/// its way one after the other.
pub fn origin(effects: &[Effect]) -> Option<Origin> {
    let (Effect::Strike { at, .. }, before) = effects.split_last()? else {
        return None;
    };
    match before.last()? {
        Effect::Lunge { track, at: aim } if aim == at => return Some(Origin::Who(*track)),
        Effect::Flight { path, .. } if path.last() == Some(at) => {
            let n = path.len().checked_sub(2)?;
            return Some(Origin::Over(path[n]));
        }
        _ => {}
    }
    let blow = |e: &&Effect| matches!(e, Effect::Strike { .. });
    match before.iter().rev().find(|e| !blow(e))? {
        Effect::Beam { path, .. } => {
            let n = path.iter().position(|p| p == at)?.checked_sub(1)?;
            Some(Origin::Over(path[n]))
        }
        _ => None,
    }
}

/// The edges a blow at the hero reddens, for an eye that looks at `angle`.
pub fn felt(from: Option<Origin>, sc: &Scene, angle: f32, f: f32) -> Hurt {
    let hero = sc.hero.at;
    let from = from.and_then(|o| match o {
        Origin::Over(p) => Some(p),
        Origin::Who(track) => {
            let who = sc.creatures.iter().find(|c| c.track == Some(track))?;
            Some(who.at)
        }
    });
    let near = |p: &Pos| p.x.abs_diff(hero.x).max(p.y.abs_diff(hero.y)) <= REACH;
    match from.filter(|p| *p != hero && near(p)) {
        Some(p) => {
            let (dx, dy) = (p.x as f32 - hero.x as f32, p.y as f32 - hero.y as f32);
            Hurt::from(trig::atan2(dy, dx) - angle, f)
        }
        None => Hurt::all(f),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nethacked_scene::{Look, Ray};
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    fn sides(h: Hurt) -> [bool; 4] {
        [h.left, h.right, h.top, h.bottom].map(|s| s > 0.5)
    }

    #[test]
    fn each_way_has_its_edge() {
        assert_eq!(sides(Hurt::from(0.0, 1.0)), [false, false, true, false]);
        assert_eq!(
            sides(Hurt::from(FRAC_PI_2, 1.0)),
            [false, true, false, false]
        );
        assert_eq!(
            sides(Hurt::from(-FRAC_PI_2, 1.0)),
            [true, false, false, false]
        );
        assert_eq!(sides(Hurt::from(PI, 1.0)), [false, false, false, true]);
        assert_eq!(
            sides(Hurt::from(3.0 * FRAC_PI_4, 1.0)),
            [false, true, false, true]
        );
    }

    #[test]
    fn a_blow_is_from_what_is_told_before_it() {
        let (a, b, hero) = (Pos::new(1, 1), Pos::new(2, 1), Pos::new(3, 1));
        let blow = |at| Effect::Strike { at, lethal: false };
        let lunge = Effect::Lunge { track: 7, at: hero };
        assert_eq!(origin(&[lunge.clone(), blow(hero)]), Some(Origin::Who(7)));
        // The second blow is somebody else's.
        assert_eq!(origin(&[lunge, blow(hero), blow(hero)]), None);
        assert_eq!(origin(&[blow(hero)]), None);
        let path = vec![a, b, hero];
        let look = Look::new("obj:weapon:arrow", ')', 6);
        let flight = Effect::Flight {
            look,
            path: path.clone(),
        };
        assert_eq!(origin(&[flight, blow(hero)]), Some(Origin::Over(b)));
        let ray = Ray::Fire;
        let beam = Effect::Beam { ray, path };
        let all = [beam, blow(b), blow(hero)];
        assert_eq!(origin(&all), Some(Origin::Over(b)));
    }
}
