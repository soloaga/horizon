//! Checks that a film loops without a seam: the jump from the last frame back to
//! the first must look like any other step between frames.
//!
//!     cargo run --release --example seam -- film.mov [more.mov ...]
//!
//! Frames come from ffmpeg, scaled to 864x558. For every pair of frames it takes, per
//! pixel, the largest change of any channel (0 to 255), and reports its 99th and 99.9th
//! percentiles: the worst normal step against the last-to-first step.

use std::io::Read;
use std::process::{Command, Stdio};

const W: usize = 864;
const H: usize = 558;

/// The 99th and 99.9th percentiles of the per-pixel change between two rgb24 frames.
fn change(a: &[u8], b: &[u8]) -> (u8, u8) {
    let mut hist = [0usize; 256];
    for (p, q) in a.as_chunks::<3>().0.iter().zip(b.as_chunks::<3>().0) {
        let d = (0..3).map(|c| p[c].abs_diff(q[c])).max().unwrap_or(0);
        hist[d as usize] += 1;
    }
    let n = a.len() / 3;
    let at = |f: f64| {
        let mut seen = 0;
        for (v, c) in hist.iter().enumerate() {
            seen += c;
            if seen as f64 >= f * n as f64 {
                return v as u8;
            }
        }
        255
    };
    (at(0.99), at(0.999))
}

fn check(path: &str) -> Result<(), String> {
    let mut ff = Command::new("ffmpeg")
        .args(["-v", "error", "-i", path, "-vf", &format!("scale={W}:{H}:flags=area")])
        .args(["-pix_fmt", "rgb24", "-f", "rawvideo", "-"])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("ffmpeg: {e}"))?;
    let mut out = ff.stdout.take().ok_or("ffmpeg has no output")?;
    let (mut first, mut last, mut frame) = (Vec::new(), Vec::new(), vec![0u8; W * H * 3]);
    let (mut worst, mut frames) = ((0, 0), 0);
    while out.read_exact(&mut frame).is_ok() {
        if frames == 0 {
            first = frame.clone();
        } else {
            let c = change(&last, &frame);
            worst = (worst.0.max(c.0), worst.1.max(c.1));
        }
        std::mem::swap(&mut last, &mut frame);
        frame.resize(W * H * 3, 0);
        frames += 1;
    }
    ff.wait().map_err(|e| e.to_string())?;
    if frames < 2 {
        return Err(format!("{path}: fewer than two frames"));
    }
    let seam = change(&last, &first);
    let ok = f64::from(seam.1) <= (4.0f64).max(1.5 * f64::from(worst.1));
    let name = std::path::Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or(path);
    println!(
        "{name:14} {frames} frames  seam p99 {} p99.9 {}  |  normal p99 {} p99.9 {}  {}",
        seam.0,
        seam.1,
        worst.0,
        worst.1,
        if ok { "ok" } else { "seam" }
    );
    if ok { Ok(()) } else { Err(format!("{name}: the last frame does not lead into the first")) }
}

fn main() -> Result<(), String> {
    let files: Vec<String> = std::env::args().skip(1).collect();
    if files.is_empty() {
        return Err("give one or more films".into());
    }
    let failed = files.iter().filter_map(|f| check(f).err()).inspect(|e| eprintln!("{e}")).count();
    if failed > 0 { Err(format!("{failed} of {} films failed", files.len())) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_frames_have_no_seam() {
        let a: Vec<u8> = (0..300).map(|i| (i * 7 % 256) as u8).collect();
        assert_eq!(change(&a, &a), (0, 0));
    }

    #[test]
    fn a_large_change_shows() {
        let a = vec![0u8; 3000];
        let mut b = a.clone();
        b[..15].fill(200);
        assert_eq!(change(&a, &b), (0, 200));
    }
}
