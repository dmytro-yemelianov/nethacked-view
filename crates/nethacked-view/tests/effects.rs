//! Effects and the scenes round them: what cuts them, what they hold up.

mod common;
use common::*;
use nethacked_scene::{Effect, Pos, Ray, Scene};
use nethacked_view::{Assets, View};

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
fn a_scene_drawn_again_does_not_cut_what_plays() {
    let a = fixture("lit_room");
    let mut b = with_effects(&a);
    b.hero.at = Pos::new(a.hero.at.x + 1, a.hero.at.y);
    let mut v = view_of(a.clone());
    v.take(b.clone()).unwrap();
    v.tick(100);
    let mut again = next(&b);
    again.turn = b.turn;
    again.effects.clear();
    again.hud.messages = vec!["The bolt of fire bounces!".into()];
    v.take(again.clone()).unwrap();
    assert_eq!(v.scene().unwrap().seq, a.seq, "the ray still plays");
    v.tick(400);
    assert_eq!(v.scene().unwrap().seq, again.seq, "then the last scene");
    // A scene in which something moved is another turn: it cuts.
    let c = with_effects(&again);
    v.take(c.clone()).unwrap();
    let mut d = next(&c);
    d.effects.clear();
    d.turn += 1;
    v.take(d.clone()).unwrap();
    assert_eq!(v.scene().unwrap().seq, d.seq);
}

#[test]
fn a_blow_plays_over_the_scene_it_made() {
    let a = fixture("lit_room");
    let mut b = next(&a);
    b.effects = vec![
        Effect::Strike {
            at: Pos::new(a.hero.at.x + 1, a.hero.at.y),
            lethal: true,
        },
        Effect::Strike {
            at: a.hero.at,
            lethal: false,
        },
    ];
    let mut v = view_of(a);
    v.take(b.clone()).unwrap();
    assert!(v.busy());
    assert_eq!(v.scene().unwrap().seq, b.seq, "a blow holds nothing up");
    v.tick(1500);
    assert!(!v.busy());
}
