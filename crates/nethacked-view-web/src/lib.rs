//! A `View` for a page: scene JSON in, keys and ticks in, an indexed buffer
//! and its palette out. The page scales the picture and draws the text.

use nethacked_scene::{Dir8, Pos};
use nethacked_view::{
    font, scene_from_json, sheet_fit, Assets, Canvas, Layout, Rel, View, Words, SOUND_KEYS,
};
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
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(text: &str);
}

/// Runs when the module loads: a panic names its place in the console. Without
/// this the page sees only "unreachable".
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|why| console_error(&why.to_string())));
}

/// Converts a TOML document to JSON for the browser.
#[wasm_bindgen]
pub fn toml_to_json(input: &str) -> Result<String, String> {
    nethacked_view::manifest::toml_to_json(input)
}

/// The key of every sound, a JSON array.
#[wasm_bindgen]
pub fn sound_keys() -> String {
    serde_json::json!(SOUND_KEYS).to_string()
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

    /// Clears the active scene, facing and tweens while keeping loaded art.
    pub fn reset(&mut self) {
        self.view.reset();
    }

    /// Loads `glyphs/looks.toml` into the engine for creature scales and flight.
    pub fn load_looks(&mut self, toml: &str) -> Result<(), String> {
        self.view.assets_mut().load_looks_toml(toml)
    }

    /// Validates `assets/manifest.toml`, stores its metadata, and returns a JSON
    /// object mapping each key to its relative image file path.
    pub fn load_manifest(&mut self, toml: &str) -> Result<String, String> {
        let m = self.view.assets_mut().load_manifest_meta(toml)?;
        let mut map = serde_json::Map::new();
        for e in m.entries {
            if let Some(f) = e.file {
                map.insert(e.key, serde_json::Value::String(f));
            }
        }
        serde_json::to_string(&map).map_err(|e| e.to_string())
    }

    /// Uploads an RGBA image decoded by the browser and matches it to the palette once.
    pub fn add_art(
        &mut self,
        key: &str,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        self.view.assets_mut().add_art(key, width, height, rgba)
    }

    /// Gives the picture another size. The scene, the facing and all that
    /// moves go on as they are.
    pub fn resize(&mut self, width: usize, height: usize) {
        (self.width, self.height) = (width, height);
        self.buf = vec![0; width * height];
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Takes a scene as JSON. The error lists what the contract refuses.
    pub fn take(&mut self, json: &str) -> Result<(), String> {
        self.view
            .take(scene_from_json(json)?)
            .map_err(|e| e.join("; "))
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

    /// Looks down at what lies underfoot, or up again. No game time.
    pub fn look_down(&mut self, on: bool) {
        self.view.look_down(on);
    }

    /// Frames the square `(x, y)` and, if `look`, looks at it; a square off
    /// the map looks ahead again.
    pub fn set_mark(&mut self, x: i32, y: i32, look: bool) {
        let on = |v: i32| u16::try_from(v).ok();
        let at = on(x).zip(on(y)).map(|(x, y)| Pos::new(x, y));
        self.view.set_mark(at, look);
    }

    /// The square at a point of the frame as `[x, y]`; empty for none.
    pub fn square_at(&self, x: i32, y: i32) -> Vec<u16> {
        let at = self.view.square_at(self.width, self.height, x, y);
        at.map_or(Vec::new(), |p| vec![p.x, p.y])
    }

    /// Where the HUD goes: `overlay` or `bar`.
    pub fn set_hud(&mut self, name: &str) -> Result<(), String> {
        self.view.set_hud(Layout::named(name)?);
        Ok(())
    }

    /// Whether the HUD has the small map.
    pub fn set_map(&mut self, on: bool) {
        self.view.set_map(on);
    }

    /// A game's words over the picture: a message, and a sheet's lines (a tab
    /// before a line makes it a heading). Empty texts show nothing.
    pub fn set_words(&mut self, said: &str, sheet: &str) {
        let line = |l: &str| match l.strip_prefix('\t') {
            Some(head) => (head.to_string(), true),
            None => (l.to_string(), false),
        };
        self.view.set_words(Words {
            said: said.to_string(),
            sheet: if sheet.is_empty() {
                Vec::new()
            } else {
                sheet.split('\n').map(line).collect()
            },
            ..Words::default()
        });
    }

    /// Like `set_words`, for a list to pick from: `pick` is the line the
    /// player is on, `things` the inventory letter of the thing each line
    /// names (an empty line for none), whose picture stands before it.
    pub fn set_list(&mut self, said: &str, sheet: &str, pick: usize, things: &str) {
        self.set_words(said, sheet);
        let words = self.view.words_mut();
        words.pick = Some(pick);
        words.things = things.split('\n').map(str::to_string).collect();
    }

    /// The engine's letters for a page's own buttons: `text` as 8 rows of
    /// pixels, 8 to a letter, each 1 or 0. Empty when a letter has no glyph.
    pub fn letters(text: &str) -> Vec<u8> {
        if !text.chars().all(|c| c == ' ' || font::has_glyph(c)) {
            return Vec::new();
        }
        let row = |y: i32| {
            let of = move |c: char| (0..8).map(move |x| font::pixel(c, x, y) as u8);
            text.chars().flat_map(of)
        };
        (0..8).flat_map(row).collect()
    }

    /// Opens the hall of heroes (`Hall` as JSON) before hero `chosen`, or
    /// changes it; an empty text closes it.
    pub fn set_hall(&mut self, json: &str, chosen: usize) -> Result<(), String> {
        let hall = match json {
            "" => None,
            _ => Some(serde_json::from_str(json).map_err(|e| format!("a broken hall: {e}"))?),
        };
        self.view.set_hall(hall, chosen);
        Ok(())
    }

    /// The eye goes into the chosen picture; the time it takes, in ms.
    pub fn hall_enter(&mut self) -> u32 {
        self.view.hall_enter()
    }

    /// The hero whose portrait is at a point of the frame; -1 for none.
    pub fn hall_at(&self, x: i32, y: i32) -> i32 {
        let at = self.view.hall_at(self.width, self.height, x, y);
        at.map_or(-1, |i| i as i32)
    }

    /// The number of the sheet's line at a point of the frame; -1 for none.
    pub fn sheet_line(&self, x: i32, y: i32) -> i32 {
        let at = self.view.sheet_line(self.width, self.height, x, y);
        at.map_or(-1, |i| i as i32)
    }

    /// How many lines of `cols` letters a sheet has room for.
    pub fn sheet_rows(&self, cols: usize) -> usize {
        sheet_fit(self.width, self.height, cols).1
    }

    /// Opens the inventory modal, or closes it.
    pub fn inventory_toggle(&mut self) {
        self.view.inventory_toggle();
    }

    /// Whether the inventory modal is open.
    pub fn inventory_open(&self) -> bool {
        self.view.inventory_open()
    }

    /// The inventory modal's selected row, when open.
    pub fn inventory_selected(&self) -> Option<usize> {
        self.view.inventory_selected()
    }

    /// Moves the inventory modal's selection.
    pub fn inventory_move(&mut self, rows: i32) {
        self.view.inventory_move(rows);
    }

    /// Moves the inventory modal's selection to a row's letter; false when no
    /// row has it.
    pub fn inventory_jump(&mut self, letter: &str) -> bool {
        self.view.inventory_jump(letter)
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

    /// Time goes on by whole microseconds: a fast screen's frame is no whole
    /// number of milliseconds.
    pub fn tick_us(&mut self, us: u32) {
        self.view.tick_us(us);
    }

    /// Where the eye is now: x, y (in squares) and the angle, east 0,
    /// clockwise.
    pub fn eye(&self) -> Vec<f32> {
        let (x, y, angle) = self.view.eye();
        vec![x, y, angle]
    }

    pub fn busy(&self) -> bool {
        self.view.busy()
    }

    /// The hero dies now, and the words wait: a key is not an answer to them.
    pub fn dying(&self) -> bool {
        self.view.dying()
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

    /// The sounds that began since the last call, `[{"key":..,"gain":..,"pan":..}]`.
    pub fn sounds(&mut self) -> String {
        let all = self.view.take_sounds();
        let one = |h: nethacked_view::Heard| serde_json::json!({ "key": h.key, "gain": h.gain, "pan": h.pan });
        serde_json::Value::from_iter(all.into_iter().map(one)).to_string()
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

    const SCENE: &str = r#"{"contract":9,"seq":1,"turn":1,
      "level":{"key":1,"width":3,"height":3,"theme":"main"},
      "cells":[{},{},{},{},{"terrain":{"kind":"floor"},"seen":true,"lit":true},{},{},{},{}],
      "hero":{"at":[1,1]},"hud":{"messages":["hi"]}}"#;

    #[test]
    fn letters_are_rows_of_the_engines_font() {
        let bits = ViewPage::letters("Iї");
        assert_eq!(bits.len(), 2 * 8 * 8);
        for (i, bit) in bits.iter().enumerate() {
            let (x, y) = (i as i32 % 16, i as i32 / 16);
            let c = if x < 8 { 'I' } else { 'ї' };
            assert_eq!(*bit == 1, font::pixel(c, x % 8, y));
        }
        assert!(bits.contains(&1) && ViewPage::letters("").is_empty());
        assert!(ViewPage::letters("A\u{4e00}").is_empty(), "no glyph");
    }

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
    fn another_size_keeps_the_facing_and_the_scene() {
        let mut p = ViewPage::new(64, 40);
        p.take(SCENE).unwrap();
        p.turn(1);
        p.resize(160, 90);
        p.render(true);
        assert_eq!(p.indexed().len(), 160 * 90);
        assert_eq!(p.facing_key(), 'u');
        assert!(p.words().contains("hi"));
    }

    #[test]
    fn a_step_reaches_the_page() {
        let mut scene: serde_json::Value =
            serde_json::from_str(include_str!("../../../web/view/fixtures/lit_room.json")).unwrap();
        let mut p = ViewPage::new(64, 40);
        p.take(&scene.to_string()).unwrap();
        assert_eq!(p.sounds(), "[]");
        scene["seq"] = 1000.into();
        scene["hero"]["at"] = serde_json::json!([9, 5]);
        p.take(&scene.to_string()).unwrap();
        assert_eq!(p.sounds(), r#"[{"gain":1.0,"key":"step","pan":0.0}]"#);
        assert_eq!(p.sounds(), "[]");
        let keys: Vec<String> = serde_json::from_str(&sound_keys()).unwrap();
        assert_eq!(keys.len(), 27);
    }

    #[test]
    fn a_bad_scene_is_refused_with_a_reason() {
        let mut p = ViewPage::new(64, 40);
        assert!(p.take("{").is_err());
        assert!(p
            .take(&SCENE.replace("\"contract\":9", "\"contract\":999"))
            .is_err());
    }

    #[test]
    fn art_loading_and_reset_keep_assets() {
        let json = toml_to_json("[[art]]\nkey = \"mon:jackal\"\n").unwrap();
        assert!(json.contains("mon:jackal"));
        let mut p = ViewPage::new(64, 40);
        p.load_looks("[[look]]\nkey = \"mon:jackal\"\nsize = \"small\"\nflies = false\n")
            .unwrap();
        let files = p
            .load_manifest(
                "[[entry]]\nkey = \"mon:jackal\"\nfile = \"glyphs/tiles/mon-jackal.png\"\nsource = \"c-tile\"\n",
            )
            .unwrap();
        assert!(files.contains("mon-jackal.png"));
        p.add_art("mon:jackal", 2, 2, &[0, 255, 0, 255].repeat(4))
            .unwrap();
        p.take(SCENE).unwrap();
        p.reset();
        p.take(SCENE).unwrap();
        assert!(p.view.assets().art.contains_key("mon:jackal"));
        assert!(p.add_art("bad:key", 1, 1, &[0, 0, 0, 255]).is_err());
    }
}
