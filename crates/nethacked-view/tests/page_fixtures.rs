//! The page loads `web/view/fixtures/*.json`; they are the sketches, rendered by
//! `scripts/view-fixtures.sh`. This keeps the two from drifting apart.

mod common;
use common::*;

fn dir() -> String {
    format!("{}/../../web/view/fixtures", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn the_page_fixtures_are_the_sketches_rendered() {
    for name in fixture_names() {
        let want = serde_json::to_string(&fixture(&name)).unwrap();
        let got = std::fs::read_to_string(format!("{}/{name}.json", dir()))
            .unwrap_or_else(|e| panic!("{name}.json: {e}; run scripts/view-fixtures.sh"));
        assert_eq!(
            got, want,
            "{name}.json is stale; run scripts/view-fixtures.sh"
        );
    }
}

#[test]
fn the_page_has_no_fixture_without_a_sketch_and_lists_them_all() {
    let names = fixture_names();
    let mut files: Vec<String> = std::fs::read_dir(dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    let mut want: Vec<String> = names.iter().map(|n| format!("{n}.json")).collect();
    want.push("index.json".into());
    want.sort();
    assert_eq!(files, want, "run scripts/view-fixtures.sh");
    let index = std::fs::read_to_string(format!("{}/index.json", dir())).unwrap();
    let listed: Vec<String> = serde_json::from_str(&index).unwrap();
    assert_eq!(listed, names, "index.json lists the sketches, in order");
    assert_eq!(index.trim_end(), serde_json::to_string(&names).unwrap());
}

#[test]
fn the_page_maps_are_the_maps_copied() {
    let src = format!("{}/../../maps", env!("CARGO_MANIFEST_DIR"));
    let dst = format!("{}/../../web/view/maps", env!("CARGO_MANIFEST_DIR"));
    let list = |d: &str| {
        let mut v: Vec<String> = std::fs::read_dir(d)
            .unwrap_or_else(|e| panic!("{d}: {e}; run scripts/view-maps.sh"))
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".json"))
            .collect();
        v.sort();
        v
    };
    let names = list(&src);
    assert_eq!(names, list(&dst), "run scripts/view-maps.sh");
    for n in &names {
        let a = std::fs::read(format!("{src}/{n}")).unwrap();
        let b = std::fs::read(format!("{dst}/{n}")).unwrap();
        assert!(
            a == b,
            "{n} is stale in web/view/maps; run scripts/view-maps.sh"
        );
    }
}

#[test]
fn the_page_assets_and_glyphs_are_copied() {
    let root = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    for rel in [
        "assets/manifest.toml",
        "assets/art.toml",
        "glyphs/looks.toml",
        "glyphs/tiles.toml",
    ] {
        let src = std::fs::read(format!("{root}/{rel}")).unwrap();
        let dst = std::fs::read(format!("{root}/web/view/{rel}"))
            .unwrap_or_else(|e| panic!("web/view/{rel}: {e}; run scripts/view-maps.sh"));
        assert!(
            src == dst,
            "web/view/{rel} is stale; run scripts/view-maps.sh"
        );
    }
    let art_src = format!("{root}/assets/art");
    if std::path::Path::new(&art_src).is_dir() {
        for e in std::fs::read_dir(&art_src).unwrap() {
            let p = e.unwrap().path();
            if p.extension().is_some_and(|x| x == "png") {
                let name = p.file_name().unwrap().to_string_lossy();
                let dst = format!("{root}/web/view/assets/art/{name}");
                assert!(
                    std::fs::read(&p).unwrap() == std::fs::read(&dst).unwrap(),
                    "{dst} is stale; run scripts/view-maps.sh"
                );
            }
        }
    }
    let tile_count = std::fs::read_dir(format!("{root}/web/view/glyphs/tiles"))
        .expect("run scripts/view-maps.sh")
        .count();
    let src_tile_count = std::fs::read_dir(format!("{root}/glyphs/tiles"))
        .unwrap()
        .count();
    assert_eq!(tile_count, src_tile_count, "run scripts/view-maps.sh");
}
