//! Deterministic sprite and texture post-processing: background keying,
//! aspect-preserving bottom-centre fit, box-filter downscaling, and tiling.

use std::collections::VecDeque;

/// Seam continuity statistics for a square texture.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SeamMetrics {
    pub seam_diff: f32,
    pub interior_diff: f32,
    pub ratio: f32,
}

/// Quality metrics for a processed square sprite.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SpriteMetrics {
    pub opaque_pct: f32,
    pub bbox_w: u32,
    pub bbox_h: u32,
    pub magenta_residual: u32,
    pub palette_colors: u32,
}

/// Counts unique non-key engine palette indices used by opaque pixels.
pub fn palette_color_count(w: u32, h: u32, rgba: &[u8]) -> u32 {
    let pal = crate::palette::palette();
    let Ok(tex) = crate::assets::rgba_to_texture(&pal, w, h, rgba) else {
        return 0;
    };
    let mut seen = [false; 256];
    let mut count = 0u32;
    for &idx in &tex.px {
        if idx != crate::palette::KEY && !seen[idx as usize] {
            seen[idx as usize] = true;
            count += 1;
        }
    }
    count
}

/// Computes fill ratio, tight opaque bounds, leftover magenta count, and palette usage.
pub fn sprite_metrics(size: u32, rgba: &[u8]) -> SpriteMetrics {
    let total = (size * size) as usize;
    let mut opaque = 0u32;
    let mut magenta_residual = 0u32;
    for px in rgba.chunks_exact(4).take(total) {
        if px[3] >= 128 {
            opaque += 1;
            if is_magenta([px[0], px[1], px[2]]) {
                magenta_residual += 1;
            }
        }
    }
    let (bbox_w, bbox_h) =
        content_bounds(size, size, rgba).map_or((0, 0), |(x0, y0, x1, y1)| (x1 - x0, y1 - y0));
    let opaque_pct = if total > 0 {
        opaque as f32 * 100.0 / total as f32
    } else {
        0.0
    };
    SpriteMetrics {
        opaque_pct,
        bbox_w,
        bbox_h,
        magenta_residual,
        palette_colors: palette_color_count(size, size, rgba),
    }
}

fn dist_sq(a: [u8; 3], b: [u8; 3]) -> u32 {
    let dr = a[0] as i32 - b[0] as i32;
    let dg = a[1] as i32 - b[1] as i32;
    let db = a[2] as i32 - b[2] as i32;
    (dr * dr + dg * dg + db * db) as u32
}

fn rgb_at(rgba: &[u8], w: u32, x: u32, y: u32) -> [u8; 3] {
    let o = ((y * w + x) * 4) as usize;
    [rgba[o], rgba[o + 1], rgba[o + 2]]
}

pub fn corner_background(w: u32, h: u32, rgba: &[u8], tolerance: u32) -> [u8; 3] {
    let corners = [
        rgb_at(rgba, w, 0, 0),
        rgb_at(rgba, w, w - 1, 0),
        rgb_at(rgba, w, 0, h - 1),
        rgb_at(rgba, w, w - 1, h - 1),
    ];
    let mut best = corners[0];
    let mut best_sum = u64::MAX;
    for &c in &corners {
        let sum: u64 = corners.iter().map(|&o| dist_sq(c, o) as u64).sum();
        if sum < best_sum {
            best_sum = sum;
            best = c;
        }
    }
    let tol_sq = tolerance.saturating_mul(tolerance);
    let mut acc = [0u32; 3];
    let mut count = 0u32;
    for &c in &corners {
        if dist_sq(best, c) <= tol_sq {
            acc[0] += c[0] as u32;
            acc[1] += c[1] as u32;
            acc[2] += c[2] as u32;
            count += 1;
        }
    }
    if count == 0 {
        best
    } else {
        [
            (acc[0] / count) as u8,
            (acc[1] / count) as u8,
            (acc[2] / count) as u8,
        ]
    }
}

fn is_key_bg(c: [u8; 3]) -> bool {
    c[0] > 135
        && c[1] < 85
        && c[2] > 55
        && c[0] > c[1].saturating_add(75)
        && c[2] > c[1].saturating_add(25)
}

fn is_magenta(c: [u8; 3]) -> bool {
    c[0] > 170 && c[1] < 80 && c[2] > 95 && c[2] > c[1].saturating_add(30)
}

