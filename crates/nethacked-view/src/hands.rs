//! The hero's hands at the frame's bottom edge: the palm, what it holds,
//! and what it wears.
//!
//! Drawn only when the scene says the hands are known (`Hero.hands`): the
//! view does not guess beyond the scene. All shapes are rectangles and
//! per-pixel runs, so the drawing needs no trigonometry and no noise; the
//! colours come straight from the palette's ramps, and the same scene gives
//! the same pixels everywhere.

use crate::assets::Assets;
use crate::billboards::{pictured, Texels};
use crate::font;
use crate::palette::{KEY, RAMP_BROWN, RAMP_FLESH, RAMP_GRAY};
use crate::render::Canvas;
use crate::swing::{self, Swings};
use nethacked_scene::Hands;
use nethacked_scene::Look;

/// A shade of a ramp: palette index `ramp * 16 + shade` (palette.rs:3).
fn shade(ramp: u8, s: u8) -> u8 {
    ramp * 16 + s.min(15)
}

/// The hand's material: the palette ramp it is drawn in and its middle shade.
pub(crate) struct Style {
    pub ramp: u8,
    pub base: u8,
}

/// Bare skin, or the gloves the look names: steel for gauntlets (C's
/// `obj:armor:*` whose name says "gauntlet"), leather for any other glove.
fn style(gloves: Option<&Look>) -> Style {
    match gloves {
        None => Style {
            ramp: RAMP_FLESH,
            base: 9,
        },
        Some(g) if g.key.contains("gauntlet") => Style {
            ramp: RAMP_GRAY,
            base: 8,
        },
        Some(_) => Style {
            ramp: RAMP_BROWN,
            base: 7,
        },
    }
}

/// One finger, seen from behind, as drawn pixels: `o` is the outline, `2`
/// to `5` shades from dark to light, `.` is clear. Two creases mark its
/// joints.
const FINGER: [&str; 12] = [
    ".ooooo.", "o55544o", "o55444o", "o54443o", "o44433o", "o44333o", "o43332o", "o22222o",
    "o33322o", "o33222o", "o32222o", "o22222o",
];
/// How far down each finger starts, in art pixels: the middle one reaches
/// highest, the little finger lowest.
const FINGER_TOP: [i32; 4] = [2, 0, 1, 4];
/// The thumb, laid over the grip on the left of the fist.
const THUMB: [&str; 11] = [
    "..oooo..", ".o5554o.", "o555444o", "o554443o", "o544433o", "o444332o", "o443322o", "o433222o",
    "o432222o", ".o2222o.", "..oooo..",
];
/// The back of the hand and the forearm: its width and height in art pixels.
const BACK_W: i32 = 25;
/// Long enough for an arm that strikes; at rest most of it is below the frame.
const BACK_ROWS: i32 = 60;

/// The palette entry for a letter of the art.
pub(crate) fn ink(st: &Style, ch: u8) -> Option<u8> {
    let off: i32 = match ch {
        b'o' => -7,
        b'2' => -3,
        b'3' => 0,
        b'4' => 2,
        b'5' => 4,
        _ => return None,
    };
    Some(shade(st.ramp, (st.base as i32 + off).clamp(1, 15) as u8))
}

/// Where a hand is: its top-left in pixels, the size of one art pixel, and
/// whether it is the left hand (mirrored).
#[derive(Copy, Clone)]
struct At {
    x: i32,
    y: i32,
    cell: i32,
    flip: bool,
}

/// One art pixel, a square of `cell` pixels, mirrored across the hand's
/// width when the hand is the left one.
fn dot(c: &mut Canvas, at: At, gx: i32, gy: i32, v: u8) {
    let gx = if at.flip { BACK_W - 1 - gx } else { gx };
    rect(
        c,
        at.x + gx * at.cell,
        at.y + gy * at.cell,
        at.cell,
        at.cell,
        v,
    );
}

