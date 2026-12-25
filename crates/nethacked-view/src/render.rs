//! `render`: a pure function from a scene, a camera and a time to indexed pixels.

use crate::acts::Act;
use crate::assets::Assets;
use crate::death;
use crate::fall::Falling;
use crate::fist::Whose;
use crate::flat;
use crate::foot::{self, Kick};
use crate::gaze;
use crate::hands;
use crate::hurt::Hurt;
use crate::light::Lit;
use crate::palette::KEY;
use crate::particles::Fx;
use crate::quoin;
use crate::raycast::{cast, Basis, Column, Hit, Layer, Surf};
use crate::sprites;
use crate::stairs;
use crate::states;
use crate::swing::Swings;
use crate::underfoot;
use nethacked_scene::trig;
use nethacked_scene::{Dir8, Hands, Look, Objects, Pos, Scene};

/// An indexed picture to draw into.
pub struct Canvas<'a> {
    pub width: usize,
    pub height: usize,
    pub pixels: &'a mut [u8],
}

/// A thing in flight: its look, where it is, and how high.
#[derive(Clone, Debug, PartialEq)]
pub struct Flying {
    pub look: Look,
    pub x: f32,
    pub y: f32,
    /// `None` when it rolls on the ground.
    pub float: Option<f32>,
}

/// Where the eye is. Positions are in squares: square (x, y) spans
/// x..x+1, y..y+1. The angle is east 0, clockwise on screen (`Dir8::angle`).
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    /// Eye height in squares of wall height; 0.5 is the middle.
    pub eye: f32,
    /// Doors in the middle of a swing: (square, 0 closed to 1 open).
    pub doors: Vec<(Pos, f32)>,
    /// Creatures drawn off their square: on their way to it.
    pub glide: Vec<crate::motion::Gliding>,
    /// What creatures do that are in a blow, by their place in the scene.
    pub acts: Vec<(usize, Act)>,
    /// How the hands swing with the hero's step: aside and down.
    pub sway: (f32, f32),
    /// The blocks of the effects that play.
    pub fx: Vec<Fx>,
    pub flying: Option<Flying>,
    /// The killed on their way down.
    pub falling: Vec<Falling>,
    /// What squares have instead of what the scene says lies there.
    pub left: Vec<(Pos, Option<Objects>)>,
    /// A white flare, 0 to 1.
    pub flash: f32,
    /// How freshly the hero was hit, and from where.
    pub hurt: Hurt,
    /// The hands while a thing thrown from them flies; `None` takes the
    /// scene's.
    pub hands: Option<Hands>,
    /// The hero's blows under way.
    pub swings: Swings,
    /// The hero's kick under way.
    pub kick: Option<Kick>,
    /// The hands' unit in pixels, when the picture is only a part of the
    /// frame; `None` takes it from the picture's height.
    pub unit: Option<usize>,
    /// Half the horizontal field of view, in radians.
    pub half_fov: f32,
    /// How far the dead hero's hands and eye have dropped, 0 to 1.
    pub slump: f32,
    /// How dark death has made the picture, 0 to 1.
    pub gloom: f32,
    /// How far the hero looks down at the ground underfoot, 0 to 1.
    pub down: f32,
    /// How deep the picture is up to the hero, when the eye stands behind
    /// them: what is nearer is not in the way.
    pub behind: f32,
    /// How far the eye has stepped back from the hero, when it leans.
    pub back: f32,
    /// The square the player points at.
    pub mark: Option<Pos>,
}

impl Camera {
    /// The eye in the middle of the hero's square, looking `facing`.
    pub fn at(scene: &Scene, facing: Dir8) -> Camera {
        Camera {
            x: scene.hero.at.x as f32 + 0.5,
            y: scene.hero.at.y as f32 + 0.5,
            angle: facing.angle(),
            eye: 0.5,
            doors: Vec::new(),
            glide: Vec::new(),
            acts: Vec::new(),
            sway: (0.0, 0.0),
            fx: Vec::new(),
            flying: None,
            falling: Vec::new(),
            left: Vec::new(),
            flash: 0.0,
            hurt: Hurt::default(),
            hands: None,
            swings: Swings::default(),
            kick: None,
            unit: None,
            half_fov: HALF_FOV,
            slump: 0.0,
            gloom: 0.0,
            down: 0.0,
            behind: 0.0,
            back: 0.0,
            mark: None,
        }
    }
}

/// The horizontal field of view is about 66 degrees, in a frame of 8 to 5.
pub const HALF_FOV: f32 = 33.0 * std::f32::consts::PI / 180.0;

