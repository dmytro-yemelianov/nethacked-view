//! The hero's hands at the frame's bottom edge: the palm, what it holds,
//! and what it wears.
//!
//! Drawn only when the scene says the hands are known (`Hero.hands`): the
//! view does not guess beyond the scene. All shapes are rectangles and
//! per-pixel runs, so the drawing needs no trigonometry and no noise; the
//! colours come straight from the palette's ramps, and the same scene gives
//! the same pixels everywhere.

use crate::assets::Assets;
use crate::font;
use crate::palette::{KEY, RAMP_BROWN, RAMP_FLESH, RAMP_GRAY};
use crate::render::Canvas;
use nethacked_scene::Hands;
use nethacked_scene::Look;

/// A shade of a ramp: palette index `ramp * 16 + shade` (palette.rs:3).
fn shade(ramp: u8, s: u8) -> u8 {
    ramp * 16 + s.min(15)
}

/// The colours of the hand's material: `(light, mid, dark)` palette entries.
struct Mat {
    light: u8,
    mid: u8,
    dark: u8,
}

impl Mat {
    fn new(ramp: u8, base: u8) -> Mat {
        Mat {
            light: shade(ramp, base + 3),
            mid: shade(ramp, base),
            dark: shade(ramp, base.saturating_sub(4)),
        }
    }
}

/// Bare skin, or the gloves the look names. C's hand wear is leather
/// gloves or a pair of gauntlets (`obj:armor:*`); steel gloves are the
/// ones whose name says "gauntlet".
fn material(gloves: Option<&Look>) -> Mat {
    match gloves {
        None => Mat::new(RAMP_FLESH, 9),
        Some(g) if g.key.contains("gauntlet") => Mat::new(RAMP_GRAY, 8),
        Some(_) => Mat::new(RAMP_BROWN, 7),
    }
}

/// One clamped horizontal run.
fn run(c: &mut Canvas, x0: i32, x1: i32, y: i32, v: u8) {
    if y < 0 || y >= c.height as i32 {
        return;
    }
    for x in x0.max(0)..x1.min(c.width as i32) {
        c.pixels[y as usize * c.width + x as usize] = v;
    }
}

/// A filled rectangle, clamped.
fn rect(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, v: u8) {
    for yy in y..y + h {
        run(c, x, x + w, yy, v);
    }
}

/// A rounded top: the row widths of a block whose top row is narrower.
fn rounded_top(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, v: u8) {
    let inset = [w / 4, 0];
    for (dy, i) in inset.iter().enumerate() {
        run(c, x + i, x + w - i, y + dy as i32, v);
    }
    rect(c, x, y + inset.len() as i32, w, h - inset.len() as i32, v);
}

/// The palm and its fingers, seen from behind, the wrist below. The centre
/// is `cx`; the palm's top is `top` (fingers reach above it).
fn palm(c: &mut Canvas, m: &Mat, cx: i32, top: i32, u: i32) {
    let (w, h) = (12 * u, 8 * u);
    let x = cx - w / 2;
    // The palm: a rounded block, lit from above.
    rounded_top(c, x, top, w, h, m.mid);
    run(c, x + w / 8, x + w - w / 8, top, m.light);
    rect(c, x, top + h - u, w, u, m.dark);
    // Four fingers, the middle one the longest, one pixel's gap between.
    let lens = [4 * u, 6 * u, 5 * u, 4 * u];
    let fw = 3 * u;
    for (i, len) in lens.iter().enumerate() {
        let fx = x + i as i32 * (fw + u / 2) + u / 2;
        rounded_top(c, fx, top - len, fw, len + u, m.mid);
        run(c, fx, fx + fw, top - len, m.light);
    }
    // The thumb, on the screen-left side of the palm.
    rounded_top(c, x - 3 * u, top + u, 3 * u, 5 * u, m.dark);
}

/// The forearm: a column from the palm's bottom down past the frame's edge.
fn forearm(c: &mut Canvas, m: &Mat, cx: i32, top: i32, u: i32) {
    let w = 8 * u;
    let x = cx - w / 2;
    rect(c, x, top, w, c.height as i32 + 4 * u - top, m.mid);
    run(c, x, x + w, top, m.light);
    rect(c, x, top, u, c.height as i32 - top, m.light);
    rect(c, x + w - u, top, u, c.height as i32 - top, m.dark);
}

/// The main hand, centred a little left of the frame's middle, in the
/// corridor between the HUD's bottom-left bars and its bottom-right
/// numbers: the one place at the bottom edge no HUD element claims.
fn hand(c: &mut Canvas, m: &Mat, w: usize, u: i32) {
    let cx = w as i32 * 41 / 100;
    let top = c.height as i32 - 13 * u;
    forearm(c, m, cx, top + 6 * u, u);
    palm(c, m, cx, top, u);
}

/// A look's art, scaled up by whole factors, `KEY` pixels staying clear.
fn sprite(c: &mut Canvas, tex: &crate::texture::Texture, cx: i32, bottom: i32, scale: i32) {
    let side = 64 * scale;
    let x0 = cx - side / 2;
    let y0 = bottom - side;
    for yy in 0..side {
        let y = y0 + yy;
        if y < 0 || y >= c.height as i32 {
            continue;
        }
        for xx in 0..side {
            let x = x0 + xx;
            if x < 0 || x >= c.width as i32 {
                continue;
            }
            let v = tex.at((xx / scale) as i32, (yy / scale) as i32);
            if v != KEY {
                c.pixels[y as usize * c.width + x as usize] = v;
            }
        }
    }
}

