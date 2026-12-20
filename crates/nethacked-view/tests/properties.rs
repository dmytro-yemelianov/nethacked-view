//! What a picture must show, whatever its details.

mod common;
use common::*;
use nethacked_scene::Dir8;
use nethacked_view::{sketch, Assets};

fn scene(s: &str) -> nethacked_scene::Scene {
    let sc = sketch::parse(s).unwrap();
    sc.check().unwrap();
    sc
}

const ROOM: &str =
    "map\n#######\n#.....#\n#.....#\n#.....#\n#.....#\n#.....#\n#..@..#\n#######\nend\n";

#[test]
fn a_wall_straight_ahead_covers_the_middle_column() {
    let a = Assets::builtin();
    // A lava wall is the only thing in ramp 13 (and at full light it is itself).
    let sc = scene("map\n#WWWWW#\n#.....#\n#..@..#\n#######\nend\n");
    let px = draw(&sc, Dir8::N, &a);
    for y in (H / 2 - 50)..(H / 2 + 50) {
        assert_eq!(px[y * W + W / 2] >> 4, 13, "row {y}");
    }
}

#[test]
fn a_creature_straight_ahead_lands_in_the_middle_third() {
    let a = Assets::builtin();
    let empty = scene(ROOM);
    let with = scene(&format!("{ROOM}mon 3 2 mon:gnome G 11\n"));
    let (p0, p1) = (draw(&empty, Dir8::N, &a), draw(&with, Dir8::N, &a));
    let cols: Vec<usize> = (0..W)
        .filter(|&x| (0..H).any(|y| p0[y * W + x] != p1[y * W + x]))
        .collect();
    assert!(!cols.is_empty());
    assert!(
        cols.iter().all(|&x| (W / 3..2 * W / 3).contains(&x)),
        "{cols:?}"
    );
}

#[test]
fn unknown_ground_draws_black() {
    let a = Assets::builtin();
    let sc = scene("map\n#.....#\n.@.    \n#.....#\nend\n");
    let px = draw(&sc, Dir8::E, &a);
    // The unknown square is two squares off: a black block in the middle.
    for y in (H / 2 - 30)..(H / 2 + 30) {
        assert_eq!(px[y * W + W / 2], 0, "row {y}");
    }
}

#[test]
fn a_remembered_square_is_darker_than_the_same_square_seen() {
    let a = Assets::builtin();
    let seen = scene("map\n#######\n#.....#\n#..@..#\n#.....#\n#######\nend\n");
    let mut mem = seen.clone();
    for c in &mut mem.cells {
        c.seen = false;
    }
    let sum = |px: &[u8]| {
        px[W * H / 2..]
            .iter()
            .map(|&p| luma(&a, p) as u64)
            .sum::<u64>()
    };
    assert!(sum(&draw(&mem, Dir8::N, &a)) < sum(&draw(&seen, Dir8::N, &a)));
}

#[test]
fn a_detected_creature_shows_through_a_wall_and_a_seen_one_does_not() {
    let a = Assets::builtin();
    let base = "map\n#######\n#@.#..#\n#######\nend\n";
    let none = draw(&scene(base), Dir8::E, &a);
    let det = draw(
        &scene(&format!("{base}mon 4 1 mon:gnome G 11 detected\n")),
        Dir8::E,
        &a,
    );
    let seen = draw(
        &scene(&format!("{base}mon 4 1 mon:gnome G 11 seen\n")),
        Dir8::E,
        &a,
    );
    assert_ne!(none, det);
    assert_eq!(none, seen);
}

#[test]
fn the_same_input_gives_the_same_pixels_twice() {
    let a = Assets::builtin();
    let sc = fixture("lit_room");
    assert_eq!(draw(&sc, Dir8::NE, &a), draw(&sc, Dir8::NE, &a));
}

#[test]
fn the_view_depends_on_no_crate_of_the_game() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let deps = text.split("[dependencies]").nth(1).unwrap();
    let deps = deps.split("\n[").next().unwrap();
    for line in deps.lines() {
        let name = line.split('=').next().unwrap().trim();
        if name.starts_with("nethacked-") {
            assert_eq!(name, "nethacked-scene", "forbidden dependency {name}");
        }
    }
}
