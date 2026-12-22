//! What `web/view/sounds.js` calls.

use crate::Recipe;
use wasm_bindgen::prelude::*;

/// `[{ key, fx, peak }]`, as JSON.
#[wasm_bindgen]
pub fn recipes(text: &str) -> Result<String, String> {
    serde_json::to_string(&crate::recipes(text)?).map_err(|e| e.to_string())
}

/// pfxr's parameters in the order of `fx`: `[[name, min, max, step]]`, as JSON.
#[wasm_bindgen]
pub fn fields() -> String {
    serde_json::to_string(&crate::fields()).unwrap_or_default()
}

#[wasm_bindgen]
pub fn read_fx(text: &str) -> Result<String, String> {
    crate::read_fx(text)
}

#[wasm_bindgen]
pub fn near(fx: &str, seed: u32) -> Result<String, String> {
    crate::near(fx, seed)
}

/// The bytes of `<key>-<n>.wav`.
#[wasm_bindgen]
pub fn bake(key: String, fx: String, peak: f32, n: u32) -> Result<Vec<u8>, String> {
    crate::bake(&Recipe { key, fx, peak }, n)
}

#[wasm_bindgen]
pub fn fault(key: &str, wav: &[u8]) -> Option<String> {
    crate::fault(key, wav)
}

#[wasm_bindgen]
pub fn edit(text: &str, key: String, fx: String, peak: f32) -> Result<String, String> {
    crate::edit(text, &Recipe { key, fx, peak })
}
