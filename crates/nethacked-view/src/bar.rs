//! The status bar: the second HUD layout (card W7).
//!
//! The world, the hands and the map are drawn into the frame's top rows, and
//! the bar, the compass in it, takes the 32 units under them. Nothing covers the
//! picture's bottom corners. The bar shows only what the scene already has.

use crate::assets::Assets;
use crate::badges;
use crate::compass;
use crate::hud::{self, Pen};
use crate::modal::picture;
use crate::palette::{RAMP_BLUE, RAMP_RED, RAMP_SLATE, RAMP_TAN};
use crate::portrait;
use crate::render::{half_fov, render, Canvas};
use crate::texture;
use crate::trim;
use crate::view::View;
use nethacked_scene::{Hud, Scene, Vitals};

/// Where the HUD's numbers go. The view's setting, never the scene's.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    /// Over the picture's corners. A frame too low for the bar uses it too.
    Overlay,
    /// In a bar under the picture.
    #[default]
    Bar,
}

impl Layout {
    /// The layout by its name, as the page and the snap binary say it.
    pub fn named(s: &str) -> Result<Layout, String> {
        match s {
            "overlay" => Ok(Layout::Overlay),
            "bar" => Ok(Layout::Bar),
            _ => Err(format!("unknown hud {s}, want overlay or bar")),
        }
    }
}

/// The bar's height in units: 32 of 200.
const ROWS: usize = 32;
/// The middle panel's width in units: the hero's face.
const MIDDLE: i32 = 32;
/// The stone between two panels, in units: a gem sits on it.
const GAP: i32 = 4;

/// The rows left for the picture in a frame `h` high; `None` when the frame
/// is too low to hold both.
pub fn viewport(h: usize) -> Option<usize> {
    let bar = ROWS * (h / 200).max(1);
    (h >= 3 * bar).then(|| h - bar)
}

/// The bar's stone: speckled slate, under a bronze edge.
pub(crate) fn stone(p: &mut Pen, y0: i32) {
    let (u, w, h) = (p.unit as i32, p.c.width as i32, p.c.height as i32);
    for y in (y0..h).step_by(u as usize) {
        for x in (0..w).step_by(u as usize) {
            let grain = (texture::rnd(x / u, (y - y0) / u, 41) * 2.99) as u8;
            p.rect(x, y, u, u, RAMP_SLATE * 16 + 4 + grain);
        }
    }
    p.rect(0, y0, w, u, RAMP_TAN * 16 + 10);
}

/// A label, a bar and its numbers, in a line `w` wide. `room` is the
/// numbers' width, the same for both lines so that the bars match.
fn gauge(p: &mut Pen, at: (i32, i32), w: i32, room: i32, label: &str, v: (i32, i32), ramp: u8) {
    let u = p.unit as i32;
    let (x, y) = at;
    p.text(x, y, label, p.a.c16[15]);
    let bx = x + 4 * 8 * u + 2 * u;
    let bw = (w - (bx - x) - room - 2 * u).max(0);
    p.rect(bx, y, bw, 7 * u, RAMP_SLATE * 16 + 3);
    let full = v.0.clamp(0, v.1.max(0)) as f32 / v.1.max(1) as f32;
    let fill = (bw as f32 * full) as i32;
    p.rect(bx, y, fill, 7 * u, ramp * 16 + 8);
    p.rect(bx, y, fill, 2 * u, ramp * 16 + 11);
    let text = format!("{}/{}", v.0, v.1);
    let tx = x + w - p.width(&text);
    p.text(tx, y, &text, p.a.c16[15]);
}

fn gauges(p: &mut Pen, v: &Vitals, x: i32, y: i32, w: i32, step: i32) {
    let len = |a: i32, b: i32| format!("{a}/{b}").len();
    let n = len(v.hp, v.hp_max).max(len(v.pw, v.pw_max)).max(5);
    let room = n as i32 * 8 * p.unit as i32;
    gauge(p, (x, y), w, room, "LIFE", (v.hp, v.hp_max), RAMP_RED);
    gauge(p, (x, y + step), w, room, "PW", (v.pw, v.pw_max), RAMP_BLUE);
}

