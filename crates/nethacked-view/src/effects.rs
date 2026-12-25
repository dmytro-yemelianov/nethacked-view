//! The effect queue: rays, flights, explosions, digging, flashes, sparkles
//! and blows.
//!
//! The effects of a scene play one after the other, then the scene shows.
//! Blows hold nothing up: they overlap, and play over the scene they made.
//! All together they take at most [`CAP_MS`]; a longer queue is sped up.

use crate::acts::{self, Act, PAIN_MS};
use crate::foot::Kick;
use crate::hurt::{self, Origin};
use crate::motion;
use crate::particles;
use crate::render::{Camera, Flying};
use crate::swing::{SWING_LANDS_MS, SWING_MS};
use nethacked_scene::trig;
use nethacked_scene::{Creature, Effect, Look, Objects, Pos, Scene};

pub const CAP_MS: u32 = 1500;
const BEAM_MS: u32 = 25;
const FLIGHT_MS: u32 = 40;
/// A boulder is slower, thrown or rolling.
const BOULDER_MS: u32 = 90;
const EXPLOSION_MS: u32 = 450;
const DIG_MS: u32 = 20;
const FLASH_MS: u32 = 140;
const SHIELD_MS: u32 = 300;
const STRIKE_MS: u32 = 260;
/// The next blow of a turn starts this long after the one before.
const STRIKE_GAP_MS: u32 = 70;
/// A kick, and when in it the foot is there: what it does begins then.
const KICK_MS: u32 = 340;
const KICK_LANDS_MS: u32 = 130;
const KICK_BACK_MS: u32 = 190;
/// A creature's blow: there, a moment there, and back; and how far it comes,
/// in squares.
const LUNGE_MS: u32 = 400;
const LUNGE_LANDS_MS: u32 = 140;
/// It gathers itself so long before it strikes.
const LUNGE_DRAWS_MS: u32 = 100;
const LUNGE_BACK_MS: u32 = 220;
const LUNGE_FAR: f32 = 0.38;
/// What a beam leaves behind lives this long.
const FADE_MS: u32 = 240;

/// The natural length of an effect.
pub fn duration(e: &Effect) -> u32 {
    let n = |p: &Vec<Pos>| p.len() as u32;
    match e {
        Effect::Beam { path, .. } => BEAM_MS * n(path) + FADE_MS,
        Effect::Flight { look, path } if boulder(look) => BOULDER_MS * n(path).max(1),
        Effect::Flight { path, .. } => FLIGHT_MS * n(path).max(1),
        Effect::Explosion { .. } => EXPLOSION_MS,
        Effect::Dig { path } => DIG_MS * n(path) + FADE_MS,
        Effect::Flash { .. } => FLASH_MS,
        Effect::Shield { .. } => SHIELD_MS,
        Effect::Strike { .. } => STRIKE_MS,
        Effect::Kick { .. } => KICK_MS,
        Effect::Swing { .. } => SWING_MS,
        Effect::Lunge { .. } => LUNGE_MS,
    }
}

/// How long the effect after `e` waits for it.
fn holds(e: &Effect) -> u32 {
    match e {
        Effect::Strike { .. } => STRIKE_GAP_MS,
        Effect::Kick { .. } => KICK_LANDS_MS,
        Effect::Swing { .. } => SWING_LANDS_MS,
        Effect::Lunge { .. } => LUNGE_LANDS_MS,
        _ => duration(e),
    }
}

/// How far out a leg or a creature is at `t`: out fast, there from `lands`
/// to `back`, and home at `end`.
fn reach(t: u32, lands: u32, back: u32, end: u32) -> f32 {
    if t < lands {
        let left = 1.0 - t as f32 / lands as f32;
        1.0 - left * left
    } else {
        let gone = t.saturating_sub(back) as f32 / (end - back) as f32;
        1.0 - gone * gone
    }
}

/// The scene that brought `e` shows only when it is over.
pub fn waits(e: &Effect) -> bool {
    !matches!(e, Effect::Strike { .. } | Effect::Lunge { .. })
}

/// A boulder is as large on its way as at rest.
pub fn boulder(look: &Look) -> bool {
    look.key == "obj:rock:boulder"
}

