//! Development: from light to colour, with lens glow and film grain.

use crate::color::{Palette, encode};
use crate::noise::{hash, unit};
use crate::render::{Light, threads};
use std::io::{BufWriter, Write};
use std::path::Path;

/// Written into every png, where only the curious look.
pub const NOTE: &str = "made by walking light backwards. don't tell the photons.";

pub struct Image {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<[f32; 3]>,
}

/// Runs `f(row, data)` in parallel over the rows of an image.
pub fn rows<T: Send>(v: &mut [T], w: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    let n = threads();
    let h = v.len() / w;
    let band = h.div_ceil(n).max(1);
    std::thread::scope(|s| {
        for (b, part) in v.chunks_mut(band * w).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (y, row) in part.chunks_mut(w).enumerate() {
                    f(b * band + y, row);
                }
            });
        }
    });
}

/// Box downsampling by an integer factor.
fn shrink(v: &[f32], w: usize, h: usize, k: usize) -> (Vec<f32>, usize, usize) {
    let (a, b) = (w.div_ceil(k), h.div_ceil(k));
    let mut o = vec![0.0; a * b];
    rows(&mut o, a, |y, row| {
        for (x, o) in row.iter_mut().enumerate() {
            let (mut s, mut n) = (0.0, 0.0);
            for j in y * k..((y + 1) * k).min(h) {
                for q in &v[j * w + x * k..j * w + ((x + 1) * k).min(w)] {
                    s += q;
                    n += 1.0;
                }
            }
            *o = s / n;
        }
    });
    (o, a, b)
}

/// Adds a blurred copy of `v` to `out`.
fn add_blur(out: &mut [f32], v: &[f32], w: usize, h: usize, sigma: f32, gain: f32) {
    let k = ((sigma / 3.0) as usize).max(1);
    let (mut s, a, b) = shrink(v, w, h, k);
    let sg = sigma / k as f32;
    let n = (3.0 * sg).ceil() as isize;
    let mut g: Vec<f32> = (-n..=n).map(|i| (-0.5 * (i as f32 / sg).powi(2)).exp()).collect();
    let t: f32 = g.iter().sum();
    g.iter_mut().for_each(|x| *x /= t);
    for across in [true, false] {
        let src = s.clone();
        rows(&mut s, a, |y, row| {
            for (x, o) in row.iter_mut().enumerate() {
                *o = g
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let d = i as isize - n;
                        let (p, q) = if across {
                            ((x as isize + d).clamp(0, a as isize - 1), y as isize)
                        } else {
                            (x as isize, (y as isize + d).clamp(0, b as isize - 1))
                        };
                        c * src[q as usize * a + p as usize]
                    })
                    .sum();
            }
        });
    }
    let at = |x: isize, y: isize| s[y.clamp(0, b as isize - 1) as usize * a + x.clamp(0, a as isize - 1) as usize];
    rows(out, w, |y, row| {
        let fy = (y as f32 + 0.5) / k as f32 - 0.5;
        let (j, ty) = (fy.floor(), fy - fy.floor());
        let wy = spline(ty);
        for (x, o) in row.iter_mut().enumerate() {
            if k == 1 {
                *o += gain * s[y * a + x];
                continue;
            }
            let fx = (x as f32 + 0.5) / k as f32 - 0.5;
            let (i, tx) = (fx.floor(), fx - fx.floor());
            let wx = spline(tx);
            let mut v = 0.0;
            for (q, b) in wy.iter().enumerate() {
                for (p, a) in wx.iter().enumerate() {
                    v += a * b * at(i as isize + p as isize - 1, j as isize + q as isize - 1);
                }
            }
            *o += gain * v;
        }
    });
}

fn spline(t: f32) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [(1.0 - t).powi(3) / 6.0, (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0, (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) / 6.0, t3 / 6.0]
}

/// How much light the lens scatters and how far, as a fraction of the shorter side.
const GLOW: [(f32, f32); 5] = [(0.0016, 0.10), (0.006, 0.060), (0.02, 0.040), (0.06, 0.028), (0.16, 0.018)];

fn glow(v: &[f32], w: usize, h: usize, k: f32) -> Vec<f32> {
    let m = w.min(h) as f32;
    let capped: Vec<f32> = v.iter().map(|x| x.min(3.0)).collect();
    let mut o = v.to_vec();
    for (s, g) in GLOW {
        add_blur(&mut o, &capped, w, h, s * m, g * k);
    }
    o
}

/// Develops with a palette: only the amount of light matters.
pub fn develop(l: &Light, p: &Palette, exposure: f64, gamma: f64, accent: f64) -> Image {
    let (w, h) = (l.width, l.height);
    let lit: Vec<f32> = l.level.iter().map(|v| v * exposure as f32).collect();
    let v = glow(&lit, w, h, 1.0);
    let mut warm = vec![0.0; w * h];
    if accent > 0.0 {
        let k = (exposure * accent) as f32;
        let q: Vec<f32> = l.loops.iter().map(|v| (v * k).min(6.0)).collect();
        warm.clone_from(&q);
        add_blur(&mut warm, &q, w, h, 0.004 * w.min(h) as f32, 0.20);
    }
    let mut rgb = vec![[0.0; 3]; w * h];
    rows(&mut rgb, w, |y, row| {
        for (x, o) in row.iter_mut().enumerate() {
            let i = y * w + x;
            let t = (1.0 - (-1.25 * v[i]).exp()).max(0.0).powf(gamma as f32);
            let k = 1.0 - (-1.6 * warm[i]).exp();
            let c = p.at(t);
            *o = std::array::from_fn(|j| c[j] * (1.0 - k) + p.accent[j] * k);
        }
    });
    Image { width: w, height: h, rgb }
}

