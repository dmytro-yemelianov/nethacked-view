//! The contract's own tests: the wire form, the rules, the directions.

use nethacked_scene::*;

fn level(w: u16, h: u16) -> Level {
    Level {
        key: 1,
        width: w,
        height: h,
        theme: Theme::Main,
    }
}

fn floor(seen: bool) -> Cell {
    Cell {
        terrain: Some(Terrain::Floor),
        seen,
        lit: true,
        ..Cell::default()
    }
}

fn gnome() -> Look {
    Look::new("mon:gnome", 'G', 6)
}

/// A 5 × 3 room: walls round one row of floor, a door, a fountain, a gnome,
/// a pile, a trap, a ray.
fn room() -> Scene {
    let mut s = Scene::blank(level(5, 3), Pos::new(1, 1));
    for x in 0..5 {
        for y in [0, 2] {
            *s.cell_mut(Pos::new(x, y)).unwrap() = Cell {
                terrain: Some(Terrain::Wall),
                seen: true,
                lit: true,
                ..Cell::default()
            };
        }
    }
    *s.cell_mut(Pos::new(0, 1)).unwrap() = Cell {
        terrain: Some(Terrain::Door {
            open: false,
            wall: Axis::NorthSouth,
        }),
        seen: true,
        ..Cell::default()
    };
    for x in 1..4 {
        *s.cell_mut(Pos::new(x, 1)).unwrap() = floor(true);
    }
    s.cell_mut(Pos::new(2, 1)).unwrap().feature = Some(Feature::Fountain);
    s.cell_mut(Pos::new(3, 1)).unwrap().objects = Some(Objects {
        top: Look::new("obj:potion:ruby", '!', 1),
        pile: true,
    });
    s.cell_mut(Pos::new(3, 1)).unwrap().trap = Some(Trap::BearTrap);
    s.creatures.push(Creature {
        at: Pos::new(3, 1),
        sense: Sense::Seen,
        look: Some(gnome()),
        pet: false,
        ridden: false,
        track: Some(7),
    });
    s.effects.push(Effect::Beam {
        ray: Ray::Fire,
        path: vec![Pos::new(2, 1), Pos::new(3, 1)],
    });
    s.hud
        .messages
        .push("You hear the splashing of a naiad.".into());
    s
}

#[test]
fn a_room_keeps_the_contract() {
    assert_eq!(room().check(), Ok(()));
}

#[test]
fn a_blank_level_keeps_the_contract() {
    assert_eq!(
        Scene::blank(level(80, 21), Pos::new(40, 10)).check(),
        Ok(())
    );
}

#[test]
fn json_goes_there_and_back() {
    let s = room();
    let text = serde_json::to_string(&s).unwrap();
    let back: Scene = serde_json::from_str(&text).unwrap();
    assert_eq!(back, s);
}

#[test]
fn only_monsters_and_statues_are_female() {
    for (key, ok) in [
        ("mon:wood nymph", true),
        ("statue:wood nymph", true),
        ("body:wood nymph", false),
        ("obj:weapon:dagger", false),
    ] {
        assert_eq!(
            Look::new(key, 'n', 2).female().check_key().is_none(),
            ok,
            "{key}"
        );
    }
}

fn broken(s: &Scene, words: &str) {
    let errs = s.check().expect_err("the scene should break the contract");
    assert!(
        errs.iter().any(|e| e.contains(words)),
        "no {words:?} in {errs:?}"
    );
}

#[test]
fn a_wrong_version_is_refused() {
    let mut s = room();
    // Version 2 is the old contract; a game still pinned to `scene-v2`
    // sends it, and the view refuses it.
    s.contract = 2;
    broken(&s, "contract 2");
}

#[test]
fn the_cells_fill_the_level() {
    let mut s = room();
    s.cells.pop();
    broken(&s, "14 cells");
}

