//! A picture put into the palette as a sprite is painted: a few ramps, each
//! from dark to light, and not the nearest colour of each pixel on its own,
//! which makes one shadow brown here and red there.
//!
//! In the world all pictures have one grid, `DENSE` pixels to a square, so
//! that an apple is a few pixels and a pixel is as big as the next thing's.

use crate::palette::{luma, KEY, RAMP_BLUE, RAMP_GREEN, RAMP_LAVA, RAMP_MAGENTA, RAMP_WATER};
use crate::texture::{Texture, World, SIZE};

const N: i32 = SIZE as i32;
/// Half as fine again as the walls: a jackal's face is to be known.
const DENSE: f32 = 96.0;
/// Of so few colours is a tile, drawn by hand: they are kept.
const TILE_COLOURS: usize = 40;
/// Darker than this a pixel has no hue of its own.
const HUELESS: f32 = 26.0;
/// A ramp of a smaller part of the picture gives way to one like it.
const PART: f32 = 0.05;
/// How far two hues are and still are alike.
const ALIKE: f32 = 0.55;
/// How much further from the middle the light and the dark are put.
const CONTRAST: f32 = 1.2;

type Rgb = [f32; 3];

/// The ramps a picture may have: those that flow are not for it.
fn ramps() -> impl Iterator<Item = u8> {
    (0..16).filter(|r| *r != RAMP_LAVA && *r != RAMP_WATER)
}

/// A colour's hue: itself at a luma of 1.
fn hue(c: Rgb) -> Rgb {
    let l = luma(c).max(1.0);
    c.map(|v| v / l)
}

/// A dull green or olive, and not a yellow.
fn green([r, g, b]: Rgb) -> bool {
    g > r * 0.96 && g > b && b > g * 0.35
}

fn violet([r, g, b]: Rgb) -> bool {
    b > r * 0.96 && r > g * 1.05
}

/// The hue a painter takes for it. A dull green is nearer to sand or to grey
/// than to any green there is, and a dull violet to slate; but a green mold is
/// not a brown one. So these two are taken for twice as strong.
fn meant(c: Rgb) -> Rgb {
    let own = hue(c);
    if green(c) || violet(c) {
        own.map(|v| (2.0 * v - 1.0).max(0.0))
    } else {
        own
    }
}

/// Whether a ramp may paint the colour: no dull green is painted with a warm
/// one or the brightest green, and no dull violet with pink or blue.
fn suits(c: Rgb, ramp: u8, h: Rgb) -> bool {
    if green(c) {
        h[0] <= h[1] && ramp != RAMP_GREEN
    } else if violet(c) {
        ramp != RAMP_MAGENTA && ramp != RAMP_BLUE
    } else {
        true
    }
}

fn far(a: Rgb, b: Rgb) -> f32 {
    (0..3).map(|k| (a[k] - b[k]) * (a[k] - b[k])).sum()
}

fn at(rgba: &[u8], i: usize) -> Rgb {
    [0, 1, 2].map(|k| rgba[i * 4 + k] as f32)
}

/// Clears what is left of the magenta ground: what is tinted with it and
/// touches the clear. A picture that is purple itself is left alone.
fn cleared(rgba: &[u8]) -> Vec<bool> {
    let mut there: Vec<bool> = rgba.chunks_exact(4).map(|p| p[3] >= 128).collect();
    let tinted = |i: usize| {
        let [r, g, b] = at(rgba, i);
        // red skin has little blue
        r.min(b) - g > 24.0 && b > r * 0.55
    };
    let all = there.iter().filter(|t| **t).count();
    let pink = (0..there.len()).filter(|i| there[*i] && tinted(*i)).count();
    if pink * 6 > all {
        return there;
    }
    let mut edge: Vec<usize> = (0..there.len()).filter(|i| !there[*i]).collect();
    while let Some(i) = edge.pop() {
        for j in around(i, 1) {
            if there[j] && tinted(j) {
                there[j] = false;
                edge.push(j);
            }
        }
    }
    there
}

/// The pixels no further than `r` from one, and itself.
fn around(i: usize, r: i32) -> impl Iterator<Item = usize> {
    let (x, y) = (i as i32 % N, i as i32 / N);
    (-r..=r)
        .flat_map(move |dy| (-r..=r).map(move |dx| (x + dx, y + dy)))
        .filter(|(x, y)| (0..N).contains(x) && (0..N).contains(y))
        .map(|(x, y)| (y * N + x) as usize)
}

/// The most of `votes`, a weight for each ramp.
fn most(votes: &[f32; 16]) -> Option<u8> {
    let best = (0..16u8).max_by(|a, b| votes[*a as usize].total_cmp(&votes[*b as usize]))?;
    (votes[best as usize] > 0.0).then_some(best)
}

