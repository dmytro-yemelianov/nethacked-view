//! What glides between two scenes: the eye along the hero's way, the turn,
//! the creatures and the doors.

use crate::gaze::nearest;
use crate::stairs;
use crate::tween::Glide;
use nethacked_scene::trig;
use nethacked_scene::{Cell, Dir8, Pos, Scene, Terrain};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_4, PI, TAU};

/// A step and a turn last longer than the time a held key takes to repeat
/// (a page lets one through every 80 ms or more), so that each next one takes over
/// from the last in full motion, and a walk is one motion.
pub const HERO_MS: u32 = 180;
pub const TURN_MS: u32 = 180;
/// Down to what lies underfoot, or up again.
pub const LOOK_MS: u32 = 240;
pub const DOOR_MS: u32 = 300;
pub const CREATURE_MS: u32 = 180;
/// How high a creature leaps for each square it lunges.
const LEAP: f32 = 0.4;
/// Steps the eye may owe the hero before it gives up and jumps.
const MAX_QUEUED_STEPS: usize = 16;

pub fn centre(p: Pos) -> (f32, f32) {
    (p.x as f32 + 0.5, p.y as f32 + 0.5)
}

/// The eye's way: the squares' centres it passes, and how far along it is,
/// 1 to a step. It goes along the hero's way and never cuts across it,
/// faster the more steps it owes.
struct Walk {
    way: VecDeque<(f32, f32)>,
    along: Glide,
}

impl Walk {
    fn at(p: (f32, f32)) -> Walk {
        Walk {
            way: VecDeque::from([p]),
            along: Glide::at(0.0),
        }
    }

    fn step(&mut self, to: (f32, f32)) {
        if self.way.len() > MAX_QUEUED_STEPS {
            *self = Walk::at(to);
            return;
        }
        self.way.push_back(to);
        self.along = self.along.onward((self.way.len() - 1) as f32, HERO_MS);
    }

    fn advance(&mut self, us: u32) {
        self.along.advance(us);
        while self.along.value() >= 1.0 && self.way.len() > 1 {
            self.way.pop_front();
            self.along = self.along.shifted(-1.0);
        }
    }

    /// The steps the eye owes and has not begun.
    fn ahead(&self) -> usize {
        self.way.len().saturating_sub(2)
    }

    fn eye(&self) -> (f32, f32) {
        let a = self.way[0];
        let b = self.way.get(1).copied().unwrap_or(a);
        let f = self.along.value();
        (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
    }
}

struct Creature {
    index: usize,
    track: u32,
    x: Glide,
    y: Glide,
    lift: Glide,
    lit: Glide,
}

impl Creature {
    /// At rest on a square of `sc`.
    fn on(sc: &Scene, at: Pos, index: usize, track: u32) -> Creature {
        let ((x, y), (lift, lit)) = (centre(at), ground(sc, at));
        Creature {
            index,
            track,
            x: Glide::at(x),
            y: Glide::at(y),
            lift: Glide::at(lift),
            lit: Glide::at(lit),
        }
    }

    /// From where it is shown now to a square of `sc`.
    fn onward(self, sc: &Scene, at: Pos) -> Creature {
        let ((x, y), (lift, lit)) = (centre(at), ground(sc, at));
        Creature {
            x: self.x.onward(x, CREATURE_MS),
            y: self.y.onward(y, CREATURE_MS),
            lift: self.lift.onward(lift, CREATURE_MS),
            lit: self.lit.onward(lit, CREATURE_MS),
            ..self
        }
    }
}

/// How high a thing stands on a square, and 1 where the square is lit.
fn ground(sc: &Scene, at: Pos) -> (f32, f32) {
    let of = |c: &Cell| (stairs::lift(c.feature), c.lit as u8 as f32);
    sc.cell(at).map_or((0.0, 0.0), of)
}

/// A creature on its way between two squares, as it is drawn.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Gliding {
    /// Its place among the scene's creatures.
    pub index: usize,
    pub x: f32,
    pub y: f32,
    /// How high it stands: on stairs it climbs with its step.
    pub lift: f32,
    /// How much of a lit square's light falls on it, 0 to 1.
    pub lit: f32,
    /// How much of its step is still before it, 1 to 0.
    pub left: f32,
}

impl Gliding {
    /// At rest on its square of `sc`.
    fn still(sc: &Scene, index: usize) -> Gliding {
        let at = sc.creatures[index].at;
        let ((x, y), (lift, lit)) = (centre(at), ground(sc, at));
        Gliding {
            index,
            x,
            y,
            lift,
            lit,
            left: 0.0,
        }
    }
}