/// Half the horizontal field of view of a whole frame. A frame wider than
/// 8 to 5 sees more at its sides, not less at its top: things keep their size
/// and their shape.
pub fn half_fov(w: usize, h: usize) -> f32 {
    if w * 5 <= h * 8 {
        return HALF_FOV;
    }
    trig::atan2(trig::tan(HALF_FOV) * w as f32 * 5.0, h as f32 * 8.0)
}

/// Everything one frame needs.
pub struct Frame<'a> {
    pub scene: &'a Scene,
    pub cam: &'a Camera,
    pub assets: &'a Assets,
    pub lit: Lit<'a>,
    pub basis: Basis,
    pub w: usize,
    pub h: usize,
    pub proj: f32,
    pub horizon: f32,
    pub time: u32,
    pub floor_d: Vec<f32>,
    pub ceil_d: Vec<f32>,
}

impl<'a> Frame<'a> {
    pub(crate) fn new(
        scene: &'a Scene,
        cam: &'a Camera,
        assets: &'a Assets,
        time: u32,
        (w, h): (usize, usize),
        horizon: f32,
    ) -> Frame<'a> {
        let mut basis = Basis::new(cam.x, cam.y, cam.angle, cam.half_fov);
        (basis.behind, basis.back) = (cam.behind, cam.back);
        let proj = (w as f32 / 2.0) / trig::tan(cam.half_fov);
        let floor_d = (0..h)
            .map(|y| cam.eye * proj / (y as f32 + 0.5 - horizon).max(0.01))
            .collect();
        let ceil_d = (0..h)
            .map(|y| (1.0 - cam.eye) * proj / (horizon - y as f32 - 0.5).max(0.01))
            .collect();
        Frame {
            scene,
            cam,
            assets,
            lit: Lit::new(scene),
            basis,
            w,
            h,
            proj,
            horizon,
            time,
            floor_d,
            ceil_d,
        }
    }

    /// The pixel rows of a wall at depth `d`: (top, bottom), unclamped.
    pub fn wall_span(&self, d: f32) -> (f32, f32) {
        let k = self.proj / d.max(0.01);
        (
            self.horizon - (1.0 - self.cam.eye) * k,
            self.horizon + self.cam.eye * k,
        )
    }

    pub fn phase(&self, slow: u32) -> u32 {
        self.time / slow
    }
}

/// A wall hit's column between rows `y0` and `y1` (unclamped), pixel by pixel.
fn hit_pixels(fr: &Frame, hit: &Hit, masked: bool, mut put: impl FnMut(usize, u8)) {
    let (top, bot) = fr.wall_span(hit.dist);
    let ya = top.max(0.0) as usize;
    let yb = (bot.max(0.0) as usize).min(fr.h);
    let id = match hit.surf {
        Surf::Tex(id) => id,
        Surf::Dressed(id) => {
            let scale = 64.0 / (bot - top).max(0.01);
            let table = &fr.assets.maps[hit.map];
            let stone = quoin::Stone::of(fr.assets.tex_var(id, 0));
            for y in ya..yb {
                let v = ((y as f32 + 0.5 - top) * scale) as i32;
                put(y, table[stone.at((hit.u * 64.0) as i32, v) as usize]);
            }
            return;
        }
        Surf::Black => {
            if !masked {
                (ya..yb).for_each(|y| put(y, 0));
            }
            return;
        }
    };
    let tex = fr.assets.tex_var(id, hit.var as usize);
    let table = &fr.assets.maps[hit.map];
    let tu = (hit.u * 64.0) as i32;
    let phase = fr.phase(120) & 15;
    let scale = 64.0 / (bot - top).max(0.01);
    for y in ya..yb {
        let tv = ((y as f32 + 0.5 - top) * scale) as i32;
        let p = tex.at_t(tu, tv, phase);
        if p != KEY {
            put(y, table[p as usize]);
        }
    }
}

/// Draws what a ray goes on from: bars.
pub fn draw_hit(fr: &Frame, col: &mut [u8], hit: &Hit) {
    hit_pixels(fr, hit, true, |y, v| col[y] = v);
}

/// The world's picture while it is drawn, a column after a column: walls,
/// floors, steps and billboards are all drawn by columns, and each column is
/// then one run of memory.
pub struct Tall {
    h: usize,
    px: Vec<u8>,
}

impl Tall {
    fn new(w: usize, h: usize) -> Tall {
        Tall {
            h,
            px: vec![0; w * h],
        }
    }

    pub fn col(&mut self, x: usize) -> &mut [u8] {
        &mut self.px[x * self.h..][..self.h]
    }

