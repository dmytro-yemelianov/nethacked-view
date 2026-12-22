//! The status bar's ornaments: a torch in a niche at each end, bronze
//! edging with studs around the panels, gems between them.
//!
//! Drawn from small grids of letters, as the hands are; one letter is one
//! unit. The flames sway with the view's own clock, never a real one.

use crate::hud::Pen;
use crate::palette::{
    RAMP_BLUE, RAMP_BROWN, RAMP_ORANGE, RAMP_RED, RAMP_SLATE, RAMP_TAN, RAMP_YELLOW,
};

/// The width of an end piece, in units.
pub(crate) const END: i32 = 16;
const TORCH_W: i32 = 14;
/// The rows of `TORCH` that are flame, and those of them that sway.
const FLAME: usize = 13;
const TIP: usize = 6;

/// `r o y w` flame, `b B d` bronze from light to dark, `S s x` stone,
/// `n` the outline.
const TORCH: [&str; 29] = [
    "......r.......",
    "......or......",
    ".....roo......",
    "....rooor.....",
    "....royor.r...",
    "...rooyyorr...",
    "...royyyoor...",
    "..rooyyyyor...",
    "..royywwyyor..",
    "..royywwyyor..",
    "..rooywwyyor..",
    "...royywyor...",
    "....rooyor....",
    "..nbbbbbbbbn..",
    "..nBbbbBBBdn..",
    "...nBbbBBdn...",
    "....nBbBdn....",
    ".....nBdn.....",
    ".....nbdn.....",
    "....nbbBdn....",
    ".....nBdn.....",
    ".....nBdn.....",
    ".....nbdn.....",
    "...nnnBdnnn...",
    "..nbbbbBBBdn..",
    "..nBBBBBdddn..",
    ".nSSSSSSSSSSn.",
    ".nsssssssssxn.",
    ".nssssssxxxxn.",
];

/// The palette entry for a letter of the art.
fn ink(ch: u8) -> Option<u8> {
    let (ramp, shade) = match ch {
        b'r' => (RAMP_RED, 9),
        b'o' => (RAMP_ORANGE, 10),
        b'y' => (RAMP_YELLOW, 12),
        b'w' => (RAMP_YELLOW, 15),
        b'b' => (RAMP_TAN, 12),
        b'B' => (RAMP_TAN, 8),
        b'd' => (RAMP_BROWN, 5),
        b'S' => (RAMP_SLATE, 11),
        b's' => (RAMP_SLATE, 8),
        b'x' => (RAMP_SLATE, 5),
        b'n' => (RAMP_SLATE, 1),
        _ => return None,
    };
    Some(ramp * 16 + shade)
}

/// How far a flame's row leans in a frame of its sway, in units.
fn lean(row: usize, frame: u32) -> i32 {
    match (row < TIP, frame % 4) {
        (true, 1) => 1,
        (true, 3) => -1,
        _ => 0,
    }
}

/// The step of the flames' sway at `time`: between two steps the torches,
/// and so the whole bar, stay as they are.
pub(crate) fn sway(time: u32) -> u32 {
    time / 140
}

/// An end piece `END` units wide with its top left at (`x`, `y`): a dark
/// niche `h` high, the fire's light on its back, the torch in it. The right
/// one is mirrored.
pub(crate) fn torch(p: &mut Pen, x: i32, y: i32, h: i32, time: u32, mirror: bool) {
    let u = p.unit as i32;
    edged(p, x, y, END * u, h);
    let frame = sway(time) + 2 * mirror as u32;
    let (ox, oy) = (
        x + (END - TORCH_W) / 2 * u,
        y + h - (TORCH.len() as i32 + 1) * u,
    );
    for gy in 0..TORCH.len() as i32 - 3 {
        for gx in 0..TORCH_W {
            let (dx, dy) = (gx * 2 - (TORCH_W - 1), (gy - 8) * 2);
            let far = dx * dx + dy * dy / 2;
            let v = match far {
                0..=90 => RAMP_BROWN * 16 + 5,
                91..=190 => RAMP_BROWN * 16 + 3,
                _ => continue,
            };
            p.rect(ox + gx * u, oy + gy * u, u, u, v);
        }
    }
    for (gy, row) in TORCH.iter().enumerate() {
        let sway = if gy < FLAME { lean(gy, frame) } else { 0 };
        for (gx, ch) in row.bytes().enumerate() {
            let Some(v) = ink(ch) else { continue };
            let gx = if mirror {
                TORCH_W - 1 - gx as i32
            } else {
                gx as i32
            };
            p.rect(ox + (gx + sway) * u, oy + gy as i32 * u, u, u, v);
        }
    }
}

/// A panel sunk into the stone: a bronze edge one unit wide, lit from the
/// top left, dark inside, a stud on each corner.
pub(crate) fn edged(p: &mut Pen, x: i32, y: i32, w: i32, h: i32) {
    let u = p.unit as i32;
    p.rect(x, y, w, h, RAMP_BROWN * 16 + 6);
    p.rect(x, y, w - u, h - u, RAMP_TAN * 16 + 8);
    p.rect(x + u, y + u, w - 2 * u, h - 2 * u, 0);
    for (sx, sy) in [
        (x, y),
        (x + w - 2 * u, y),
        (x, y + h - 2 * u),
        (x + w - 2 * u, y + h - 2 * u),
    ] {
        p.rect(sx, sy, 2 * u, 2 * u, RAMP_TAN * 16 + 9);
        p.rect(sx, sy, u, u, RAMP_TAN * 16 + 14);
    }
}

/// A cut gem in a bronze setting, seven units a side, centred at (`cx`,
/// `cy`): red by the life, blue by the numbers.
pub(crate) fn gem(p: &mut Pen, cx: i32, cy: i32, red: bool) {
    let u = p.unit as i32;
    let ramp = if red { RAMP_RED } else { RAMP_BLUE };
    for gy in -3i32..=3 {
        for gx in -3i32..=3 {
            let v = match gx.abs() + gy.abs() {
                0..=2 if gx == -1 && gy == -1 => ramp * 16 + 15,
                0..=2 if gx + gy < 0 => ramp * 16 + 11,
                0..=2 => ramp * 16 + 7,
                3 if gx + gy < 0 => RAMP_TAN * 16 + 13,
                3 => RAMP_TAN * 16 + 7,
                _ => continue,
            };
            p.rect(cx + gx * u - u / 2, cy + gy * u - u / 2, u, u, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_torch_is_a_full_grid_of_known_letters() {
        for row in TORCH {
            assert_eq!(row.len(), TORCH_W as usize, "{row}");
            assert!(row.bytes().all(|c| c == b'.' || ink(c).is_some()), "{row}");
        }
    }

    #[test]
    fn only_the_flames_tip_sways() {
        assert_eq!([0, 1, 2, 3].map(|f| lean(0, f)), [0, 1, 0, -1]);
        assert_eq!([0, 1, 2, 3].map(|f| lean(TIP, f)), [0; 4]);
    }
}
