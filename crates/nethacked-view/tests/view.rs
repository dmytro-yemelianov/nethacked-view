//! The view's motion: facing, steps, tweens, cuts, effects.

mod common;
use common::fixture;
use nethacked_scene::{Dir8, Effect, Pos, Ray, Scene, Terrain};
use nethacked_view::{Assets, Canvas, Layout, Rel, View};

fn view_of(s: Scene) -> View {
    let mut v = View::new(Assets::builtin());
    v.take(s).unwrap();
    v
}

fn next(s: &Scene) -> Scene {
    let mut n = s.clone();
    n.seq += 1;
    n.turn += 1;
    n
}

#[test]
fn the_hero_glides_to_a_neighbour_in_180_ms() {
    let a = fixture("lit_room");
    let mut b = next(&a);
    b.hero.at = Pos::new(a.hero.at.x + 1, a.hero.at.y);
    let mut v = view_of(a.clone());
    let x0 = v.eye().0;
    v.take(b).unwrap();
    assert!(v.busy());
    v.tick(90);
    assert!(
        (v.eye().0 - (x0 + 0.5)).abs() < 1e-4,
        "middle: {}",
        v.eye().0
    );
    v.tick(89);
    assert!(v.busy());
    v.tick(1);
    assert!((v.eye().0 - (x0 + 1.0)).abs() < 1e-4);
    assert!(!v.busy());
}

#[test]
fn a_jump_and_a_new_level_cut() {
    let a = fixture("lit_room");
    let mut far = next(&a);
    far.hero.at = Pos::new(a.hero.at.x + 3, a.hero.at.y);
    let mut v = view_of(a.clone());
    v.take(far.clone()).unwrap();
    assert!(!v.busy());
    assert_eq!(v.eye().0, far.hero.at.x as f32 + 0.5);
    let mut other = next(&far);
    other.level.key += 1;
    other.hero.at = Pos::new(far.hero.at.x + 1, far.hero.at.y);
    v.take(other.clone()).unwrap();
    assert!(!v.busy(), "a new level key cuts the glide");
    assert_eq!(v.eye().0, other.hero.at.x as f32 + 0.5);
}

#[test]
fn a_turn_glides_in_180_ms_and_costs_no_direction() {
    let mut v = view_of(fixture("lit_room"));
    let a0 = v.eye().2;
    v.turn(2);
    assert_eq!(v.facing(), Dir8::E);
    assert!(v.busy());
    v.tick(90);
    assert!((v.eye().2 - (a0 + std::f32::consts::FRAC_PI_4)).abs() < 1e-4);
    v.tick(89);
    assert!(v.busy());
    v.tick(1);
    assert!((v.eye().2 - Dir8::E.angle()).abs() < 1e-4);
    assert!(!v.busy());
    v.turn(-4);
    assert_eq!(v.facing(), Dir8::W);
}

#[test]
fn step_gives_the_compass_direction_for_every_facing_and_key() {
    let mut v = view_of(fixture("lit_room"));
    let rels = [
        (Rel::Forward, 0),
        (Rel::ForwardRight, 1),
        (Rel::Right, 2),
        (Rel::BackRight, 3),
        (Rel::Back, 4),
        (Rel::BackLeft, -3),
        (Rel::Left, -2),
        (Rel::ForwardLeft, -1),
    ];
    for f in Dir8::ALL {
        v.set_facing(f);
        for (rel, e) in rels {
            assert_eq!(v.step(rel), f.turned(e), "{f:?} {rel:?}");
        }
    }
    v.set_facing(Dir8::N);
    assert_eq!(v.step(Rel::Left), Dir8::W);
    assert_eq!(v.step(Rel::BackRight), Dir8::SE);
    assert_eq!(v.step(Rel::BackLeft), Dir8::SW);
}

#[test]
fn creatures_glide_only_by_track() {
    let a = fixture("lit_room");
    let mut b = next(&a);
    for c in &mut b.creatures {
        if c.track == Some(5) {
            c.at = Pos::new(c.at.x + 1, c.at.y);
        }
    }
    let mut v = view_of(a.clone());
    v.take(b).unwrap();
    assert!(v.busy(), "the kitten has a track");
    v.tick(179);
    assert!(v.busy());
    v.tick(1);
    assert!(!v.busy());
    // The gnome has none: it moves with no glide.
    let mut c = next(&a);
    for m in &mut c.creatures {
        if m.track.is_none() {
            m.at = Pos::new(m.at.x + 1, m.at.y);
        }
    }
    let mut v = view_of(a);
    v.take(c).unwrap();
    assert!(!v.busy());
}

