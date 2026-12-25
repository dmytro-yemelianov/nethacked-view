//! The hero's foot as it kicks: the leg from the lower right, the sole ahead
//! and the toes up.
//!
//! It is of the hands' grid and the hands' ramps, and worked out a square
//! of the grid at a time, so it needs no picture.

use crate::hands::{self, ink, rect, Style};
use crate::palette::{RAMP_BROWN, RAMP_GRAY};
use crate::render::Canvas;
use nethacked_scene::Look;

/// A kick under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Kick {
    /// How far the leg is out, 0 to 1.
    pub out: f32,
    /// What the hero wears on the feet; `None` is a bare foot.
    pub boots: Option<Look>,
}

/// The rows of the grid that show when the leg is out.
const ROWS: i32 = 47;
/// The outline, as (row, column) corners: the sole and the calf's underside
/// on the left, the instep and the shin on the right.
const LEFT: [(i32, i32); 9] = [
    (0, -4),
    (1, -6),
    (3, -8),
    (12, -9),
    (27, -10),
    (30, -9),
    (33, -4),
    (37, 3),
    (60, 24),
];
const RIGHT: [(i32, i32); 8] = [
    (0, 2),
    (1, 4),
    (3, 6),
    (8, 8),
    (14, 8),
    (18, 10),
    (22, 15),
    (60, 53),
];

/// Where an outline is at a row.
fn edge(line: &[(i32, i32)], y: i32) -> i32 {
    let next = line.iter().position(|c| c.0 > y).unwrap_or(line.len() - 1);
    let ((y0, x0), (y1, x1)) = (line[next.max(1) - 1], line[next.max(1)]);
    x0 + (x1 - x0) * (y - y0) / (y1 - y0)
}

/// How far up the leg a square is, from the ankle; none of the foot is.
fn up_leg(x: i32, y: i32) -> i32 {
    (x * 7 + (y - 22) * 7) / 10
}

/// What is on the foot.
#[derive(Copy, Clone, PartialEq)]
enum Shoe {
    Bare,
    /// Ends at the ankle, the leg above it bare.
    Low,
    High,
    Steel,
}

/// The shoe a look names: C's armor of the feet (objects.h, `ARM_BOOTS`) and
/// the names it goes by before it is known.
fn shoe(boots: Option<&Look>) -> Shoe {
    let Some(look) = boots else {
        return Shoe::Bare;
    };
    let has = |words: &[&str]| words.iter().any(|w| look.key.contains(w));
    if has(&["iron", "hard shoes", "kicking"]) {
        Shoe::Steel
    } else if has(&["low boots", "walking shoes"]) {
        Shoe::Low
    } else {
        Shoe::High
    }
}

/// The toes of a bare right foot: each one's left end, its width, and the
/// row it begins at.
const TOES: [(i32, i32, i32); 5] = [(-8, 5, 0), (-3, 3, 1), (0, 3, 2), (3, 3, 4), (6, 3, 6)];
const TOES_END: i32 = 9;

/// The letter of the hand's art (`hands::ink`) at a square of a bare foot's
/// toes; `x` is from the foot's middle.
fn toe(x: i32, y: i32) -> u8 {
    let Some(&(from, wide, top)) = TOES.iter().find(|t| (t.0..t.0 + t.1).contains(&x)) else {
        return b'.';
    };
    let edge = x == from || x == from + wide - 1;
    match y - top {
        i32::MIN..=-1 => b'.',
        0 => b'o',
        _ if x == from || x == 8 => b'o',
        1 | 2 if !edge => b'5',
        3 => b'2',
        _ => b'4',
    }
}

/// How the light falls across the foot, `part` eighths from the sole; the
/// leg's top is on the other side.
fn light(part: i32, leg: bool) -> u8 {
    let tones: [u8; 8] = if leg { *b"22334454" } else { *b"34554433" };
    tones[part.clamp(0, 7) as usize]
}

