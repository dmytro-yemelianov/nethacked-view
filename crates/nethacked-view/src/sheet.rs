//! A game's own words over the picture: its messages, and a sheet with a
//! menu, a text or the list of keys. The game lays the lines out; the engine
//! draws them with its own font, on its own pixels.

use crate::assets::Assets;
use crate::bar::viewport;
use crate::hud::Pen;
use crate::render::Canvas;
use crate::view::View;

/// A line's height in glyph pixels: the glyph and the space under it.
const LINE: i32 = 10;

/// What a game shows over the picture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    /// The message line; empty for none.
    pub said: String,
    /// The sheet's lines, each a heading or not; empty for no sheet.
    pub sheet: Vec<(String, bool)>,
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

/// The message under the compass, from the left, clear of the corner where a
/// map may be.
fn say(p: &mut Pen, text: &str) {
    let u = p.unit as i32;
    let s = (u * 3 / 4).max(1);
    let cols = (p.c.width * 7 / 10) / (8 * s as usize);
    for (i, line) in wrapped(text, cols.max(8)).iter().enumerate() {
        let y = 16 * u + i as i32 * (LINE + 1) * s;
        let wide = line.chars().count() as i32 * 8 * s;
        p.dim(2 * u, y - s, wide + 2 * s, (LINE + 1) * s);
        p.text_at(2 * u + s, y, s, line, p.a.c16[15]);
    }
}

/// Where a sheet of `lines` is on a frame: its corner, its size, a glyph
/// pixel's size, and how many of the lines it shows.
struct Place {
    at: (i32, i32),
    size: (i32, i32),
    s: i32,
    shown: usize,
}

fn place(cw: usize, ch: usize, lines: &[(String, bool)]) -> Place {
    let u = (ch / 200).max(1) as i32;
    let cols = lines.iter().map(|l| l.0.chars().count()).max().unwrap_or(0);
    let (s, rows) = fit(cw, ch, cols);
    let shown = lines.len().min(rows);
    let w = (cols as i32 * 8 * s as i32 + 6 * u).min(cw as i32);
    let h = shown as i32 * LINE * s as i32 + 6 * u;
    let room = viewport(ch).unwrap_or(ch) as i32;
    Place {
        at: ((cw as i32 - w) / 2, (room - h).max(0) / 2),
        size: (w, h),
        s: s as i32,
        shown,
    }
}

/// The number of the sheet's line at a point of the frame, in pixels.
pub fn line_at(w: usize, h: usize, words: &Words, x: i32, y: i32) -> Option<usize> {
    let p = place(w, h, &words.sheet);
    let inside = (p.at.0..p.at.0 + p.size.0).contains(&x);
    let from = p.at.1 + 3 * (h / 200).max(1) as i32;
    let line = (y - from).div_euclid(LINE * p.s);
    (inside && line >= 0 && (line as usize) < p.shown).then_some(line as usize)
}

fn sheet(p: &mut Pen, lines: &[(String, bool)]) {
    let u = p.unit as i32;
    let at = place(p.c.width, p.c.height, lines);
    let ((x0, y0), (w, h), s) = (at.at, at.size, at.s);
    p.rect(x0, y0, w, h, p.a.c16[8]);
    p.rect(x0 + u, y0 + u, w - 2 * u, h - 2 * u, 0);
    for (i, (text, head)) in lines.iter().take(at.shown).enumerate() {
        let color = p.a.c16[if *head { 11 } else { 7 }];
        let y = y0 + 3 * u + i as i32 * LINE * s;
        p.text_at(x0 + 3 * u, y, s, text, color);
    }
}

/// Draws what there is of the words over the picture.
pub fn draw(canvas: &mut Canvas, a: &Assets, words: &Words) {
    let mut p = Pen {
        unit: (canvas.height / 200).max(1),
        c: canvas,
        a,
    };
    if !words.sheet.is_empty() {
        sheet(&mut p, &words.sheet);
    } else if !words.said.is_empty() {
        say(&mut p, &words.said);
    }
}

impl View {
    /// Shows a game's words over the picture until others come.
    pub fn set_words(&mut self, words: Words) {
        self.words = words;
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

    /// The sheet stays over the bar, and the words change nothing else.
    #[test]
    fn a_sheet_leaves_the_bar_alone() {
        let a = Assets::builtin();
        for n in [1, 22, 300] {
            let mut px = vec![200u8; 640 * 400];
            let words = Words {
                said: "hidden behind the sheet".into(),
                sheet: vec![("Зброя - weapons".into(), true); n],
            };
            draw(
                &mut Canvas {
                    width: 640,
                    height: 400,
                    pixels: &mut px,
                },
                &a,
                &words,
            );
            let bar = viewport(400).unwrap() * 640;
            assert!(px[bar..].iter().all(|v| *v == 200), "{n} lines");
            assert!(px[..bar].iter().any(|v| *v != 200), "{n} lines");
        }
    }
}
