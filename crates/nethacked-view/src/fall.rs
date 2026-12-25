//! Creatures that were killed: each stands a moment, falls on its side as a
//! body lies, and gives way to its body, or is gone where it leaves none.
//! What has no bones runs out over the floor, and what has no body at all
//! thins into the air.
//! A fall goes on by itself: the next scene does not cut it.

use crate::death::Death;
use crate::effects::Queue;
use crate::motion::{centre, Gliding};
use crate::render::Camera;
use nethacked_scene::{Creature, Effect, Look, Objects, Pos, Scene, Sense};

/// It stands this long after the blow, falls by then, and is gone by then.
const STAND_US: u32 = 50_000;
const DOWN_US: u32 = 330_000;
const GONE_US: u32 = 520_000;

/// How a creature goes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// On its side.
    Falls,
    /// Into a puddle.
    Melts,
    /// Where it stands, rising a little.
    Thins,
}

/// By the class C's symbol names (defsym.h), and for the elementals, one
/// class of unlike things, by the name.
fn way(look: &Look) -> Way {
    match (look.ch, look.key.as_str()) {
        (_, "mon:water elemental") => Way::Melts,
        (_, "mon:air elemental" | "mon:fire elemental") => Way::Thins,
        // Blobs, jellies, puddings and fungi.
        ('b' | 'j' | 'P' | 'F', _) => Way::Melts,
        // Ghosts, vortices and lights.
        (' ' | 'v' | 'y', _) => Way::Thins,
        _ => Way::Falls,
    }
}

struct Fall {
    look: Look,
    at: Pos,
    /// Where it was drawn when it was killed.
    from: (f32, f32),
    lift: f32,
    /// What lay on the square before.
    before: Option<Objects>,
    /// The blow comes only then, in microseconds.
    wait: u32,
    since: u32,
}

/// One who falls, as it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Falling {
    pub look: Look,
    pub at: Pos,
    pub x: f32,
    pub y: f32,
    /// How high its feet are.
    pub lift: f32,
    pub way: Way,
    /// 0 stands, 1 lies.
    pub down: f32,
    /// How much of it is gone, 0 to 1.
    pub thin: f32,
}

#[derive(Default)]
pub struct Falls(Vec<Fall>, pub Death);

/// The one of `old` that a blow on `at` killed: it stood there, or came
/// there in its last turn, and `new` has it no more.
fn killed<'a>(old: &'a Scene, new: &Scene, at: Pos) -> Option<(usize, &'a Creature)> {
    let gone = |c: &Creature| match c.track {
        Some(t) => new.creatures.iter().all(|n| n.track != Some(t)),
        None => c.at == at && new.creatures.iter().all(|n| n.at != at),
    };
    let seen = |c: &Creature| c.sense == Sense::Seen && c.look.is_some() && !c.ridden;
    let near = |c: &Creature| c.at == at || c.at.touches(at);
    let all = old.creatures.iter().enumerate();
    all.filter(|(_, c)| seen(c) && near(c) && gone(c))
        .min_by_key(|(_, c)| c.at != at)
}

fn body(o: Option<&Objects>) -> bool {
    o.is_some_and(|o| o.top.key.starts_with("body:"))
}

impl Falls {
    /// Those whom the blows of `new` killed begin to fall, each when its blow
    /// comes in `queue`; one that is skipped has come. `glide` is where the
    /// creatures of `old` are drawn now.
    pub fn begin(&mut self, old: &Scene, new: &Scene, queue: &Queue, glide: &[Gliding]) {
        let felled = queue.until_felled(new.hero.at).saturating_mul(1000);
        self.1.follow(new.hero.dead, felled);
        // Whoever steps there steps over it.
        self.0.retain(|f| f.at != new.hero.at);
        let mut taken = Vec::new();
        for e in &new.effects {
            let Effect::Strike { at, lethal: true } = *e else {
                continue;
            };
            let Some((i, c)) = killed(old, new, at).filter(|_| at != new.hero.at) else {
                continue;
            };
            if taken.contains(&i) {
                continue;
            }
            taken.push(i);
            let shown = glide.iter().find(|g| g.index == i);
            let lift = |c: &nethacked_scene::Cell| crate::stairs::lift(c.feature);
            self.0.push(Fall {
                look: c.look.clone().expect("seen"),
                at,
                from: shown.map_or(centre(c.at), |g| (g.x, g.y)),
                lift: new.cell(at).map_or(0.0, lift),
                before: old.cell(at).and_then(|c| c.objects.clone()),
                wait: queue.until_killed(at).saturating_mul(1000),
                since: 0,
            });
        }
    }

    pub fn advance(&mut self, us: u32) {
        self.1.advance(us);
        for f in &mut self.0 {
            let late = us.saturating_sub(f.wait);
            f.wait = f.wait.saturating_sub(us);
            f.since = f.since.saturating_add(late);
        }
        self.0.retain(|f| f.since < GONE_US);
    }

