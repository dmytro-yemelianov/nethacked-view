//! An object's state: what the rules allow, and that silence costs nothing.

use nethacked_scene::*;

fn chest(state: ItemState) -> Look {
    Look::new("obj:tool:chest", '(', 3).with(state)
}

fn worn(how: WearKind, level: u8) -> Wear {
    Wear { how, level }
}

#[test]
fn a_look_with_nothing_to_tell_is_written_as_before() {
    let plain = serde_json::to_string(&chest(ItemState::default())).unwrap();
    assert_eq!(plain, r#"{"key":"obj:tool:chest","ch":"(","color":3}"#);
    let locked = ItemState {
        lock: Some(Lock::Locked),
        ..ItemState::default()
    };
    let told = serde_json::to_string(&chest(locked.clone())).unwrap();
    assert!(told.ends_with(r#""state":{"lock":"locked"}}"#), "{told}");
    assert_eq!(serde_json::from_str::<Look>(&told).unwrap().state, locked);
}

#[test]
fn the_rules_of_a_state() {
    let d = ItemState::default;
    let bad = [
        ItemState {
            wear: vec![worn(WearKind::Rusty, 0)],
            ..d()
        },
        ItemState {
            wear: vec![worn(WearKind::Rusty, 4)],
            ..d()
        },
        ItemState {
            wear: vec![worn(WearKind::Rusty, 1), worn(WearKind::Burnt, 1)],
            ..d()
        },
        ItemState { candles: 8, ..d() },
        ItemState {
            count: Some(1),
            ..d()
        },
        ItemState {
            open: true,
            lock: Some(Lock::Locked),
            ..d()
        },
    ];
    for st in bad {
        assert!(chest(st.clone()).check_key().is_some(), "{st:?}");
    }
    let good = [
        ItemState {
            wear: vec![worn(WearKind::Rusty, 3), worn(WearKind::Corroded, 1)],
            ..d()
        },
        ItemState {
            open: true,
            lock: Some(Lock::Broken),
            ..d()
        },
        ItemState {
            count: Some(2),
            candles: 7,
            ..d()
        },
    ];
    for st in good {
        assert_eq!(chest(st).check_key(), None);
    }
}

#[test]
fn only_an_object_has_a_state() {
    let lit = || ItemState {
        lit: true,
        ..ItemState::default()
    };
    for (key, ok) in [
        ("mon:newt", false),
        ("hero:priest:elf", false),
        ("body:newt", true),
        ("statue:newt", true),
        ("obj:tool:lamp", true),
    ] {
        let look = Look::new(key, 'x', 1).with(lit());
        assert_eq!(look.check_key().is_none(), ok, "{key}");
    }
}
