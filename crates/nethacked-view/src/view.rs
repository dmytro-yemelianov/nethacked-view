//! `View`: the engine with a memory. It keeps the facing, glides the eye,
//! the creatures and the doors between two scenes, and plays effects.
//!
//! Time enters only through [`View::tick`]; the same calls give the same
//! pixels on every machine.

use crate::assets::Assets;
use crate::bar::Layout;
use crate::effects::{self, Queue};
use crate::hud;
use crate::modal::{self, Modal};
use crate::palette;
use crate::render::{half_fov, render, Camera, Canvas};
use crate::tween::Glide;
use nethacked_scene::trig;
use nethacked_scene::{check_pair, Dir8, Pos, Scene, Terrain};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_4, TAU};

/// A step key relative to the facing.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Rel {
    Forward,
    Back,
    Left,
    Right,
    ForwardLeft,
    ForwardRight,
    BackLeft,
    BackRight,
}

impl Rel {
    /// Eighths of a turn, clockwise, from the facing to the step.
    pub fn eighths(self) -> i32 {
        match self {
            Rel::Forward => 0,
            Rel::ForwardRight => 1,
            Rel::Right => 2,
            Rel::BackRight => 3,
            Rel::Back => 4,
            Rel::BackLeft => 5,
            Rel::Left => 6,
            Rel::ForwardLeft => 7,
        }
    }
}

pub const HERO_MS: u32 = 120;
pub const TURN_MS: u32 = 100;
pub const DOOR_MS: u32 = 150;
pub const CREATURE_MS: u32 = 120;
/// Steps the eye may owe the hero before it gives up and jumps.
const MAX_QUEUED_STEPS: usize = 16;

struct CreatureGlide {
    index: usize,
    track: u32,
    x: Glide,
    y: Glide,
}

struct DoorGlide {
    at: Pos,
    swing: Glide,
}

pub struct View {
    pub(crate) assets: Assets,
    scene: Option<Scene>,
    pending: Option<Scene>,
    queue: Queue,
    facing: Dir8,
    angle: Glide,
    hero: (Glide, Glide),
    /// Squares the eye still walks to, one step each, after the glide now
    /// running: a step that comes before the last is done waits its turn, so
    /// the eye goes along the hero's way and never cuts across it.
    hero_path: VecDeque<(f32, f32)>,
    creatures: Vec<CreatureGlide>,
    doors: Vec<DoorGlide>,
    pub(crate) clock: u32,
    pal: [[u8; 3]; 256],
    /// The inventory modal, when open, and the frozen frame under it. The
    /// modal's own methods live in `modal.rs`.
    pub(crate) modal: Option<Modal>,
    pub(crate) frozen: Option<Frozen>,
    /// Where the HUD goes; its methods live in `bar.rs`.
    pub(crate) layout: Layout,
    /// Whether the HUD has the small map; a page may have its own.
    pub(crate) map: bool,
}

/// The frame the modal opened over: the world does not move under the panel.
pub(crate) struct Frozen {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) px: Vec<u8>,
}

fn centre(p: Pos) -> (f32, f32) {
    (p.x as f32 + 0.5, p.y as f32 + 0.5)
}

impl View {
    pub fn new(assets: Assets) -> View {
        let pal = assets.palette;
        View {
            assets,
            scene: None,
            pending: None,
            queue: Queue::default(),
            facing: Dir8::N,
            angle: Glide::at(Dir8::N.angle()),
            hero: (Glide::at(0.0), Glide::at(0.0)),
            hero_path: VecDeque::new(),
            creatures: Vec::new(),
            doors: Vec::new(),
            clock: 0,
            pal,
            modal: None,
            frozen: None,
            layout: Layout::default(),
            map: true,
        }
    }

    /// Takes a scene: checks it, and starts its tweens; its effects play
    /// first. A scene that breaks the contract is refused and changes nothing.
    pub fn take(&mut self, scene: Scene) -> Result<(), Vec<String>> {
        scene.check()?;
        if let Some(last) = self.pending.as_ref().or(self.scene.as_ref()) {
            check_pair(last, &scene)?;
        }
        self.finish_effects();
        let queue = Queue::new(&scene.effects);
        if self.scene.is_some() && !scene.effects.is_empty() {
            self.pending = Some(scene);
        } else {
            // The first scene has nothing to play before: its effects play over it.
            self.apply(scene);
        }
        self.queue = queue;
        Ok(())
    }