#[test]
fn a_door_swings_in_300_ms() {
    let mut a = fixture("lit_room");
    let door = Pos::new(19, 5);
    assert!(matches!(
        a.cell(door).unwrap().terrain,
        Some(Terrain::Door { open: false, .. })
    ));
    let mut b = next(&a);
    if let Some(Terrain::Door { open, .. }) = &mut b.cell_mut(door).unwrap().terrain {
        *open = true;
    }
    a.seq = 1;
    let mut v = view_of(a);
    v.take(b).unwrap();
    assert!(v.busy());
    v.tick(299);
    assert!(v.busy());
    v.tick(1);
    assert!(!v.busy());
}

fn with_effects(s: &Scene) -> Scene {
    let mut n = next(s);
    let path: Vec<Pos> = (1..9).map(|x| Pos::new(x, 3)).collect();
    n.effects = vec![Effect::Beam {
        ray: Ray::Fire,
        path,
    }];
    n
}

#[test]
fn effects_play_first_then_the_scene_shows() {
    let a = fixture("lit_room");
    let mut b = with_effects(&a);
    b.hero.at = Pos::new(a.hero.at.x + 1, a.hero.at.y);
    let mut v = view_of(a.clone());
    v.take(b.clone()).unwrap();
    assert!(v.busy());
    assert_eq!(v.scene().unwrap().seq, a.seq, "the old scene still shows");
    v.tick(100);
    assert_eq!(v.scene().unwrap().seq, a.seq);
    v.tick(400);
    assert_eq!(v.scene().unwrap().seq, b.seq);
}

#[test]
fn effects_are_capped_and_can_be_skipped() {
    let a = fixture("lit_room");
    let mut b = next(&a);
    let path: Vec<Pos> = (0..18).map(|x| Pos::new(x, 3)).collect();
    b.effects = vec![
        Effect::Beam {
            ray: Ray::Cold,
            path: path.clone()
        };
        6
    ];
    let mut v = view_of(a.clone());
    v.take(b.clone()).unwrap();
    v.tick(1499);
    assert!(v.busy());
    v.tick(1);
    assert!(!v.busy());
    assert_eq!(v.scene().unwrap().seq, b.seq);
    let mut c = next(&b);
    c.effects = b.effects.clone();
    v.take(c.clone()).unwrap();
    assert!(v.busy());
    v.skip_effects();
    assert!(!v.busy());
    assert_eq!(v.scene().unwrap().seq, c.seq);
}

#[test]
fn a_scene_that_breaks_the_rules_is_refused() {
    let a = fixture("lit_room");
    let mut v = view_of(a.clone());
    assert!(v.take(a.clone()).is_err(), "seq must grow");
    let mut bad = next(&a);
    bad.contract = nethacked_scene::CONTRACT + 1;
    assert!(v.take(bad).is_err());
    assert_eq!(v.scene().unwrap().seq, a.seq);
}

#[test]
fn the_hud_draws_bars_a_compass_and_a_map() {
    let mut v = view_of(fixture("lit_room"));
    let shot = |v: &mut View, hud: bool| {
        let mut px = vec![0u8; 640 * 400];
        let mut c = Canvas {
            width: 640,
            height: 400,
            pixels: &mut px,
        };
        if hud {
            v.render(&mut c);
        } else {
            v.render_world(&mut c);
        }
        px
    };
    v.set_facing(Dir8::E);
    let px = shot(&mut v, true);
    // The HP bar's label sits at the bottom left: white pixels there.
    let white = v.assets().c16[15];
    assert!((380..400).any(|y| (0..120).any(|x| px[y * 640 + x] == white)));
    assert!(
        (356..366).any(|y| (570..596).any(|x| px[y * 640 + x] == white)),
        "the compass's mark, in the bar"
    );
    // The map: the top right corner, 21 cells of 6 pixels. It differs from
    // the bare world all over, and its middle holds the white arrow.
    let world = shot(&mut v, false);
    let area = |p: &[u8]| -> Vec<u8> {
        (6..132)
            .flat_map(|y| (508..634).map(move |x| (y, x)))
            .map(|(y, x)| p[y * 640 + x])
            .collect()
    };
    let diff = area(&px)
        .iter()
        .zip(area(&world))
        .filter(|(a, b)| **a != *b)
        .count();
    assert!(diff > 5000, "the minimap covers {diff} pixels");
    let (cx, cy) = (571usize, 69usize);
    let arrow = |p: &[u8]| {
        (cy - 8..cy + 8)
            .flat_map(|y| (cx - 8..cx + 8).map(move |x| (y, x)))
            .filter(|&(y, x)| p[y * 640 + x] == white)
            .count()
    };
    assert!(arrow(&px) > 10, "the hero's arrow");
    // Turning turns the arrow: the pixels differ between two facings.
    v.set_facing(Dir8::N);
    let n = shot(&mut v, true);
    let hud_only = |p: &[u8]| {
        (cy - 8..cy + 8)
            .flat_map(|y| (cx - 8..cx + 8).map(move |x| p[y * 640 + x] == white))
            .collect::<Vec<bool>>()
    };
    assert_ne!(hud_only(&px), hud_only(&n));
}