/// Moves a creature of `sc`, glide or no glide, by `far` of a square from
/// where it is towards the middle of `to`, with a small leap: a low one would
/// be lost behind the hands.
pub fn lunge(glide: &mut Vec<Gliding>, sc: &Scene, index: usize, to: Pos, far: f32) {
    let i = glide.iter().position(|g| g.index == index);
    let i = i.unwrap_or_else(|| {
        glide.push(Gliding::still(sc, index));
        glide.len() - 1
    });
    let g = &mut glide[i];
    let (tx, ty) = centre(to);
    let (dx, dy) = (tx - g.x, ty - g.y);
    let d = (dx * dx + dy * dy).sqrt();
    // Never past the middle of the way: it does not run its target through.
    let f = far.min(d / 2.0) / d.max(1e-3);
    g.x += dx * f;
    g.y += dy * f;
    g.lift += far * LEAP;
}

struct Door {
    at: Pos,
    swing: Glide,
}

pub struct Motion {
    angle: Glide,
    /// How far the hero looks down.
    down: Glide,
    walk: Walk,
    creatures: Vec<Creature>,
    doors: Vec<Door>,
}

impl Motion {
    pub fn new(facing: Dir8) -> Motion {
        Motion {
            angle: Glide::at(facing.angle()),
            down: Glide::at(0.0),
            walk: Walk::at((0.0, 0.0)),
            creatures: Vec::new(),
            doors: Vec::new(),
        }
    }

    /// Goes on from `old` to `new`; with no `old` all is cut.
    pub fn follow(&mut self, old: Option<&Scene>, new: &Scene) {
        let Some(old) = old else {
            self.walk = Walk::at(centre(new.hero.at));
            self.creatures.clear();
            self.doors.clear();
            return;
        };
        if old.hero.at != new.hero.at {
            // A step to a next square glides; anything else is a cut.
            if old.hero.at.touches(new.hero.at) {
                self.walk.step(centre(new.hero.at));
            } else {
                self.walk = Walk::at(centre(new.hero.at));
            }
        }
        self.follow_creatures(old, new);
        self.follow_doors(old, new);
    }

    fn follow_creatures(&mut self, old: &Scene, new: &Scene) {
        let mut before = std::mem::take(&mut self.creatures);
        for (index, c) in new.creatures.iter().enumerate() {
            let Some(track) = c.track else { continue };
            let Some(o) = old.creatures.iter().find(|o| o.track == Some(track)) else {
                continue;
            };
            let running = before.iter().position(|g| g.track == track);
            let running = running.map(|i| before.swap_remove(i));
            let next = if o.at == c.at {
                // Not moved: a glide that runs goes on.
                let Some(g) = running else { continue };
                g
            } else {
                // From where it is shown now: on its glide, or on its square.
                let now = running.unwrap_or_else(|| Creature::on(old, o.at, index, track));
                now.onward(new, c.at)
            };
            self.creatures.push(Creature { index, ..next });
        }
    }

    fn follow_doors(&mut self, old: &Scene, new: &Scene) {
        let running = std::mem::take(&mut self.doors);
        for (i, (a, b)) in old.cells.iter().zip(&new.cells).enumerate() {
            let (
                Some(Terrain::Door { open: o1, wall: w1 }),
                Some(Terrain::Door { open: o2, wall: w2 }),
            ) = (a.terrain, b.terrain)
            else {
                continue;
            };
            let w = new.level.width as usize;
            let at = Pos::new((i % w) as u16, (i / w) as u16);
            // From where the leaf is now, if it still swings.
            let last = running.iter().find(|d| d.at == at).map(|d| d.swing);
            if o1 != o2 && w1 == w2 {
                let swing = last
                    .unwrap_or(Glide::at(o1 as u8 as f32))
                    .onward(o2 as u8 as f32, DOOR_MS);
                self.doors.push(Door { at, swing });
            } else if let Some(swing) = last {
                self.doors.push(Door { at, swing });
            }
        }
    }

    /// Looks `d`'s way at once.
    pub fn face(&mut self, d: Dir8) {
        self.angle = Glide::at(d.angle());
    }

    /// Turns by `eighths` eighths of a turn, -3 to 4.
    pub fn turn(&mut self, eighths: i32) {
        // Whole turns are taken off, or a hero who spins for hours would lose
        // the angle's precision.
        let turns = (self.angle.to / TAU).trunc() * TAU;
        let now = self.angle.shifted(-turns);
        self.angle = now.onward(now.to + eighths as f32 * FRAC_PI_4, TURN_MS);
    }

