//! The killed fall, and what they leave shows when they are down.

mod common;
use common::*;
use nethacked_scene::{Dir8, Effect, Look, Objects, Pos, Scene};
use nethacked_view::{Assets, Canvas, View};

const AT: Pos = Pos { x: 4, y: 3 };

fn shot(v: &View) -> Vec<u8> {
    let mut px = vec![0; 320 * 200];
    v.render_world(&mut Canvas {
        width: 320,
        height: 200,
        pixels: &mut px,
    });
    px
}

/// A jackal north of the hero, who looks at it.
fn faced() -> (View, Scene) {
    let mut a = fixture("lunge");
    a.effects.clear();
    a.creatures.retain(|c| c.at == AT);
    let mut v = View::new(Assets::builtin());
    v.take(a.clone()).unwrap();
    v.set_facing(Dir8::N);
    v.tick(1000);
    (v, a)
}

/// The scene after it, with a killing blow and the body, if there is one.
fn slain(a: &Scene, body: bool) -> Scene {
    let mut b = a.clone();
    (b.seq, b.turn) = (a.seq + 1, a.turn + 1);
    b.creatures.clear();
    b.effects = vec![Effect::Strike {
        at: AT,
        lethal: true,
    }];
    if body {
        let i = AT.y as usize * b.level.width as usize + AT.x as usize;
        b.cells[i].objects = Some(Objects {
            top: Look::new("body:jackal", '%', 3),
            pile: false,
        });
    }
    b
}

/// What the scene looks like with nothing on its way.
fn at_rest(b: &Scene) -> Vec<u8> {
    let mut b = b.clone();
    b.effects.clear();
    let mut v = View::new(Assets::builtin());
    v.take(b).unwrap();
    v.set_facing(Dir8::N);
    v.tick(1000);
    shot(&v)
}

#[test]
fn a_body_lies_there_only_when_its_owner_is_down() {
    let (mut v, a) = faced();
    let b = slain(&a, true);
    let (bare, body) = (at_rest(&slain(&a, false)), at_rest(&b));
    v.take(b).unwrap();
    // The sparks are out by then.
    v.tick(270);
    let falling = shot(&v);
    assert!(falling != bare && falling != body);
    v.tick(70);
    assert!(shot(&v) == body);
    v.tick(200);
    assert!(!v.busy() && shot(&v) == body);
}

#[test]
fn one_with_no_body_fades() {
    let (mut v, a) = faced();
    let b = slain(&a, false);
    let bare = at_rest(&b);
    v.take(b).unwrap();
    v.tick(400);
    assert!(v.busy() && shot(&v) != bare);
    v.tick(200);
    assert!(!v.busy() && shot(&v) == bare);
}

#[test]
fn the_next_scene_does_not_cut_a_fall_and_a_new_level_does() {
    for level in [false, true] {
        let (mut v, a) = faced();
        let b = slain(&a, false);
        v.take(b.clone()).unwrap();
        v.tick(100);
        let mut c = b;
        (c.seq, c.turn) = (c.seq + 1, c.turn + 1);
        c.effects.clear();
        c.level.key += level as u64;
        let bare = at_rest(&c);
        v.take(c).unwrap();
        assert_eq!(shot(&v) == bare, level);
        v.tick(600);
        assert!(!v.busy() && shot(&v) == bare);
    }
}

/// One that is hurt, or only gone from sight, does not fall.
#[test]
fn only_the_killed_fall() {
    for lethal in [false, true] {
        let (mut v, a) = faced();
        let mut b = slain(&a, false);
        b.effects = vec![Effect::Strike { at: AT, lethal }];
        if lethal {
            // The blow killed someone else, far from it.
            b.effects = vec![Effect::Strike {
                at: Pos::new(9, 1),
                lethal,
            }];
        }
        let bare = at_rest(&b);
        v.take(b).unwrap();
        v.tick(265);
        assert!(!v.busy() && shot(&v) == bare);
    }
}
