//! Renders the works and everything the readme shows.
//!
//!     cargo run --release --example gallery                    # all of it
//!     cargo run --release --example gallery -- works           # or one part: works, details, cover
//!     cargo run --release --example gallery -- details 4 11    # details of some works only
//!
//! works/<nn>-<name>/<name>.png   the work, in its one colour
//! works/<nn>-<name>/detail.png   a window of its 7680 x 4320 render at 100%, where the detail is
//! .github/readme/cards/          the works, smaller, for the readme
//! .github/readme/cover.png       the only image with grain

use horizon::color::{Palette, encode};
use horizon::develop::{Image, develop, develop_natural};
use horizon::render::{Renderer, Scene};
use horizon::scenes::{Work, works};
use horizon::sky::Sky;
use std::path::{Path, PathBuf};

const RAYS: usize = 12;

/// A work in the repository: half the screen it was made on. Its card in the readme.
const WORK: (usize, usize) = (1728, 1117);
const CARD: (usize, usize) = (960, 620);

/// The detail: a window of the 7680 x 4320 render.
const WINDOW: (usize, usize) = (1200, 800);

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn colour(light: &horizon::render::Light, s: &Scene, name: &str) -> Image {
    match name {
        "natural" => develop_natural(light, s.exposure),
        _ => develop(light, &Palette::get(name).expect("known palette"), s.exposure, s.gamma, s.accent),
    }
}

/// Traces one work and develops it in its colour.
fn render(sky: &Sky, work: &Work, w: usize, h: usize) -> Image {
    let s = &work.scene;
    let (light, st) = Renderer::new(s, sky, w, h).draw(w, h, RAYS, 0.0);
    let m = st.rays as f64 / 1e6;
    println!("{:9} {:26} {w}x{h}  {:6.1} s  {m:6.1} M rays", "", work.name, st.seconds);
    colour(&light, s, work.colour)
}

fn note(work: &Work) -> String {
    format!("{}: {}", work.title, work.about)
}

