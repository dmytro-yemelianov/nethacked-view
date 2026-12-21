//! The hero's face (contract 3): its key and its rule.

use nethacked_scene::*;

fn with_face(face: Look) -> Result<(), Vec<String>> {
    let level = Level {
        key: 1,
        width: 3,
        height: 3,
        theme: Theme::Main,
    };
    let mut s = Scene::blank(level, Pos::new(1, 1));
    s.hero.face = Some(face);
    s.check()
}

#[test]
fn every_role_and_race_makes_a_face() {
    for role in ROLES {
        for race in RACES {
            let look = Look::new(format!("hero:{role}:{race}"), '@', 15);
            assert_eq!(look.kind(), Some(LookKind::Hero { role, race }));
            assert_eq!(with_face(look.clone()), Ok(()));
            assert_eq!(with_face(look.female()), Ok(()));
        }
    }
}

#[test]
fn a_polymorphed_hero_has_a_monsters_face() {
    assert_eq!(with_face(Look::new("mon:red dragon", 'D', 1)), Ok(()));
}

#[test]
fn a_face_is_a_known_hero_or_a_monster_and_nothing_else() {
    for (key, words) in [
        ("hero:wizard", "breaks the grammar"),
        ("hero:Wizard:human", "breaks the grammar"),
        ("hero:plumber:human", "breaks the grammar"),
        ("hero:wizard:kobold", "breaks the grammar"),
        ("obj:weapon:dagger", "neither a hero nor a monster"),
        ("statue:gnome", "neither a hero nor a monster"),
    ] {
        let errs = with_face(Look::new(key, '@', 15)).expect_err(key);
        assert!(errs.iter().any(|e| e.contains(words)), "{key}: {errs:?}");
    }
}