/// The picture of 64 × 64 pixels in the palette, each part in one ramp.
pub fn painted(pal: &[[u8; 3]; 256], rgba: &[u8]) -> Vec<u8> {
    let there = cleared(rgba);
    // The last shade of the last ramp is the key and no colour.
    let full = |r: u8| pal[r as usize * 16 + 14].map(|v| v as f32 * 1.08);
    let hues: Vec<(u8, Rgb)> = ramps().map(|r| (r, hue(full(r)))).collect();
    let nearest = |c: Rgb, of: &dyn Fn(u8) -> bool| {
        let own = meant(c);
        hues.iter()
            .filter(|(r, h)| of(*r) && suits(c, *r, *h))
            .min_by(|a, b| far(a.1, own).total_cmp(&far(b.1, own)))
            .map_or(0, |(r, _)| *r)
    };
    let mut own: Vec<Option<u8>> = (0..there.len())
        .map(|i| {
            let c = at(rgba, i);
            (there[i] && luma(c) >= HUELESS).then(|| nearest(c, &|_| true))
        })
        .collect();
    // the few ramps it keeps
    let all = own.iter().flatten().count().max(1) as f32;
    let share = |r: u8| own.iter().flatten().filter(|v| **v == r).count() as f32 / all;
    let kept: Vec<u8> = ramps().filter(|r| share(*r) >= PART).collect();
    for (i, ramp) in own.iter_mut().enumerate() {
        let Some(r) = ramp.filter(|r| !kept.contains(r)) else {
            continue;
        };
        let to = nearest(at(rgba, i), &|r| kept.contains(&r));
        if kept.contains(&to) && far(hue(full(to)), hue(full(r))) < ALIKE {
            *ramp = Some(to);
        }
    }
    let smooth = |i: usize| {
        let mut votes = [0.0; 16];
        for j in around(i, 2) {
            if let Some(r) = own[j] {
                votes[r as usize] += if j == i { 5.0 } else { 1.0 };
            }
        }
        most(&votes)
    };
    (0..there.len())
        .map(|i| {
            if !there[i] {
                return KEY;
            }
            let ramp = smooth(i).unwrap_or(0);
            let l = luma(at(rgba, i));
            let l = (l + (l - 80.0) * (CONTRAST - 1.0)).max(0.0);
            (ramp * 16 + shade(l / luma(full(ramp)))).min(KEY - 1)
        })
        .collect()
}

/// The shade of a ramp for this part of its brightest; every second one, as
/// the patches of a sprite are flat.
fn shade(part: f32) -> u8 {
    let s = nethacked_scene::trig::powf(part.clamp(0.0, 1.0), 0.87) * 15.0;
    ((s / 2.0) as u8 * 2 + 1).min(15)
}

/// The picture at a grid of `n`: the ramp most of a square has, its middle
/// shade, and a dark edge below and on the right.
fn shrunk(px: &[u8], n: usize) -> Vec<u8> {
    let span = |k: usize| (k * SIZE / n)..((k + 1) * SIZE).div_ceil(n);
    let square = |x: usize, y: usize| {
        let (mut votes, mut sums, mut clear, mut all) = ([0.0; 16], [0.0; 16], 0, 0);
        for v in span(y) {
            for u in span(x) {
                let p = px[v * SIZE + u];
                all += 1;
                if p == KEY {
                    clear += 1;
                } else {
                    votes[(p >> 4) as usize] += 1.0;
                    sums[(p >> 4) as usize] += (p & 15) as f32;
                }
            }
        }
        match most(&votes) {
            Some(r) if clear * 2 <= all => {
                let s = sums[r as usize] / votes[r as usize];
                r * 16 + (s + 0.5) as u8
            }
            _ => KEY,
        }
    };
    let out: Vec<u8> = (0..n * n).map(|i| square(i % n, i / n)).collect();
    let open = |x: usize, y: usize| x >= n || y >= n || out[y * n + x] == KEY;
    (0..n * n)
        .map(|i| {
            let (x, y, p) = (i % n, i / n, out[i]);
            if p == KEY || !(open(x + 1, y) || open(x, y + 1)) {
                return p;
            }
            p & 0xF0 | (p & 15).saturating_sub(4).max(1)
        })
        .collect()
}

/// How many pixels a picture `size` squares big has a side.
pub fn grid(size: f32) -> usize {
    ((size * DENSE + 0.5) as usize).clamp(8, SIZE)
}

