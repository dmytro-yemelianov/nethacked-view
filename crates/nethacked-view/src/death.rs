//! The hero's death: the hands drop, the eye falls to the floor, and the
//! picture goes dark and red at its edges. The game's words wait for it.

use crate::assets::Assets;
use crate::palette::{shade, RAMP_RED};
use crate::render::{Camera, Canvas};
use crate::texture::rnd;

/// The eye is on the floor by then, and all is over by then.
const FLOOR_US: u32 = 500_000;
const OVER_US: u32 = 1_100_000;
/// Where the eye lies, in squares of wall height.
const LOW: f32 = 0.1;

#[derive(Default)]
pub struct Death {
    /// The last blow comes only then, in microseconds.
    wait: u32,
    since: Option<u32>,
}

impl Death {
    /// The scene shown now says whether the hero is `dead`; the blow comes in
    /// `wait` microseconds. A death goes on until it is over, or the hero
    /// lives.
    pub fn follow(&mut self, dead: bool, wait: u32) {
        if !dead {
            *self = Death::default();
        } else if self.since.is_none() {
            (self.wait, self.since) = (wait, Some(0));
        }
    }

    /// The first scene shown: a hero who is dead in it died before.
    pub fn found(&mut self, dead: bool) {
        *self = Death {
            wait: 0,
            since: dead.then_some(OVER_US),
        };
    }

    pub fn advance(&mut self, us: u32) {
        let late = us.saturating_sub(self.wait);
        self.wait = self.wait.saturating_sub(us);
        if let Some(t) = &mut self.since {
            *t = t.saturating_add(late).min(OVER_US);
        }
    }

    pub fn hurry(&mut self) {
        self.wait = 0;
    }

    /// Nobody dies now: all live, or it is over.
    pub fn done(&self) -> bool {
        self.since.is_none_or(|t| t >= OVER_US)
    }

    pub fn show(&self, cam: &mut Camera) {
        let Some(t) = self.since else { return };
        let fallen = (t as f32 / FLOOR_US as f32).min(1.0);
        cam.slump = fallen * fallen;
        cam.eye += (LOW - cam.eye) * cam.slump;
        cam.gloom = t as f32 / OVER_US as f32;
    }
}

/// Darkens the picture by `gloom`, 0 to 1, most at its edges, and lets blood
/// in there, in blocks of `unit` pixels.
pub fn gloom(a: &Assets, gloom: f32, unit: usize, canvas: &mut Canvas) {
    if gloom <= 0.0 {
        return;
    }
    let (w, h) = (canvas.width, canvas.height);
    for y in 0..h {
        let by = y / unit;
        let v = ((by * unit) as f32 / h as f32 - 0.5) * 2.0;
        for (bx, run) in canvas.pixels[y * w..][..w].chunks_mut(unit).enumerate() {
            let u = ((bx * unit) as f32 / w as f32 - 0.5) * 2.0;
            let out = ((u * u + v * v) / 2.0).min(1.0);
            if rnd(bx as i32, by as i32, 6) < gloom * (out * 1.5 - 0.45) {
                run.fill(shade(RAMP_RED, 0.5 - 0.3 * out * gloom));
                continue;
            }
            let level = 31.0 - gloom * (9.0 + 14.0 * out);
            let dark = a.light(level.max(0.0) as usize);
            for p in run {
                *p = dark[*p as usize];
            }
        }
    }
}
