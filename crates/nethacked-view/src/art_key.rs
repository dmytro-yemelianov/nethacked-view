//! The last trace of a sprite's magenta backdrop: pockets of it between the
//! legs, and its shadow under the feet, which the key by distance misses.

const N4: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
/// Pockets smaller than this are left: a glint, not a backdrop.
const POCKET: usize = 3;
/// The same for a creature that is purple itself.
const POCKET_OF_PURPLE: usize = 12;
/// A creature with more than this of the shadow's colour is purple itself.
const PURPLE: f32 = 0.08;
/// Rows a creature sinks when its shadow is gone; one that hung higher flies.
const SINK: usize = 4;

/// Hue, saturation and value, each 0 to 1.
fn hsv(c: [u8; 3]) -> (f32, f32, f32) {
    let [r, g, b] = c.map(|v| v as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    if d == 0.0 {
        return (0.0, 0.0, max);
    }
    let h = match max {
        m if m == r => (g - b) / d,
        m if m == g => (b - r) / d + 2.0,
        _ => (r - g) / d + 4.0,
    };
    ((h / 6.0).rem_euclid(1.0), d / max, max)
}

/// The backdrop as it was painted.
fn is_backdrop(c: [u8; 3]) -> bool {
    let (h, s, v) = hsv(c);
    h > 0.87 && h < 0.965 && s > 0.7 && v > 0.62
}

/// The backdrop in shadow.
fn is_shade(c: [u8; 3]) -> bool {
    let (h, s, v) = hsv(c);
    let tint = c[0] >= c[1].saturating_add(26) && c[2] >= c[1].saturating_add(16);
    tint && h > 0.77 && h < 0.935 && s > 0.42 && v <= 0.62
}

struct Sprite<'a> {
    size: i32,
    px: &'a mut [u8],
}

impl Sprite<'_> {
    fn at(&self, i: usize) -> Option<[u8; 3]> {
        let p = &self.px[i * 4..i * 4 + 4];
        (p[3] >= 128).then_some([p[0], p[1], p[2]])
    }

    /// The four squares beside `i`; `None` is off the picture.
    fn beside(&self, i: usize) -> [Option<usize>; 4] {
        let (x, y) = (i as i32 % self.size, i as i32 / self.size);
        N4.map(|(dx, dy)| {
            let (x, y) = (x + dx, y + dy);
            let on = (0..self.size).contains(&x) && (0..self.size).contains(&y);
            on.then_some((y * self.size + x) as usize)
        })
    }

    /// `from` and all that touches it through pixels that are `like` it.
    fn spread(&self, from: Vec<usize>, like: fn([u8; 3]) -> bool) -> Vec<usize> {
        let mut seen = vec![false; self.px.len() / 4];
        from.iter().for_each(|&i| seen[i] = true);
        let mut all = from;
        let mut next = 0;
        while let Some(&i) = all.get(next) {
            next += 1;
            for j in self.beside(i).into_iter().flatten() {
                if !seen[j] && self.at(j).is_some_and(like) {
                    seen[j] = true;
                    all.push(j);
                }
            }
        }
        all
    }

    fn clear(&mut self, all: &[usize]) {
        all.iter().for_each(|&i| self.px[i * 4..i * 4 + 4].fill(0));
    }

    /// Its lowest row, counted from the top.
    fn foot(&self) -> Option<usize> {
        let last = (0..self.px.len() / 4).rev().find(|&i| self.at(i).is_some());
        last.map(|i| i / self.size as usize)
    }

    /// Stands the figure on the row `foot` again.
    fn settle(&mut self, foot: Option<usize>) {
        let (Some(was), Some(now)) = (foot, self.foot()) else {
            return;
        };
        if (1..=SINK).contains(&(was - now)) {
            let shift = (was - now) * self.size as usize * 4;
            let end = self.px.len() - shift;
            self.px.copy_within(..end, shift);
            self.px[..shift].fill(0);
        }
    }

    /// How much of the figure above its feet has the backdrop's colours.
    fn purple(&self) -> f32 {
        let solid: Vec<usize> = (0..self.px.len() / 4)
            .filter(|&i| self.at(i).is_some())
            .collect();
        let (Some(first), Some(last)) = (solid.first(), solid.last()) else {
            return 0.0;
        };
        let size = self.size as usize;
        let (top, foot) = (first / size, last / size);
        let feet = top + (foot - top) * 3 / 4;
        let body: Vec<[u8; 3]> = (solid.iter().filter(|&&i| i / size < feet))
            .filter_map(|&i| self.at(i))
            .collect();
        let own = body.iter().filter(|c| is_shade(**c)).count();
        own as f32 / body.len().max(1) as f32
    }
}

