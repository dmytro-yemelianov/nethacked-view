//! Any scene the contract allows, any order of calls, any canvas: the view
//! never panics, and equal calls draw equal pixels. The scenes come from a
//! fixed seed, so a failure repeats.
//!
//! `STRESS_RUNS=2000 cargo test --release --test stress` plays more; with
//! `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true`, or overflows pass unseen.

use nethacked_scene::*;
use nethacked_view::{Assets, Canvas, Layout, Rel, View};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// xorshift64*: the same numbers on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() >> 33) as usize % n
    }
    fn chance(&mut self, one_in: usize) -> bool {
        self.below(one_in) == 0
    }
    fn pick<T: Clone>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())].clone()
    }
    fn int(&mut self) -> i32 {
        let small = self.below(40) as i32 - 5;
        self.pick(&[0, 1, -1, small, small, small, 9999, i32::MAX, i32::MIN])
    }
    fn text(&mut self) -> String {
        let n = self.pick(&[0, 1, 9, 60, 400]);
        (0..n)
            .map(|_| self.pick(&['a', 'W', ' ', '|', 'ї', '龍', '\u{301}', '\n', '\u{0}']))
            .collect()
    }
}

fn thing(r: &mut Rng) -> Look {
    let class = r.pick(&OBJECT_CLASSES);
    let name = r.pick(&["long sword", "ruby", "no such thing", "x"]);
    Look::new(
        format!("obj:{class}:{name}"),
        r.pick(&[')', ' ', 'ї', '龍']),
        r.below(16) as u8,
    )
    .with(state(r))
}

/// Any state the contract lets through, sensible for the thing or not.
fn state(r: &mut Rng) -> ItemState {
    if r.chance(2) {
        return ItemState::default();
    }
    let how = r.pick(&[WearKind::Rusty, WearKind::Cracked, WearKind::Rotted]);
    let level = 1 + r.below(3) as u8;
    ItemState {
        lit: r.chance(3),
        used: r.chance(3),
        candles: r.below(8) as u8,
        wear: vec![Wear { how, level }],
        proof: r.chance(3),
        greased: r.chance(3),
        poisoned: r.chance(3),
        diluted: r.chance(3),
        eaten: r.chance(3),
        buc: r.pick(&[None, Some(Buc::Blessed), Some(Buc::Cursed)]),
        lock: r.pick(&[None, Some(Lock::Unlocked), Some(Lock::Broken)]),
        open: r.chance(3),
        trapped: r.chance(3),
        empty: r.chance(3),
        count: r.pick(&[None, Some(2), Some(u32::MAX)]),
        shop: r.pick(&[None, Some(Shop::ForSale), Some(Shop::NoCharge)]),
    }
}

fn being(r: &mut Rng) -> Look {
    let ns = r.pick(&["mon", "statue"]);
    let name = r.pick(&["jackal", "red dragon", "nobody"]);
    let look = Look::new(format!("{ns}:{name}"), 'd', r.below(16) as u8);
    if r.chance(2) {
        look.female()
    } else {
        look
    }
}

fn terrain(r: &mut Rng) -> Terrain {
    use Terrain::*;
    let wall = r.pick(&[Axis::NorthSouth, Axis::EastWest]);
    let open = r.chance(2);
    r.pick(&[
        Floor,
        Floor,
        Floor,
        Floor,
        Floor,
        Rock,
        Wall,
        Doorway,
        Door { open, wall },
        Bars,
        Tree,
        Corridor,
        Pool,
        Ice,
        Lava,
        LavaWall,
        Drawbridge { open, wall },
        Air,
        Cloud,
        Water,
    ])
}

fn cell(r: &mut Rng) -> Cell {
    let mut c = Cell::default();
    if !r.chance(8) {
        let t = terrain(r);
        c.terrain = Some(t);
        c.seen = !r.chance(3);
        c.lit = r.chance(2);
        c.engraving = r.chance(12);
        if t.takes_feature() && r.chance(6) {
            let (up, branch) = (r.chance(2), r.chance(2));
            c.feature = Some(r.pick(&[
                Feature::Stairs { up, branch },
                Feature::Ladder { up, branch },
                Feature::Altar {
                    align: AltarAlign::Other,
                },
                Feature::Grave,
                Feature::Throne,
                Feature::Sink,
                Feature::Fountain,
            ]));
        }
    }
    if r.chance(10) {
        c.trap = Some(r.pick(&[Trap::Web, Trap::Pit, Trap::MagicPortal, Trap::BearTrap]));
    }
    if r.chance(8) {
        c.objects = Some(Objects {
            top: thing(r),
            pile: r.chance(2),
        });
    }
    c.gas = r.chance(15);
    c
}

