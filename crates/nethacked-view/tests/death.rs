//! The hero's death: what waits for it, and what it waits for.

mod common;
use common::*;
use nethacked_scene::{Dir8, Effect, Scene};
use nethacked_view::{Assets, Canvas, View, Words};

fn shot(v: &mut View) -> Vec<u8> {
    let mut px = vec![0; 640 * 400];
    v.render(&mut Canvas {
        width: 640,
        height: 400,
        pixels: &mut px,
    });
    px
}

fn said(text: &str) -> Words {
    Words {
        said: text.into(),
        ..Words::default()
    }
}

/// The hero alive before a jackal, and the scene in which it killed them.
fn last_turn() -> (View, Scene) {
    let mut b = fixture("death");
    let mut a = b.clone();
    a.hero.dead = false;
    (b.seq, b.turn) = (a.seq + 1, a.turn + 1);
    let at = b.hero.at;
    b.effects = vec![
        Effect::Lunge { track: 1, at },
        Effect::Strike { at, lethal: true },
    ];
    let mut v = View::new(Assets::builtin());
    v.take(a).unwrap();
    v.set_facing(Dir8::N);
    v.tick(1000);
    (v, b)
}

#[test]
fn the_words_wait_until_the_hero_is_down() {
    let ends = |words: &str| {
        let (mut v, b) = last_turn();
        v.take(b).unwrap();
        v.set_words(said(words));
        // The lunge lands after 140 ms; the hero dies by it, not before.
        v.tick(600);
        let falling = (shot(&mut v), v.dying());
        v.tick(700);
        assert!(!v.dying() && !v.busy());
        (falling, shot(&mut v))
    };
    let (mute, told) = (ends(""), ends("You die..."));
    assert!(mute.0 .1);
    assert!(mute.0 == told.0, "nothing is said yet");
    assert!(mute.1 != told.1, "now it is");
}

/// The game asks its last questions with the same scene, told again.
#[test]
fn the_dead_stay_down() {
    let (mut v, mut b) = last_turn();
    v.take(b.clone()).unwrap();
    v.tick(2000);
    let lies = shot(&mut v);
    b.seq += 1;
    b.effects.clear();
    v.take(b.clone()).unwrap();
    assert!(!v.dying() && shot(&mut v) == lies);
    // Unless an amulet, or a new game, says otherwise.
    b.seq += 1;
    b.hero.dead = false;
    v.take(b).unwrap();
    assert!(!v.dying() && shot(&mut v) != lies);
}

#[test]
fn one_found_dead_does_not_die_again() {
    let mut v = View::new(Assets::builtin());
    v.take(fixture("death")).unwrap();
    assert!(!v.dying() && !v.busy());
}
