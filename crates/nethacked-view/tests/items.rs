//! An object's state shows: on the floor, in the hand and in the pack.

mod common;
use common::*;
use nethacked_scene::ItemState;
use nethacked_view::{render, sketch, Assets, Camera, Canvas, View};

const W: usize = 320;
const H: usize = 200;

const STATES: [(&str, &str); 25] = [
    ("obj:tool:chest", "locked"),
    ("obj:tool:chest", "unlocked"),
    ("obj:tool:chest", "broken"),
    ("obj:tool:chest", "open"),
    ("obj:tool:chest", "open;empty"),
    ("obj:tool:chest", "trapped"),
    ("obj:tool:bag", "empty"),
    ("obj:tool:lamp", "lit"),
    ("obj:tool:candle", "used"),
    ("obj:tool:candelabrum", "candles3"),
    ("obj:tool:candelabrum", "candles7"),
    ("obj:armor:plate_mail", "rusty1"),
    ("obj:armor:plate_mail", "rusty3"),
    ("obj:armor:plate_mail", "burnt1"),
    ("obj:armor:plate_mail", "corroded1"),
    ("obj:armor:plate_mail", "rotted1"),
    ("obj:armor:plate_mail", "cracked1"),
    ("obj:armor:plate_mail", "proof"),
    ("obj:armor:plate_mail", "greased"),
    ("obj:weapon:dagger", "poisoned"),
    ("obj:potion:ruby", "diluted"),
    ("obj:food:apple", "eaten"),
    ("obj:weapon:dagger", "blessed"),
    ("obj:weapon:dagger", "cursed"),
    ("obj:weapon:dagger", "unpaid"),
];

/// The project's art, read once: it is some 500 files.
fn real_art() -> &'static Assets {
    static ART: std::sync::OnceLock<Assets> = std::sync::OnceLock::new();
    ART.get_or_init(|| {
        let mut a = Assets::builtin();
        let root = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
        a.load_dir(std::path::Path::new(&root)).unwrap();
        a
    })
}

/// The thing two squares ahead, all of it in the picture, and nothing else to see.
fn ahead(a: &Assets, key: &str) -> Vec<u8> {
    let src = format!("map\n#####\n#...#\n#...#\n#...#\n#.@.#\n#####\nend\nobj 2 2 {key} ( 3\n");
    let scene = sketch::parse(&src).unwrap();
    scene.check().unwrap();
    let cam = Camera::at(&scene, nethacked_scene::Dir8::N);
    let mut px = vec![0u8; W * H];
    let mut canvas = Canvas {
        width: W,
        height: H,
        pixels: &mut px,
    };
    render(&scene, &cam, a, 0, &mut canvas);
    px
}

/// Every state looks unlike the plain thing and unlike every other state of
/// it, with the art and with the fallback symbol alike.
#[test]
fn every_state_shows_and_no_two_look_alike() {
    for a in [real_art(), &Assets::builtin()] {
        let mut seen: Vec<(&str, String, Vec<u8>)> = Vec::new();
        for (key, words) in STATES {
            if !seen.iter().any(|s| s.0 == key) {
                seen.push((key, String::new(), ahead(a, key)));
            }
            let now = ahead(a, &format!("{key};{words}"));
            for (k, other, px) in seen.iter().filter(|s| s.0 == key) {
                assert!(*px != now, "{k}: {words:?} looks like {other:?}");
            }
            seen.push((key, words.to_string(), now));
        }
    }
}

/// Being uncursed is no sign to look for: only the words tell it.
#[test]
fn an_uncursed_thing_looks_plain() {
    let a = real_art();
    let key = "obj:weapon:dagger";
    assert!(ahead(a, key) == ahead(a, &format!("{key};uncursed")));
}

