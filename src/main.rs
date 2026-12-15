use horizon::color::Palette;
use horizon::develop::{self, Image};
use horizon::render::{Film, Light, Renderer, Scene};
use horizon::{scenes, sky};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const HELP: &str = "horizon: black holes, one light ray at a time

  horizon list
  horizon draw <work,work|all> <folder> [--size mac] [--color its own|blue,gold,silver,natural] [--rays 8] [--grain] [--phase 0]
  horizon film <work> <file.mov>        [--size mac] [--color its own] [--rays 4] [--seconds 30]
  horizon stars <catalogue.tsv> <output.bin>

a work can be named by its number or by the start of its name: horizon draw 4 <folder>, horizon draw light <folder>
sizes: 8k, mac, draft
";

struct Args(Vec<String>);
impl Args {
    fn value(&mut self, name: &str) -> Option<String> {
        let i = self.0.iter().position(|a| a == name)?;
        self.0.remove(i);
        (i < self.0.len()).then(|| self.0.remove(i))
    }
    fn number<T: std::str::FromStr>(&mut self, name: &str, or: T) -> Result<T, String> {
        self.value(name).map_or(Ok(or), |v| v.parse().map_err(|_| format!("{name} takes a number")))
    }
    fn flag(&mut self, name: &str) -> bool {
        let i = self.0.iter().position(|a| a == name);
        i.map(|i| self.0.remove(i)).is_some()
    }
    fn size(&mut self) -> Result<(usize, usize), String> {
        let size = self.value("--size").unwrap_or("mac".into());
        let s = scenes::SIZES.iter().find(|s| s.0 == size).ok_or(format!("unknown size {size}"))?;
        Ok((s.1, s.2))
    }
}

fn main() {
    let mut a = Args(std::env::args().skip(1).collect());
    let done = match a.0.first().map(String::as_str) {
        Some("list") => {
            listing().iter().for_each(|l| println!("{l}"));
            Ok(())
        }
        Some("draw") => draw(&mut a),
        Some("film") => film(&mut a),
        // not in the help. some doors are found, not listed.
        Some("cross") => cross(&mut a),
        Some("stars") if a.0.len() == 3 => std::fs::read(&a.0[1])
            .and_then(|b| std::fs::write(&a.0[2], sky::pack(&String::from_utf8_lossy(&b))))
            .map_err(|e| e.to_string()),
        _ => {
            print!("{HELP}");
            Ok(())
        }
    };
    if let Err(e) = done {
        eprintln!("horizon: {e}");
        std::process::exit(1);
    }
}

/// The catalogue, one work a line: number, title, colour and what it shows.
fn listing() -> Vec<String> {
    scenes::works().iter().map(|w| format!("{:02}  {:28}{:9}{}", w.number(), w.title, w.colour, w.about)).collect()
}

/// Fewer than two rays a pixel works, and looks it.
fn few_rays(spp: usize) -> Option<&'static str> {
    (spp < 2).then_some("fine. but i warned you.")
}

/// What lies past the horizon, at any size.
fn cross_image(w: usize, h: usize) -> Image {
    Image { width: w, height: h, rgb: vec![[0.0; 3]; w * h] }
}

fn cross(a: &mut Args) -> Result<(), String> {
    let (w, h) = a.size()?;
    let folder = a.0.get(1).cloned().unwrap_or(".".into());
    let path = Path::new(&folder).join("cross.png");
    cross_image(w, h).save(&path, "the other side").map_err(|e| format!("{}: {e}", path.display()))?;
    println!("lasciate ogni speranza.");
    Ok(())
}

fn develop(light: &Light, s: &Scene, color: &str) -> Result<Image, String> {
    if color == "natural" {
        return Ok(develop::develop_natural(light, s.exposure));
    }
    let p = Palette::get(color).ok_or(format!("unknown color {color}"))?;
    Ok(develop::develop(light, &p, s.exposure, s.gamma, s.accent))
}

fn find(name: &str) -> Result<scenes::Work, String> {
    scenes::find(name).ok_or(format!("unknown work {name}"))
}