/// A look with no art: its fallback symbol, large.
fn glyph(c: &mut Canvas, ch: char, cx: i32, bottom: i32, scale: i32, v: u8) {
    let x0 = cx - 4 * scale;
    let y0 = bottom - 8 * scale;
    for gy in 0..8 {
        for gx in 0..8 {
            if font::pixel(ch, gx, gy) {
                rect(c, x0 + gx * scale, y0 + gy * scale, scale, scale, v);
            }
        }
    }
}

/// What the hands hold, drawn behind the palm that grips it: the look's
/// art, twice its square's height at 640 × 400 (`scale = u`), or the
/// fallback symbol at the same size when there is no art.
fn holds(c: &mut Canvas, a: &Assets, look: &Look, cx: i32, bottom: i32, u: i32) {
    match a.art_for(look) {
        Some(tex) => sprite(c, tex, cx, bottom, u),
        None => glyph(
            c,
            look.ch,
            cx,
            bottom,
            8 * u,
            a.c16[(look.color & 15) as usize],
        ),
    }
}

/// Draws the hands of the scene over the picture. Nothing, when the scene
/// does not know of them. The main hand is right of centre and holds
/// `hands.main`; the off hand's item floats above the HUD's bottom-left
/// bars, as a shield raised at the hero's side.
pub fn draw(c: &mut Canvas, a: &Assets, hands: Option<&Hands>) {
    let Some(hands) = hands else { return };
    let (w, h) = (c.width, c.height);
    let u = (h / 200).max(1) as i32;
    let m = material(hands.gloves.as_ref());
    let top = h as i32 - 13 * u;
    let cx = w as i32 * 41 / 100;
    if let Some(main) = &hands.main {
        holds(c, a, main, cx, top + 6 * u, u);
    }
    hand(c, &m, w, u);
    if let Some(off) = &hands.off {
        holds(c, a, off, w as i32 / 8, h as i32 - 24 * u, u);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Camera;
    use nethacked_scene::{Dir8, Level, Pos, Scene, Theme};

    /// A blank scene of unknown ground, the hero centred, hands as given.
    fn scene_with(hands: Option<Hands>) -> Scene {
        let mut sc = Scene::blank(
            Level {
                key: 1,
                width: 9,
                height: 9,
                theme: Theme::Main,
            },
            Pos::new(4, 4),
        );
        sc.hero.hands = hands;
        sc
    }

    fn frame(sc: &Scene) -> Vec<u8> {
        let a = Assets::builtin();
        let mut px = vec![0u8; 160 * 100];
        crate::render::render(
            sc,
            &Camera::at(sc, Dir8::S),
            &a,
            0,
            &mut Canvas {
                width: 160,
                height: 100,
                pixels: &mut px,
            },
        );
        px
    }

    const W: usize = 160;
    const H: usize = 100;

    /// A scene that knows of the hands draws a hand; the same scene without
    /// them draws none. The view does not invent a hand the scene is silent
    /// about.
    #[test]
    fn the_hand_is_only_when_the_scene_says() {
        let bare = frame(&scene_with(None));
        let with = frame(&scene_with(Some(Hands::default())));
        let u = 1;
        let cx = W * 41 / 100;
        let top = H as i32 - 13 * u;
        let palm_mid = ((top + 3) as usize) * W + cx as usize + 2;
        assert_ne!(bare[palm_mid], with[palm_mid], "the palm is drawn");
    }

    /// An empty hand still shows itself; the palm's centre is the hand's
    /// material, not the black of unknown ground.
    #[test]
    fn an_empty_hand_shows_itself() {
        let px = frame(&scene_with(Some(Hands::default())));
        let u = 1;
        let cx = W * 41 / 100;
        let top = H as i32 - 13 * u;
        let palm_mid = px[((top + 3) as usize) * W + cx as usize + 2];
        assert_ne!(palm_mid, 0, "the palm is not the background");
        assert_eq!(palm_mid, shade(RAMP_FLESH, 9), "bare skin, lit from above");
    }

    /// The gloves change the hand's material: leather is the brown ramp,
    /// gauntlets the gray one.
    #[test]
    fn the_gloves_change_the_hand() {
        let leather = Hands {
            gloves: Some(Look::new("obj:armor:leather gloves", '[', 7)),
            ..Hands::default()
        };
        let steel = Hands {
            gloves: Some(Look::new("obj:armor:pair of gauntlets", '[', 7)),
            ..Hands::default()
        };
        let u = 1;
        let cx = W * 41 / 100;
        let top = H as i32 - 13 * u;
        let i = ((top + 3) as usize) * W + cx as usize + 2;
        let l = frame(&scene_with(Some(leather)))[i];
        let s = frame(&scene_with(Some(steel)))[i];
        assert_eq!(l, shade(RAMP_BROWN, 7));
        assert_eq!(s, shade(RAMP_GRAY, 8));
    }

    /// A look with no art shows its fallback symbol, in the look's colour,
    /// at the hand: the glyph is 8 * u pixels a side, its middle row beside
    /// the palm's top.
    #[test]
    fn a_look_without_art_shows_its_symbol_behind_the_palm() {
        let hands = Hands {
            main: Some(Look::new("obj:weapon:dagger", ')', 6)),
            ..Hands::default()
        };
        let a = Assets::builtin();
        let px = frame(&scene_with(Some(hands)));
        let u = 1;
        let cx = W as i32 * 41 / 100;
        let top = H as i32 - 13 * u;
        let y0 = top + 6 - 8 * 8;
        let mut hit = false;
        for gx in 0..8 {
            if font::pixel(')', gx, 4) {
                let x = (cx - 4 * 8 + gx * 8) as usize;
                let y = (y0 + 4 * 8) as usize;
                if px[y * W + x] == a.c16[6] {
                    hit = true;
                }
            }
        }
        assert!(hit, "the symbol is drawn in the look's colour");
    }
}