/// Clears what is left of the magenta backdrop from a square sprite. A purple
/// creature keeps its own colour: it loses only the large pockets.
pub fn clear_backdrop(size: u32, rgba: &mut [u8]) {
    let mut s = Sprite {
        size: size as i32,
        px: rgba,
    };
    let foot = s.foot();
    let purple = s.purple() > PURPLE;
    let least = if purple { POCKET_OF_PURPLE } else { POCKET };
    let count = s.px.len() / 4;
    let mut done = vec![false; count];
    for i in 0..count {
        if done[i] || !s.at(i).is_some_and(is_backdrop) {
            continue;
        }
        let pocket = s.spread(vec![i], is_backdrop);
        pocket.iter().for_each(|&j| done[j] = true);
        if pocket.len() >= least {
            s.clear(&pocket);
        }
    }
    if purple {
        return;
    }
    let open = |j: Option<usize>| j.is_none_or(|j| s.at(j).is_none());
    let rim = (0..count)
        .filter(|&i| s.at(i).is_some_and(is_shade) && s.beside(i).into_iter().any(open))
        .collect();
    let shade = s.spread(rim, is_shade);
    s.clear(&shade);
    s.settle(foot);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PINK: [u8; 4] = [230, 20, 110, 255];
    const SHADE: [u8; 4] = [90, 10, 70, 255];
    const FUR: [u8; 4] = [110, 70, 30, 255];

    /// A figure of `body` 16 squares high on a shadow, with a pocket.
    fn figure(body: [u8; 4]) -> Vec<u8> {
        let mut px = vec![0u8; 20 * 20 * 4];
        let mut put = |x: usize, y: usize, c: [u8; 4]| {
            px[(y * 20 + x) * 4..][..4].copy_from_slice(&c);
        };
        for y in 0..18 {
            (5..15).for_each(|x| put(x, y, body));
        }
        for y in 12..16 {
            (8..12).for_each(|x| put(x, y, PINK));
        }
        for y in 18..20 {
            (2..18).for_each(|x| put(x, y, SHADE));
        }
        px
    }

    fn count(px: &[u8], c: [u8; 4]) -> usize {
        px.chunks_exact(4).filter(|p| *p == c).count()
    }

    #[test]
    fn the_pocket_and_the_shadow_go_and_the_figure_stays() {
        let mut px = figure(FUR);
        let fur = count(&px, FUR);
        clear_backdrop(20, &mut px);
        assert_eq!((count(&px, PINK), count(&px, SHADE)), (0, 0));
        assert_eq!(count(&px, FUR), fur);
        // it stands on the bottom row again
        assert_eq!(px[(19 * 20 + 5) * 4..][..4], FUR);
    }

    #[test]
    fn a_purple_creature_loses_only_the_pocket() {
        let mut px = figure(SHADE);
        let own = count(&px, SHADE);
        clear_backdrop(20, &mut px);
        assert_eq!((count(&px, PINK), count(&px, SHADE)), (0, own));
    }

    #[test]
    fn black_and_red_are_not_the_backdrop() {
        for c in [[12, 4, 9], [200, 20, 25], [60, 20, 24], [20, 20, 30]] {
            assert!(!is_backdrop(c) && !is_shade(c), "{c:?}");
        }
    }
}