fn flood_key_background(w: u32, h: u32, rgba: &mut [u8], bg: [u8; 3], tolerance: u32) {
    let total = (w * h) as usize;
    let tol_sq = tolerance.saturating_mul(tolerance);
    let mut visited = vec![false; total];
    let mut queue = VecDeque::new();
    let push = |x: u32, y: u32, vis: &mut [bool], q: &mut VecDeque<(u32, u32)>| {
        let idx = (y * w + x) as usize;
        if !vis[idx] {
            vis[idx] = true;
            q.push_back((x, y));
        }
    };
    for x in 0..w {
        push(x, 0, &mut visited, &mut queue);
        push(x, h - 1, &mut visited, &mut queue);
    }
    for y in 0..h {
        push(0, y, &mut visited, &mut queue);
        push(w - 1, y, &mut visited, &mut queue);
    }
    while let Some((x, y)) = queue.pop_front() {
        let o = ((y * w + x) * 4) as usize;
        let a = rgba[o + 3];
        let rgb = [rgba[o], rgba[o + 1], rgba[o + 2]];
        if a < 128 || dist_sq(rgb, bg) <= tol_sq {
            rgba[o + 3] = 0;
            if x > 0 {
                push(x - 1, y, &mut visited, &mut queue);
            }
            if x + 1 < w {
                push(x + 1, y, &mut visited, &mut queue);
            }
            if y > 0 {
                push(x, y - 1, &mut visited, &mut queue);
            }
            if y + 1 < h {
                push(x, y + 1, &mut visited, &mut queue);
            }
        }
    }
}

fn clean_magenta_pockets_and_fringe(w: u32, h: u32, rgba: &mut [u8], bg: [u8; 3], tolerance: u32) {
    let inner_tol = tolerance / 2;
    let inner_sq = inner_tol.saturating_mul(inner_tol);
    for px in rgba.chunks_exact_mut(4) {
        let is_pinkish = px[2] > px[1].saturating_add(25);
        if px[3] >= 128 && is_pinkish && dist_sq([px[0], px[1], px[2]], bg) <= inner_sq {
            px[3] = 0;
        }
    }
    let fringe_tol = tolerance.saturating_mul(3) / 2;
    let fringe_sq = fringe_tol.saturating_mul(fringe_tol);
    let mut clear = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let o = ((y * w + x) * 4) as usize;
            if rgba[o + 3] < 128 {
                continue;
            }
            let touches_clear = (x > 0 && rgba[o - 4 + 3] < 128)
                || (x + 1 < w && rgba[o + 4 + 3] < 128)
                || (y > 0 && rgba[o - (w as usize) * 4 + 3] < 128)
                || (y + 1 < h && rgba[o + (w as usize) * 4 + 3] < 128);
            if !touches_clear {
                continue;
            }
            let [r, g, b] = [rgba[o], rgba[o + 1], rgba[o + 2]];
            let tinted = r > g.saturating_add(45) && b > g.saturating_add(25);
            if tinted && dist_sq([r, g, b], bg) <= fringe_sq {
                clear.push(o + 3);
            }
        }
    }
    for idx in clear {
        rgba[idx] = 0;
    }
}

