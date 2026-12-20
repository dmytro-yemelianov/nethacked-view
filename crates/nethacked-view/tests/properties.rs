//! What a picture must show, whatever its details.

mod common;
use common::*;
use nethacked_scene::Dir8;
use nethacked_view::{sketch, Assets};

fn scene(s: &str) -> nethacked_scene::Scene {
    let sc = sketch::parse(s).unwrap();
    sc.check().unwrap();
    sc
}

const ROOM: &str =
    "map\n#######\n#.....#\n#.....#\n#.....#\n#.....#\n#.....#\n#..@..#\n#######\nend\n";

#[test]
fn a_wall_straight_ahead_covers_the_middle_column() {
    let a = Assets::builtin();
    // A lava wall is the only thing in ramp 13 (and at full light it is itself).
    let sc = scene("map\n#WWWWW#\n#.....#\n#..@..#\n#######\nend\n");
    let px = draw(&sc, Dir8::N, &a);
    for y in (H / 2 - 50)..(H / 2 + 50) {
        assert_eq!(px[y * W + W / 2] >> 4, 13, "row {y}");
    }
}

#[test]
fn a_creature_straight_ahead_lands_in_the_middle_third() {
    let a = Assets::builtin();
    let empty = scene(ROOM);
    let with = scene(&format!("{ROOM}mon 3 2 mon:gnome G 11\n"));
    let (p0, p1) = (draw(&empty, Dir8::N, &a), draw(&with, Dir8::N, &a));
    let cols: Vec<usize> = (0..W)
        .filter(|&x| (0..H).any(|y| p0[y * W + x] != p1[y * W + x]))
        .collect();
    assert!(!cols.is_empty());
    assert!(
        cols.iter().all(|&x| (W / 3..2 * W / 3).contains(&x)),
        "{cols:?}"
    );
}

#[test]
fn unknown_ground_draws_black() {
    let a = Assets::builtin();
    let sc = scene("map\n#.....#\n.@.    \n#.....#\nend\n");
    let px = draw(&sc, Dir8::E, &a);
    // The unknown square is two squares off: a black block in the middle.
    for y in (H / 2 - 30)..(H / 2 + 30) {
        assert_eq!(px[y * W + W / 2], 0, "row {y}");
    }
}

#[test]
fn a_remembered_square_is_darker_than_the_same_square_seen() {
    let a = Assets::builtin();
    let seen = scene("map\n#######\n#.....#\n#..@..#\n#.....#\n#######\nend\n");
    let mut mem = seen.clone();
    for c in &mut mem.cells {
        c.seen = false;
    }
    let sum = |px: &[u8]| {
        px[W * H / 2..]
            .iter()
            .map(|&p| luma(&a, p) as u64)
            .sum::<u64>()
    };
    assert!(sum(&draw(&mem, Dir8::N, &a)) < sum(&draw(&seen, Dir8::N, &a)));
}

#[test]
fn a_detected_creature_shows_through_a_wall_and_a_seen_one_does_not() {
    let a = Assets::builtin();
    let base = "map\n#######\n#@.#..#\n#######\nend\n";
    let none = draw(&scene(base), Dir8::E, &a);
    let det = draw(
        &scene(&format!("{base}mon 4 1 mon:gnome G 11 detected\n")),
        Dir8::E,
        &a,
    );
    let seen = draw(
        &scene(&format!("{base}mon 4 1 mon:gnome G 11 seen\n")),
        Dir8::E,
        &a,
    );
    assert_ne!(none, det);
    assert_eq!(none, seen);
}

#[test]
fn the_same_input_gives_the_same_pixels_twice() {
    let a = Assets::builtin();
    let sc = fixture("lit_room");
    assert_eq!(draw(&sc, Dir8::NE, &a), draw(&sc, Dir8::NE, &a));
}

/// Every package a crate declares, of any kind, for any target, renamed or
/// not, as `cargo metadata` reports it.
fn declared(manifest_dir: &str) -> Vec<String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = std::process::Command::new(cargo)
        .args([
            "metadata",
            "--no-deps",
            "--offline",
            "--format-version",
            "1",
        ])
        .arg("--manifest-path")
        .arg(format!("{manifest_dir}/Cargo.toml"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let me = std::fs::canonicalize(manifest_dir).unwrap();
    let pkg = v["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| {
            let m = p["manifest_path"].as_str().unwrap();
            std::fs::canonicalize(m).unwrap().parent().unwrap() == me
        })
        .unwrap();
    pkg["dependencies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn the_view_depends_on_no_crate_of_the_game() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    for (krate, allowed) in [
        ("nethacked-view", vec!["nethacked-scene"]),
        (
            "nethacked-view-web",
            vec!["nethacked-scene", "nethacked-view"],
        ),
        ("nethacked-scene", vec![]),
    ] {
        for name in declared(&format!("{root}/{krate}")) {
            if name.contains("nethacked") {
                assert!(
                    allowed.contains(&name.as_str()),
                    "{krate}: forbidden dependency {name}"
                );
            }
        }
    }
}

fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The platform's libm gives other last bits on other machines, so nothing
/// that draws may call it: `nethacked_scene::trig` is the one place.
#[test]
fn no_drawing_code_calls_libm() {
    const BANNED: [&str; 28] = [
        ".sin(",
        ".cos(",
        ".tan(",
        ".asin(",
        ".acos(",
        ".atan(",
        ".atan2(",
        ".sinh(",
        ".cosh(",
        ".tanh(",
        ".asinh(",
        ".acosh(",
        ".atanh(",
        ".sin_cos(",
        ".exp(",
        ".exp2(",
        ".exp_m1(",
        ".ln(",
        ".ln_1p(",
        ".log(",
        ".log2(",
        ".log10(",
        ".powf(",
        ".powi(",
        ".hypot(",
        ".cbrt(",
        ".mul_add(",
        ".to_degrees(",
    ];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for krate in ["nethacked-scene", "nethacked-view", "nethacked-view-web"] {
        rust_files(&root.join(krate).join("src"), &mut files);
    }
    assert!(files.len() > 20);
    let mut seen_trig = false;
    for f in files {
        if f.file_name().unwrap() == "trig.rs" {
            seen_trig = true;
            continue;
        }
        for (n, line) in std::fs::read_to_string(&f).unwrap().lines().enumerate() {
            let code = line.split("//").next().unwrap();
            for b in BANNED {
                assert!(
                    !code.contains(b),
                    "{}:{}: {b} (use nethacked_scene::trig)",
                    f.display(),
                    n + 1
                );
            }
            for fname in ["sin", "cos", "tan", "atan2", "powf", "exp", "ln"] {
                for ty in ["f32", "f64"] {
                    assert!(
                        !code.contains(&format!("{ty}::{fname}(")),
                        "{}:{}: {ty}::{fname}",
                        f.display(),
                        n + 1
                    );
                }
            }
        }
    }
    assert!(seen_trig);
}
