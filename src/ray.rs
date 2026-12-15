//! The path of a light ray, followed backwards from the camera.
//!
//! In Mino time, `u = cos(theta)` and `w = 1/r` decouple, and each one obeys a polynomial equation
//! that stays regular at its turning points. The derivation is in `docs/physics.md`.

use crate::kerr;

/// How many crossings of the disk plane are recorded at most.
pub const MAX_HITS: usize = 5;

/// One crossing of the disk plane.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hit {
    pub r: f64,
    pub phi: f64,
    /// Light travel time from that point to the camera.
    pub delay: f64,
    /// How many times the ray had crossed the plane before, inside the disk or not.
    pub order: u8,
}

/// How a ray ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    /// Falls through the horizon.
    Hole,
    /// Escapes to the sky, in the direction `(theta, phi)`.
    Sky { theta: f64, phi: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Trace {
    pub l: f64,
    pub q: f64,
    pub hits: [Hit; MAX_HITS],
    pub n: usize,
    pub end: End,
}

/// An observer at rest with respect to the local rotation of space (ZAMO), at radius `r` and
/// inclination `theta` from the axis.
#[derive(Clone, Copy, Debug)]
pub struct Observer {
    pub a: f64,
    pub r: f64,
    pub theta: f64,
}

/// Initial state: position, derivatives and constants of motion.
#[derive(Clone, Copy, Debug)]
pub struct Launch {
    pub l: f64,
    pub q: f64,
    pub w: f64,
    pub dw: f64,
    pub u: f64,
    pub du: f64,
}

impl Observer {
    /// `forward` points at the hole, `right` along the rotation of the near side of the disk, `up` at
    /// the north pole. The vector must have unit length.
    pub fn launch(&self, forward: f64, right: f64, up: f64) -> Launch {
        let (a, r) = (self.a, self.r);
        let (s, c) = self.theta.sin_cos();
        let sigma = r * r + a * a * c * c;
        let delta = r * r - 2.0 * r + a * a;
        let big = (r * r + a * a).powi(2) - a * a * delta * s * s;
        let lapse = (sigma * delta / big).sqrt();
        let drag = 2.0 * a * r / big;
        // The real photon travels against the line of sight.
        let momentum = (big / sigma).sqrt() * s * -right;
        let energy = lapse + drag * momentum;
        let l = momentum / energy;
        let p_theta = sigma.sqrt() * up / energy;
        let q = p_theta * p_theta + c * c * (l * l / (s * s) - a * a);
        let p_r = (sigma / delta).sqrt() * forward / energy;
        // Backwards in Mino time.
        let dr = -delta * p_r;
        Launch { l, q, w: 1.0 / r, dw: -dr / (r * r), u: c, du: s * p_theta }
    }
}

/// Below this Q the ray never gets near the axis.
const FLAT: f64 = 1e-9;

/// Coefficients of the radial and polar equations.
#[derive(Clone, Copy)]
struct Field {
    a: f64,
    l: f64,
    q: f64,
    p2: f64,
    p3: f64,
    p4: f64,
    u2: f64,
}

impl Field {
    fn new(a: f64, l: f64, q: f64) -> Self {
        Field { a, l, q, p2: a * a - l * l - q, p3: 2.0 * ((l - a).powi(2) + q), p4: -a * a * q, u2: q + l * l - a * a }
    }
    #[inline(always)]
    fn ddw(&self, w: f64) -> f64 {
        w * (self.p2 + w * (1.5 * self.p3 + w * 2.0 * self.p4))
    }
    #[inline(always)]
    fn ddu(&self, u: f64) -> f64 {
        -u * (self.u2 + 2.0 * self.a * self.a * u * u)
    }
    /// dphi/dlambda without the part solved in closed form by [`Field::swing`].
    #[inline(always)]
    fn dphi(&self, w: f64, u: f64) -> f64 {
        let (a, l) = (self.a, self.l);
        let d = 1.0 - 2.0 * w + a * a * w * w;
        let u2 = a * a * u * u;
        // An equatorial ray has no axis to worry about.
        let rest = if self.q > FLAT { l * u2 / (self.q + u2) } else { l / (1.0 - u * u) };
        rest + a * w * (2.0 - a * l * w) / d
    }
    /// The term `l / (1 - u^2)` blows up near the axis. Nearly all of it is the exact derivative of
    /// `atan2(l u, u')`: this is that angle, and `dphi` keeps a smooth remainder.
    #[inline(always)]
    fn swing(&self, u: f64, du: f64) -> f64 {
        if self.q > FLAT { (self.l * u).atan2(du) } else { 0.0 }
    }
    /// Rotation between two values of `swing`. It always turns towards the sign of `l`.
    #[inline(always)]
    fn turned(&self, from: f64, to: f64) -> f64 {
        let s = if self.l < 0.0 { -1.0 } else { 1.0 };
        s * (((to - from) * s + 0.5).rem_euclid(std::f64::consts::TAU) - 0.5)
    }
    /// dt/dlambda. Diverges at infinity, so it is only used up to the disk.
    #[inline(always)]
    fn dt(&self, w: f64, u: f64) -> f64 {
        let (a, w2) = (self.a, w * w);
        let d = 1.0 - 2.0 * w + a * a * w2;
        let k = 1.0 + a * a * w2;
        k * (k - a * self.l * w2) / (w2 * d) + a * self.l - a * a * (1.0 - u * u)
    }
}

/// One fourth-order Runge-Kutta-Nystrom step for `y'' = f(y)`.
#[inline(always)]
fn nystrom(y: f64, v: f64, h: f64, f: impl Fn(f64) -> f64) -> (f64, f64) {
    let k1 = f(y);
    let k2 = f(y + 0.5 * h * v + 0.125 * h * h * k1);
    let k3 = f(y + h * v + 0.5 * h * h * k2);
    (y + h * v + h * h / 6.0 * (k1 + 2.0 * k2), v + h / 6.0 * (k1 + 4.0 * k2 + k3))
}

/// Quintic Hermite interpolation from value, velocity and acceleration at both ends.
#[derive(Clone, Copy)]
struct Quintic([f64; 6]);
impl Quintic {
    #[inline(always)]
    fn new(h: f64, y0: f64, v0: f64, g0: f64, y1: f64, v1: f64, g1: f64) -> Self {
        let (v0, v1, g0, g1) = (v0 * h, v1 * h, g0 * h * h, g1 * h * h);
        let d = y1 - y0;
        Quintic([
            y0,
            v0,
            0.5 * g0,
            10.0 * d - 6.0 * v0 - 4.0 * v1 - 1.5 * g0 + 0.5 * g1,
            -15.0 * d + 8.0 * v0 + 7.0 * v1 + 1.5 * g0 - g1,
            6.0 * d - 3.0 * (v0 + v1) + 0.5 * (g1 - g0),
        ])
    }
    #[inline(always)]
    fn at(&self, s: f64) -> f64 {
        self.0.iter().rev().fold(0.0, |t, c| t * s + c)
    }
    /// Derivative with respect to the fraction of the step.
    #[inline(always)]
    fn slope(&self, s: f64) -> f64 {
        let c = &self.0;
        c[1] + s * (2.0 * c[2] + s * (3.0 * c[3] + s * (4.0 * c[4] + s * 5.0 * c[5])))
    }
    /// Root in [0, 1], given a sign change: Illinois method.
    fn root(&self) -> f64 {
        let (mut x0, mut x1) = (0.0, 1.0);
        let (mut f0, mut f1) = (self.at(0.0), self.at(1.0));
        for _ in 0..60 {
            let x = (x0 * f1 - x1 * f0) / (f1 - f0);
            let f = self.at(x);
            if f.abs() < 1e-15 || (x1 - x0).abs() < 1e-14 {
                return x;
            }
            if (f > 0.0) == (f1 > 0.0) {
                (x1, f1) = (x, f);
                f0 *= 0.5;
            } else {
                (x0, f0) = (x, f);
                f1 *= 0.5;
            }
        }
        0.5 * (x0 + x1)
    }
}

/// Integral from 0 to `s` (fraction of the step) of a function known at 0, 1/2 and 1.
#[inline(always)]
fn partial(h: f64, s: f64, f0: f64, fm: f64, f1: f64) -> f64 {
    let b = -3.0 * f0 + 4.0 * fm - f1;
    let c = 2.0 * f0 - 4.0 * fm + 2.0 * f1;
    h * s * (f0 + s * (0.5 * b + s * c / 3.0))
}

/// Follows a ray. `r_in` and `r_out` limit which crossings are recorded; `fine` divides the step.
pub fn trace(obs: &Observer, s: &Launch, r_in: f64, r_out: f64, fine: f64) -> Trace {
    walk(obs, s, r_in, r_out, fine, |_, _, _| ())
}

/// Same as [`trace`], reporting every point of the path: `(w, u, phi)`.
pub fn walk(obs: &Observer, s: &Launch, r_in: f64, r_out: f64, fine: f64, mut see: impl FnMut(f64, f64, f64)) -> Trace {
    let f = Field::new(obs.a, s.l, s.q);
    let hole = 1.0 / kerr::horizon(obs.a);
    let base = 0.08 / fine / (s.l * s.l + s.q.abs() + 9.0).sqrt();
    let (mut w, mut dw, mut u, mut du) = (s.w, s.dw, s.u, s.du);
    let (mut phi, mut time) = (0.0, 0.0);
    let mut out = Trace { l: s.l, q: s.q, hits: [Hit::default(); MAX_HITS], n: 0, end: End::Hole };
    let h = base;
    let mut swing = f.swing(u, du);
    let mut order = 0;
    for _ in 0..(6000.0 * fine) as usize {
        see(w, u, phi);
        let (w1, dw1) = nystrom(w, dw, h, |x| f.ddw(x));
        let (u1, du1) = nystrom(u, du, h, |x| f.ddu(x));
        if w1 >= hole {
            return out;
        }
        let qw = Quintic::new(h, w, dw, f.ddw(w), w1, dw1, f.ddw(w1));
        let qu = Quintic::new(h, u, du, f.ddu(u), u1, du1, f.ddu(u1));
        let (wm, um) = (qw.at(0.5), qu.at(0.5));
        let (p0, pm, p1) = (f.dphi(w, u), f.dphi(wm, um), f.dphi(w1.max(0.0), u1));
        let leaves = w1 <= 0.0;
        let last = if leaves { qw.root() } else { 1.0 };
        if (u > 0.0) != (u1 > 0.0) {
            let x = qu.root();
            let r = 1.0 / qw.at(x);
            if x <= last && r >= r_in && r <= r_out && out.n < MAX_HITS {
                let (t0, t1) = (f.dt(w, u), f.dt(qw.at(x), 0.0));
                let mid = f.dt(qw.at(0.5 * x), qu.at(0.5 * x));
                out.hits[out.n] = Hit {
                    r,
                    phi: phi - partial(h, x, p0, pm, p1) - f.turned(swing, f.swing(0.0, qu.slope(x))),
                    delay: time + h * x / 6.0 * (t0 + 4.0 * mid + t1),
                    order,
                };
                out.n += 1;
            }
            order += 1;
        }
        if leaves {
            let end = f.swing(qu.at(last), qu.slope(last) / h);
            let phi = phi - partial(h, last, p0, pm, p1) - f.turned(swing, end);
            see(0.0, qu.at(last), phi);
            out.end = End::Sky { theta: qu.at(last).clamp(-1.0, 1.0).acos(), phi };
            return out;
        }
        let next = f.swing(u1, du1);
        phi -= h / 6.0 * (p0 + 4.0 * pm + p1) + f.turned(swing, next);
        swing = next;
        time += h / 6.0 * (f.dt(w, u) + 4.0 * f.dt(wm, um) + f.dt(w1, u1));
        (w, dw, u, du) = (w1, dw1, u1, du1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    /// Shoots at an angle `psi` from the centre, towards `(right, up)`.
    fn shoot(o: &Observer, psi: f64, dir: f64) -> Launch {
        o.launch(psi.cos(), psi.sin() * dir.cos(), psi.sin() * dir.sin())
    }

    #[test]
    fn null_condition_holds_at_launch() {
        let o = Observer { a: 0.9, r: 40.0, theta: 1.3 };
        for i in 0..12 {
            let s = shoot(&o, 0.2, i as f64);
            let f = Field::new(o.a, s.l, s.q);
            let w = s.w;
            let p = 1.0 + w * w * (f.p2 + w * (f.p3 + w * f.p4));
            assert!((p - s.dw * s.dw).abs() < 1e-12, "{p} {}", s.dw * s.dw);
        }
    }

    /// Schwarzschild shadow seen from `r`: sin(psi) = sqrt(27) sqrt(1 - 2/r) / r (Synge 1966).
    #[test]
    fn schwarzschild_shadow() {
        for r in [10.0, 30.0, 500.0] {
            let o = Observer { a: 0.0, r, theta: 1.1 };
            let exact = (27f64.sqrt() * (1.0 - 2.0 / r).sqrt() / r).asin();
            for dir in [0.3, 2.0, 4.4] {
                let (mut lo, mut hi) = (0.5 * exact, 1.5 * exact);
                for _ in 0..40 {
                    let m = 0.5 * (lo + hi);
                    match trace(&o, &shoot(&o, m, dir), 6.0, 30.0, 1.0).end {
                        End::Hole => lo = m,
                        _ => hi = m,
                    }
                }
                assert!((lo / exact - 1.0).abs() < 2e-6, "r={r} dir={dir}: {}", lo / exact - 1.0);
            }
        }
    }

    /// Weak deflection: 4/b + 15 pi/(4 b^2) + 128/(3 b^3) (Keeton and Petters 2005).
    #[test]
    fn weak_deflection() {
        let o = Observer { a: 0.0, r: 1e7, theta: PI / 2.0 };
        for b in [100.0, 300.0, 1000.0] {
            let s = Launch { l: -b, q: 0.0, w: 0.0, dw: 1.0, u: 0.0, du: 0.0 };
            let End::Sky { phi, .. } = trace(&o, &s, 6.0, 7.0, 4.0).end else { panic!() };
            let bend = phi.abs() - PI;
            let theory = 4.0 / b + 15.0 * PI / 4.0 / (b * b) + 128.0 / 3.0 / b.powi(3);
            assert!((bend / theory - 1.0).abs() < 3e-4, "b={b}: {bend} {theory}");
        }
    }

    /// The edge of the Kerr shadow measured with rays, against Bardeen's exact curve.
    #[test]
    fn kerr_shadow_matches_bardeen() {
        let (a, inc) = (0.95, 80f64.to_radians());
        let o = Observer { a, r: 1e5, theta: inc };
        let line = kerr::shadow_outline(a, inc, 4000);
        for dir in [0.2, 1.0, 1.9, 2.9] {
            let (mut lo, mut hi) = (1.0 / o.r, 9.0 / o.r);
            for _ in 0..45 {
                let m = 0.5 * (lo + hi);
                match trace(&o, &shoot(&o, m, dir), 2.0, 30.0, 1.0).end {
                    End::Hole => lo = m,
                    _ => hi = m,
                }
            }
            let s = shoot(&o, lo, dir);
            let x = -s.l / inc.sin();
            let y = (s.q + a * a * inc.cos().powi(2) - s.l * s.l / inc.tan().powi(2)).sqrt();
            let k = line.partition_point(|p| p.0 < x).clamp(1, line.len() - 1);
            let (p, q) = (line[k - 1], line[k]);
            let e = p.1 + (q.1 - p.1) * (x - p.0) / (q.0 - p.0);
            assert!((y - e).abs() < 3e-3, "dir={dir}: {x} {y} {e}");
        }
    }

    /// Halving the step twice does not change the result.
    #[test]
    fn step_converges() {
        let o = Observer { a: 0.9, r: 40.0, theta: 1.35 };
        let mut worst: f64 = 0.0;
        for i in 0..400 {
            let s = shoot(&o, 0.03 + 0.25 * (i as f64 / 400.0), i as f64 * 0.7);
            let (x, y) = (trace(&o, &s, 2.4, 30.0, 1.0), trace(&o, &s, 2.4, 30.0, 4.0));
            if x.n != y.n || x.n == 0 {
                continue;
            }
            let (p, q) = (x.hits[0], y.hits[0]);
            worst = worst.max((p.r / q.r - 1.0).abs()).max((p.phi - q.phi).abs());
        }
        assert!(worst < 1e-4, "{worst}");
    }

    /// A ray that grazes the axis lands where its neighbour on the other side lands.
    #[test]
    fn the_axis_leaves_no_seam() {
        for a in [0.0, 0.9] {
            let o = Observer { a, r: 40.0, theta: 1.2 };
            let end = |right: f64| {
                let up = 0.2f64;
                let t = trace(&o, &o.launch((1.0 - up * up - right * right).sqrt(), right, up), 1e9, 1e9, 1.0);
                let End::Sky { theta, phi } = t.end else { panic!() };
                [theta.sin() * phi.cos(), theta.sin() * phi.sin(), theta.cos()]
            };
            let (p, q) = (end(-1e-7), end(1e-7));
            for k in 0..3 {
                assert!((p[k] - q[k]).abs() < 1e-5, "a={a}: {p:?} {q:?}");
            }
        }
    }

    /// Each photon ring is e^-pi times thinner than the previous one (Schwarzschild).
    #[test]
    fn photon_rings_shrink_by_exp_pi() {
        let o = Observer { a: 0.0, r: 1e4, theta: 0.02 };
        let count = |psi: f64| {
            let mut n = 0;
            let mut last = 1.0;
            walk(&o, &shoot(&o, psi, 1.0), 2.0, 1e9, 2.0, |_, u, _| {
                if (u > 0.0) != (last > 0.0) {
                    n += 1;
                }
                last = u;
            });
            n
        };
        let crit = 27f64.sqrt() * (1.0 - 2.0 / o.r).sqrt() / o.r;
        // Distance to the critical edge where crossing number n appears.
        let edge = |n: usize| {
            let (mut lo, mut hi) = (crit * (1.0 + 1e-9), crit * 3.0);
            for _ in 0..60 {
                let m = 0.5 * (lo + hi);
                if count(m) >= n { lo = m } else { hi = m }
            }
            lo - crit
        };
        let (e3, e4, e5) = (edge(3), edge(4), edge(5));
        assert!((e4 / e3 / (-PI).exp() - 1.0).abs() < 0.03, "{}", e4 / e3);
        assert!((e5 / e4 / (-PI).exp() - 1.0).abs() < 0.01, "{}", e5 / e4);
    }
}