#[test]
fn unknown_ground_is_neither_seen_nor_lit_nor_furnished() {
    let mut s = room();
    let c = s.cell_mut(Pos::new(2, 1)).unwrap();
    c.terrain = None;
    c.seen = true;
    broken(&s, "seen, but its ground is unknown");
    broken(&s, "lit, but its ground is unknown");
    broken(&s, "furniture on unknown ground");
}

#[test]
fn detected_objects_may_lie_on_unknown_ground() {
    let mut s = room();
    let c = s.cell_mut(Pos::new(3, 1)).unwrap();
    c.terrain = None;
    c.seen = false;
    c.lit = false;
    s.creatures.clear();
    assert_eq!(s.check(), Ok(()));
}

#[test]
fn furniture_stands_on_floor_or_corridor() {
    let mut s = room();
    s.cell_mut(Pos::new(1, 0)).unwrap().feature = Some(Feature::Sink);
    broken(&s, "furniture on Wall");
}

#[test]
fn a_look_keeps_the_grammar() {
    for (key, ok) in [
        ("mon:gnome lord", true),
        ("body:newt", true),
        ("statue:newt", true),
        ("obj:gem:red", true),
        ("obj:scroll:ELBIB YLOH", true),
        ("obj:gems:red", false),
        ("obj:gem", false),
        ("mon:", false),
        ("mon: gnome", false),
        ("gnome", false),
        ("npc:gnome", false),
    ] {
        assert_eq!(Look::new(key, 'x', 7).check_key().is_none(), ok, "{key}");
    }
    assert!(Look::new("mon:newt", ':', 16).check_key().is_some());
}

#[test]
fn a_creature_has_a_look_exactly_when_the_hero_sees_or_senses_it() {
    let mut s = room();
    s.creatures[0].look = None;
    broken(&s, "with no look");
    let mut s = room();
    s.creatures[0].sense = Sense::Unseen;
    broken(&s, "with a look");
    let mut s = room();
    s.creatures[0].sense = Sense::Warning { level: 6 };
    s.creatures[0].look = None;
    broken(&s, "warning level 6");
}

#[test]
fn one_creature_per_square_and_none_on_the_hero() {
    let mut s = room();
    let mut twin = s.creatures[0].clone();
    twin.track = Some(8);
    s.creatures.push(twin);
    broken(&s, "two creatures on one square");
    let mut s = room();
    s.creatures[0].at = s.hero.at;
    broken(&s, "on the hero's square");
}

#[test]
fn a_blow_is_of_someone_here() {
    let mut s = room();
    let at = s.hero.at;
    s.effects = vec![Effect::Lunge { track: 7, at }];
    s.check().unwrap();
    s.effects = vec![Effect::Lunge { track: 8, at }];
    broken(&s, "nobody here has track 8");
}

#[test]
fn a_track_names_one_creature() {
    let mut s = room();
    let mut other = s.creatures[0].clone();
    other.at = Pos::new(2, 1);
    s.creatures.push(other);
    broken(&s, "track 7 is on two creatures");
}

#[test]
fn a_steed_is_under_a_riding_hero() {
    let mut s = room();
    s.creatures[0].ridden = true;
    broken(&s, "a steed off the hero's square");
    broken(&s, "the hero is not riding");
}

#[test]
fn an_effect_stays_on_the_map_and_does_not_jump() {
    let mut s = room();
    s.effects.push(Effect::Dig {
        path: vec![Pos::new(1, 1), Pos::new(3, 1)],
    });
    broken(&s, "the path jumps");
    let mut s = room();
    s.effects.push(Effect::Shield { at: Pos::new(9, 9) });
    broken(&s, "off the map");
    let mut s = room();
    s.effects.push(Effect::Flash { path: vec![] });
    broken(&s, "an empty path");
}

#[test]
fn a_bounce_may_repeat_a_square() {
    let mut s = room();
    s.effects = vec![Effect::Beam {
        ray: Ray::Cold,
        path: vec![
            Pos::new(2, 1),
            Pos::new(3, 1),
            Pos::new(3, 1),
            Pos::new(2, 1),
        ],
    }];
    assert_eq!(s.check(), Ok(()));
}