fn draw(a: &mut Args) -> Result<(), String> {
    let (w, h) = a.size()?;
    let color = a.value("--color");
    let spp = a.number("--rays", 8)?;
    if let Some(w) = few_rays(spp) {
        eprintln!("{w}");
    }
    let phase = a.number("--phase", 0.0)?;
    let grain = a.flag("--grain");
    let [_, names, folder] = &a.0[..] else { return Err("give a work and a folder".into()) };
    let sky = sky::Sky::new();
    let works: Vec<_> =
        if names == "all" { scenes::works() } else { names.split(',').map(find).collect::<Result<_, _>>()? };
    for work in works {
        let s = &work.scene;
        let (light, st) = Renderer::new(s, &sky, w, h).draw(w, h, spp, phase);
        for c in color.as_deref().unwrap_or(work.colour).split(',') {
            let mut img = develop(&light, s, c)?;
            if grain {
                img.grain(5);
            }
            let path: PathBuf = Path::new(folder).join(format!("{}-{c}.png", work.name));
            img.save(&path, &format!("{}: {}", work.title, work.about))
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
        let m = st.rays as f64 / 1e6;
        println!("{:26} {w}x{h}  {:6.1} s  {m:6.1} M rays  {:5.2} M rays/s", work.name, st.seconds, m / st.seconds);
    }
    Ok(())
}

fn film(a: &mut Args) -> Result<(), String> {
    const FPS: usize = 30;
    let (w, h) = a.size()?;
    let color = a.value("--color");
    let spp = a.number("--rays", 4)?;
    if let Some(w) = few_rays(spp) {
        eprintln!("{w}");
    }
    let seconds: usize = a.number("--seconds", 30)?;
    let [_, name, file] = &a.0[..] else { return Err("give a work and a file".into()) };
    let work = find(name)?;
    let s = &work.scene;
    let sky = sky::Sky::new();
    let start = std::time::Instant::now();
    let renderer = Renderer::new(s, &sky, w, h);
    let film = Film::new(&renderer, w, h, spp);
    let traced = start.elapsed().as_secs_f64();
    let mut encoder = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb48le"])
        .args(["-s", &format!("{w}x{h}"), "-r", &FPS.to_string(), "-i", "-", "-an"])
        .args(["-vf", "scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd+full_chroma_int"])
        .args(["-c:v", "libx265", "-preset", "medium", "-crf", "13", "-pix_fmt", "yuv420p10le"])
        .args([
            "-x265-params",
            "log-level=error:keyint=2000:min-keyint=2000:scenecut=0:no-sao=1:aq-mode=0:ipratio=1:pbratio=1",
        ])
        .args(["-tag:v", "hvc1", "-color_primaries", "bt709", "-color_trc", "bt709", "-colorspace", "bt709"])
        .arg(file)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("ffmpeg: {e}"))?;
    let mut pipe = encoder.stdin.take().ok_or("ffmpeg has no input")?;
    let frames = seconds * FPS;
    for i in 0..frames {
        let img = develop(&film.frame(i as f64 / frames as f64), s, color.as_deref().unwrap_or(work.colour))?;
        pipe.write_all(&img.words()).map_err(|e| format!("ffmpeg: {e}"))?;
    }
    drop(pipe);
    if !encoder.wait().map_err(|e| e.to_string())?.success() {
        return Err("ffmpeg failed".into());
    }
    println!("{name:12} {w}x{h}  {frames} frames  rays {traced:.1} s  total {:.1} s", start.elapsed().as_secs_f64());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_shows_number_and_title() {
        let lines = listing();
        assert_eq!(lines.len(), 12);
        assert!(lines[0].starts_with("01  a door that opens one way  "), "{}", lines[0]);
        assert!(lines[7].starts_with("08  the first portrait, 1979  "), "{}", lines[7]);
        assert!(lines[0].contains("natural") && lines[0].ends_with("a black hole that does not spin, and its disk"));
    }

    #[test]
    fn few_rays_warns() {
        assert_eq!(few_rays(1), Some("fine. but i warned you."));
        assert!(few_rays(0).is_some());
        assert_eq!(few_rays(2), None);
    }

    #[test]
    fn cross_is_black() {
        let img = cross_image(8, 6);
        assert_eq!(img.rgb.len(), 48);
        assert!(img.rgb.iter().all(|p| *p == [0.0; 3]));
    }

    #[test]
    fn rays_zero_still_draws() {
        let sky = sky::Sky::new();
        let work = find("a-door").unwrap();
        let s = &work.scene;
        let (light, _) = Renderer::new(s, &sky, 64, 40).draw(64, 40, 0, 0.0);
        let sum: f64 = light.level.iter().map(|&v| v as f64).sum();
        assert!(sum.is_finite() && sum > 0.0, "{sum}");
    }
}
