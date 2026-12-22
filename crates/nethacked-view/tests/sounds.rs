//! What the hero hears: which sounds, when, how loud and on which side.

mod common;
use common::*;
use nethacked_scene::{Axis, Blast, Condition, Dir8, Effect, Look, Pos, Ray, Scene, Terrain};
use nethacked_view::{Assets, View, SOUND_KEYS};

fn view_of(s: &Scene) -> View {
    let mut v = View::new(Assets::builtin());
    v.take(s.clone()).unwrap();
    v
}

fn next(s: &Scene) -> Scene {
    let mut n = s.clone();
    n.seq += 1;
    n.turn += 1;
    n.effects.clear();
    n
}

fn keys(v: &mut View) -> Vec<&'static str> {
    v.take_sounds().iter().map(|h| h.key).collect()
}

/// The scene after `a`, the hero `dx` squares to the east.
fn walked(a: &Scene, dx: i32) -> Scene {
    let mut b = next(a);
    b.hero.at.x = (a.hero.at.x as i32 + dx) as u16;
    b
}

fn beam(ray: Ray) -> Effect {
    Effect::Beam {
        ray,
        path: (1..9).map(|x| Pos::new(x, 3)).collect(),
    }
}

/// A creature is struck, then killed, then the hero is struck.
fn blows(a: &Scene) -> Scene {
    let mut b = next(a);
    let at = a.creatures[0].at;
    let strike = |at, lethal| Effect::Strike { at, lethal };
    b.effects = vec![
        strike(at, false),
        strike(at, true),
        strike(a.hero.at, false),
    ];
    b
}

#[test]
fn a_step_sounds_once() {
    let a = fixture("lit_room");
    let mut v = view_of(&a);
    assert!(keys(&mut v).is_empty(), "the first scene is no step");
    v.take(walked(&a, 1)).unwrap();
    assert_eq!(keys(&mut v), ["step"]);
    v.tick(500);
    assert!(keys(&mut v).is_empty());
}

/// A game may send a run's squares all at once; the eye walks them one by one.
#[test]
fn a_run_sounds_step_by_step() {
    let mut s = fixture("lit_room");
    let mut v = view_of(&s);
    for _ in 0..5 {
        s = walked(&s, 1);
        v.take(s.clone()).unwrap();
    }
    assert_eq!(keys(&mut v), ["step"]);
    let mut heard = 1;
    while v.busy() {
        v.tick(8);
        let now = keys(&mut v).len();
        assert!(now <= 1, "steps on top of one another");
        heard += now;
    }
    assert_eq!(heard, 5);
}

#[test]
fn a_jump_cuts_the_steps_owed() {
    let a = fixture("lit_room");
    let mut v = view_of(&a);
    let b = walked(&walked(&a, 1), 1);
    v.take(walked(&a, 1)).unwrap();
    v.take(b.clone()).unwrap();
    assert_eq!(keys(&mut v), ["step"]);
    v.take(walked(&b, -5)).unwrap();
    v.tick(500);
    assert!(keys(&mut v).is_empty());
}

#[test]
fn no_step_without_feet_on_the_ground() {
    let a = fixture("lit_room");
    let silent = |why: &str, change: &dyn Fn(&mut Scene)| {
        let mut b = walked(&a, 1);
        change(&mut b);
        let mut v = view_of(&a);
        v.take(b).unwrap();
        assert!(keys(&mut v).is_empty(), "{why}");
    };
    silent("levitating", &|s| s.hero.levitating = true);
    silent("under water", &|s| s.hero.underwater = true);
    silent("engulfed", &|s| {
        s.hero.engulfed = Some(Look::new("mon:ochre jelly", 'j', 3))
    });
    silent("flying", &|s| s.hud.conditions.push(Condition::Flying));
    silent("a jump", &|s| s.hero.at.x += 1);
    silent("another level", &|s| s.level.key += 1);
}

#[test]
fn a_door_in_sight_sounds() {
    let door = |s: &Scene, open, seen| {
        let mut n = next(s);
        let c = n.cell_mut(Pos::new(0, 5)).unwrap();
        c.terrain = Some(Terrain::Door {
            open,
            wall: Axis::NorthSouth,
        });
        c.seen = seen;
        n
    };
    let shut = door(&fixture("lit_room"), false, true);
    let mut v = view_of(&shut);
    let open = door(&shut, true, true);
    v.take(open.clone()).unwrap();
    assert_eq!(keys(&mut v), ["door_open"]);
    v.take(door(&open, false, true)).unwrap();
    assert_eq!(keys(&mut v), ["door_close"]);
    let mut v = view_of(&shut);
    v.take(door(&shut, true, false)).unwrap();
    assert!(keys(&mut v).is_empty(), "out of sight");
    // It opened while the hero was away: coming back shows it, no more.
    let away = door(&shut, false, false);
    let mut v = view_of(&away);
    v.take(door(&away, true, true)).unwrap();
    assert!(keys(&mut v).is_empty(), "found open");
}

