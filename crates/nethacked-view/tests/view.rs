//! The view's motion: facing, steps, tweens, cuts, effects.

mod common;
use common::fixture;
use nethacked_scene::{Dir8, Effect, Pos, Ray, Scene, Terrain};
use nethacked_view::{Assets, Canvas, Rel, View};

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
fn the_hero_glides_to_a_neighbour_in_120_ms() {
    let a = fixture("lit_room");
    let mut b = next(&a);
    b.hero.at = Pos::new(a.hero.at.x + 1, a.hero.at.y);
    let mut v = view_of(a.clone());
    let x0 = v.eye().0;
    v.take(b).unwrap();
    assert!(v.busy());
    v.tick(60);
    assert!(
        (v.eye().0 - (x0 + 0.5)).abs() < 1e-4,
        "middle: {}",
        v.eye().0
    );
    v.tick(60);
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
fn a_turn_glides_in_100_ms_and_costs_no_direction() {
    let mut v = view_of(fixture("lit_room"));
    let a0 = v.eye().2;
    v.turn(2);
    assert_eq!(v.facing(), Dir8::E);
    assert!(v.busy());
    v.tick(50);
    assert!((v.eye().2 - (a0 + std::f32::consts::FRAC_PI_4)).abs() < 1e-4);
    v.tick(50);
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
    v.tick(120);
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
fn a_door_swings_in_150_ms() {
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
    v.tick(149);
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
    bad.contract = 9;
    assert!(v.take(bad).is_err());
    assert_eq!(v.scene().unwrap().seq, a.seq);
}

#[test]
fn the_hud_draws_bars_a_compass_and_a_map() {
    let mut v = view_of(fixture("lit_room"));
    v.set_facing(Dir8::E);
    let mut px = vec![0u8; 640 * 400];
    v.render(&mut Canvas {
        width: 640,
        height: 400,
        pixels: &mut px,
    });
    // The HP bar's label sits at the bottom left: white pixels there.
    let white = v.assets().c16[15];
    assert!((380..400).any(|y| (0..120).any(|x| px[y * 640 + x] == white)));
    assert!(
        (0..20).any(|y| (200..440).any(|x| px[y * 640 + x] == white)),
        "compass"
    );
}
