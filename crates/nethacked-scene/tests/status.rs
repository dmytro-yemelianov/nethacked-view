//! Hunger, burden and conditions (contract 3).

use nethacked_scene::*;

fn scene() -> Scene {
    let level = Level {
        key: 1,
        width: 3,
        height: 3,
        theme: Theme::Main,
    };
    Scene::blank(level, Pos::new(1, 1))
}

#[test]
fn a_condition_is_told_once() {
    let mut s = scene();
    s.hud.conditions = Condition::ALL.to_vec();
    assert_eq!(s.check(), Ok(()));
    s.hud.conditions.push(Condition::Deaf);
    let errs = s.check().expect_err("told twice");
    assert_eq!(errs, ["condition Deaf is told twice"]);
}

#[test]
fn a_plain_hero_says_nothing_on_the_wire() {
    let text = serde_json::to_string(&scene()).unwrap();
    for word in ["hunger", "burden", "conditions"] {
        assert!(!text.contains(word), "{word} in {text}");
    }
}

#[test]
fn the_words_are_cs_and_shrink() {
    for c in Condition::ALL {
        let [a, b, d] = c.words().map(str::len);
        assert!(a >= b && b >= d && d > 0, "{c:?}");
    }
    assert_eq!(Condition::Stoning.words()[0], "Stone");
    assert!(Condition::Stoning.rank() < Condition::Confused.rank());
    assert_eq!(Hunger::default().word(), "");
    assert_eq!(Burden::default().word(), "");
}

/// `u.uhs`, `near_capacity()` and the condition bits are numbers in C: the
/// variants keep its order, so that a translator can go by the number.
#[test]
fn the_orders_are_cs() {
    assert_eq!(Hunger::NotHungry as u8, 1);
    assert_eq!(Hunger::Starved as u8, 6);
    assert_eq!(Burden::Overloaded as u8, 5);
    for (bit, c) in Condition::ALL.iter().enumerate() {
        assert_eq!(*c as usize, bit);
    }
    // botl.h: BL_MASK_STONE 0x00100000, BL_MASK_HOLDING 0x20000000.
    assert_eq!(1u32 << Condition::Stoning as u32, 0x0010_0000);
    assert_eq!(1u32 << Condition::Holding as u32, 0x2000_0000);
}
