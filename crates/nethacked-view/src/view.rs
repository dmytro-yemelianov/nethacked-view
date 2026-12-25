//! `View`: the engine with a memory. It keeps the facing, glides the eye,
//! the creatures and the doors between two scenes, and plays effects.
//!
//! Time enters only through [`View::tick`]; the same calls give the same
//! pixels on every machine.

use crate::assets::Assets;
use crate::bar::{Kept, Layout};
use crate::effects::{self, Queue};
use crate::fall::Falls;
use crate::gaze;
use crate::hall::{self, Open};
use crate::hud;
use crate::modal::{self, Modal};
use crate::motion::Motion;
use crate::palette;
use crate::rel::Rel;
use crate::render::{half_fov, render, Camera, Canvas, Frame};
use crate::sheet::{self, Words};
use crate::sounds::{Heard, Sounds};
use nethacked_scene::trig;
use nethacked_scene::{check_pair, Dir8, Hands, Pos, Scene};
use std::cell::Cell;

/// Nothing in the world moved between the two scenes.
fn same_world(a: &Scene, b: &Scene) -> bool {
    a.turn == b.turn
        && a.level == b.level
        && a.hero == b.hero
        && a.creatures == b.creatures
        && a.cells == b.cells
}

pub struct View {
    pub(crate) assets: Assets,
    scene: Option<Scene>,
    pending: Option<Scene>,
    queue: Queue,
    sounds: Sounds,
    facing: Dir8,
    motion: Motion,
    falls: Falls,
    pub(crate) clock: u32,
    /// Microseconds the clock has not counted yet.
    part_ms: u32,
    pal: [[u8; 3]; 256],
    /// The inventory modal, when open, and the frozen frame under it. The
    /// modal's own methods live in `modal.rs`.
    pub(crate) modal: Option<Modal>,
    /// A game's words over the picture.
    pub(crate) words: Words,
    pub(crate) frozen: Option<Frozen>,
    /// The hall of heroes, before a game; its methods live in `hall.rs`.
    pub(crate) hall: Option<Open>,
    /// What is left of the dark a game begins in, in microseconds.
    pub(crate) veil: u32,
    /// Where the HUD goes; its methods live in `bar.rs`.
    pub(crate) layout: Layout,
    /// The bar's own pixels, while they are good.
    pub(crate) bar: Cell<Option<Kept>>,
    /// Whether the HUD has the small map; a page may have its own.
    pub(crate) map: bool,
    /// The square the player points at.
    mark: Option<Pos>,
    /// The hero looks aside, at what they kick or strike.
    glance: bool,
}

/// The frame the modal opened over: the world does not move under the panel.
pub(crate) struct Frozen {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) px: Vec<u8>,
}

impl View {
    pub fn new(assets: Assets) -> View {
        let pal = assets.palette;
        View {
            assets,
            scene: None,
            pending: None,
            queue: Queue::default(),
            sounds: Sounds::default(),
            facing: Dir8::N,
            motion: Motion::new(Dir8::N),
            falls: Falls::default(),
            clock: 0,
            part_ms: 0,
            pal,
            modal: None,
            words: Words::default(),
            frozen: None,
            hall: None,
            veil: 0,
            layout: Layout::default(),
            bar: Cell::new(None),
            map: true,
            mark: None,
            glance: false,
        }
    }

    /// Takes a scene: checks it, and starts its tweens; its effects play
    /// first. A scene that breaks the contract is refused and changes nothing.
    pub fn take(&mut self, scene: Scene) -> Result<(), Vec<String>> {
        scene.check()?;
        if let Some(last) = self.pending.as_ref().or(self.scene.as_ref()) {
            check_pair(last, &scene)?;
            // Only drawn again, or with other words: what plays goes on.
            if self.queue.playing() && scene.effects.is_empty() && same_world(last, &scene) {
                if self.pending.is_some() {
                    self.pending = Some(scene);
                } else {
                    self.apply(scene);
                }
                return Ok(());
            }
        }
        self.finish_effects();
        self.queue = Queue::new(&scene.effects);
        if self.scene.is_some() && scene.effects.iter().any(effects::waits) {
            self.pending = Some(scene);
        } else {
            // The first scene has nothing to play before, and blows hold
            // nothing up: they play over it.
            self.apply(scene);
        }
        self.glance_at_aim();
        self.hear_effects();
        Ok(())
    }

