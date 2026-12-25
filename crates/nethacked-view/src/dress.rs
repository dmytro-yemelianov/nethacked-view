//! An object's state painted over its picture.
//!
//! The art has one picture per look. What the hero knows of the object's
//! state (`ItemState`) is painted here over any picture, or over the
//! fallback symbol, in the picture's own 64 × 64 grid: damage in patches, a
//! bite, a flame, an open lid, and small signs for what has no look of its
//! own (a lock, a trap, a price).

use crate::billboards::Texels;
use crate::palette::*;
use crate::texture::noise;
use nethacked_scene::{Buc, ItemState, Lock, Look, LookKind, Shop, WearKind};

const N: i32 = 64;

const fn ink(ramp: u8, shade: u8) -> u8 {
    ramp * 16 + shade
}

/// A small sign: `#` its ink, `o` its second ink, `.` black, space clear.
/// Each letter is a 2 × 2 block of the grid.
type Sign = [&'static str; 8];

const LOCKED: Sign = [
    "  ....  ", " .####. ", " .#..#. ", "........", ".oooooo.", ".oo..oo.", ".oooooo.", "........",
];
const UNLOCKED: Sign = [
    "   .... ", "  .####.", "  .#..#.", "........", ".oooooo.", ".oo..oo.", ".oooooo.", "........",
];
const BROKEN: Sign = [
    " ..  .. ", ".##..##.", ".#.  .#.", "... ....", ".oo..oo.", ".o..ooo.", ".oo..oo.", "... ....",
];
const TRAP: Sign = [
    "   ..   ", "  .##.  ", "  .##.  ", " .#oo#. ", " .#oo#. ", ".######.", ".##oo##.", "........",
];
const EMPTY: Sign = [
    "  ....  ", " .####. ", ".#....#.", ".#.  .#.", ".#.  .#.", ".#....#.", " .####. ", "  ....  ",
];
const TAG: Sign = [
    "  ......", " .######", ".##.####", ".#..#oo#", ".##.####", ".####oo#", " .######", "  ......",
];
const SPARK: Sign = [
    "   ..   ", "   ##   ", "  .##.  ", ".######.", ".######.", "  .##.  ", "   ##   ", "   ..   ",
];

struct Placed {
    sign: &'static Sign,
    x: i32,
    y: i32,
    inks: [u8; 2],
}

/// A picture in its state, ready to be read many times.
pub struct Dressed<'a> {
    base: Box<Texels<'a>>,
    st: &'a ItemState,
    /// The picture's own box: left, top, right and bottom, inclusive.
    b: (i32, i32, i32, i32),
    /// The box of a lid that is up, by the row its front begins at.
    lid: Option<i32>,
    /// The tops flames stand on.
    wicks: Vec<(i32, i32)>,
    signs: Vec<Placed>,
    /// In a hand, right before the eye all the time: its rim is quiet.
    held: bool,
}

fn at(base: &Texels, u: i32, v: i32) -> u8 {
    if !(0..N).contains(&u) || !(0..N).contains(&v) {
        return KEY;
    }
    base.at((u as f32 + 0.5) / N as f32, (v as f32 + 0.5) / N as f32)
}

/// Black is a tile's shadow, not the thing.
fn solid(px: u8) -> bool {
    px != KEY && px & 15 > 1
}

/// How bright a palette index looks, 0 to 15: a ramp's shade, near enough.
fn shade(px: u8) -> u8 {
    px & 15
}