    fn apply(&mut self, new: Scene) {
        // A new scene is the world moving on: the modal's frame is stale.
        self.modal = None;
        self.frozen = None;
        let old = self.scene.take();
        let cut = old.as_ref().is_none_or(|o| o.level.key != new.level.key);
        self.apply_hero(old.as_ref().filter(|_| !cut), &new);
        match old.as_ref().filter(|_| !cut) {
            Some(o) => self.start_glides(o, &new),
            None => {
                self.creatures.clear();
                self.doors.clear();
            }
        }
        self.scene = Some(new);
    }

    /// The eye follows the hero: a step to a next square glides, steps that
    /// come while it glides queue up (at most a few; more and it jumps), the
    /// same square keeps the glide as it is, and anything else is a cut.
    fn apply_hero(&mut self, old: Option<&Scene>, new: &Scene) {
        let to = centre(new.hero.at);
        let Some(o) = old else {
            self.hero = (Glide::at(to.0), Glide::at(to.1));
            self.hero_path.clear();
            return;
        };
        if o.hero.at == new.hero.at {
            return;
        }
        if !o.hero.at.touches(new.hero.at) || self.hero_path.len() >= MAX_QUEUED_STEPS {
            self.hero = (Glide::at(to.0), Glide::at(to.1));
            self.hero_path.clear();
        } else if self.hero.0.done() && self.hero.1.done() && self.hero_path.is_empty() {
            let from = (self.hero.0.value(), self.hero.1.value());
            self.hero = (
                Glide::to(from.0, to.0, HERO_MS),
                Glide::to(from.1, to.1, HERO_MS),
            );
        } else {
            self.hero_path.push_back(to);
        }
    }

    fn start_glides(&mut self, old: &Scene, new: &Scene) {
        // Where each tracked creature is shown now: on its glide, or on its square.
        let shown = |track: u32, at: Pos, gl: &[CreatureGlide]| {
            gl.iter()
                .find(|g| g.track == track)
                .map_or(centre(at), |g| (g.x.value(), g.y.value()))
        };
        let before = std::mem::take(&mut self.creatures);
        for (i, c) in new.creatures.iter().enumerate() {
            let Some(t) = c.track else { continue };
            let Some(o) = old.creatures.iter().find(|o| o.track == Some(t)) else {
                continue;
            };
            let at = centre(c.at);
            if o.at == c.at {
                // Not moved: a glide that runs goes on.
                if let Some(g) = before.iter().find(|g| g.track == t) {
                    self.creatures.push(CreatureGlide {
                        index: i,
                        track: t,
                        x: g.x,
                        y: g.y,
                    });
                }
            } else {
                let f = shown(t, o.at, &before);
                self.creatures.push(CreatureGlide {
                    index: i,
                    track: t,
                    x: Glide::to(f.0, at.0, CREATURE_MS),
                    y: Glide::to(f.1, at.1, CREATURE_MS),
                });
            }
        }
        let running = std::mem::take(&mut self.doors);
        for (i, (a, b)) in old.cells.iter().zip(&new.cells).enumerate() {
            if let (
                Some(Terrain::Door { open: o1, wall: w1 }),
                Some(Terrain::Door { open: o2, wall: w2 }),
            ) = (a.terrain, b.terrain)
            {
                let w = new.level.width as usize;
                let at = Pos::new((i % w) as u16, (i / w) as u16);
                if o1 != o2 && w1 == w2 {
                    // From where the leaf is now, if it still swings.
                    let from = running
                        .iter()
                        .find(|d| d.at == at)
                        .map_or(o1 as u8 as f32, |d| d.swing.value());
                    self.doors.push(DoorGlide {
                        at,
                        swing: Glide::to(from, o2 as u8 as f32, DOOR_MS),
                    });
                } else if let Some(d) = running.iter().find(|d| d.at == at) {
                    self.doors.push(DoorGlide { at, swing: d.swing });
                }
            }
        }
    }

