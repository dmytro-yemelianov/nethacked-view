//! The hero's hands at the frame's bottom edge: the palm, what it holds,
//! and what it wears.
//!
//! Drawn only when the scene says the hands are known (`Hero.hands`): the
//! view does not guess beyond the scene. The arm is a picture (`fist`), and
//! the same scene gives the same pixels everywhere.

use crate::assets::Assets;
use crate::billboards::{pictured, Texels};
use crate::fist::{self, Cover, Side, Whose};
use crate::font;
use crate::palette::{KEY, RAMP_FLESH};
use crate::render::Canvas;
use crate::shield::{self, Within};
use crate::swing::{self, Pose, Swings};
use nethacked_scene::Hands;
use nethacked_scene::Look;

/// Bare skin, or the gloves the look names: steel for gauntlets (C's
/// `obj:armor:*` whose name says "gauntlet"), leather for any other glove.
fn cover(gloves: Option<&Look>) -> Cover {
    match gloves {
        None => Cover::Skin,
        Some(g) if g.key.contains("gauntlet") => Cover::Steel,
        Some(_) => Cover::Leather,
    }
}

/// How far an arm goes on below the frame, in squares of the grid: a blow
/// brings it up.
const BELOW: i32 = 75;

/// Where the hands go, in pixels.
struct Layout {
    /// A square of the hands' grid.
    cell: i32,
    /// The middle of each fist.
    main: (i32, i32),
    off: (i32, i32),
    /// A held thing's square.
    side: i32,
}

impl Layout {
    fn fist(&self, left: bool) -> (i32, i32) {
        if left {
            self.off
        } else {
            self.main
        }
    }
}

/// The hands' unit in pixels.
fn unit_of(h: usize, unit: Option<usize>) -> i32 {
    unit.unwrap_or((h / 200).max(1)) as i32
}

/// One art pixel, in pixels.
pub(crate) fn cell(h: usize, unit: Option<usize>) -> i32 {
    128 * unit_of(h, unit) / 64
}

