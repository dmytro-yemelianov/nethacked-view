//! The wire form: one scene with every field and variant, pinned byte for byte.

use nethacked_scene::*;

/// One scene that sets every field of every struct and uses every variant of
/// every enum. Adding a variant breaks the exhaustive matches in
/// `every_variant_is_listed`, so the fixture cannot fall behind.
fn level_of(width: u16) -> Level {
    Level {
        key: 9,
        width,
        height: 1,
        theme: Theme::Knox,
    }
}

fn cells() -> Vec<Cell> {
    use Terrain::*;
    let grounds = [
        Rock,
        Wall,
        Doorway,
        Door {
            open: true,
            wall: Axis::EastWest,
        },
        Door {
            open: false,
            wall: Axis::NorthSouth,
        },
        Bars,
        Tree,
        Floor,
        Corridor,
        Pool,
        Ice,
        Lava,
        LavaWall,
        Drawbridge {
            open: true,
            wall: Axis::NorthSouth,
        },
        Drawbridge {
            open: false,
            wall: Axis::EastWest,
        },
        Air,
        Cloud,
        Water,
    ];
    let mut cells: Vec<Cell> = grounds
        .into_iter()
        .map(|t| Cell {
            terrain: Some(t),
            ..Cell::default()
        })
        .collect();
    let features = [
        Feature::Stairs {
            up: true,
            branch: false,
        },
        Feature::Ladder {
            up: false,
            branch: true,
        },
        Feature::Altar {
            align: AltarAlign::Unaligned,
        },
        Feature::Altar {
            align: AltarAlign::Chaotic,
        },
        Feature::Altar {
            align: AltarAlign::Neutral,
        },
        Feature::Altar {
            align: AltarAlign::Lawful,
        },
        Feature::Altar {
            align: AltarAlign::Other,
        },
        Feature::Grave,
        Feature::Throne,
        Feature::Sink,
        Feature::Fountain,
    ];
    for f in features {
        cells.push(Cell {
            terrain: Some(Floor),
            feature: Some(f),
            ..Cell::default()
        });
    }
    for t in ALL_TRAPS {
        cells.push(Cell {
            terrain: Some(Corridor),
            trap: Some(t),
            ..Cell::default()
        });
    }
    cells.push(Cell {
        terrain: Some(Floor),
        seen: true,
        lit: true,
        feature: Some(Feature::Grave),
        trap: Some(Trap::Pit),
        objects: Some(Objects {
            top: Look::new("obj:gem:red", '*', 1).with(full_state()),
            pile: true,
        }),
        engraving: true,
        gas: true,
    });
    cells.extend(state_variants());
    cells.push(Cell::default());
    cells
}

/// Every field of a state, whether or not one object could have them all.
fn full_state() -> ItemState {
    ItemState {
        lit: true,
        used: true,
        candles: 7,
        wear: vec![
            Wear {
                how: WearKind::Rusty,
                level: 1,
            },
            Wear {
                how: WearKind::Corroded,
                level: 3,
            },
        ],
        proof: true,
        greased: true,
        poisoned: true,
        diluted: true,
        eaten: true,
        buc: Some(Buc::Blessed),
        lock: Some(Lock::Unlocked),
        open: true,
        trapped: true,
        empty: true,
        count: Some(12),
        shop: Some(Shop::ForSale),
    }
}

/// The variants `full_state` leaves out.
fn state_variants() -> Vec<Cell> {
    let state = |how, buc, lock, shop| ItemState {
        wear: vec![Wear { how, level: 2 }],
        buc,
        lock: Some(lock),
        shop: Some(shop),
        ..ItemState::default()
    };
    [
        state(
            WearKind::Burnt,
            Some(Buc::Uncursed),
            Lock::Locked,
            Shop::Unpaid,
        ),
        state(
            WearKind::Cracked,
            Some(Buc::Cursed),
            Lock::Broken,
            Shop::NoCharge,
        ),
        state(WearKind::Rotted, None, Lock::Locked, Shop::Unpaid),
    ]
    .into_iter()
    .map(|st| Cell {
        terrain: Some(Terrain::Floor),
        objects: Some(Objects {
            top: Look::new("obj:tool:chest", '(', 3).with(st),
            pile: false,
        }),
        ..Cell::default()
    })
    .collect()
}

