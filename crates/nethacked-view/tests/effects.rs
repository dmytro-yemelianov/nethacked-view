//! Effects and the scenes round them: what cuts them, what they hold up.

mod common;
use common::*;
use nethacked_scene::{Dir8, Effect, Pos, Ray, Scene};
use nethacked_view::{Assets, Canvas, View};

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

/// The hero of `hands` throws what is in the main hand east and looks west,
/// so only the hands can change. `paths` are the flights' columns, `after`
/// whether the hand holds it in the end. Gives, each 40 ms, whether the
/// picture shows it held.
fn thrown(v: &mut View, paths: &[&[u16]], after: bool) -> Vec<bool> {
    let a = fixture("hands");
    let held = a.hero.hands.as_ref().unwrap().main.clone().unwrap();
    let mut b = next(&a);
    if !after {
        b.hero.hands.as_mut().unwrap().main = None;
    }
    let mut empty = a.clone();
    empty.hero.hands.as_mut().unwrap().main = None;
    for p in paths {
        b.effects.push(Effect::Flight {
            look: held.clone(),
            path: p.iter().map(|&x| Pos::new(x, a.hero.at.y)).collect(),
        });
    }
    let shot = |v: &View| {
        let mut px = vec![0; 96 * 60];
        v.render_world(&mut Canvas {
            width: 96,
            height: 60,
            pixels: &mut px,
        });
        px
    };
    let west = |v: &mut View, s: Scene| {
        v.reset();
        v.take(s).unwrap();
        v.set_facing(Dir8::W);
        shot(v)
    };
    let none = west(v, empty);
    let full = west(v, a);
    assert_ne!(full, none);
    v.take(b).unwrap();
    let mut out = Vec::new();
    while v.busy() {
        let px = shot(v);
        assert!(px == full || px == none, "only the hand changes");
        out.push(px == full);
        v.tick(40);
    }
    out.push(shot(v) == full);
    out
}

#[test]
fn a_thrown_weapon_leaves_the_hand_as_it_flies() {
    let x = fixture("hands").hero.at.x;
    let v = &mut View::new(Assets::builtin());
    let out = [x + 1, x + 2, x + 3];
    let back = [x + 2, x + 1];
    // Gone for good: empty from the first picture on.
    assert!(thrown(v, &[&out], false).iter().all(|h| !h));
    // One of many: the next is in the hand at once.
    assert!(thrown(v, &[&out, &out], true).iter().all(|h| *h));
    // It comes back: empty until it is there.
    assert_eq!(
        thrown(v, &[&out, &back], true),
        [false, false, false, false, false, true]
    );
    // Another's throw of the same kind of thing takes nothing from the hand.
    let theirs = [x + 3, x + 2, x + 1];
    assert!(thrown(v, &[&theirs], true).iter().all(|h| *h));
}

/// A boulder that a trap lets go rolls over the ground from where it lay;
/// one that someone throws flies.
#[test]
fn a_boulder_rolls_on_the_ground() {
    let mut a = fixture("lit_room");
    a.creatures.clear();
    let hero = a.hero.at;
    let look = nethacked_scene::Look::new("obj:rock:boulder", '0', 7);
    let path: Vec<Pos> = (0..3).map(|i| Pos::new(hero.x + 1 + i, hero.y)).collect();
    let w = a.level.width as usize;
    let cell = |p: Pos| p.y as usize * w + p.x as usize;
    let lies = Some(nethacked_scene::Objects {
        top: look.clone(),
        pile: false,
    });
    for p in &path {
        a.cells[cell(*p)].objects = None;
    }
    let mut empty = View::new(Assets::builtin());
    empty.take(a.clone()).unwrap();
    empty.set_facing(Dir8::E);
    a.cells[cell(path[2])].objects = lies.clone();
    let shot = |v: &View| {
        let (width, height) = (160, 100);
        let mut pixels = vec![0; width * height];
        v.render_world(&mut Canvas {
            width,
            height,
            pixels: &mut pixels,
        });
        pixels
    };
    // From two squares ahead towards the hero's side, away from the eye.
    let mut b = next(&a);
    b.cells[cell(path[2])].objects = None;
    let away: Vec<Pos> = [path[2], Pos::new(path[2].x, path[2].y + 1)].to_vec();
    b.cells[cell(away[1])].objects = lies;
    b.effects = vec![Effect::Flight { look, path: away }];
    let mut v = view_of(a);
    v.set_facing(Dir8::E);
    let still = shot(&v);
    v.take(b).unwrap();
    assert!(shot(&v) == still, "it begins where it lay, on the ground");
    v.tick(60);
    let rolling = shot(&v);
    assert!(rolling != still && rolling != shot(&empty));
    v.tick(200);
    assert!(!v.busy());
}