/// The look's texels in its state; the look's own when there is nothing to
/// tell.
pub fn dress<'a>(base: Texels<'a>, look: &'a Look) -> Texels<'a> {
    if look.state.is_plain() {
        return base;
    }
    let st = &look.state;
    let mut b = (N, N, -1, -1);
    for v in 0..N {
        for u in 0..N {
            if solid(at(&base, u, v)) {
                b = (b.0.min(u), b.1.min(v), b.2.max(u), b.3.max(v));
            }
        }
    }
    if b.2 < 0 {
        b = (0, 0, N - 1, N - 1);
    }
    let a_box = matches!(
        look.kind(),
        Some(LookKind::Object {
            class: "tool",
            appearance: "chest" | "large box"
        })
    );
    let mut d = Dressed {
        lid: (st.open && a_box).then_some(b.1 + (b.3 - b.1) * 38 / 100),
        base: Box::new(base),
        st,
        b,
        wicks: Vec::new(),
        signs: Vec::new(),
        held: false,
    };
    if st.lit {
        d.wicks = d.tops();
    }
    d.signs = signs(st, b);
    Texels::Dressed(d)
}

fn signs(st: &ItemState, b: (i32, i32, i32, i32)) -> Vec<Placed> {
    let mut out = Vec::new();
    let mut put = |sign, x: i32, y: i32, inks| {
        out.push(Placed {
            sign,
            x: x.clamp(0, N - 16),
            y: y.clamp(0, N - 16),
            inks,
        });
    };
    let steel = ink(RAMP_SLATE, 14);
    if let Some(lock) = st.lock {
        let (sign, body) = match lock {
            Lock::Locked => (&LOCKED, ink(RAMP_YELLOW, 13)),
            Lock::Unlocked => (&UNLOCKED, ink(RAMP_GREEN, 11)),
            Lock::Broken => (&BROKEN, ink(RAMP_RED, 12)),
        };
        // On the front of the box, which C's tiles show at the left.
        let (w, h) = (b.2 - b.0, b.3 - b.1);
        put(
            sign,
            b.0 + w * 38 / 100 - 8,
            b.1 + h * 68 / 100 - 8,
            [steel, body],
        );
    }
    if st.trapped {
        put(
            &TRAP,
            b.0 - 2,
            b.1 - 4,
            [ink(RAMP_RED, 13), ink(RAMP_YELLOW, 15)],
        );
    }
    if st.empty && !st.open {
        let white = ink(RAMP_GRAY, 14);
        put(&EMPTY, b.2 - 13, b.3 - 14, [white, white]);
    }
    if st.proof {
        let c = ink(RAMP_CYAN, 15);
        put(&SPARK, b.0 - 3, b.3 - 14, [c, c]);
    }
    if let Some(shop) = st.shop {
        let paper = match shop {
            Shop::ForSale => ink(RAMP_YELLOW, 14),
            Shop::Unpaid => ink(RAMP_RED, 13),
            Shop::NoCharge => ink(RAMP_GREEN, 13),
        };
        put(&TAG, b.2 - 11, b.1 - 3, [paper, ink(RAMP_GRAY, 3)]);
    }
    out
}

