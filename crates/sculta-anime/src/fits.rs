//! How clothes fit: what they are made of, how much they are drawn in a pose and where, in words and in
//! colours. The numbers come from the cloth that has fallen ([`crate::sim::Fit`]).

use crate::character::Character;
use crate::fabric::Fabric;
use crate::mesh::mix;
use crate::model::Model;
use crate::paint::{mix3, Image, Rgb};
use crate::sim::Fit;

/// From slack over fitting to tight: blue, green, yellow, red.
pub fn colour(t: f64) -> Rgb {
    const STEPS: [(f64, Rgb); 6] = [(-1.0, [0.16, 0.30, 0.78]), (-0.25, [0.24, 0.62, 0.86]), (0.0, [0.36, 0.74, 0.46]), (0.35, [0.93, 0.82, 0.30]), (0.70, [0.93, 0.48, 0.20]), (1.0, [0.80, 0.12, 0.16])];
    let t = t.clamp(-1.0, 1.0);
    let i = STEPS.windows(2).position(|w| t <= w[1].0).unwrap_or(STEPS.len() - 2);
    let (a, b) = (STEPS[i], STEPS[i + 1]);
    mix3(a.1, b.1, ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0))
}

/// Paints every garment in the colours of how tightly it is held; what is sewn on it turns grey.
pub fn paint(m: &mut Model, fits: &[Fit]) {
    const SIDE: usize = 1024;
    for (k, p) in m.parts.iter().enumerate() {
        let t = p.toon;
        if let Some(f) = fits.iter().find(|f| f.part == k) {
            let z = crate::maps::laid(&p.mesh, &f.map, SIDE, SIDE, 0.0);
            m.toons[t].image = Image::from_pixels(SIDE, SIDE, &z.iter().map(|z| colour(f64::from(*z))).collect::<Vec<_>>());
            m.toons[t].shade = [0.62, 0.62, 0.70];
        } else if m.map(t).is_some() {
            m.toons[t].image = Image::flat([0.80, 0.81, 0.84]);
        }
        if let Some(Some(k)) = m.maps.get_mut(t) { k.laid = None }
    }
}

/// The name of a place on the body by the bone that carries it.
pub fn place(bone: &str) -> &str {
    let bare = bone.trim_start_matches("left").trim_start_matches("right");
    match bare {
        "hips" => "hips",
        "spine" => "waist",
        "chest" => "ribs",
        "upperChest" => "chest",
        "neck" | "head" => "neck",
        "UpperLeg" => "thigh",
        "LowerLeg" => "knee",
        "Foot" | "Toes" => "ankle",
        "Shoulder" => "shoulder",
        _ if bare.starts_with("UpperArm") => "upper arm",
        "LowerArm" => "elbow",
        _ if bare.starts_with("LowerArm") => "forearm",
        "Hand" => "wrist",
        _ => bare,
    }
}

/// How a garment is worn, by how tightly it is held where it is tightest.
pub fn how(tight: f32) -> &'static str {
    match tight { t if t > 0.8 => "too tight", t if t > 0.4 => "tight", t if t > 0.12 => "close", _ => "easy" }
}

/// One line: every garment with its cloth and weight, and how it fits once it has fallen.
pub fn told(c: &Character, m: &Model, fits: &[Fit]) -> String {
    let made = c.made_of();
    let mut out = Vec::new();
    for (k, p) in m.parts.iter().enumerate() {
        let Some(fabric) = made(p.name).filter(|_| crate::sim::falls(p.name) || p.name.starts_with("swim")) else { continue };
        let mut one = format!("{}={} {:.0}g/m2", p.name, Fabric::name(fabric), 1000.0 * fabric.feel().weight);
        if let Some(f) = fits.iter().find(|f| f.part == k) {
            one += &format!(" {}", how(f.tight));
            if f.tight > 0.12 {
                let [a, b] = f.drawn.map(|d| 100.0 * d);
                one += &format!(" at the {} ({:.0}N/m, drawn {:.1}% round {:.1}% along)", place(&m.bones[f.at as usize].name), f.pull, a, b);
            }
            one += &format!(" {:.0}mm off the skin", 1000.0 * f.off);
        }
        out.push(one);
    }
    if out.is_empty() { String::new() } else { format!("; clothes: {}", out.join(", ")) }
}

/// The same scale as a strip, for whoever explains it: `n` colours from slack to tight.
pub fn scale(n: usize) -> Vec<Rgb> {
    (0..n).map(|i| colour(mix(-1.0, 1.0, i as f64 / (n.max(2) - 1) as f64))).collect()
}
