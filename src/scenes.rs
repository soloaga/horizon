//! The works. Each one is a list of numbers: the same list always gives the same image.

use crate::gas::Gas;
use crate::render::Scene;

pub struct Work {
    /// The title in kebab-case: what the command line and the files use.
    pub name: &'static str,
    /// What the work is called.
    pub title: &'static str,
    /// What it shows, in plain physics.
    pub about: &'static str,
    /// Its one colour: a palette, or `natural`.
    pub colour: &'static str,
    /// The numbers that make it.
    pub scene: Scene,
}

/// Towards Sagittarius A*, the black hole at the centre of our galaxy.
const SGR_A: (f64, f64, f64) = (266.41684, -29.00781, 0.0);

const GAS: Gas = Gas { contrast: 0.85, grain: 5.0, arcs: 3, age: 90.0, span: 110.0, seed: 7 };

const BASE: Scene = Scene {
    spin: 0.0,
    distance: 60.0,
    inclination: 81.0,
    roll: -14.0,
    center: (0.60, 0.47),
    size: 0.115,
    inner: 0.0,
    outer: 25.0,
    depth: 1.5,
    gas: GAS,
    kelvin: 4800.0,
    exposure: 2.2,
    gamma: 0.62,
    stars: 0.5,
    milky: 0.0,
    target: SGR_A,
    disk: true,
    mesh: false,
    accent: 5.0,
};

macro_rules! work {
    ($n:expr, $t:expr, $a:expr, $c:expr, { $($k:ident : $v:expr),* $(,)? }) => {
        Work { name: $n, title: $t, about: $a, colour: $c, scene: Scene { $($k: $v,)* ..BASE } }
    };
}

pub fn works() -> Vec<Work> {
    vec![
        work!(
            "a-door-that-opens-one-way",
            "a door that opens one way",
            "a black hole that does not spin, and its disk",
            "natural",
            {}
        ),
        work!("too-close-to-forget", "too close to forget", "the same one, up close", "gold", { center: (0.66, 0.47), size: 0.29, roll: 9.0, exposure: 1.7, inclination: 82.0 }),
        work!("the-horizon-sideways", "the horizon, sideways", "almost level with the disk", "silver", { inclination: 88.6, roll: -6.0, size: 0.14, depth: 1.4 }),
        work!("light-from-the-sky", "light from the sky", "from above, at an angle", "gold", { inclination: 58.0, roll: 16.0, size: 0.115, exposure: 1.4, center: (0.62, 0.47) }),
        work!("every-circle-comes-back", "every circle comes back", "down the axis: rings inside rings", "blue", { inclination: 17.0, roll: 0.0, size: 0.15, exposure: 1.2, center: (0.62, 0.49) }),
        work!("the-last-possible-speed", "the last possible speed", "spinning at 99.8% of the limit", "natural", { spin: 0.998, inclination: 80.0, outer: 22.0, size: 0.17, roll: -9.0, exposure: 12.0, gamma: 0.55, stars: 0.08, kelvin: 7000.0, accent: 0.0 }),
        work!("against-the-turning", "against the turning", "the disk turns against the hole", "blue", { spin: -0.95, inclination: 76.0, outer: 28.0, size: 0.13, roll: 10.0, exposure: 1.7 }),
        work!("the-first-portrait-1979", "the first portrait, 1979", "after the first computed image of a black hole, 1979", "silver", { gas: Gas::SMOOTH, depth: 40.0, inclination: 80.0, roll: 0.0, size: 0.15, outer: 32.0, stars: 0.0, accent: 0.0, exposure: 1.5 }),
        work!("the-sky-folded", "the sky, folded", "no disk: only bent starlight", "natural", { disk: false, size: 0.15, milky: 0.075, distance: 40.0, stars: 1.2, roll: 0.0, target: (276.0, -13.0, 20.0), exposure: 1.6, accent: 0.0 }),
        work!("an-eclipse-of-nothing", "an eclipse of nothing", "far away, almost alone", "blue", { size: 0.034, center: (0.68, 0.44), distance: 120.0, stars: 0.6 }),
        work!("the-shore", "the shore", "standing at the edge of the disk", "gold", { distance: 24.0, inclination: 84.5, outer: 23.0, size: 0.20, center: (0.62, 0.40), roll: -4.0 }),
        work!("the-grammar-of-a-disk", "the grammar of a disk", "the disk as geometry: polar graph paper", "silver", { mesh: true, inclination: 78.0, roll: 0.0, size: 0.16, outer: 30.0, stars: 0.0, exposure: 3.2, accent: 3.0 }),
    ]
}

/// A work by its number, its name, or the start of its name when only one work starts that way.
pub fn find(name: &str) -> Option<Work> {
    if let Ok(n) = name.parse::<usize>() {
        return works().into_iter().nth(n.checked_sub(1)?);
    }
    let mut all: Vec<Work> = works().into_iter().filter(|w| w.name.starts_with(name)).collect();
    match all.iter().position(|w| w.name == name) {
        Some(i) => Some(all.swap_remove(i)),
        None if all.len() == 1 => all.pop(),
        None => None,
    }
}

/// Every size has the shape of the screen the works were made on, except 8k.
pub const SIZES: [(&str, usize, usize); 3] = [("8k", 7680, 4320), ("mac", 3456, 2234), ("draft", 1152, 744)];

impl Work {
    /// Its place in the catalogue, from 1.
    pub fn number(&self) -> usize {
        works().iter().position(|w| w.name == self.name).map_or(0, |i| i + 1)
    }

    /// Where it lives in the repository.
    pub fn folder(&self) -> String {
        format!("works/{:02}-{}", self.number(), self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_work_has_one_known_colour() {
        for w in works() {
            assert!(w.colour == "natural" || crate::color::Palette::get(w.colour).is_some(), "{}", w.name);
        }
    }

    #[test]
    fn names_are_unique_and_kebab() {
        let all = works();
        for (i, w) in all.iter().enumerate() {
            assert!(w.name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{}", w.name);
            assert_eq!(w.name, w.title.replace([' ', ','], "-").replace("--", "-"), "{}", w.name);
            assert!(all[i + 1..].iter().all(|o| o.name != w.name), "{}", w.name);
        }
    }

    #[test]
    fn a_unique_prefix_finds_a_work() {
        assert_eq!(find("light").map(|w| w.name), Some("light-from-the-sky"));
        assert_eq!(find("light-from-the-sky").map(|w| w.name), Some("light-from-the-sky"));
        assert!(find("the").is_none(), "ambiguous");
        assert!(find("nothing-here").is_none());
    }

    #[test]
    fn a_number_finds_a_work() {
        assert_eq!(find("4").map(|w| w.name), Some("light-from-the-sky"));
        assert_eq!(find("04").map(|w| w.name), Some("light-from-the-sky"));
        assert_eq!(find("12").map(|w| w.name), Some("the-grammar-of-a-disk"));
        assert!(find("0").is_none() && find("13").is_none());
    }

    #[test]
    fn every_work_has_its_number_and_folder() {
        for (i, w) in works().iter().enumerate() {
            assert_eq!(w.number(), i + 1);
        }
        assert_eq!(find("the-shore").unwrap().folder(), "works/11-the-shore");
    }
}