/// Draws art rows with their top-left at (`gx`, `gy`) in the hand's grid.
fn art(c: &mut Canvas, st: &Style, rows: &[&str], at: At, gx: i32, gy: i32) {
    for (ry, row) in rows.iter().enumerate() {
        for (rx, ch) in row.bytes().enumerate() {
            if let Some(v) = ink(st, ch) {
                dot(c, at, gx + rx as i32, gy + ry as i32, v);
            }
        }
    }
}

/// The back of the hand under the fingers and the forearm below it, lit
/// from the left, with a darker band where the wrist bends.
fn back(c: &mut Canvas, st: &Style, at: At, top: i32) {
    for r in 0..BACK_ROWS {
        for x in 0..BACK_W {
            let ch = match x {
                0 => b'o',
                x if x == BACK_W - 1 => b'o',
                _ if r == 2 || r == 3 => b'2',
                1..=3 => b'4',
                4..=19 => b'3',
                _ => b'2',
            };
            if let Some(v) = ink(st, ch) {
                dot(c, at, x, top + r, v);
            }
        }
    }
}

/// The whole fist: forearm, back of the hand, four fingers, the thumb.
fn fist(c: &mut Canvas, st: &Style, at: At, thumb: bool) {
    back(c, st, at, 11);
    for (i, top) in FINGER_TOP.iter().enumerate() {
        art(c, st, &FINGER, at, i as i32 * 6, *top);
    }
    if thumb {
        art(c, st, &THUMB, at, -5, 6);
    }
}

/// Where the hands go, in pixels.
struct Layout {
    /// One art pixel: the held items' scale.
    cell: i32,
    /// The main hand's top-left, and its item's bottom.
    fx: i32,
    fy: i32,
    grip: i32,
    /// A held item's square, in pixels.
    side: i32,
    /// The off hand and its item.
    ox: i32,
    oy: i32,
    obottom: i32,
}

/// The hands' unit in pixels.
fn unit_of(h: usize, unit: Option<usize>) -> i32 {
    unit.unwrap_or((h / 200).max(1)) as i32
}

/// One art pixel, in pixels.
pub(crate) fn cell(h: usize, unit: Option<usize>) -> i32 {
    128 * unit_of(h, unit) / 64
}

/// The main hand sits in the gap between the HUD's two bottom panels, its
/// item rising from behind it; the shield stands at the left.
fn layout(w: usize, h: usize, unit: Option<usize>) -> Layout {
    let u = unit_of(h, unit);
    let side = 128 * u;
    let cell = cell(h, unit);
    Layout {
        cell,
        fx: w as i32 / 2 - 12 * cell,
        fy: h as i32 - 20 * cell,
        grip: h as i32 + 40 * u,
        side,
        ox: w as i32 * 17 / 100 - 12 * cell,
        oy: h as i32 - 20 * cell,
        obottom: h as i32 + 22 * u,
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
pub(crate) fn rect(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, v: u8) {
    for yy in y..y + h {
        run(c, x, x + w, yy, v);
    }
}

/// A look's art in a square of `side` pixels by nearest neighbour, `KEY`
/// pixels staying clear. Its bottom is `bottom`, its middle line `cx`.
fn sprite(c: &mut Canvas, tex: &crate::texture::Texture, cx: i32, bottom: i32, side: i32) {
    let (x0, y0) = (cx - side / 2, bottom - side);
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
            let v = tex.at(xx * 64 / side, yy * 64 / side);
            if v != KEY {
                c.pixels[y as usize * c.width + x as usize] = v;
            }
        }
    }
}

/// A look with no art: its fallback symbol filling the same square.
fn glyph(c: &mut Canvas, ch: char, cx: i32, bottom: i32, side: i32, v: u8) {
    let g = (side / 8).max(1);
    let (x0, y0) = (cx - 4 * g, bottom - 8 * g);
    for gy in 0..8 {
        for gx in 0..8 {
            if font::pixel(ch, gx, gy) {
                rect(c, x0 + gx * g, y0 + gy * g, g, g, v);
            }
        }
    }
}