    /// Lays the columns into the picture's rows, some at a time: few enough
    /// to stay in the processor's nearest cache.
    fn lay(&self, canvas: &mut Canvas) {
        const STRIP: usize = 64;
        let (w, h) = (canvas.width, self.h);
        for (i, strip) in self.px.chunks(STRIP * h).enumerate() {
            let n = strip.len() / h;
            for y in 0..h {
                let row = &mut canvas.pixels[y * w + i * STRIP..][..n];
                for (out, col) in row.iter_mut().zip(strip.chunks_exact(h)) {
                    *out = col[y];
                }
            }
        }
    }
}

/// Walls, floors and ceilings. Returns each column's depth, and what its ray
/// went through.
fn draw_room(fr: &Frame, tall: &mut Tall) -> (Vec<f32>, Vec<Vec<Layer>>) {
    let (w, h) = (fr.w, fr.h);
    let (floor, ceiling) = (flat::Rows::new(fr, false), flat::Rows::new(fr, true));
    let shapes = stairs::Shapes::new();
    let (mut zbuf, mut masked) = (Vec::with_capacity(w), Vec::with_capacity(w));
    for x in 0..w {
        let col = tall.col(x);
        let cx = 2.0 * (x as f32 + 0.5) / w as f32 - 1.0;
        let ray = fr.basis.ray(cx);
        let Column { opaque, masked: m } =
            cast(fr.scene, &fr.lit, &fr.basis, &fr.cam.doors, &shapes, cx);
        let (top, bot) = fr.wall_span(opaque.dist);
        let ya = (top.max(0.0) as usize).min(h);
        let yb = (bot.max(0.0) as usize).min(h).max(ya);
        flat::draw(fr, &ceiling, col, x, ray, 0..ya, true);
        hit_pixels(fr, &opaque, false, |y, v| col[y] = v);
        flat::draw(fr, &floor, col, x, ray, yb..h, false);
        zbuf.push(opaque.dist);
        masked.push(m);
    }
    (zbuf, masked)
}

/// The hands, `sunk` pixels down, and the leg that kicks: the hands make way
/// for it.
fn limbs(c: &mut Canvas, a: &Assets, held: Option<&Hands>, cam: &Camera, whose: Whose) {
    // The hands go down out of the picture as the eye does.
    let down = cam.down.max(cam.slump);
    if down >= 1.0 {
        return;
    }
    let sunk = (down * c.height as f32 * 0.5) as i32;
    let out = cam.kick.as_ref().map_or(0.0, |k| k.out);
    let aside = (out * c.height as f32 * 0.3) as i32;
    // whole pixels of the hands' own grid
    let grid = hands::cell(c.height, cam.unit);
    let sway = |s: f32, by: f32| (s * by) as i32 * grid;
    let at = (sway(cam.sway.0, 2.9), sunk + aside + sway(cam.sway.1, 3.9));
    hands::draw(c, a, held, cam.unit, at, cam.swings, whose);
    if let Some(kick) = &cam.kick {
        foot::draw(c, kick, cam.unit, whose);
    }
}

/// Renders `scene` as seen from `cam` into `canvas`. `time_ms` drives the
/// animation of water, lava and shimmer; nothing else is read.
pub fn render(scene: &Scene, cam: &Camera, assets: &Assets, time_ms: u32, canvas: &mut Canvas) {
    let (w, h) = (canvas.width, canvas.height);
    if w < 8 || h < 8 || canvas.pixels.len() < w * h {
        return;
    }
    let unit = cam.unit.unwrap_or(h / 200).max(1);
    let whose = Whose::of(scene.hero.face.as_ref());
    let held = cam.hands.as_ref().or(scene.hero.hands.as_ref());
    if let Some(look) = &scene.hero.engulfed {
        states::engulfed(look, assets, time_ms, canvas);
        limbs(canvas, assets, held, cam, whose);
        states::struck(assets, cam, canvas);
        death::gloom(assets, cam.gloom, unit, canvas);
        return;
    }
    let (cam, horizon) = &cam.leaned(scene, w, h);
    let fr = Frame::new(scene, cam, assets, time_ms, (w, h), *horizon);
    let mut tall = Tall::new(w, h);
    let (zbuf, masked) = draw_room(&fr, &mut tall);
    sprites::draw_all(&fr, &mut tall, &zbuf, masked);
    tall.lay(canvas);
    if cam.down.max(cam.slump) == 0.0 {
        underfoot::draw(&fr, canvas);
    }
    gaze::mark(&fr, canvas);
    limbs(canvas, assets, held, cam, whose);
    states::finish(&fr, canvas);
    death::gloom(assets, cam.gloom, unit, canvas);
}
