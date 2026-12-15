//! Every image and link the markdown points to exists. A renamed file must not leave a hole.

use std::path::Path;

/// Every local path in a markdown file: `](path)`, `src="path"`, `srcset="path"` and `href="path"`.
fn paths(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (open, close) in [("](", ')'), ("src=\"", '"'), ("srcset=\"", '"'), ("href=\"", '"')] {
        for part in text.split(open).skip(1) {
            let p = part.split(close).next().unwrap_or("").split('#').next().unwrap_or("");
            let p = p.split_whitespace().next().unwrap_or("");
            if !p.is_empty() && !p.contains("://") && !p.starts_with("mailto:") {
                out.push(p.to_string());
            }
        }
    }
    out
}

fn check(file: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file}: {e}"));
    let dir = path.parent().unwrap();
    paths(&text).into_iter().filter(|p| !dir.join(p).exists()).map(|p| format!("{file}: {p}")).collect()
}

#[test]
fn every_readme_image_exists() {
    let mut files: Vec<String> =
        ["README.md", "lab/README.md", "docs/physics.md", "docs/explaining.md", "CONTRIBUTING.md"]
            .map(String::from)
            .to_vec();
    files.push("works/README.md".into());
    files.extend(horizon::scenes::works().iter().map(|w| format!("{}/README.md", w.folder())));
    let missing: Vec<String> = files.iter().flat_map(|f| check(f)).collect();
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

#[test]
fn paths_are_found() {
    let t = r#"![a](art/a.png) <img src="b.svg"> <source srcset="c.png" media="x"> [d](https://x.org) [e](f.md#g) <a href="lab/h.png">"#;
    assert_eq!(paths(t), ["art/a.png", "f.md", "b.svg", "c.png", "lab/h.png"]);
}
