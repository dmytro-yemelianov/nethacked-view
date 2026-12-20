//! `cargo run --release -p nethacked-view --example bench`: frame times.
use nethacked_view::{render, sketch, Assets, Camera, Canvas};
use std::time::Instant;

fn main() {
    let assets = Assets::builtin();
    let (w, h) = nethacked_view::DEFAULT_SIZE;
    for name in ["lit_room", "shop"] {
        let path = format!("{}/fixtures/{name}.sketch", env!("CARGO_MANIFEST_DIR"));
        let scene = sketch::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        let cam = Camera::at(&scene, nethacked_scene::Dir8::N);
        let mut px = vec![0u8; w * h];
        let n = 200;
        let t = Instant::now();
        for i in 0..n {
            render(
                &scene,
                &cam,
                &assets,
                i * 16,
                &mut Canvas {
                    width: w,
                    height: h,
                    pixels: &mut px,
                },
            );
        }
        println!(
            "{name} {w}x{h}: {:.2} ms/frame",
            t.elapsed().as_secs_f64() * 1000.0 / n as f64
        );
    }
}
