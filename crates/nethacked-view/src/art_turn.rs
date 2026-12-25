//! Turning a generated picture: the model draws a weapon upright, and the
//! hand holds it by its lower left end.

use nethacked_scene::trig;

/// The picture turned `degrees` clockwise about its middle, on a square that
/// holds all of it; the corners are filled with `ground`.
pub fn turned(w: u32, h: u32, rgba: &[u8], degrees: f32, ground: [u8; 3]) -> (u32, Vec<u8>) {
    let (wf, hf) = (w as f32, h as f32);
    let side = (wf * wf + hf * hf).sqrt().ceil() as u32;
    let turn = degrees.to_radians();
    let (sin, cos) = (trig::sin(turn), trig::cos(turn));
    let mid = side as f32 / 2.0;
    let mut out = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..side {
        for x in 0..side {
            let (dx, dy) = (x as f32 + 0.5 - mid, y as f32 + 0.5 - mid);
            // back to where this pixel was
            let (sx, sy) = (
                cos * dx + sin * dy + wf / 2.0,
                cos * dy - sin * dx + hf / 2.0,
            );
            if sx >= 0.0 && sy >= 0.0 && sx < wf && sy < hf {
                let o = ((sy as u32 * w + sx as u32) * 4) as usize;
                out.extend_from_slice(&rgba[o..o + 4]);
            } else {
                out.extend_from_slice(&[ground[0], ground[1], ground[2], 255]);
            }
        }
    }
    (side, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one white pixel of a turned picture that is black elsewhere.
    fn white(side: u32, px: &[u8]) -> Vec<(u32, u32)> {
        let all = px.chunks_exact(4).enumerate();
        all.filter(|(_, p)| p[..3] == [255; 3])
            .map(|(i, _)| (i as u32 % side, i as u32 / side))
            .collect()
    }

    #[test]
    fn the_point_goes_from_the_top_to_the_upper_right() {
        // white along the top edge's middle
        let (w, h) = (40, 40);
        let mut px = [0, 0, 0, 255].repeat(w * h);
        for x in 18..22 {
            px[x * 4..x * 4 + 3].fill(255);
        }
        let (side, out) = turned(w as u32, h as u32, &px, 45.0, [9, 9, 9]);
        let tip = white(side, &out);
        assert!(!tip.is_empty());
        assert!(tip.iter().all(|&(x, y)| x > side / 2 && y < side / 2));
        assert_eq!(out[..4], [9, 9, 9, 255]); // the corner is ground
        let (side, out) = turned(w as u32, h as u32, &px, 225.0, [9, 9, 9]);
        let tip = white(side, &out);
        assert!(tip.iter().all(|&(x, y)| x < side / 2 && y > side / 2));
    }
}