fn square(r: &mut Rng, l: &Level) -> Pos {
    Pos::new(
        r.below(l.width as usize) as u16,
        r.below(l.height as usize) as u16,
    )
}

fn effect(r: &mut Rng, l: &Level, hero: Pos) -> Effect {
    let mut path = vec![square(r, l)];
    for _ in 0..r.pick(&[0, 1, 7, 300]) {
        let p = path[path.len() - 1];
        let step =
            |v: u16, d: usize, n: u16| (v as i32 + d as i32 - 1).clamp(0, n as i32 - 1) as u16;
        path.push(Pos::new(
            step(p.x, r.below(3), l.width),
            step(p.y, r.below(3), l.height),
        ));
    }
    let at = path[0];
    match r.below(9) {
        0 => Effect::Beam {
            ray: r.pick(&[Ray::Fire, Ray::Lightning, Ray::Death]),
            path,
        },
        1 => Effect::Flight {
            look: thing(r),
            path,
        },
        2 => Effect::Explosion {
            blast: Blast::Fiery,
            at,
        },
        3 => Effect::Dig { path },
        4 => Effect::Flash { path },
        5 => Effect::Strike {
            at,
            lethal: r.pick(&[true, false]),
        },
        6 if l.width > 1 => Effect::Kick {
            at: Pos::new(hero.x.checked_sub(1).unwrap_or(1), hero.y),
            boots: r.chance(2).then(|| thing(r)),
        },
        7 => Effect::Swing {
            at,
            off: r.chance(2),
        },
        _ => Effect::Shield { at },
    }
}

fn hud(r: &mut Rng) -> Hud {
    let mut conditions: Vec<Condition> = Condition::ALL.to_vec();
    let keep = r.pick(&[1, 3, 40]);
    conditions.retain(|_| r.below(40) < keep);
    Hud {
        messages: (0..r.below(3)).map(|_| r.text()).collect(),
        status: (0..r.below(5)).map(|_| r.text()).collect(),
        vitals: (!r.chance(4)).then(|| Vitals {
            hp: r.int(),
            hp_max: r.int(),
            pw: r.int(),
            pw_max: r.int(),
            ac: r.int(),
            xl: r.int(),
            depth: r.int(),
            gold: r.pick(&[0, 7, i64::MAX, i64::MIN]),
        }),
        hunger: r.pick(&[Hunger::NotHungry, Hunger::Satiated, Hunger::Fainted]),
        burden: r.pick(&[Burden::Unencumbered, Burden::Overloaded]),
        conditions,
        inventory: (0..r.pick(&[0, 1, 5, 13, 60]))
            .map(|i| InvItem {
                letter: r.pick(&["a", "#", "ab", "龍"]).to_string(),
                text: format!("{i} {}", r.text()),
                look: thing(r),
            })
            .collect(),
    }
}

fn scene(r: &mut Rng, level: Level, seq: u64) -> Scene {
    let at = square(r, &level);
    let mut sc = Scene::blank(level, at);
    sc.seq = seq;
    sc.turn = seq;
    for c in &mut sc.cells {
        *c = cell(r);
    }
    sc.hero.engulfed = r.chance(8).then(|| being(r));
    sc.hero.blind = r.chance(6);
    sc.hero.underwater = r.chance(8);
    sc.hero.hallucinating = r.chance(6);
    sc.hero.levitating = r.chance(6);
    sc.hero.riding = r.chance(4);
    sc.hero.dead = r.chance(6);
    let held = |r: &mut Rng| r.chance(2).then(|| thing(r));
    sc.hero.hands = r.chance(2).then(|| Hands {
        main: held(r),
        off: held(r),
        gloves: held(r),
    });
    let role = format!("hero:{}:{}", r.pick(&ROLES), r.pick(&RACES));
    let face = r.pick(&[Look::new(role, '@', 15), Look::new("mon:jackal", 'd', 3)]);
    sc.hero.face = r.chance(2).then_some(face);
    for track in 0..r.below(8) as u32 {
        let at = square(r, &sc.level);
        if at == sc.hero.at || sc.creatures.iter().any(|c| c.at == at) {
            continue;
        }
        let level = r.below(6) as u8;
        let sense = r.pick(&[
            Sense::Seen,
            Sense::Detected,
            Sense::Warning { level },
            Sense::Unseen,
        ]);
        let look = matches!(sense, Sense::Seen | Sense::Detected).then(|| being(r));
        let track = r.chance(2).then_some(track);
        sc.creatures.push(Creature {
            at,
            sense,
            look,
            pet: r.chance(3),
            ridden: false,
            track,
        });
    }
    if sc.hero.riding {
        let (at, look) = (sc.hero.at, Some(being(r)));
        sc.creatures.push(Creature {
            at,
            sense: Sense::Seen,
            look,
            pet: true,
            ridden: true,
            track: None,
        });
    }
    sc.effects = (0..r.pick(&[0, 0, 1, 9]))
        .map(|_| effect(r, &sc.level, sc.hero.at))
        .collect();
    for c in &sc.creatures {
        if let Some(track) = c.track.filter(|_| r.chance(3)) {
            let any = square(r, &sc.level);
            let at = r.pick(&[sc.hero.at, c.at, any]);
            sc.effects.push(Effect::Lunge { track, at });
        }
    }
    sc.hud = hud(r);
    sc
}

