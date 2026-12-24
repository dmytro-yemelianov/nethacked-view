//! Golden hashes of every fixture at the eight facings.
//! `UPDATE_GOLDENS=1 cargo test -p nethacked-view` rewrites the file.

mod common;
use common::*;
use nethacked_scene::Dir8;
use nethacked_view::{render, Assets, Camera, Canvas, Layout, View};

fn fnv(px: &[u8]) -> u64 {
    px.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    })
}

/// A whole frame of the view, HUD and all.
fn framed(name: &str, layout: Layout, modal: bool, w: usize, h: usize) -> Vec<u8> {
    let mut view = View::new(Assets::builtin());
    view.take(fixture(name)).unwrap();
    view.set_hud(layout);
    if modal {
        view.inventory_toggle();
    }
    let mut px = vec![0u8; w * h];
    view.render(&mut Canvas {
        width: w,
        height: h,
        pixels: &mut px,
    });
    px
}

/// The bar layout: three fixtures and the modal over it, at both sizes.
fn bar_lines() -> Vec<String> {
    let mut lines = Vec::new();
    for (name, modal) in [
        ("lit_room", false),
        ("shop", false),
        ("hands", false),
        ("inventory", true),
    ] {
        for (w, h) in [(320, 200), (640, 400)] {
            let px = framed(name, Layout::Bar, modal, w, h);
            lines.push(format!("bar {name} {h} {:016x}", fnv(&px)));
        }
    }
    lines
}

/// The bar leaves the picture alone: the frame's top rows are the world as
/// it renders at the viewport's own size, seen as wide as the whole frame
/// sees. The compass and the map are masked
/// by their boxes (hud.rs), which differ by design.
#[test]
fn the_picture_over_the_bar_is_the_world_at_that_size() {
    for name in ["lit_room", "shop"] {
        let (w, h) = (640usize, 400usize);
        let vh = nethacked_view::viewport(h).unwrap();
        let mut sc = fixture(name);
        sc.effects.clear();
        let mut view = View::new(Assets::builtin());
        view.set_hud(Layout::Bar);
        view.take(sc.clone()).unwrap();
        let mut bar = vec![0u8; w * h];
        view.render(&mut Canvas {
            width: w,
            height: h,
            pixels: &mut bar,
        });
        let mut world = vec![0u8; w * vh];
        let mut canvas = Canvas {
            width: w,
            height: vh,
            pixels: &mut world,
        };
        let cam = Camera::at(&sc, Dir8::N);
        render(&sc, &cam, view.assets(), 0, &mut canvas);
        let hud = |x: usize, y: usize| {
            (y < 76 && (w / 2 - 36..=w / 2 + 36).contains(&x)) || (y < 136 && x >= w - 136)
        };
        for y in 0..vh {
            for x in (0..w).filter(|&x| !hud(x, y)) {
                assert_eq!(bar[y * w + x], world[y * w + x], "{name} at {x}, {y}");
            }
        }
    }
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
    lines.extend(bar_lines());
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
fn there_are_seventeen_fixtures() {
    assert_eq!(fixture_names().len(), 17);
}
