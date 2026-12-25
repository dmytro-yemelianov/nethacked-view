//! The hero's foot as it kicks: the leg from the lower right, the sole ahead
//! and the toes up.
//!
//! It is a picture of the hands' kind (`fist.rs`): the bare foot of the
//! hero's race and sex, or a shoe with the bare leg above it.

use crate::fist::{self, Whose};
use crate::hands;
use crate::palette::{KEY, RAMP_FLESH};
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

/// How much of the grid the ankle is above the frame's foot when the leg is
/// out, and how much the whole of the foot is.
const ANKLE: i32 = 23;
const FOOT: i32 = 62;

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

impl Shoe {
    /// Its picture, and how far down the leg from the ankle it ends, in
    /// squares of the grid; the leg is bare from there.
    fn picture(self) -> Option<(&'static [u8], i32)> {
        match self {
            Shoe::Bare => None,
            Shoe::Low => Some((include_bytes!("../hands/shoe.hand"), 4)),
            Shoe::High => Some((include_bytes!("../hands/boot.hand"), 44)),
            Shoe::Steel => Some((include_bytes!("../hands/steel-boot.hand"), 60)),
        }
    }
}

/// Draws the leg as far out as it is, over everything of the picture.
pub(crate) fn draw(c: &mut Canvas, kick: &Kick, unit: Option<usize>, whose: Whose) {
    let cell = hands::cell(c.height, unit);
    let shown = (kick.out.clamp(0.0, 1.0) * FOOT as f32) as i32;
    if shown == 0 {
        return;
    }
    // In from the right, and up.
    let left = FOOT - shown;
    let at = (
        c.width as i32 / 2 + (left * 2 / 3 + 4) * cell,
        c.height as i32 + (left - ANKLE) * cell,
    );
    let (side, leg) = (64 * cell, fist::foot(whose));
    let Some((shoe, ends)) = shoe(kick.boots.as_ref()).picture() else {
        return fist::draw(c, leg, at, side, whose.ramp(), false);
    };
    let mut pixels = vec![KEY; c.width * c.height];
    let mut under = Canvas {
        pixels: &mut pixels,
        ..*c
    };
    fist::draw(&mut under, leg, at, side, whose.ramp(), false);
    for (i, &v) in pixels.iter().enumerate() {
        let (x, y) = ((i % c.width) as i32 - at.0, (i / c.width) as i32 - at.1);
        // The leg goes down to the right, 4 along and 3 down.
        if v != KEY && x * 4 + y * 3 > ends * cell * 5 {
            c.pixels[i] = v;
        }
    }
    fist::draw(c, shoe, at, side, RAMP_FLESH, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{RAMP_BROWN, RAMP_GRAY, RAMP_MOSS, RAMP_SLATE};
    use nethacked_scene::RACES;

    fn drawn(out: f32, boots: Option<&str>, race: &str) -> Vec<u8> {
        let mut px = vec![KEY; 320 * 200];
        let mut c = Canvas {
            width: 320,
            height: 200,
            pixels: &mut px,
        };
        let boots = boots.map(|b| Look::new(format!("obj:armor:{b}"), '[', 3));
        let face = Look::new(format!("hero:ranger:{race}"), '@', 15);
        draw(&mut c, &Kick { out, boots }, None, Whose::of(Some(&face)));
        px
    }

    fn of(px: &[u8], ramps: &[u8]) -> usize {
        px.iter()
            .filter(|&&v| v != KEY && ramps.contains(&(v / 16)))
            .count()
    }

    #[test]
    fn what_is_worn_makes_the_foot() {
        // An orc's skin is the only green there.
        let orc = |boots| drawn(1.0, boots, "orc");
        let steel = [RAMP_GRAY, RAMP_SLATE];
        let bare = orc(None);
        assert_eq!(
            of(&bare, &[RAMP_MOSS]),
            of(&bare, &(0..16).collect::<Vec<_>>())
        );
        assert!(of(&bare, &[RAMP_MOSS]) > 2000);
        let low = orc(Some("low boots"));
        assert!(of(&low, &[RAMP_MOSS]) > 300 && of(&low, &[RAMP_FLESH, RAMP_BROWN]) > 1000);
        // The leg shows above a high boot too, but less of it.
        let high = orc(Some("high boots"));
        assert!(of(&high, &[RAMP_MOSS]) * 2 < of(&low, &[RAMP_MOSS]));
        assert!(of(&high, &[RAMP_FLESH, RAMP_BROWN]) > 2000);
        assert!(of(&orc(Some("iron shoes")), &steel) > 1500);
    }

    /// The bare foot is hidden in the shoe, whoever wears it.
    #[test]
    fn no_toe_sticks_out_of_a_shoe() {
        let above = |race| {
            let px = drawn(1.0, Some("low boots"), race);
            px[..320 * 140].to_vec()
        };
        for race in RACES {
            assert_eq!(above(race), above("human"), "{race}");
        }
    }

    #[test]
    fn it_comes_up_from_below_and_none_is_left() {
        let rows = |px: &[u8]| {
            px.chunks(320)
                .filter(|r| r.iter().any(|&v| v != KEY))
                .count()
        };
        assert_eq!(rows(&drawn(0.0, None, "human")), 0);
        let (half, full) = (
            rows(&drawn(0.5, None, "human")),
            rows(&drawn(1.0, None, "human")),
        );
        assert!(0 < half && half < full && full < 200, "{half} {full}");
    }
}