    /// A kick or a blow aside is looked at while it plays. The facing stays.
    fn glance_at_aim(&mut self) {
        let Some(hero) = self.scene.as_ref().map(|s| s.hero.at) else {
            return;
        };
        let at = self.queue.aim().filter(|at| *at != hero);
        let Some(at) = at else { return };
        let (dx, dy) = (at.x as f32 - hero.x as f32, at.y as f32 - hero.y as f32);
        self.motion.look(trig::atan2(dy, dx), false);
        self.glance = true;
    }

    fn end_glance(&mut self) {
        if std::mem::take(&mut self.glance) {
            self.motion.look(self.facing.angle(), false);
        }
    }

    fn apply(&mut self, new: Scene) {
        // A new scene is the world moving on: the modal's frame is stale.
        self.modal = None;
        self.frozen = None;
        self.bar.set(None);
        let old = self.scene.take();
        let same = old.as_ref().filter(|o| o.level.key == new.level.key);
        if same.is_none_or(|o| o.hero.at != new.hero.at) {
            self.look_ahead();
        }
        match same {
            Some(old) => {
                let glide = self.motion.creatures();
                self.falls.begin(old, &new, &self.queue, &glide);
                self.sounds.change(old, &new);
            }
            None => {
                self.falls.arrive(&new, old.is_none());
                self.sounds.leave();
            }
        }
        self.motion.follow(same, &new);
        self.sounds.walk(self.motion.steps_ahead());
        self.scene = Some(new);
    }

    fn finish_effects(&mut self) {
        self.queue = Queue::default();
        self.falls.hurry();
        self.end_glance();
        if let Some(p) = self.pending.take() {
            self.apply(p);
        }
    }

    /// Hears the effects whose turn has come.
    fn hear_effects(&mut self) {
        if let Some(s) = self.pending.as_ref().or(self.scene.as_ref()) {
            self.sounds.effects(&mut self.queue, s);
        }
    }

    /// The sounds that began since the last call, for a host to play.
    pub fn take_sounds(&mut self) -> Vec<Heard> {
        self.sounds.take(self.motion.eye())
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
        self.mark = None;
        self.glance = false;
        self.facing = d;
        self.motion.face(d);
    }

    /// Turns by `eighths` eighths of a turn, clockwise when positive. It
    /// costs no game time and yields no direction.
    pub fn turn(&mut self, eighths: i32) {
        self.end_glance();
        if self.mark.is_some() {
            self.look_ahead();
        }
        let e = (eighths.rem_euclid(8) + 3) % 8 - 3;
        self.facing = self.facing.turned(e);
        self.motion.turn(e);
    }

    fn look_ahead(&mut self) {
        self.mark = None;
        self.motion.look(self.facing.angle(), false);
    }

    /// Looks down at what lies underfoot, or up again. It costs no game
    /// time; a step looks up by itself.
    pub fn look_down(&mut self, on: bool) {
        self.mark = None;
        self.motion.look(self.facing.angle(), on);
    }

    /// Frames a square and looks at it, down if it is near; `None` looks
    /// ahead again. The facing stays. Without `look` it is only framed, and
    /// the picture stands still, as it must under a pointer.
    pub fn set_mark(&mut self, at: Option<Pos>, look: bool) {
        let hero = self.scene.as_ref().map(|s| s.hero.at);
        let (Some(at), Some(hero)) = (at, hero) else {
            return self.look_ahead();
        };
        self.mark = Some(at);
        if !look {
            return;
        }
        let (dx, dy) = (at.x as f32 - hero.x as f32, at.y as f32 - hero.y as f32);
        let angle = if at == hero {
            self.facing.angle()
        } else {
            trig::atan2(dy, dx)
        };
        self.motion.look(angle, at == hero || at.touches(hero));
    }

    /// The square at a point of a frame `w` by `h`; `None` over the HUD's bar
    /// or off the map.
    pub fn square_at(&self, w: usize, h: usize, x: i32, y: i32) -> Option<Pos> {
        let sc = self.scene.as_ref()?;
        let tall = self.picture_height(sc, h);
        if w < 8 || !(0..w as i32).contains(&x) || !(0..tall as i32).contains(&y) {
            return None;
        }
        let mut cam = self.camera(sc);
        cam.half_fov = half_fov(w, h);
        let (cam, horizon) = cam.leaned(sc, w, tall);
        let fr = Frame::new(sc, &cam, &self.assets, self.clock, (w, tall), horizon);
        gaze::square_at(&fr, x as usize, y as usize)
    }

    /// The compass step a key means, through the facing.
    pub fn step(&self, rel: Rel) -> Dir8 {
        self.facing.turned(rel.eighths())
    }

    pub fn tick(&mut self, ms: u32) {
        self.tick_us(ms.saturating_mul(1000));
    }