fn draw(view: &mut View, w: usize, h: usize, hud: bool) -> Vec<u8> {
    let mut px = vec![0; w * h];
    let mut c = Canvas {
        width: w,
        height: h,
        pixels: &mut px,
    };
    if hud {
        view.render(&mut c);
    } else {
        view.render_world(&mut c);
    }
    px
}

const SIZES: [(usize, usize); 14] = [
    (0, 0),
    (0, 9),
    (9, 0),
    (1, 1),
    (2, 1),
    (1, 200),
    (7, 5),
    (40, 25),
    (64, 40),
    (100, 7),
    (160, 100),
    (33, 210),
    (320, 200),
    (200, 320),
];

fn play(seed: u64) -> Vec<u8> {
    let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut view = View::new(Assets::builtin());
    let mut all = Vec::new();
    let mut level = Level {
        key: 0,
        width: 1,
        height: 1,
        theme: Theme::Main,
    };
    draw(&mut view, 64, 40, true);
    for seq in 1..6 {
        if seq == 1 || r.chance(4) {
            level = Level {
                key: seq,
                width: r.pick(&[1, 2, 9, 80]),
                height: r.pick(&[1, 3, 9, 21]),
                theme: r.pick(&[
                    Theme::Main,
                    Theme::Mines,
                    Theme::Gehennom,
                    Theme::Knox,
                    Theme::Sokoban,
                ]),
            };
        }
        let sc = scene(&mut r, level.clone(), seq);
        assert_eq!(sc.check(), Ok(()));
        view.take(sc).unwrap();
        for _ in 0..4 {
            match r.below(9) {
                0 => view.turn(r.int()),
                1 => view.set_hud(r.pick(&[Layout::Bar, Layout::Overlay])),
                2 => view.inventory_toggle(),
                3 => view.inventory_move(r.int()),
                4 => drop(view.inventory_jump(r.pick(&["a", "", "龍", "zz"]))),
                5 => view.skip_effects(),
                6 => drop(view.step(Rel::BackLeft)),
                7 => view.set_facing(r.pick(&Dir8::ALL)),
                _ => {}
            }
            view.tick(r.pick(&[0, 1, 16, 100, 5000, u32::MAX]));
            let (w, h) = r.pick(&SIZES);
            all.extend(draw(&mut view, w, h, !r.chance(4)));
        }
    }
    all
}

#[test]
fn no_allowed_scene_breaks_the_view() {
    let from: u64 = std::env::var("STRESS_FROM").map_or(1, |v| v.parse().unwrap());
    let n: u64 = std::env::var("STRESS_RUNS").map_or(80, |v| v.parse().unwrap());
    // Four hands: a debug build plays about two seeds a second.
    let bad: Vec<u64> = std::thread::scope(|s| {
        let hand = |k| {
            s.spawn(move || {
                (from..from + n)
                    .filter(|seed| seed % 4 == k)
                    .filter(|&seed| catch_unwind(AssertUnwindSafe(|| play(seed))).is_err())
                    .collect::<Vec<u64>>()
            })
        };
        let hands = [hand(0), hand(1), hand(2), hand(3)];
        hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(
        bad.is_empty(),
        "{} of {n} seeds panicked: {bad:?}",
        bad.len()
    );
}

#[test]
fn the_same_calls_draw_the_same_pixels() {
    for seed in [3, 14] {
        assert!(play(seed) == play(seed), "seed {seed}");
    }
}