    /// The blows that were to come are skipped.
    pub fn hurry(&mut self) {
        self.1.hurry();
        for f in &mut self.0 {
            f.wait = 0;
        }
    }

    /// Another level, or the `first` scene of all.
    pub fn arrive(&mut self, new: &Scene, first: bool) {
        self.0.clear();
        if first {
            self.1.found(new.hero.dead);
        } else {
            self.1.follow(new.hero.dead, 0);
        }
    }

    pub fn done(&self) -> bool {
        self.0.is_empty() && self.1.done()
    }

    /// Puts those who fall into the picture of `sc`. What they leave lies
    /// there once they are down.
    pub fn show(&self, sc: &Scene, cam: &mut Camera) {
        self.1.show(cam);
        for f in &self.0 {
            let body = body(sc.cell(f.at).and_then(|c| c.objects.as_ref()));
            if f.since < DOWN_US {
                cam.left.push((f.at, f.before.clone()));
            } else if body {
                continue;
            }
            let part = |from: u32, to: u32| {
                (f.since.saturating_sub(from) as f32 / (to - from) as f32).min(1.0)
            };
            let t = part(STAND_US, DOWN_US);
            let way = way(&f.look);
            let (down, thin) = match way {
                Way::Falls => (t * t, part(DOWN_US, GONE_US)),
                Way::Melts => (t * (2.0 - t), part(DOWN_US, GONE_US)),
                Way::Thins => (t, part(STAND_US, GONE_US)),
            };
            let (tx, ty) = centre(f.at);
            cam.falling.push(Falling {
                look: f.look.clone(),
                at: f.at,
                x: f.from.0 + (tx - f.from.0) * down,
                y: f.from.1 + (ty - f.from.1) * down,
                lift: f.lift,
                way,
                down,
                thin,
            });
        }
    }
}

/// A picture on its way from upright to its side: how a point of the box it
/// takes up falls on it.
#[derive(Copy, Clone, Debug)]
pub struct Lean {
    sin: f32,
    cos: f32,
    /// The picture's own width and height.
    w: f32,
    h: f32,
}

impl Lean {
    /// A picture of `size` that goes down to a body's `lies` (its height
    /// first, for that lies along the floor).
    pub fn new(size: (f32, f32), lies: (f32, f32), down: f32) -> Lean {
        let turn = down * std::f32::consts::FRAC_PI_2;
        let part = |a: f32, b: f32| a + (b - a) * down;
        Lean {
            sin: nethacked_scene::trig::sin(turn).clamp(0.0, 1.0),
            cos: nethacked_scene::trig::cos(turn).clamp(0.0, 1.0),
            w: part(size.0, lies.1),
            h: part(size.1, lies.0),
        }
    }

    /// The box round the leaning picture.
    pub fn size(&self) -> (f32, f32) {
        (
            self.h * self.sin + self.w * self.cos,
            self.h * self.cos + self.w * self.sin,
        )
    }

    /// The point of the picture at (`u`, `v`) of the box, if it is on it.
    pub fn at(&self, u: f32, v: f32) -> Option<(f32, f32)> {
        let (bw, bh) = self.size();
        let (x, y) = ((u - 0.5) * bw, (v - 0.5) * bh);
        let u = 0.5 + (x * self.cos + y * self.sin) / self.w;
        let v = 0.5 + (y * self.cos - x * self.sin) / self.h;
        let on = |t: f32| (0.0..1.0).contains(&t);
        (on(u) && on(v)).then_some((u, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_goes_its_own_way() {
        let of = |key: &str, ch| way(&Look::new(key, ch, 3));
        assert_eq!(of("mon:jackal", 'd'), Way::Falls);
        assert_eq!(of("mon:earth elemental", 'E'), Way::Falls);
        assert_eq!(of("mon:water elemental", 'E'), Way::Melts);
        assert_eq!(of("mon:lichen", 'F'), Way::Melts);
        assert_eq!(of("mon:fire vortex", 'v'), Way::Thins);
        assert_eq!(of("mon:ghost", ' '), Way::Thins);
        // A rule pack's own kind goes as its class does.
        assert_eq!(of("mon:lava blob", 'b'), Way::Melts);
    }

    #[test]
    fn a_picture_leans_from_upright_to_its_side() {
        let (size, lies) = ((0.8, 0.8), (0.7, 0.28));
        let close = |a: (f32, f32), b: (f32, f32)| {
            assert!(
                (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4,
                "{a:?} {b:?}"
            )
        };
        let up = Lean::new(size, lies, 0.0);
        close(up.size(), size);
        close(up.at(0.2, 0.9).unwrap(), (0.2, 0.9));
        // As a body lies: `Sprite::lying`.
        let down = Lean::new(size, lies, 1.0);
        close(down.size(), lies);
        close(down.at(0.2, 0.9).unwrap(), (0.9, 0.8));
        let half = Lean::new(size, lies, 0.5);
        assert!(half.at(0.01, 0.01).is_none(), "a corner of the box is bare");
        assert!(half.at(0.5, 0.5).is_some());
    }
}