#[test]
fn a_stack_stands_as_more_than_one() {
    let a = real_art();
    let key = "obj:weapon:dagger";
    let (one, two) = (ahead(a, key), ahead(a, &format!("{key};x2")));
    let three = ahead(a, &format!("{key};x3"));
    assert!(one != two && two != three);
    assert!(three == ahead(a, &format!("{key};x40")), "three at most");
}

/// What is known of a thing in the hand and in the pack shows there too.
#[test]
fn the_hand_and_the_pack_show_the_state() {
    let frame = |plain: bool, pack: bool| {
        let mut scene = fixture("items");
        let hud = &mut scene.hud;
        let hand = scene.hero.hands.as_mut().unwrap().main.as_mut().unwrap();
        for look in hud.inventory.iter_mut().map(|i| &mut i.look).chain([hand]) {
            if plain {
                look.state = ItemState::default();
            }
        }
        let mut view = View::new(Assets::builtin());
        view.take(scene).unwrap();
        if pack {
            view.inventory_toggle();
        }
        let mut px = vec![0u8; 640 * 400];
        view.render(&mut Canvas {
            width: 640,
            height: 400,
            pixels: &mut px,
        });
        px
    };
    for pack in [false, true] {
        assert!(frame(true, pack) != frame(false, pack), "pack: {pack}");
    }
}

/// In the hand a blessing is before the eye all the time: its rim shows, but
/// not in the bright ink it has on the floor.
#[test]
fn the_rim_is_quiet_in_the_hand() {
    let a = real_art();
    let hand = |words: &str| {
        let src =
            format!("map\n###\n#@#\n###\nend\nhands main obj:weapon:quarterstaff{words} ) 3\n");
        let scene = sketch::parse(&src).unwrap();
        let cam = Camera::at(&scene, nethacked_scene::Dir8::N);
        let mut px = vec![0u8; W * H];
        let mut canvas = Canvas {
            width: W,
            height: H,
            pixels: &mut px,
        };
        render(&scene, &cam, a, 0, &mut canvas);
        px
    };
    let (plain, blessed, cursed) = (hand(""), hand(";blessed"), hand(";cursed"));
    assert!(plain != blessed && plain != cursed && blessed != cursed);
    let cyan = nethacked_view::palette::RAMP_CYAN;
    let bright = |p: u8| p / 16 == cyan && p % 16 > 10;
    let count = |px: &[u8]| px.iter().filter(|p| bright(**p)).count();
    assert_eq!(count(&blessed), count(&plain));
    assert!(count(&ahead(a, "obj:weapon:quarterstaff;blessed")) > 0);
}

/// The box or the bag the hero looks into stands at the picture's foot; one
/// that is shut does not.
#[test]
fn the_box_she_looks_into_is_seen_underfoot() {
    let shot = |thing: &str| {
        let mut sc = fixture("lit_room");
        sc.creatures.clear();
        sc.hero.hands = None;
        let at = sc.hero.at.y as usize * sc.level.width as usize + sc.hero.at.x as usize;
        let mut other = sketch::parse(&format!("map\n@\nend\nobj 0 0 {thing} ( 3")).unwrap();
        sc.cells[at].objects = other.cells[0].objects.take();
        let cam = Camera::at(&sc, nethacked_scene::Dir8::N);
        let mut pixels = vec![0; W * H];
        let mut canvas = Canvas {
            width: W,
            height: H,
            pixels: &mut pixels,
        };
        render(&sc, &cam, real_art(), 0, &mut canvas);
        pixels
    };
    for kind in ["obj:tool:chest", "obj:tool:large_box", "obj:tool:bag"] {
        let (shut, open) = (shot(kind), shot(&format!("{kind};open")));
        let changed: Vec<usize> = (0..W * H).filter(|&i| shut[i] != open[i]).collect();
        assert!(changed.len() > 1000, "{kind}: {}", changed.len());
        // at the foot and left of the main hand, clear of what comes at her
        assert!(
            changed.iter().all(|i| i / W > H / 4 && i % W < W * 2 / 3),
            "{kind}"
        );
    }
}
