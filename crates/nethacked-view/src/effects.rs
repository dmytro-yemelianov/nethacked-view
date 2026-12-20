//! The effect queue: rays, flights, explosions, digging, flashes, sparkles.
//!
//! The effects of a scene play one after the other, then the scene shows.
//! All together they take at most [`CAP_MS`]; a longer queue is sped up.

use crate::render::Fx;
use nethacked_scene::trig;
use nethacked_scene::{Blast, Effect, Pos, Ray};

pub const CAP_MS: u32 = 1500;
const BEAM_MS: u32 = 25;
const FLIGHT_MS: u32 = 40;
const EXPLOSION_MS: u32 = 300;
const DIG_MS: u32 = 20;
const FLASH_MS: u32 = 140;
const SHIELD_MS: u32 = 250;
/// A beam lingers and fades this long after its head arrives.
const FADE_MS: u32 = 100;

/// The natural length of an effect.
pub fn duration(e: &Effect) -> u32 {
    let n = |p: &Vec<Pos>| p.len() as u32;
    match e {
        Effect::Beam { path, .. } => BEAM_MS * n(path) + FADE_MS,
        Effect::Flight { path, .. } => FLIGHT_MS * n(path).max(1),
        Effect::Explosion { .. } => EXPLOSION_MS,
        Effect::Dig { path } => DIG_MS * n(path) + FADE_MS,
        Effect::Flash { .. } => FLASH_MS,
        Effect::Shield { .. } => SHIELD_MS,
    }
}

/// The effects of one scene, timed.
#[derive(Clone, Debug, Default)]
pub struct Queue {
    items: Vec<(u32, u32, Effect)>,
    pub elapsed: u32,
    pub total: u32,
}

impl Queue {
    pub fn new(effects: &[Effect]) -> Queue {
        let natural: u64 = effects.iter().map(|e| duration(e) as u64).sum();
        // Over the cap, every effect runs faster by the same factor. The
        // boundaries are scaled in whole milliseconds, so the sum never
        // passes the cap however many effects there are (a squeezed one may
        // get no time at all).
        let scale = |t: u64| {
            if natural > CAP_MS as u64 {
                (t * CAP_MS as u64 / natural) as u32
            } else {
                t as u32
            }
        };
        let (mut cum, mut at) = (0u64, 0u32);
        let mut items = Vec::new();
        for e in effects {
            cum += duration(e) as u64;
            let end = scale(cum);
            if end > at {
                items.push((at, end - at, e.clone()));
            }
            at = end;
        }
        Queue {
            items,
            elapsed: 0,
            total: at,
        }
    }

    pub fn playing(&self) -> bool {
        self.elapsed < self.total
    }

    /// The effect now playing, as its start in the queue and its natural-time clock.
    pub fn current(&self) -> Option<(&Effect, u32, f32)> {
        self.items
            .iter()
            .find(|(s, d, _)| self.elapsed >= *s && self.elapsed < s + d)
            .map(|(s, d, e)| {
                let f = (self.elapsed - s) as f32 / *d as f32;
                (e, (f * duration(e) as f32) as u32, f)
            })
    }
}

fn centre(p: Pos) -> (f32, f32) {
    (p.x as f32 + 0.5, p.y as f32 + 0.5)
}

fn ray_color(r: Ray) -> usize {
    match r {
        Ray::MagicMissile => 13,
        Ray::Fire => 9,
        Ray::Cold => 14,
        Ray::Sleep => 12,
        Ray::Death => 8,
        Ray::Lightning => 15,
        Ray::PoisonGas => 10,
        Ray::Acid => 11,
    }
}

fn blast_color(b: Blast) -> usize {
    match b {
        Blast::Dark => 8,
        Blast::Noxious => 10,
        Blast::Muddy => 3,
        Blast::Wet => 12,
        Blast::Magical => 13,
        Blast::Fiery => 9,
        Blast::Frosty => 14,
    }
}

fn fx(p: (f32, f32), float: f32, size: f32, color: u8, spark: bool) -> Fx {
    Fx {
        x: p.0,
        y: p.1,
        float,
        size,
        color,
        spark,
        glyph: None,
    }
}

fn beam(ray: Ray, path: &[Pos], t: u32, c16: &[u8; 16]) -> Vec<Fx> {
    let color = c16[ray_color(ray)];
    let head = (t / BEAM_MS) as usize;
    let fade = t.saturating_sub(BEAM_MS * path.len() as u32) as f32 / FADE_MS as f32;
    let mut out = Vec::new();
    for (i, p) in path.iter().enumerate().take(head + 1) {
        if head.saturating_sub(i) < 3 || head >= path.len() {
            out.push(fx(
                centre(*p),
                0.5,
                0.4 * (1.0 - fade).max(0.1),
                color,
                false,
            ));
        }
    }
    out
}

fn explosion(blast: Blast, at: Pos, f: f32, c16: &[u8; 16]) -> Vec<Fx> {
    let color = c16[blast_color(blast)];
    let size = (f * (2.0 - f)).clamp(0.0, 1.0);
    let mut out = Vec::new();
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            let p = (at.x as f32 + 0.5 + dx as f32, at.y as f32 + 0.5 + dy as f32);
            out.push(fx(p, 0.5, size, color, (dx + dy) & 1 != 0));
        }
    }
    out
}

fn shield(at: Pos, clock: u32, c16: &[u8; 16]) -> Vec<Fx> {
    let a = clock as f32 * 0.012;
    let (cx, cy) = centre(at);
    (0..4)
        .map(|k| {
            let r = a + k as f32 * std::f32::consts::FRAC_PI_2;
            fx(
                (cx + 0.3 * trig::cos(r), cy + 0.3 * trig::sin(r)),
                0.5,
                0.12,
                c16[14],
                true,
            )
        })
        .collect()
}

/// What the effect now playing adds to the picture: lights, and a flare.
pub fn draw(q: &Queue, c16: &[u8; 16], clock: u32) -> (Vec<Fx>, f32) {
    let Some((e, t, f)) = q.current() else {
        return (Vec::new(), 0.0);
    };
    match e {
        Effect::Beam { ray, path } => (beam(*ray, path, t, c16), 0.0),
        Effect::Flight { look, path } => {
            let i = ((t / FLIGHT_MS) as usize).min(path.len().saturating_sub(1));
            let color = c16[look.color.min(15) as usize];
            let out = path.get(i).map(|p| Fx {
                glyph: Some(look.ch),
                ..fx(centre(*p), 0.45, 0.35, color, false)
            });
            (out.into_iter().collect(), 0.0)
        }
        Effect::Explosion { blast, at } => (explosion(*blast, *at, f, c16), 0.0),
        Effect::Dig { path } => {
            let head = (t / DIG_MS) as usize;
            let out = path
                .iter()
                .take(head + 1)
                .map(|p| fx(centre(*p), 0.3, 0.15, c16[11], true));
            (out.collect(), 0.0)
        }
        Effect::Flash { .. } => (Vec::new(), 1.0 - f),
        Effect::Shield { at } => (shield(*at, clock, c16), 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nethacked_scene::Pos;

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
        assert!(matches!(q.current(), Some((Effect::Beam { .. }, _, _))));
        q.elapsed = duration(&Effect::Beam {
            ray: Ray::Fire,
            path: path(4),
        }) + 1;
        assert!(matches!(
            q.current(),
            Some((Effect::Explosion { .. }, _, _))
        ));
        q.elapsed = q.total;
        assert!(q.current().is_none() && !q.playing());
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
}
