//! The compass over the picture.

mod common;
use common::*;
use nethacked_scene::Dir8;
use nethacked_view::{Assets, Canvas, View};

/// The compass's red needle points north, whichever way the hero looks: up
/// on the dial when it is ahead, down when it is behind.
#[test]
fn the_compass_needle_points_north() {
    let mut v = View::new(Assets::builtin());
    v.take(fixture("lit_room")).unwrap();
    // The dial's middle and radius at 640 x 400, and red in the palette.
    let (cx, cy, reach) = (320i32, 38i32, 14i32);
    for (i, d) in Dir8::ALL.into_iter().enumerate() {
        v.set_facing(d);
        let mut px = vec![0u8; 640 * 400];
        v.render(&mut Canvas {
            width: 640,
            height: 400,
            pixels: &mut px,
        });
        let (mut sx, mut sy, mut n) = (0, 0, 0);
        for y in -reach..=reach {
            for x in -reach..=reach {
                let c = px[((cy + y) * 640 + cx + x) as usize];
                if x * x + y * y <= reach * reach && c / 16 == 2 {
                    (sx, sy, n) = (sx + x, sy + y, n + 1);
                }
            }
        }
        assert!(n > 15, "{d:?}: {n} red pixels");
        // N is ALL[2]; each step of the facing turns the dial back an eighth.
        let at = (2 - i as i32) as f32 * std::f32::consts::FRAC_PI_4;
        let (wx, wy) = (at.sin(), -at.cos());
        let len = ((sx * sx + sy * sy) as f32).sqrt();
        let along = (sx as f32 * wx + sy as f32 * wy) / len;
        assert!(along > 0.97, "{d:?}: the needle is off by {along}");
    }
}