#[test]
fn scenes_follow_one_another() {
    let a = room();
    let mut b = room();
    b.seq = a.seq + 1;
    assert_eq!(check_pair(&a, &b), Ok(()));
    assert!(check_pair(&b, &a).is_err());
    assert!(check_pair(&a, &a).unwrap_err()[0].contains("seq 0 does not follow 0"));
    let mut late = room();
    late.turn = 5;
    late.seq = 1;
    let mut early = room();
    early.turn = 4;
    early.seq = 2;
    assert!(check_pair(&late, &early).unwrap_err()[0].contains("turn 4 comes after turn 5"));
    early.turn = 5;
    assert_eq!(check_pair(&late, &early), Ok(()));
    let mut c = Scene::blank(level(6, 3), Pos::new(1, 1));
    c.seq = b.seq + 1;
    assert!(check_pair(&b, &c).unwrap_err()[0].contains("one level, two sizes"));
}

#[test]
fn directions_are_cs() {
    use Dir8::*;
    // decl.c:77-78, W NW N NE E SE S SW, each delta by name.
    let want = [
        (W, (-1, 0)),
        (NW, (-1, -1)),
        (N, (0, -1)),
        (NE, (1, -1)),
        (E, (1, 0)),
        (SE, (1, 1)),
        (S, (0, 1)),
        (SW, (-1, 1)),
    ];
    for (i, (d, delta)) in want.into_iter().enumerate() {
        assert_eq!(d, Dir8::ALL[i]);
        assert_eq!(d.delta(), delta, "{d:?}");
        assert_eq!(d.index(), i);
    }
    // cmd.c:3346 sdir "hykulnjb", each key by name.
    for (d, k) in [
        (W, 'h'),
        (NW, 'y'),
        (N, 'k'),
        (NE, 'u'),
        (E, 'l'),
        (SE, 'n'),
        (S, 'j'),
        (SW, 'b'),
    ] {
        assert_eq!(d.key(), k, "{d:?}");
    }
    assert_eq!(N.turned(1), NE);
    assert_eq!(N.turned(-1), NW);
    assert_eq!(W.turned(-1), SW);
    assert_eq!(N.turned(4), S);
    for d in Dir8::ALL {
        let (dx, dy) = d.delta();
        assert_eq!(Dir8::from_delta(dx, dy), Some(d));
    }
    assert_eq!(Dir8::from_delta(0, 0), None);
    // The angle is the screen angle of the step: east 0, south a right angle.
    for d in Dir8::ALL {
        let (dx, dy) = d.delta();
        let want = (dy as f64)
            .atan2(dx as f64)
            .rem_euclid(std::f64::consts::TAU);
        let got = (d.angle() as f64).rem_euclid(std::f64::consts::TAU);
        let gap = (got - want)
            .abs()
            .min(std::f64::consts::TAU - (got - want).abs());
        assert!(gap < 1e-6, "{d:?}: {got} vs {want}");
    }
}

#[test]
fn a_huge_turn_does_not_overflow() {
    for d in Dir8::ALL {
        for n in [i32::MAX, i32::MIN, i32::MAX - 1, 1 << 30] {
            assert_eq!(d.turned(n), d.turned(n.rem_euclid(8)), "{d:?} {n}");
        }
    }
}