    /// Looks `angle`'s way, the shorter way round, and down or up.
    pub fn look(&mut self, angle: f32, down: bool) {
        let to = nearest(angle, self.angle.value());
        if to != self.angle.to {
            self.angle = self.angle.onward(to, TURN_MS);
        }
        let to = down as u8 as f32;
        if to != self.down.to {
            self.down = self.down.onward(to, LOOK_MS);
        }
    }

    /// How far the hero looks down now, and whether they mean to.
    pub fn down(&self) -> (f32, bool) {
        (self.down.value(), self.down.to > 0.0)
    }

    pub fn advance(&mut self, us: u32) {
        self.angle.advance(us);
        self.down.advance(us);
        self.walk.advance(us);
        for c in &mut self.creatures {
            c.x.advance(us);
            c.y.advance(us);
            c.lift.advance(us);
            c.lit.advance(us);
        }
        self.creatures.retain(|c| !c.x.done());
        for d in &mut self.doors {
            d.swing.advance(us);
        }
        self.doors.retain(|d| !d.swing.done());
    }

    pub fn done(&self) -> bool {
        self.angle.done()
            && self.down.done()
            && self.walk.along.done()
            && self.creatures.is_empty()
            && self.doors.is_empty()
    }

    /// The steps the eye owes the hero and has not begun.
    pub fn steps_ahead(&self) -> usize {
        self.walk.ahead()
    }

    /// How far the hands swing with a step, -1 to 1 aside, and how low they
    /// are, 0 to 1: aside to one hand's side and with the next step to the
    /// other's.
    pub fn sway(&self) -> (f32, f32) {
        let low = trig::sin(self.walk.along.value().clamp(0.0, 1.0) * PI);
        let (x, y) = self.walk.way[0];
        let odd = (x as i32 + y as i32) & 1 == 1;
        (if odd { low } else { -low }, low)
    }

    /// Where the eye is: x, y (in squares) and the angle.
    pub fn eye(&self) -> (f32, f32, f32) {
        let (x, y) = self.walk.eye();
        (x, y, self.angle.value())
    }

    pub fn doors(&self) -> Vec<(Pos, f32)> {
        self.doors.iter().map(|d| (d.at, d.swing.value())).collect()
    }

    pub fn creatures(&self) -> Vec<Gliding> {
        let shown = |c: &Creature| Gliding {
            index: c.index,
            x: c.x.value(),
            y: c.y.value(),
            lift: c.lift.value(),
            lit: c.lit.value(),
            left: c.x.left().max(c.y.left()),
        };
        self.creatures.iter().map(shown).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gnome at (`x`, 1) in a dark passage; stairs up, lit, at (3, 1).
    fn passage(x: u16) -> Scene {
        let map = "map\n######\n#@.<.#\n######\nend\n";
        let mut sc = crate::sketch::parse(&format!("{map}mon {x} 1 mon:gnome G 3\n")).unwrap();
        sc.creatures[0].track = Some(1);
        let w = sc.level.width as usize;
        for (i, c) in sc.cells.iter_mut().enumerate() {
            c.lit = i == w + 3;
        }
        sc
    }

    #[test]
    fn a_creature_climbs_and_comes_into_the_light_with_its_step() {
        let (floor, stairs) = (passage(2), passage(3));
        let mut m = Motion::new(Dir8::N);
        m.follow(None, &floor);
        m.follow(Some(&floor), &stairs);
        let shown = |m: &Motion| m.creatures().first().map(|g| (g.x, g.lift, g.lit));
        assert_eq!(shown(&m), Some((2.5, 0.0, 0.0)), "it starts from the floor");
        let mut last = (2.5, 0.0, 0.0);
        // Half the way there, then back: it never jumps, up or down.
        for (us, back) in [(90_000, false), (180_000, true)] {
            if back {
                m.follow(Some(&stairs), &floor);
            }
            for _ in 0..us / 10_000 - 1 {
                m.advance(10_000);
                let now = shown(&m).expect("on its way");
                let up = stairs_lift();
                assert!((now.1 - last.1).abs() < up / 5.0, "{last:?} to {now:?}");
                assert!((now.2 - last.2).abs() < 0.2, "{last:?} to {now:?}");
                assert!(
                    (now.1 / up - (now.0 - 2.5)).abs() < 1e-3,
                    "as high as it is far"
                );
                last = now;
            }
            assert!(back || last.1 > 0.0 && last.1 < stairs_lift());
        }
        m.advance(10_000);
        assert_eq!(shown(&m), None, "at rest the scene says it all");
    }

    fn stairs_lift() -> f32 {
        ground(&passage(3), Pos::new(3, 1)).0
    }
}