/// What a hand holds: the look's art, or the fallback symbol when there is
/// none. The hand is drawn over the lower part of it.
fn holds(c: &mut Canvas, a: &Assets, look: &Look, cx: i32, bottom: i32, side: i32) {
    if !look.state.is_plain() {
        let mut art = pictured(a, look);
        if let Texels::Dressed(d) = &mut art {
            d.hold();
        }
        for yy in 0..side {
            for xx in 0..side {
                let at = |k: i32| (k as f32 + 0.5) / side as f32;
                let v = art.at(at(xx), at(yy));
                if v != KEY {
                    rect(c, cx - side / 2 + xx, bottom - side + yy, 1, 1, v);
                }
            }
        }
        return;
    }
    match a.art_for(look) {
        Some(tex) => sprite(c, tex, cx, bottom, side),
        None => glyph(
            c,
            look.ch,
            cx,
            bottom,
            side,
            a.c16[(look.color & 15) as usize],
        ),
    }
}

/// Weapons that are no long thing: the hand takes them by the middle.
const BY_THE_MIDDLE: [&str; 14] = [
    "shuriken",
    "throwing star",
    "boomerang",
    "bullwhip",
    "sling",
    "rubber hose",
    "crossbow",
    "bow",
    "elven bow",
    "runed bow",
    "orcish bow",
    "crude bow",
    "yumi",
    "long bow",
];

/// Whether the hand takes `look` by its lower left end: the art of a weapon
/// lies from there to the upper right (`tools/sprites/weapons.py`).
fn by_the_end(a: &Assets, look: &Look) -> bool {
    let name = look.key.strip_prefix("obj:weapon:");
    let long = name.is_some_and(|n| !BY_THE_MIDDLE.contains(&n));
    long && a.art_for(look).is_some()
}

/// Draws `item` in the fist whose top-left is (`x`, `y`); `bottom` is that of
/// a thing held by the middle.
fn held(c: &mut Canvas, a: &Assets, item: &Look, l: &Layout, (x, y): (i32, i32), bottom: i32) {
    let (cx, cy) = (x + 12 * l.cell, y + 8 * l.cell);
    if !by_the_end(a, item) {
        return holds(c, a, item, cx, bottom, l.side);
    }
    // its end is just inside the fist, a sword's guard at the knuckles; all
    // of it stays clear of the map
    let side = l.side * 3 / 4;
    let end = side / 16;
    holds(c, a, item, cx + side / 2 - end, cy + end, side);
}

/// The main hand: what it holds stands behind its fingers, the thumb over it.
fn main_hand(c: &mut Canvas, a: &Assets, hands: &Hands, l: &Layout) {
    if let Some(item) = &hands.main {
        held(c, a, item, l, (l.fx, l.fy), l.grip);
    }
    let at = At {
        x: l.fx,
        y: l.fy,
        cell: l.cell,
        flip: false,
    };
    fist(c, &style(hands.gloves.as_ref()), at, true);
}

fn off_hand(c: &mut Canvas, a: &Assets, hands: &Hands, l: &Layout) {
    if let Some(item) = &hands.off {
        held(c, a, item, l, (l.ox, l.oy), l.obottom);
    }
    let at = At {
        x: l.ox,
        y: l.oy,
        cell: l.cell,
        flip: true,
    };
    fist(c, &style(hands.gloves.as_ref()), at, false);
}