    /// Time goes on by `us` microseconds. A fast screen's frame is no whole
    /// number of milliseconds, and in a turn one is ten pixels.
    pub fn tick_us(&mut self, us: u32) {
        // The world stands still under the modal.
        if self.modal.is_some() {
            return;
        }
        self.motion.advance(us);
        self.falls.advance(us);
        self.sounds.walk(self.motion.steps_ahead());
        self.veil = self.veil.saturating_sub(us);
        if let Some(open) = &mut self.hall {
            open.advance(us);
        }
        let part = self.part_ms.saturating_add(us);
        self.part_ms = part % 1000;
        let ms = part / 1000;
        self.clock = self.clock.wrapping_add(ms);
        if self.queue.playing() {
            self.queue.elapsed = self.queue.elapsed.saturating_add(ms);
            self.hear_effects();
            if self.queue.shown() {
                if let Some(p) = self.pending.take() {
                    self.apply(p);
                }
            }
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
        let hall = self.hall.as_ref().is_some_and(|o| !o.still());
        self.pending.is_some()
            || self.queue.playing()
            || !self.motion.done()
            || !self.falls.done()
            || hall
            || self.veil > 0
    }

    /// The hero dies now: the game's words are not shown until it is over.
    pub fn dying(&self) -> bool {
        !self.falls.1.done()
    }

    /// The hands of `sc` without what was just thrown from them.
    fn throwing(&self, sc: &Scene) -> Option<Hands> {
        let hands = sc.hero.hands.as_ref()?;
        let then = self.pending.as_ref()?.hero.hands.as_ref()?.main.as_ref();
        let main = self.queue.in_hand(sc.hero.at, hands.main.as_ref(), then)?;
        Some(Hands {
            main: main.cloned(),
            ..hands.clone()
        })
    }

    pub(crate) fn camera(&self, sc: &Scene) -> Camera {
        let mut cam = Camera::at(sc, self.facing);
        (cam.x, cam.y, cam.angle) = self.motion.eye();
        cam.eye = if sc.hero.levitating {
            0.62 + 0.03 * trig::sin(self.clock as f32 * 0.003)
        } else if sc.hero.riding {
            0.62
        } else {
            0.5
        };
        cam.down = self.motion.down().0;
        cam.mark = self.mark;
        cam.sway = self.motion.sway();
        cam.doors = self.motion.doors();
        cam.glide = self.motion.creatures();
        if self.queue.playing() {
            effects::draw(&self.queue, sc, self.pending.as_ref(), &mut cam);
            cam.hands = self.throwing(sc);
        }
        self.falls.show(sc, &mut cam);
        cam
    }

    /// Whether the compass shows: no window and nothing underfoot lies there.
    pub(crate) fn dial(&self) -> bool {
        self.modal.is_none() && self.words.sheet.is_empty() && !self.motion.down().1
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
            hud::draw(canvas, &self.assets, sc, cam.angle, eye, self.dial());
        }
    }

    /// The picture and the HUD over it. With the modal open, the frame the
    /// modal opened over is drawn again from its frozen copy, the panel over
    /// it: the world does not tick, so the two are the same every frame.
    pub fn render(&mut self, canvas: &mut Canvas) {
        if self.modal.is_none() {
            if !self.draw_hall(canvas) {
                self.draw_world(canvas, true);
            }
            if self.veil > 0 {
                hall::veil(canvas, &self.assets, self.veil);
            }
            if canvas.pixels.len() >= canvas.width * canvas.height {
                let pack = self.scene.as_ref().map_or(&[][..], |s| &s.hud.inventory);
                let dial = self.layout == Layout::Overlay;
                if !self.dying() {
                    sheet::draw(canvas, &self.assets, &self.words, pack, dial);
                }
            }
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
        self.motion.eye()
    }

    /// The scene now shown, if any.
    pub fn scene(&self) -> Option<&Scene> {
        self.scene.as_ref()
    }

    pub fn assets(&self) -> &Assets {
        &self.assets
    }

    pub fn assets_mut(&mut self) -> &mut Assets {
        self.bar.set(None);
        &mut self.assets
    }

    /// Clears the active scene, pending effects, facing and tweens while
    /// keeping the loaded assets. A modal closes: its world is gone.
    pub fn reset(&mut self) {
        self.modal = None;
        self.frozen = None;
        self.bar.set(None);
        self.scene = None;
        self.pending = None;
        self.queue = Queue::default();
        self.mark = None;
        self.glance = false;
        self.sounds = Sounds::default();
        self.facing = Dir8::N;
        self.motion = Motion::new(Dir8::N);
        self.clock = 0;
        self.part_ms = 0;
        self.pal = self.assets.palette;
    }
}
