use nethacked_view_sounds::{bake, edit, fault, fields, near, read_fx, recipes, Recipe, VARIANTS};

const TEXT: &str = include_str!("../../../assets/sounds.toml");
const HIT: &str = "2,0.5,0,0.035,0.2,0.12,260,-180,1,0,0,0,0,0,0,0,3000,0,100,50,0,60";

fn hit() -> Recipe {
    Recipe {
        key: "hit".into(),
        fx: HIT.into(),
        peak: 0.8,
    }
}

#[test]
fn every_recipe_is_in_reach_of_the_sliders_and_bakes_as_shipped() {
    for r in recipes(TEXT).unwrap() {
        for (v, (name, min, max, _)) in r.fx.split(',').zip(fields()) {
            let v: f64 = v.parse().unwrap();
            assert!((min..=max).contains(&v), "{} {name}: {v}", r.key);
        }
        for n in 1..=VARIANTS {
            let wav = bake(&r, n).unwrap();
            assert_eq!(fault(&r.key, &wav), None, "{} {n}", r.key);
        }
    }
}

#[test]
fn a_link_and_a_bare_value_read_the_same() {
    let link = format!("https://achtaitaipai.github.io/pfxr/?fx={HIT}");
    assert_eq!(read_fx(HIT).unwrap(), HIT);
    assert_eq!(read_fx(&format!(" {link}\n")).unwrap(), HIT);
    assert_eq!(read_fx(&link.replace(',', "%2C")).unwrap(), HIT);
    assert_eq!(read_fx(&format!("{link}&x=1#y")).unwrap(), HIT);
}

#[test]
fn what_is_not_a_sound_is_refused() {
    for bad in ["", "1,2,3", "https://example.com/", "a,b"] {
        assert!(read_fx(bad).is_err(), "{bad}");
    }
    assert!(read_fx(&HIT.replace("260", "NaN")).is_err());
    assert!(
        read_fx(&HIT.replace("260", "99999")).is_err(),
        "out of range"
    );
}

#[test]
fn an_edit_changes_two_lines_and_no_other() {
    let r = Recipe {
        fx: HIT.replace("260", "300"),
        peak: 1.0,
        ..hit()
    };
    let new = edit(TEXT, &r).unwrap();
    let changed: Vec<_> = TEXT
        .lines()
        .zip(new.lines())
        .filter(|(a, b)| a != b)
        .collect();
    assert_eq!(changed.len(), 2, "{changed:?}");
    assert_eq!(TEXT.lines().count(), new.lines().count());
    let back = recipes(&new).unwrap();
    let got = back.iter().find(|x| x.key == "hit").unwrap();
    assert_eq!((&got.fx, got.peak), (&r.fx, 1.0));
    assert_eq!(edit(TEXT, &hit()).unwrap(), TEXT, "nothing new");
    assert!(edit(
        TEXT,
        &Recipe {
            key: "no".into(),
            ..hit()
        }
    )
    .is_err());
}

#[test]
fn a_silent_and_a_long_sound_are_named() {
    let silent = Recipe {
        fx: HIT.replacen("0.5", "0", 1),
        ..hit()
    };
    assert_eq!(
        fault("hit", &bake(&silent, 1).unwrap()).as_deref(),
        Some("next to silent")
    );
    let long = Recipe {
        fx: HIT.replacen("0.035", "2", 1),
        ..hit()
    };
    let why = fault("hit", &bake(&long, 1).unwrap()).unwrap();
    assert!(why.contains("1.2 s at most"), "{why}");
}

#[test]
fn a_near_sound_is_another_that_can_be_kept() {
    for seed in 0..50 {
        let n = near(HIT, seed).unwrap();
        assert_ne!(n, HIT);
        assert_eq!(read_fx(&n).unwrap(), n);
    }
}