/// The game's status lines in `rows` rows of at most `cols` characters, the
/// last of the rows only `last` wide.
/// Lines past the last row join it; a row cut short ends in `>`.
fn status_rows(status: &[String], rows: usize, cols: usize, last: usize) -> Vec<String> {
    let head = status.len().min(rows.saturating_sub(1));
    let mut out: Vec<String> = status[..head].to_vec();
    if head < status.len() {
        out.push(status[head..].join("  "));
    }
    for (i, s) in out.iter_mut().enumerate() {
        let cols = if i + 1 == rows { last } else { cols };
        if cols == 0 {
            s.clear();
        } else if s.chars().count() > cols {
            *s = s.chars().take(cols.saturating_sub(1)).collect();
            s.push('>');
        }
    }
    out
}

/// The numbers in the right panel, two to a line, in `w` pixels.
fn numbers(p: &mut Pen, v: &Vitals, x: i32, y: i32, w: i32, step: i32) {
    let u = p.unit as i32;
    let rows = [
        [format!("AC {}", v.ac), format!("XL {}", v.xl)],
        [format!("D {}", v.depth), format!("${}", v.gold)],
    ];
    let first = rows.iter().map(|r| r[0].len()).max().unwrap_or(0).max(5);
    let second = (first as i32 + 1) * 8 * u;
    for (i, [l, r]) in rows.iter().enumerate() {
        let y = y + i as i32 * step;
        p.text(x, y, l, p.a.c16[11]);
        // A hoard is written small rather than over the compass.
        let long = second + p.width(r) > w;
        let (size, down) = if long {
            ((u / 2).max(1), 2 * u)
        } else {
            (u, 0)
        };
        p.text_at(x + second, y + down, size, r, p.a.c16[11]);
    }
}

/// The strip's height for a unit of `u` pixels.
fn strip_height(u: i32) -> i32 {
    let small = (u / 2).max(1);
    if u >= 2 {
        18 * small
    } else {
        10 * small
    }
}

/// The strip of the game's words across the bar's top: half-size, two rows
/// where they fit. The badges stand at the right end of the last row, and
/// the words get what is left. Returns its height.
fn strip(p: &mut Pen, hud: &Hud, x: i32, y: i32, w: i32) -> i32 {
    let u = p.unit as i32;
    let small = (u / 2).max(1);
    let rows = if u >= 2 { 2 } else { 1 };
    let h = strip_height(u);
    p.rect(x, y, w, h, 0);
    let cols = ((w - 2 * u) / (8 * small)).max(0) as usize;
    let status: Vec<String> = hud
        .status
        .iter()
        .map(|s| badges::without(s, hud).to_string())
        .collect();
    let row_y = |i: i32| y + small + i * 8 * small + small / 2;
    let badges = badges::fit(hud, cols);
    let taken: usize = badges.iter().map(|(w, _)| w.len() + 1).sum();
    let lines = status_rows(&status, rows as usize, cols, cols.saturating_sub(taken));
    for (i, s) in lines.iter().enumerate() {
        p.text_at(x + u, row_y(i as i32), small, s, p.a.c16[7]);
    }
    let mut col = (cols + 1).saturating_sub(taken);
    for (word, mood) in badges {
        let at = x + u + col as i32 * 8 * small;
        p.text_at(at, row_y(rows - 1), small, word, p.a.c16[mood.color()]);
        col += word.len() + 1;
    }
    h
}

/// The compass's middle and radius: at the right end of the right panel.
fn compass_at(w: i32, h: i32, y0: i32, u: i32) -> ((i32, i32), i32) {
    let end = if w >= 320 * u { trim::END * u } else { 0 };
    let ph = h - y0 - 2 * u - strip_height(u);
    let r = ph / 2 - u;
    ((w - end - 2 * u - r - u, h - ph / 2), r)
}