/// Develops with the natural colour of the gas.
pub fn develop_natural(l: &Light, exposure: f64) -> Image {
    let (w, h) = (l.width, l.height);
    let c: Vec<Vec<f32>> = (0..3)
        .map(|k| {
            let v: Vec<f32> = l.natural.iter().map(|p| p[k] * exposure as f32).collect();
            glow(&v, w, h, 0.9)
        })
        .collect();
    let mut rgb = vec![[0.0; 3]; w * h];
    rows(&mut rgb, w, |y, row| {
        for (x, o) in row.iter_mut().enumerate() {
            let p: [f32; 3] = std::array::from_fn(|k| c[k][y * w + x].max(0.0));
            // Compress brightness and keep hue; very bright light goes to white.
            let m = p[0].max(p[1]).max(p[2]).max(1e-9);
            let t = 1.0 - (-1.1 * m).exp();
            let white = (m / (m + 6.0)).powi(2);
            *o = std::array::from_fn(|k| {
                encode((p[k] / m * t) * (1.0 - white) + t * white).max([0.004, 0.005, 0.009][k])
            });
        }
    });
    Image { width: w, height: h, rgb }
}

impl Image {
    /// Film grain, with the same apparent size at every resolution.
    pub fn grain(&mut self, seed: u32) {
        let (w, h) = (self.width, self.height);
        let k = (w.min(h) as f64 / 2234.0 * 1.15).max(1.0);
        let gauss = move |x: i32, y: i32| {
            let a = hash(x, y, seed);
            let b = hash(x, y, seed ^ 0xA5A5);
            ((-2.0 * (unit(a).max(1e-12)).ln()).sqrt() * (std::f64::consts::TAU * unit(b)).cos()) as f32
        };
        rows(&mut self.rgb, w, |y, row| {
            let fy = y as f64 / k;
            let wy = spline(fy.fract() as f32);
            for (x, o) in row.iter_mut().enumerate() {
                let fx = x as f64 / k;
                let wx = spline(fx.fract() as f32);
                let mut n = 0.0;
                for (q, b) in wy.iter().enumerate() {
                    for (p, a) in wx.iter().enumerate() {
                        n += a * b * gauss(fx as i32 + p as i32, fy as i32 + q as i32);
                    }
                }
                let l = (0.3 * o[0] + 0.59 * o[1] + 0.11 * o[2]).clamp(0.0, 1.0);
                // 2.0 restores the deviation removed by the smoothing.
                let d = n * 2.0 * (4.2 + 4.2 * l.sqrt()) / 255.0;
                o.iter_mut().for_each(|c| *c += d);
            }
        });
    }

    /// To 8 bits, with half a level of noise so gradients do not band.
    pub fn bytes(&self) -> Vec<u8> {
        let w = self.width * 3;
        let mut o = vec![0u8; w * self.height];
        rows(&mut o, w, |y, row| {
            for (x, o) in row.iter_mut().enumerate() {
                let v = self.rgb[y * self.width + x / 3][x % 3] * 255.0;
                let h = hash(x as i32, y as i32, 77);
                let d = (unit(h) + unit(h.wrapping_mul(0x9E37_79B1))) as f32 * 0.5;
                *o = (v + d).clamp(0.0, 255.0) as u8;
            }
        });
        o
    }

    /// To 16 bits, for the video encoder.
    pub fn words(&self) -> Vec<u8> {
        self.rgb.iter().flatten().flat_map(|v| ((v.clamp(0.0, 1.0) * 65535.0) as u16).to_le_bytes()).collect()
    }

    pub fn save(&self, path: &Path, note: &str) -> std::io::Result<()> {
        let part = path.with_extension("part");
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let mut file = BufWriter::new(std::fs::File::create(&part)?);
        let mut e = png::Encoder::new(&mut file, self.width as u32, self.height as u32);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        e.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        e.set_compression(png::Compression::Balanced);
        e.add_text_chunk("Software".into(), "horizon".into()).map_err(std::io::Error::other)?;
        e.add_itxt_chunk("Description".into(), note.into()).map_err(std::io::Error::other)?;
        e.add_itxt_chunk("Comment".into(), NOTE.into()).map_err(std::io::Error::other)?;
        let mut w = e.write_header().map_err(std::io::Error::other)?;
        w.write_image_data(&self.bytes()).map_err(std::io::Error::other)?;
        w.finish().map_err(std::io::Error::other)?;
        file.flush()?;
        std::fs::rename(part, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_carries_the_note() {
        let dir = std::env::temp_dir().join(format!("horizon-note-{}", std::process::id()));
        let path = dir.join("n.png");
        let img = Image { width: 4, height: 4, rgb: vec![[0.5; 3]; 16] };
        img.save(&path, "test").unwrap();
        let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).unwrap()));
        d.set_ignore_text_chunk(false);
        let r = d.read_info().unwrap();
        let found = r.info().utf8_text.iter().any(|t| t.keyword == "Comment" && t.get_text().unwrap() == NOTE);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(found);
    }
}