    fn finish_effects(&mut self) {
        self.queue = Queue::default();
        if let Some(p) = self.pending.take() {
            self.apply(p);
        }
    }

    /// Cuts the effects that still play; the scene shows at once.
    pub fn skip_effects(&mut self) {
        self.finish_effects();
    }

    /// The facing, as a compass direction.
    pub fn facing(&self) -> Dir8 {
        self.facing
    }

    /// Sets the facing with no glide.
    pub fn set_facing(&mut self, d: Dir8) {
        self.facing = d;
        self.angle = Glide::at(d.angle());
    }

    /// Turns by `eighths` eighths of a turn, clockwise when positive. It
    /// costs no game time and yields no direction.
    pub fn turn(&mut self, eighths: i32) {
        let e = (eighths.rem_euclid(8) + 3) % 8 - 3;
        // Whole turns are taken off, or a hero who spins for hours would lose
        // the angle's precision.
        let turns = (self.angle.to / TAU).trunc() * TAU;
        let shown = self.angle.value() - turns;
        let target = self.angle.to - turns + e as f32 * FRAC_PI_4;
        self.facing = self.facing.turned(e);
        self.angle = if self.angle.done() {
            Glide::to(shown, target, TURN_MS)
        } else {
            // A turn that comes before the last is done goes on at speed.
            Glide::linear(shown, target, TURN_MS)
        };
    }

    /// The compass step a key means, through the facing.
    pub fn step(&self, rel: Rel) -> Dir8 {
        self.facing.turned(rel.eighths())
    }

    pub fn tick(&mut self, ms: u32) {
        // The world stands still under the modal.
        if self.modal.is_some() {
            return;
        }
        self.clock = self.clock.wrapping_add(ms);
        self.angle.advance(ms);
        self.advance_hero(ms);
        for c in &mut self.creatures {
            c.x.advance(ms);
            c.y.advance(ms);
        }
        self.creatures.retain(|c| !c.x.done());
        for d in &mut self.doors {
            d.swing.advance(ms);
        }
        self.doors.retain(|d| !d.swing.done());
        if self.queue.playing() {
            self.queue.elapsed = self.queue.elapsed.saturating_add(ms);
            if !self.queue.playing() {
                self.finish_effects();
            }
        }
        let hallu = self.scene.as_ref().is_some_and(|s| s.hero.hallucinating);
        self.pal = if hallu {
            palette::hue_turned(&self.assets.palette, (self.clock % 4000) as f32 / 4000.0)
        } else {
            self.assets.palette
        };
    }

    /// The eye walks its glide, faster the more steps wait behind it.
    fn advance_hero(&mut self, ms: u32) {
        let speed = 1 + 2 * self.hero_path.len() as u32;
        let mut left = ms.saturating_mul(speed);
        loop {
            let rest = self.hero.0.dur.saturating_sub(self.hero.0.t);
            let Some(next) = self.hero_path.front().copied().filter(|_| left >= rest) else {
                self.hero.0.advance(left);
                self.hero.1.advance(left);
                return;
            };
            self.hero_path.pop_front();
            left -= rest;
            let (x, y) = (self.hero.0.to, self.hero.1.to);
            self.hero = (
                Glide::linear(x, next.0, HERO_MS),
                Glide::linear(y, next.1, HERO_MS),
            );
        }
    }

    /// A tween or an effect still plays.
    pub fn busy(&self) -> bool {
        self.pending.is_some()
            || self.queue.playing()
            || !self.angle.done()
            || !self.hero.0.done()
            || !self.hero.1.done()
            || !self.hero_path.is_empty()
            || !self.creatures.is_empty()
            || !self.doors.is_empty()
    }

