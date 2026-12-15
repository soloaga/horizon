//! The Kerr metric in geometric units: G = c = M = 1.
//! `a` is the spin, from -1 to 1. Negative means the disk turns against the hole.

/// Radius of the event horizon.
pub fn horizon(a: f64) -> f64 {
    1.0 + (1.0 - a * a).max(0.0).sqrt()
}

/// Innermost stable circular orbit (Bardeen, Press and Teukolsky 1972, eq. 2.21).
pub fn isco(a: f64) -> f64 {
    let z1 = 1.0 + (1.0 - a * a).cbrt() * ((1.0 + a).cbrt() + (1.0 - a).cbrt());
    let z2 = (3.0 * a * a + z1 * z1).sqrt();
    let s = if a < 0.0 { -1.0 } else { 1.0 };
    3.0 + z2 - s * ((3.0 - z1) * (3.0 + z1 + 2.0 * z2)).sqrt()
}

/// Circular orbit of light in the equatorial plane.
pub fn photon_orbit(a: f64) -> f64 {
    2.0 * (1.0 + (2.0 / 3.0 * (-a).acos()).cos())
}

/// Angular velocity of a circular equatorial orbit.
pub fn omega(a: f64, r: f64) -> f64 {
    1.0 / (r.powf(1.5) + a)
}

/// Time component of the four-velocity on that orbit.
pub fn orbit_ut(a: f64, r: f64) -> f64 {
    let s = a / r.powf(1.5);
    (1.0 + s) / (1.0 - 3.0 / r + 2.0 * s).sqrt()
}

/// Energy per unit mass on that orbit.
pub fn orbit_energy(a: f64, r: f64) -> f64 {
    let s = a / r.powf(1.5);
    (1.0 - 2.0 / r + s) / (1.0 - 3.0 / r + 2.0 * s).sqrt()
}

/// Angular momentum per unit mass on that orbit.
pub fn orbit_momentum(a: f64, r: f64) -> f64 {
    let s = a / r.powf(1.5);
    r.sqrt() * (1.0 - 2.0 * s + a * a / (r * r)) / (1.0 - 3.0 / r + 2.0 * s).sqrt()
}

/// Frequency shift between the gas and a distant observer, for a photon with angular momentum
/// `l` per unit energy. Doppler and gravitational shifts together.
pub fn redshift(a: f64, r: f64, l: f64) -> f64 {
    1.0 / (orbit_ut(a, r) * (1.0 - omega(a, r) * l))
}

/// Constants `(l, Q)` of the spherical photon orbit of radius `r`. They give the exact edge of
/// the shadow (Bardeen 1973).
pub fn critical_constants(a: f64, r: f64) -> (f64, f64) {
    let l = -(r.powi(3) - 3.0 * r * r + a * a * r + a * a) / (a * (r - 1.0));
    let q = -r.powi(3) * (r.powi(3) - 6.0 * r * r + 9.0 * r - 4.0 * a * a) / (a * a * (r - 1.0) * (r - 1.0));
    (l, q)
}

/// Edge of the shadow for an observer at infinity with inclination `inc`, in radians from the
/// axis. Returns the upper half as `(alpha, beta)` points, in units of M.
pub fn shadow_outline(a: f64, inc: f64, n: usize) -> Vec<(f64, f64)> {
    if a.abs() < 1e-6 {
        let b = 27f64.sqrt();
        return (0..=n)
            .map(|i| {
                let t = std::f64::consts::PI * i as f64 / n as f64;
                (-b * t.cos(), b * t.sin())
            })
            .collect();
    }
    let (r0, r1) = (photon_orbit(a), photon_orbit(-a));
    let (s, c) = inc.sin_cos();
    let mut v: Vec<(f64, f64)> = (0..=n)
        .filter_map(|i| {
            // Denser sampling at both ends, where the curve closes.
            let t = 0.5 - 0.5 * (std::f64::consts::PI * i as f64 / n as f64).cos();
            let (l, q) = critical_constants(a, r0 + (r1 - r0) * t);
            let b2 = q + a * a * c * c - l * l * c * c / (s * s);
            (b2 >= 0.0).then(|| (-l / s, b2.sqrt()))
        })
        .collect();
    v.sort_by(|p, q| p.0.total_cmp(&q.0));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(x: f64, y: f64, e: f64) {
        assert!((x - y).abs() < e, "{x} is not {y} (tolerance {e})");
    }
    #[test]
    fn known_orbits() {
        near(isco(0.0), 6.0, 1e-12);
        near(isco(1.0), 1.0, 1e-6);
        near(isco(-1.0), 9.0, 1e-12);
        near(isco(0.998), 1.2370, 1e-4);
        near(photon_orbit(0.0), 3.0, 1e-12);
        near(photon_orbit(1.0), 1.0, 1e-6);
        near(photon_orbit(-1.0), 4.0, 1e-12);
        near(horizon(0.0), 2.0, 1e-12);
    }
    #[test]
    fn isco_is_the_energy_minimum() {
        for a in [-0.9, -0.3, 0.0, 0.5, 0.9, 0.998] {
            let r = isco(a);
            let h = 1e-4;
            let d = (orbit_energy(a, r + h) - orbit_energy(a, r - h)) / (2.0 * h);
            near(d, 0.0, 1e-6);
        }
    }
    #[test]
    fn efficiency() {
        near(1.0 - orbit_energy(0.0, 6.0), 0.0571909584, 1e-9);
        near(1.0 - orbit_energy(0.998, isco(0.998)), 0.3210, 1e-3);
    }
    #[test]
    fn slow_spin_shadow_is_round() {
        for (x, y) in shadow_outline(1e-4, 1.2, 64) {
            near(x.hypot(y), 27f64.sqrt(), 2e-3);
        }
    }
}
