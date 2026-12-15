//! The background sky: 117,955 real stars from the Hipparcos catalogue (ESA 1997).
//!
//! A star is a point. Lensing does not stretch it: it moves it and changes its brightness. So the
//! question is not what lies behind a pixel, but which stars fall inside it (James et al. 2015).

use crate::{color, noise};

pub type V3 = [f64; 3];
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn unit(a: V3) -> V3 {
    let k = 1.0 / dot(a, a).sqrt();
    a.map(|x| x * k)
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// Right ascension and declination, in degrees.
pub fn from_degrees(ra: f64, dec: f64) -> V3 {
    let (s, c) = ra.to_radians().sin_cos();
    let (z, k) = dec.to_radians().sin_cos();
    [k * c, k * s, z]
}

struct Star {
    dir: V3,
    flux: f32,
    tint: [f32; 3],
}

pub struct Sky {
    stars: Vec<Star>,
    /// One-degree cells.
    cells: Vec<u32>,
}

const DATA: &[u8] = include_bytes!("../data/hipparcos.bin");
const ROWS: usize = 180;
const COLS: usize = 360;

fn cell(d: V3) -> (usize, usize) {
    let row = ((d[2].clamp(-1.0, 1.0).asin().to_degrees() + 90.0) as usize).min(ROWS - 1);
    let ra = d[1].atan2(d[0]).to_degrees().rem_euclid(360.0);
    (row, (ra as usize).min(COLS - 1))
}

/// Turns the VizieR table (tsv) into the compact file kept in the repository.
pub fn pack(tsv: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for line in tsv.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').map(str::trim).collect();
        if f.len() < 6 {
            continue;
        }
        let n = |i: usize| f[i].parse::<f64>().ok();
        let (Some(ra), Some(dec), Some(v)) = (n(0), n(1), n(4)) else { continue };
        // Without a measured colour index, a white star.
        let bv = n(5).unwrap_or(0.3);
        out.extend(((ra / 360.0 * 4_294_967_296.0) as u32).to_le_bytes());
        out.extend(((dec / 90.0 * 2_147_483_647.0) as i32).to_le_bytes());
        out.extend(((v * 1000.0).round() as i16).to_le_bytes());
        out.extend(((bv * 1000.0).round() as i16).to_le_bytes());
    }
    out
}

impl Default for Sky {
    fn default() -> Self {
        Self::new()
    }
}

impl Sky {
    pub fn new() -> Self {
        let body = color::Blackbody::new(6500.0);
        let mut v: Vec<((usize, usize), Star)> = DATA
            .as_chunks::<12>()
            .0
            .iter()
            .map(|b| {
                let ra = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64 / 4_294_967_296.0 * 360.0;
                let dec = i32::from_le_bytes([b[4], b[5], b[6], b[7]]) as f64 / 2_147_483_647.0 * 90.0;
                let mag = i16::from_le_bytes([b[8], b[9]]) as f64 / 1000.0;
                let bv = i16::from_le_bytes([b[10], b[11]]) as f64 / 1000.0;
                let dir = from_degrees(ra, dec);
                let c = body.at(color::star_temperature(bv.clamp(-0.4, 2.0)));
                let y = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
                // Brightness 1 at magnitude 5.
                let flux = 10f64.powf(-0.4 * (mag - 5.0)) as f32;
                (cell(dir), Star { dir, flux, tint: c.map(|x| x / y) })
            })
            .collect();
        v.sort_by_key(|(c, _)| *c);
        let mut cells = vec![0u32; ROWS * COLS + 1];
        for ((r, c), _) in &v {
            cells[r * COLS + c + 1] += 1;
        }
        for i in 1..cells.len() {
            cells[i] += cells[i - 1];
        }
        Sky { stars: v.into_iter().map(|p| p.1).collect(), cells }
    }

    pub fn len(&self) -> usize {
        self.stars.len()
    }
    pub fn is_empty(&self) -> bool {
        self.stars.is_empty()
    }

