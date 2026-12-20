//! `maps/*.json` (tools/des_maps.py): NetHack's special levels as scenes keep the contract
//! and render at all eight facings.

mod common;
use common::*;
use nethacked_scene::{Dir8, Scene};
use nethacked_view::Assets;

fn dir() -> String {
    format!("{}/../../maps", env!("CARGO_MANIFEST_DIR"))
}

fn names() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir())
        .unwrap()
        .filter_map(|e| {
            let n = e.unwrap().file_name().to_string_lossy().into_owned();
            n.strip_suffix(".json")
                .filter(|s| *s != "index")
                .map(String::from)
        })
        .collect();
    v.sort();
    v
}

#[test]
fn every_map_keeps_the_contract_and_renders_at_eight_facings() {
    let assets = Assets::builtin();
    let names = names();
    assert!(names.len() > 90, "{} maps", names.len());
    for name in &names {
        let text = std::fs::read_to_string(format!("{}/{name}.json", dir())).unwrap();
        let scene: Scene = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        if let Err(bad) = scene.check() {
            panic!("{name}: {:?}", &bad[..bad.len().min(3)]);
        }
        for f in Dir8::ALL {
            let px = draw(&scene, f, &assets);
            assert!(!px.is_empty(), "{name} {f:?}");
        }
    }
}

#[test]
fn the_index_lists_every_map() {
    let text = std::fs::read_to_string(format!("{}/index.json", dir())).unwrap();
    let doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut listed: Vec<String> = doc["maps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    listed.sort();
    assert_eq!(listed, names());
}
