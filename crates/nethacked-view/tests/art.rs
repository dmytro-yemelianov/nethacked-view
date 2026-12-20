//! Tests for manifest validation, looks scaling, art loading, and fallback replacement.

use nethacked_scene::{Dir8, Scene};
use nethacked_view::manifest::{tex_id_from_name, validate_key, Manifest};
use nethacked_view::{render, sketch, Assets, Camera, Canvas, DEFAULT_SCALES};
use std::path::PathBuf;

const W: usize = 640;
const H: usize = 400;

fn draw(sc: &Scene, d: Dir8, a: &Assets) -> Vec<u8> {
    let mut px = vec![0u8; W * H];
    render(
        sc,
        &Camera::at(sc, d),
        a,
        0,
        &mut Canvas {
            width: W,
            height: H,
            pixels: &mut px,
        },
    );
    px
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn unique_tmp(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nhv-art-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    dir
}

#[test]
fn manifest_missing_file_is_an_error_naming_the_file() {
    let dir = unique_tmp("missing");
    let missing = "assets/art/definitely-missing-file.png";
    let manifest =
        format!("[[entry]]\nkey = \"mon:jackal\"\nfile = \"{missing}\"\nsource = \"c-tile\"\n");
    std::fs::write(dir.join("assets/manifest.toml"), manifest).unwrap();
    let mut a = Assets::builtin();
    let err = a.load_dir(&dir).unwrap_err();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        err.contains("definitely-missing-file.png"),
        "expected missing file name in error, got: {err}"
    );
}

#[test]
fn manifest_bad_key_is_refused() {
    for bad in [
        "bogus:thing",
        "obj:notaclass:sword",
        "obj:potion:ruby#f",
        "body:newt#f",
        "tex:unknown_wall",
        "mon: ",
    ] {
        assert!(validate_key(bad).is_err(), "expected error for {bad:?}");
        let toml = format!("[[entry]]\nkey = \"{bad}\"\nsource = \"procedural\"\n");
        assert!(Manifest::parse(&toml).is_err(), "manifest accepted {bad:?}");
    }
    assert!(validate_key("mon:dwarf#f").is_ok());
    assert!(validate_key("statue:dwarf#f").is_ok());
    assert!(validate_key("obj:potion:ruby").is_ok());
    assert!(tex_id_from_name("tex:wall:main").is_some());
}

#[test]
fn loaded_2x2_rgba_sprite_draws_instead_of_fallback_glyph() {
    let sc =
        sketch::parse("map\n#####\n#...#\n#.@.#\n#####\nend\nmon 2 1 mon:gnome G 11\n").unwrap();
    sc.check().unwrap();
    let base_assets = Assets::builtin();
    let with_glyph = draw(&sc, Dir8::N, &base_assets);

    // A 2x2 opaque bright-green sprite in RGBA.
    let rgba = [
        0, 255, 0, 255, 0, 255, 0, 255, //
        0, 255, 0, 255, 0, 255, 0, 255,
    ];
    let mut art_assets = Assets::builtin();
    art_assets.add_art("mon:gnome", 2, 2, &rgba).unwrap();
    let with_sprite = draw(&sc, Dir8::N, &art_assets);

    assert_ne!(with_glyph, with_sprite);
    let ramp_green = nethacked_view::palette::RAMP_GREEN;
    let green_px = with_sprite
        .iter()
        .filter(|&&p| (p >> 4) == ramp_green && (p & 0x0f) >= 4)
        .count();
    let glyph_green = with_glyph
        .iter()
        .filter(|&&p| (p >> 4) == ramp_green && (p & 0x0f) >= 4)
        .count();
    assert!(
        green_px > glyph_green + 500,
        "sprite green pixels={green_px}, glyph green pixels={glyph_green}"
    );
}

#[test]
fn looks_table_sets_scales_flier_float_and_keeps_missing_default() {
    let sc_tiny =
        sketch::parse("map\n#####\n#...#\n#...#\n#.@.#\n#####\nend\nmon 2 1 mon:ant a 3\n")
            .unwrap();
    let sc_gig =
        sketch::parse("map\n#####\n#...#\n#...#\n#.@.#\n#####\nend\nmon 2 1 mon:dragon D 1\n")
            .unwrap();
    let sc_fly =
        sketch::parse("map\n#####\n#...#\n#...#\n#.@.#\n#####\nend\nmon 2 1 mon:eye e 4\n")
            .unwrap();
    let sc_empty = sketch::parse("map\n#####\n#...#\n#...#\n#.@.#\n#####\nend\n").unwrap();

    let mut a = Assets::builtin();
    let rgba = [255, 0, 0, 255].repeat(4);
    a.add_art("mon:ant", 2, 2, &rgba).unwrap();
    a.add_art("mon:dragon", 2, 2, &rgba).unwrap();
    a.add_art("mon:eye", 2, 2, &rgba).unwrap();

    let looks_toml = r#"
[[look]]
key = "mon:ant"
size = "tiny"
flies = false

[[look]]
key = "mon:dragon"
size = "gigantic"
flies = false

[[look]]
key = "mon:eye"
size = "small"
flies = true
"#;
    a.load_looks_toml(looks_toml).unwrap();
    assert_eq!(DEFAULT_SCALES.tiny, 0.3);
    assert_eq!(DEFAULT_SCALES.gigantic, 1.4);

    let count_diff = |sc: &Scene, assets: &Assets| {
        let p0 = draw(&sc_empty, Dir8::N, assets);
        let p1 = draw(sc, Dir8::N, assets);
        p0.iter().zip(&p1).filter(|(x, y)| x != y).count()
    };
    let tiny_px = count_diff(&sc_tiny, &a);
    let gig_px = count_diff(&sc_gig, &a);
    assert!(
        gig_px > tiny_px * 3,
        "gigantic ({gig_px}) should be much larger than tiny ({tiny_px})"
    );

    // Flier floats higher than the same-size ground creature.
    let mut grounded = Assets::builtin();
    grounded.add_art("mon:eye", 2, 2, &rgba).unwrap();
    grounded
        .load_looks_toml("[[look]]\nkey = \"mon:eye\"\nsize = \"small\"\nflies = false\n")
        .unwrap();
    let lowest_row = |assets: &Assets| {
        let p0 = draw(&sc_empty, Dir8::N, assets);
        let p1 = draw(&sc_fly, Dir8::N, assets);
        (0..H)
            .rfind(|&y| (0..W).any(|x| p0[y * W + x] != p1[y * W + x]))
            .unwrap()
    };
    assert!(
        lowest_row(&a) < lowest_row(&grounded),
        "flier bottom row {} should sit above grounded bottom row {}",
        lowest_row(&a),
        lowest_row(&grounded)
    );
}

