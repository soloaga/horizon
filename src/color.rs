//! Colour: real blackbody colour, and the palettes used for the artwork.

/// CIE 1931 observer, in the analytic fit by Wyman, Sloan and Shirley 2013.
fn cie(nm: f64) -> [f64; 3] {
    let g = |m: f64, s1: f64, s2: f64| {
        let t = (nm - m) * if nm < m { s1 } else { s2 };
        (-0.5 * t * t).exp()
    };
    [
        1.056 * g(599.8, 0.0264, 0.0323) + 0.362 * g(442.0, 0.0624, 0.0374) - 0.065 * g(501.1, 0.0490, 0.0382),
        0.821 * g(568.8, 0.0213, 0.0247) + 0.286 * g(530.9, 0.0613, 0.0322),
        1.217 * g(437.0, 0.0845, 0.0278) + 0.681 * g(459.0, 0.0385, 0.0725),
    ]
}

/// XYZ of a blackbody at `t` kelvin (Planck's law, not normalised).
pub fn planck_xyz(t: f64) -> [f64; 3] {
    let mut s = [0.0; 3];
    for i in 0..=94 {
        let nm = 360.0 + 5.0 * i as f64;
        let b = (nm * 1e-3).powi(-5) / ((14387.769 / (nm * 1e-3 * t)).exp() - 1.0);
        for (o, c) in s.iter_mut().zip(cie(nm)) {
            *o += b * c;
        }
    }
    s
}

/// XYZ to linear sRGB.
pub fn to_linear([x, y, z]: [f64; 3]) -> [f64; 3] {
    [3.2406 * x - 1.5372 * y - 0.4986 * z, -0.9689 * x + 1.8758 * y + 0.0415 * z, 0.0557 * x - 0.2040 * y + 1.0570 * z]
}

/// Table of blackbody colour and luminance, logarithmic in temperature.
pub struct Blackbody(Vec<[f32; 3]>, f64);
const T0: f64 = 600.0;
const T1: f64 = 120_000.0;

impl Blackbody {
    /// `white` is the temperature whose luminance is 1.
    pub fn new(white: f64) -> Self {
        let y = planck_xyz(white)[1];
        let n = 4096;
        let k = (T1 / T0).ln() / (n - 1) as f64;
        let v = (0..n)
            .map(|i| {
                let c = to_linear(planck_xyz(T0 * (k * i as f64).exp()));
                // Outside the sRGB triangle: clip the negative part.
                c.map(|x| (x.max(0.0) / y) as f32)
            })
            .collect();
        Blackbody(v, k)
    }
    pub fn at(&self, t: f64) -> [f32; 3] {
        if t <= T0 {
            return [0.0; 3];
        }
        let x = ((t / T0).ln() / self.1).min(self.0.len() as f64 - 1.001);
        let (i, f) = (x as usize, x.fract() as f32);
        std::array::from_fn(|k| self.0[i][k] * (1.0 - f) + self.0[i + 1][k] * f)
    }
}

/// Temperature of a star from its B-V index (Ballesteros 2012).
pub fn star_temperature(bv: f64) -> f64 {
    4600.0 * (1.0 / (0.92 * bv + 1.7) + 1.0 / (0.92 * bv + 0.62))
}

pub fn encode(x: f32) -> f32 {
    if x <= 0.0031308 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 }
}

const PALETTES: [(&str, [u32; 7]); 3] = [
    ("blue", [0x02040f, 0x05124a, 0x0c35c9, 0x3d86ff, 0xb4dcff, 0xffffff, 0xffd98a]),
    ("gold", [0x070302, 0x2a0f04, 0x8c3f06, 0xf09a2c, 0xffdf9a, 0xfffaf0, 0x8fb8ff]),
    ("silver", [0x040405, 0x121317, 0x3c3f47, 0x8b909a, 0xd3d6dc, 0xffffff, 0xffffff]),
];

/// A palette: from dark to light, plus one accent.
pub struct Palette {
    ramp: Vec<[f32; 3]>,
    pub accent: [f32; 3],
}

impl Palette {
    pub fn names() -> impl Iterator<Item = &'static str> {
        PALETTES.iter().map(|p| p.0)
    }
    pub fn get(name: &str) -> Option<Self> {
        let p = PALETTES.iter().find(|p| p.0 == name)?.1;
        let c = p.map(|h| [16, 8, 0].map(|s| ((h >> s) & 255) as f64 / 255.0));
        let x = [0.0, 0.12, 0.32, 0.58, 0.82, 1.0];
        let n = 4096;
        let ramp = (0..n)
            .map(|i| {
                let t = i as f64 / (n - 1) as f64;
                std::array::from_fn(|k| pchip(&x, &c[..6].iter().map(|v| v[k]).collect::<Vec<_>>(), t) as f32)
            })
            .collect();
        Some(Palette { ramp, accent: c[6].map(|v| v as f32) })
    }
    pub fn at(&self, x: f32) -> [f32; 3] {
        let x = x.clamp(0.0, 1.0) * (self.ramp.len() - 1) as f32;
        let i = (x as usize).min(self.ramp.len() - 2);
        let f = x - i as f32;
        std::array::from_fn(|k| self.ramp[i][k] * (1.0 - f) + self.ramp[i + 1][k] * f)
    }
}

/// Monotone cubic interpolation (Fritsch and Carlson 1980).
fn pchip(x: &[f64], y: &[f64], q: f64) -> f64 {
    let n = x.len();
    let h: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
    let d: Vec<f64> = (0..n - 1).map(|i| (y[i + 1] - y[i]) / h[i]).collect();
    let m = |i: usize| {
        if i == 0 {
            d[0]
        } else if i == n - 1 {
            d[n - 2]
        } else if d[i - 1] * d[i] <= 0.0 {
            0.0
        } else {
            let (a, b) = (2.0 * h[i] + h[i - 1], h[i] + 2.0 * h[i - 1]);
            (a + b) / (a / d[i - 1] + b / d[i])
        }
    };
    let i = x.partition_point(|v| *v < q).clamp(1, n - 1) - 1;
    let t = (q - x[i]) / h[i];
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y[i]
        + (t3 - 2.0 * t2 + t) * h[i] * m(i)
        + (3.0 * t2 - 2.0 * t3) * y[i + 1]
        + (t3 - t2) * h[i] * m(i + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Chromaticity of a blackbody; at 6500 K it is x = 0.3135, y = 0.3237.
    #[test]
    fn blackbody_chromaticity() {
        for (t, x, y) in [(2856.0, 0.4476, 0.4074), (6500.0, 0.3135, 0.3237), (10000.0, 0.2807, 0.2884)] {
            let c = planck_xyz(t);
            let s: f64 = c.iter().sum();
            assert!((c[0] / s - x).abs() < 4e-3 && (c[1] / s - y).abs() < 4e-3, "{t}: {} {}", c[0] / s, c[1] / s);
        }
    }
    #[test]
    fn sun_temperature_from_its_index() {
        assert!((star_temperature(0.65) - 5770.0).abs() < 60.0);
    }
    #[test]
    fn palettes_start_and_end_where_they_should() {
        let p = Palette::get("blue").unwrap();
        assert!((p.at(0.0)[2] - 15.0 / 255.0).abs() < 1e-3);
        assert_eq!(p.at(1.0), [1.0; 3]);
    }
}