/// Draws the hands of the scene over the picture; nothing when the scene
/// does not know of them. The main hand is always there. The off hand shows
/// only with `hands.off`, or when it strikes. All of it is `sunk` pixels
/// lower than at rest.
pub fn draw(
    c: &mut Canvas,
    a: &Assets,
    hands: Option<&Hands>,
    unit: Option<usize>,
    sunk: i32,
    swings: Swings,
) {
    let Some(hands) = hands else { return };
    let mut l = layout(c.width, c.height, unit);
    for y in [&mut l.fy, &mut l.grip, &mut l.oy, &mut l.obottom] {
        *y += sunk;
    }
    let mut hand = |t: Option<u32>, left: bool| {
        let (draw, held, x, y): (fn(&mut Canvas, &Assets, &Hands, &Layout), _, _, _) = if left {
            (off_hand, &hands.off, l.ox, l.oy)
        } else {
            (main_hand, &hands.main, l.fx, l.fy)
        };
        let Some(t) = t else {
            return draw(c, a, hands, &l);
        };
        // Below the frame is what a raised arm brings into it.
        let (width, height) = (c.width, c.height + (BACK_ROWS * l.cell) as usize);
        let mut pixels = vec![KEY; width * height];
        let mut rest = Canvas {
            width,
            height,
            pixels: &mut pixels,
        };
        draw(&mut rest, a, hands, &l);
        let fist = (x + 12 * l.cell, y + 8 * l.cell);
        swing::lay(c, &rest, swing::pose(held.as_ref(), t), fist, l.cell, left);
    };
    hand(swings.main, false);
    if hands.off.is_some() || swings.off.is_some() {
        hand(swings.off, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Camera;
    use nethacked_scene::{Dir8, Level, Pos, Scene, Theme};

    const W: usize = 640;
    const H: usize = 400;

    fn frame(hands: Option<Hands>) -> Vec<u8> {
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
        let a = Assets::builtin();
        let mut px = vec![0u8; W * H];
        crate::render::render(
            &sc,
            &Camera::at(&sc, Dir8::S),
            &a,
            0,
            &mut Canvas {
                width: W,
                height: H,
                pixels: &mut px,
            },
        );
        px
    }

    /// How many pixels of the frame's lower middle are of one ramp.
    fn count(px: &[u8], ramp: u8) -> usize {
        (H * 3 / 4..H)
            .flat_map(|y| (W / 3..W * 2 / 3).map(move |x| (y, x)))
            .filter(|&(y, x)| px[y * W + x] / 16 == ramp)
            .count()
    }

    /// The hand is only there when the scene says the hands are known.
    #[test]
    fn the_hand_is_only_when_the_scene_says() {
        assert_ne!(frame(None), frame(Some(Hands::default())));
    }

    /// A bare hand is skin: a good share of its box is the flesh ramp.
    #[test]
    fn an_empty_hand_is_skin() {
        let px = frame(Some(Hands::default()));
        assert!(count(&px, RAMP_FLESH) > 2000, "the fist is flesh");
    }

    /// A sword is taken by its end, a bow and a potion by the middle; so is a
    /// weapon that has no art and shows its symbol.
    #[test]
    fn a_long_weapon_is_taken_by_its_end() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut a = Assets::builtin();
        let sword = Look::new("obj:weapon:long sword", ')', 6);
        assert!(!by_the_end(&a, &sword));
        a.load_dir(&root).unwrap();
        assert!(by_the_end(&a, &sword));
        for key in ["obj:weapon:bow", "obj:weapon:long bow", "obj:potion:ruby"] {
            assert!(!by_the_end(&a, &Look::new(key, ')', 6)), "{key}");
        }
    }

    /// Gloves change the material: leather is brown, gauntlets gray.
    #[test]
    fn the_gloves_change_the_hand() {
        let g = |key: &str| Hands {
            gloves: Some(Look::new(key, '[', 7)),
            ..Hands::default()
        };
        let leather = frame(Some(g("obj:armor:leather gloves")));
        let steel = frame(Some(g("obj:armor:pair of gauntlets")));
        assert!(count(&leather, RAMP_BROWN) > 2000);
        assert!(count(&steel, RAMP_GRAY) > 2000);
    }

    /// A look with no art shows its symbol in the look's colour, behind the
    /// fingers.
    #[test]
    fn a_look_without_art_shows_its_symbol() {
        let hands = Hands {
            main: Some(Look::new("obj:weapon:dagger", ')', 6)),
            ..Hands::default()
        };
        let a = Assets::builtin();
        let px = frame(Some(hands));
        let want = a.c16[6];
        let n = px.iter().filter(|&&v| v == want).count();
        assert!(n > 200, "the symbol is drawn in the look's colour");
    }
}
