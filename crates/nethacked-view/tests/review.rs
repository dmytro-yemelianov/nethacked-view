//! Properties the review of W1 to W3 found missing: each fails without its fix.

mod common;
use common::*;
use nethacked_scene::{Dir8, Scene};
use nethacked_view::{render, sketch, Assets, Camera, Canvas, View};

fn scene(s: &str) -> Scene {
    let sc = sketch::parse(s).unwrap();
    sc.check().unwrap();
    sc
}

fn draw_on(sc: &Scene, d: Dir8, a: &Assets, fill: u8) -> Vec<u8> {
    let mut px = vec![fill; W * H];
    render(
        sc,
        &Camera::at(sc, d),
        a,
        0,
        &mut Canvas {
            width: W,
            height: H,
            pixels: &mut px,
        },
    );
    px
}

fn changed(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x != y).count()
}

const VOID: &str = "map\n#######\n#@.   #\n#######\nend\n";

#[test]
fn things_detected_on_unknown_ground_are_drawn() {
    let a = Assets::builtin();
    let base = draw(&scene(VOID), Dir8::E, &a);
    for extra in [
        "obj 3 1 obj:gem:white * 15",
        "trap 3 1 web",
        "trap 4 1 magic_portal",
        "trap 3 1 pit",
        "trap 3 1 hole",
        "trap 3 1 fire_trap",
    ] {
        let sc = scene(&format!("{VOID}{extra}\n"));
        let n = changed(&base, &draw(&sc, Dir8::E, &a));
        assert!(n > 50, "{extra}: {n} pixels");
    }
}

#[test]
fn a_creature_seen_inside_a_wall_is_drawn() {
    let a = Assets::builtin();
    let base = "map\n#######\n#@.#..#\n#######\nend\n";
    let without = draw(&scene(base), Dir8::E, &a);
    let with = draw(
        &scene(&format!("{base}mon 3 1 mon:xorn X 3 seen\n")),
        Dir8::E,
        &a,
    );
    assert!(changed(&without, &with) > 50);
}

#[test]
fn a_warning_behind_a_wall_is_drawn() {
    let a = Assets::builtin();
    let base = "map\n#######\n#@.#..#\n#######\nend\n";
    let without = draw(&scene(base), Dir8::E, &a);
    let warn = draw(
        &scene(&format!("{base}mon 4 1 mon:x x 1 warn 3\n")),
        Dir8::E,
        &a,
    );
    assert!(changed(&without, &warn) > 5);
}

/// A corridor with the wall `d` squares off, facing east.
fn corridor(d: usize, floor: char) -> Scene {
    let wall = "#".repeat(d + 3);
    let mid = format!("#@{}#", floor.to_string().repeat(d));
    let mut sc = scene(&format!("map\n{wall}\n{mid}\n{wall}\nend\n"));
    if floor == ',' {
        for c in &mut sc.cells {
            c.lit = false;
        }
    }
    sc
}

#[test]
fn a_remembered_square_is_darker_than_the_same_square_seen_at_every_distance() {
    let a = Assets::builtin();
    let sum = |px: &[u8]| px.iter().map(|&p| luma(&a, p) as u64).sum::<u64>();
    for floor in ['.', ','] {
        for d in 1..=20 {
            let seen = corridor(d, floor);
            let mut mem = seen.clone();
            for c in &mut mem.cells {
                c.seen = false;
            }
            let (s, m) = (
                sum(&draw(&seen, Dir8::E, &a)),
                sum(&draw(&mem, Dir8::E, &a)),
            );
            assert!(m < s, "{floor:?} at {d}: memory {m} is not under sight {s}");
        }
    }
}

#[test]
fn unknown_ground_is_an_opaque_black_block() {
    let a = Assets::builtin();
    let base = "map\n#.....#\n#@. ..#\n#.....#\nend\n";
    let plain = scene(base);
    // A creature beyond the unknown square, in plain sight of nobody.
    let beyond = scene(&format!("{base}mon 4 1 mon:gnome G 11\n"));
    // Start from a canvas the renderer must overwrite, not from zeros.
    let p = draw_on(&plain, Dir8::E, &a, 0xAA);
    let q = draw_on(&beyond, Dir8::E, &a, 0xAA);
    assert_eq!(p, q, "the unknown square lets sight through");
    for y in (H / 2 - 30)..(H / 2 + 30) {
        assert_eq!(p[y * W + W / 2], 0, "row {y}");
    }
}

#[test]
fn the_pieces_of_a_picture_are_each_drawn() {
    let a = Assets::builtin();
    let base = "map\n#######\n#@....#\n#######\nend\n";
    let plain = draw(&scene(base), Dir8::E, &a);
    let bars = draw(&scene("map\n#######\n#@.*..#\n#######\nend\n"), Dir8::E, &a);
    assert!(changed(&plain, &bars) > 200, "bars");
    let gas = draw(&scene(&format!("{base}gas 3 1\n")), Dir8::E, &a);
    assert!(changed(&plain, &gas) > 100, "gas");
    let warn = draw(
        &scene(&format!("{base}mon 4 1 mon:x x 1 warn 5\n")),
        Dir8::E,
        &a,
    );
    assert!(changed(&plain, &warn) > 5, "warning");
}

#[test]
fn effects_are_drawn_while_they_play() {
    for name in ["bouncing_ray", "explosion"] {
        let sc = fixture(name);
        let mut best = 0;
        for facing in Dir8::ALL {
            let mut v = View::new(Assets::builtin());
            v.take(sc.clone()).unwrap();
            v.set_facing(facing);
            let shot = |v: &View| {
                let mut px = vec![0u8; W * H];
                v.render_world(&mut Canvas {
                    width: W,
                    height: H,
                    pixels: &mut px,
                });
                px
            };
            v.tick(150);
            assert!(v.busy(), "{name} still plays");
            let during = shot(&v);
            v.skip_effects();
            best = best.max(changed(&during, &shot(&v)));
        }
        assert!(best > 30, "{name}: the effect is never drawn ({best})");
    }
}

#[test]
fn an_underwater_fog_hides_a_far_statue() {
    let a = Assets::builtin();
    let base = "map\n####################\n#@.................#\n####################\nend\n";
    let sc = scene(&format!("{base}underwater\nobj 17 1 statue:newt : 3\n"));
    let without = scene(&format!("{base}underwater\n"));
    let n = changed(&draw(&sc, Dir8::E, &a), &draw(&without, Dir8::E, &a));
    assert_eq!(n, 0, "a statue 16 squares off through the fog");
    let dry = scene(&format!("{base}obj 17 1 statue:newt : 3\n"));
    let dry0 = scene(base);
    assert!(changed(&draw(&dry, Dir8::E, &a), &draw(&dry0, Dir8::E, &a)) > 0);
}

#[test]
fn render_does_not_panic_on_short_cells() {
    let a = Assets::builtin();
    let mut sc = scene(ROOM);
    sc.cells.truncate(10);
    let _ = draw(&sc, Dir8::N, &a);
}

const ROOM: &str = "map\n#######\n#.....#\n#..@..#\n#######\nend\n";
