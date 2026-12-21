//! Golden hashes of every fixture at the eight facings.
//! `UPDATE_GOLDENS=1 cargo test -p nethacked-view` rewrites the file.

mod common;
use common::*;
use nethacked_scene::Dir8;
use nethacked_view::{Assets, Canvas};

fn fnv(px: &[u8]) -> u64 {
    px.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    })
}

#[test]
fn fixtures_match_their_golden_hashes() {
    let assets = Assets::builtin();
    let mut lines = Vec::new();
    for name in fixture_names() {
        let scene = fixture(&name);
        scene.check().unwrap_or_else(|e| panic!("{name}: {e:?}"));
        for (i, d) in Dir8::ALL.into_iter().enumerate() {
            lines.push(format!(
                "{name} {i} {:016x}",
                fnv(&draw(&scene, d, &assets))
            ));
        }
    }
    // The inventory modal over its fixture: the first and the last row
    // picked, the panel drawn over the world's picture.
    let scene = fixture("inventory");
    scene.check().unwrap_or_else(|e| panic!("inventory: {e:?}"));
    for sel in [0usize, 11] {
        let mut px = draw(&scene, Dir8::S, &assets);
        nethacked_view::modal::draw(
            &mut Canvas {
                width: W,
                height: H,
                pixels: &mut px,
            },
            &assets,
            &scene.hud.inventory,
            &nethacked_view::modal::Modal {
                selected: sel,
                scroll: nethacked_view::modal::scrolled(sel, 0, scene.hud.inventory.len()),
            },
        );
        lines.push(format!("inventory modal {sel} {:016x}", fnv(&px)));
    }
    let got = lines.join("\n") + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/goldens.txt");
    if std::env::var_os("UPDATE_GOLDENS").is_some() {
        std::fs::write(path, got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(path).expect("run with UPDATE_GOLDENS=1 first");
    assert_eq!(
        got, want,
        "a fixture's picture changed; if on purpose, UPDATE_GOLDENS=1"
    );
}

#[test]
fn there_are_thirteen_fixtures() {
    assert_eq!(fixture_names().len(), 13);
}
