//! What the game says, on a parchment scroll at the picture's top.

use crate::bar::viewport;
use crate::compass;
use crate::hud::Pen;
use crate::palette::*;
use crate::sheet::{wrapped, LINE};
use crate::texture::hash;

/// The first unit under a page's own buttons.
const TOP: i32 = 14;
/// A roll's width and how far it stands out over the paper, in units.
const ROLL: i32 = 7;
const OUT: i32 = 2;
/// The paper's margin around the words, in units.
const PAD: i32 = 3;

const fn ink(ramp: u8, shade: u8) -> u8 {
    ramp * 16 + shade
}

/// The paper: tan with darker fibres, darker still at its worn edges.
fn paper(p: &mut Pen, x: i32, y: i32, w: i32, h: i32) {
    let u = p.unit as i32;
    for yy in 0..h {
        for xx in 0..w {
            let (cx, cy) = (xx / u, yy / u);
            let edge = yy.min(h - 1 - yy) / u;
            let fibre = hash(cx / 3, cy, 21) % 7 == 0;
            // A bite out of the edge here and there.
            if edge == 0 && hash(cx / 2, (yy > h / 2) as i32, 22) % 5 == 0 {
                continue;
            }
            let shade = match edge {
                0 => 8,
                1 => 11,
                _ => 13,
            } - fibre as u8;
            p.rect(x + xx, y + yy, 1, 1, ink(RAMP_TAN, shade));
        }
    }
}

/// A roll of the paper at the scroll's side, on its rod.
fn roll(p: &mut Pen, x: i32, y: i32, h: i32) {
    let u = p.unit as i32;
    const ROUND: [u8; ROLL as usize] = [5, 9, 12, 14, 12, 8, 4];
    p.rect(x + 2 * u, y - 2 * u, 3 * u, h + 4 * u, ink(RAMP_BROWN, 4));
    p.rect(x + 3 * u, y - 2 * u, u, h + 4 * u, ink(RAMP_BROWN, 9));
    for (i, shade) in ROUND.into_iter().enumerate() {
        p.rect(x + i as i32 * u, y, u, h, ink(RAMP_TAN, shade));
    }
    p.rect(x, y, ROLL * u, u, ink(RAMP_TAN, 4));
    p.rect(x, y + h - u, ROLL * u, u, ink(RAMP_TAN, 4));
}

/// The words on a scroll: in the middle of the picture, but clear of the
/// quarter at the right where a map may be, and under the compass when
/// there is one (`dial`).
pub(crate) fn say(p: &mut Pen, text: &str, dial: bool) {
    let u = p.unit as i32;
    let s = (u * 3 / 4).max(1);
    let width = p.c.width as i32;
    let right = width * 3 / 4;
    let around = 2 * (ROLL + PAD) * u;
    let cols = ((right - 2 * u - around) / (8 * s)).max(8);
    let mut lines = wrapped(text, cols as usize);
    let high = (LINE + 1) * s;
    let top = (if dial { compass::UNDER } else { TOP } + OUT + 2) * u;
    // What does not fit over the bar is left off, and three dots say so.
    let floor = viewport(p.c.height).unwrap_or(p.c.height) as i32;
    let room = ((floor - top - (2 * PAD + OUT + 2) * u) / high).max(1) as usize;
    if lines.len() > room {
        lines.truncate(room);
        let last = &mut lines[room - 1];
        while last.chars().count() + 3 > cols as usize {
            last.pop();
        }
        last.push_str("...");
    }
    let long = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
    let wide = long * 8 * s + around;
    let x = ((width - wide) / 2).min(right - wide).max(0);
    let h = lines.len() as i32 * high + 2 * PAD * u;
    paper(p, x + 4 * u, top, wide - 8 * u, h);
    roll(p, x, top - OUT * u, h + 2 * OUT * u);
    roll(p, x + wide - ROLL * u, top - OUT * u, h + 2 * OUT * u);
    for (i, line) in lines.iter().enumerate() {
        let n = line.chars().count() as i32 * 8 * s;
        let at = x + (wide - n) / 2;
        let y = top + PAD * u + i as i32 * high + s;
        p.text_at(at, y, s, line, ink(RAMP_BROWN, 2));
    }
}
