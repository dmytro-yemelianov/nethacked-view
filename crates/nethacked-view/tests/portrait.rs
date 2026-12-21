//! The portrait in the status bar: its processing and its drawing.

use nethacked_view::art_proc::{process_portrait, EYES};
use nethacked_view::{sketch, Assets, Canvas, Layout, View};

/// A picture whose every row has its own grey.
fn rows(side: u32) -> Vec<u8> {
    (0..side * side)
        .flat_map(|i| {
            let g = (i / side * 2) as u8;
            [g, g, g, 255]
        })
        .collect()
}

#[test]
fn a_portraits_eyes_slide_to_their_row_and_no_edge_blends() {
    let src = rows(128);
    let at = |px: &[u8], row: usize| px[row * 64 * 4];
    let still = process_portrait(128, 128, &src, 64, EYES);
    let low = process_portrait(128, 128, &src, 64, EYES + 7);
    assert_eq!(at(&low, 32), at(&still, 39));
    assert_eq!(at(&low, 63), 254, "the last row fills the bottom");
    assert!(at(&still, 0) < 4, "the bottom does not show at the top");
}

/// A view in the bar layout, with one flat picture for each key.
fn view() -> View {
    let mut assets = Assets::builtin();
    let flesh = [200, 150, 120, 255].repeat(64 * 64);
    for key in ["hero:wizard:elf", "hero:wizard:elf#f", "mon:red dragon"] {
        assets.add_art(key, 64, 64, &flesh).expect("art");
    }
    let mut view = View::new(assets);
    view.set_hud(Layout::Bar);
    view
}

fn bar(view: &mut View, face: &str, hp: i32) -> Vec<u8> {
    let text = format!("map\n###\n#@#\n###\nend\n{face}\nvitals {hp} 20 4 4 5 4 3 300\n");
    let scene = sketch::parse(&text).expect("a scene");
    view.reset();
    view.take(scene).expect("taken");
    let mut px = vec![0; 640 * 400];
    view.render(&mut Canvas {
        width: 640,
        height: 400,
        pixels: &mut px,
    });
    px
}

/// The middle panel's pixels in the palette's red ramp.
fn red(px: &[u8]) -> usize {
    (358..396)
        .flat_map(|y| (292..348).map(move |x| px[y * 640 + x]))
        .filter(|c| c / 16 == 2)
        .count()
}

#[test]
fn a_heros_portrait_bleeds_as_life_goes_and_a_monsters_does_not() {
    let mut v = view();
    let hero = "face hero:wizard:elf @ 15";
    let seen: Vec<usize> = [20, 14, 9, 3]
        .map(|hp| red(&bar(&mut v, hero, hp)))
        .to_vec();
    assert_eq!(seen[0], 0, "whole");
    assert!(seen.windows(2).all(|w| w[0] < w[1]), "{seen:?}");
    let dragon = "face mon:red_dragon D 1";
    let whole = red(&bar(&mut v, dragon, 20));
    assert_eq!(red(&bar(&mut v, dragon, 3)), whole);
}
