//! The inventory modal: the engine's own pixels over a frozen frame.
//!
//! The owner's answer (design.md, "The owner's answers" 7): the modals are
//! the engine's pixels, not HTML, because the view also runs outside a
//! browser — a CLI, its own window. The modal is read-only: it says what
//! the hero carries, nothing more; using and dropping belong to the game.

use crate::assets::Assets;
use crate::billboards::pictured;
use crate::font;
use crate::hud::Pen;
use crate::palette::KEY;
use crate::render::Canvas;
use crate::view::View;
use nethacked_scene::{InvItem, Look};

/// The rows the panel shows at once; the panel's height follows from it.
pub const ROWS_VISIBLE: usize = 12;
/// One row's height, in the HUD's units.
const ROW: i32 = 11;

/// The modal's own state: which row is picked, and the scroll's first row.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Modal {
    pub selected: usize,
    pub scroll: usize,
}

/// The scroll that keeps `selected` in view with the least movement: the
/// list stays where it is while the row is among the shown ones.
pub fn scrolled(selected: usize, scroll: usize, len: usize) -> usize {
    if len <= ROWS_VISIBLE {
        return 0;
    }
    let last = len - ROWS_VISIBLE;
    if selected < scroll {
        selected
    } else if selected >= scroll + ROWS_VISIBLE {
        selected + 1 - ROWS_VISIBLE
    } else {
        scroll
    }
    .min(last)
}

/// A look's picture in the row: the art at `side` pixels, or the fallback
/// symbol at the same size.
pub(crate) fn picture(p: &mut Pen, look: &Look, x: i32, y: i32, side: i32) {
    if !look.state.is_plain() {
        let art = pictured(p.a, look);
        for yy in 0..side {
            for xx in 0..side {
                let at = |k: i32| (k as f32 + 0.5) / side as f32;
                let v = art.at(at(xx), at(yy));
                if v != KEY {
                    p.rect(x + xx, y + yy, 1, 1, v);
                }
            }
        }
        return;
    }
    match p.a.art_for(look) {
        Some(tex) => tex.blit(p.c, x, y, side),
        None => {
            let s = (side / 8).max(1);
            for gy in 0..8 {
                for gx in 0..8 {
                    if font::pixel(look.ch, gx, gy) {
                        p.rect(
                            x + gx * s,
                            y + gy * s,
                            s,
                            s,
                            p.a.c16[(look.color & 15) as usize],
                        );
                    }
                }
            }
        }
    }
}

/// One row: the letter, the picture, the words.
fn row(p: &mut Pen, item: &InvItem, x: i32, y: i32, w: i32, chosen: bool) {
    let u = p.unit as i32;
    let bg = if chosen { p.a.c16[7] } else { 0 };
    p.rect(x, y, w, ROW * u, bg);
    let v = if chosen { 0 } else { p.a.c16[15] };
    p.text_at(x + u, y + ROW * u / 2 - 4 * u / 2, u / 2, &item.letter, v);
    picture(p, &item.look, x + 6 * u, y + u, 10 * u);
    p.text_at(
        x + 18 * u,
        y + ROW * u / 2 - 4 * u / 2,
        u / 2,
        &item.text,
        v,
    );
}

