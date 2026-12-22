//! The hall's shape in a frame, and its panel: the hero's lines, then the
//! hints, on the stone under the picture. A narrow frame breaks them at words and gives the panel the rows
//! they take.

use super::{Hall, HallHero, SIDE};
use crate::bar::{stone, viewport};
use crate::hud::Pen;
use crate::render::HALF_FOV;
use crate::trim;
use nethacked_scene::trig;

/// The letters a narrow panel's line has room for, at least.
const COLS: usize = 28;
/// A line's rows, in the letters' pixels.
const LINE: i32 = 10;

/// Pixels to a unit of the hall, whole or not. A frame may be narrow, as on
/// a phone held upright: it is then a window on the middle of a wider one,
/// and a portrait takes half of its width.
pub(super) fn scale(w: usize, h: usize) -> f32 {
    (w as f32 / (2 * SIDE) as f32).min(h as f32 / 200.0)
}

pub(super) fn unit(w: usize, h: usize) -> usize {
    (scale(w, h) as usize).max(1)
}

/// Half the field of view that goes with [`scale`].
pub(super) fn fov(w: usize, h: usize) -> f32 {
    trig::atan2(trig::tan(HALF_FOV) * w as f32, 320.0 * scale(w, h))
}

pub(super) fn narrow(w: usize, h: usize) -> bool {
    w * 5 < h * 8
}

/// The width in pixels between the panel's edges, and its text's size in a
/// narrow frame.
fn inside(w: usize, unit: usize) -> (i32, i32) {
    let room = w as i32 - (2 * trim::END + 6) * unit as i32;
    (room, (room / (8 * COLS as i32)).clamp(1, unit as i32))
}

/// Breaks `text` at its spaces into lines of `cols` letters; a longer word
/// stands alone and is cut by the edge.
fn broken(text: &str, cols: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let n = word.chars().count();
        match out.last_mut() {
            Some(l) if l.chars().count() + 1 + n <= cols => {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    out
}

/// The panel's lines with their colours, and their size.
fn lines(hero: &HallHero, hints: &[String], w: usize, h: usize, unit: usize) -> Vec<(String, u8)> {
    let all = hero.lines.iter().map(|l| (l, 15));
    let all = all.chain(hints.iter().map(|l| (l, 7)));
    if !narrow(w, h) {
        return all.map(|(l, ink)| (l.clone(), ink)).collect();
    }
    let (room, s) = inside(w, unit);
    let cols = (room / (8 * s)).max(1) as usize;
    all.flat_map(|(l, ink)| broken(l, cols).into_iter().map(move |l| (l, ink)))
        .collect()
}

/// The rows a frame of `w` by `h` leaves over the panel.
pub(super) fn over(hall: &Hall, w: usize, h: usize, unit: usize) -> usize {
    let bar = viewport(h).unwrap_or(h);
    if !narrow(w, h) {
        return bar;
    }
    let of = |hero| lines(hero, &hall.hints, w, h, unit).len();
    let most = hall.heroes.iter().map(of).max().unwrap_or(0) as i32;
    let need = most * LINE * inside(w, unit).1 + 9 * unit as i32;
    // The picture keeps more than half.
    h - (need as usize).min(h * 2 / 5)
}

pub(super) fn draw(p: &mut Pen, y0: i32, hero: &HallHero, hints: &[String]) {
    let (u, w, h) = (p.unit as i32, p.c.width as i32, p.c.height as i32);
    stone(p, y0);
    let end = trim::END * u;
    trim::edged(p, end, y0 + 2 * u, w - 2 * end, h - y0 - 3 * u);
    let lines = lines(hero, hints, p.c.width, p.c.height, p.unit);
    let cols = lines.iter().map(|l| l.0.chars().count()).max().unwrap_or(1);
    let room = (w - 2 * end - 6 * u) / (8 * cols.max(1) as i32);
    let high = (h - y0 - 7 * u) / (LINE * lines.len().max(1) as i32);
    let mut s = room.min(high).clamp(1, u);
    if narrow(p.c.width, p.c.height) {
        // One size for all heroes.
        s = s.min(inside(p.c.width, p.unit).1);
    }
    let top = y0 + 2 * u + (h - y0 - 3 * u - lines.len() as i32 * LINE * s + 2 * s) / 2;
    for (i, (text, ink)) in lines.into_iter().enumerate() {
        let x = (w - text.chars().count() as i32 * 8 * s) / 2;
        let ink = p.a.c16[ink as usize];
        p.text_at(x, top + i as i32 * LINE * s, s, &text, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_break_at_words() {
        assert_eq!(broken("St:18 Dx:9 Co:7", 10), ["St:18 Dx:9", "Co:7"]);
        assert_eq!(broken("a  b", 9), ["a b"]);
        assert_eq!(broken("longest a", 4), ["longest", "a"]);
        assert!(broken("", 9).is_empty());
    }
}
