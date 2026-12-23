//! A game's own words over the picture: its messages, and a sheet with a
//! menu, a text or the list of keys. The game lays the lines out; the engine
//! draws them with its own font, on its own pixels.

use crate::assets::Assets;
use crate::bar::viewport;
use crate::compass;
use crate::hud::Pen;
use crate::modal::picture;
use crate::render::Canvas;
use crate::view::View;
use nethacked_scene::InvItem;

/// A line's height in glyph pixels: the glyph and the space under it.
const LINE: i32 = 10;
/// The letters a thing's picture takes before its line.
const PICTURE: usize = 3;

/// What a game shows over the picture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    /// The message line; empty for none.
    pub said: String,
    /// The sheet's lines, each a heading or not; empty for no sheet.
    pub sheet: Vec<(String, bool)>,
    /// The line the player is on, in a list to pick from. The list scrolls
    /// to it.
    pub pick: Option<usize>,
    /// The inventory letter of the thing each line names, empty for none: its
    /// picture stands before the line. Empty for a sheet without pictures.
    pub things: Vec<String>,
}

impl Words {
    /// A line's height in glyph pixels: a picture takes two lines' room.
    fn line(&self) -> i32 {
        LINE * if self.things.is_empty() { 1 } else { 2 }
    }
}

/// A glyph pixel's size at which `cols` letters fit the frame, and the lines
/// a sheet of them has room for.
pub fn fit(w: usize, h: usize, cols: usize) -> (usize, usize) {
    let unit = (h / 200).max(1);
    let room = w.saturating_sub(8 * unit) / (8 * cols.max(1));
    let s = (unit / 2).min(room).max(1);
    let high = viewport(h).unwrap_or(h).saturating_sub(8 * unit);
    (s, high / (LINE as usize * s))
}

/// `text` in lines of at most `cols` letters, broken at spaces where it can be.
fn wrapped(text: &str, cols: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut len = 0;
    for word in text.split_whitespace() {
        let n = word.chars().count();
        if len > 0 && len + 1 + n > cols {
            out.push(String::new());
            len = 0;
        }
        let line = out.last_mut().expect("there is always a line");
        if len > 0 {
            line.push(' ');
            len += 1;
        }
        line.push_str(word);
        len += n;
    }
    out
}

/// The first unit under a page's own buttons.
const TOP: i32 = 14;

/// The message at the picture's top, under the compass if there is one, from the left, clear of the corner where a
/// map may be.
fn say(p: &mut Pen, text: &str, dial: bool) {
    let u = p.unit as i32;
    let s = (u * 3 / 4).max(1);
    let (top, cols) = (
        if dial { compass::UNDER } else { TOP } * u,
        p.c.width as i32 * 7 / 10 / (8 * s),
    );
    for (i, line) in wrapped(text, cols.max(8) as usize).iter().enumerate() {
        let y = top + i as i32 * (LINE + 1) * s;
        let wide = line.chars().count() as i32 * 8 * s;
        p.dim(2 * u, y - s, wide + 2 * s, (LINE + 1) * s);
        p.text_at(2 * u + s, y, s, line, p.a.c16[15]);
    }
}

/// Where a sheet is on a frame: its corner, its size, a glyph pixel's size,
/// and which of its lines it shows.
struct Place {
    at: (i32, i32),
    size: (i32, i32),
    s: i32,
    first: usize,
    shown: usize,
}

