//! Repeatable noise: the same point always gives the same value, at any image size.

#[inline(always)]
pub fn hash(x: i32, y: i32, s: u32) -> u32 {
    let mut h =
        (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ s.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

#[inline(always)]
pub fn unit(h: u32) -> f64 {
    h as f64 * (1.0 / 4_294_967_296.0)
}

/// 2D gradient noise. `period` is the number of cells after which `y` repeats (0: never).
#[inline]
pub fn gradient(x: f64, y: f64, period: i32, seed: u32) -> f64 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (ix, iy) = (ix as i32, iy as i32);
    let wrap = |v: i32| if period > 0 { v.rem_euclid(period) } else { v };
    let g = |dx: i32, dy: i32| {
        let h = hash(ix.wrapping_add(dx), wrap(iy.wrapping_add(dy)), seed);
        let (u, v) = (unit(h) * 2.0 - 1.0, unit(h.wrapping_mul(0x9E37_79B1)) * 2.0 - 1.0);
        u * (fx - dx as f64) + v * (fy - dy as f64)
    };
    let s = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (sx, sy) = (s(fx), s(fy));
    let a = g(0, 0) + (g(1, 0) - g(0, 0)) * sx;
    let b = g(0, 1) + (g(1, 1) - g(0, 1)) * sx;
    // Scaled to a standard deviation close to 1.
    (a + (b - a) * sy) * 3.9
}

pub fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Soft multi-octave noise on the sphere, for the Milky Way.
pub fn cloud(p: [f64; 3], octaves: u32, seed: u32) -> f64 {
    let (mut f, mut a, mut s, mut w) = (1.0, 1.0, 0.0, 0.0);
    for i in 0..octaves {
        let q = p.map(|v| v * f);
        let k = seed + i * 7;
        s += a
            * (gradient(q[0] + 0.7 * q[2], q[1] - 0.6 * q[2], 0, k)
                + gradient(q[2] + 0.5 * q[1], q[0] + 11.0, 0, k + 3))
            * 0.7;
        w += a * a;
        f *= 2.03;
        a *= 0.58;
    }
    s / f64::sqrt(w)
}
