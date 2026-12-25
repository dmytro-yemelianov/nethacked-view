//! `nethacked-view-art [--mode sprite|clean|texture|portrait|hand] [--size 64] [--tolerance 75]
//! [--eyes 32] <in.png> --out <out.png>`: deterministic art post-processor.
//! `clean` clears the backdrop left on a finished sprite. `--turn DEG` turns the
//! picture clockwise first. `--mode hand --fist X,Y --turn DEG --scale S [--mirror]
//! --cover skin|leather|steel|elf|gnome|orc --light L`
//! makes an arm on green into one of the engine's hands (`hands/*.hand`).

use nethacked_view::art_hand::{hand, Cut};
use nethacked_view::art_key::clear_backdrop;
use nethacked_view::art_proc::{
    corner_background, palette_color_count, process_portrait, process_sprite, process_texture,
    sprite_metrics, write_rgba_png, EYES,
};
use nethacked_view::art_turn::turned;
use nethacked_view::manifest::decode_png_rgba;
use nethacked_view::palette::{RAMP_BROWN, RAMP_FLESH, RAMP_GRAY, RAMP_MOSS, RAMP_SLATE, RAMP_TAN};
use std::path::Path;

fn run() -> Result<(), String> {
    let mut it = std::env::args().skip(1);
    let (mut input, mut out) = (None, None);
    let (mut mode, mut size, mut tol) = ("sprite".to_string(), 64u32, 75u32);
    let (mut eyes, mut turn) = (EYES, 0.0f32);
    let (mut fist, mut scale, mut mirror) = ((256.0f32, 170.0f32), 0.16f32, false);
    let (mut ramps, mut light) = ([RAMP_FLESH, RAMP_BROWN], 0.8f32);
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--mode" => mode = val()?,
            "--size" => size = val()?.parse().map_err(|_| "bad size")?,
            "--tolerance" => tol = val()?.parse().map_err(|_| "bad tolerance")?,
            "--eyes" => {
                eyes = val()?.parse().ok().filter(|e| *e < 64).ok_or("bad eyes")?;
            }
            "--fist" => {
                let v = val()?;
                let (x, y) = v.split_once(',').ok_or("--fist wants X,Y")?;
                let num = |s: &str| s.parse().map_err(|_| "bad fist");
                fist = (num(x)?, num(y)?);
            }
            "--scale" => scale = val()?.parse().map_err(|_| "bad scale")?,
            "--mirror" => mirror = true,
            "--light" => light = val()?.parse().map_err(|_| "bad light")?,
            "--cover" => {
                ramps = match val()?.as_str() {
                    "skin" | "leather" => [RAMP_FLESH, RAMP_BROWN],
                    "steel" => [RAMP_GRAY, RAMP_SLATE],
                    "elf" => [RAMP_TAN; 2],
                    "gnome" => [RAMP_BROWN; 2],
                    "orc" => [RAMP_MOSS; 2],
                    c => return Err(format!("no cover {c}")),
                }
            }
            "--turn" => turn = val()?.parse().map_err(|_| "bad turn")?,
            "--out" => out = Some(val()?),
            s if !s.starts_with("--") => input = Some(s.to_string()),
            s => return Err(format!("unknown option {s}")),
        }
    }
    let input = input.ok_or(
        "usage: nethacked-view-art [--mode sprite|clean|texture|portrait|hand] <in.png> --out <out.png>",
    )?;
    let out = out.ok_or("--out is needed")?;
    let (mut w, mut h, mut rgba) = decode_png_rgba(Path::new(&input))?;
    if mode == "hand" {
        let cut = Cut {
            fist,
            turn,
            mirror,
            scale,
            ramps,
            light,
        };
        return std::fs::write(&out, hand(w, h, &rgba, cut)).map_err(|e| format!("{out}: {e}"));
    }
    if turn != 0.0 {
        let ground = corner_background(w, h, &rgba, tol);
        (w, rgba) = turned(w, h, &rgba, turn, ground);
        h = w;
    }
    let processed = match mode.as_str() {
        "sprite" | "clean" => {
            let px = if mode == "sprite" {
                process_sprite(w, h, &rgba, size, tol)
            } else if (w, h) == (size, size) {
                let mut px = rgba;
                clear_backdrop(size, &mut px);
                px
            } else {
                return Err(format!("clean wants a {size}x{size} sprite, not {w}x{h}"));
            };
            let m = sprite_metrics(size, &px);
            println!(
                "metrics: opaque_pct={:.1} bbox={}x{} magenta_residual={} palette_colors={}",
                m.opaque_pct, m.bbox_w, m.bbox_h, m.magenta_residual, m.palette_colors
            );
            px
        }
        "texture" => {
            let (px, m) = process_texture(w, h, &rgba, size);
            let pal = palette_color_count(size, size, &px);
            println!(
                "seams: seam_diff={:.2} interior_diff={:.2} ratio={:.2} palette_colors={}",
                m.seam_diff, m.interior_diff, m.ratio, pal
            );
            px
        }
        "portrait" => {
            let px = process_portrait(w, h, &rgba, size, eyes);
            let pal = palette_color_count(size, size, &px);
            println!("metrics: palette_colors={pal}");
            px
        }
        other => {
            return Err(format!(
                "unknown mode {other} (expected sprite, clean, texture, portrait or hand)"
            ))
        }
    };
    write_rgba_png(Path::new(&out), size, size, &processed)
}

fn main() {
    if let Err(e) = run() {
        eprintln!("nethacked-view-art: {e}");
        std::process::exit(1);
    }
}
