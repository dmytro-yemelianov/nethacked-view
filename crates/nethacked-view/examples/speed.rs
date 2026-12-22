//! What a frame costs, and a sum of its pixels: a change that is only for
//! speed must leave the sum as it was.
//!
//! `cargo run --release -p nethacked-view --example speed -- [WIDTH HEIGHT]
//! [SCENE.json ...]`

use nethacked_view::{render, scene_from_json, sketch, Assets, Camera, Canvas, View};
use std::time::Instant;

fn main() {
    let (files, size): (Vec<String>, Vec<String>) =
        std::env::args().skip(1).partition(|a| a.ends_with(".json"));
    let mut size = size.iter().map(|a| a.parse().expect("a number"));
    let (w, h) = (size.next().unwrap_or(1512), size.next().unwrap_or(945));
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let mut all = 0.0;
    let own = [
        "fixtures/hands",
        "fixtures/lit_room",
        "fixtures/mines",
        "maps/minetn-5",
        "maps/oracle",
    ];
    let names = own.map(String::from);
    for name in if files.is_empty() {
        &names[..]
    } else {
        &files[..]
    } {
        let read = |p: String| std::fs::read_to_string(p).ok();
        let json = read(name.clone()).or_else(|| read(format!("{root}/{name}.json")));
        let scene = match json {
            Some(t) => scene_from_json(&t).expect(name),
            None => match read(format!("{root}/crates/nethacked-view/{name}.sketch")) {
                Some(t) => sketch::parse(&t).expect(name),
                None => continue,
            },
        };
        let mut view = View::new(Assets::builtin());
        view.take(scene.clone()).expect(name);
        let mut px = vec![0u8; w * h];
        let (mut sum, mut ms) = (0xcbf29ce484222325u64, Vec::new());
        let mut world = Vec::new();
        for i in 0..32 {
            // Between the compass's ways too: that is what a turn shows.
            let mut cam = Camera::at(&scene, nethacked_scene::Dir8::N);
            cam.angle = i as f32 * 0.19635;
            cam.x += 0.2;
            let mut c = Canvas {
                width: w,
                height: h,
                pixels: &mut px,
            };
            // The least of a few: what else the machine does is not the frame's.
            let cost = (0..12).map(|_| {
                let t = Instant::now();
                render(&scene, &cam, view.assets(), 700, &mut c);
                t.elapsed().as_secs_f64() * 1e3
            });
            world.push(cost.fold(f64::MAX, f64::min));
            for p in c.pixels.iter() {
                sum = (sum ^ *p as u64).wrapping_mul(0x100000001b3);
            }
            if i % 4 == 0 {
                view.turn(1);
                view.tick(50);
            }
            let cost = (0..12).map(|_| {
                let t = Instant::now();
                view.render(&mut c);
                t.elapsed().as_secs_f64() * 1e3
            });
            ms.push(cost.fold(f64::MAX, f64::min));
            view.tick(50);
        }
        let slow = (0..32)
            .max_by(|&a, &b| world[a].total_cmp(&world[b]))
            .unwrap_or(0);
        for v in [&mut world, &mut ms] {
            v.sort_by(f64::total_cmp);
        }
        all += world[16];
        println!(
            "{name:20} world {:5.2} worst {:5.2}   with HUD {:5.2} worst {:5.2}   slowest at {:3} deg   {sum:016x}",
            world[16], world[31], ms[16], ms[31], slow * 45 / 4
        );
    }
    println!("{:20} world {all:5.2}", "sum");
}