/// The main hand comes in from the lower right, the other from the lower
/// left.
fn layout(w: usize, h: usize, unit: Option<usize>) -> Layout {
    let u = unit_of(h, unit);
    let (w, h) = (w as i32, h as i32);
    Layout {
        cell: cell(h as usize, unit),
        main: (w / 2 + 14 * u, h - 32 * u),
        off: (w * 17 / 100, h - 32 * u),
        side: 128 * u,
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

/// Tools that are, and are drawn as weapons (`tools/sprites/belongings.py`).
const LONG_TOOLS: [&str; 3] = ["pick-axe", "grappling hook", "unicorn horn"];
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

/// Whether the hand takes `look` by its lower left end: the art of a weapon,
/// a wand or a long tool lies from there to the upper right (`tools/sprites/weapons.py`).
fn by_the_end(a: &Assets, look: &Look) -> bool {
    let long = match look.key.splitn(3, ':').collect::<Vec<_>>()[..] {
        ["obj", "weapon", name] => !BY_THE_MIDDLE.contains(&name),
        ["obj", "wand", _] => true,
        ["obj", "tool", name] => LONG_TOOLS.contains(&name),
        _ => false,
    };
    long && a.art_for(look).is_some()
}

/// The ends of the bows' names; a crossbow is not one.
const BOWS: [&str; 3] = [":bow", " bow", ":yumi"];

/// Draws `item` in the fist at (`x`, `y`).
fn held(c: &mut Canvas, a: &Assets, item: &Look, l: &Layout, (x, y): (i32, i32)) {
    if !by_the_end(a, item) {
        // it stands out of the fist by the greater part
        let side = l.side * 3 / 4;
        // a bow is held by its limb, on the picture's left
        let limb = BOWS.iter().any(|b| item.key.ends_with(b)) && a.art_for(item).is_some();
        let x = if limb { x + side / 4 } else { x };
        return holds(c, a, item, x, y + l.side / 4, side);
    }
    // its end is in the middle of the fist, a sword's guard just out of it
    let wand = item.key.starts_with("obj:wand:");
    let side = if wand { l.side / 2 } else { l.side * 2 / 3 };
    holds(c, a, item, x + side / 2, y, side);
}

/// The arm, its fingers closed over what it holds.
fn arm(c: &mut Canvas, (hands, whose): (&Hands, Whose), holds: bool, l: &Layout, left: bool) {
    let side = if holds { Side::Grip } else { Side::Back };
    let cover = cover(hands.gloves.as_ref());
    let pic = fist::picture(whose, cover, side);
    // the arm above a glove is of the hero's skin
    let skin = match cover {
        Cover::Leather => whose.ramp(),
        _ => RAMP_FLESH,
    };
    fist::draw(c, pic, l.fist(left), l.side * 2 / 3, skin, left);
}

/// Draws the hands of the scene over the picture; nothing when the scene
/// does not know of them. The main hand is always there. The off hand shows
/// only with `hands.off`, or when it strikes. All of it is `sunk` pixels
/// lower than at rest, and `aside`.
pub fn draw(
    c: &mut Canvas,
    a: &Assets,
    hands: Option<&Hands>,
    unit: Option<usize>,
    (aside, sunk): (i32, i32),
    swings: Swings,
    whose: Whose,
) {
    let Some(hands) = hands else { return };
    let mut l = layout(c.width, c.height, unit);
    for at in [&mut l.main, &mut l.off] {
        *at = (at.0 + aside, at.1 + sunk);
    }
    let mut show = |t: Option<u32>, left: bool| {
        let item = if left { &hands.off } else { &hands.main }.as_ref();
        let at = l.fist(left);
        // on the arm, seen from within
        let shield = item.and_then(|item| {
            let name = shield::name(item)?;
            Some(Within::new(name, a.art_for(item), at, l.side * 7 / 8))
        });
        let thing = |c: &mut Canvas| {
            if let Some(shield) = &shield {
                shield.draw(c);
            } else if let Some(item) = item {
                held(c, a, item, &l, at);
            }
        };
        let hand = |c: &mut Canvas| {
            arm(c, (hands, whose), item.is_some(), &l, left);
            if let Some(shield) = &shield {
                shield.strap(c);
            }
        };
        let Some(t) = t else {
            thing(c);
            return hand(c);
        };
        // Below the frame is what a raised arm brings into it.
        let (width, height) = (c.width, c.height + (BELOW * l.cell) as usize);
        let grid = (l.cell, (l.side / 96).max(1));
        let pose = swing::pose(item, t);
        let mut lay = |pose: Pose, draw: &dyn Fn(&mut Canvas)| {
            let mut pixels = vec![KEY; width * height];
            let mut rest = Canvas {
                width,
                height,
                pixels: &mut pixels,
            };
            draw(&mut rest);
            swing::lay(c, &rest, pose, at, grid, left);
        };
        lay(pose, &thing);
        lay(pose.of_the_arm(), &hand);
    };
    show(swings.main, false);
    if hands.off.is_some() || swings.off.is_some() {
        show(swings.off, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::palette;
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

    /// The mean colour of what the hands change in the frame, and how many
    /// pixels that is.
    fn drawn(hands: Hands) -> ([i32; 3], i32) {
        let (without, with) = (frame(None), frame(Some(hands)));
        let pal = palette();
        let (mut sum, mut n) = ([0; 3], 0);
        for (_, &v) in without.iter().zip(&with).filter(|(a, b)| a != b) {
            (0..3).for_each(|k| sum[k] += pal[v as usize][k] as i32);
            n += 1;
        }
        (sum.map(|s| s / n.max(1)), n)
    }

    /// The hand is only there when the scene says the hands are known.
    #[test]
    fn the_hand_is_only_when_the_scene_says() {
        assert_ne!(frame(None), frame(Some(Hands::default())));
    }

    /// A bare hand is skin: warm, and a good share of the frame.
    #[test]
    fn an_empty_hand_is_skin() {
        let ([r, g, b], n) = drawn(Hands::default());
        assert!(n > 5000 && r > g + 30 && g > b + 10, "{r} {g} {b}, {n}");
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

    /// A shield is seen from within: the fist is before it, in its glove.
    #[test]
    fn a_shield_is_behind_the_hand() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut a = Assets::builtin();
        a.load_dir(&root).unwrap();
        let at = layout(W, H, None).off;
        let there = |off: &str, gloves: Option<&str>| {
            let look = |key: &str| Look::new(key, '[', 7);
            let hands = Hands {
                off: Some(look(off)),
                gloves: gloves.map(look),
                ..Hands::default()
            };
            let mut pixels = vec![KEY; W * H];
            let mut c = Canvas {
                width: W,
                height: H,
                pixels: &mut pixels,
            };
            let (none, whose) = (Swings::default(), Whose::default());
            draw(&mut c, &a, Some(&hands), None, (0, 0), none, whose);
            pixels[at.1 as usize * W + at.0 as usize]
        };
        let steel = Some("obj:armor:gauntlets of power");
        let (shield, dagger) = ("obj:armor:small shield", "obj:weapon:dagger");
        assert_ne!(there(shield, None), there(shield, steel));
        assert_ne!(there(dagger, None), there(dagger, steel));
    }

    /// Gloves change the material: leather is darker than skin, steel gray.
    #[test]
    fn the_gloves_change_the_hand() {
        let of = |key: &str| {
            drawn(Hands {
                gloves: Some(Look::new(key, '[', 7)),
                ..Hands::default()
            })
        };
        let (skin, _) = drawn(Hands::default());
        let (leather, n) = of("obj:armor:leather gloves");
        assert!(n > 5000 && leather[0] < skin[0] - 15, "{leather:?}, {n}");
        let ([r, _, b], n) = of("obj:armor:pair of gauntlets");
        assert!(n > 5000 && (r - b).abs() < 30, "{r} {b}, {n}");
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
