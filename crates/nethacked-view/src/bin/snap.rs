//! `nethacked-view-snap <sketch|json> [--facing N] [--size 640x400] [--scale 1]
//! [--assets DIR] --out a.png`: renders a scene headless. With `--json` it writes the
//! scene's JSON to `--out` (or stdout) instead.
//!
//! `--tick MS` advances the view's clock first, to catch an effect midway.
//!
//! `--hud overlay|bar` picks the HUD's layout (bar by default).
//!
//! `--inventory [N]` opens the inventory modal with row N selected.
//!
//! `--facing` is a direction name (`n`, `se`, ...) or C's index 0 to 7
//! (W, NW, N, NE, E, SE, S, SW).

use nethacked_scene::{Dir8, Scene};
use nethacked_view::{Assets, Canvas, Layout, View};
use std::io::Write;

fn facing(s: &str) -> Result<Dir8, String> {
    if let Ok(i) = s.parse::<i32>() {
        return Ok(Dir8::ALL[(i.rem_euclid(8)) as usize]);
    }
    let names = ["w", "nw", "n", "ne", "e", "se", "s", "sw"];
    let at = names.iter().position(|n| n.eq_ignore_ascii_case(s));
    at.map(|i| Dir8::ALL[i])
        .ok_or_else(|| format!("bad facing {s}"))
}

fn load(path: &str) -> Result<Scene, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    if path.ends_with(".json") {
        nethacked_view::scene_from_json(&text).map_err(|e| format!("{path}: {e}"))
    } else {
        nethacked_view::sketch::parse(&text)
    }
}

fn write_png(
    path: &str,
    pal: &[[u8; 3]; 256],
    px: &[u8],
    w: usize,
    h: usize,
    scale: usize,
) -> Result<(), String> {
    let (sw, sh) = (w * scale, h * scale);
    let mut data = Vec::with_capacity(sw * sh);
    for y in 0..sh {
        for x in 0..sw {
            data.push(px[(y / scale) * w + x / scale]);
        }
    }
    let file = std::fs::File::create(path).map_err(|e| format!("{path}: {e}"))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), sw as u32, sh as u32);
    enc.set_color(png::ColorType::Indexed);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_palette(pal.iter().flatten().copied().collect::<Vec<u8>>());
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(&data).map_err(|e| e.to_string())
}

fn run() -> Result<(), String> {
    let mut it = std::env::args().skip(1).peekable();
    let (mut input, mut out, mut face, mut json) = (None, None, Dir8::N, false);
    let (mut tick, mut assets_dir) = (0u32, None::<String>);
    let mut inventory = None::<usize>;
    let mut hud = Layout::default();
    let (mut size, mut scale) = (nethacked_view::DEFAULT_SIZE, 1usize);
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--facing" => face = facing(&val()?)?,
            "--size" => {
                let v = val()?;
                let (w, h) = v.split_once('x').ok_or("size is WxH")?;
                size = (
                    w.parse().map_err(|_| "bad width")?,
                    h.parse().map_err(|_| "bad height")?,
                );
            }
            "--scale" => scale = val()?.parse().map_err(|_| "bad scale")?,
            "--assets" => assets_dir = Some(val()?),
            "--hud" => hud = Layout::named(&val()?)?,
            "--out" => out = Some(val()?),
            "--json" => json = true,
            "--tick" => tick = val()?.parse().map_err(|_| "bad tick")?,
            // Open the inventory modal; the value, if any, is the selected row.
            "--inventory" => {
                inventory = match it.peek().and_then(|s| s.parse::<usize>().ok()) {
                    Some(i) => {
                        it.next();
                        Some(i)
                    }
                    None => Some(0),
                };
            }
            s if !s.starts_with("--") => input = Some(s.to_string()),
            s => return Err(format!("unknown option {s}")),
        }
    }
    let scene = load(&input.ok_or("usage: nethacked-view-snap <sketch|json> --out a.png")?)?;
    if let Err(e) = scene.check() {
        return Err(format!("the scene breaks the contract: {e:?}"));
    }
    if json {
        let text = serde_json::to_string(&scene).map_err(|e| e.to_string())?;
        return match out {
            Some(p) => std::fs::write(&p, text).map_err(|e| format!("{p}: {e}")),
            None => writeln!(std::io::stdout(), "{text}").map_err(|e| e.to_string()),
        };
    }
    let out = out.ok_or("--out is needed")?;
    let mut assets = Assets::builtin();
    if let Some(dir) = assets_dir {
        assets.load_dir(std::path::Path::new(&dir))?;
    }
    let mut view = View::new(assets);
    view.set_hud(hud);
    view.take(scene).map_err(|e| format!("{e:?}"))?;
    view.set_facing(face);
    view.tick(tick);
    if let Some(sel) = inventory {
        view.inventory_toggle();
        view.inventory_move(sel as i32);
    }
    let mut px = vec![0u8; size.0 * size.1];
    let mut canvas = Canvas {
        width: size.0,
        height: size.1,
        pixels: &mut px,
    };
    view.render(&mut canvas);
    write_png(&out, view.palette(), &px, size.0, size.1, scale)
}

fn main() {
    if let Err(e) = run() {
        eprintln!("nethacked-view-snap: {e}");
        std::process::exit(1);
    }
}