fn save(img: &Image, path: &Path, note: &str) {
    img.save(path, note).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

fn to_linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

/// Smaller, averaging every source pixel that falls in each new one, in linear light.
fn shrink(img: &Image, w: usize, h: usize) -> Image {
    let (sx, sy) = (img.width as f64 / w as f64, img.height as f64 / h as f64);
    let mut rgb = vec![[0.0f32; 3]; w * h];
    for (i, o) in rgb.iter_mut().enumerate() {
        let (x, y) = (i % w, i / w);
        let (x0, x1) = span(x, sx);
        let (y0, y1) = span(y, sy);
        let mut sum = [0.0f64; 3];
        for yy in y0..y1.min(img.height) {
            for xx in x0..x1.min(img.width) {
                let p = img.rgb[yy * img.width + xx];
                (0..3).for_each(|c| sum[c] += f64::from(to_linear(p[c])));
            }
        }
        let n = ((x1.min(img.width) - x0) * (y1.min(img.height) - y0)) as f64;
        *o = sum.map(|v| encode((v / n) as f32));
    }
    Image { width: w, height: h, rgb }
}

/// The source pixels under new pixel `i` when every new one covers `s` old ones: at least one.
fn span(i: usize, s: f64) -> (usize, usize) {
    let a = (i as f64 * s) as usize;
    (a, (((i + 1) as f64 * s) as usize).max(a + 1))
}

fn crop(img: &Image, x: usize, y: usize, w: usize, h: usize) -> Image {
    let rgb = (y..y + h).flat_map(|r| img.rgb[r * img.width + x..r * img.width + x + w].iter().copied()).collect();
    Image { width: w, height: h, rgb }
}

/// Where a window of w by h holds the most detail: the mean brightness gradient
/// over 8 by 8 blocks, summed over the window. Returns its top left corner.
fn busiest_window(img: &Image, w: usize, h: usize) -> (usize, usize) {
    const S: usize = 8;
    let (bw, bh) = (img.width / S, img.height / S);
    let mut a = vec![0.0f64; bw * bh];
    for (i, v) in a.iter_mut().enumerate() {
        let (bx, by) = (i % bw, i / bw);
        for y in by * S..by * S + S {
            for x in bx * S..bx * S + S {
                *v += img.rgb[y * img.width + x].iter().map(|&c| f64::from(c)).sum::<f64>() / 3.0;
            }
        }
        *v /= (S * S) as f64;
    }
    // Gradient per block, then a summed-area table so every window costs four lookups.
    let (ew, eh) = (bw - 1, bh - 1);
    let mut sat = vec![0.0f64; (ew + 1) * (eh + 1)];
    for y in 0..eh {
        for x in 0..ew {
            let e = (a[y * bw + x + 1] - a[y * bw + x]).abs() + (a[(y + 1) * bw + x] - a[y * bw + x]).abs();
            sat[(y + 1) * (ew + 1) + x + 1] =
                e + sat[y * (ew + 1) + x + 1] + sat[(y + 1) * (ew + 1) + x] - sat[y * (ew + 1) + x];
        }
    }
    let (cw, ch) = (w / S, h / S);
    let at = |x: usize, y: usize| sat[y * (ew + 1) + x];
    let mut best = (f64::MIN, 0, 0);
    for y in 0..=eh.saturating_sub(ch) {
        for x in 0..=ew.saturating_sub(cw) {
            let v = at(x + cw, y + ch) - at(x, y + ch) - at(x + cw, y) + at(x, y);
            if v > best.0 {
                best = (v, x, y);
            }
        }
    }
    (best.1 * S, best.2 * S)
}

fn save_work(sky: &Sky, work: &Work) {
    let img = render(sky, work, WORK.0, WORK.1);
    save(&img, &root().join(format!("{}/{}.png", work.folder(), work.name)), &note(work));
    save(&shrink(&img, CARD.0, CARD.1), &root().join(format!(".github/readme/cards/{}.png", work.name)), &note(work));
}

fn save_detail(sky: &Sky, work: &Work) {
    let (w, h) = (7680, 4320);
    let img = render(sky, work, w, h);
    let (x, y) = busiest_window(&img, WINDOW.0, WINDOW.1);
    println!("detail    {:26} window at {x},{y} of {w}x{h}", work.name);
    save(&crop(&img, x, y, WINDOW.0, WINDOW.1), &root().join(format!("{}/detail.png", work.folder())), &note(work));
}

fn cover(sky: &Sky) {
    let work = horizon::scenes::find("a-door-that-opens-one-way").expect("known work");
    let mut img = render(sky, &work, 1600, 620);
    img.grain(5);
    save(&img, &root().join(".github/readme/cover.png"), &note(&work));
}

/// The works named on the command line, by number or name, or all of them.
fn chosen(names: &[String]) -> Vec<Work> {
    if names.is_empty() {
        return works();
    }
    names.iter().map(|n| horizon::scenes::find(n).unwrap_or_else(|| panic!("unknown work {n}"))).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let part = args.first().cloned().unwrap_or("all".into());
    assert!(matches!(part.as_str(), "all" | "works" | "details" | "cover"), "unknown part {part}");
    let picked = chosen(args.get(1..).unwrap_or(&[]));
    let sky = Sky::new();
    let start = std::time::Instant::now();
    if matches!(part.as_str(), "all" | "works") {
        println!("works     {}x{}", WORK.0, WORK.1);
        picked.iter().for_each(|w| save_work(&sky, w));
    }
    if matches!(part.as_str(), "all" | "details") {
        picked.iter().for_each(|w| save_detail(&sky, w));
    }
    if matches!(part.as_str(), "all" | "cover") {
        cover(&sky);
    }
    println!("total     {:.1} min", start.elapsed().as_secs_f64() / 60.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon::noise::{hash, unit};

    fn half_noise(w: usize, h: usize) -> Image {
        let rgb = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                if x < w / 2 { [0.0; 3] } else { [unit(hash(x as i32, y as i32, 3)) as f32; 3] }
            })
            .collect();
        Image { width: w, height: h, rgb }
    }

    #[test]
    fn busiest_window_finds_the_edge() {
        let img = half_noise(400, 200);
        let (x, y) = busiest_window(&img, 80, 80);
        assert!(x >= 200 - 8 && x + 80 <= 400 && y + 80 <= 200, "{x},{y}");
    }

    #[test]
    fn shrink_keeps_a_flat_colour() {
        let img = Image { width: 9, height: 7, rgb: vec![[0.5, 0.25, 1.0]; 63] };
        let small = shrink(&img, 4, 3);
        for p in small.rgb {
            for (a, b) in p.iter().zip([0.5, 0.25, 1.0]) {
                assert!((a - b).abs() < 2e-3, "{a} {b}");
            }
        }
    }

    #[test]
    fn chosen_takes_numbers_and_names() {
        let names = ["4".to_string(), "the-shore".to_string()];
        assert_eq!(chosen(&names).iter().map(|w| w.name).collect::<Vec<_>>(), ["light-from-the-sky", "the-shore"]);
        assert_eq!(chosen(&[]).len(), 12);
    }

    #[test]
    fn crop_takes_the_right_pixels() {
        let rgb = (0..20).map(|i| [i as f32; 3]).collect();
        let img = Image { width: 5, height: 4, rgb };
        let c = crop(&img, 1, 2, 3, 2);
        assert_eq!(c.rgb.iter().map(|p| p[0] as usize).collect::<Vec<_>>(), [11, 12, 13, 16, 17, 18]);
    }
}