fn creatures() -> Vec<Creature> {
    vec![
        Creature {
            at: Pos::new(1, 0),
            sense: Sense::Seen,
            look: Some(Look::new("mon:pony", 'u', 3).female()),
            pet: true,
            ridden: true,
            track: Some(2),
        },
        Creature {
            at: Pos::new(2, 0),
            sense: Sense::Detected,
            look: Some(Look::new("body:newt", ':', 11)),
            pet: false,
            ridden: false,
            track: None,
        },
        Creature {
            at: Pos::new(3, 0),
            sense: Sense::Warning { level: 3 },
            look: None,
            pet: false,
            ridden: false,
            track: None,
        },
        Creature {
            at: Pos::new(4, 0),
            sense: Sense::Unseen,
            look: None,
            pet: false,
            ridden: false,
            track: None,
        },
    ]
}

fn effects() -> Vec<Effect> {
    let path = vec![Pos::new(0, 0), Pos::new(1, 0)];
    ALL_RAYS
        .into_iter()
        .map(|ray| Effect::Beam {
            ray,
            path: path.clone(),
        })
        .chain(ALL_BLASTS.into_iter().map(|blast| Effect::Explosion {
            blast,
            at: Pos::new(1, 0),
        }))
        .chain([
            Effect::Flight {
                look: Look::new("obj:weapon:dagger", ')', 6),
                path: path.clone(),
            },
            Effect::Dig { path: path.clone() },
            Effect::Flash { path: path.clone() },
            Effect::Shield { at: Pos::new(0, 0) },
            Effect::Strike {
                at: Pos::new(0, 0),
                lethal: false,
            },
            Effect::Strike {
                at: Pos::new(0, 0),
                lethal: true,
            },
            Effect::Swing {
                at: Pos::new(0, 0),
                off: false,
            },
            Effect::Swing {
                at: Pos::new(0, 0),
                off: true,
            },
            Effect::Lunge {
                track: 2,
                at: Pos::new(0, 0),
            },
            Effect::Kick {
                at: Pos::new(0, 0),
                boots: None,
            },
            Effect::Kick {
                at: Pos::new(0, 0),
                boots: Some(Look::new("obj:armor:high boots", '[', 3)),
            },
        ])
        .collect()
}

fn hud() -> Hud {
    Hud {
        messages: vec!["Welcome!".into()],
        status: vec!["Blind".into()],
        vitals: Some(Vitals {
            hp: 12,
            hp_max: 14,
            pw: 3,
            pw_max: 5,
            ac: 6,
            xl: 2,
            depth: 3,
            gold: 40,
        }),
        hunger: Hunger::Weak,
        burden: Burden::Stressed,
        conditions: Condition::ALL.to_vec(),
        inventory: vec![
            InvItem {
                letter: "a".into(),
                text: "a +1 long sword (weapon in hand)".into(),
                look: Look::new("obj:weapon:long sword", ')', 6),
            },
            InvItem {
                letter: "b".into(),
                text: "a small shield (worn in off hand)".into(),
                look: Look::new("obj:armor:small shield", '[', 7),
            },
            InvItem {
                letter: "c".into(),
                text: "3 food rations".into(),
                look: Look::new("obj:food:food ration", '%', 7),
            },
        ],
    }
}

fn everything() -> Scene {
    let cells = cells();
    let mut s = Scene::blank(level_of(cells.len() as u16), Pos::new(0, 0));
    s.cells = cells;
    s.seq = 4;
    s.turn = 120;
    s.hero = Hero {
        at: Pos::new(1, 0),
        engulfed: Some(Look::new("mon:ochre jelly", 'j', 3)),
        underwater: true,
        blind: true,
        hallucinating: true,
        levitating: true,
        riding: true,
        dead: true,
        hands: Some(Hands {
            main: Some(Look::new("obj:weapon:long sword", ')', 6)),
            off: Some(Look::new("obj:armor:small shield", '[', 7)),
            gloves: Some(Look::new("obj:armor:leather gloves", '[', 7)),
        }),
        face: Some(Look::new("hero:priest:elf", '@', 15).female()),
    };
    s.creatures = creatures();
    s.effects = effects();
    s.hud = hud();
    s
}