/// Whether a boulder on its way rolls: one that is thrown begins at someone,
/// who stands right behind the first square of the way.
fn rolls(sc: &Scene, look: &Look, path: &[Pos]) -> bool {
    let &[a, b, ..] = path else {
        return boulder(look);
    };
    let back = |a: u16, b: u16| (2 * a).checked_sub(b);
    let from = back(a.x, b.x).zip(back(a.y, b.y));
    let from = from.map(|(x, y)| Pos::new(x, y));
    let someone = Some(sc.hero.at) == from || sc.creatures.iter().any(|c| Some(c.at) == from);
    boulder(look) && !someone
}

/// A thing in flight is the thing in hand. A corpse goes by its creature in
/// the world and by its own name in a hand.
fn same_thing(flying: &Look, held: &Look) -> bool {
    flying.key == held.key || held.key == "obj:food:corpse" && flying.key.starts_with("body:")
}

/// The effects of one scene, timed: start, length, effect.
#[derive(Clone, Debug, Default)]
pub struct Queue {
    items: Vec<(u32, u32, Effect)>,
    /// Where each of the items, if a blow, came from.
    origins: Vec<Option<Origin>>,
    /// When the scene that brought them shows.
    shows: u32,
    pub elapsed: u32,
    pub total: u32,
    /// How many of the items [`Queue::due`] gave.
    given: usize,
}

impl Queue {
    pub fn new(effects: &[Effect]) -> Queue {
        let (mut at, mut natural, mut shows) = (0u64, 0u64, 0u64);
        for e in effects {
            natural = natural.max(at + duration(e) as u64);
            // A blow is seen to land, and the hand goes back over what it did.
            shows = match e {
                Effect::Strike { .. } | Effect::Lunge { .. } => shows,
                Effect::Swing { .. } => shows.max(at + SWING_LANDS_MS as u64),
                _ => shows.max(at + duration(e) as u64),
            };
            at += holds(e) as u64;
        }
        // Over the cap, every effect runs faster by the same factor. The
        // boundaries are scaled in whole milliseconds, so the end never
        // passes the cap however many effects there are (a squeezed one may
        // get no time at all).
        let scale = |t: u64| {
            if natural > CAP_MS as u64 {
                (t * CAP_MS as u64 / natural) as u32
            } else {
                t as u32
            }
        };
        let mut at = 0u64;
        let (mut items, mut origins) = (Vec::new(), Vec::new());
        for (n, e) in effects.iter().enumerate() {
            let (from, end) = (scale(at), scale(at + duration(e) as u64));
            if end > from {
                items.push((from, end - from, e.clone()));
                origins.push(hurt::origin(&effects[..=n]));
            }
            at += holds(e) as u64;
        }
        Queue {
            items,
            origins,
            shows: scale(shows),
            elapsed: 0,
            total: scale(natural),
            given: 0,
        }
    }

    /// The effects whose turn has come since the last call, each once.
    pub fn due(&mut self) -> impl Iterator<Item = &Effect> {
        let from = self.given;
        // The starts never go down.
        self.given = self.items.partition_point(|(s, _, _)| *s <= self.elapsed);
        self.items[from..self.given].iter().map(|(_, _, e)| e)
    }

    /// Whether the scene that brought the effects shows now.
    pub fn shown(&self) -> bool {
        self.elapsed >= self.shows
    }

    /// How long until the blow that kills on `at` comes, in milliseconds.
    pub fn until_killed(&self, at: Pos) -> u32 {
        let blow = Effect::Strike { at, lethal: true };
        let start = self.items.iter().find(|(_, _, e)| *e == blow);
        start.map_or(0, |(s, _, _)| s.saturating_sub(self.elapsed))
    }

    /// How long until the last blow at the hero on `at` lands, in milliseconds.
    pub fn until_felled(&self, at: Pos) -> u32 {
        let blow = |e: &Effect| matches!(e, Effect::Strike { at: a, .. } if *a == at);
        let last = self.items.iter().rev().find(|(_, _, e)| blow(e));
        last.map_or(0, |(s, _, _)| s.saturating_sub(self.elapsed))
    }

    /// The square of a kick or a blow that plays or will.
    pub fn aim(&self) -> Option<Pos> {
        self.items.iter().find_map(|(_, _, e)| match e {
            Effect::Kick { at, .. } | Effect::Swing { at, .. } => Some(*at),
            _ => None,
        })
    }

    pub fn playing(&self) -> bool {
        self.elapsed < self.total
    }

