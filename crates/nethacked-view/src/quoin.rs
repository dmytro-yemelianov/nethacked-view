//! Dressed stones on a cut corner: a column of smooth blocks, so that the
//! corner and the way past it stand out from the wall. They take the wall's
//! own stone, whatever its texture is.

use crate::texture::{rnd, Texture, SIZE};

/// A block's height in texels.
const COURSE: i32 = 16;
/// The cut face's width in texels.
const WIDE: i32 = 32;

/// The stone of a wall: its commonest ramp, and that ramp's mean shade.
pub struct Stone {
    ramp: u8,
    shade: i32,
}

impl Stone {
    /// Looks at one texel in 64: it is asked for each column of a corner.
    pub fn of(wall: &Texture) -> Stone {
        let mut ramps = [(0i32, 0i32); 16];
        for i in 0..64 {
            let p = wall.at((i % 8) * 8 + 3, (i / 8) * 8 + 5 - (i % 3));
            let r = &mut ramps[(p >> 4) as usize];
            *r = (r.0 + 1, r.1 + (p & 15) as i32);
        }
        let ramp = (0..16).max_by_key(|&i| ramps[i].0).unwrap_or(0);
        let (n, sum) = ramps[ramp];
        Stone {
            ramp: ramp as u8,
            shade: sum / n.max(1),
        }
    }

    /// The texel at (`u`, `v`) of the face.
    pub fn at(&self, u: i32, v: i32) -> u8 {
        let (row, y) = (v.div_euclid(COURSE), v.rem_euclid(COURSE));
        let u = u.clamp(0, WIDE);
        // Every other course is of two stones.
        let half = if row % 2 == 0 { WIDE + 1 } else { WIDE / 2 };
        let x = u % half;
        let end = half.min(WIDE);
        let shade = if y == COURSE - 1 || x == end - 1 {
            self.shade - 5
        } else if y == 0 || x == 0 {
            self.shade + 4
        } else {
            let worn = rnd(u, v % SIZE as i32, 91);
            self.shade + 2 - (worn < 0.12) as i32
        };
        self.ramp * 16 + shade.clamp(1, 14) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stones_are_of_the_walls_own_colour() {
        let wall = Texture::from_fn(false, |u, _| if u < 20 { 5 * 16 + 3 } else { 8 * 16 + 7 });
        let stone = Stone::of(&wall);
        assert_eq!((stone.ramp, stone.shade), (8, 7));
        for v in -3..70 {
            assert!((0..40).all(|u| stone.at(u, v) / 16 == 8));
        }
        assert!(stone.at(5, 0) > stone.at(5, 5) && stone.at(5, 15) < stone.at(5, 5));
    }
}