#[test]
fn sight_blockers_are_cs() {
    // vision.c:153 does_block, rm.h:119 IS_OBSTRUCTED (typ < POOL), and
    // clouds. All sixteen grounds, each said once.
    let door = |open| Terrain::Door {
        open,
        wall: Axis::NorthSouth,
    };
    let bridge = |open| Terrain::Drawbridge {
        open,
        wall: Axis::EastWest,
    };
    let all = [
        (Terrain::Rock, true),
        (Terrain::Wall, true),
        (Terrain::Doorway, false),
        (door(false), true),
        (door(true), false),
        (Terrain::Bars, false),
        (Terrain::Tree, true),
        (Terrain::Floor, false),
        (Terrain::Corridor, false),
        (Terrain::Pool, false),
        (Terrain::Ice, false),
        (Terrain::Lava, false),
        (Terrain::LavaWall, true),
        (bridge(false), true),
        (bridge(true), false),
        (Terrain::Air, false),
        (Terrain::Cloud, true),
        (Terrain::Water, true),
    ];
    for (t, blocks) in all {
        assert_eq!(t.blocks_sight(), blocks, "{t:?}");
    }
    // Adding a ground breaks this match, so the list above cannot fall behind.
    let _ = |t: Terrain| match t {
        Terrain::Rock
        | Terrain::Wall
        | Terrain::Doorway
        | Terrain::Door { .. }
        | Terrain::Bars
        | Terrain::Tree
        | Terrain::Floor
        | Terrain::Corridor
        | Terrain::Pool
        | Terrain::Ice
        | Terrain::Lava
        | Terrain::LavaWall
        | Terrain::Drawbridge { .. }
        | Terrain::Air
        | Terrain::Cloud
        | Terrain::Water => (),
    };
}

// What `Scene::check` enforces: each rule, one scene that breaks only it.

fn bad_look() -> Look {
    Look::new("npc:gnome", 'G', 200)
}

#[test]
fn check_reads_every_look_in_a_scene() {
    let mut s = room();
    s.hero.engulfed = Some(bad_look());
    broken(&s, "hero engulfed: look key");
    let mut s = room();
    s.cell_mut(Pos::new(3, 1))
        .unwrap()
        .objects
        .as_mut()
        .unwrap()
        .top = bad_look();
    broken(&s, "breaks the grammar");
    let mut s = room();
    s.creatures[0].look = Some(bad_look());
    broken(&s, "breaks the grammar");
    let mut s = room();
    s.effects = vec![Effect::Flight {
        look: bad_look(),
        path: vec![Pos::new(1, 1)],
    }];
    broken(&s, "effect 0: look key");
}

#[test]
fn a_fallback_symbol_is_not_a_control_character() {
    let mut s = room();
    s.creatures[0].look = Some(Look::new("mon:gnome", '\n', 6));
    broken(&s, "control character");
}

#[test]
fn the_hero_and_the_creatures_are_on_the_map() {
    let mut s = room();
    s.hero.at = Pos::new(9, 9);
    broken(&s, "hero at");
    let mut s = room();
    s.creatures[0].at = Pos::new(9, 1);
    broken(&s, "creature at");
}

#[test]
fn an_engraving_needs_known_ground() {
    let mut s = room();
    let c = s.cell_mut(Pos::new(4, 1)).unwrap();
    assert_eq!(c.terrain, None);
    c.engraving = true;
    broken(&s, "an engraving on unknown ground");
}

#[test]
fn a_detected_creature_has_a_look_and_no_more() {
    let mut s = room();
    s.creatures[0].sense = Sense::Detected;
    assert_eq!(s.check(), Ok(()));
    s.creatures[0].look = None;
    broken(&s, "Detected creature with no look");
}

#[test]
fn the_cells_fill_the_level_exactly() {
    let mut s = room();
    s.cells.push(Cell::default());
    broken(&s, "16 cells");
}

#[test]
fn there_is_one_steed_and_it_is_seen() {
    let mut s = room();
    s.hero.riding = true;
    s.creatures[0].at = s.hero.at;
    s.creatures[0].ridden = true;
    assert_eq!(s.check(), Ok(()));
    s.creatures[0].sense = Sense::Detected;
    broken(&s, "a steed the hero does not see");
    let mut s = room();
    s.hero.riding = true;
    s.creatures[0].at = s.hero.at;
    s.creatures[0].ridden = true;
    let mut second = s.creatures[0].clone();
    second.track = Some(8);
    s.creatures.push(second);
    broken(&s, "2 steeds");
}