/// A kick at the hero's east, and what is there is killed by it.
fn kicked(a: &Scene) -> Scene {
    let mut b = next(a);
    let at = Pos::new(a.hero.at.x + 1, a.hero.at.y);
    b.creatures.clear();
    b.effects = vec![
        Effect::Kick { at, boots: None },
        Effect::Strike { at, lethal: true },
    ];
    b
}

#[test]
fn a_kick_lands_before_what_it_does_shows() {
    let a = fixture("kick");
    let b = kicked(&a);
    let mut v = view_of(a);
    v.set_facing(Dir8::E);
    v.take_sounds();
    v.take(b.clone()).unwrap();
    let keys = |v: &mut View| v.take_sounds().iter().map(|h| h.key).collect::<Vec<_>>();
    assert_eq!(keys(&mut v), ["kick"]);
    v.tick(100);
    assert!(keys(&mut v).is_empty(), "the foot is not there yet");
    v.tick(40);
    assert_eq!(keys(&mut v), ["kill"]);
    assert!(!v.scene().unwrap().creatures.is_empty());
    v.tick(400);
    assert!(!v.busy());
    assert_eq!(v.scene().unwrap().seq, b.seq);
}

#[test]
fn a_kick_aside_is_looked_at_and_the_facing_stays() {
    let a = fixture("kick");
    let b = kicked(&a);
    let mut v = view_of(a);
    v.set_facing(Dir8::S);
    v.take(b).unwrap();
    v.tick(200);
    assert!((v.eye().2 - Dir8::E.angle()).abs() < 1e-3, "{:?}", v.eye());
    assert_eq!(v.facing(), Dir8::S);
    v.tick(1000);
    v.tick(1000);
    assert!((v.eye().2 - Dir8::S.angle()).abs() < 1e-3, "{:?}", v.eye());
}

/// A hero afloat is pushed off by the kick: the scene after it has them
/// elsewhere, and the look aside is still at what was kicked.
#[test]
fn a_kick_may_push_the_hero_off() {
    let a = fixture("kick");
    let mut b = kicked(&a);
    b.hero.at.x -= 2;
    let mut v = view_of(a);
    v.set_facing(Dir8::N);
    v.take(b.clone()).unwrap();
    v.tick(200);
    assert!((v.eye().2 - Dir8::E.angle()).abs() < 1e-3, "{:?}", v.eye());
    v.tick(1000);
    v.tick(1000);
    assert_eq!(v.scene().unwrap().hero.at, b.hero.at);
    assert!((v.eye().2 - Dir8::N.angle()).abs() < 1e-3, "{:?}", v.eye());
}

#[test]
fn a_blow_shows_what_it_did_as_it_lands() {
    let a = fixture("kick");
    let mut b = kicked(&a);
    let at = Pos::new(a.hero.at.x + 1, a.hero.at.y);
    b.effects[0] = Effect::Swing { at, off: false };
    let mut v = view_of(a.clone());
    v.set_facing(Dir8::E);
    v.take_sounds();
    v.take(b.clone()).unwrap();
    let keys = |v: &mut View| v.take_sounds().iter().map(|h| h.key).collect::<Vec<_>>();
    assert_eq!(keys(&mut v), ["swing"]);
    v.tick(90);
    assert_eq!(v.scene().unwrap().seq, a.seq);
    v.tick(20);
    assert_eq!(keys(&mut v), ["kill"]);
    assert_eq!(v.scene().unwrap().seq, b.seq, "the hand goes back over it");
    assert!(v.busy());
    v.tick(1000);
    assert!(!v.busy());
}

/// Each hand moves by itself, and is at rest again after.
#[test]
fn the_hand_that_strikes_moves() {
    let a = fixture("swing");
    let shot = |v: &View| {
        let mut px = vec![0; 320 * 200];
        v.render_world(&mut Canvas {
            width: 320,
            height: 200,
            pixels: &mut px,
        });
        px
    };
    let differs = |a: &[u8], b: &[u8], xs: std::ops::Range<usize>| {
        (100..200).any(|y| xs.clone().any(|x| a[y * 320 + x] != b[y * 320 + x]))
    };
    for off in [false, true] {
        let mut calm = a.clone();
        calm.effects.clear();
        let mut b = next(&calm);
        b.effects = vec![Effect::Swing {
            at: Pos::new(a.hero.at.x, a.hero.at.y - 1),
            off,
        }];
        let mut v = view_of(calm);
        v.set_facing(Dir8::N);
        let rest = shot(&v);
        v.take(b).unwrap();
        v.tick(50);
        let up = shot(&v);
        assert_eq!(differs(&rest, &up, 0..60), off);
        assert_eq!(differs(&rest, &up, 130..220), !off);
        v.tick(1000);
        assert!(shot(&v) == rest);
    }
}