fn blocked(s: &Scene, x: i32, y: i32) -> bool {
    x < 0
        || y < 0
        || s.cell(Pos::new(x as u16, y as u16))
            .and_then(|c| c.terrain)
            .is_none_or(|t| t.blocks_sight())
}

/// A walk of `n` steps over open squares, from the hero, by a fixed sequence.
fn walk(s: &Scene, n: usize) -> Vec<Pos> {
    let (mut x, mut y) = (s.hero.at.x as i32, s.hero.at.y as i32);
    let (mut out, mut r) = (Vec::new(), 12345u32);
    while out.len() < n {
        r = r.wrapping_mul(1664525).wrapping_add(1013904223);
        let d = Dir8::ALL[(r >> 24) as usize % 8].delta();
        let (nx, ny) = (x + d.0, y + d.1);
        if !blocked(s, nx, ny) && !blocked(s, x + d.0, y) && !blocked(s, x, y + d.1) {
            (x, y) = (nx, ny);
            out.push(Pos::new(x as u16, y as u16));
        }
    }
    out
}

#[test]
fn a_held_key_keeps_the_eye_on_the_hero_s_way() {
    for name in ["lit_room", "mines"] {
        for gap in [33u32, 40, 60] {
            let a = fixture(name);
            let mut v = view_of(a.clone());
            let mut cur = a.clone();
            for p in walk(&a, 40) {
                cur = next(&cur);
                cur.hero.at = p;
                v.take(cur.clone()).unwrap();
                let mut t = 0;
                while t < gap {
                    v.tick(16.min(gap - t));
                    t += 16;
                    let (ex, ey, _) = v.eye();
                    assert!(
                        !blocked(&a, ex.floor() as i32, ey.floor() as i32),
                        "{name} at {gap} ms: the eye is in a wall at ({ex}, {ey}), hero {p:?}"
                    );
                    let lag = (ex - (p.x as f32 + 0.5))
                        .abs()
                        .max((ey - (p.y as f32 + 0.5)).abs());
                    assert!(
                        lag < 4.0,
                        "{name} at {gap} ms: the eye is {lag} squares behind"
                    );
                }
            }
            v.tick(2000);
            assert!(!v.busy());
            let (ex, ey, _) = v.eye();
            assert_eq!(
                (ex, ey),
                (cur.hero.at.x as f32 + 0.5, cur.hero.at.y as f32 + 0.5)
            );
        }
    }
}

/// A held key gives a step or a turn every 120 ms: the picture goes on at an
/// even pace, with no stop at each square, whatever the screen's rate.
#[test]
fn a_held_key_is_one_motion() {
    let a = fixture("lit_room");
    for us in [16_667u32, 8_333, 6_944] {
        for turning in [false, true] {
            let mut v = view_of(a.clone());
            let mut cur = a.clone();
            let (mut ways, mut gone) = (Vec::new(), 0u32);
            let where_now = |v: &View| if turning { v.eye().2 } else { v.eye().0 };
            for step in 0..6u32 {
                if turning {
                    v.turn(1);
                } else {
                    cur = next(&cur);
                    // To and fro would brake: one way only.
                    cur.hero.at.x += 1;
                    v.take(cur.clone()).unwrap();
                }
                while gone < (step + 1) * 120_000 {
                    let from = where_now(&v);
                    v.tick_us(us);
                    gone += us;
                    if step > 0 {
                        ways.push(where_now(&v) - from);
                    }
                }
            }
            let most = ways.iter().copied().fold(f32::MIN, f32::max);
            let least = ways.iter().copied().fold(f32::MAX, f32::min);
            assert!(
                least > 0.6 * most,
                "{us} us, turning {turning}: {least} to {most}"
            );
        }
    }
}

