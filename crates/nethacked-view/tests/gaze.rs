//! Looking down at what lies underfoot, and pointing at a square.

use nethacked_scene::{Dir8, Pos, Scene};
use nethacked_view::{sketch, Assets, Canvas, View};

const W: usize = 640;
const H: usize = 400;
const ROOM: &str = "#########\n#.......#\n#.......#\n#.......#\n#.......#\n#.......#\n#########";

fn room(more: &str) -> Scene {
    sketch::parse(&format!(
        "map\n{ROOM}\nend\nhero 4 3\nvitals 9 9 2 2 6 1 1 0\n{more}"
    ))
    .unwrap()
}

fn view(scene: Scene, d: Dir8) -> View {
    let mut v = View::new(Assets::builtin());
    v.take(scene).unwrap();
    v.set_facing(d);
    v
}

/// A scene in an engine that is there: its textures take long to make.
fn shown(v: &mut View, scene: Scene, d: Dir8, down: bool) -> Vec<u8> {
    v.reset();
    v.take(scene).unwrap();
    v.set_facing(d);
    v.look_down(down);
    v.tick(1000);
    frame(v)
}

fn frame(v: &mut View) -> Vec<u8> {
    let mut px = vec![0u8; W * H];
    v.render(&mut Canvas {
        width: W,
        height: H,
        pixels: &mut px,
    });
    px
}

fn differing(a: &[u8], b: &[u8]) -> Vec<(i32, i32)> {
    let at = |i: usize| ((i % W) as i32, (i / W) as i32);
    (0..a.len()).filter(|&i| a[i] != b[i]).map(at).collect()
}

const SWORD: &str = "obj 4 3 obj:weapon:long_sword ) 6\n";

#[test]
fn what_lies_underfoot_shows_when_the_hero_looks_down() {
    for d in Dir8::ALL {
        let (mut with, mut without) = (view(room(SWORD), d), view(room(""), d));
        let ahead = differing(&frame(&mut with), &frame(&mut without)).len();
        for v in [&mut with, &mut without] {
            v.look_down(true);
            assert!(v.busy());
            v.tick(1000);
            assert!(!v.busy());
        }
        let down = differing(&frame(&mut with), &frame(&mut without)).len();
        assert!(down > ahead + 2000, "{d:?}: {ahead} {down}");
    }
}

#[test]
fn the_eye_comes_back_as_it_was() {
    let mut v = view(room(SWORD), Dir8::N);
    let before = frame(&mut v);
    v.look_down(true);
    v.tick(1000);
    assert_ne!(frame(&mut v), before);
    v.look_down(false);
    v.tick(1000);
    let clock = view(room(SWORD), Dir8::N);
    let mut same = clock;
    same.tick(1000);
    same.tick(1000);
    assert_eq!(frame(&mut v), frame(&mut same));
}

#[test]
fn a_step_looks_up_and_drops_the_mark() {
    let mut v = view(room(""), Dir8::N);
    v.look_down(true);
    v.set_mark(Some(Pos::new(4, 2)), true);
    v.tick(1000);
    let mut next = room("");
    next.seq += 1;
    next.turn += 1;
    next.hero.at = Pos::new(4, 2);
    let mut plain = view(room(""), Dir8::N);
    plain.tick(1000);
    for v in [&mut v, &mut plain] {
        v.take(next.clone()).unwrap();
        v.tick(1000);
    }
    assert_eq!(frame(&mut v), frame(&mut plain));
}

/// Pointing at the middle of what a creature adds to the picture finds its
/// square, however the hero looks.
#[test]
fn a_creature_under_the_pointer_is_its_square() {
    let mut v = view(room(""), Dir8::N);
    for down in [false, true] {
        for d in Dir8::ALL {
            let empty = shown(&mut v, room(""), d, down);
            let mut met = 0;
            for (x, y) in (1..8).step_by(3).flat_map(|x| (1..6).map(move |y| (x, y))) {
                if (x, y) == (4, 3) {
                    continue;
                }
                let gnome = format!("mon {x} {y} mon:gnome G 3\n");
                let px = shown(&mut v, room(&gnome), d, down);
                // Off the bar and the map: only the picture.
                let seen = differing(&px, &empty);
                let seen: Vec<_> = seen
                    .into_iter()
                    .filter(|&(x, y)| y < 336 && !(x > 490 && y < 140))
                    .collect();
                if seen.len() < 60 {
                    continue;
                }
                met += 1;
                // Some forty points of it, spread evenly; the outermost column
                // of a thing may round either way.
                let seen: Vec<_> = seen.iter().step_by(seen.len() / 40 + 1).collect();
                let at = Some(Pos::new(x, y));
                let hits = seen
                    .iter()
                    .filter(|p| v.square_at(W, H, p.0, p.1) == at)
                    .count();
                assert!(
                    hits * 10 > seen.len() * 8,
                    "{d:?} {down} {x},{y}: {hits} of {}",
                    seen.len()
                );
            }
            assert!(met >= 2, "{d:?} {down}: {met}");
        }
    }
}

