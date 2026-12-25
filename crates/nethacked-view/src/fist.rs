//! The pictures of the hero's hand, made by `nethacked-view-art --mode hand`
//! and kept in the engine, so that a hand never waits for art to load.
//!
//! A picture is the palette's indices, row by row, each row one span: width,
//! height, and the middle of the fist (x, y), then for each row where its
//! span begins, how long it is, and its pixels. The numbers are 16 bits,
//! little end first.

use crate::palette::KEY;
use crate::render::Canvas;

/// What covers the hand.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) enum Cover {
    Skin,
    Leather,
    Steel,
}

/// How a hand is seen: closed on a thing, its fingers this way, or empty,
/// from the back.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) enum Side {
    Grip,
    Back,
}

/// The right hand's picture.
pub(crate) fn picture(cover: Cover, side: Side) -> &'static [u8] {
    match (cover, side) {
        (Cover::Skin, Side::Grip) => include_bytes!("../hands/skin-grip.hand"),
        (Cover::Skin, Side::Back) => include_bytes!("../hands/skin-back.hand"),
        (Cover::Leather, _) => include_bytes!("../hands/leather.hand"),
        (Cover::Steel, Side::Grip) => include_bytes!("../hands/steel-grip.hand"),
        (Cover::Steel, Side::Back) => include_bytes!("../hands/steel-back.hand"),
    }
}

/// The picture of `w` × `h` indices with its fist at `fist`, packed.
pub fn pack(w: usize, h: usize, fist: (u16, u16), px: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let put = |n: u16, out: &mut Vec<u8>| out.extend_from_slice(&n.to_le_bytes());
    for n in [w as u16, h as u16, fist.0, fist.1] {
        put(n, &mut out);
    }
    for row in px.chunks_exact(w) {
        let from = row.iter().position(|&v| v != KEY).unwrap_or(0);
        let to = row.iter().rposition(|&v| v != KEY).map_or(from, |i| i + 1);
        put(from as u16, &mut out);
        put((to - from) as u16, &mut out);
        out.extend_from_slice(&row[from..to]);
    }
    out
}

/// Draws a packed picture with its fist at `at`, mirrored for the left hand:
/// `side` pixels are 64 of its own, the grid of a held thing's picture.
pub(crate) fn draw(c: &mut Canvas, pic: &[u8], at: (i32, i32), side: i32, left: bool) {
    let num = |i: usize| u16::from_le_bytes([pic[i], pic[i + 1]]) as i32;
    let (rows, fx, fy) = (num(2), num(4), num(6));
    let mut next = 8;
    for row in 0..rows {
        let (from, len) = (num(next), num(next + 2));
        let span = &pic[next + 4..next + 4 + len as usize];
        next += 4 + len as usize;
        let scaled = |n: i32| (n * side).div_euclid(64);
        let (y0, y1) = (at.1 + scaled(row - fy), at.1 + scaled(row + 1 - fy));
        let (x0, x1) = (scaled(from - fx), scaled(from + len - fx));
        for y in y0.max(0)..y1.min(c.height as i32) {
            for dx in x0..x1 {
                let x = if left { at.0 - 1 - dx } else { at.0 + dx };
                if x < 0 || x >= c.width as i32 {
                    continue;
                }
                // the last pixel that begins at dx or before
                let i = ((dx + 1) * 64 - 1).div_euclid(side) + fx - from;
                let i = i.clamp(0, len - 1);
                let v = span[i as usize];
                if v != KEY {
                    c.pixels[y as usize * c.width + x as usize] = v;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(pic: &[u8], side: i32, left: bool) -> Vec<u8> {
        let mut pixels = vec![KEY; 64];
        let mut c = Canvas {
            width: 8,
            height: 8,
            pixels: &mut pixels,
        };
        draw(&mut c, pic, (4, 4), side, left);
        pixels
    }

    #[test]
    fn a_picture_is_drawn_as_it_was_packed() {
        // K is clear: a hole and two sides
        const K: u8 = KEY;
        let px = [K, 1, 2, K, 3, K, 4, 5, K, 6, 7, K];
        let pic = pack(4, 3, (2, 1), &px);
        let out = drawn(&pic, 64, false);
        assert_eq!(out[3 * 8 + 2..3 * 8 + 6], [K, 1, 2, K]);
        assert_eq!(out[4 * 8 + 2..4 * 8 + 6], [3, K, 4, 5]);
        let out = drawn(&pic, 64, true);
        assert_eq!(out[4 * 8 + 2..4 * 8 + 6], [5, 4, K, 3]);
        let out = drawn(&pic, 128, false);
        assert_eq!(out[4 * 8..5 * 8], [3, 3, K, K, 4, 4, 5, 5]);
    }

    #[test]
    fn every_hand_has_an_arm_that_reaches_down() {
        for cover in [Cover::Skin, Cover::Leather, Cover::Steel] {
            for side in [Side::Grip, Side::Back] {
                let pic = picture(cover, side);
                let num = |i: usize| u16::from_le_bytes([pic[i], pic[i + 1]]);
                assert!(num(3 * 2) < num(2) / 2, "{cover:?} {side:?}");
            }
        }
    }
}
