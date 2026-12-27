//! What a face does: the looks that can be asked for by name, the vowels, and the 52 single
//! movements that face tracking puts a face together from.

use crate::head::{Expression, Lips};

const CALM: Expression = Expression::CALM;
const STILL: Lips = Lips::STILL;

/// Eyes, their smile, how far and how round the mouth opens, its corners, and the brows.
const fn e(eyes: f64, joy: f64, [mouth, round]: [f64; 2], smile: f64, brow: f64, brow_slant: f64) -> Expression {
    Expression { eyes, joy, mouth, round, smile, brow, brow_slant, ..CALM }
}

/// Looks and vowels under the names they have in the file.
pub const NAMED: [(&str, Expression); 23] = [
    ("happy", e(0.0, 1.0, [0.75, 0.0], 1.0, 0.5, 0.0)),
    ("angry", e(0.82, 0.0, [0.0; 2], -0.9, -0.7, 1.0)),
    ("sad", e(0.74, 0.0, [0.0; 2], -1.0, 0.5, -1.35)),
    ("relaxed", e(0.50, 0.25, [0.0; 2], 1.1, 0.1, 0.0)),
    ("surprised", e(1.10, 0.0, [0.62, 1.0], 0.0, 1.1, -0.15)),
    ("blink", e(0.0, 0.0, [0.0; 2], 0.35, 0.0, 0.0)),
    ("aa", e(1.0, 0.0, [1.0, 0.0], 0.35, 0.0, 0.0)),
    ("oh", e(1.0, 0.0, [0.75, 0.85], 0.0, 0.0, 0.0)),
    ("ih", e(1.0, 0.0, [0.30, 0.0], 0.8, 0.0, 0.0)),
    ("ou", Expression { lips: Lips { narrow: 0.30, forward: 0.007, ..STILL }, ..e(1.0, 0.0, [0.34, 1.0], 0.0, 0.0, 0.0) }),
    ("ee", Expression { lips: Lips { out: [0.008; 2], teeth: 0.72, ..STILL }, ..e(1.0, 0.0, [0.40, 0.0], 0.95, 0.0, 0.0) }),
    ("blinkLeft", Expression { eyes: 0.0, wink: 1.0, ..CALM }),
    ("blinkRight", Expression { eyes: 0.0, wink: -1.0, ..CALM }),
    ("shy", Expression { wave: 1.0, ..e(0.80, 0.0, [0.10, 0.0], -0.3, 0.7, -1.25) }),
    ("wince", Expression { wave: 0.8, ..e(0.0, 0.55, [0.22, 0.0], -0.6, -0.45, -0.9) }),
    ("shock", Expression { iris: 0.46, wave: 0.45, ..e(1.42, 0.0, [1.25, 0.55], -0.5, 2.1, -0.9) }),
    ("pout", Expression { puff: 1.0, ..e(0.88, 0.0, [0.10, 1.0], -1.0, -0.25, 0.45) }),
    ("startled", Expression { iris: 0.74, ..e(1.14, 0.0, [0.42, 1.0], 0.0, 1.25, -0.5) }),
    ("smile", Expression { squint: 0.12, lips: Lips { out: [0.009; 2], ..STILL }, ..e(1.0, 0.0, [0.0; 2], 1.55, 0.22, -0.10) }),
    ("laugh", Expression { squint: 0.16, lips: Lips { out: [0.006; 2], ..STILL }, ..e(1.0, 0.0, [0.92, 0.0], 1.05, 0.45, -0.05) }),
    ("grin", Expression { squint: 0.22, lips: Lips { out: [0.012; 2], teeth: 1.0, ..STILL }, ..e(0.96, 0.0, [0.50, 0.0], 1.35, -0.18, 0.42) }),
    ("wink", Expression { wink: 1.0, lips: Lips { out: [0.012, 0.004], up: [0.006, 0.0], ..STILL }, ..e(0.0, 0.70, [0.0; 2], 1.35, 0.25, 0.0) }),
    ("smug", Expression { squint: 0.20, lips: Lips { out: [0.010, 0.001], up: [0.0115, 0.0], ..STILL }, ..e(0.80, 0.0, [0.0; 2], 0.70, -0.10, 0.45) }),
];

/// Of those, the ones the VRM format has no name for: they are in the file under their own.
pub const OWN: [&str; 10] = ["shy", "wince", "startled", "shock", "pout", "smile", "laugh", "grin", "wink", "smug"];

/// The names the VRM format has for expressions.
pub const PRESETS: [&str; 18] = ["happy", "angry", "sad", "relaxed", "surprised", "aa", "ih", "ou", "ee", "oh", "blink", "blinkLeft", "blinkRight", "lookUp", "lookDown", "lookLeft", "lookRight", "neutral"];