#[test]
fn texture_override_replaces_procedural_wall() {
    let sc = sketch::parse("map\n#####\n#...#\n#.@.#\n#####\nend\n").unwrap();
    let base = Assets::builtin();
    let before = draw(&sc, Dir8::N, &base);
    let mut custom = Assets::builtin();
    let rgba = [0, 0, 255, 255].repeat(4);
    custom.add_art("tex:wall:main", 2, 2, &rgba).unwrap();
    let after = draw(&sc, Dir8::N, &custom);
    assert_ne!(before, after);
}

#[test]
fn committed_manifest_loads_cleanly() {
    let mut a = Assets::builtin();
    a.load_dir(&repo_root()).unwrap();
    assert!(a.looks.len() > 1000);
    assert!(a.art.contains_key("mon:dwarf"));
    assert!(a.art.contains_key("mon:dwarf#f"));
    assert!(a.art.contains_key("obj:potion:ruby"));
}

#[test]
fn sprite_postprocess_keys_trims_fits_bottom_center_and_is_deterministic() {
    use nethacked_view::art_proc::{process_sprite, sprite_metrics};
    let (w, h) = (128u32, 128u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let o = ((y * w + x) * 4) as usize;
            // Flat magenta background.
            rgba[o..o + 4].copy_from_slice(&[255, 0, 255, 255]);
            // Off-centre tall rectangle (20x80) with an enclosed magenta pocket.
            let body = (16..36).contains(&x) && (12..92).contains(&y);
            let pocket = (22..30).contains(&x) && (40..50).contains(&y);
            if body && !pocket {
                rgba[o..o + 4].copy_from_slice(&[60, 140, 220, 255]);
            }
        }
    }
    let out1 = process_sprite(w, h, &rgba, 64, 75);
    let out2 = process_sprite(w, h, &rgba, 64, 75);
    assert_eq!(out1, out2);
    assert_eq!(out1.len(), 64 * 64 * 4);
    let m = sprite_metrics(64, &out1);
    assert_eq!(m.magenta_residual, 0);
    assert_eq!(m.bbox_h, 64);
    assert!(m.bbox_w > 0 && m.bbox_w < 32);
    assert!(m.opaque_pct > 10.0 && m.opaque_pct < 50.0);
    assert!(m.palette_colors >= 1);
    // Corners transparent.
    for &(x, y) in &[(0, 0), (63, 0), (0, 63), (63, 63)] {
        assert_eq!(out1[((y * 64 + x) * 4 + 3) as usize], 0, "corner ({x},{y})");
    }
    // No magenta left anywhere (including inside the enclosed pocket).
    for px in out1.chunks_exact(4) {
        if px[3] >= 128 {
            assert!(
                !(px[0] > 180 && px[1] < 80 && px[2] > 180),
                "leftover magenta {px:?}"
            );
        }
    }
    // Feet touch the bottom row and sit horizontally centred around x=32.
    let bottom_xs: Vec<u32> = (0..64)
        .filter(|&x| out1[((63 * 64 + x) * 4 + 3) as usize] >= 128)
        .collect();
    assert!(!bottom_xs.is_empty(), "feet should touch row 63");
    let mid = (*bottom_xs.first().unwrap() + *bottom_xs.last().unwrap()) as i32 / 2;
    assert!(
        (mid - 31).abs() <= 2,
        "expected centred feet, got mid={mid}"
    );
}

#[test]
fn texture_postprocess_tiles_seamlessly_and_is_deterministic() {
    use nethacked_view::art_proc::{process_texture, seam_metrics};
    let (w, h) = (128u32, 128u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let o = ((y * w + x) * 4) as usize;
            // Strong linear gradient creates a large wraparound seam.
            rgba[o] = (x * 2).min(255) as u8;
            rgba[o + 1] = (y * 2).min(255) as u8;
            rgba[o + 2] = 90;
            rgba[o + 3] = 255;
        }
    }
    let raw_m = seam_metrics(w, &rgba);
    let (out1, m1) = process_texture(w, h, &rgba, 64);
    let (out2, m2) = process_texture(w, h, &rgba, 64);
    assert_eq!(out1, out2);
    assert_eq!(m1, m2);
    assert_eq!(out1.len(), 64 * 64 * 4);
    assert!(out1.chunks_exact(4).all(|px| px[3] == 255));
    assert!(
        m1.seam_diff < raw_m.seam_diff * 0.25,
        "expected lower seam_diff: raw={}, tiled={}",
        raw_m.seam_diff,
        m1.seam_diff
    );
}