fn place(cw: usize, ch: usize, words: &Words) -> Place {
    let lines = &words.sheet;
    let u = (ch / 200).max(1) as i32;
    let wide = lines.iter().map(|l| l.0.chars().count()).max().unwrap_or(0);
    let cols = wide + if words.things.is_empty() { 0 } else { PICTURE };
    let (s, rows) = fit(cw, ch, cols);
    let shown = lines
        .len()
        .min(rows * LINE as usize / words.line() as usize);
    // The picked line stands in the middle, but the list has no empty end.
    let first = words.pick.unwrap_or(0).saturating_sub(shown / 2);
    let w = (cols as i32 * 8 * s as i32 + 6 * u).min(cw as i32);
    let h = shown as i32 * words.line() * s as i32 + 6 * u;
    let room = viewport(ch).unwrap_or(ch) as i32;
    Place {
        at: ((cw as i32 - w) / 2, (room - h).max(0) / 2),
        size: (w, h),
        s: s as i32,
        first: first.min(lines.len() - shown),
        shown,
    }
}

/// The number of the sheet's line at a point of the frame, in pixels.
pub fn line_at(w: usize, h: usize, words: &Words, x: i32, y: i32) -> Option<usize> {
    let p = place(w, h, words);
    let inside = (p.at.0..p.at.0 + p.size.0).contains(&x);
    let from = p.at.1 + 3 * (h / 200).max(1) as i32;
    let line = (y - from).div_euclid(words.line() * p.s);
    (inside && line >= 0 && (line as usize) < p.shown).then(|| p.first + line as usize)
}

fn sheet(p: &mut Pen, words: &Words, pack: &[InvItem]) {
    let u = p.unit as i32;
    let at = place(p.c.width, p.c.height, words);
    let ((x0, y0), (w, h), s) = (at.at, at.size, at.s);
    p.rect(x0, y0, w, h, p.a.c16[8]);
    p.rect(x0 + u, y0 + u, w - 2 * u, h - 2 * u, 0);
    let high = words.line() * s;
    let lines = words.sheet.iter().enumerate().skip(at.first);
    for (row, (i, (text, head))) in lines.take(at.shown).enumerate() {
        let y = y0 + 3 * u + row as i32 * high;
        let picked = words.pick == Some(i);
        if picked {
            p.rect(x0 + 2 * u, y, w - 4 * u, high, p.a.c16[7]);
        }
        let mut x = x0 + 3 * u;
        if !words.things.is_empty() && !head {
            let letter = words.things.get(i).filter(|l| !l.is_empty());
            if let Some(item) = letter.and_then(|l| pack.iter().find(|it| it.letter == *l)) {
                picture(p, &item.look, x, y + s, high - 2 * s);
            }
            x += PICTURE as i32 * 8 * s;
        }
        let ink = match (picked, *head) {
            (true, _) => 0,
            (_, true) => p.a.c16[11],
            _ => p.a.c16[7],
        };
        p.text_at(x, y + (high - 8 * s) / 2, s, text, ink);
    }
    // More than fits: where in the list this is, at the right edge.
    let len = words.sheet.len() as i32;
    if words.pick.is_some() && at.shown < words.sheet.len() {
        let track = h - 2 * u;
        let from = track * at.first as i32 / len;
        let thumb = (track * at.shown as i32 / len).max(u);
        p.rect(x0 + w - u, y0 + u + from, u, thumb, p.a.c16[11]);
    }
}

/// Draws what there is of the words over the picture; `pack` is the hero's,
/// `dial` says whether the compass is over it.
pub fn draw(canvas: &mut Canvas, a: &Assets, words: &Words, pack: &[InvItem], dial: bool) {
    let mut p = Pen {
        unit: (canvas.height / 200).max(1),
        c: canvas,
        a,
    };
    if !words.sheet.is_empty() {
        sheet(&mut p, words, pack);
    } else if !words.said.is_empty() {
        say(&mut p, &words.said, dial);
    }
}

impl View {
    /// Shows a game's words over the picture until others come.
    pub fn set_words(&mut self, words: Words) {
        self.words = words;
    }

    /// The words now shown, to add to.
    pub fn words_mut(&mut self) -> &mut Words {
        &mut self.words
    }