/// A name given by the caller, kept for good: they are short, and there are few of them.
pub fn kept(name: &str) -> Result<&'static str, String> {
    static KEPT: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    if let Some(n) = NAMED.iter().find(|n| n.0 == name) {
        return Ok(n.0);
    }
    let fine = (1..=24).contains(&name.len()) && name.starts_with(|c: char| c.is_ascii_alphabetic()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !fine || TRACKED.iter().any(|t| t.0.eq_ignore_ascii_case(name)) || PRESETS.contains(&name) || name == "calm" {
        return Err(format!("\"{name}\" cannot be the name of an expression: 1 to 24 letters, numbers or _, and not one that means something else already"));
    }
    let mut all = KEPT.lock().map_err(|_| "names are out of order")?;
    if let Some(n) = all.iter().find(|n| **n == name) {
        return Ok(n);
    }
    if all.len() >= 10_000 {
        return Err("too many names of expressions".into());
    }
    all.push(Box::leak(name.to_string().into_boxed_str()));
    Ok(all[all.len() - 1])
}

/// Reads `"happy"` or a mix such as `"happy:0.5 aa:0.3"`.
pub fn mix(text: &str) -> Result<Vec<(String, f64)>, String> {
    text.split_whitespace()
        .map(|w| match w.split_once(':') {
            None => Ok((w.to_string(), 1.0)),
            Some((n, k)) => k.parse::<f64>().ok().filter(|k| (0.0..=1.5).contains(k)).map(|k| (n.to_string(), k)).ok_or_else(|| format!("face=\"{text}\": after the colon comes how much of it, 0 to 1.5")),
        })
        .collect()
}

/// One side of the face moves: the character's left (0) or right (1).
const fn one(side: usize, a: f64) -> [f64; 2] {
    if side == 0 { [a, 0.0] } else { [0.0, a] }
}

const fn eye(side: usize, eyes: f64, squint: f64) -> Expression {
    Expression { eyes, squint, only: if side == 0 { 1.0 } else { -1.0 }, ..CALM }
}

const fn brow(side: usize, brow: f64, brow_slant: f64) -> Expression {
    Expression { brow, brow_slant, only: if side == 0 { 1.0 } else { -1.0 }, ..CALM }
}

const fn lips(lips: Lips) -> Expression {
    Expression { lips, ..CALM }
}

