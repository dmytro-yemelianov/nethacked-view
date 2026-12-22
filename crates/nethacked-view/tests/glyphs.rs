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

/// The contract's vocabulary is the catalogue's, and a view has a picture
/// for all of it.
#[test]
fn the_contract_and_the_catalogue_name_the_same_things() {
    let looks = toml_of("looks.toml");
    let mut rows: Vec<&str> = looks["look"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["key"].as_str().unwrap())
        .collect();
    rows.sort_unstable();
    let known: Vec<&str> = nethacked_scene::known_keys().collect();
    assert_eq!(known, rows);
    let text = std::fs::read_to_string(glyphs().join("../assets/manifest.toml")).unwrap();
    let manifest: toml::Table = text.parse().unwrap();
    let art: std::collections::HashSet<&str> = manifest["entry"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["key"].as_str().unwrap())
        .collect();
    let bare: Vec<&&str> = known.iter().filter(|k| !art.contains(**k)).collect();
    assert!(bare.is_empty(), "no picture for {bare:?}");
}

#[test]
fn a_known_look_is_one_of_nethacks() {
    let known = |k: &str| Look::new(k, 'x', 7).known();
    for k in [
        "mon:gnome leader",
        "body:newt",
        "statue:newt",
        "obj:gem:gem",
        "hero:monk:human",
    ] {
        assert!(known(k), "{k}");
    }
    for k in [
        "mon:gnome lord",
        "body:gnome lord",
        "obj:spbook:spbook",
        "mon:",
        "x",
    ] {
        assert!(!known(k), "{k}");
    }
}

/// The fixtures and the example maps speak the vocabulary too.
#[test]
fn every_committed_scene_names_known_looks() {
    let mut n = 0;
    for dir in ["../web/view/fixtures", "../maps"] {
        for e in std::fs::read_dir(glyphs().join(dir)).unwrap() {
            let p = e.unwrap().path();
            let json = p.extension().is_some_and(|e| e == "json");
            if !json || p.file_name().unwrap() == "index.json" {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap();
            let sc = nethacked_view::scene_from_json(&text).unwrap();
            let floor = sc.cells.iter().filter_map(|c| c.objects.as_ref());
            let hands = sc.hero.hands.iter();
            let looks = (floor.map(|o| &o.top))
                .chain(sc.creatures.iter().filter_map(|c| c.look.as_ref()))
                .chain(hands.flat_map(|h| [&h.main, &h.off, &h.gloves]).flatten())
                .chain(sc.hud.inventory.iter().map(|i| &i.look))
                .chain(sc.hero.face.iter())
                .chain(sc.hero.engulfed.iter());
            for look in looks {
                assert!(look.known(), "{p:?}: {}", look.key);
                n += 1;
            }
        }
    }
    assert!(n > 40, "{n} looks");
}
