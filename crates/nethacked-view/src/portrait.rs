//! The hero's portrait in the status bar, and what lost life does to it.
//!
//! One picture per hero is enough: the wounds are drawn here, over whatever
//! face the art has. Blood takes the red ramp at the shade of the pixel
//! under it, so the face's own light still shows through.

use crate::hud::Pen;
use crate::modal::picture;
use crate::palette::{KEY, RAMP_GRAY, RAMP_RED};
use crate::texture::{rnd, SIZE};
use nethacked_scene::{Look, LookKind};

/// How bad the hero looks: 0 whole, 1 to 3 for each quarter of life lost,
/// 4 dead.
fn wounds(hp: i32, max: i32) -> u8 {
    let (hp, max) = (hp as i64, max.max(1) as i64);
    match hp * 4 {
        _ if hp <= 0 => 4,
        q if q > max * 3 => 0,
        q if q > max * 2 => 1,
        q if q > max => 2,
        _ => 3,
    }
}

/// The blood, on the portrait's 64 x 64 grid: from which stage on, the left
/// end, the top, the width and the length of each run. The eyes are on
/// row 32 of every portrait (`art_proc::EYES`).
const BLOOD: [(u8, i32, i32, i32, i32); 8] = [
    // A cut cheek and a bleeding nose.
    (1, 37, 35, 4, 7),
    (1, 31, 38, 3, 5),
    // The temple, then the mouth.
    (2, 22, 26, 4, 19),
    (2, 30, 40, 5, 8),
    // The brow, the other temple, between the eyes, the chin.
    (3, 24, 24, 17, 4),
    (3, 39, 26, 4, 20),
    (3, 31, 27, 3, 13),
    (3, 28, 45, 9, 7),
];

/// True where blood covers (`u`, `v`). A run thins to a drip in its lower
/// half, and its side pixels are ragged.
fn bloody(stage: u8, u: i32, v: i32) -> bool {
    BLOOD.iter().any(|&(from, x, y, w, len)| {
        let thin = if v - y > len / 2 { w / 4 } else { 0 };
        let (l, r) = (x + thin, x + w - 1 - thin);
        let side = u == l || u == r || v == y;
        stage >= from
            && (y..y + len).contains(&v)
            && (l..=r).contains(&u)
            && (!side || rnd(u, v, 57) < 0.5)
    })
}

/// The portrait's pixel `c` at (`u`, `v`), wounded.
fn wounded(c: u8, stage: u8, u: i32, v: i32) -> u8 {
    let light = c % 16;
    if stage > 0 && bloody(stage, u, v) {
        return RAMP_RED * 16 + (light / 2 + 3).min(10);
    }
    if stage == 4 {
        return RAMP_GRAY * 16 + light * 3 / 4;
    }
    c
}

/// The first row of the picture the panel shows: the eyes come out in the
/// panel's middle.
const TOP: i32 = 12;

/// Draws the face in the panel `w` by `h` at (`x`, `y`). `hp` is the life
/// and its most; without it the face is whole.
///
/// A hero's portrait is shown at two of its pixels to a unit, so 640 x 400
/// shows it one to one, cut to the panel round the face. Any other look (a
/// polymorphed hero, a hero with no art) is a whole small picture.
pub(crate) fn draw(p: &mut Pen, face: &Look, hp: Option<(i32, i32)>, at: (i32, i32, i32, i32)) {
    let (x, y, w, h) = at;
    let own = matches!(face.kind(), Some(LookKind::Hero { .. }));
    let a = p.a;
    let Some(tex) = a.art_for(face).filter(|_| own) else {
        return picture(p, face, x + (w - h) / 2, y, h);
    };
    let stage = hp.map_or(0, |(hp, max)| wounds(hp, max));
    let (unit, last) = (p.unit as i32, SIZE as i32 - 1);
    for yy in 0..h {
        let v = (TOP + 2 * yy / unit).min(last);
        for xx in 0..w {
            let u = SIZE as i32 / 2 + (2 * xx + 1 - w).div_euclid(unit);
            let c = tex.at(u.clamp(0, last), v);
            if c != KEY {
                p.rect(x + xx, y + yy, 1, 1, wounded(c, stage, u, v));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_quarter_of_life_lost_shows() {
        let at = |hp| wounds(hp, 20);
        assert_eq!([20, 16].map(at), [0, 0]);
        assert_eq!([15, 11].map(at), [1, 1]);
        assert_eq!([10, 6].map(at), [2, 2]);
        assert_eq!([5, 1].map(at), [3, 3]);
        assert_eq!([0, -3].map(at), [4, 4]);
        assert_eq!(wounds(1, 0), 0, "no division, no panic");
        assert_eq!(wounds(i32::MAX, i32::MAX), 0);
    }

    #[test]
    fn blood_only_grows_and_the_dead_are_grey() {
        let count = |stage| {
            let n = SIZE as i32 * SIZE as i32;
            (0..n).filter(|i| bloody(stage, i % 64, i / 64)).count()
        };
        assert_eq!(count(0), 0);
        assert!(count(1) > 0 && count(1) < count(2) && count(2) < count(3));
        assert!(count(3) < 64 * 64 / 5, "the face stays readable");
        assert_eq!(wounded(200, 0, 38, 37), 200);
        assert_eq!(wounded(200, 4, 0, 0) / 16, RAMP_GRAY);
        assert_eq!(wounded(200, 1, 38, 37) / 16, RAMP_RED);
    }
}