impl Dressed<'_> {
    /// The same thing in a hand.
    pub fn hold(&mut self) {
        self.held = true;
    }

    /// The picture's own pixel, after what changes its shape.
    fn shape(&self, u: i32, v: i32) -> u8 {
        let (x0, y0, x1, y1) = self.b;
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        if self.st.used && v < y0 + h * 35 / 100 {
            return KEY;
        }
        if self.st.eaten {
            // Three bites out of the upper right, as teeth leave them.
            let r = (w.min(h) * 24 / 100).max(4);
            let near = |cx: i32, cy: i32| (u - cx).pow(2) + (v - cy).pow(2) < r * r;
            let (cx, cy) = (x1 - w / 10, y0 + h / 5);
            if near(cx, cy) || near(cx - r, cy - r / 2) || near(cx + r / 3, cy + r) {
                return KEY;
            }
        }
        let px = at(&self.base, u, v);
        match self.lid {
            Some(front) => self.opened(u, v, px, front),
            None => px,
        }
    }

    /// A box with its lid up: the lid stands behind, the inside is dark.
    fn opened(&self, u: i32, v: i32, px: u8, front: i32) -> u8 {
        let (x0, y0, x1, _) = self.b;
        let up = (front - y0).max(12);
        let inside = |u, v| v < front && solid(at(&self.base, u, v));
        if inside(u, v) {
            let rim = 3;
            let deep = inside(u - rim, v) && inside(u + rim, v) && inside(u, v - rim);
            if !deep || v >= front - rim {
                return px;
            }
            let gold = !self.st.empty
                && v > y0 + up / 2
                && noise(u as f32 / 3.0, v as f32 / 3.0, 32, 77) > 0.5;
            return if gold {
                ink(RAMP_YELLOW, 9 + (u & 3) as u8)
            } else {
                ink(RAMP_BROWN, 2)
            };
        }
        // The lid's inner side: a board from the back edge up.
        let (l, r) = (x0 + (x1 - x0) / 5, x1);
        let top = (y0 - up).max(0);
        if v < y0 + 3 && v >= top && (l..=r).contains(&u) && px == KEY
            || (v < y0 + 3 && !solid(px) && (l..=r).contains(&u))
        {
            let edge = v < top + 3 || u < l + 3 || u > r - 3;
            return ink(RAMP_BROWN, if edge { 12 } else { 6 + ((u / 8) & 1) as u8 });
        }
        px
    }

    /// Where the flames stand: the top of the picture, or of each of the
    /// candles, which are the tops with nothing over them on both sides.
    fn tops(&self) -> Vec<(i32, i32)> {
        let top = |u: i32| (0..N).find(|v| solid(self.shape(u, *v)));
        if self.st.candles > 1 {
            let (x0, _, x1, _) = self.b;
            let part = (x1 - x0 + 1) / 3;
            return (0..3)
                .filter_map(|i| {
                    let from = x0 + i * part;
                    (from..from + part)
                        .filter_map(|u| top(u).map(|v| (v, u)))
                        .min()
                })
                .map(|(v, u)| (u + 2, v))
                .collect();
        }
        let first = (0..N).filter_map(|u| top(u).map(|v| (v, u))).min();
        first
            .map(|(v, u)| {
                let run = (u..N).take_while(|u| top(*u) == Some(v)).count() as i32;
                (u + run / 2, v)
            })
            .into_iter()
            .collect()
    }

    fn flame(&self, u: i32, v: i32) -> Option<u8> {
        for &(x, y) in &self.wicks {
            // A picture that fills its grid has no room above it.
            let foot = y.max(14) + 1;
            let (dx, up) = ((u - x).abs(), foot - v);
            let wide = match up {
                0..=1 => 2,
                2..=6 => 4,
                7..=9 => 3,
                10..=11 => 2,
                12..=14 => 1,
                _ => 0,
            };
            if dx < wide {
                let core = dx + 1 < wide && (1..=7).contains(&up);
                return Some(if core {
                    ink(RAMP_YELLOW, 15)
                } else {
                    ink(RAMP_ORANGE, 14)
                });
            }
            let r = dx * dx + (up - 6) * (up - 6);
            if r < 130 && (u + v) & 1 == 0 && self.shape(u, v) == KEY {
                return Some(ink(RAMP_ORANGE, 9));
            }
        }
        None
    }

    fn sign(&self, u: i32, v: i32) -> Option<u8> {
        self.signs.iter().find_map(|s| {
            let (x, y) = (u - s.x, v - s.y);
            if !(0..16).contains(&x) || !(0..16).contains(&y) {
                return None;
            }
            match s.sign[y as usize / 2].as_bytes()[x as usize / 2] {
                b'#' => Some(s.inks[0]),
                b'o' => Some(s.inks[1]),
                b'.' => Some(ink(RAMP_GRAY, 1)),
                _ => None,
            }
        })
    }

    /// The candles of a candelabrum, of its seven places, along its foot.
    fn places(&self, u: i32, v: i32) -> Option<u8> {
        let (x0, y1) = ((self.b.0 + self.b.2) / 2 - 21, self.b.3.min(N - 6));
        if self.st.candles == 0 || !(y1..y1 + 6).contains(&v) || !(x0..x0 + 42).contains(&u) {
            return None;
        }
        let (i, x) = ((u - x0) / 6, (u - x0) % 6);
        let full = i < self.st.candles as i32;
        let edge = x == 0 || x == 5 || v == y1 || v == y1 + 5;
        Some(match (edge, full) {
            (true, _) => ink(RAMP_GRAY, 1),
            (_, true) => ink(RAMP_YELLOW, 15),
            _ => ink(RAMP_GRAY, 5),
        })
    }

    /// What damage and coatings do to a pixel of the thing.
    fn worn(&self, u: i32, v: i32, mut px: u8) -> u8 {
        let st = self.st;
        let (x, y) = (u as f32, v as f32);
        for w in &st.wear {
            let part = 0.27 + 0.17 * w.level.min(3) as f32;
            let s = shade(px);
            if w.how == WearKind::Cracked {
                // Thin lines, where the noise crosses its middle.
                let n = noise(x / 9.0, y / 9.0, 32, 5) - 0.5;
                if n.abs() < 0.02 + 0.02 * w.level as f32 {
                    px = ink(RAMP_GRAY, 1);
                }
                continue;
            }
            let seed = 11 + w.how as u32;
            if noise(x / 7.0, y / 7.0, 32, seed) * 0.7 + noise(x / 2.0, y / 2.0, 32, seed + 9) * 0.3
                > part
            {
                continue;
            }
            px = match w.how {
                WearKind::Rusty => ink(
                    if (u ^ v) & 2 == 0 {
                        RAMP_ORANGE
                    } else {
                        RAMP_BROWN
                    },
                    (s * 3 / 4).max(5),
                ),
                WearKind::Burnt => ink(RAMP_GRAY, s / 4 + 1),
                WearKind::Corroded => ink(RAMP_GREEN, (s * 3 / 4).max(5)),
                _ => ink(RAMP_MOSS, (s / 2).max(3)),
            };
        }
        if st.diluted && (u / 2 + v / 2) & 1 == 0 {
            px = ink(RAMP_SLATE, shade(px).max(6));
        }
        if st.poisoned && noise(x / 4.0, y / 6.0, 32, 41) > 0.58 {
            px = ink(RAMP_GREEN, 14);
        }
        if st.greased && (u + v).rem_euclid(14) < 3 {
            px = ink(RAMP_TAN, 15);
        }
        px
    }

    /// The raw index at (u, v) of the grid, or the key colour.
    fn pixel(&self, u: i32, v: i32) -> u8 {
        if let Some(px) = self.sign(u, v).or_else(|| self.places(u, v)) {
            return px;
        }
        if let Some(px) = self.flame(u, v) {
            return px;
        }
        let px = self.shape(u, v);
        if solid(px) {
            return self.worn(u, v, px);
        }
        let halo = match (self.st.buc, self.held) {
            (Some(Buc::Blessed), false) => ink(RAMP_CYAN, 15),
            (Some(Buc::Blessed), true) => ink(RAMP_CYAN, 8),
            (Some(Buc::Cursed), false) => ink(RAMP_PURPLE, 13),
            (Some(Buc::Cursed), true) => ink(RAMP_PURPLE, 8),
            _ => return px,
        };
        let edge = [
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (-2, 0),
            (2, 0),
            (0, -2),
            (0, 2),
        ];
        let edge = if self.held { &edge[..4] } else { &edge[..] };
        if edge.iter().any(|(x, y)| solid(self.shape(u + x, v + y))) {
            halo
        } else {
            px
        }
    }

    /// The raw index at (u, v), 0 to 1, or the key colour.
    pub fn at(&self, u: f32, v: f32) -> u8 {
        // On the picture's own grid, not a finer one.
        let (u, v) = match &*self.base {
            Texels::World(p) => p.middle(u, v),
            _ => (u, v),
        };
        self.pixel((u * N as f32) as i32, (v * N as f32) as i32)
    }
}
