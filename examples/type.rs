//! Draws the lettering in .github/readme/type as outlines, so it looks the same on every screen.
//!
//!     cargo run --release --example type
//!
//! Instrument Serif Italic for the name, Host Grotesk for the line under it.
//! Both are under the SIL Open Font License 1.1; the outlines live in .github/readme/type/glyphs.txt.

use std::collections::HashMap;
use std::fmt::Write;

const GLYPHS: &str = include_str!("../.github/readme/type/glyphs.txt");

/// GitHub's own text colours: ink and dim, on dark and on light.
const THEMES: [(&str, &str, &str); 2] = [("dark", "#f0f6fc", "#9198a1"), ("light", "#1f2328", "#59636e")];

/// Glyph outlines by font and character: advance width and path.
struct Type {
    em: HashMap<&'static str, f64>,
    glyphs: HashMap<(&'static str, char), (i32, &'static str)>,
}

impl Type {
    /// `font name em credit` opens a font. Then one glyph per line: `code width path`.
    fn load(source: &'static str) -> Result<Self, String> {
        let (mut em, mut glyphs, mut font) = (HashMap::new(), HashMap::new(), "");
        for (n, line) in source.lines().enumerate() {
            let bad = || format!("glyphs.txt line {}: {line:.40}", n + 1);
            let mut part = line.splitn(3, ' ');
            let (first, second) = (part.next().ok_or_else(bad)?, part.next().ok_or_else(bad)?);
            let rest = part.next().unwrap_or("");
            if first == "font" {
                font = second;
                let size = rest.split(' ').next().and_then(|s| s.parse().ok()).ok_or_else(bad)?;
                em.insert(font, size);
            } else {
                let code = u32::from_str_radix(first, 16).ok().and_then(char::from_u32).ok_or_else(bad)?;
                let width = second.parse().map_err(|_| bad())?;
                glyphs.insert((font, code), (width, rest));
            }
        }
        Ok(Type { em, glyphs })
    }

    /// One line of text as a group of paths, starting at x, with its baseline at y.
    /// Returns the group and its width. A character with no outline is an error, never a gap.
    fn text(
        &self,
        t: &str,
        x: f64,
        y: f64,
        size: f64,
        color: &str,
        font: &'static str,
    ) -> Result<(String, f64), String> {
        let em = self.em.get(font).ok_or(format!("no font {font}"))?;
        let scale = size / em;
        let (mut paths, mut width) = (String::new(), 0);
        for c in t.chars() {
            let (advance, d) = self.glyphs.get(&(font, c)).ok_or(format!("no outline for {c:?} in {font}"))?;
            if !d.is_empty() {
                let _ = write!(paths, r#"<path transform="translate({width})" d="{d}"/>"#);
            }
            width += advance;
        }
        let group = format!(
            r#"<g transform="translate({x:.1} {y:.1}) scale({scale:.4} {:.4})" fill="{color}">{paths}</g>"#,
            -scale
        );
        Ok((group, f64::from(width) * scale))
    }
}

fn svg(w: f64, h: f64, label: &str, body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w:.0} {h:.0}\" width=\"{w:.0}\" height=\"{h:.0}\" \
         role=\"img\" aria-label=\"{label}\"><title>{label}</title>{body}</svg>\n"
    )
}

/// The wordmark: the name in the serif, a line of small text under it.
fn title(t: &Type, ink: &str, dim: &str) -> Result<String, String> {
    let (name, w) = t.text("horizon", 4.0, 92.0, 112.0, ink, "display")?;
    let line = "black holes, one light ray at a time";
    let (under, u) = t.text(line, 8.0, 130.0, 19.0, dim, "text")?;
    Ok(svg(w.max(u) + 16.0, 146.0, "horizon: black holes, one light ray at a time", &(name + &under)))
}

fn main() -> Result<(), String> {
    let t = Type::load(GLYPHS)?;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/readme/type");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let write = |name: String, body: String| std::fs::write(dir.join(name), body).map_err(|e| e.to_string());
    for (theme, ink, dim) in THEMES {
        write(format!("title-{theme}.svg"), title(&t, ink, dim)?)?;
    }
    println!("2 svgs in {}", dir.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_glyph_is_an_error() {
        let t = Type::load(GLYPHS).unwrap();
        assert!(t.text("\u{1F600}", 0.0, 0.0, 10.0, "#000", "display").is_err());
        assert!(t.text("a", 0.0, 0.0, 10.0, "#000", "nope").is_err());
    }

    #[test]
    fn width_grows_with_text() {
        let t = Type::load(GLYPHS).unwrap();
        let (_, a) = t.text("how", 0.0, 0.0, 10.0, "#000", "text").unwrap();
        let (_, b) = t.text("how much?", 0.0, 0.0, 10.0, "#000", "text").unwrap();
        assert!(a > 0.0 && b > a, "{a} {b}");
    }

    #[test]
    fn only_the_title_is_drawn() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/readme/type");
        let mut files: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|f| f.ends_with(".svg"))
            .collect();
        files.sort();
        assert_eq!(files, ["title-dark.svg", "title-light.svg"]);
        let svg = title(&Type::load(GLYPHS).unwrap(), "#000", "#111").unwrap();
        assert!(svg.contains("horizon: black holes, one light ray at a time"));
    }
}