/// The letter at a square of the leg.
fn letter(shoe: Shoe, x: i32, y: i32) -> u8 {
    if shoe == Shoe::Bare && y < TOES_END {
        return toe(x, y);
    }
    let (l, r) = (edge(&LEFT, y), edge(&RIGHT, y));
    if !(l..=r).contains(&x) {
        return b'.';
    }
    let open = |y: i32| y < 0 || !(edge(&LEFT, y)..=edge(&RIGHT, y)).contains(&x);
    if x == l || x == r || open(y - 1) || open(y + 1) {
        return b'o';
    }
    let up = up_leg(x, y);
    let leg = up > 0 && y > 14;
    let shod = shoe != Shoe::Bare;
    // A thick sole with its tread, and a heel.
    if shod && y < 31 && x <= l + 3 {
        return match x - l {
            1 | 2 if y % 3 == 0 || (19..=21).contains(&y) => b'o',
            3 => b'o',
            _ => b'2',
        };
    }
    match shoe {
        Shoe::Low if up == 3 => b'o',
        // The toe cap's seam, the laces on the instep, the cuff.
        Shoe::Low | Shoe::High if !leg && y == 7 + (x - l) / 6 => b'2',
        Shoe::Low | Shoe::High if (9..=19).contains(&y) && x >= r - 4 => lace(r - x, y),
        Shoe::High if matches!(up, 17 | 21) => b'o',
        Shoe::High if (18..=20).contains(&up) => b'5',
        // Plates, each with its edge lit.
        Shoe::Steel if leg && up % 7 == 3 || !leg && y % 7 == 6 => b'o',
        Shoe::Steel if leg && up % 7 == 4 || !leg && y % 7 == 0 => b'5',
        // The ankle's bone.
        Shoe::Bare if (x, y) == (3, 25) || (x, y) == (4, 25) => b'5',
        Shoe::Bare if (x, y) == (3, 26) || (x, y) == (4, 26) => b'2',
        _ => light((x - l) * 8 / (r - l).max(1), leg),
    }
}

/// The laces across the tongue, `x` squares from its edge.
fn lace(x: i32, y: i32) -> u8 {
    match (y % 3, x) {
        (_, 4) => b'2',
        (0, _) => b'5',
        _ => b'2',
    }
}

/// The material at a square: a low shoe ends and skin begins.
fn style(shoe: Shoe, skin: u8, x: i32, y: i32) -> Style {
    let (ramp, base) = match shoe {
        Shoe::Steel => (RAMP_GRAY, 8),
        Shoe::Low if y > 14 && up_leg(x, y) > 3 => (skin, 9),
        Shoe::Low | Shoe::High => (RAMP_BROWN, 6),
        Shoe::Bare => (skin, 9),
    };
    Style { ramp, base }
}

/// Draws the leg as far out as it is, over everything of the picture.
pub fn draw(c: &mut Canvas, kick: &Kick, unit: Option<usize>, skin: u8) {
    let cell = hands::cell(c.height, unit);
    let shown = (kick.out.clamp(0.0, 1.0) * ROWS as f32) as i32;
    // In from the right, and up.
    let aside = (ROWS - shown) * 2 / 3;
    let (cx, top) = (c.width as i32 / 2, c.height as i32 - shown * cell);
    let shoe = shoe(kick.boots.as_ref());
    for y in 0..shown {
        for x in -12..=53 {
            if let Some(v) = ink(&style(shoe, skin, x, y), letter(shoe, x, y)) {
                let x = cx + (x + aside) * cell;
                rect(c, x, top + y * cell, cell, cell, v);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::RAMP_FLESH;

    fn drawn(out: f32, boots: Option<&str>) -> Vec<u8> {
        let mut px = vec![255u8; 320 * 200];
        let mut c = Canvas {
            width: 320,
            height: 200,
            pixels: &mut px,
        };
        let boots = boots.map(|b| Look::new(format!("obj:armor:{b}"), '[', 3));
        draw(&mut c, &Kick { out, boots }, None, RAMP_FLESH);
        px
    }

    fn of(px: &[u8], ramp: u8) -> usize {
        px.iter().filter(|&&v| v / 16 == ramp).count()
    }

    #[test]
    fn what_is_worn_makes_the_foot() {
        let bare = drawn(1.0, None);
        assert_eq!((of(&bare, RAMP_BROWN), of(&bare, RAMP_GRAY)), (0, 0));
        assert!(of(&bare, RAMP_FLESH) > 1000);
        let high = drawn(1.0, Some("high boots"));
        assert!(of(&high, RAMP_BROWN) > 1000 && of(&high, RAMP_FLESH) == 0);
        let low = drawn(1.0, Some("low boots"));
        assert!(of(&low, RAMP_BROWN) > 300 && of(&low, RAMP_FLESH) > 300);
        assert!(of(&drawn(1.0, Some("iron shoes")), RAMP_GRAY) > 1000);
    }

    #[test]
    fn it_comes_up_from_below_and_none_is_left() {
        let rows = |px: &[u8]| {
            px.chunks(320)
                .filter(|r| r.iter().any(|&v| v != 255))
                .count()
        };
        assert_eq!(rows(&drawn(0.0, None)), 0);
        let (half, full) = (rows(&drawn(0.5, None)), rows(&drawn(1.0, None)));
        assert!(0 < half && half < full && full < 200, "{half} {full}");
    }
}
