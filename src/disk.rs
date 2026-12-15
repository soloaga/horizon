//! The gas disk: how much energy it emits at each radius (Page and Thorne 1974).

use crate::kerr;

/// Flux emitted by a thin disk, up to a constant. Zero inside the innermost stable orbit.
/// Page and Thorne 1974, eq. 15n, with M = 1.
pub struct Flux {
    a: f64,
    x0: f64,
    roots: [f64; 3],
    peak: f64,
    pub peak_radius: f64,
}

impl Flux {
    pub fn new(spin: f64) -> Self {
        let a = if spin.abs() < 1e-6 { 1e-6 } else { spin };
        let t = a.acos() / 3.0;
        let third = std::f64::consts::PI / 3.0;
        let mut f = Flux {
            a,
            x0: kerr::isco(a).sqrt(),
            roots: [2.0 * (t - third).cos(), 2.0 * (t + third).cos(), -2.0 * t.cos()],
            peak: 1.0,
            peak_radius: 0.0,
        };
        let (mut best, mut at) = (0.0, 0.0);
        let r0 = kerr::isco(a);
        for i in 1..20000 {
            let r = r0 * (1.0 + i as f64 * 2e-4);
            let v = f.raw(r);
            if v > best {
                (best, at) = (v, r);
            }
        }
        f.peak = best;
        f.peak_radius = at;
        f
    }

    pub fn raw(&self, r: f64) -> f64 {
        let (a, x, x0) = (self.a, r.sqrt(), self.x0);
        if x <= x0 {
            return 0.0;
        }
        let mut s = x - x0 - 1.5 * a * (x / x0).ln();
        for i in 0..3 {
            let (p, q, t) = (self.roots[i], self.roots[(i + 1) % 3], self.roots[(i + 2) % 3]);
            s -= 3.0 * (p - a).powi(2) / (p * (p - q) * (p - t)) * ((x - p) / (x0 - p)).ln();
        }
        1.5 * s / (x.powi(4) * (x.powi(3) - 3.0 * x + 2.0 * a))
    }

    /// The flux, with its maximum at 1.
    pub fn at(&self, r: f64) -> f64 {
        self.raw(r) / self.peak
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The closed form against the integral it comes from (Page and Thorne 1974, eq. 11b).
    #[test]
    fn closed_form_matches_the_integral() {
        for a in [-0.8, 0.0, 0.5, 0.9, 0.998] {
            let f = Flux::new(a);
            let r0 = kerr::isco(a);
            let d = |g: &dyn Fn(f64) -> f64, r: f64| (g(r + 1e-5) - g(r - 1e-5)) / 2e-5;
            let om = |r: f64| kerr::omega(a, r);
            let lz = |r: f64| kerr::orbit_momentum(a, r);
            let k = |r: f64| kerr::orbit_energy(a, r) - om(r) * lz(r);
            let mut base = None;
            for m in [1.5, 2.5, 6.0] {
                let r = r0 * m;
                let n = 4000;
                let h = (r - r0) / n as f64;
                let sum: f64 = (0..n)
                    .map(|i| {
                        let q = r0 + (i as f64 + 0.5) * h;
                        k(q) * d(&lz, q) * h
                    })
                    .sum();
                let v = -d(&om, r) / k(r).powi(2) * sum / r;
                let ratio = f.raw(r) / v;
                let b = *base.get_or_insert(ratio);
                assert!((ratio / b - 1.0).abs() < 2e-3, "a={a} r={r}: {ratio} {b}");
            }
        }
    }

    #[test]
    fn schwarzschild_peak() {
        let f = Flux::new(0.0);
        assert!((f.peak_radius - 9.55).abs() < 0.02, "{}", f.peak_radius);
    }

    /// Far away the flux falls as r^-3, the Newtonian disk.
    #[test]
    fn far_field_is_newtonian() {
        let f = Flux::new(0.0);
        let s = (f.raw(4e8) / f.raw(1e8)).ln() / 4f64.ln();
        assert!((s + 3.0).abs() < 1e-3, "{s}");
    }
}
