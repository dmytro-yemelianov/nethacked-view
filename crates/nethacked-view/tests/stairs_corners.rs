//! Stairs have a volume and show from every side; a gap the hero may
//! squeeze through on the diagonal shows what is behind it.

use nethacked_scene::{Dir8, Scene};
use std::sync::OnceLock;

use nethacked_view::{render, sketch, Assets, Camera, Canvas};

const W: usize = 320;
const H: usize = 200;

fn draw(sc: &Scene, cam: &Camera) -> Vec<u8> {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    let assets = ASSETS.get_or_init(Assets::builtin);
    let mut pixels = vec![0u8; W * H];
    let mut canvas = Canvas {
        width: W,
        height: H,
        pixels: &mut pixels,
    };
    render(sc, cam, assets, 0, &mut canvas);
    pixels
}

fn differing(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).filter(|(a, b)| a != b).count()
}

/// How many pixels a gnome behind the gap changes, from `(x, y)` to the
/// north-east.
fn seen_through(theme: &str, map: &str, at: Option<(f32, f32)>) -> usize {
    let text = format!("theme {theme}\nmap\n{map}\nend\n");
    let without = sketch::parse(&text).unwrap();
    let with = sketch::parse(&format!("{text}mon 3 1 mon:gnome G 3\n")).unwrap();
    let mut cam = Camera::at(&with, Dir8::NE);
    if let Some((x, y)) = at {
        (cam.x, cam.y) = (x, y);
    }
    differing(&draw(&with, &cam), &draw(&without, &cam))
}

const WALLS: &str = "#####\n###.#\n#@###\n#####";
const GAP: &str = "#####\n##..#\n#@###\n#####";
const UNKNOWN: &str = "     \n  cc \n @   \n     ";
const DOOR: &str = "#####\n##-.#\n#@###\n#####";

#[test]
fn a_gap_on_the_diagonal_shows_what_is_behind_it() {
    assert!(seen_through("main", GAP, None) > 300);
    assert!(seen_through("mines", GAP, None) > 300);
    assert!(seen_through("main", UNKNOWN, None) > 300);
}

/// The hero by a wall, a doorway with no door on the diagonal: the wall's
/// corner hides nothing of the doorway.
#[test]
fn the_corner_of_one_wall_does_not_hide_the_way_past_it() {
    let past = "#####\n#...#\n#@#.#\n#####";
    let door = "#####\n#.-.#\n#@#.#\n#####";
    let behind = |map: &str| {
        let text = format!("map\n{map}\nend\n");
        let without = sketch::parse(&text).unwrap();
        let with = sketch::parse(&format!("{text}mon 3 1 mon:gnome G 3\n")).unwrap();
        let mut cam = Camera::at(&with, Dir8::NE);
        // From the square's middle, a little to the right of the corner.
        cam.angle += 0.12;
        cam.half_fov = 0.1;
        differing(&draw(&with, &cam), &draw(&without, &cam))
    };
    assert!(behind(past) > 300);
    assert_eq!(behind(door), 0);
}

#[test]
fn no_gap_where_the_hero_may_not_pass() {
    assert_eq!(seen_through("main", WALLS, None), 0);
    assert_eq!(seen_through("sokoban", GAP, None), 0);
    assert_eq!(seen_through("main", DOOR, None), 0);
}

#[test]
fn the_way_stays_open_while_the_eye_glides_through_the_gap() {
    for i in 0..=20 {
        let t = i as f32 / 20.0;
        let at = (1.5 + t, 2.5 - t);
        assert!(seen_through("main", GAP, Some(at)) > 300, "at {at:?}");
    }
}

#[test]
fn stairs_and_ladders_show_from_every_side() {
    let room = |c: char| {
        let text = "#######\n#.....#\n#.....#\n#..?..#\n#.....#\n#.....#\n#######";
        sketch::parse(&format!(
            "map\n{}\nend\nhero 1 1\n",
            text.replace('?', &c.to_string())
        ))
        .unwrap()
    };
    let bare = room('.');
    for c in ['<', '>', 'h', 'l'] {
        let sc = room(c);
        for (dir, x, y) in [
            (Dir8::N, 3.5, 5.5),
            (Dir8::S, 3.5, 1.5),
            (Dir8::E, 1.5, 3.5),
            (Dir8::W, 5.5, 3.5),
            (Dir8::NE, 1.5, 5.5),
        ] {
            let mut cam = Camera::at(&sc, dir);
            (cam.x, cam.y) = (x, y);
            let n = differing(&draw(&sc, &cam), &draw(&bare, &cam));
            assert!(n > 250, "{c} to the {dir:?}: {n} pixels");
        }
    }
}