/// A thing's or a creature's picture, `size` squares big in the world, and
/// `near` as it is by the nearest colours. `rgba` is so many pixels wide.
pub fn sprite(
    pal: &[[u8; 3]; 256],
    (width, rgba): (u32, &[u8]),
    near: Texture,
    size: f32,
) -> Texture {
    let (w, h) = (width as usize, rgba.len() / 4 / width as usize);
    let square: Vec<u8> = (0..SIZE * SIZE)
        .flat_map(|i| {
            let from = (i / SIZE * h / SIZE * w + i % SIZE * w / SIZE) * 4;
            rgba[from..from + 4].iter().copied()
        })
        .collect();
    let rgba = &square[..];
    let mut colours: Vec<&[u8]> = rgba.chunks_exact(4).filter(|p| p[3] >= 128).collect();
    colours.sort_unstable();
    colours.dedup();
    let px = if colours.len() > TILE_COLOURS {
        painted(pal, rgba)
    } else {
        near.px
    };
    let n = grid(size);
    let small = shrunk(&px, n);
    Texture {
        world: Some(World {
            n,
            top: small.iter().position(|p| *p != KEY).unwrap_or(0) / n,
            px: small,
        }),
        px,
        cycle: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dull_green_is_painted_green_and_a_grey_is_not() {
        let pal = crate::palette::palette();
        let ramp = |c: [u8; 3]| {
            let rgba: Vec<u8> = (0..SIZE * SIZE)
                .flat_map(|_| [c[0], c[1], c[2], 255])
                .collect();
            painted(&pal, &rgba)[SIZE * 32 + 32] >> 4
        };
        for dull in [[95, 100, 60], [90, 100, 80], [70, 80, 50], [110, 108, 65]] {
            assert_eq!(ramp(dull), crate::palette::RAMP_MOSS, "{dull:?}");
        }
        assert_eq!(ramp([100, 102, 99]), crate::palette::RAMP_GRAY);
        assert_eq!(ramp([190, 165, 125]), crate::palette::RAMP_TAN);
        assert_eq!(ramp([240, 235, 60]), crate::palette::RAMP_YELLOW);
        assert_eq!(ramp([75, 55, 130]), crate::palette::RAMP_PURPLE);
    }
    use crate::palette::{nearest, palette};

    /// A ball of one brown, lit from above, on clear ground.
    fn ball() -> Vec<u8> {
        (0..N * N)
            .flat_map(|i| {
                let (x, y) = (i % N - 32, i / N - 32);
                let l = (90 - 2 * y + (x * 7 + y * 3) % 5) as f32 / 150.0;
                let there = x * x + y * y < 900;
                let c = [200.0, 130.0, 60.0].map(|v| (v * l) as u8);
                [c[0], c[1], c[2], if there { 255 } else { 0 }]
            })
            .collect()
    }

    fn made(rgba: &[u8], size: f32) -> Texture {
        let pal = palette();
        let near = |p: &[u8]| nearest(&pal, [0, 1, 2].map(|k| p[k] as f32));
        let px = rgba.chunks_exact(4).map(near).collect();
        let near = Texture {
            px,
            cycle: false,
            world: None,
        };
        sprite(&pal, (64, rgba), near, size)
    }

    #[test]
    fn one_material_is_one_ramp() {
        let t = made(&ball(), 1.0);
        let ramps: Vec<u8> = ramps()
            .filter(|r| t.px.iter().any(|p| *p != KEY && p >> 4 == *r))
            .collect();
        assert_eq!(ramps.len(), 1, "{ramps:?}");
    }

    /// And not smaller ones.
    #[test]
    fn a_small_thing_has_fewer_pixels() {
        for (size, n) in [(0.25, 24), (0.5, 48), (1.0, 64)] {
            let World { n: side, px, .. } = made(&ball(), size).world.unwrap();
            assert_eq!((side, px.len()), (n, n * n));
            assert!(px.iter().any(|p| *p != KEY));
        }
    }

    /// The ground's tint goes from the edge; red skin and purple things stay.
    #[test]
    fn only_the_grounds_tint_goes() {
        let with = |c: [u8; 3], part: usize| {
            let mut b = ball();
            let there: Vec<usize> = (0..b.len() / 4).filter(|i| b[i * 4 + 3] > 0).collect();
            for i in there.iter().take(there.len() / part) {
                b[i * 4..i * 4 + 3].copy_from_slice(&c);
            }
            let left = cleared(&b).iter().filter(|t| **t).count();
            there.len() - left
        };
        assert!(with([150, 20, 130], 20) > 0);
        assert_eq!(with([170, 10, 40], 20), 0);
        assert_eq!(with([90, 20, 120], 1), 0);
    }
}
