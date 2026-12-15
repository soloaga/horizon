//! Looping previews for the readme: a few works in motion, as animated png.
//!
//!     cargo run --release --example motion
//!
//! Rays are followed once per work; each frame only moves the gas. The last frame
//! leads back into the first, so the loop has no seam.

use horizon::color::Palette;
use horizon::develop::{Image, develop, develop_natural};
use horizon::render::{Film, Renderer};
use horizon::scenes::find;
use horizon::sky::Sky;
use std::path::Path;

const WORKS: [&str; 3] = ["a-door-that-opens-one-way", "light-from-the-sky", "every-circle-comes-back"];
const SIZE: (usize, usize) = (360, 232);
const FRAMES: usize = 30;
const FPS: u16 = 15;
const RAYS: usize = 6;

fn colour(light: &horizon::render::Light, s: &horizon::render::Scene, name: &str) -> Image {
    match name {
        "natural" => develop_natural(light, s.exposure),
        _ => develop(light, &Palette::get(name).expect("known palette"), s.exposure, s.gamma, s.accent),
    }
}

/// Writes frames as an animated png that loops forever.
fn apng(path: &Path, frames: &[Image], fps: u16) -> Result<(), String> {
    let first = frames.first().ok_or("no frames")?;
    let err = |e: png::EncodingError| format!("{}: {e}", path.display());
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut e = png::Encoder::new(std::io::BufWriter::new(file), first.width as u32, first.height as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.set_animated(frames.len() as u32, 0).map_err(err)?;
    e.set_frame_delay(1, fps).map_err(err)?;
    let mut w = e.write_header().map_err(err)?;
    for f in frames {
        w.write_image_data(&f.bytes()).map_err(err)?;
    }
    w.finish().map_err(err)
}

fn main() -> Result<(), String> {
    let sky = Sky::new();
    let (w, h) = SIZE;
    for name in WORKS {
        let work = find(name).ok_or(format!("unknown work {name}"))?;
        let s = &work.scene;
        let start = std::time::Instant::now();
        let renderer = Renderer::new(s, &sky, w, h);
        let film = Film::new(&renderer, w, h, RAYS);
        let frames: Vec<Image> =
            (0..FRAMES).map(|i| colour(&film.frame(i as f64 / FRAMES as f64), s, work.colour)).collect();
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(".github/readme/loops/{name}.png"));
        apng(&path, &frames, FPS)?;
        let mb = std::fs::metadata(&path).map_err(|e| e.to_string())?.len() as f64 / 1e6;
        println!("{name:26} {w}x{h}  {FRAMES} frames  {:5.1} s  {mb:4.1} MB", start.elapsed().as_secs_f64());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apng_loops() {
        let path = std::env::temp_dir().join(format!("horizon-loop-{}.png", std::process::id()));
        let frames: Vec<Image> =
            (0..3).map(|i| Image { width: 16, height: 10, rgb: vec![[i as f32 / 3.0; 3]; 160] }).collect();
        apng(&path, &frames, 15).unwrap();
        let d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).unwrap()));
        let r = d.read_info().unwrap();
        let a = r.info().animation_control.expect("animated");
        std::fs::remove_file(&path).unwrap();
        assert_eq!((a.num_frames, a.num_plays), (3, 0));
    }
}
