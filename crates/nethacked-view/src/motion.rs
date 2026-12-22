//! What glides between two scenes: the eye along the hero's way, the turn,
//! the creatures and the doors.

use crate::tween::Glide;
use nethacked_scene::{Dir8, Pos, Scene, Terrain};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_4, TAU};

/// A step and a turn last longer than the time a held key takes to repeat
/// (a page lets one through every 80 ms or more), so that each next one takes over
/// from the last in full motion, and a walk is one motion.
pub const HERO_MS: u32 = 180;
pub const TURN_MS: u32 = 180;
pub const DOOR_MS: u32 = 150;
pub const CREATURE_MS: u32 = 180;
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
}

struct Door {
    at: Pos,
    swing: Glide,
}

pub struct Motion {
    angle: Glide,
    walk: Walk,
    creatures: Vec<Creature>,
    doors: Vec<Door>,
}

impl Motion {
    pub fn new(facing: Dir8) -> Motion {
        Motion {
            angle: Glide::at(facing.angle()),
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
        let before = std::mem::take(&mut self.creatures);
        for (index, c) in new.creatures.iter().enumerate() {
            let Some(track) = c.track else { continue };
            let Some(o) = old.creatures.iter().find(|o| o.track == Some(track)) else {
                continue;
            };
            let running = before.iter().find(|g| g.track == track);
            let (x, y) = if o.at == c.at {
                // Not moved: a glide that runs goes on.
                let Some(g) = running else { continue };
                (g.x, g.y)
            } else {
                // From where it is shown now: on its glide, or on its square.
                let (from, to) = (centre(o.at), centre(c.at));
                let (x, y) = running.map_or((Glide::at(from.0), Glide::at(from.1)), |g| (g.x, g.y));
                (x.onward(to.0, CREATURE_MS), y.onward(to.1, CREATURE_MS))
            };
            self.creatures.push(Creature { index, track, x, y });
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

    pub fn advance(&mut self, us: u32) {
        self.angle.advance(us);
        self.walk.advance(us);
        for c in &mut self.creatures {
            c.x.advance(us);
            c.y.advance(us);
        }
        self.creatures.retain(|c| !c.x.done());
        for d in &mut self.doors {
            d.swing.advance(us);
        }
        self.doors.retain(|d| !d.swing.done());
    }

    pub fn done(&self) -> bool {
        self.angle.done()
            && self.walk.along.done()
            && self.creatures.is_empty()
            && self.doors.is_empty()
    }

    /// The steps the eye owes the hero and has not begun.
    pub fn steps_ahead(&self) -> usize {
        self.walk.ahead()
    }

    /// Where the eye is: x, y (in squares) and the angle.
    pub fn eye(&self) -> (f32, f32, f32) {
        let (x, y) = self.walk.eye();
        (x, y, self.angle.value())
    }

    pub fn doors(&self) -> Vec<(Pos, f32)> {
        self.doors.iter().map(|d| (d.at, d.swing.value())).collect()
    }

    pub fn creatures(&self) -> Vec<(usize, f32, f32)> {
        self.creatures
            .iter()
            .map(|c| (c.index, c.x.value(), c.y.value()))
            .collect()
    }
}
