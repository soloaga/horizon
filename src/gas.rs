//! The texture of the gas. This is an artistic choice, not a simulation: filaments stretched by
//! Keplerian shear, each radius at its true speed. `disk` sets the mean brightness of each radius.

use crate::noise::{gradient, smoothstep};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub struct Gas {
    /// Contrast of the filaments. 0 gives a smooth disk.
    pub contrast: f64,
    /// Filaments per unit of ln(r) in the coarsest octave.
    pub grain: f64,
    /// Arcs per turn in the coarsest octave.
    pub arcs: i32,
    /// How long the rotation has been stretching the texture, in units of M.
    pub age: f64,
    /// How long each layer lives in a film, in units of M.
    pub span: f64,
    pub seed: u32,
}

impl Gas {
    pub const SMOOTH: Gas = Gas { contrast: 0.0, grain: 5.0, arcs: 3, age: 90.0, span: 110.0, seed: 7 };

    /// `foot` is how much ln(r) and phi change across one pixel: anything finer is averaged out.
    fn layer(&self, lr: f64, phi: f64, twist: f64, foot: (f64, f64), seed: u32) -> f64 {
        let y = phi / TAU;
        // Large waves: they push the filaments off their circles.
        let bend = 0.045 * gradient(lr * 2.0, y * 2.0 + 0.3, 2, seed ^ 0x55)
            + 0.012 * gradient(lr * 9.0, y * 7.0, 7, seed ^ 0x77);
        let x = lr + bend;
        let (mut fx, mut fy, mut a) = (self.grain, self.arcs as f64, 1.0);
        let (mut s, mut w) = (0.0, 0.0);
        for i in 0..11 {
            let across = fx * foot.0;
            let along = fy / TAU * (foot.1 + twist * foot.0);
            let keep = 1.0 - smoothstep(0.25, 0.75, across.max(along));
            w += a * a;
            if keep <= 0.0 {
                break;
            }
            let cells = fy as i32;
            s += a * keep * gradient(x * fx + i as f64 * 5.3, y * cells as f64 + i as f64 * 1.7, cells, seed + 31 * i);
            fx *= 2.05;
            fy = (fy * 1.55).ceil();
            a *= if i == 0 { 1.0 } else { 0.80 };
        }
        s / w.sqrt()
    }

    /// Gas multiplier at a point, with a mean close to 1. `phase` goes from 0 to 1 and the loop
    /// closes: two layers take turns, and each one is renewed while it is invisible.
    pub fn at(&self, r: f64, phi: f64, omega: f64, delay: f64, foot: (f64, f64), phase: f64) -> f64 {
        if self.contrast <= 0.0 {
            return 1.0;
        }
        let lr = r.ln();
        let (mut sum, mut norm) = (0.0, 0.0);
        for k in 0..2u32 {
            // Layer 0 is born at phase 0.5 and layer 1 at phase 0.
            let t = (phase + 0.5 * (1.0 - k as f64)).fract();
            let w = (std::f64::consts::PI * t).sin().powi(2);
            if w < 1e-3 {
                continue;
            }
            let time = self.age + (t - 0.5) * self.span;
            let turn = omega * (time - delay);
            sum += w * self.layer(lr, phi - turn, (1.5 * omega * time).abs(), foot, self.seed + 1000 * k);
            norm += w * w;
        }
        let n = sum / norm.sqrt();
        (self.contrast * n - 0.5 * self.contrast * self.contrast).min(2.4).exp()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const G: Gas = Gas { contrast: 0.8, ..Gas::SMOOTH };
    #[test]
    fn the_ring_closes_and_the_loop_too() {
        for r in [6.5f64, 11.0, 20.0] {
            let w = 1.0 / r.powf(1.5);
            let f = |p: f64, t: f64| G.at(r, p, w, 3.0, (1e-4, 1e-4), t);
            assert!((f(0.4, 0.2) - f(0.4 + TAU, 0.2)).abs() < 1e-9);
            assert!((f(0.4, 0.0) - f(0.4, 0.999_999)).abs() < 1e-3);
        }
    }
    #[test]
    fn average_is_close_to_one() {
        let n = 40_000;
        let s: f64 = (0..n)
            .map(|i| G.at(6.0 + 20.0 * (i as f64 * 0.618).fract(), i as f64 * 0.37, 0.02, 0.0, (1e-4, 1e-4), 0.0))
            .sum();
        assert!((s / n as f64 - 1.0).abs() < 0.2, "{}", s / n as f64);
    }
}
