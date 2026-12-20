//! `nethacked-view-art [--mode sprite|texture] [--size 64] [--tolerance 75]
//! <in.png> --out <out.png>`: deterministic art post-processor.

use nethacked_view::art_proc::{process_sprite, process_texture, write_rgba_png};
use nethacked_view::manifest::decode_png_rgba;
use std::path::Path;

fn run() -> Result<(), String> {
    let mut it = std::env::args().skip(1);
    let (mut input, mut out) = (None, None);
    let (mut mode, mut size, mut tol) = ("sprite".to_string(), 64u32, 75u32);
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--mode" => mode = val()?,
            "--size" => size = val()?.parse().map_err(|_| "bad size")?,
            "--tolerance" => tol = val()?.parse().map_err(|_| "bad tolerance")?,
            "--out" => out = Some(val()?),
            s if !s.starts_with("--") => input = Some(s.to_string()),
            s => return Err(format!("unknown option {s}")),
        }
    }
    let input = input
        .ok_or("usage: nethacked-view-art [--mode sprite|texture] <in.png> --out <out.png>")?;
    let out = out.ok_or("--out is needed")?;
    let (w, h, rgba) = decode_png_rgba(Path::new(&input))?;
    let processed = match mode.as_str() {
        "sprite" => process_sprite(w, h, &rgba, size, tol),
        "texture" => {
            let (px, m) = process_texture(w, h, &rgba, size);
            println!(
                "seams: seam_diff={:.2} interior_diff={:.2} ratio={:.2}",
                m.seam_diff, m.interior_diff, m.ratio
            );
            px
        }
        other => return Err(format!("unknown mode {other} (expected sprite or texture)")),
    };
    write_rgba_png(Path::new(&out), size, size, &processed)
}

fn main() {
    if let Err(e) = run() {
        eprintln!("nethacked-view-art: {e}");
        std::process::exit(1);
    }
}