/// The movements ARKit finds on a face, by its names, which start with a capital in the file as the
/// programs that read avatars expect. Left and right are the character's own.
pub const TRACKED: [(&str, Expression); 52] = [
    ("browDownLeft", brow(0, -0.85, 0.48)),
    ("browDownRight", brow(1, -0.85, 0.48)),
    ("browInnerUp", Expression { brow: 0.72, brow_slant: -0.80, ..CALM }),
    ("browOuterUpLeft", brow(0, 0.52, 0.70)),
    ("browOuterUpRight", brow(1, 0.52, 0.70)),
    ("cheekPuff", Expression { puff: 1.0, ..CALM }),
    ("cheekSquintLeft", Expression { cheek: one(0, 1.0), ..eye(0, 1.0, 0.35) }),
    ("cheekSquintRight", Expression { cheek: one(1, 1.0), ..eye(1, 1.0, 0.35) }),
    ("eyeBlinkLeft", eye(0, 0.0, 0.0)),
    ("eyeBlinkRight", eye(1, 0.0, 0.0)),
    // The eyes themselves turn on their bones; the lids go along when they look down or up.
    ("eyeLookDownLeft", eye(0, 0.80, 0.0)),
    ("eyeLookDownRight", eye(1, 0.80, 0.0)),
    ("eyeLookInLeft", CALM),
    ("eyeLookInRight", CALM),
    ("eyeLookOutLeft", CALM),
    ("eyeLookOutRight", CALM),
    ("eyeLookUpLeft", eye(0, 1.05, 0.0)),
    ("eyeLookUpRight", eye(1, 1.05, 0.0)),
    ("eyeSquintLeft", eye(0, 0.86, 0.95)),
    ("eyeSquintRight", eye(1, 0.86, 0.95)),
    ("eyeWideLeft", eye(0, 1.20, 0.0)),
    ("eyeWideRight", eye(1, 1.20, 0.0)),
    ("jawForward", Expression { jaw: [0.0, 0.0, 0.012], ..CALM }),
    ("jawLeft", Expression { jaw: [0.014, 0.0, 0.0], ..CALM }),
    ("jawRight", Expression { jaw: [-0.014, 0.0, 0.0], ..CALM }),
    ("jawOpen", OPEN),
    // The lips closed over an open jaw: it takes back what `jawOpen` does to them.
    ("mouthClose", Expression { jaw: OPEN.jaw, ..CALM }),
    ("mouthDimpleLeft", lips(Lips { out: one(0, 0.006), up: one(0, 0.002), ..STILL })),
    ("mouthDimpleRight", lips(Lips { out: one(1, 0.006), up: one(1, 0.002), ..STILL })),
    ("mouthFrownLeft", lips(Lips { out: one(0, 0.001), up: one(0, -0.0135), ..STILL })),
    ("mouthFrownRight", lips(Lips { out: one(1, 0.001), up: one(1, -0.0135), ..STILL })),
    ("mouthFunnel", Expression { mouth: 0.42, round: 0.95, lips: Lips { forward: 0.010, narrow: 0.10, ..STILL }, ..CALM }),
    ("mouthLeft", lips(Lips { aside: 0.015, up: one(0, 0.003), ..STILL })),
    ("mouthLowerDownLeft", lips(Lips { lower: one(0, 0.012), ..STILL })),
    ("mouthLowerDownRight", lips(Lips { lower: one(1, 0.012), ..STILL })),
    ("mouthPressLeft", lips(Lips { out: one(0, -0.004), up: one(0, 0.002), rolled: [0.35; 2], ..STILL })),
    ("mouthPressRight", lips(Lips { out: one(1, -0.004), up: one(1, 0.002), rolled: [0.35; 2], ..STILL })),
    ("mouthPucker", lips(Lips { narrow: 0.42, forward: 0.012, ..STILL })),
    ("mouthRight", lips(Lips { aside: -0.015, up: one(1, 0.003), ..STILL })),
    ("mouthRollLower", lips(Lips { out: [-0.003; 2], rise: 0.0022, rolled: [0.0, 1.0], ..STILL })),
    ("mouthRollUpper", lips(Lips { out: [-0.003; 2], rise: -0.0022, rolled: [1.0, 0.0], ..STILL })),
    ("mouthShrugLower", lips(Lips { rise: 0.0050, up: [-0.004; 2], ..STILL })),
    ("mouthShrugUpper", lips(Lips { rise: 0.0042, up: [-0.002; 2], ..STILL })),
    ("mouthSmileLeft", Expression { cheek: one(0, 0.35), ..lips(Lips { out: one(0, 0.0085), up: one(0, 0.0165), ..STILL }) }),
    ("mouthSmileRight", Expression { cheek: one(1, 0.35), ..lips(Lips { out: one(1, 0.0085), up: one(1, 0.0165), ..STILL }) }),
    ("mouthStretchLeft", lips(Lips { out: one(0, 0.0115), up: one(0, -0.003), ..STILL })),
    ("mouthStretchRight", lips(Lips { out: one(1, 0.0115), up: one(1, -0.003), ..STILL })),
    ("mouthUpperUpLeft", lips(Lips { upper: one(0, 0.0095), ..STILL })),
    ("mouthUpperUpRight", lips(Lips { upper: one(1, 0.0095), ..STILL })),
    ("noseSneerLeft", Expression { sneer: one(0, 1.0), brow: -0.20, brow_slant: 0.30, only: 1.0, ..lips(Lips { upper: one(0, 0.003), ..STILL }) }),
    ("noseSneerRight", Expression { sneer: one(1, 1.0), brow: -0.20, brow_slant: 0.30, only: -1.0, ..lips(Lips { upper: one(1, 0.003), ..STILL }) }),
    ("tongueOut", lips(Lips { tongue: 1.0, ..STILL })),
];

/// An open mouth with the jaw it hangs on.
const OPEN: Expression = Expression { mouth: 1.05, round: 0.12, smile: 0.40, jaw: [0.0, -0.016, 0.0], ..CALM };

/// What a look leaves of a blink and of speech while it is worn: nothing (`block`), less and less
/// (`blend`) or all (`none`), as the format calls it. Eyes that are shut must not be shut again.
pub fn leaves(name: &str, own: &[(&'static str, Expression)]) -> [&'static str; 2] {
    let Some((_, x)) = own.iter().chain(&NAMED).find(|x| x.0 == name).filter(|_| !matches!(name, "blink" | "blinkLeft" | "blinkRight" | "aa" | "ih" | "ou" | "ee" | "oh")) else { return ["none"; 2] };
    // Smiling and winking shut them as well.
    let eyes = x.open() * (1.0 - x.wink.abs());
    [if eyes < 0.1 { "block" } else if (eyes - 1.0).abs() > 0.25 { "blend" } else { "none" }, if x.mouth > 0.15 { "blend" } else { "none" }]
}

/// What a tracked movement starts from: the calm face for all but one.
pub fn from(name: &str) -> Expression {
    if name == "mouthClose" { OPEN } else { CALM }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_movement_has_a_name_of_its_own() {
        let mut names: Vec<&str> = NAMED.iter().chain(&TRACKED).map(|x| x.0).collect();
        let many = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), many);
        assert!(OWN.iter().all(|n| NAMED.iter().any(|x| x.0 == *n)));
        // Whatever one side does the other can do as well.
        for (name, _) in TRACKED.iter().filter(|x| x.0.ends_with("Left")) {
            let other = name.replace("Left", "Right");
            assert!(TRACKED.iter().any(|x| x.0 == other), "{other} is missing");
        }
    }
}