    /// What the main hand holds while the effects play, when no longer what
    /// it `held`: a thing thrown from it, by the hero at `hero`, is gone from
    /// the hand as its flight begins. `then` is what the hand holds after.
    /// One that comes back is in the hand again only when it is there.
    pub fn in_hand<'a>(
        &self,
        hero: Pos,
        held: Option<&Look>,
        then: Option<&'a Look>,
    ) -> Option<Option<&'a Look>> {
        let held = held?;
        let flights = self.items.iter().filter_map(|(s, d, e)| match e {
            Effect::Flight { look, path } if same_thing(look, held) => {
                Some((*s, s + d, *path.first()?, *path.last()?))
            }
            _ => None,
        });
        let mut flights = flights.skip_while(|(_, _, first, _)| !first.touches(hero));
        let (_, _, out, _) = flights.next().filter(|f| f.0 <= self.elapsed)?;
        // The way back ends where the way out began; the next of a volley
        // begins there too.
        let back = flights.find(|(_, _, first, last)| *last == out && *first != out);
        let away = back.is_some_and(|(_, end, _, _)| self.elapsed < end);
        Some(then.filter(|_| !away))
    }

    /// The squares whose top thing is on its way, and what they have after:
    /// what is launched from the floor lies there no more.
    fn left(&self, sc: &Scene, then: Option<&Scene>) -> Vec<(Pos, Option<Objects>)> {
        let Some(then) = then else { return Vec::new() };
        let begun = self.items.iter().filter(|(s, _, _)| *s <= self.elapsed);
        let left = begun.filter_map(|(_, _, e)| match e {
            Effect::Flight { look, path } => {
                let at = *path.first()?;
                let top = &sc.cell(at)?.objects.as_ref()?.top;
                (top.key == look.key).then(|| (at, then.cell(at).and_then(|c| c.objects.clone())))
            }
            _ => None,
        });
        left.collect()
    }

    /// The effects now playing, each with its natural-time clock and how
    /// much of it is over, 0 to 1.
    pub fn current(&self) -> impl Iterator<Item = (&Effect, u32, f32)> {
        self.items
            .iter()
            .filter(|(s, d, _)| self.elapsed >= *s && self.elapsed < s + d)
            .map(|(s, d, e)| {
                let f = (self.elapsed - s) as f32 / *d as f32;
                (e, (f * duration(e) as f32) as u32, f)
            })
    }
}

/// The creatures that strike come nearer to whom they strike at. Of one's
/// blows that overlap, the one that is further out counts.
fn lunges(q: &Queue, sc: &Scene, cam: &mut Camera) {
    let mut out: Vec<(usize, Pos, f32)> = Vec::new();
    for (e, t, _) in q.current() {
        let Effect::Lunge { track, at } = e else {
            continue;
        };
        let who = sc.creatures.iter().position(|c| c.track == Some(*track));
        // Over the scene before, the one who strikes may not be in sight yet.
        let Some(who) = who else { continue };
        let far = LUNGE_FAR * reach(t, LUNGE_LANDS_MS, LUNGE_BACK_MS, LUNGE_MS);
        match out.iter_mut().find(|o| o.0 == who) {
            Some(o) if o.2 >= far => {}
            Some(o) => *o = (who, *at, far),
            None => out.push((who, *at, far)),
        }
    }
    for (e, t, _) in q.current() {
        let place = |c: &dyn Fn(&Creature) -> bool| sc.creatures.iter().position(c);
        let act = match e {
            Effect::Lunge { track, .. } => {
                let on = t >= LUNGE_DRAWS_MS;
                let act = if on { Act::Strikes } else { Act::Draws };
                place(&|c| c.track == Some(*track)).map(|who| (who, act))
            }
            Effect::Strike { at, .. } if t < PAIN_MS => {
                let who = place(&|c| c.at == *at && !c.ridden);
                who.map(|who| (who, acts::thrown(*at, sc.turn as u32)))
            }
            _ => None,
        };
        // the last that is told of one counts: pain cuts a blow short
        if let Some(act) = act {
            cam.acts.retain(|(who, _)| *who != act.0);
            cam.acts.push(act);
        }
    }
    for (who, at, far) in out {
        motion::lunge(&mut cam.glide, sc, who, at, far);
    }
}

/// The blows at the hero now felt redden the edges they came from.
fn hurts(q: &Queue, sc: &Scene, cam: &mut Camera) {
    for ((s, d, e), from) in q.items.iter().zip(&q.origins) {
        let on = q.elapsed >= *s && q.elapsed < s + d;
        if on && matches!(e, Effect::Strike { at, .. } if *at == sc.hero.at) {
            let fresh = 1.0 - (q.elapsed - s) as f32 / *d as f32;
            cam.hurt = cam.hurt.and(hurt::felt(*from, sc, cam.angle, fresh));
        }
    }
}