/// Draws the bar into the frame's rows from `y0` down.
fn draw(canvas: &mut Canvas, a: &Assets, sc: &Scene, y0: i32, unit: usize, time: u32) {
    let mut p = Pen { c: canvas, a, unit };
    let (u, w, h) = (unit as i32, p.c.width as i32, p.c.height as i32);
    stone(&mut p, y0);
    // The torches stand at the ends, where the frame is wide enough.
    let end = if w >= 320 * u { trim::END * u } else { 0 };
    if end > 0 {
        trim::torch(&mut p, 0, y0, h - y0, time, false);
        trim::torch(&mut p, w - end, y0, h - y0, time, true);
    }
    let (left, wide) = (end + u, w - 2 * end - 2 * u);
    let top = y0 + 2 * u + strip(&mut p, &sc.hud, left, y0 + u, wide);
    let ph = h - top;
    let side = (wide - (MIDDLE + 2 * GAP) * u) / 2;
    let (mx, rx) = (left + side + GAP * u, left + wide - side);
    let mw = rx - GAP * u - mx;
    trim::edged(&mut p, left, top, side, ph);
    trim::edged(&mut p, mx, top, mw, ph);
    trim::edged(&mut p, rx, top, side, ph);
    trim::gem(&mut p, mx - GAP * u / 2, top + ph / 2, true);
    trim::gem(&mut p, rx - GAP * u / 2, top + ph / 2, false);
    let step = (ph - 2 * u) / 2;
    let ty = top + u + (step - 7 * u) / 2;
    if let Some(v) = &sc.hud.vitals {
        gauges(&mut p, v, left + 3 * u, ty, side - 6 * u, step);
        numbers(&mut p, v, rx + 3 * u, ty, side - ph - 3 * u, step);
    }
    let s = ph - 2 * u;
    if let Some(face) = &sc.hero.face {
        let hp = sc.hud.vitals.as_ref().map(|v| (v.hp, v.hp_max));
        portrait::draw(&mut p, face, hp, (mx + u, top + u, mw - 2 * u, s));
        return;
    }
    // A game that sends no face: the item in the main hand.
    let held = sc.hero.hands.as_ref().and_then(|h| h.main.as_ref());
    if let Some(look) = held {
        picture(&mut p, look, mx + (mw - s) / 2, top + u, s);
    }
}

/// The bar as it was last drawn. Of all it shows only the flames move
/// within a scene; the view drops it when the scene or the art changes.
pub(crate) struct Kept {
    /// The frame's width and height, and the step of the flames.
    of: (usize, usize, u32),
    px: Vec<u8>,
}

/// True when the scene says nothing the bar could show, as the example
/// maps do: they have a hero's square and no hero.
fn silent(sc: &Scene) -> bool {
    let held = sc.hero.hands.as_ref().is_some_and(|h| h.main.is_some());
    sc.hud.vitals.is_none()
        && sc.hud.status.is_empty()
        && badges::fit(&sc.hud, 1).is_empty()
        && sc.hero.face.is_none()
        && !held
}

impl View {
    /// Sets where the HUD goes. A frozen frame under the modal is redrawn.
    pub fn set_hud(&mut self, layout: Layout) {
        self.layout = layout;
        self.frozen = None;
    }

    /// Whether the HUD has the small map. A page that draws its own map there
    /// turns it off.
    pub fn set_map(&mut self, on: bool) {
        self.map = on;
        self.frozen = None;
    }

    pub fn hud(&self) -> Layout {
        self.layout
    }

    /// The whole frame in the bar layout: the picture in the top rows, the
    /// bar under it. False, and nothing drawn, when the frame is too low or
    /// the bar would be empty.
    /// How much of a frame `h` high the picture takes: all, or what the bar
    /// leaves.
    pub(crate) fn picture_height(&self, sc: &Scene, h: usize) -> usize {
        if self.layout != Layout::Bar || silent(sc) {
            return h;
        }
        viewport(h).unwrap_or(h)
    }

