//! Draws the figures in docs/figures from the same code that draws the images.
//!
//!     cargo run --release --example figures

use horizon::kerr;
use horizon::ray::{Launch, Observer, walk};
use std::f64::consts::PI;
use std::fmt::Write;

const BG: &str = "#05070f";
const INK: &str = "#c9d6ff";
const DIM: &str = "#56618a";
const HOLE: &str = "#000000";

fn svg(w: f64, h: f64, body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" \
         font-family=\"ui-monospace, Menlo, monospace\" font-size=\"13\">\
         <rect width=\"100%\" height=\"100%\" fill=\"{BG}\"/>{body}</svg>\n"
    )
}

fn path(points: &[(f64, f64)]) -> String {
    let mut d = String::new();
    for (i, (x, y)) in points.iter().enumerate() {
        let _ = write!(d, "{}{x:.2},{y:.2}", if i == 0 { "M" } else { "L" });
    }
    d
}

/// Light coming from the left, bent by a hole that does not spin.
fn rays() -> String {
    let (w, h, scale) = (900.0, 520.0, 26.0);
    let (cx, cy) = (560.0, 260.0);
    let to = |r: f64, phi: f64| (cx - r * phi.cos() * scale, cy - r * phi.sin() * scale);
    let obs = Observer { a: 0.0, r: 1e7, theta: PI / 2.0 };
    let mut body = String::new();
    let crit = 27f64.sqrt();
    for k in 0..23 {
        let b = 1.5 + k as f64 * 0.38;
        let s = Launch { l: -b, q: 0.0, w: 0.0, dw: 1.0, u: 0.0, du: 0.0 };
        let mut pts = Vec::new();
        // Rays arrive from infinity: start drawing where they enter the frame.
        walk(&obs, &s, 0.0, 1e9, 6.0, |w, _, phi| {
            if w > 1.0 / 40.0 {
                pts.push(to(1.0 / w, phi));
            }
        });
        let close = (b - crit).abs() < 0.2;
        let color = if close { INK } else { DIM };
        let width = if close { 1.6 } else { 1.0 };
        // The same ray on the other side of the hole.
        let mirror: Vec<_> = pts.iter().map(|&(x, y)| (x, 2.0 * cy - y)).collect();
        for p in [&pts, &mirror] {
            let _ = write!(body, "<path d=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\"/>", path(p));
        }
    }
    let _ = write!(
        body,
        "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fill=\"none\" stroke=\"{INK}\" stroke-dasharray=\"3 5\"/>\
         <circle cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fill=\"{HOLE}\" stroke=\"{INK}\"/>\
         <rect x=\"12\" y=\"14\" width=\"600\" height=\"56\" fill=\"{BG}\" opacity=\"0.88\"/>\
         <text x=\"24\" y=\"36\" fill=\"{INK}\">light rays around a black hole that does not spin</text>\
         <text x=\"24\" y=\"58\" fill=\"{DIM}\">dashed: the photon sphere, r = 3M. solid: the horizon, r = 2M</text>",
        3.0 * scale,
        2.0 * scale
    );
    svg(w, h, &body)
}

/// The edge of the shadow seen from the equator, for four spins (Bardeen 1973).
fn shadows() -> String {
    let (w, h, scale) = (900.0, 520.0, 38.0);
    let (cx, cy) = (450.0, 275.0);
    let mut body = String::new();
    let spins = [(0.0, DIM), (0.5, "#7d8fd0"), (0.9, "#a9b8f0"), (0.998, INK)];
    for (i, (a, color)) in spins.iter().enumerate() {
        let top = kerr::shadow_outline(*a, PI / 2.0, 2000);
        let mut pts: Vec<(f64, f64)> = top.iter().map(|&(x, y)| (cx + x * scale, cy - y * scale)).collect();
        pts.extend(top.iter().rev().map(|&(x, y)| (cx + x * scale, cy + y * scale)));
        pts.push(pts[0]);
        let _ = write!(body, "<path d=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"1.4\"/>", path(&pts));
        let _ = write!(body, "<text x=\"24\" y=\"{}\" fill=\"{color}\">a = {a}</text>", 96.0 + 22.0 * i as f64);
    }
    let _ = write!(
        body,
        "<line x1=\"{cx}\" y1=\"60\" x2=\"{cx}\" y2=\"490\" stroke=\"{DIM}\" stroke-dasharray=\"2 6\"/>\
         <text x=\"24\" y=\"36\" fill=\"{INK}\">the shadow seen from the equator, for four spins</text>\
         <text x=\"24\" y=\"58\" fill=\"{DIM}\">the side turning towards us flattens. dotted: the spin axis</text>"
    );
    svg(w, h, &body)
}

fn main() -> std::io::Result<()> {
    std::fs::create_dir_all("docs/figures")?;
    std::fs::write("docs/figures/rays.svg", rays())?;
    std::fs::write("docs/figures/shadows.svg", shadows())?;
    println!("docs/figures/rays.svg\ndocs/figures/shadows.svg");
    Ok(())
}