#[test]
fn blows_sound_in_their_turn() {
    let a = fixture("lit_room");
    let mut v = view_of(&a);
    v.take(blows(&a)).unwrap();
    assert_eq!(keys(&mut v), ["hit"]);
    v.tick(70);
    assert_eq!(keys(&mut v), ["kill"]);
    v.tick(70);
    assert_eq!(keys(&mut v), ["hurt"]);
    v.tick(2000);
    assert!(keys(&mut v).is_empty());
}

#[test]
fn a_long_frame_loses_no_blow() {
    let a = fixture("lit_room");
    let mut v = view_of(&a);
    v.take(blows(&a)).unwrap();
    v.tick(2000);
    assert_eq!(keys(&mut v), ["hit", "kill", "hurt"]);
}

#[test]
fn skipping_drops_what_has_not_begun() {
    let a = fixture("lit_room");
    let mut b = next(&a);
    let boom = |blast| Effect::Explosion {
        blast,
        at: Pos::new(5, 3),
    };
    b.effects = vec![boom(Blast::Fiery), boom(Blast::Frosty)];
    let mut v = view_of(&a);
    v.take(b).unwrap();
    v.skip_effects();
    v.tick(2000);
    assert_eq!(keys(&mut v), ["blast_fiery"]);
}

#[test]
fn a_redrawn_scene_sounds_once() {
    let a = fixture("lit_room");
    let mut b = next(&a);
    b.effects = vec![beam(Ray::Fire)];
    let mut v = view_of(&a);
    v.take(b.clone()).unwrap();
    v.tick(50);
    let mut again = next(&b);
    again.turn = b.turn;
    v.take(again).unwrap();
    v.tick(2000);
    assert_eq!(keys(&mut v), ["beam_fire"]);
}

#[test]
fn a_deaf_hero_hears_nothing() {
    let a = fixture("lit_room");
    let mut b = walked(&a, 1);
    b.hud.conditions.push(Condition::Deaf);
    b.effects = vec![beam(Ray::Fire)];
    let mut v = view_of(&a);
    v.take(b).unwrap();
    v.tick(2000);
    assert!(keys(&mut v).is_empty());
}

#[test]
fn the_side_and_the_distance_are_heard() {
    let a = fixture("lit_room");
    let mut b = next(&a);
    b.effects = vec![Effect::Explosion {
        blast: Blast::Fiery,
        at: Pos::new(a.hero.at.x + 5, a.hero.at.y),
    }];
    for (facing, pan) in [(Dir8::N, 0.8), (Dir8::S, -0.8), (Dir8::E, 0.0)] {
        let mut v = view_of(&a);
        v.set_facing(facing);
        v.take(b.clone()).unwrap();
        let h = v.take_sounds();
        assert!((h[0].pan - pan).abs() < 0.01, "{facing:?}: {h:?}");
        assert!((h[0].gain - 0.5).abs() < 0.01, "{facing:?}: {h:?}");
    }
    let mut v = view_of(&a);
    v.take(walked(&a, 1)).unwrap();
    let step = v.take_sounds();
    assert_eq!((step[0].gain, step[0].pan), (1.0, 0.0), "the hero's own");
}

#[test]
fn nobody_listening_costs_nothing() {
    let mut s = fixture("lit_room");
    let mut v = view_of(&s);
    for i in 0..100 {
        s = walked(&s, if i % 2 == 0 { 1 } else { -1 });
        v.take(s.clone()).unwrap();
        v.tick(200);
    }
    assert_eq!(v.take_sounds().len(), 32);
}

#[test]
fn every_ray_and_blast_has_its_key() {
    use Blast::*;
    use Ray::*;
    let rays = [
        MagicMissile,
        Fire,
        Cold,
        Sleep,
        Death,
        Lightning,
        PoisonGas,
        Acid,
    ];
    let blasts = [Dark, Noxious, Muddy, Wet, Magical, Fiery, Frosty];
    let at = Pos::new(5, 3);
    let booms = blasts.map(|blast| Effect::Explosion { blast, at });
    let all = rays.map(beam).into_iter().chain(booms);
    let a = fixture("lit_room");
    let mut heard = std::collections::BTreeSet::new();
    for e in all {
        let mut b = next(&a);
        b.effects = vec![e];
        let mut v = view_of(&a);
        v.take(b).unwrap();
        let k = keys(&mut v);
        assert_eq!(k.len(), 1);
        assert!(SOUND_KEYS.contains(&k[0]), "{}", k[0]);
        heard.insert(k[0]);
    }
    assert_eq!(heard.len(), 15);
}