    pub(crate) fn draw_barred(&self, canvas: &mut Canvas, sc: &Scene) -> bool {
        if silent(sc) {
            return false;
        }
        let (w, h) = (canvas.width, canvas.height);
        let Some(vh) = viewport(h) else { return false };
        if w < 8 || canvas.pixels.len() < w * h {
            return false;
        }
        let unit = h / 200;
        let mut cam = self.camera(sc);
        cam.unit = Some(unit.max(1));
        cam.half_fov = half_fov(w, h);
        let mut top = Canvas {
            width: w,
            height: vh,
            pixels: &mut canvas.pixels[..w * vh],
        };
        render(sc, &cam, &self.assets, self.clock, &mut top);
        let eye = self.map.then_some((cam.x, cam.y));
        hud::corners(
            &mut top,
            &self.assets,
            sc,
            cam.angle,
            eye,
            unit.max(1),
            false,
        );
        let of = (w, h, trim::sway(self.clock));
        let kept = self.bar.take().filter(|k| k.of == of);
        let kept = kept.unwrap_or_else(|| {
            draw(canvas, &self.assets, sc, vh as i32, unit.max(1), self.clock);
            let px = canvas.pixels[w * vh..w * h].to_vec();
            Kept { of, px }
        });
        canvas.pixels[w * vh..w * h].copy_from_slice(&kept.px);
        self.bar.set(Some(kept));
        let (at, r) = compass_at(w as i32, h as i32, vh as i32, unit.max(1) as i32);
        let mut p = Pen {
            c: canvas,
            a: &self.assets,
            unit: unit.max(1),
        };
        compass::dial(&mut p, cam.angle, at, r);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_is_the_default() {
        assert_eq!(View::new(Assets::builtin()).hud(), Layout::Bar);
    }

    #[test]
    fn a_kept_bar_is_the_bar_drawn_anew() {
        let scene = |hp: i32| {
            let text = format!("map\n###\n#@#\n###\nend\nvitals {hp} 9 1 1 9 1 1 0\n");
            let mut sc = crate::sketch::parse(&text).expect("a scene");
            sc.seq += 9 - hp as u64;
            sc
        };
        let frame = |v: &mut View, w: usize, h: usize| {
            let mut pixels = vec![0; w * h];
            v.render(&mut Canvas {
                width: w,
                height: h,
                pixels: &mut pixels,
            });
            pixels
        };
        let mut kept = View::new(Assets::builtin());
        kept.take(scene(9)).unwrap();
        // Its flames, its size, its numbers and its colours, each changed.
        let mut last = Vec::new();
        for (i, (w, h)) in [(320, 200), (320, 200), (320, 200), (400, 200), (400, 200)]
            .into_iter()
            .enumerate()
        {
            match i {
                1 => kept.tick(150),
                2 => kept.take(scene(3)).unwrap(),
                4 => kept.assets_mut().c16[15] = 77,
                _ => {}
            }
            let mut fresh = View::new(Assets::builtin());
            fresh.take(scene(if i < 2 { 9 } else { 3 })).unwrap();
            fresh.tick(if i == 0 { 0 } else { 150 });
            if i == 4 {
                fresh.assets_mut().c16[15] = 77;
            }
            let now = frame(&mut kept, w, h);
            assert_eq!(now, frame(&mut fresh, w, h), "step {i}");
            assert_eq!(now, frame(&mut kept, w, h), "step {i}, drawn again");
            assert_ne!(now, last, "step {i} changes the picture");
            last = now;
        }
    }

    #[test]
    fn a_scene_with_no_hero_has_no_bar() {
        let parse = |line: &str| {
            let text = format!("map\n###\n#@#\n###\nend\n{line}\n");
            crate::sketch::parse(&text).expect("a scene")
        };
        assert!(silent(&parse("")));
        for line in [
            "vitals 1 1 0 0 9 1 1 0",
            "status Dlvl:1",
            "hunger weak",
            "cond deaf",
            "face hero:monk:human @ 15",
            "hands main obj:weapon:dagger ) 6",
        ] {
            assert!(!silent(&parse(line)), "{line}");
        }
    }

    #[test]
    fn the_bar_takes_16_percent_and_never_a_low_frame() {
        assert_eq!(viewport(400), Some(336));
        assert_eq!(viewport(200), Some(168));
        assert_eq!(viewport(64), None, "no room for both");
    }

    #[test]
    fn long_status_lines_join_and_say_they_are_cut() {
        let s: Vec<String> = ["abcdef", "gh", "ij"].map(String::from).to_vec();
        assert_eq!(status_rows(&s, 2, 6, 6), ["abcdef", "gh  ij"]);
        assert_eq!(status_rows(&s, 2, 5, 5), ["abcd>", "gh  >"]);
        assert_eq!(status_rows(&s, 1, 40, 40), ["abcdef  gh  ij"]);
        assert_eq!(status_rows(&s, 2, 6, 3), ["abcdef", "gh>"]);
        assert_eq!(status_rows(&s, 1, 6, 0), [""]);
        assert!(status_rows(&[], 2, 40, 40).is_empty());
    }
}