#[test]
fn walls_ground_and_the_bar_under_the_pointer() {
    let mut v = view(room(""), Dir8::N);
    assert_eq!(v.square_at(W, H, 320, 168), Some(Pos::new(4, 0)));
    assert_eq!(v.square_at(W, H, 320, 330), Some(Pos::new(4, 1)));
    assert_eq!(v.square_at(W, H, 320, 390), None);
    assert_eq!(v.square_at(W, H, -1, 20), None);
    v.look_down(true);
    v.tick(1000);
    assert_eq!(v.square_at(W, H, 320, 250), Some(Pos::new(4, 3)));
    assert_eq!(v.square_at(W, H, 320, 110), Some(Pos::new(4, 2)));
}

/// Every square that is pointed at comes into the picture, framed, and the
/// frame lies on it.
#[test]
fn a_marked_square_is_looked_at() {
    let mut v = view(room(""), Dir8::N);
    let yellow = v.assets().c16[11];
    let ink = |px: &[u8]| px.iter().filter(|&&c| c == yellow).count();
    let usual = ink(&frame(&mut v));
    for (x, y) in (0..9).flat_map(|x| (0..7).map(move |y| (x, y))) {
        let at = Pos::new(x, y);
        v.set_mark(Some(at), true);
        v.tick(1000);
        let framed = frame(&mut v);
        assert_eq!(v.facing(), Dir8::N);
        let near = at.touches(Pos::new(4, 3));
        if near {
            let row = if at == Pos::new(4, 3) { 250 } else { 110 };
            assert_eq!(v.square_at(W, H, 320, row), Some(at), "{at:?}");
        }
        assert!(ink(&framed) > usual + 60, "{at:?}");
    }
    v.set_mark(None, true);
    v.tick(1000);
    let mut turned = view(room(""), Dir8::N);
    turned.tick(1000);
    let (a, b) = (v.eye().2, turned.eye().2);
    assert!(
        ((a - b) / std::f32::consts::TAU).fract().abs() < 1e-3,
        "{a} {b}"
    );
}

#[test]
fn a_frame_under_the_pointer_moves_nothing() {
    let mut v = view(room(""), Dir8::N);
    let before = frame(&mut v);
    for (x, y) in [(3, 1), (4, 1), (6, 5)] {
        v.set_mark(Some(Pos::new(x, y)), false);
        assert!(!v.busy());
        let changed = differing(&before, &frame(&mut v)).len();
        // The last is behind the hero: nothing of it shows.
        assert_eq!(changed > 100, y == 1, "{x},{y}: {changed}");
        assert!(changed < 8000);
    }
}

/// The eye that looks down is behind the hero: in the wall, when the hero has
/// their back to it.
#[test]
fn walls_behind_the_hero_hide_nothing() {
    let mut v = View::new(Assets::builtin());
    let mut seen = |x: u16, y: u16, d: Dir8| {
        let at = |more: &str| {
            let s = format!("map\n{ROOM}\nend\nhero {x} {y}\nvitals 9 9 2 2 6 1 1 0\n{more}");
            sketch::parse(&s).unwrap()
        };
        let sword = format!("obj {x} {y} obj:weapon:long_sword ) 6\n");
        let with = shown(&mut v, at(&sword), d, true);
        differing(&with, &shown(&mut v, at(""), d, true)).len()
    };
    let whole = seen(4, 3, Dir8::N);
    for d in Dir8::ALL {
        for (x, y) in [(1, 5), (7, 1), (4, 5)] {
            let n = seen(x, y, d);
            assert!(n * 10 >= whole * 9, "{x},{y} {d:?}: {n} of {whole}");
        }
    }
}

#[test]
fn a_creature_behind_the_hero_is_not_in_the_way() {
    let mut v = View::new(Assets::builtin());
    let pet = room("mon 4 4 mon:kitten f 15 pet track 5\n");
    let with = shown(&mut v, pet, Dir8::N, true);
    let without = shown(&mut v, room(""), Dir8::N, true);
    let world = |p: &(i32, i32)| p.0 < 480 && p.1 < 320;
    assert_eq!(
        differing(&with, &without).into_iter().filter(world).count(),
        0
    );
}
