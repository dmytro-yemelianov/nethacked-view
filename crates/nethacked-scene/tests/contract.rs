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

/// The wire form is part of the contract: a renamed field breaks this.
#[test]
fn the_wire_form_is_fixed() {
    let text = r#"{
        "contract": 1, "seq": 4, "turn": 120,
        "level": {"key": 9, "width": 3, "height": 1, "theme": "mines"},
        "cells": [
            {"terrain": {"kind": "door", "open": true, "wall": "east_west"}, "seen": true},
            {"terrain": {"kind": "floor"}, "seen": true, "lit": true,
             "feature": {"kind": "altar", "align": "chaotic"},
             "objects": {"top": {"key": "statue:newt", "ch": "'", "color": 3}}},
            {"trap": "magic_portal"}
        ],
        "hero": {"at": [1, 0], "riding": true},
        "creatures": [
            {"at": [1, 0], "sense": "seen", "look": {"key": "mon:pony", "ch": "u", "color": 3, "female": true},
             "ridden": true, "track": 2},
            {"at": [2, 0], "sense": {"warning": {"level": 3}}}
        ],
        "effects": [
            {"kind": "explosion", "blast": "fiery", "at": [1, 0]},
            {"kind": "flight", "look": {"key": "obj:weapon:dagger", "ch": ")", "color": 6},
             "path": [[0, 0], [1, 0], [2, 0]]}
        ],
        "hud": {"messages": ["Welcome!"], "vitals": {"hp": 12, "hp_max": 14, "pw": 3,
                "pw_max": 5, "ac": 6, "xl": 2, "depth": 3, "gold": 40}}
    }"#;
    let s: Scene = serde_json::from_str(text).unwrap();
    assert_eq!(s.check(), Ok(()));
    assert_eq!(s.level.theme, Theme::Mines);
    assert_eq!(
        s.cells[0].terrain,
        Some(Terrain::Door {
            open: true,
            wall: Axis::EastWest
        })
    );
    assert_eq!(
        s.cells[1].feature,
        Some(Feature::Altar {
            align: AltarAlign::Chaotic
        })
    );
    assert_eq!(s.cells[2].terrain, None);
    assert_eq!(s.cells[2].trap, Some(Trap::MagicPortal));
    assert_eq!(s.creatures[1].sense, Sense::Warning { level: 3 });
    assert_eq!(s.hud.vitals.unwrap().depth, 3);
    assert!(s.creatures[0].look.as_ref().unwrap().female);
    assert!(!s.cells[1].objects.as_ref().unwrap().top.female);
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
    let mut c = Scene::blank(level(6, 3), Pos::new(1, 1));
    c.seq = b.seq + 1;
    assert!(check_pair(&b, &c).unwrap_err()[0].contains("one level, two sizes"));
}

#[test]
fn directions_are_cs() {
    use Dir8::*;
    assert_eq!(N.delta(), (0, -1));
    assert_eq!(SE.delta(), (1, 1));
    let keys: String = Dir8::ALL.iter().map(|d| d.key()).collect();
    assert_eq!(keys, "hykulnjb");
    assert_eq!(N.turned(1), NE);
    assert_eq!(N.turned(-1), NW);
    assert_eq!(W.turned(-1), SW);
    assert_eq!(N.turned(4), S);
    for d in Dir8::ALL {
        let (dx, dy) = d.delta();
        assert_eq!(Dir8::from_delta(dx, dy), Some(d));
    }
    assert_eq!(Dir8::from_delta(0, 0), None);
    assert!((E.angle()).abs() < 1e-6);
    assert!((S.angle() - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
}

#[test]
fn sight_blockers_are_cs() {
    assert!(Terrain::Wall.blocks_sight());
    assert!(Terrain::Door {
        open: false,
        wall: Axis::NorthSouth
    }
    .blocks_sight());
    assert!(!Terrain::Door {
        open: true,
        wall: Axis::NorthSouth
    }
    .blocks_sight());
    assert!(!Terrain::Bars.blocks_sight());
    assert!(Terrain::Tree.blocks_sight());
    assert!(!Terrain::Pool.blocks_sight());
    assert!(Terrain::Cloud.blocks_sight());
}
