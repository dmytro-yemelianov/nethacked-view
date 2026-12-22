//! `render`: a pure function from a scene, a camera and a time to indexed pixels.

use crate::assets::Assets;
use crate::corner;
use crate::ground::Ground;
use crate::hands;
use crate::light::Lit;
use crate::palette::KEY;
use crate::raycast::{cast, Basis, Column, Hit, Layer, Surf};
use crate::sprites;
use crate::states;
use crate::underfoot;
use nethacked_scene::trig;
use nethacked_scene::{Dir8, Pos, Scene};

/// An indexed picture to draw into.
pub struct Canvas<'a> {
    pub width: usize,
    pub height: usize,
    pub pixels: &'a mut [u8],
}

/// A light or a spark in the world: an effect's part, drawn as a billboard.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Fx {
    pub x: f32,
    pub y: f32,
    /// Height of the centre above the floor, in squares.
    pub float: f32,
    /// Diameter in squares.
    pub size: f32,
    /// Palette index.
    pub color: u8,
    /// Drawn as dither: a spark and not a glow.
    pub spark: bool,
    /// Drawn as this symbol instead of a disc (a thing in flight).
    pub glyph: Option<char>,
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
    /// Creatures drawn off their square: (index in `scene.creatures`, x, y).
    pub glide: Vec<(usize, f32, f32)>,
    pub fx: Vec<Fx>,
    /// A white flare, 0 to 1.
    pub flash: f32,
    /// The hands' unit in pixels, when the picture is only a part of the
    /// frame; `None` takes it from the picture's height.
    pub unit: Option<usize>,
    /// Half the horizontal field of view, in radians.
    pub half_fov: f32,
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
            fx: Vec::new(),
            flash: 0.0,
            unit: None,
            half_fov: HALF_FOV,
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
    fn new(
        scene: &'a Scene,
        cam: &'a Camera,
        assets: &'a Assets,
        time: u32,
        w: usize,
        h: usize,
    ) -> Frame<'a> {
        let basis = Basis::new(cam.x, cam.y, cam.angle, cam.half_fov);
        let proj = (w as f32 / 2.0) / trig::tan(cam.half_fov);
        let horizon = (h / 2) as f32;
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

fn put(canvas: &mut Canvas, x: usize, y: usize, v: u8) {
    canvas.pixels[y * canvas.width + x] = v;
}

/// Draws a wall hit's column between rows `y0` and `y1` (unclamped).
pub fn draw_hit(fr: &Frame, canvas: &mut Canvas, x: usize, hit: &Hit, masked: bool) {
    let (top, bot) = fr.wall_span(hit.dist);
    let ya = top.max(0.0) as usize;
    let yb = (bot.max(0.0) as usize).min(fr.h);
    let Surf::Tex(id) = hit.surf else {
        if !masked {
            for y in ya..yb {
                put(canvas, x, y, 0);
            }
        }
        return;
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
            put(canvas, x, y, table[p as usize]);
        }
    }
}

fn draw_flat(
    fr: &Frame,
    canvas: &mut Canvas,
    x: usize,
    ray: (f32, f32),
    ys: std::ops::Range<usize>,
    ceil: bool,
) {
    let mut g = Ground::empty();
    for y in ys {
        let d = if ceil { fr.ceil_d[y] } else { fr.floor_d[y] };
        let (wx, wy) = (fr.basis.px + d * ray.0, fr.basis.py + d * ray.1);
        let (ix, iy) = corner::ground_at(fr.scene, wx, wy);
        if g.pos != (ix, iy) {
            g = Ground::load(fr.scene, ix, iy);
        }
        let (tu, tv) = (
            ((wx - ix as f32) * 64.0) as i32,
            ((wy - iy as f32) * 64.0) as i32,
        );
        let v = g
            .hole(fr, ray, (wx - ix as f32, wy - iy as f32), d, ceil)
            .unwrap_or_else(|| g.shade(fr, tu, tv, d, ceil, (x, y)));
        put(canvas, x, y, v);
    }
}

/// Renders `scene` as seen from `cam` into `canvas`. `time_ms` drives the
/// animation of water, lava and shimmer; nothing else is read.
pub fn render(scene: &Scene, cam: &Camera, assets: &Assets, time_ms: u32, canvas: &mut Canvas) {
    let (w, h) = (canvas.width, canvas.height);
    if w < 8 || h < 8 || canvas.pixels.len() < w * h {
        return;
    }
    if let Some(look) = &scene.hero.engulfed {
        states::engulfed(look, assets, time_ms, canvas);
        hands::draw(canvas, assets, scene.hero.hands.as_ref(), cam.unit);
        states::flash(assets, cam.flash, canvas);
        return;
    }
    let fr = Frame::new(scene, cam, assets, time_ms, w, h);
    let mut zbuf = vec![f32::MAX; w];
    let mut masked: Vec<Vec<Layer>> = Vec::with_capacity(w);
    for (x, zx) in zbuf.iter_mut().enumerate() {
        let cx = 2.0 * (x as f32 + 0.5) / w as f32 - 1.0;
        let ray = fr.basis.ray(cx);
        let Column { opaque, masked: m } = cast(scene, &fr.lit, &fr.basis, &cam.doors, cx);
        let (top, bot) = fr.wall_span(opaque.dist);
        let ya = (top.max(0.0) as usize).min(h);
        let yb = (bot.max(0.0) as usize).min(h).max(ya);
        draw_flat(&fr, canvas, x, ray, 0..ya, true);
        draw_hit(&fr, canvas, x, &opaque, false);
        draw_flat(&fr, canvas, x, ray, yb..h, false);
        *zx = opaque.dist;
        masked.push(m);
    }
    sprites::draw_all(&fr, canvas, &zbuf, masked);
    underfoot::draw(&fr, canvas);
    hands::draw(canvas, assets, scene.hero.hands.as_ref(), cam.unit);
    states::finish(&fr, canvas);
}