const ALL_RAYS: [Ray; 8] = [
    Ray::MagicMissile,
    Ray::Fire,
    Ray::Cold,
    Ray::Sleep,
    Ray::Death,
    Ray::Lightning,
    Ray::PoisonGas,
    Ray::Acid,
];
const ALL_BLASTS: [Blast; 7] = [
    Blast::Dark,
    Blast::Noxious,
    Blast::Muddy,
    Blast::Wet,
    Blast::Magical,
    Blast::Fiery,
    Blast::Frosty,
];
const ALL_TRAPS: [Trap; 25] = [
    Trap::ArrowTrap,
    Trap::DartTrap,
    Trap::FallingRockTrap,
    Trap::SqueakyBoard,
    Trap::BearTrap,
    Trap::LandMine,
    Trap::RollingBoulderTrap,
    Trap::SleepingGasTrap,
    Trap::RustTrap,
    Trap::FireTrap,
    Trap::Pit,
    Trap::SpikedPit,
    Trap::Hole,
    Trap::TrapDoor,
    Trap::TeleportationTrap,
    Trap::LevelTeleporter,
    Trap::MagicPortal,
    Trap::Web,
    Trap::StatueTrap,
    Trap::MagicTrap,
    Trap::AntiMagicTrap,
    Trap::PolymorphTrap,
    Trap::VibratingSquare,
    Trap::TrappedDoor,
    Trap::TrappedChest,
];

/// A new variant must be added here, which says to add it to `everything`.
#[allow(dead_code)]
fn every_variant_is_listed(
    r: Ray,
    b: Blast,
    t: Trap,
    th: Theme,
    f: Feature,
    e: Effect,
    se: Sense,
) -> usize {
    let _ = match r {
        Ray::MagicMissile | Ray::Fire | Ray::Cold | Ray::Sleep => 0,
        Ray::Death | Ray::Lightning | Ray::PoisonGas | Ray::Acid => 1,
    };
    let _ = match b {
        Blast::Dark | Blast::Noxious | Blast::Muddy | Blast::Wet => 0,
        Blast::Magical | Blast::Fiery | Blast::Frosty => 1,
    };
    let _ = match th {
        Theme::Main | Theme::Mines | Theme::Gehennom | Theme::Knox | Theme::Sokoban => 0,
    };
    let _ = match f {
        Feature::Stairs { .. }
        | Feature::Ladder { .. }
        | Feature::Altar { .. }
        | Feature::Grave
        | Feature::Throne
        | Feature::Sink
        | Feature::Fountain => 0,
    };
    let _ = match e {
        Effect::Beam { .. }
        | Effect::Flight { .. }
        | Effect::Explosion { .. }
        | Effect::Dig { .. }
        | Effect::Flash { .. }
        | Effect::Shield { .. }
        | Effect::Strike { .. }
        | Effect::Swing { .. }
        | Effect::Lunge { .. }
        | Effect::Kick { .. } => 0,
    };
    match se {
        Sense::Seen | Sense::Detected | Sense::Warning { .. } | Sense::Unseen => 0,
    };
    ALL_TRAPS.iter().position(|x| *x == t).unwrap()
}

/// The wire form is part of the contract. The fixture `wire.json` is the
/// whole of it: every field name, every variant name, the `Dir8` names. A
/// renamed field or variant changes the bytes and fails this. To change the
/// wire form on purpose, bump `CONTRACT`, run with `UPDATE_WIRE=1`, and
/// commit the new file.
#[test]
fn the_wire_form_is_fixed() {
    let scene = everything();
    let text = serde_json::to_string_pretty(&serde_json::json!({
        "scene": scene,
        "dirs": Dir8::ALL,
    }))
    .unwrap()
        + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/wire.json");
    if std::env::var_os("UPDATE_WIRE").is_some() {
        std::fs::write(path, &text).unwrap();
    }
    let committed = std::fs::read_to_string(path).unwrap();
    assert_eq!(text, committed, "the wire form moved");
    // And the file reads back to the same scene.
    #[derive(serde::Deserialize)]
    struct Wire {
        scene: Scene,
        dirs: Vec<Dir8>,
    }
    let back: Wire = serde_json::from_str(&committed).unwrap();
    assert_eq!(back.scene, scene);
    assert_eq!(back.dirs, Dir8::ALL);
    let names: Vec<String> = Dir8::ALL
        .iter()
        .map(|d| serde_json::to_string(d).unwrap())
        .collect();
    assert_eq!(names.join(","), r#""w","nw","n","ne","e","se","s","sw""#);
}