/// The hero on stairs, or on bare ground, in the middle of a room.
fn on(c: char, mon: &str) -> Scene {
    let row = format!("#...{c}...#");
    let map = format!("#########\n#.......#\n#.......#\n{row}\n#.......#\n#.......#\n#########");
    sketch::parse(&format!("map\n{map}\nend\nhero 4 3\n{mon}")).unwrap()
}

/// The stairs lie on the ground and do not turn with the hero.
#[test]
fn the_stairs_underfoot_look_otherwise_from_every_side() {
    let shots = |c: char| -> Vec<Vec<u8>> {
        let sc = on(c, "");
        let all = Dir8::ALL.iter();
        all.map(|d| draw(&sc, &Camera::at(&sc, *d))).collect()
    };
    for c in ['<', '>', 'h', 'l'] {
        let px = shots(c);
        for (i, a) in px.iter().enumerate() {
            for (k, b) in px.iter().enumerate().skip(i + 1) {
                assert!(differing(a, b) > 2000, "{c}: {i} and {k}");
            }
        }
    }
}

/// Whatever comes at the hero on stairs is in sight, whichever way it is.
#[test]
fn stairs_underfoot_hide_nobody() {
    for c in ['<', '>', 'h', 'l'] {
        for dir in Dir8::ALL {
            let (dx, dy) = dir.delta();
            let mon = format!("mon {} {} mon:jackal d 3\n", 4 + dx, 3 + dy);
            let (sc, calm) = (on(c, &mon), on(c, ""));
            let cam = Camera::at(&sc, dir);
            let n = differing(&draw(&sc, &cam), &draw(&calm, &cam));
            assert!(n > 500, "{c} {dir:?}: {n}");
        }
    }
}

/// The eye leans as it comes over the stairs, and does not jump at the edge.
#[test]
fn the_eye_comes_onto_stairs_without_a_jump() {
    let sc = on('>', "");
    let bare = on('.', "");
    let at = |sc: &Scene, y: f32| {
        let mut cam = Camera::at(sc, Dir8::N);
        cam.y = y;
        draw(sc, &cam)
    };
    // At the edge the stairs are seen as from the next square.
    let edge = differing(&at(&sc, 4.001), &at(&sc, 3.999));
    assert!(edge < W * H / 20, "{edge}");
    assert!(differing(&at(&sc, 3.5), &at(&bare, 3.5)) > 5000);
}

/// Stairs by each wall of a room, seen from two squares into the room.
#[test]
fn a_flight_by_a_wall_opens_to_the_room() {
    let walls = [
        (Dir8::N, "#######\n#..?..#\n#.....#\n#.....#\n#######", 3, 1),
        (Dir8::S, "#######\n#.....#\n#.....#\n#..?..#\n#######", 3, 3),
        (
            Dir8::W,
            "######\n#....#\n#....#\n#?...#\n#....#\n######",
            1,
            3,
        ),
        (
            Dir8::E,
            "######\n#....#\n#....#\n#...?#\n#....#\n######",
            4,
            3,
        ),
    ];
    for c in ['<', '>'] {
        let mut changed = Vec::new();
        for (dir, map, x, y) in walls {
            let (dx, dy) = match dir {
                Dir8::N => (0.0, 2.0),
                Dir8::S => (0.0, -2.0),
                Dir8::W => (2.0, 0.0),
                _ => (-2.0, 0.0),
            };
            let of = |c: char| {
                let map = map.replace('?', &c.to_string());
                let sc = sketch::parse(&format!("map\n{map}\nend\nhero 1 1\n")).unwrap();
                let mut cam = Camera::at(&sc, dir);
                (cam.x, cam.y) = (x as f32 + 0.5 + dx, y as f32 + 0.5 + dy);
                draw(&sc, &cam)
            };
            changed.push(differing(&of(c), &of('.')) as i32);
        }
        // The same flight from the same side takes the same part of the picture.
        for n in &changed {
            assert!((n - changed[0]).abs() < changed[0] / 20, "{c}: {changed:?}");
        }
    }
}