/// Draws the panel over the picture: a frame, the title, the rows from
/// `scroll` on, a bar showing the scroll's place. Centred, at most 280 ×
/// 160 units.
pub fn draw(canvas: &mut Canvas, a: &Assets, items: &[InvItem], modal: &Modal) {
    let u = (canvas.height / 200).max(1) as i32;
    let (cw, ch) = (canvas.width as i32, canvas.height as i32);
    let mut p = Pen {
        c: canvas,
        a,
        unit: u as usize,
    };
    let w = (280 * u).min(cw - 2 * u);
    // The panel stands between the compass and the HUD's bottom bars.
    let (top, bottom) = (14 * u, ch - 26 * u);
    let h = ((ROWS_VISIBLE as i32 + 1) * ROW * u + 2 * u).min(bottom - top);
    let x0 = (cw - w) / 2;
    let y0 = top + (bottom - top - h) / 2;
    p.rect(x0, y0, w, h, 0);
    p.rect(x0, y0, w, u, a.c16[8]);
    p.rect(x0, y0 + h - u, w, u, a.c16[8]);
    p.rect(x0, y0, u, h, a.c16[8]);
    p.rect(x0 + w - u, y0, u, h, a.c16[8]);
    let title = if items.len() == 1 {
        "Inventory: 1 item".to_string()
    } else {
        format!("Inventory: {} items", items.len())
    };
    p.text(x0 + 2 * u, y0 + 2 * u, &title, a.c16[11]);
    if items.is_empty() {
        p.text(
            x0 + 2 * u,
            y0 + 2 * u + ROW * u,
            "Your pack is empty.",
            a.c16[15],
        );
        return;
    }
    for (i, item) in items
        .iter()
        .enumerate()
        .skip(modal.scroll)
        .take(ROWS_VISIBLE)
    {
        let y = y0 + u + (i - modal.scroll + 1) as i32 * ROW * u;
        row(&mut p, item, x0 + u, y, w - 4 * u, i == modal.selected);
    }
    // A pack that fits has nowhere to scroll, and its thumb would outgrow the
    // panel.
    if items.len() <= ROWS_VISIBLE {
        return;
    }
    // The scroll's place: a thumb on a track inside the panel's right edge.
    let track = h - 4 * u;
    let thumb = ((track * ROWS_VISIBLE as i32) / items.len() as i32).max(u);
    let over = (items.len() - ROWS_VISIBLE) as i32;
    let top = y0 + 2 * u + (track - thumb) * modal.scroll as i32 / over;
    p.rect(x0 + w - 3 * u, top, u, thumb, a.c16[11]);
}

// The modal's face to the view: the page calls these, the world stands
// still while it is open.
impl View {
    /// Opens the inventory modal, or closes it. Nothing else changes.
    pub fn inventory_toggle(&mut self) {
        if self.modal.take().is_some() {
            self.frozen = None;
        } else {
            self.modal = Some(Modal::default());
        }
    }

    /// Whether the modal is open.
    pub fn inventory_open(&self) -> bool {
        self.modal.is_some()
    }

    /// The selected row, when the modal is open.
    pub fn inventory_selected(&self) -> Option<usize> {
        self.modal.map(|m| m.selected)
    }

    /// Moves the selection, keeping it in view.
    pub fn inventory_move(&mut self, rows: i32) {
        let len = self.scene().map_or(0, |s| s.hud.inventory.len());
        if len == 0 {
            return;
        }
        let Some(m) = self.modal.as_mut() else {
            return;
        };
        m.selected = (m.selected as i32)
            .saturating_add(rows)
            .clamp(0, len as i32 - 1) as usize;
        m.scroll = scrolled(m.selected, m.scroll, len);
    }

