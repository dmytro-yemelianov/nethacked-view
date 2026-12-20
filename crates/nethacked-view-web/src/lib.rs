//! A `View` for a page: scene JSON in, keys and ticks in, an indexed buffer
//! and its palette out. The page scales the picture and draws the text.

use nethacked_scene::{Dir8, Scene};
use nethacked_view::{Assets, Canvas, Rel, View};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct ViewPage {
    view: View,
    width: usize,
    height: usize,
    buf: Vec<u8>,
}

fn rel(name: &str) -> Option<Rel> {
    Some(match name {
        "forward" => Rel::Forward,
        "back" => Rel::Back,
        "left" => Rel::Left,
        "right" => Rel::Right,
        "forward_left" => Rel::ForwardLeft,
        "forward_right" => Rel::ForwardRight,
        "back_left" => Rel::BackLeft,
        "back_right" => Rel::BackRight,
        _ => return None,
    })
}

#[wasm_bindgen]
impl ViewPage {
    #[wasm_bindgen(constructor)]
    pub fn new(width: usize, height: usize) -> ViewPage {
        ViewPage {
            view: View::new(Assets::builtin()),
            width,
            height,
            buf: vec![0; width * height],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Takes a scene as JSON. The error lists what the contract refuses.
    pub fn take(&mut self, json: &str) -> Result<(), String> {
        let scene: Scene = serde_json::from_str(json).map_err(|e| e.to_string())?;
        self.view.take(scene).map_err(|e| e.join("; "))
    }

    /// The command key (`hjklyubn`) of a step relative to the facing, by
    /// name (`forward`, `back`, `left`, `right`, `forward_left`, ...).
    pub fn step(&self, name: &str) -> Result<char, String> {
        let r = rel(name).ok_or_else(|| format!("unknown step {name}"))?;
        Ok(self.view.step(r).key())
    }

    /// Turns by eighths of a turn (positive: clockwise). No game time.
    pub fn turn(&mut self, eighths: i32) {
        self.view.turn(eighths);
    }

    /// The facing, as the command key of that direction.
    pub fn facing_key(&self) -> char {
        self.view.facing().key()
    }

    /// Sets the facing from C's index 0 to 7, with no glide.
    pub fn set_facing(&mut self, index: usize) {
        self.view.set_facing(Dir8::ALL[index % 8]);
    }

    pub fn tick(&mut self, ms: u32) {
        self.view.tick(ms);
    }

    pub fn busy(&self) -> bool {
        self.view.busy()
    }

    pub fn skip_effects(&mut self) {
        self.view.skip_effects();
    }

    /// Draws a frame into the buffer, with or without the HUD.
    pub fn render(&mut self, hud: bool) {
        let mut c = Canvas {
            width: self.width,
            height: self.height,
            pixels: &mut self.buf,
        };
        if hud {
            self.view.render(&mut c);
        } else {
            self.view.render_world(&mut c);
        }
    }

    /// The indexed buffer of the last frame.
    pub fn indexed(&self) -> Vec<u8> {
        self.buf.clone()
    }

    /// The palette as 768 bytes, r g b for each index.
    pub fn palette(&self) -> Vec<u8> {
        self.view.palette().iter().flatten().copied().collect()
    }

    /// The last frame as RGBA, for a canvas's `ImageData`.
    pub fn rgba(&self) -> Vec<u8> {
        let pal = self.view.palette();
        let mut out = Vec::with_capacity(self.buf.len() * 4);
        for &i in &self.buf {
            let c = pal[i as usize];
            out.extend_from_slice(&[c[0], c[1], c[2], 255]);
        }
        out
    }

    /// The words of the scene now shown, `{"messages":[..],"status":[..]}`,
    /// for the page to draw in HTML.
    pub fn words(&self) -> String {
        let hud = self.view.scene().map(|s| s.hud.clone()).unwrap_or_default();
        serde_json::json!({ "messages": hud.messages, "status": hud.status }).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCENE: &str = r#"{"contract":1,"seq":1,"turn":1,
      "level":{"key":1,"width":3,"height":3,"theme":"main"},
      "cells":[{},{},{},{},{"terrain":{"kind":"floor"},"seen":true,"lit":true},{},{},{},{}],
      "hero":{"at":[1,1]},"hud":{"messages":["hi"]}}"#;

    #[test]
    fn a_page_takes_a_scene_and_draws() {
        let mut p = ViewPage::new(64, 40);
        p.take(SCENE).unwrap();
        p.render(false);
        assert_eq!(p.indexed().len(), 64 * 40);
        assert_eq!(p.palette().len(), 768);
        assert_eq!(p.rgba().len(), 64 * 40 * 4);
        assert!(p.words().contains("hi"));
        assert_eq!(p.step("forward").unwrap(), 'k');
        assert_eq!(p.step("right").unwrap(), 'l');
    }

    #[test]
    fn a_bad_scene_is_refused_with_a_reason() {
        let mut p = ViewPage::new(64, 40);
        assert!(p.take("{").is_err());
        assert!(p
            .take(&SCENE.replace("\"contract\":1", "\"contract\":7"))
            .is_err());
    }
}