    pub(crate) fn camera(&self, sc: &Scene) -> Camera {
        let mut cam = Camera::at(sc, self.facing);
        cam.x = self.hero.0.value();
        cam.y = self.hero.1.value();
        cam.angle = self.angle.value();
        cam.eye = if sc.hero.levitating {
            0.62 + 0.03 * trig::sin(self.clock as f32 * 0.003)
        } else if sc.hero.riding {
            0.62
        } else {
            0.5
        };
        cam.doors = self.doors.iter().map(|d| (d.at, d.swing.value())).collect();
        cam.glide = self
            .creatures
            .iter()
            .map(|c| (c.index, c.x.value(), c.y.value()))
            .collect();
        if self.queue.playing() {
            let (fx, flash) = effects::draw(&self.queue, &self.assets.c16, self.clock);
            cam.fx = fx;
            cam.flash = flash;
        }
        cam
    }

    /// The world and, when `hud`, the HUD over it. The modal plays no part:
    /// the world behind it is drawn as if it were closed.
    fn draw_world(&self, canvas: &mut Canvas, hud: bool) {
        let Some(sc) = &self.scene else {
            canvas.pixels.fill(0);
            return;
        };
        if hud && self.layout == Layout::Bar && self.draw_barred(canvas, sc) {
            return;
        }
        let mut cam = self.camera(sc);
        cam.half_fov = half_fov(canvas.width, canvas.height);
        render(sc, &cam, &self.assets, self.clock, canvas);
        if hud && canvas.pixels.len() >= canvas.width * canvas.height {
            let eye = self.map.then_some((cam.x, cam.y));
            hud::draw(canvas, &self.assets, sc, cam.angle, eye);
        }
    }

    /// The picture and the HUD over it. With the modal open, the frame the
    /// modal opened over is drawn again from its frozen copy, the panel over
    /// it: the world does not tick, so the two are the same every frame.
    pub fn render(&mut self, canvas: &mut Canvas) {
        if self.modal.is_none() {
            self.draw_world(canvas, true);
            return;
        };
        let (w, h) = (canvas.width, canvas.height);
        if self
            .frozen
            .as_ref()
            .is_none_or(|f| f.width != w || f.height != h)
        {
            let mut px = vec![0u8; w * h];
            self.draw_world(
                &mut Canvas {
                    width: w,
                    height: h,
                    pixels: &mut px,
                },
                true,
            );
            self.frozen = Some(Frozen {
                width: w,
                height: h,
                px,
            });
        }
        if let (Some(f), Some(m)) = (self.frozen.as_ref(), self.modal) {
            if canvas.pixels.len() == f.px.len() {
                canvas.pixels.copy_from_slice(&f.px);
                let items = self
                    .scene
                    .as_ref()
                    .map(|s| s.hud.inventory.as_slice())
                    .unwrap_or(&[]);
                modal::draw(canvas, &self.assets, items, &m);
            }
        }
    }

    /// The picture alone, as if the modal were closed.
    pub fn render_world(&self, canvas: &mut Canvas) {
        self.draw_world(canvas, false);
    }

    pub fn palette(&self) -> &[[u8; 3]; 256] {
        &self.pal
    }

    /// Where the eye is now: x, y (in squares) and the angle.
    pub fn eye(&self) -> (f32, f32, f32) {
        (self.hero.0.value(), self.hero.1.value(), self.angle.value())
    }

    /// The scene now shown, if any.
    pub fn scene(&self) -> Option<&Scene> {
        self.scene.as_ref()
    }

    pub fn assets(&self) -> &Assets {
        &self.assets
    }

    pub fn assets_mut(&mut self) -> &mut Assets {
        &mut self.assets
    }

    /// Clears the active scene, pending effects, facing and tweens while
    /// keeping the loaded assets. A modal closes: its world is gone.
    pub fn reset(&mut self) {
        self.modal = None;
        self.frozen = None;
        self.scene = None;
        self.pending = None;
        self.queue = Queue::default();
        self.facing = Dir8::N;
        self.angle = Glide::at(Dir8::N.angle());
        self.hero = (Glide::at(0.0), Glide::at(0.0));
        self.hero_path.clear();
        self.creatures.clear();
        self.doors.clear();
        self.clock = 0;
        self.pal = self.assets.palette;
    }
}