    /// Moves the selection to the first row with this letter; false when there
    /// is none.
    pub fn inventory_jump(&mut self, letter: &str) -> bool {
        let Some((i, len)) = self.scene().and_then(|s| {
            let len = s.hud.inventory.len();
            s.hud
                .inventory
                .iter()
                .position(|it| it.letter == letter)
                .map(|i| (i, len))
        }) else {
            return false;
        };
        let Some(m) = self.modal.as_mut() else {
            return false;
        };
        m.selected = i;
        m.scroll = scrolled(i, m.scroll, len);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::View;
    use nethacked_scene::{Level, Pos, Scene, Theme};

    #[test]
    fn a_short_pack_draws_nothing_outside_its_panel() {
        let a = Assets::builtin();
        let look = nethacked_scene::Look::new("obj:food:apple", '%', 1);
        for n in [0, 1, 5, ROWS_VISIBLE, ROWS_VISIBLE + 9] {
            let item = InvItem {
                letter: "a".into(),
                text: "an apple".into(),
                look: look.clone(),
            };
            let mut px = vec![200; 640 * 400];
            let mut c = Canvas {
                width: 640,
                height: 400,
                pixels: &mut px,
            };
            draw(&mut c, &a, &vec![item; n], &Modal::default());
            // The panel ends 26 units above the frame's bottom at the latest.
            let under = &px[(400 - 26 * 2) * 640..];
            assert!(under.iter().all(|v| *v == 200), "{n} items");
        }
    }

    /// The scroll keeps the selection in view: a row among the first
    /// visible ones leaves the scroll at the top, a row below it scrolls
    /// just enough, and a short list never scrolls.
    #[test]
    fn the_scroll_keeps_the_selection_seen() {
        let len = 30;
        assert_eq!(scrolled(0, 0, len), 0);
        assert_eq!(scrolled(ROWS_VISIBLE - 1, 0, len), 0);
        // One row past the page scrolls one row, not a page.
        assert_eq!(scrolled(ROWS_VISIBLE, 0, len), 1);
        // Moving back up inside the page leaves the scroll alone.
        assert_eq!(scrolled(ROWS_VISIBLE - 1, 1, len), 1);
        assert_eq!(scrolled(0, 1, len), 0);
        assert_eq!(scrolled(len - 1, 0, len), len - ROWS_VISIBLE);
        assert_eq!(scrolled(5, 0, 5), 0, "a short list never scrolls");
    }

    /// The modal freezes its frame: the same render twice gives the same
    /// pixels, and a tick between them changes nothing.
    #[test]
    fn the_modal_freezes_the_world() {
        let mut view = View::new(Assets::builtin());
        view.take(Scene::blank(
            Level {
                key: 1,
                width: 9,
                height: 9,
                theme: Theme::Main,
            },
            Pos::new(4, 4),
        ))
        .unwrap();
        let frame = |view: &mut View| {
            let mut px = vec![0u8; 320 * 200];
            view.render(&mut Canvas {
                width: 320,
                height: 200,
                pixels: &mut px,
            });
            px
        };
        let plain = frame(&mut view);
        view.inventory_toggle();
        let open = frame(&mut view);
        assert_ne!(plain, open, "the panel is over the picture");
        assert_eq!(open, frame(&mut view), "the frozen frame repeats");
        view.tick(1000);
        assert_eq!(open, frame(&mut view), "the world does not tick under it");
        view.inventory_toggle();
        assert!(!view.inventory_open());
    }

    /// The selection follows the rows: it clamps at the ends and jumps to a
    /// letter.
    #[test]
    fn the_selection_moves_and_jumps() {
        let mut view = View::new(Assets::builtin());
        let mut sc = Scene::blank(
            Level {
                key: 1,
                width: 9,
                height: 9,
                theme: Theme::Main,
            },
            Pos::new(4, 4),
        );
        for l in ['a', 'b', 'c'] {
            sc.hud.inventory.push(InvItem {
                letter: l.to_string(),
                text: format!("a thing called {l}"),
                look: nethacked_scene::Look::new("obj:gem:red", '*', 2),
            });
        }
        view.take(sc).unwrap();
        view.inventory_move(1);
        assert!(!view.inventory_open(), "moving nothing is nothing");
        view.inventory_toggle();
        view.inventory_move(10);
        assert_eq!(view.inventory_selected(), Some(2), "clamped at the end");
        view.inventory_move(-10);
        assert_eq!(view.inventory_selected(), Some(0), "clamped at the start");
        assert!(view.inventory_jump("c"));
        assert_eq!(view.inventory_selected(), Some(2));
        assert!(!view.inventory_jump("z"));
        assert_eq!(view.inventory_selected(), Some(2), "no row, no move");
    }
}
