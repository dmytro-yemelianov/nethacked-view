//! `View`: the engine with a memory. It keeps the facing, glides the eye,
//! the creatures and the doors between two scenes, and plays effects.
//!
//! Time enters only through [`View::tick`]; the same calls give the same
//! pixels on every machine.

use crate::assets::Assets;
use crate::effects::{self, Queue};
use crate::hud;
use crate::palette;
use crate::render::{render, Camera, Canvas};
use crate::tween::Glide;
use nethacked_scene::{check_pair, Dir8, Pos, Scene, Terrain};
use std::f32::consts::FRAC_PI_4;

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

struct CreatureGlide {
    index: usize,
    x: Glide,
    y: Glide,
}

struct DoorGlide {
    at: Pos,
    swing: Glide,
}

pub struct View {
    assets: Assets,
    scene: Option<Scene>,
    pending: Option<Scene>,
    queue: Queue,
    facing: Dir8,
    angle: Glide,
    hero: (Glide, Glide),
    creatures: Vec<CreatureGlide>,
    doors: Vec<DoorGlide>,
    clock: u32,
    pal: [[u8; 3]; 256],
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
            creatures: Vec::new(),
            doors: Vec::new(),
            clock: 0,
            pal,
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
        let old = self.scene.take();
        let cut = old.as_ref().is_none_or(|o| o.level.key != new.level.key);
        self.creatures.clear();
        self.doors.clear();
        let to = centre(new.hero.at);
        let from = (self.hero.0.value(), self.hero.1.value());
        let near = old
            .as_ref()
            .is_some_and(|o| o.hero.at.touches(new.hero.at) && o.hero.at != new.hero.at);
        if cut || !near {
            self.hero = (Glide::at(to.0), Glide::at(to.1));
        } else {
            self.hero = (
                Glide::to(from.0, to.0, HERO_MS),
                Glide::to(from.1, to.1, HERO_MS),
            );
        }
        if let (Some(o), false) = (&old, cut) {
            self.start_glides(o, &new);
        }
        self.scene = Some(new);
    }

    fn start_glides(&mut self, old: &Scene, new: &Scene) {
        for (i, c) in new.creatures.iter().enumerate() {
            let Some(t) = c.track else { continue };
            let Some(o) = old.creatures.iter().find(|o| o.track == Some(t)) else {
                continue;
            };
            if o.at != c.at {
                let (f, to) = (centre(o.at), centre(c.at));
                self.creatures.push(CreatureGlide {
                    index: i,
                    x: Glide::to(f.0, to.0, CREATURE_MS),
                    y: Glide::to(f.1, to.1, CREATURE_MS),
                });
            }
        }
        for (i, (a, b)) in old.cells.iter().zip(&new.cells).enumerate() {
            if let (
                Some(Terrain::Door { open: o1, wall: w1 }),
                Some(Terrain::Door { open: o2, wall: w2 }),
            ) = (a.terrain, b.terrain)
            {
                if o1 != o2 && w1 == w2 {
                    let w = new.level.width as usize;
                    let at = Pos::new((i % w) as u16, (i / w) as u16);
                    self.doors.push(DoorGlide {
                        at,
                        swing: Glide::to(o1 as u8 as f32, o2 as u8 as f32, DOOR_MS),
                    });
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
        let e = (eighths + 3).rem_euclid(8) - 3;
        let shown = self.angle.value();
        let target = self.angle.to + e as f32 * FRAC_PI_4;
        self.facing = self.facing.turned(e);
        self.angle = Glide::to(shown, target, TURN_MS);
    }

    /// The compass step a key means, through the facing.
    pub fn step(&self, rel: Rel) -> Dir8 {
        self.facing.turned(rel.eighths())
    }

    pub fn tick(&mut self, ms: u32) {
        self.clock = self.clock.wrapping_add(ms);
        self.angle.advance(ms);
        self.hero.0.advance(ms);
        self.hero.1.advance(ms);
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
            self.queue.elapsed += ms;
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

    /// A tween or an effect still plays.
    pub fn busy(&self) -> bool {
        self.pending.is_some()
            || self.queue.playing()
            || !self.angle.done()
            || !self.hero.0.done()
            || !self.hero.1.done()
            || !self.creatures.is_empty()
            || !self.doors.is_empty()
    }

    fn camera(&self, sc: &Scene) -> Camera {
        let mut cam = Camera::at(sc, self.facing);
        cam.x = self.hero.0.value();
        cam.y = self.hero.1.value();
        cam.angle = self.angle.value();
        cam.eye = if sc.hero.levitating {
            0.62 + 0.03 * (self.clock as f32 * 0.003).sin()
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

    fn draw(&self, canvas: &mut Canvas, hud: bool) {
        let Some(sc) = &self.scene else {
            canvas.pixels.fill(0);
            return;
        };
        let cam = self.camera(sc);
        render(sc, &cam, &self.assets, self.clock, canvas);
        if hud {
            hud::draw(canvas, &self.assets, sc, cam.angle, (cam.x, cam.y));
        }
    }

    /// The picture and the HUD over it.
    pub fn render(&self, canvas: &mut Canvas) {
        self.draw(canvas, true);
    }

    /// The picture alone.
    pub fn render_world(&self, canvas: &mut Canvas) {
        self.draw(canvas, false);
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
}