    /// Light of the stars that fall in one pixel. `d` is the direction seen, `dx` and `dy` how much it
    /// changes in the next pixels, `area` the solid angle of a pixel without lensing and `sigma` the
    /// size of a star in pixels.
    pub fn stars(&self, d: V3, dx: V3, dy: V3, area: f64, sigma: f64) -> (f32, [f32; 3]) {
        let reach = 3.4 * sigma;
        let radius = reach * (dot(dx, dx).sqrt() + dot(dy, dy).sqrt());
        if radius > 0.05 {
            return (0.0, [0.0; 3]);
        }
        let (a, b, c) = (dot(dx, dx), dot(dx, dy), dot(dy, dy));
        let det = a * c - b * b;
        if det <= 0.0 {
            return (0.0, [0.0; 3]);
        }
        let gain = (area / det.sqrt()).min(400.0);
        let k = gain / (std::f64::consts::TAU * sigma * sigma);
        let (mut l, mut rgb) = (0f32, [0f32; 3]);
        let deg = radius.to_degrees();
        let lat = d[2].clamp(-1.0, 1.0).asin().to_degrees();
        let ra = d[1].atan2(d[0]).to_degrees();
        let wide = (deg / lat.to_radians().cos().max(0.01)).min(180.0);
        let r0 = ((lat - deg + 90.0).max(0.0)) as usize;
        let r1 = ((lat + deg + 90.0) as usize).min(ROWS - 1);
        let (c0, c1) = ((ra - wide).floor() as i32, (ra + wide).floor() as i32);
        for r in r0..=r1 {
            for q in c0..=c1.min(c0 + COLS as i32 - 1) {
                let i = r * COLS + q.rem_euclid(COLS as i32) as usize;
                for s in &self.stars[self.cells[i] as usize..self.cells[i + 1] as usize] {
                    let e = sub(s.dir, d);
                    let (p, q) = (dot(e, dx), dot(e, dy));
                    let x = (p * c - q * b) / det;
                    let y = (q * a - p * b) / det;
                    let r2 = x * x + y * y;
                    if r2 < reach * reach && dot(s.dir, d) > 0.0 {
                        let f = s.flux * (k * (-0.5 * r2 / (sigma * sigma)).exp()) as f32;
                        l += f;
                        for (o, t) in rgb.iter_mut().zip(s.tint) {
                            *o += f * t;
                        }
                    }
                }
            }
        }
        (l, rgb)
    }

    /// The band of the Milky Way, as linear RGB. Its position is real; its clouds are noise.
    pub fn milky_way(d: V3) -> V3 {
        // Galactic axes in ICRS coordinates.
        let pole = from_degrees(192.85948, 27.12825);
        let center = from_degrees(266.40499, -28.93617);
        let east = cross(pole, center);
        let (x, y, z) = (dot(d, center), dot(d, east), dot(d, pole));
        let p = [x * 3.2, y * 3.2, z * 3.2];
        let warp = noise::cloud(p, 5, 11);
        let fine = noise::cloud(p.map(|v| v * 2.1 + 0.35 * warp), 8, 23);
        let b = z + 0.028 * warp;
        let core = (-((1.0 - x) / 0.10)).exp();
        let long = 0.22 + 0.45 * (-((1.0 - x) / 0.55)).exp() + 0.9 * core;
        let band = 0.55 * (-(b / 0.20).powi(2)).exp() + (-(b / (0.075 + 0.07 * core)).powi(2)).exp();
        let lane = (-((z - 0.012 + 0.030 * warp) / 0.055).powi(2)).exp();
        let dust = noise::smoothstep(-0.55, 1.15, noise::cloud(p.map(|v| v * 1.7 + 4.0), 8, 41) + 0.9 * lane - 0.25);
        let halo = 0.05 * (-(b / 0.45).powi(2)).exp();
        let veil = dust * (0.25 + 0.75 * lane).min(1.0);
        let light = long * (halo + band * (0.55 * fine).exp() * (1.0 - 0.96 * veil));
        // Old yellow stars in the bulge, young blue ones in the arms; dust reddens what it covers.
        let warm = (core + 0.6 * veil).clamp(0.0, 1.0);
        std::array::from_fn(|k| light * ([0.80, 0.95, 1.30][k] * (1.0 - warm) + [1.45, 0.96, 0.58][k] * warm))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // seriously.
    #[test]
    fn sirius_is_the_brightest() {
        let s = Sky::new();
        let b = s.stars.iter().max_by(|a, b| a.flux.total_cmp(&b.flux)).unwrap();
        assert!(dot(b.dir, from_degrees(101.287, -16.716)) > (0.01f64).to_radians().cos());
        assert!(s.len() > 117_000);
    }
    /// Without lensing, the light of a star spread over its pixels adds up to its brightness.
    #[test]
    fn flux_is_conserved() {
        let s = Sky::new();
        let c = from_degrees(101.2871, -16.7161);
        let x = unit(cross([0.0, 0.0, 1.0], c));
        let y = cross(c, x);
        let h = 1e-4;
        let mut sum = 0.0;
        for j in -12..=12 {
            for i in -12..=12 {
                let d: V3 = std::array::from_fn(|k| c[k] + h * (x[k] * i as f64 + y[k] * j as f64));
                sum += s.stars(unit(d), x.map(|v| v * h), y.map(|v| v * h), h * h, 1.2).0;
            }
        }
        let f = 10f32.powf(-0.4 * (-1.44 - 5.0));
        assert!((sum / f - 1.0).abs() < 0.02, "{sum} {f}");
    }
}