/// Puts what the effects now playing add to the picture of `sc` into `cam`;
/// `then` is the scene after them. A blow at the hero is felt, not seen.
pub fn draw(q: &Queue, sc: &Scene, then: Option<&Scene>, cam: &mut Camera) {
    let hero = sc.hero.at;
    cam.left = q.left(sc, then);
    lunges(q, sc, cam);
    hurts(q, sc, cam);
    for (e, t, f) in q.current() {
        match e {
            Effect::Beam { ray, path } => {
                cam.fx
                    .extend(particles::beam(*ray, path, t, BEAM_MS, FADE_MS));
            }
            Effect::Flight { look, path } => {
                let last = path.len().saturating_sub(1) as f32;
                let ((x, y), _) = particles::along(path, f * last);
                // A throw rises a little and comes down.
                let float = 0.45 + 0.12 * trig::sin(f * std::f32::consts::PI) - 0.2 * f * f;
                cam.flying = Some(Flying {
                    look: look.clone(),
                    x,
                    y,
                    float: (!rolls(sc, look, path)).then_some(float),
                });
            }
            Effect::Explosion { blast, at } => cam.fx.extend(particles::explosion(*blast, *at, f)),
            Effect::Dig { path } => cam.fx.extend(particles::dig(path, t, DIG_MS, FADE_MS)),
            Effect::Flash { .. } => cam.flash = cam.flash.max(1.0 - f),
            Effect::Shield { at } => cam.fx.extend(particles::shield(*at, f)),
            Effect::Swing { off: false, .. } => cam.swings.main = Some(t),
            Effect::Swing { off: true, .. } => cam.swings.off = Some(t),
            Effect::Lunge { .. } => {}
            Effect::Kick { boots, .. } => {
                cam.kick = Some(Kick {
                    out: reach(t, KICK_LANDS_MS, KICK_BACK_MS, KICK_MS),
                    boots: boots.clone(),
                });
            }
            Effect::Strike { at, .. } if *at == hero => {}
            Effect::Strike { at, lethal } => {
                let eye = (cam.x, cam.y);
                cam.fx.extend(particles::strike(*at, *lethal, eye, f));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nethacked_scene::{Blast, Pos, Ray};

    fn path(n: u16) -> Vec<Pos> {
        (0..n).map(|x| Pos::new(x, 1)).collect()
    }

    #[test]
    fn effects_play_in_order() {
        let beam = Effect::Beam {
            ray: Ray::Fire,
            path: path(4),
        };
        let boom = Effect::Explosion {
            blast: Blast::Fiery,
            at: Pos::new(2, 2),
        };
        let mut q = Queue::new(&[beam, boom]);
        assert!(matches!(
            q.current().next(),
            Some((Effect::Beam { .. }, _, _))
        ));
        q.elapsed = duration(&Effect::Beam {
            ray: Ray::Fire,
            path: path(4),
        }) + 1;
        assert!(matches!(
            q.current().next(),
            Some((Effect::Explosion { .. }, _, _))
        ));
        q.elapsed = q.total;
        assert!(q.current().next().is_none() && !q.playing());
    }

    #[test]
    fn all_together_they_take_at_most_a_second_and_a_half() {
        let long = Effect::Beam {
            ray: Ray::Cold,
            path: path(70),
        };
        let q = Queue::new(&[
            long.clone(),
            long,
            Effect::Explosion {
                blast: Blast::Dark,
                at: Pos::new(1, 1),
            },
        ]);
        assert!(q.total <= CAP_MS, "{}", q.total);
        let short = Queue::new(&[Effect::Flash { path: path(1) }]);
        assert_eq!(short.total, FLASH_MS);
    }

    #[test]
    fn blows_overlap_and_hold_nothing_up() {
        let blow = |x| Effect::Strike {
            at: Pos::new(x, 1),
            lethal: false,
        };
        let mut q = Queue::new(&[blow(1), blow(2), blow(3)]);
        assert_eq!(q.total, 2 * STRIKE_GAP_MS + STRIKE_MS);
        q.elapsed = 2 * STRIKE_GAP_MS;
        assert_eq!(q.current().count(), 3);
        assert!(!waits(&blow(1)) && waits(&Effect::Shield { at: Pos::new(1, 1) }));
        let many = Queue::new(&vec![blow(1); 500]);
        assert!(many.total <= CAP_MS, "{}", many.total);
    }
}
