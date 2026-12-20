#![allow(dead_code)]
use nethacked_scene::{Dir8, Scene};
use nethacked_view::{render, sketch, Assets, Camera, Canvas};

pub const W: usize = 320;
pub const H: usize = 200;

pub fn fixture_names() -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| {
            let p = e.unwrap().path();
            (p.extension()? == "sketch").then(|| p.file_stem().unwrap().to_string_lossy().into())
        })
        .collect();
    v.sort();
    v
}

pub fn fixture(name: &str) -> Scene {
    let path = format!("{}/fixtures/{name}.sketch", env!("CARGO_MANIFEST_DIR"));
    sketch::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

pub fn draw(scene: &Scene, facing: Dir8, assets: &Assets) -> Vec<u8> {
    let mut px = vec![0u8; W * H];
    let cam = Camera::at(scene, facing);
    render(
        scene,
        &cam,
        assets,
        0,
        &mut Canvas {
            width: W,
            height: H,
            pixels: &mut px,
        },
    );
    px
}

pub fn luma(assets: &Assets, i: u8) -> u32 {
    let c = assets.palette[i as usize];
    c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32
}