#[test]
fn a_scene_where_the_hero_stays_keeps_the_glides_running() {
    let a = fixture("mines");
    let kitten = |s: &mut Scene, at: Pos| {
        s.creatures.clear();
        s.creatures.push(nethacked_scene::Creature {
            at,
            sense: nethacked_scene::Sense::Seen,
            look: Some(nethacked_scene::Look::new("mon:kitten", 'f', 7)),
            pet: true,
            ridden: false,
            track: Some(5),
        });
    };
    let mut b = next(&a);
    kitten(&mut b, Pos::new(5, 5));
    let mut v = view_of(b.clone());
    let mut c = next(&b);
    c.hero.at = Pos::new(b.hero.at.x + 1, b.hero.at.y);
    kitten(&mut c, Pos::new(6, 5));
    v.take(c.clone()).unwrap();
    v.tick(30);
    let mid = v.eye().0;
    assert!(mid > b.hero.at.x as f32 + 0.5 && mid < c.hero.at.x as f32 + 0.5);
    // A search: nothing moves, a scene comes.
    let mut d = next(&c);
    kitten(&mut d, Pos::new(6, 5));
    v.take(d.clone()).unwrap();
    assert!(v.busy(), "the glides go on");
    assert_eq!(v.eye().0, mid, "no jump");
    v.tick(150);
    assert!(!v.busy());
    assert_eq!(v.eye().0, d.hero.at.x as f32 + 0.5);
}

#[test]
fn a_long_effect_list_still_takes_at_most_a_second_and_a_half() {
    let a = fixture("lit_room");
    for n in [100usize, 1500, 3000, 6000] {
        let mut b = next(&a);
        b.effects = vec![Effect::Shield { at: a.hero.at }; n];
        let mut v = view_of(a.clone());
        v.take(b).unwrap();
        let mut ms = 0;
        while v.busy() {
            v.tick(1);
            ms += 1;
            assert!(ms <= 1500, "{n} effects play over {ms} ms");
        }
    }
}

#[test]
fn a_huge_tick_neither_panics_nor_rewinds() {
    let a = fixture("lit_room");
    let mut b = next(&a);
    b.hero.at = Pos::new(a.hero.at.x + 1, a.hero.at.y);
    let mut v = view_of(a);
    v.take(b.clone()).unwrap();
    v.tick(10);
    v.tick(u32::MAX - 3);
    assert!(!v.busy());
    assert_eq!(v.eye().0, b.hero.at.x as f32 + 0.5);
    let mut v = view_of(fixture("bouncing_ray"));
    v.tick(10);
    v.tick(u32::MAX - 3);
    assert!(!v.busy(), "the effect ended");
}

#[test]
fn a_canvas_too_small_is_left_alone() {
    let mut v = view_of(fixture("lit_room"));
    let mut px = [7u8; 100];
    v.render(&mut Canvas {
        width: 640,
        height: 400,
        pixels: &mut px,
    });
    assert!(px.iter().all(|&p| p == 7));
}

#[test]
fn a_page_may_turn_the_small_map_off() {
    for layout in [Layout::Bar, Layout::Overlay] {
        let mut v = View::new(Assets::builtin());
        v.take(fixture("lit_room")).unwrap();
        v.set_hud(layout);
        let mut draw = |map: bool| {
            v.set_map(map);
            let mut px = vec![0u8; 320 * 200];
            v.render(&mut Canvas {
                width: 320,
                height: 200,
                pixels: &mut px,
            });
            px
        };
        let (with, without) = (draw(true), draw(false));
        let moved: Vec<usize> = (0..with.len()).filter(|&i| with[i] != without[i]).collect();
        assert!(!moved.is_empty());
        // Only the picture's top right corner.
        assert!(moved.iter().all(|i| i % 320 > 240 && i / 320 < 70));
    }
}
