//! The glyph catalogue under `glyphs/` (tools/glyphs.py, tools/tiles.py) keeps the contract.

use nethacked_scene::Look;
use std::path::PathBuf;

fn glyphs() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../glyphs")
}

fn toml_of(name: &str) -> toml::Table {
    let text =
        std::fs::read_to_string(glyphs().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    text.parse().unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn every_look_key_passes_check_key() {
    let t = toml_of("looks.toml");
    let rows = t["look"].as_array().unwrap();
    assert!(rows.len() > 1000);
    for r in rows {
        let key = r["key"].as_str().unwrap();
        let ch = r["ch"].as_str().unwrap().chars().next().unwrap();
        let color = r["color"].as_integer().unwrap() as u8;
        assert_eq!(Look::new(key, ch, color).check_key(), None, "{key}");
    }
}

#[test]
fn every_tile_row_names_a_file_that_exists() {
    let t = toml_of("tiles.toml");
    let mut n = 0;
    for (key, v) in &t {
        if key == "unmatched" {
            for file in v.as_table().unwrap().keys() {
                assert!(glyphs().join(file).is_file(), "unmatched {file}");
            }
            continue;
        }
        let file = v.as_str().unwrap();
        assert!(glyphs().join(file).is_file(), "{key} -> {file}");
        n += 1;
    }
    assert!(n > 2000);
}

#[test]
fn every_png_is_16_by_16() {
    let mut n = 0;
    for e in std::fs::read_dir(glyphs().join("tiles")).unwrap() {
        let p = e.unwrap().path();
        let b = std::fs::read(&p).unwrap();
        assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n", "{p:?}");
        let (w, h) = (
            u32::from_be_bytes(b[16..20].try_into().unwrap()),
            u32::from_be_bytes(b[20..24].try_into().unwrap()),
        );
        assert_eq!((w, h), (16, 16), "{p:?}");
        n += 1;
    }
    assert!(n > 1000);
}
