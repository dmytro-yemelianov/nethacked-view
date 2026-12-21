//! The status bar: the second HUD layout (card W7).
//!
//! The world, the hands, the compass and the map are drawn into the frame's
//! top rows, and the bar takes the 32 units under them. Nothing covers the
//! picture's bottom corners. The bar shows only what the scene already has.

use crate::assets::Assets;
use crate::hud::{self, Pen};
use crate::modal::picture;
use crate::palette::{RAMP_BLUE, RAMP_RED, RAMP_SLATE};
use crate::render::{render, Canvas};
use crate::texture;
use crate::view::View;
use nethacked_scene::{Scene, Vitals};

/// Where the HUD's numbers go. The view's setting, never the scene's.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    /// Over the picture's corners.
    #[default]
    Overlay,
    /// In a bar under the picture.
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
/// The middle panel's width in units: the item in the main hand.
const MIDDLE: i32 = 34;

/// The rows left for the picture in a frame `h` high; `None` when the frame
/// is too low to hold both.
pub fn viewport(h: usize) -> Option<usize> {
    let bar = ROWS * (h / 200).max(1);
    (h >= 3 * bar).then(|| h - bar)
}

/// A panel sunk into the stone: dark inside, its lower right edge lit.
fn sunken(p: &mut Pen, x: i32, y: i32, w: i32, h: i32) {
    let e = (p.unit as i32 / 2).max(1);
    p.rect(x, y, w, h, RAMP_SLATE * 16 + 9);
    p.rect(x, y, w - e, h - e, RAMP_SLATE * 16 + 1);
    p.rect(x + e, y + e, w - 2 * e, h - 2 * e, 0);
}

/// The bar's stone: speckled slate, a lit top edge, a rivet by each corner.
fn stone(p: &mut Pen, y0: i32) {
    let (u, w, h) = (p.unit as i32, p.c.width as i32, p.c.height as i32);
    for y in (y0..h).step_by(u as usize) {
        for x in (0..w).step_by(u as usize) {
            let grain = (texture::rnd(x / u, (y - y0) / u, 41) * 2.99) as u8;
            p.rect(x, y, u, u, RAMP_SLATE * 16 + 4 + grain);
        }
    }
    p.rect(0, y0, w, u, RAMP_SLATE * 16 + 11);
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

/// The game's status lines in `rows` rows of at most `cols` characters.
/// Lines past the last row join it; a row cut short ends in `>`.
fn status_rows(status: &[String], rows: usize, cols: usize) -> Vec<String> {
    let head = status.len().min(rows.saturating_sub(1));
    let mut out: Vec<String> = status[..head].to_vec();
    if head < status.len() {
        out.push(status[head..].join("  "));
    }
    for s in &mut out {
        if s.chars().count() > cols {
            *s = s.chars().take(cols.saturating_sub(1)).collect();
            s.push('>');
        }
    }
    out
}

/// Draws the bar into the frame's rows from `y0` down.
fn draw(canvas: &mut Canvas, a: &Assets, sc: &Scene, y0: i32, unit: usize) {
    let mut p = Pen { c: canvas, a, unit };
    let (u, w, h) = (unit as i32, p.c.width as i32, p.c.height as i32);
    stone(&mut p, y0);
    // The status strip: half-size words, two rows of them where they fit.
    let small = (u / 2).max(1);
    let rows = if u >= 2 { 2 } else { 1 };
    let strip = (rows * 8 * small + 2 * small).max(8 * u);
    sunken(&mut p, u, y0 + u, w - 2 * u, strip);
    let cols = ((w - 4 * u) / (8 * small)).max(0) as usize;
    let lines = status_rows(&sc.hud.status, rows as usize, cols);
    for (i, s) in lines.iter().enumerate() {
        let y = y0 + u + small + i as i32 * 8 * small + small / 2;
        p.text_at(2 * u, y, small, s, a.c16[7]);
    }
    // Three panels under it: the bars, the item in hand, the numbers.
    let top = y0 + u + strip + u;
    let ph = h - top - u;
    let side = (w - MIDDLE * u - 4 * u) / 2;
    let (mx, rx) = (u + side + u, w - u - side);
    sunken(&mut p, u, top, side, ph);
    sunken(&mut p, mx, top, rx - u - mx, ph);
    sunken(&mut p, rx, top, side, ph);
    let step = (ph - 2 * u) / 2;
    let ty = top + u + (step - 7 * u) / 2;
    if let Some(v) = &sc.hud.vitals {
        gauges(&mut p, v, 3 * u, ty, side - 4 * u, step);
        let rows = [
            [format!("AC {}", v.ac), format!("XL {}", v.xl)],
            [format!("D {}", v.depth), format!("$ {}", v.gold)],
        ];
        for (i, [l, r]) in rows.iter().enumerate() {
            let y = ty + i as i32 * step;
            p.text(rx + 2 * u, y, l, a.c16[11]);
            p.text(rx + 2 * u + 7 * 8 * u, y, r, a.c16[11]);
        }
    }
    let held = sc.hero.hands.as_ref().and_then(|h| h.main.as_ref());
    if let Some(look) = held {
        let s = ph - 2 * u;
        picture(&mut p, look, mx + (rx - u - mx - s) / 2, top + u, s);
    }
}

impl View {
    /// Sets where the HUD goes. A frozen frame under the modal is redrawn.
    pub fn set_hud(&mut self, layout: Layout) {
        self.layout = layout;
        self.frozen = None;
    }

    pub fn hud(&self) -> Layout {
        self.layout
    }

    /// The whole frame in the bar layout: the picture in the top rows, the
    /// bar under it. False, and nothing drawn, when the frame is too low.
    pub(crate) fn draw_barred(&self, canvas: &mut Canvas, sc: &Scene) -> bool {
        let (w, h) = (canvas.width, canvas.height);
        let Some(vh) = viewport(h) else { return false };
        if w < 8 || canvas.pixels.len() < w * h {
            return false;
        }
        let unit = h / 200;
        let mut cam = self.camera(sc);
        cam.unit = Some(unit.max(1));
        let mut top = Canvas {
            width: w,
            height: vh,
            pixels: &mut canvas.pixels[..w * vh],
        };
        render(sc, &cam, &self.assets, self.clock, &mut top);
        let eye = (cam.x, cam.y);
        hud::corners(&mut top, &self.assets, sc, cam.angle, eye, unit.max(1));
        draw(canvas, &self.assets, sc, vh as i32, unit.max(1));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_takes_16_percent_and_never_a_low_frame() {
        assert_eq!(viewport(400), Some(336));
        assert_eq!(viewport(200), Some(168));
        assert_eq!(viewport(64), None, "no room for both");
    }

    #[test]
    fn long_status_lines_join_and_say_they_are_cut() {
        let s: Vec<String> = ["abcdef", "gh", "ij"].map(String::from).to_vec();
        assert_eq!(status_rows(&s, 2, 6), ["abcdef", "gh  ij"]);
        assert_eq!(status_rows(&s, 2, 5), ["abcd>", "gh  >"]);
        assert_eq!(status_rows(&s, 1, 40), ["abcdef  gh  ij"]);
        assert!(status_rows(&[], 2, 40).is_empty());
    }
}
