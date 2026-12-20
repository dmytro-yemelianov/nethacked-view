//! The only place that does trigonometry, logarithms and powers.
//!
//! The platform's libm gives different last bits on different machines
//! (macOS, glibc and wasm each have their own `sin`, `atan2`, `powf`), and a
//! pixel is a bit away from a boundary often enough to flip. So nothing that
//! draws calls those. Here each function is a range reduction and then a
//! fixed polynomial or series in plain `f64` arithmetic: `+ - * /`, `sqrt`,
//! `round` and `floor` are exact in IEEE 754 and the same everywhere. No
//! fused multiply-add is used, so the compiler may not change the result.
//!
//! Accuracy is about 1e-9, far beyond what an 8-bit picture can tell.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, LN_2, PI, TAU};

/// The sine of `x` radians.
pub fn sin(x: f32) -> f32 {
    sin64(x as f64) as f32
}

/// The cosine of `x` radians.
pub fn cos(x: f32) -> f32 {
    sin64(x as f64 + FRAC_PI_2) as f32
}

/// The tangent of `x` radians.
pub fn tan(x: f32) -> f32 {
    let x = x as f64;
    (sin64(x) / sin64(x + FRAC_PI_2)) as f32
}

/// The angle of the point (`x`, `y`) from the x axis, in (-pi, pi].
pub fn atan2(y: f32, x: f32) -> f32 {
    atan2_64(y as f64, x as f64) as f32
}

/// `x` to the power `y`, for `x >= 0`; zero for `x <= 0`.
pub fn powf(x: f32, y: f32) -> f32 {
    if x <= 0.0 || !x.is_finite() {
        return 0.0;
    }
    exp64(y as f64 * ln64(x as f64)) as f32
}

fn sin64(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    // Into [-pi, pi], then into [-pi/2, pi/2] by sin(pi - x) = sin x.
    let mut r = x - (x / TAU).round() * TAU;
    if r > FRAC_PI_2 {
        r = PI - r;
    } else if r < -FRAC_PI_2 {
        r = -PI - r;
    }
    let r2 = r * r;
    // Taylor to r^19: the next term is below 1e-10 on [-pi/2, pi/2].
    let mut term = r;
    let mut sum = r;
    let mut k = 1.0;
    while k < 19.0 {
        term = -term * r2 / ((k + 1.0) * (k + 2.0));
        sum += term;
        k += 2.0;
    }
    sum
}

fn atan2_64(y: f64, x: f64) -> f64 {
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    let (ax, ay) = (x.abs(), y.abs());
    let a = if ay <= ax {
        atan_unit(ay / ax)
    } else {
        FRAC_PI_2 - atan_unit(ax / ay)
    };
    let a = if x < 0.0 { PI - a } else { a };
    if y < 0.0 {
        -a
    } else {
        a
    }
}

/// The arctangent of `t` in [0, 1].
fn atan_unit(t: f64) -> f64 {
    // atan t = pi/8 + atan((t - c) / (1 + t c)), c = tan(pi/8) = sqrt 2 - 1.
    let c = 2.0f64.sqrt() - 1.0;
    let (base, z) = if t > c {
        (FRAC_PI_4 / 2.0, (t - c) / (1.0 + t * c))
    } else {
        (0.0, t)
    };
    // |z| <= 0.4142: z^25 / 25 is below 1e-11.
    let z2 = z * z;
    let mut pow = z;
    let mut sum = z;
    let mut n = 3.0;
    while n < 26.0 {
        pow = -pow * z2;
        sum += pow / n;
        n += 2.0;
    }
    base + sum
}

fn ln64(x: f64) -> f64 {
    // x = m * 2^e with m in [sqrt(1/2), sqrt 2), by the bits: exact.
    let bits = x.to_bits();
    let mut e = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if m > std::f64::consts::SQRT_2 {
        m /= 2.0;
        e += 1;
    }
    // ln m = 2 atanh z, z = (m - 1) / (m + 1), |z| <= 0.172.
    let z = (m - 1.0) / (m + 1.0);
    let z2 = z * z;
    let mut pow = z;
    let mut sum = 0.0;
    let mut n = 1.0;
    while n < 24.0 {
        sum += pow / n;
        pow *= z2;
        n += 2.0;
    }
    e as f64 * LN_2 + 2.0 * sum
}

fn exp64(x: f64) -> f64 {
    let x = x.clamp(-700.0, 700.0);
    let k = (x / LN_2).round();
    let r = x - k * LN_2;
    // Taylor to r^16 on |r| <= 0.347.
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut n = 1.0;
    while n <= 16.0 {
        term = term * r / n;
        sum += term;
        n += 1.0;
    }
    sum * f64::from_bits(((k as i64 + 1023) as u64) << 52)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_functions_agree_with_libm_to_a_hair() {
        // libm is used here only to measure: this is a test, not drawing.
        let mut x = -40.0f32;
        while x < 40.0 {
            assert!((sin(x) - x.sin()).abs() < 2e-6, "sin {x}");
            assert!((cos(x) - x.cos()).abs() < 2e-6, "cos {x}");
            x += 0.037;
        }
        for k in -20..=20 {
            let x = k as f32 * 0.07;
            assert!((tan(x) - x.tan()).abs() < 2e-6, "tan {x}");
        }
        for (y, x) in [
            (0.0, -1.0),
            (-1.0, -1.0),
            (3.0, 0.5),
            (-2.0, 7.0),
            (0.0, 0.0),
        ] {
            assert!(
                (atan2(y, x) - f32::atan2(y, x)).abs() < 2e-6,
                "atan2 {y} {x}"
            );
        }
        for (b, e) in [(0.5f32, 1.15f32), (0.9, 1.1), (3.0, 2.5), (0.01, 0.4)] {
            let want = b.powf(e);
            assert!(
                (powf(b, e) - want).abs() < 2e-6 * want.max(1.0),
                "pow {b} {e}"
            );
        }
        assert_eq!(powf(0.0, 2.0), 0.0);
    }
}
