//! Every work has its folder, its image, its detail and a label whose numbers are the code's.

use horizon::kerr::isco;
use horizon::scenes::{Work, works};
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The lines of the label that must say exactly what the code does.
fn facts(w: &Work) -> Vec<String> {
    let s = &w.scene;
    let disk = if s.disk {
        format!("| disk | from {:.2} M, the innermost stable orbit, to {} M |", isco(s.spin), s.outer)
    } else {
        "| disk | none |".to_string()
    };
    vec![
        format!("# {}", w.title),
        format!("**no. {:02}** · 2026 · {}", w.number(), w.colour),
        format!("| spin | a = {} |", s.spin),
        format!("| camera | {} M from the hole, {}° from the spin axis |", s.distance, s.inclination),
        disk,
        format!("| colour | {} |", w.colour),
        format!("horizon draw {} out --size 8k --rays 12", w.number()),
    ]
}

#[test]
fn every_work_has_its_folder() {
    let mut missing = vec![];
    for w in works() {
        let dir = root().join(w.folder());
        for f in [format!("{}.png", w.name), "detail.png".into(), "README.md".into()] {
            if !dir.join(&f).is_file() {
                missing.push(format!("{}/{f}", w.folder()));
            }
        }
    }
    assert!(missing.is_empty(), "missing:\n{}", missing.join("\n"));
}

#[test]
fn every_label_tells_the_truth() {
    let mut wrong = vec![];
    for w in works() {
        let label = std::fs::read_to_string(root().join(w.folder()).join("README.md")).unwrap_or_default();
        wrong.extend(facts(&w).into_iter().filter(|f| !label.contains(f.as_str())).map(|f| format!("{}: {f}", w.name)));
    }
    assert!(wrong.is_empty(), "not in the label:\n{}", wrong.join("\n"));
}

#[test]
fn no_folder_without_a_work() {
    let names: Vec<String> = works().iter().map(|w| w.folder().replace("works/", "")).collect();
    for e in std::fs::read_dir(root().join("works")).unwrap() {
        let e = e.unwrap();
        if e.path().is_dir() {
            let n = e.file_name().into_string().unwrap();
            assert!(names.contains(&n), "{n} is not a work");
        }
    }
}

#[test]
fn every_film_is_on_its_label() {
    let mut films = 0;
    for w in works() {
        let dir = root().join(w.folder());
        let film = format!("{}.mov", w.name);
        let label = std::fs::read_to_string(dir.join("README.md")).unwrap_or_default();
        if dir.join(&film).is_file() {
            films += 1;
            assert!(label.contains(&format!("]({film})")), "{} does not link its film", w.name);
        } else {
            assert!(!label.contains(".mov"), "{} links a film it does not have", w.name);
        }
    }
    assert_eq!(films, 9, "the three works that do not move have no film");
}