fn content_bounds(w: u32, h: u32, rgba: &[u8]) -> Option<(u32, u32, u32, u32)> {
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0u32, 0u32);
    for y in 0..h {
        for x in 0..w {
            if rgba[((y * w + x) * 4 + 3) as usize] >= 128 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
}

fn box_sample_premul(
    w: u32,
    rgba: &[u8],
    rect: (f32, f32, f32, f32),
    opaque_only: bool,
) -> [u8; 4] {
    let (xa, ya, xb, yb) = rect;
    let (ix0, iy0) = (xa.floor() as u32, ya.floor() as u32);
    let (ix1, iy1) = (xb.ceil() as u32, yb.ceil() as u32);
    let (mut rs, mut gs, mut bs, mut asum, mut wsum) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for y in iy0..iy1 {
        let oy = (yb.min((y + 1) as f32) - ya.max(y as f32)).max(0.0) as f64;
        for x in ix0..ix1 {
            let ox = (xb.min((x + 1) as f32) - xa.max(x as f32)).max(0.0) as f64;
            let wt = ox * oy;
            if wt <= 0.0 {
                continue;
            }
            let o = ((y * w + x) * 4) as usize;
            let a = if opaque_only {
                1.0
            } else {
                rgba[o + 3] as f64 / 255.0
            };
            rs += rgba[o] as f64 * a * wt;
            gs += rgba[o + 1] as f64 * a * wt;
            bs += rgba[o + 2] as f64 * a * wt;
            asum += a * wt;
            wsum += wt;
        }
    }
    if asum <= 1e-9 || wsum <= 1e-9 {
        return [0, 0, 0, 0];
    }
    let out_a = if opaque_only {
        255
    } else {
        (asum / wsum * 255.0).round().clamp(0.0, 255.0) as u8
    };
    if out_a == 0 {
        return [0, 0, 0, 0];
    }
    [
        (rs / asum).round().clamp(0.0, 255.0) as u8,
        (gs / asum).round().clamp(0.0, 255.0) as u8,
        (bs / asum).round().clamp(0.0, 255.0) as u8,
        out_a,
    ]
}

/// Keys out the background, trims to content, fits into `out_size × out_size`
/// by aspect with feet at bottom centre, and box-filters to RGBA.
pub fn process_sprite(w: u32, h: u32, rgba: &[u8], out_size: u32, tolerance: u32) -> Vec<u8> {
    if w == 0 || h == 0 || out_size == 0 {
        return vec![0u8; (out_size * out_size * 4) as usize];
    }
    let mut img = rgba.to_vec();
    let bg = corner_background(w, h, &img, tolerance);
    flood_key_background(w, h, &mut img, bg, tolerance);
    if is_key_bg(bg) {
        clean_magenta_pockets_and_fringe(w, h, &mut img, bg, tolerance);
    }
    let Some((x0, y0, x1, y1)) = content_bounds(w, h, &img) else {
        return vec![0u8; (out_size * out_size * 4) as usize];
    };
    let (cw, ch) = (x1 - x0, y1 - y0);
    let (dw, dh) = if cw >= ch {
        let dh = ((ch as u64 * out_size as u64 + (cw as u64 / 2)) / cw as u64).max(1) as u32;
        (out_size, dh.min(out_size))
    } else {
        let dw = ((cw as u64 * out_size as u64 + (ch as u64 / 2)) / ch as u64).max(1) as u32;
        (dw.min(out_size), out_size)
    };
    let dst_x0 = (out_size - dw) / 2;
    let dst_y0 = out_size - dh;
    let mut out = vec![0u8; (out_size * out_size * 4) as usize];
    for dy in 0..dh {
        let ya = y0 as f32 + dy as f32 * ch as f32 / dh as f32;
        let yb = y0 as f32 + (dy + 1) as f32 * ch as f32 / dh as f32;
        for dx in 0..dw {
            let xa = x0 as f32 + dx as f32 * cw as f32 / dw as f32;
            let xb = x0 as f32 + (dx + 1) as f32 * cw as f32 / dw as f32;
            let px = box_sample_premul(w, &img, (xa, ya, xb, yb), false);
            let o = (((dst_y0 + dy) * out_size + (dst_x0 + dx)) * 4) as usize;
            out[o..o + 4].copy_from_slice(&px);
        }
    }
    if is_key_bg(bg) {
        crate::art_key::clear_backdrop(out_size, &mut out);
    }
    out
}

fn lerp_px(a: [u8; 3], b: [u8; 3], s: f32) -> [u8; 4] {
    let blend = |x: u8, y: u8| {
        (x as f32 * (1.0 - s) + y as f32 * s)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [blend(a[0], b[0]), blend(a[1], b[1]), blend(a[2], b[2]), 255]
}

fn make_tileable(side: u32, src: &[u8]) -> (u32, Vec<u8>) {
    if side < 8 {
        return (side, src.to_vec());
    }
    let margin = (side / 8).max(1);
    let core = side - margin;
    let mut hpass = vec![0u8; (core * side * 4) as usize];
    for y in 0..side {
        for x in 0..core {
            let dst = ((y * core + x) * 4) as usize;
            if x < margin {
                let t = (x as f32 + 0.5) / margin as f32;
                let s = t * t * (3.0 - 2.0 * t);
                let a = rgb_at(src, side, x + core, y);
                let b = rgb_at(src, side, x, y);
                hpass[dst..dst + 4].copy_from_slice(&lerp_px(a, b, s));
            } else {
                let p = rgb_at(src, side, x, y);
                hpass[dst..dst + 4].copy_from_slice(&[p[0], p[1], p[2], 255]);
            }
        }
    }
    let mut vpass = vec![0u8; (core * core * 4) as usize];
    for y in 0..core {
        for x in 0..core {
            let dst = ((y * core + x) * 4) as usize;
            if y < margin {
                let t = (y as f32 + 0.5) / margin as f32;
                let s = t * t * (3.0 - 2.0 * t);
                let a = rgb_at(&hpass, core, x, y + core);
                let b = rgb_at(&hpass, core, x, y);
                vpass[dst..dst + 4].copy_from_slice(&lerp_px(a, b, s));
            } else {
                let p = rgb_at(&hpass, core, x, y);
                vpass[dst..dst + 4].copy_from_slice(&[p[0], p[1], p[2], 255]);
            }
        }
    }
    (core, vpass)
}

fn channel_diff(a: [u8; 3], b: [u8; 3]) -> f64 {
    ((a[0] as i32 - b[0] as i32).abs()
        + (a[1] as i32 - b[1] as i32).abs()
        + (a[2] as i32 - b[2] as i32).abs()) as f64
        / 3.0
}

/// Computes mean RGB edge difference across wraparound seams versus interior.
pub fn seam_metrics(size: u32, rgba: &[u8]) -> SeamMetrics {
    if size < 2 {
        return SeamMetrics {
            seam_diff: 0.0,
            interior_diff: 0.0,
            ratio: 0.0,
        };
    }
    let mut seam_sum = 0.0f64;
    let mut seam_n = 0u64;
    for y in 0..size {
        seam_sum += channel_diff(rgb_at(rgba, size, size - 1, y), rgb_at(rgba, size, 0, y));
        seam_n += 1;
    }
    for x in 0..size {
        seam_sum += channel_diff(rgb_at(rgba, size, x, size - 1), rgb_at(rgba, size, x, 0));
        seam_n += 1;
    }
    let mut int_sum = 0.0f64;
    let mut int_n = 0u64;
    for y in 0..size {
        for x in 0..size - 1 {
            int_sum += channel_diff(rgb_at(rgba, size, x, y), rgb_at(rgba, size, x + 1, y));
            int_n += 1;
        }
    }
    for y in 0..size - 1 {
        for x in 0..size {
            int_sum += channel_diff(rgb_at(rgba, size, x, y), rgb_at(rgba, size, x, y + 1));
            int_n += 1;
        }
    }
    let seam_diff = (seam_sum / seam_n as f64) as f32;
    let interior_diff = (int_sum / int_n as f64) as f32;
    let ratio = if interior_diff > 0.0 {
        seam_diff / interior_diff
    } else {
        0.0
    };
    SeamMetrics {
        seam_diff,
        interior_diff,
        ratio,
    }
}

/// The centre square of an image, opaque: its side and its pixels.
fn centre_square(w: u32, h: u32, rgba: &[u8]) -> (u32, Vec<u8>) {
    let side = w.min(h);
    let x0 = (w - side) / 2;
    let y0 = (h - side) / 2;
    let mut crop = vec![0u8; (side * side * 4) as usize];
    for y in 0..side {
        for x in 0..side {
            let p = rgb_at(rgba, w, x0 + x, y0 + y);
            let o = ((y * side + x) * 4) as usize;
            crop[o..o + 4].copy_from_slice(&[p[0], p[1], p[2], 255]);
        }
    }
    (side, crop)
}

/// Box-filters a square down to `out_size × out_size`.
fn shrink(core: u32, src: &[u8], out_size: u32) -> Vec<u8> {
    let mut out = vec![0u8; (out_size * out_size * 4) as usize];
    for dy in 0..out_size {
        let ya = dy as f32 * core as f32 / out_size as f32;
        let yb = (dy + 1) as f32 * core as f32 / out_size as f32;
        for dx in 0..out_size {
            let xa = dx as f32 * core as f32 / out_size as f32;
            let xb = (dx + 1) as f32 * core as f32 / out_size as f32;
            let px = box_sample_premul(core, src, (xa, ya, xb, yb), true);
            let o = ((dy * out_size + dx) * 4) as usize;
            out[o..o + 4].copy_from_slice(&px);
        }
    }
    out
}

/// Crops the centre square, blends opposite edges for seamless tiling, and
/// box-filters down to `out_size × out_size` opaque RGBA.
pub fn process_texture(w: u32, h: u32, rgba: &[u8], out_size: u32) -> (Vec<u8>, SeamMetrics) {
    let (side, crop) = centre_square(w, h, rgba);
    let (core, tiled) = make_tileable(side, &crop);
    let out = shrink(core, &tiled, out_size);
    let metrics = seam_metrics(out_size, &out);
    (out, metrics)
}

/// The row of the eyes in every finished portrait, of 64.
pub const EYES: u32 = 32;

/// A portrait: the centre square made small. It keeps its background, and
/// it never tiles. `eyes` is the row of the eyes, of 64: the picture slides
/// to bring it to [`EYES`], and the edge row fills what that uncovers.
pub fn process_portrait(w: u32, h: u32, rgba: &[u8], out_size: u32, eyes: u32) -> Vec<u8> {
    let (side, crop) = centre_square(w, h, rgba);
    let slide = (eyes as i32 - EYES as i32) * side as i32 / 64;
    let row = side as usize * 4;
    let mut slid = Vec::with_capacity(crop.len());
    for y in 0..side as i32 {
        let from = (y + slide).clamp(0, side as i32 - 1) as usize * row;
        slid.extend_from_slice(&crop[from..from + row]);
    }
    shrink(side, &slid, out_size)
}

/// Writes an 8-bit RGBA PNG deterministically.
#[cfg(feature = "snap")]
pub fn write_rgba_png(path: &std::path::Path, w: u32, h: u32, rgba: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc
        .write_header()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    wr.write_image_data(rgba)
        .map_err(|e| format!("{}: {e}", path.display()))
}