/// What `v` shows, 320 by 200, with no HUD.
fn seen(v: &View) -> Vec<u8> {
    let mut px = vec![0; 320 * 200];
    v.render_world(&mut Canvas {
        width: 320,
        height: 200,
        pixels: &mut px,
    });
    px
}

/// The fixture's scene with no effects, and one after it with `effects`.
fn lunged(effects: Vec<Effect>) -> (Scene, Scene) {
    let mut calm = fixture("lunge");
    calm.effects.clear();
    let mut b = next(&calm);
    b.effects = effects;
    (calm, b)
}

#[test]
fn a_creature_that_strikes_comes_nearer_and_goes_back() {
    let hero = fixture("lunge").hero.at;
    let (calm, b) = lunged(vec![Effect::Lunge { track: 1, at: hero }]);
    let mut v = view_of(calm);
    v.set_facing(Dir8::N);
    v.take_sounds();
    let rest = seen(&v);
    let seq = b.seq;
    v.take(b).unwrap();
    assert_eq!(v.scene().unwrap().seq, seq, "it plays over its own scene");
    let keys: Vec<_> = v.take_sounds().iter().map(|h| h.key).collect();
    assert_eq!(keys, ["swing"], "a miss is heard and does not hurt");
    v.tick(100);
    assert!(seen(&v) != rest);
    v.tick(1000);
    assert!(!v.busy() && seen(&v) == rest);
}

#[test]
fn it_hurts_when_the_creature_is_there() {
    let hero = fixture("lunge").hero.at;
    let (calm, b) = lunged(vec![
        Effect::Lunge { track: 1, at: hero },
        Effect::Strike {
            at: hero,
            lethal: false,
        },
    ]);
    let mut v = view_of(calm);
    v.take(b).unwrap();
    v.take_sounds();
    v.tick(130);
    assert!(v.take_sounds().is_empty());
    v.tick(20);
    let keys: Vec<_> = v.take_sounds().iter().map(|h| h.key).collect();
    assert_eq!(keys, ["hurt"]);
}

/// Blows of one creature that overlap do not add up, and one whose blow is
/// the only one leaves the other where it stands.
#[test]
fn a_flurry_goes_no_further_than_a_blow() {
    let hero = fixture("lunge").hero.at;
    let one = Effect::Lunge { track: 1, at: hero };
    let at = |effects: Vec<Effect>, ms: u32| {
        let (calm, b) = lunged(effects);
        let mut v = view_of(calm);
        v.set_facing(Dir8::N);
        v.take(b).unwrap();
        v.tick(ms);
        seen(&v)
    };
    // The second is there, the first half way home.
    assert!(at(vec![one.clone(); 2], 290) == at(vec![one.clone()], 150));
    let other = Effect::Lunge { track: 2, at: hero };
    assert!(at(vec![other], 150) != at(vec![one], 150));
}

/// How many of the picture's pixels a blow reddens at the left, the right,
/// the top and the bottom, half way down or across each edge.
fn reddened(facing: Dir8, told: bool) -> [usize; 4] {
    let hero = fixture("lunge").hero.at;
    let lunge = Effect::Lunge { track: 1, at: hero };
    let blow = Effect::Strike {
        at: hero,
        lethal: false,
    };
    let shot = |effects: Vec<Effect>| {
        let (calm, b) = lunged(effects);
        let mut v = view_of(calm);
        v.set_facing(facing);
        v.take(b).unwrap();
        v.tick(150);
        seen(&v)
    };
    let (calm, hurt) = if told {
        (shot(vec![lunge.clone()]), shot(vec![lunge, blow]))
    } else {
        // The blow alone lands at once, and the creature stays where it is.
        (shot(vec![]), shot(vec![blow]))
    };
    let (w, h) = (320, 200);
    let count = |x: std::ops::Range<usize>, y: std::ops::Range<usize>| {
        let at = y.flat_map(|y| x.clone().map(move |x| y * w + x));
        at.filter(|i| calm[*i] != hurt[*i]).count()
    };
    let (mx, my) = (w / 3..w * 2 / 3, h / 3..h * 2 / 3);
    [
        count(0..w / 10, my.clone()),
        count(w * 9 / 10..w, my),
        count(mx.clone(), 0..h / 10),
        count(mx, h * 9 / 10..h),
    ]
}

/// The jackal is north of the hero.
#[test]
fn a_blow_reddens_the_edge_it_came_from() {
    for (facing, side) in [(Dir8::E, 0), (Dir8::W, 1), (Dir8::N, 2), (Dir8::S, 3)] {
        let red = reddened(facing, true);
        for (n, count) in red.iter().enumerate() {
            assert_eq!(*count > 0, n == side, "{facing:?}: {red:?}");
        }
    }
    let red = reddened(Dir8::E, false);
    assert!(red.iter().all(|n| *n > 0), "from nobody known: {red:?}");
}