    /// The number of the sheet's line at a point of a frame of `w` by `h`.
    pub fn sheet_line(&self, w: usize, h: usize, x: i32, y: i32) -> Option<usize> {
        line_at(w, h, &self.words, x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_breaks_at_spaces() {
        assert_eq!(wrapped("one two three", 7), ["one two", "three"]);
        assert_eq!(wrapped("abcdefghij k", 4), ["abcdefghij", "k"]);
        assert_eq!(wrapped("", 4), [""]);
    }

    #[test]
    fn a_terminals_page_fits_every_size() {
        for (w, h) in [(640, 400), (1024, 640), (1512, 945), (1920, 1200)] {
            let (s, rows) = fit(w, h, 78);
            assert!(78 * 8 * s <= w && rows >= 22, "{w}x{h}: {s} {rows}");
        }
    }

    #[test]
    fn a_line_is_found_where_it_is_drawn() {
        let line = |n: usize| ("x".repeat(20 + n), false);
        let words = Words {
            sheet: (0..5).map(line).collect(),
            ..Words::default()
        };
        let at = |y| line_at(640, 400, &words, 320, y);
        let found: Vec<usize> = (0..400).filter_map(at).collect();
        assert_eq!(found.len(), 5 * LINE as usize);
        assert!(found.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(line_at(640, 400, &words, 2, 200), None, "beside the sheet");
    }

    /// A message, however long, stays out of the compass and of the corner
    /// where a game lays its map.
    #[test]
    fn a_message_is_clear_of_the_compass_and_the_map() {
        let a = Assets::builtin();
        for (w, h) in [(640usize, 400usize), (1280, 800), (400, 640)] {
            let mut px = vec![200u8; w * h];
            let words = Words {
                said: "You are a neutral human Valkyrie. ".repeat(3),
                ..Words::default()
            };
            let mut canvas = Canvas {
                width: w,
                height: h,
                pixels: &mut px,
            };
            draw(&mut canvas, &a, &words, &[], true);
            let u = h / 200;
            let drawn = |&i: &usize| px[i] != 200;
            assert!((0..w * h).any(|i| drawn(&i)));
            assert!(!(0..w * 37 * u).any(|i| drawn(&i)), "{w}x{h}: over it");
            let right = (0..w * h).filter(|i| i % w > w * 3 / 4);
            assert!(!right.clone().any(|i| drawn(&i)), "{w}x{h}: at the map");
        }
    }

    /// A list scrolls so that the picked line shows, wherever it is, and a
    /// tap finds the line that is drawn there.
    #[test]
    fn the_picked_line_is_always_in_sight() {
        for things in [Vec::new(), vec!["a".to_string(); 60]] {
            let mut words = Words {
                sheet: vec![("a - a dart".into(), false); 60],
                things,
                ..Words::default()
            };
            for pick in 0..60 {
                words.pick = Some(pick);
                let p = place(640, 400, &words);
                assert!((p.first..p.first + p.shown).contains(&pick), "{pick}");
                let y = p.at.1 + 6 + (pick - p.first) as i32 * words.line() * p.s;
                assert_eq!(line_at(640, 400, &words, 320, y), Some(pick));
            }
        }
    }

    /// The sheet stays over the bar, and the words change nothing else.
    #[test]
    fn a_sheet_leaves_the_bar_alone() {
        let a = Assets::builtin();
        for n in [1, 22, 300] {
            let mut px = vec![200u8; 640 * 400];
            let words = Words {
                said: "hidden behind the sheet".into(),
                sheet: vec![("Зброя - weapons".into(), true); n],
                ..Words::default()
            };
            draw(
                &mut Canvas {
                    width: 640,
                    height: 400,
                    pixels: &mut px,
                },
                &a,
                &words,
                &[],
                true,
            );
            let bar = viewport(400).unwrap() * 640;
            assert!(px[bar..].iter().all(|v| *v == 200), "{n} lines");
            assert!(px[..bar].iter().any(|v| *v != 200), "{n} lines");
        }
    }
}
