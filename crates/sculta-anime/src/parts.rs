//! A character put together from parts. Every part has its own measures, a later part changes only
//! what it names, and each can be looked at on its own.

use crate::canvas::{Bucket, Layer as Painted, Op, Sticker, Stroke, Tip, BLENDS, Blend};
use crate::character::Character;
use crate::finish::{Finish, Tone};
use crate::stickers::{self, Shape, SHAPES};
use crate::eyes::{self, BrowCut, Gaze, LIGHTS, PUPILS, STYLES};
use crate::worn::{Place, Worn, OLDER, THINGS};
use crate::cloth::{Finish as Ends, Long, beside, Apron, Bottom, Cape, Coat, Kind, Layer, Over, Weave, WEAVES, Neck, Neckline, On, Pattern, Print, Shoes, Swim, SwimCut, Top, Trim, PLACES};
use crate::hair::free::{self, COMBS, SECTIONS, ZONES};
use crate::hair::{Bangs, Bounce, Comb, Cut, Drawn, Extra, Form, Plait, Strand, Tails, Tress};
use crate::lashes;
use crate::looks::{self, LOOKS};
use crate::marks::{self, Mark};
use crate::model::Model;
use crate::paint::{hex, mix3, times, Rgb};
use crate::pose;
use sculta_core::math::Vec3;

/// A value as the caller wrote it.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    Num(f64),
    Text(String),
    Flag(bool),
    Color(Rgb),
    /// Rows of two or three numbers: an outline, or the widths of a volume.
    Points(Vec<[f64; 3]>),
    /// Rows of four numbers: a line in space with a width at every place.
    Path(Vec<[f64; 4]>),
    /// What is in a file.
    Bytes(std::sync::Arc<[u8]>),
}

/// One call such as `eyes("cat", gap=1.05)`: its name, the word in front and the keywords.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub kind: &'static str,
    pub word: Option<String>,
    pub args: Vec<(String, Arg)>,
}

/// Parts, the words they start with and their keywords.
pub const KINDS: [(&str, &[&str], &[&str]); 38] = [
    ("body", &BUILD_NAMES, &["height", "heads", "legs", "shoulders", "chest", "bust", "waist", "hips", "glutes", "muscle", "arms", "arm_width", "leg_width", "hands", "feet", "neck", "sway", "male", "skin", "under", "nails"]),
    ("tan_lines", &["bikini", "none"], &["color"]),
    ("head", &LOOK_NAMES, &["much", "width", "depth", "crown", "cheeks", "jaw", "chin", "point", "tip", "ears", "elf", "blush", "hatch"]),
    ("eyes", &SHAPE_NAMES, &["color", "width", "height", "gap", "y", "tilt", "lid", "peak", "top", "bottom", "inner", "outer", "iris", "pupil", "shine", "lash", "flick", "lash_color", "fold", "shadow"]),
    ("lashes", &INK_NAMES, &["color", "size", "flick", "band", "wing", "long", "lower"]),
    ("iris", &PALETTE_NAMES, &["color", "second", "night", "left", "style", "pupil", "light"]),
    ("brows", &BROW_NAMES, &["color", "size", "y", "tilt", "arch", "peak", "corner", "length", "inner", "outer", "slit"]),
    ("nose", &[], &["size", "y"]),
    ("mouth", &[], &["width", "y", "lips", "full"]),
    ("mark", &MARK_NAMES, &["x", "y", "size", "turn", "color", "both", "points"]),
    ("hair", &["bob", "short", "long", "hime", "wavy", "spiky", "messy", "twin_tails", "low_twin", "ponytail", "buns", "braid", "twin_braids", "half_up", "wolf", "curly", "undercut", "slick", "crown_braid", "maiden", "temple_braids", "ram_horns", "long_braids", "crespine", "coazzone", "valkyrie", "shieldmaiden", "braided_bun", "loop_braids", "princess", "florentine", "tonsure", "page", "bowl", "norman", "viking", "suebian", "squire", "drawn", "bare"], &["color", "tips", "shine", "volume", "spiky", "layers", "blunt", "part", "curl", "wave", "curls", "ahoge", "fillet", "pearls", "metal", "seed", "mass", "turn", "own"]),
    ("dye", &["none"], &["y", "color"]),
    ("bangs", &["straight", "swept", "parted", "spiky", "none"], &["length", "width", "sweep"]),
    ("sidelocks", &[], &["length", "width"]),
    ("hairback", &[], &["length", "width"]),
    ("tails", &["none", "twin", "low_twin", "pony", "low", "half_up", "buns", "front", "side", "bun", "horns", "nets", "temples", "loops", "crown"], &["length", "width", "y", "braided", "wrapped", "knotted", "mirror", "back", "tie"]),
    ("braids", &["none", "band", "thin", "rows", "crown"], &["width"]),
    ("lock", &[], &["angle", "length", "width", "sweep", "lift", "curl"]),
    ("strand", &["lock", "tail", "free"], &["points", "width", "lift", "layer", "mirror", "behind", "depth", "thick", "section", "twist", "root", "taper", "end", "wave", "curls", "fine", "color", "tips", "zone", "follow"]),
    ("strands", &COMBS, &["from", "to", "count", "start", "length", "uneven", "sweep", "spread", "lift", "full", "curl", "seed", "mirror", "layer", "width", "thick", "section", "twist", "root", "taper", "end", "wave", "curls", "fine", "color", "tips"]),
    ("swing", &ZONE_NAMES, &["stiff", "drag", "gravity", "limit", "bones", "fixed", "room"]),
    ("wear", &GARMENTS, &["color", "fabric", "trim", "sleeves", "fit", "hem", "pattern", "flare", "height", "size", "neckline", "pleats", "puff", "at", "ink", "kind", "move", "turn", "bone", "neck", "back", "straps", "legs", "window_width", "window_height", "window_drop", "seam"]),
    ("print", &["top", "sleeves", "bottom"], &["points", "color"]),
    ("prop", &[], &["at", "turn", "size"]),
    ("layer", &["none", "body", "face", "hair", "iris", "top", "sleeves", "skirt", "trousers", "socks", "shoes"], &["name", "blend", "opacity", "locked", "hidden"]),
    ("brush", &[], &["points", "near", "size", "color", "soft", "opacity", "flat", "mirror"]),
    ("erase", &[], &["points", "near", "size", "soft", "opacity", "flat", "mirror"]),
    ("blur", &[], &["points", "near", "size", "soft", "opacity", "flat", "mirror"]),
    ("bucket", &[], &["at", "near", "color", "reach", "opacity"]),
    ("sticker", &STICKER_NAMES, &["at", "near", "size", "turn", "color", "second", "opacity", "flip", "flat", "mirror", "image"]),
    ("tone", &["none", "all", "skin", "hair", "eyes", "lashes", "brows", "mouth", "clothes"], &["hue", "sat", "light", "contrast", "color", "mix"]),
    ("toon", &["none", "all", "skin", "hair", "eyes", "lashes", "brows", "mouth", "clothes"], &["line", "ink", "shade", "dark", "shift", "soft", "rim", "rim_color", "rim_width", "glow", "glow_color"]),
    ("expression", &["none", "happy", "angry", "sad", "relaxed", "surprised", "smile"], &["eyes", "joy", "mouth", "round", "smile", "brow", "slant", "wink", "squint", "puff", "iris", "wave", "wide", "narrow", "aside", "teeth", "tongue", "cheek", "sneer"]),
    ("joint", &["none", "head", "neck", "spine", "chest", "hips", "leftUpperArm", "leftLowerArm", "leftHand", "leftUpperLeg", "leftLowerLeg", "leftFoot"], &["x", "y", "z"]),
    ("reach", &crate::reach::GRIPS, &["at"]),
    ("photo", &[], &["look", "background", "light", "shadow", "soft", "skin", "shine", "rim", "occlusion", "relief", "floor", "light_color", "strength", "fill", "bloom", "bloom_from", "bloom_color", "lens"]),
    ("drape", &["none", "quick", "fine", "usual"], &["wind", "folds", "weight"]),
    ("file", &[], &crate::file::KEYS),
];

/// Parts whose word may also be another name: a piece, an expression of its own, or a bone.
const OPEN: [&str; 5] = ["layer", "tone", "toon", "expression", "joint"];

const STICKER_NAMES: [&str; SHAPES.len()] = {
    let mut out = [""; SHAPES.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = SHAPES[i].0;
        i += 1;
    }
    out
};

const LOOK_NAMES: [&str; LOOKS.len()] = {
    let mut n = [""; LOOKS.len()];
    let mut i = 0;
    while i < n.len() {
        n[i] = LOOKS[i].name;
        i += 1;
    }
    n
};
const SHAPE_NAMES: [&str; eyes::SHAPES.len()] = {
    let mut out = [""; eyes::SHAPES.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = eyes::SHAPES[i].name;
        i += 1;
    }
    out
};
const INK_NAMES: [&str; lashes::INKS.len() + 1] = {
    let mut out = ["natural"; lashes::INKS.len() + 1];
    let mut i = 1;
    while i < out.len() {
        out[i] = lashes::INKS[i - 1].name;
        i += 1;
    }
    out
};
const PALETTE_NAMES: [&str; eyes::PALETTES.len()] = {
    let mut out = [""; eyes::PALETTES.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = eyes::PALETTES[i].0;
        i += 1;
    }
    out
};
const BROW_NAMES: [&str; eyes::BROWS.len()] = {
    let mut out = [""; eyes::BROWS.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = eyes::BROWS[i].0;
        i += 1;
    }
    out
};

const ZONE_NAMES: [&str; ZONES.len()] = {
    let mut out = [""; ZONES.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = ZONES[i].0;
        i += 1;
    }
    out
};

const MARK_NAMES: [&str; marks::WORDS.len() + 1] = {
    let mut out = ["none"; marks::WORDS.len() + 1];
    let mut i = 0;
    while i < marks::WORDS.len() {
        out[i] = marks::WORDS[i].0;
        i += 1;
    }
    out
};

const GARMENTS: [&str; 97] = [
    "top", "dress", "tabard", "coat", "no_coat", "belt", "tunic", "gown", "hose", "turnshoes", "riding_boots", "sailor", "shirt", "tshirt", "sweater", "hoodie", "blazer", "skirt", "pants", "shorts", "socks", "loafers", "sneakers", "boots", "barefoot", "bow", "tie", "scarf",
    "no_neckwear", "glasses", "cat_ears", "hair_bow", "no_top", "no_bottom", "ruffles", "buttons", "pockets", "ribbon", "sash", "no_trims", "jacket", "cardigan", "vest", "cape", "apron", "no_layers", "kimono", "sandals",
    "swimsuit", "no_swimsuit", "rubber_boots", "bikini_top", "bikini_bottom", "trunks", "rash_guard", "wetsuit", "pareo", "camp_shirt", "beach_shirt", "tank", "kaftan", "beach_robe", "towel_poncho", "maxi_dress", "crochet_dress", "flip_flops", "slides", "strap_sandals", "huaraches", "espadrilles", "water_shoes",
    "sunglasses", "goggles", "snorkel", "bracelets", "anklet", "beach_bag", "towel", "waist_bag", "life_vest", "burkini",
    "hat", "headband", "ears", "horns", "halo", "headphones", "flower", "hairpins", "earrings", "eyepatch", "choker", "necklace", "gloves", "wings", "tail", "no_extras",
];

/// Kinds of body, each as factors of the usual one of its base, a woman's and a man's: height,
/// heads, shoulders, ribs, waist, hips, arms' and legs' thickness, neck; then bust and seat, and
/// muscle on top of its own. They follow what the same kinds have on finished realistic bodies:
/// bones hardly change, flesh does, and a trained woman gets a slimmer waist where a man does not.
struct Build {
    name: &'static str,
    by: [[f64; 9]; 2],
    full: [f64; 2],
    muscle: f64,
}

const BUILDS: [Build; 6] = [
    Build { name: "slim", by: [[1.03, 1.04, 0.97, 0.95, 0.93, 0.92, 0.88, 0.87, 0.95], [1.03, 1.04, 0.95, 0.94, 0.95, 0.95, 0.86, 0.88, 0.92]], full: [0.75, 0.65], muscle: -0.5 },
    Build { name: "athletic", by: [[1.02, 1.01, 1.03, 1.02, 0.94, 0.96, 1.03, 1.01, 1.03], [1.02, 1.01, 1.05, 1.04, 0.98, 0.96, 1.03, 0.99, 1.03]], full: [0.95, 1.35], muscle: 0.6 },
    Build { name: "muscular", by: [[1.04, 1.03, 1.08, 1.06, 0.94, 0.96, 1.09, 1.06, 1.10], [1.04, 1.03, 1.11, 1.09, 1.01, 0.98, 1.10, 1.05, 1.13]], full: [0.95, 1.50], muscle: 1.2 },
    Build { name: "curvy", by: [[0.97, 1.0, 1.0, 1.03, 0.97, 1.08, 1.06, 1.10, 1.02]; 2], full: [1.40, 2.30], muscle: 0.0 },
    Build { name: "stout", by: [[0.99, 0.99, 1.03, 1.12, 1.38, 1.14, 1.23, 1.22, 1.10], [0.99, 0.99, 1.04, 1.12, 1.40, 1.11, 1.21, 1.20, 1.13]], full: [1.25, 1.70], muscle: -0.1 },
    Build { name: "petite", by: [[0.93, 0.975, 0.95, 0.96, 0.97, 0.96, 0.94, 0.95, 0.96]; 2], full: [0.80, 0.80], muscle: -0.1 },
];
const BUILD_NAMES: [&str; BUILDS.len()] = {
    let mut out = [""; BUILDS.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = BUILDS[i].name;
        i += 1;
    }
    out
};

pub const BASES: [&str; 4] = ["girl", "boy", "woman", "man"];
pub const FACES: [&str; 22] = ["calm", "smile", "happy", "laugh", "grin", "wink", "smug", "relaxed", "angry", "sad", "surprised", "blink", "shy", "wince", "startled", "shock", "pout", "aa", "ih", "ou", "ee", "oh"];
/// What `show=` can leave on the page.
pub const SHOWS: [&str; 5] = ["all", "body", "bald", "head", "clothes"];

pub fn kind(name: &str) -> Option<&'static (&'static str, &'static [&'static str], &'static [&'static str])> {
    KINDS.iter().find(|k| k.0 == name)
}

/// The round low neck of a shirt without sleeves.
fn tank_neck() -> Neckline { Neckline(vec![[0.0, 0.898], [0.20, 0.901], [0.38, 0.912], [0.48, 0.934], [0.53, 0.975]]) }

/// Suits that bring a skirt of their own.
fn skirted(cut: &str) -> bool { matches!(cut, "skirted" | "burkini" | "skirt_bottom" | "pleated" | "tiers" | "sarong") }

impl Part {
    /// Check a call. The word may be left out.
    pub fn new(name: &str, word: Option<String>, args: Vec<(String, Arg)>) -> Result<Self, String> {
        let (kind, words, keys) = kind(name).ok_or_else(|| format!("unknown part {name}"))?;
        if let Some(w) = &word {
            if !words.contains(&w.as_str()) && !OPEN.contains(kind) {
                return Err(if words.is_empty() { format!("{kind}() takes only keywords: {}", keys.join(", ")) } else { format!("\"{w}\" is not one of {}", words.join("|")) });
            }
        }
        if word.is_none() && matches!(*kind, "wear") {
            return Err(format!("{kind}() needs a name: {}", words.join("|")));
        }
        if let Some((k, _)) = args.iter().find(|(k, _)| !keys.contains(&k.as_str())) {
            return Err(format!("unknown keyword {k}= (valid: {})", keys.join(", ")));
        }
        Ok(Self { kind, word, args })
    }
}

/// Switches: true or false.
fn flags(part: &Part, slots: &mut [(&str, &mut bool)]) -> Result<(), String> {
    for (k, slot) in slots {
        match part.args.iter().find(|a| a.0 == *k).map(|a| &a.1) {
            None => {}
            Some(Arg::Flag(b)) => **slot = *b,
            Some(_) => return Err(format!("{k}= takes true or false")),
        }
    }
    Ok(())
}

fn number(key: &str, a: &Arg, low: f64, high: f64) -> Result<f64, String> {
    match a {
        Arg::Num(n) if (low..=high).contains(n) => Ok(*n),
        Arg::Num(n) => Err(format!("{key}={n} is outside {low}..{high}")),
        _ => Err(format!("{key}= takes a number from {low} to {high}")),
    }
}

fn color(key: &str, a: &Arg) -> Result<Rgb, String> {
    let bad = || format!("{key}= takes a colour such as \"#3f8fd6\" or (0.25, 0.56, 0.84)");
    match a {
        Arg::Color(c) if c.iter().all(|v| (0.0..=1.0).contains(v)) => Ok(*c),
        Arg::Text(t) => {
            let d = t.strip_prefix('#').ok_or_else(bad)?;
            let long = if d.len() == 3 { d.chars().flat_map(|c| [c, c]).collect() } else { d.to_string() };
            if long.len() != 6 {
                return Err(bad());
            }
            u32::from_str_radix(&long, 16).map(hex).map_err(|_| bad())
        }
        _ => Err(bad()),
    }
}

/// The way of a lock through the picture: place, and half its width there if it is known.
fn way(part: &Part) -> Result<Vec<[f64; 3]>, String> {
    match part.args.iter().find(|a| a.0 == "points").map(|a| &a.1) {
        Some(Arg::Points(p)) if (2..=64).contains(&p.len()) && p.iter().all(|p| p[0].abs() < 5.0 && p[1].abs() < 6.0 && (0.0..=0.5).contains(&p[2])) => Ok(p.clone()),
        _ => Err("points= takes 2 to 64 places (x, y) or (x, y, half width) from the root to the tip, in head heights from the chin".into()),
    }
}

/// A line in space, with half its width at each place where the caller gave one.
fn line(key: &str, part: &Part) -> Result<Vec<[f64; 4]>, String> {
    let bad = || format!("{key}= takes 2 to 64 places (x, y, z) or (x, y, z, half width) from the root to the tip, in head heights: x to the character's left, y up from the chin, z to the front");
    let rows: Vec<[f64; 4]> = match part.args.iter().find(|a| a.0 == key).map(|a| &a.1) {
        Some(Arg::Points(p)) => p.iter().map(|p| [p[0], p[1], p[2], 0.0]).collect(),
        Some(Arg::Path(p)) => p.clone(),
        Some(Arg::Text(t)) => t
            .split_whitespace()
            .map(|r| {
                let mut out = [0.0; 4];
                let n: Vec<f64> = r.split(',').map(|n| n.parse().map_err(|_| bad())).collect::<Result<_, String>>()?;
                if !(3..=4).contains(&n.len()) {
                    return Err(bad());
                }
                out[..n.len()].copy_from_slice(&n);
                Ok(out)
            })
            .collect::<Result<_, String>>()?,
        _ => return Err(bad()),
    };
    if !(2..=64).contains(&rows.len()) || rows.iter().any(|p| p[..3].iter().any(|c| c.abs() >= 8.0 || !c.is_finite()) || !(0.0..=0.5).contains(&p[3])) {
        return Err(bad());
    }
    if free::long(&rows) < 0.01 {
        return Err(format!("{key}= all lie in one place: a lock needs a root and a tip"));
    }
    Ok(rows)
}

/// The measures of a lock made by hand.
fn form(part: &Part, f: &mut Form) -> Result<(), String> {
    let get = |k: &str| part.args.iter().find(|a| a.0 == k).map(|a| &a.1);
    let mut layer = f.layer as f64;
    numbers(part, &mut [
        ("width", &mut f.width, 0.003, 0.4),
        ("thick", &mut f.thick, 0.02, 1.5),
        ("twist", &mut f.twist, -1440.0, 1440.0),
        ("root", &mut f.root, 0.0, 1.5),
        ("taper", &mut f.taper, 0.0, 0.98),
        ("end", &mut f.end, 0.0, 1.5),
        ("wave", &mut f.wave, 0.0, 3.0),
        ("curls", &mut f.curls, 0.0, 2.0),
        ("fine", &mut f.fine, 0.3, 2.0),
        ("layer", &mut layer, 0.0, 2.0),
    ])?;
    f.layer = layer.round() as usize;
    if let Some(a) = get("section") {
        f.section = word("section", a, &SECTIONS)?;
    }
    if let Some(a) = get("color") {
        f.color = Some(color("color", a)?);
    }
    if let Some(a) = get("tips") {
        f.tips = Some(color("tips", a)?);
    }
    Ok(())
}

/// Places in a picture, `(u, v)` with how hard the pen was pressed, as rows or as text.
fn track(part: &Part, most: usize) -> Result<Vec<[f64; 3]>, String> {
    let bad = || format!("points= takes 1 to {most} places (u, v) or (u, v, pressure) in the picture of the piece, all from 0 to 1");
    let rows: Vec<[f64; 3]> = match part.args.iter().find(|a| a.0 == "points").map(|a| &a.1) {
        Some(Arg::Points(p)) => p.clone(),
        Some(Arg::Text(t)) => t
            .split_whitespace()
            .map(|r| {
                let mut out = [0.0; 3];
                let mut n = 0;
                for x in r.split(',') {
                    *out.get_mut(n).ok_or_else(bad)? = x.parse().map_err(|_| bad())?;
                    n += 1;
                }
                if n < 2 { Err(bad()) } else { Ok(out) }
            })
            .collect::<Result<_, String>>()?,
        _ => return Err(bad()),
    };
    if !(1..=most).contains(&rows.len()) || rows.iter().any(|p| p.iter().any(|c| !(0.0..=1.0).contains(c))) {
        return Err(bad());
    }
    Ok(rows)
}

/// One place `(u, v)`.
fn spot(a: Option<&Arg>) -> Result<Option<[f64; 2]>, String> {
    match a {
        None => Ok(None),
        Some(Arg::Points(p)) if p.len() == 1 && p[0].iter().all(|c| (0.0..=1.0).contains(c)) => Ok(Some([p[0][0], p[0][1]])),
        Some(_) => Err("at= takes a place (u, v) in the picture of the piece, both from 0 to 1".into()),
    }
}

/// Places in space where a piece is painted, on the figure at rest.
fn near(a: Option<&Arg>, most: usize) -> Result<Vec<Vec3>, String> {
    match a {
        None => Ok(Vec::new()),
        Some(Arg::Points(p)) if (1..=most).contains(&p.len()) && p.iter().flatten().all(|c| c.abs() <= 20.0) => Ok(p.iter().map(|p| Vec3::new(p[0], p[2], -p[1])).collect()),
        Some(_) => Err("near= takes a place (x, y, z) in metres on the figure at rest, arms straight out: x to its left, -y in front of it, z up from the floor".into()),
    }
}

/// Most layers, and most strokes on all of them together.
const MOST_LAYERS: usize = 64;
const MOST_OPS: usize = 5000;

/// Most locks drawn by hand and most groups of locks.
const MOST_FREE: usize = 600;
const MOST_COMBS: usize = 40;

fn word<T: Copy>(key: &str, a: &Arg, names: &[(&str, T)]) -> Result<T, String> {
    let list = || names.iter().map(|n| n.0).collect::<Vec<_>>().join("|");
    match a {
        Arg::Text(t) => names.iter().find(|n| n.0 == t.as_str()).map(|n| n.1).ok_or_else(|| format!("{key}=\"{t}\" is not one of {}", list())),
        _ => Err(format!("{key}= takes one of {}", list())),
    }
}

/// Set the numbers a part names, each within its limits.
fn numbers(part: &Part, slots: &mut [(&str, &mut f64, f64, f64)]) -> Result<(), String> {
    for (k, a) in &part.args {
        if let Some((_, slot, low, high)) = slots.iter_mut().find(|s| s.0 == k) {
            **slot = number(k, a, *low, *high)?;
        }
    }
    Ok(())
}

/// The character a name stands for, before any part changes it.
pub fn base(name: &str) -> Result<Character, String> {
    let mut c = Character::default();
    let (s, f, h, o) = (&mut c.shape, &mut c.face, &mut c.hair, &mut c.outfit);
    match name {
        "girl" => {}
        "woman" => {
            (s.height, s.heads, s.bust, s.glutes, s.waist, s.hips, s.adult) = (1.66, 7.1, 1.8, 1.0, 1.0, 1.0, true);
            (f.eye_height, f.chin, f.point, f.blush) = (0.93, 1.03, 0.35, 0.15);
            (o.top, o.neck) = (Top::Shirt, Neck::None);
        }
        "boy" | "man" => {
            let man = name == "man";
            (s.height, s.heads, s.male) = if man { (1.80, 7.3, 1.0) } else { (1.70, 6.8, 0.75) };
            (s.bust, s.waist, s.hips, s.adult) = (0.0, 1.0, 1.0, man);
            (s.glutes, s.muscle) = if man { (0.55, 1.0) } else { (0.40, 0.45) };
            // A boy has something of both heads.
            (f.kin, f.blush) = if man { (1.0, 0.0) } else { (0.82, 0.08) };
            (f.eye_height, f.chin) = if man { (1.0, 1.0) } else { (1.06, 0.95) };
            (h.color, h.tips, f.brow, f.lash) = (hex(0x3b3b45), hex(0x54545f), hex(0x35303a), hex(0x2a2228));
            (h.bangs, h.back, h.sides, h.spiky, h.volume, h.layers) = (Bangs::Swept, 0.42, 0.30, 0.30, 0.55, 0.85);
            (o.top, o.neck, o.bottom, o.bottom_color) = (Top::Shirt, Neck::None, Bottom::Pants, hex(0x39435c));
            (o.shoes, o.shoe_color, o.socks, o.sock_color) = (Shoes::Sneakers, hex(0xb8443c), 0.10, hex(0xfafafa));
        }
        _ => return Err(format!("\"{name}\" is not one of {}", BASES.join("|"))),
    }
    c.face = c.face.at_home();
    Ok(c)
}

impl Character {
    /// Change what the part names and nothing else.
    pub fn apply(&mut self, part: &Part) -> Result<(), String> {
        let get = |k: &str| part.args.iter().find(|a| a.0 == k).map(|a| &a.1);
        let paint = |k: &str, slot: &mut Rgb| -> Result<(), String> {
            if let Some(a) = get(k) {
                *slot = color(k, a)?;
            }
            Ok(())
        };
        let name = part.word.as_deref();
        if name == Some("none") && !part.args.is_empty() && matches!(part.kind, "layer" | "tone" | "toon" | "expression" | "joint") {
            return Err(format!("{}(\"none\") takes away what was said before; it has no measures", part.kind));
        }
        let (s, f, h) = (&mut self.shape, &mut self.face, &mut self.hair);
        match part.kind {
            "body" => {
                if let Some(b) = name.and_then(|n| BUILDS.iter().find(|b| b.name == n)) {
                    let woman = s.male < 0.5;
                    if b.name == "curvy" && !(s.adult && woman) {
                        return Err("\"curvy\" is for the base \"woman\"; others take slim|athletic|muscular|stout|petite".into());
                    }
                    let slots = [&mut s.height, &mut s.heads, &mut s.shoulders, &mut s.chest, &mut s.waist, &mut s.hips, &mut s.arm_width, &mut s.leg_width, &mut s.neck];
                    slots.into_iter().zip(b.by[usize::from(!woman)]).for_each(|(slot, k)| *slot *= k);
                    // Of a teenager only the frame changes.
                    if s.adult && woman {
                        (s.bust, s.glutes) = (s.bust * b.full[0], s.glutes * b.full[1]);
                    }
                    s.muscle = (s.muscle + b.muscle * if s.adult { 1.0 } else { 0.6 }).clamp(0.0, 2.0);
                }
                numbers(part, &mut [
                    ("height", &mut s.height, 0.3, 2.5),
                    ("heads", &mut s.heads, 5.0, 8.5),
                    ("legs", &mut s.legs, 0.6, 1.25),
                    ("shoulders", &mut s.shoulders, 0.7, 1.4),
                    ("chest", &mut s.chest, 0.8, 1.3),
                    ("bust", &mut s.bust, 0.0, 3.0),
                    ("glutes", &mut s.glutes, 0.0, 3.0),
                    ("muscle", &mut s.muscle, 0.0, 2.0),
                    ("waist", &mut s.waist, 0.7, 1.5),
                    ("hips", &mut s.hips, 0.8, 1.3),
                    ("arms", &mut s.arms, 0.7, 1.3),
                    ("arm_width", &mut s.arm_width, 0.6, 1.8),
                    ("leg_width", &mut s.leg_width, 0.6, 1.6),
                    ("hands", &mut s.hands, 0.6, 1.6),
                    ("feet", &mut s.feet, 0.6, 1.6),
                    ("neck", &mut s.neck, 0.7, 1.5),
                    ("sway", &mut s.sway, 0.0, 1.5),
                    ("male", &mut s.male, 0.0, 1.0),
                ])?;
                paint("skin", &mut f.skin)?;
                if get("nails").is_some() {
                    paint("nails", self.nails.get_or_insert(hex(0xd8344a)))?;
                }
                paint("under", &mut self.outfit.under)
            }
            "tan_lines" => {
                if name == Some("none") {
                    self.tan = None;
                    return Ok(());
                }
                if !crate::body::Figure::new(s.settled()).whole() {
                    return Err("tan lines are for the bases \"woman\" and \"man\" with grown-up measures".into());
                }
                paint("color", self.tan.get_or_insert(mix3(f.skin, [1.0, 0.95, 0.88], 0.62)))
            }
            "head" => {
                if let Some(l) = name.and_then(looks::named) {
                    if LOOKS[l].young && s.adult {
                        return Err(format!("\"{}\" is the face of a child: it is for the bases \"girl\" and \"boy\"", LOOKS[l].name));
                    }
                    (f.look, f.much) = (l, 1.0);
                    let man = s.male > 0.5;
                    for (kind, word, keys, lips) in LOOKS[l].with {
                        let paint = lips.filter(|_| !man).map(|c| ("lips".to_string(), Arg::Text(c.into())));
                        let args = keys.iter().map(|(k, v)| ((*k).to_string(), Arg::Num(*v))).chain(paint).collect();
                        self.apply(&Part::new(kind, (!word.is_empty()).then(|| (*word).into()), args)?)?;
                    }
                }
                let f = &mut self.face;
                numbers(part, &mut [
                ("much", &mut f.much, 0.0, looks::MOST),
                ("width", &mut f.width, 0.8, 1.2),
                ("depth", &mut f.depth, 0.8, 1.2),
                ("crown", &mut f.crown, 0.8, 1.25),
                ("cheeks", &mut f.cheeks, 0.85, 1.2),
                ("jaw", &mut f.jaw, 0.8, 1.25),
                ("chin", &mut f.chin, 0.6, 1.5),
                ("point", &mut f.point, 0.0, 1.0),
                ("tip", &mut f.tip, 0.0, 1.0),
                ("ears", &mut f.ears, 0.5, 1.6),
                ("elf", &mut f.elf, 0.0, 1.5),
                ("blush", &mut f.blush, 0.0, 1.0),
                ("hatch", &mut f.hatch, 0.0, 1.0),
            ])
            }
            "eyes" => {
                if let Some(s) = name.and_then(|w| eyes::SHAPES.iter().find(|s| s.name == w)) {
                    (f.eye_width, f.eye_height, f.eye_tilt, f.lid) = (s.width, s.height, s.tilt, s.lid);
                    (f.lash_size, f.flick, f.iris_size, f.cut) = (s.lash, s.flick, s.iris, s.cut);
                    (f.ink, f.lash_cut, f.fold, f.shadow) = (lashes::ink(s.ink), [1.0; 4], s.fold, (s.shadow > 0).then(|| hex(s.shadow)));
                    (f.home.eye, f.home.cut) = ([s.width, s.height, s.tilt, s.lid, s.lash, s.flick, s.iris], s.cut);
                }
                numbers(part, &mut [
                    ("width", &mut f.eye_width, 0.6, 1.5),
                    ("height", &mut f.eye_height, 0.5, 1.9),
                    ("gap", &mut f.eye_gap, 0.8, 1.25),
                    ("y", &mut f.eye_y, -6.0, 6.0),
                    ("tilt", &mut f.eye_tilt, -15.0, 15.0),
                    ("lid", &mut f.lid, 0.0, 0.7),
                    ("peak", &mut f.cut.peak, -1.0, 1.0),
                    ("top", &mut f.cut.top, -1.0, 1.0),
                    ("bottom", &mut f.cut.bottom, -1.0, 1.0),
                    ("inner", &mut f.cut.inner, -0.6, 0.6),
                    ("outer", &mut f.cut.outer, -0.6, 0.6),
                    ("iris", &mut f.iris_size, 0.6, 1.3),
                    ("pupil", &mut f.pupil, 0.3, 1.8),
                    ("shine", &mut f.shine, 0.0, 1.8),
                    ("lash", &mut f.lash_size, 0.3, 1.8),
                    ("flick", &mut f.flick, -0.6, 0.8),
                    ("fold", &mut f.fold, 0.0, 2.0),
                ])?;
                if let Some(a) = get("shadow") {
                    f.shadow = if *a == Arg::Text("none".into()) { None } else { Some(color("shadow", a)?) };
                }
                if let Some(a) = get("color") {
                    // One colour: light and dark follow from it.
                    (f.gaze.main, f.gaze.second, f.gaze.night) = (color("color", a)?, None, None);
                }
                paint("lash_color", &mut f.lash)
            }
            "lashes" => {
                if let Some(w) = name {
                    (f.ink, f.lash_cut) = (lashes::ink(w), [1.0; 4]);
                }
                let [band, wing, long, lower] = &mut f.lash_cut;
                numbers(part, &mut [
                    ("size", &mut f.lash_size, 0.3, 1.8),
                    ("flick", &mut f.flick, -0.6, 0.8),
                    ("band", band, 0.3, 2.0),
                    ("wing", wing, 0.0, 2.0),
                    ("long", long, 0.0, 2.0),
                    ("lower", lower, 0.0, 2.0),
                ])?;
                paint("color", &mut f.lash)
            }
            "iris" => {
                let g = &mut f.gaze;
                if let Some(p) = name.and_then(Gaze::palette) {
                    *g = Gaze { pupil: g.pupil, light: g.light, left: g.left, ..p };
                }
                if let Some(a) = get("color") {
                    (g.main, g.second, g.night) = (color("color", a)?, None, None);
                }
                if let Some(a) = get("second") {
                    g.second = Some(color("second", a)?);
                }
                if let Some(a) = get("night") {
                    g.night = Some(color("night", a)?);
                }
                if let Some(a) = get("left") {
                    // A colour, or the name of one.
                    g.left = Some(match a {
                        Arg::Text(t) if Gaze::palette(t).is_some() => { let p = Gaze::palette(t).unwrap_or_default(); (p.main, p.second, p.night) }
                        a => (color("left", a)?, None, None),
                    });
                }
                if let Some(a) = get("style") {
                    g.style = word("style", a, &STYLES)?;
                }
                if let Some(a) = get("pupil") {
                    g.pupil = word("pupil", a, &PUPILS)?;
                }
                if let Some(a) = get("light") {
                    g.light = word("light", a, &LIGHTS)?;
                }
                Ok(())
            }
            "brows" => {
                if let Some((w, [size, y, tilt], [arch, peak, corner, length, inner, outer])) = name.and_then(|w| eyes::BROWS.iter().find(|b| b.0 == w)) {
                    let clean = eyes::BROWS[eyes::CLEAN..].iter().any(|b| b.0 == *w);
                    (f.brow_size, f.brow_y, f.brow_tilt) = (*size, *y, *tilt);
                    f.brow_cut = BrowCut { own: f64::from(u8::from(*w != "natural")), arch: *arch, peak: *peak, corner: *corner, length: *length, inner: *inner, outer: *outer, clean, slit: if *w == "slit" { 0.70 } else { 0.0 } };
                    (f.home.brow, f.home.line) = ([*size, *y, *tilt], f.brow_cut);
                }
                if get("arch").is_some() || get("peak").is_some() || get("corner").is_some() {
                    f.brow_cut.own = 1.0;
                }
                numbers(part, &mut [
                    ("size", &mut f.brow_size, 0.0, 3.0),
                    ("y", &mut f.brow_y, -9.0, 6.0),
                    ("tilt", &mut f.brow_tilt, -25.0, 25.0),
                    ("arch", &mut f.brow_cut.arch, -1.0, 2.0),
                    ("peak", &mut f.brow_cut.peak, 0.15, 0.9),
                    ("corner", &mut f.brow_cut.corner, 0.0, 1.0),
                    ("length", &mut f.brow_cut.length, 0.2, 1.4),
                    ("inner", &mut f.brow_cut.inner, 0.0, 2.0),
                    ("outer", &mut f.brow_cut.outer, 0.0, 2.0),
                    ("slit", &mut f.brow_cut.slit, 0.0, 0.9),
                ])?;
                paint("color", &mut f.brow)
            }
            "nose" => numbers(part, &mut [("size", &mut f.nose, 0.0, 1.8), ("y", &mut f.nose_y, -4.0, 4.0)]),
            "mouth" => {
                if let Some(a) = get("lips") {
                    f.lips = if *a == Arg::Text("none".into()) { None } else { Some(color("lips", a)?) };
                }
                numbers(part, &mut [("width", &mut f.mouth, 0.5, 1.8), ("y", &mut f.mouth_y, -4.0, 4.0), ("full", &mut f.full, 0.4, 2.0)])
            }
            "mark" => {
                let all = &mut self.marks;
                if name == Some("none") {
                    all.clear();
                    return part.args.first().map_or(Ok(()), |a| Err(format!("mark(\"none\") takes no {}=", a.0)));
                }
                if all.len() >= 80 {
                    return Err("at most 80 marks".into());
                }
                let mut m = Mark::new(name.and_then(|n| marks::WORDS.iter().find(|w| w.0 == n)).map_or("", |w| w.0));
                match get("points") {
                    None if name.is_none() => return Err(format!("mark() needs a name ({}) or points=", MARK_NAMES.join("|"))),
                    None => {}
                    Some(_) if name.is_some() => return Err("points= is for a mark without a name".into()),
                    Some(Arg::Points(p)) if (3..=160).contains(&p.len()) && p.iter().all(|p| p[0].abs() <= 0.5 && (-0.1..=1.0).contains(&p[1])) => m.outline = p.iter().map(|p| [p[0], p[1]]).collect(),
                    Some(_) => return Err("points= takes 3 to 160 places (x, y) on the face, in head heights from the chin".into()),
                }
                let mut at = [0.0; 3];
                numbers(part, &mut [("x", &mut at[0], -0.4, 0.4), ("size", &mut m.size, 0.2, 4.0)])?;
                numbers(part, &mut [("y", &mut at[1], 0.0, 0.8)])?;
                numbers(part, &mut [("turn", &mut at[2], -180.0, 180.0)])?;
                m.at = [get("x").map(|_| at[0]), get("y").map(|_| at[1])];
                m.turn = get("turn").map(|_| at[2]);
                if get("both").is_some() {
                    let mut both = false;
                    flags(part, &mut [("both", &mut both)])?;
                    m.both = Some(both);
                }
                if let Some(a) = get("color") {
                    m.color = Some(color("color", a)?);
                }
                all.push(m);
                Ok(())
            }
            "hair" => {
                if let Some(w) = name {
                    (h.spiky, h.wave, h.curl, h.volume, h.tails, h.tail_y) = (0.0, 0.0, 1.0, 0.35, Tails::None, 0.0);
                    (h.layers, h.blunt, h.part, h.curls, h.braided, h.cut) = (0.25, 0.0, 0.0, 0.0, false, Cut::Natural);
                    (h.wrapped, h.knotted, h.fillet, h.pearls, h.plait_width, h.bang_length) = (false, false, false, false, 1.0, 1.0);
                    h.plaits.clear();
                    (h.bangs, h.back, h.sides) = match w {
                        "bob" => (Bangs::Straight, 0.66, 0.66),
                        "short" => (Bangs::Swept, 0.42, 0.30),
                        "long" => (Bangs::Swept, 2.0, 1.0),
                        "hime" => (Bangs::Straight, 2.5, 0.62),
                        "wavy" => (Bangs::Swept, 1.7, 1.1),
                        "spiky" => (Bangs::Spiky, 0.45, 0.30),
                        "messy" => (Bangs::Spiky, 0.58, 0.46),
                        "ponytail" => (Bangs::Parted, 0.66, 0.66),
                        "twin_tails" => (Bangs::Swept, 0.66, 0.72),
                        "braid" => (Bangs::Parted, 0.66, 0.72),
                        "half_up" => (Bangs::Straight, 1.9, 0.95),
                        "wolf" => (Bangs::Parted, 1.02, 0.72),
                        "curly" => (Bangs::Swept, 0.86, 0.74),
                        "undercut" => (Bangs::Swept, 0.42, 0.30),
                        "slick" => (Bangs::None, 0.50, 0.30),
                        "crown_braid" => (Bangs::Parted, 0.66, 0.50),
                        "braided_bun" => (Bangs::Parted, 0.66, 0.60),
                        "valkyrie" => (Bangs::Parted, 0.66, 0.90),
                        "maiden" => (Bangs::Parted, 2.3, 1.20),
                        "princess" => (Bangs::Swept, 2.2, 1.05),
                        "florentine" => (Bangs::Parted, 1.5, 0.95),
                        "squire" => (Bangs::Parted, 0.92, 0.84),
                        "page" => (Bangs::Straight, 0.64, 0.62),
                        "shieldmaiden" => (Bangs::None, 1.7, 0.0),
                        "tonsure" | "bowl" | "norman" => (Bangs::None, 0.42, 0.30),
                        // The picture brings the front.
                        "drawn" => (Bangs::None, 0.66, 0.0),
                        // Only what lies close to the head: the rest is made by hand.
                        "bare" => (Bangs::None, 0.42, 0.0),
                        "temple_braids" | "ram_horns" | "long_braids" | "crespine" | "coazzone" | "loop_braids" | "viking" | "suebian" => (Bangs::None, 0.42, 0.0),
                        _ => (Bangs::Straight, 0.66, 0.66),
                    };
                    match w {
                        "bob" => (h.curl, h.layers, h.volume) = (1.7, 0.15, 0.55),
                        "short" => (h.spiky, h.volume, h.layers) = (0.30, 0.55, 0.85),
                        "long" => (h.layers, h.curl, h.wave, h.volume) = (0.55, 0.6, 0.40, 0.45),
                        "hime" => (h.blunt, h.layers) = (1.0, 0.0),
                        "wavy" => (h.wave, h.volume, h.layers, h.part) = (1.0, 0.75, 0.55, 6.0),
                        "spiky" => (h.spiky, h.volume, h.layers) = (1.0, 0.6, 0.90),
                        "messy" => (h.spiky, h.volume, h.layers, h.curl) = (0.55, 0.55, 0.95, -0.4),
                        "twin_tails" => (h.tails, h.tail_length, h.wave) = (Tails::Twin, 2.0, 0.35),
                        "low_twin" => (h.tails, h.tail_length, h.wave) = (Tails::LowTwin, 1.3, 0.25),
                        "ponytail" => (h.tails, h.tail_length, h.tail_width, h.wave) = (Tails::Pony, 1.8, 1.2, 0.25),
                        "buns" => h.tails = Tails::Buns,
                        "braid" => (h.tails, h.braided, h.tail_length, h.tail_width) = (Tails::Low, true, 1.7, 1.15),
                        "twin_braids" => (h.tails, h.braided, h.tail_length, h.tail_width) = (Tails::LowTwin, true, 1.25, 0.85),
                        "half_up" => (h.tails, h.tail_length, h.tail_width, h.layers, h.curl, h.wave, h.volume) = (Tails::HalfUp, 1.05, 0.80, 0.45, 0.8, 0.25, 0.45),
                        "wolf" => (h.spiky, h.volume, h.layers, h.curl) = (0.52, 0.80, 1.0, -0.8),
                        "curly" => (h.curls, h.volume, h.layers, h.curl) = (1.0, 1.0, 0.75, 0.5),
                        "undercut" => (h.cut, h.volume, h.layers, h.spiky) = (Cut::Under, 0.65, 0.6, 0.20),
                        "slick" => (h.cut, h.volume, h.curl) = (Cut::Slick, 0.40, -0.5),
                        "crown_braid" => h.tails = Tails::Crown,
                        "maiden" => (h.plaits, h.fillet, h.wave, h.volume, h.layers) = (vec![Plait::Thin], true, 0.40, 0.45, 0.40),
                        "temple_braids" => (h.tails, h.tail_length, h.tail_width, h.fillet) = (Tails::Temples, 1.2, 1.0, true),
                        "ram_horns" => (h.tails, h.tail_width) = (Tails::Horns, 1.0),
                        "long_braids" => (h.tails, h.braided, h.wrapped, h.tail_length, h.tail_width) = (Tails::Front, true, true, 2.3, 0.90),
                        "crespine" => (h.tails, h.tail_width, h.fillet) = (Tails::Nets, 1.0, true),
                        "coazzone" => (h.tails, h.wrapped, h.tail_length, h.tail_width, h.fillet) = (Tails::Low, true, 1.95, 1.0, true),
                        "valkyrie" => (h.tails, h.knotted, h.tail_length, h.tail_width, h.wave) = (Tails::Pony, true, 2.1, 1.15, 0.45),
                        "shieldmaiden" => (h.cut, h.plaits, h.volume, h.wave, h.curl) = (Cut::Slick, vec![Plait::Rows], 0.55, 0.55, -0.3),
                        "braided_bun" => (h.tails, h.tail_width) = (Tails::Bun, 1.20),
                        "loop_braids" => (h.tails, h.tail_length, h.tail_width) = (Tails::Loops, 1.2, 1.0),
                        "princess" => (h.plaits, h.wave, h.volume, h.layers) = (vec![Plait::Band], 0.70, 0.55, 0.50),
                        "florentine" => (h.plaits, h.pearls, h.curls, h.volume, h.layers) = (vec![Plait::Thin], true, 0.45, 0.60, 0.60),
                        "tonsure" => (h.cut, h.volume) = (Cut::Tonsure, 0.45),
                        "page" => (h.blunt, h.curl, h.volume, h.layers) = (1.0, 2.0, 0.80, 0.0),
                        "bowl" => (h.cut, h.blunt, h.volume) = (Cut::Bowl, 0.85, 0.50),
                        "norman" => (h.cut, h.volume) = (Cut::Norman, 0.50),
                        "viking" => (h.cut, h.tails, h.braided, h.tail_length, h.tail_width, h.tail_y) = (Cut::Under, Tails::Pony, true, 1.5, 1.15, -0.06),
                        "suebian" => (h.tails, h.knotted, h.tail_length, h.tail_width) = (Tails::Side, true, 0.36, 0.95),
                        "squire" => (h.wave, h.curl, h.volume, h.layers) = (0.60, 1.8, 0.60, 0.35),
                        _ => {}
                    }
                }
                if let Some(w) = name {
                    h.dye.clear();
                    h.drawn = (w == "drawn").then(Drawn::default);
                    h.strands.clear();
                    h.free.clear();
                    h.combs.clear();
                    h.bounce.clear();
                    h.own = w != "bare";
                }
                flags(part, &mut [("own", &mut h.own)])?;
                if let Some(a) = get("color") {
                    h.color = color("color", a)?;
                    h.tips = mix3(h.color, [1.0, 0.95, 0.92], 0.18);
                    // Brows are darker than the hair, or fair people would have none.
                    f.brow = mix3(times(h.color, 0.66), [0.42, 0.30, 0.30], 0.35);
                    f.lash = mix3(times(h.color, 0.22), hex(0x3a2830), 0.75);
                }
                paint("tips", &mut h.tips)?;
                numbers(part, &mut [
                    ("shine", &mut h.shine, 0.0, 1.0),
                    ("volume", &mut h.volume, 0.0, 2.0),
                    ("spiky", &mut h.spiky, 0.0, 1.0),
                    ("layers", &mut h.layers, 0.0, 1.0),
                    ("blunt", &mut h.blunt, 0.0, 1.0),
                    ("part", &mut h.part, -30.0, 60.0),
                    ("curl", &mut h.curl, -2.0, 2.0),
                    ("wave", &mut h.wave, 0.0, 1.5),
                    ("curls", &mut h.curls, 0.0, 1.0),
                ])?;
                if let Some(a) = get("seed") {
                    h.seed = number("seed", a, 0.0, 1e6)? as i64;
                }
                paint("metal", &mut h.metal)?;
                flags(part, &mut [("ahoge", &mut h.ahoge), ("fillet", &mut h.fillet), ("pearls", &mut h.pearls)])?;
                let own = ["mass", "turn"].into_iter().find(|k| get(k).is_some());
                let Some(d) = &mut h.drawn else {
                    return own.map_or(Ok(()), |k| Err(format!("{k}= belongs to hair(\"drawn\")")));
                };
                match get("mass") {
                    None => {}
                    Some(Arg::Points(p)) if (2..=256).contains(&p.len()) && p.iter().all(|r| r[1] < r[2] && r.iter().all(|c| c.abs() < 6.0)) && p.windows(2).all(|w| w[0][0] < w[1][0]) => d.mass.clone_from(p),
                    Some(_) => return Err("mass= takes rows (y, left, right) from the lowest to the highest, left below right".into()),
                }
                numbers(part, &mut [("turn", &mut d.turn, -60.0, 60.0)])
            }
            "strand" => {
                let own = ["thick", "section", "twist", "root", "taper", "end", "wave", "curls", "fine", "color", "tips", "zone", "follow"];
                let other = ["lift", "behind", "depth"];
                if name == Some("free") {
                    if let Some(k) = other.iter().find(|k| get(k).is_some()) {
                        return Err(format!("{k}= belongs to locks after a picture, not to strand(\"free\")"));
                    }
                    if h.free.len() >= MOST_FREE {
                        return Err(format!("at most {MOST_FREE} free strands"));
                    }
                    let mut t = Tress { points: line("points", part)?, form: Form::default(), mirror: false, zone: None, follow: false };
                    form(part, &mut t.form)?;
                    flags(part, &mut [("mirror", &mut t.mirror), ("follow", &mut t.follow)])?;
                    if let Some(a) = get("zone") {
                        t.zone = word("zone", a, &ZONES)?;
                    }
                    h.free.push(t);
                    return if h.palette().len() > crate::character::DYED.len() { Err(format!("strands have at most {} colours of their own", crate::character::DYED.len())) } else { Ok(()) };
                }
                if let Some(k) = own.iter().find(|k| get(k).is_some()) {
                    return Err(format!("{k}= belongs to strand(\"free\")"));
                }
                if h.strands.len() >= 160 {
                    return Err("at most 160 strands".into());
                }
                let mut s = Strand { points: way(part)?, width: 0.05, lift: 0.014, layer: 1, mirror: false, behind: false, tail: None };
                let (mut layer, mut depth) = (1.0, -0.40);
                numbers(part, &mut [("width", &mut s.width, 0.004, 0.4), ("lift", &mut s.lift, -0.05, 0.3), ("layer", &mut layer, 0.0, 2.0), ("depth", &mut depth, -1.2, 0.6)])?;
                flags(part, &mut [("mirror", &mut s.mirror), ("behind", &mut s.behind)])?;
                s.layer = layer as usize;
                s.tail = (name == Some("tail")).then_some(depth);
                h.strands.push(s);
                Ok(())
            }
            "strands" => {
                if h.combs.len() >= MOST_COMBS {
                    return Err(format!("at most {MOST_COMBS} groups of strands"));
                }
                let mut c = Comb::new(name.ok_or_else(|| format!("strands() needs a place: {}", COMBS.join("|")))?);
                let (mut count, mut seed) = (c.count as f64, c.seed as f64);
                numbers(part, &mut [
                    ("from", &mut c.from, -360.0, 360.0),
                    ("to", &mut c.to, -360.0, 720.0),
                    ("count", &mut count, 1.0, 60.0),
                    ("start", &mut c.start, 0.0, 1.6),
                    ("length", &mut c.length, -0.42, 4.5),
                    ("uneven", &mut c.uneven, 0.0, 1.0),
                    ("sweep", &mut c.sweep, -120.0, 120.0),
                    ("spread", &mut c.spread, -90.0, 90.0),
                    ("lift", &mut c.lift, -0.02, 0.5),
                    ("full", &mut c.full, 0.0, 3.0),
                    ("curl", &mut c.curl, -3.0, 2.0),
                    ("seed", &mut seed, 0.0, 1e6),
                ])?;
                (c.count, c.seed) = (count.round() as usize, seed as i64);
                form(part, &mut c.form)?;
                flags(part, &mut [("mirror", &mut c.mirror)])?;
                h.combs.push(c);
                if h.palette().len() > crate::character::DYED.len() { Err(format!("strands have at most {} colours of their own", crate::character::DYED.len())) } else { Ok(()) }
            }
            "swing" => {
                let zone = name.and_then(|n| ZONES.iter().find(|z| z.0 == n)).and_then(|z| z.1);
                let given = |k: &str, low: f64, high: f64| get(k).map(|a| number(k, a, low, high)).transpose();
                let b = Bounce { zone, stiff: given("stiff", 0.0, 8.0)?, drag: given("drag", 0.0, 1.0)?, gravity: given("gravity", 0.0, 2.0)?, limit: given("limit", 0.0, 180.0)?, bones: given("bones", 1.0, 16.0)?.map(|n| n.round() as usize), fixed: given("fixed", 0.0, 0.95)?, room: given("room", 0.0, 4.0)? };
                h.bounce.push(b);
                Ok(())
            }
            "dye" => {
                if name.is_some() {
                    h.dye.clear();
                    return part.args.first().map_or(Ok(()), |a| Err(format!("dye(\"none\") takes no {}=", a.0)));
                }
                if h.dye.len() >= 12 {
                    return Err("at most 12 dyes".into());
                }
                let (Some(y), Some(c)) = (get("y"), get("color")) else {
                    return Err("dye() takes y= (height over the chin in head heights, 0.6 the middle of the head) and color=".into());
                };
                h.dye.push((number("y", y, -4.0, 1.1)?, color("color", c)?));
                h.dye.sort_by(|a, b| b.0.total_cmp(&a.0));
                Ok(())
            }
            "bangs" => {
                if let Some(w) = name {
                    h.bangs = match w {
                        "straight" => Bangs::Straight,
                        "swept" => Bangs::Swept,
                        "parted" => Bangs::Parted,
                        "spiky" => Bangs::Spiky,
                        _ => Bangs::None,
                    };
                }
                numbers(part, &mut [("length", &mut h.bang_length, 0.0, 4.0), ("width", &mut h.bang_width, 0.4, 2.0), ("sweep", &mut h.bang_sweep, -30.0, 30.0)])
            }
            "sidelocks" => numbers(part, &mut [("length", &mut h.sides, 0.1, 3.5), ("width", &mut h.side_width, 0.0, 2.5)]),
            "hairback" => numbers(part, &mut [("length", &mut h.back, 0.3, 4.5), ("width", &mut h.back_width, 0.5, 2.0)]),
            "tails" => {
                if let Some(w) = name {
                    h.tails = match w {
                        "none" => Tails::None,
                        "twin" => Tails::Twin,
                        "low_twin" => Tails::LowTwin,
                        "pony" => Tails::Pony,
                        "low" => Tails::Low,
                        "half_up" => Tails::HalfUp,
                        "front" => Tails::Front,
                        "side" => Tails::Side,
                        "bun" => Tails::Bun,
                        "horns" => Tails::Horns,
                        "nets" => Tails::Nets,
                        "temples" => Tails::Temples,
                        "loops" => Tails::Loops,
                        "crown" => Tails::Crown,
                        _ => Tails::Buns,
                    };
                }
                flags(part, &mut [("braided", &mut h.braided), ("wrapped", &mut h.wrapped), ("knotted", &mut h.knotted), ("mirror", &mut h.mirrored)])?;
                if let Some(a) = get("tie") {
                    h.tie = Some(color("tie", a)?);
                }
                numbers(part, &mut [("length", &mut h.tail_length, 0.4, 4.5), ("width", &mut h.tail_width, 0.4, 2.5), ("y", &mut h.tail_y, -0.5, 0.2), ("back", &mut h.tail_back, 0.0, 1.0)])
            }
            "braids" => {
                if let Some(w) = name {
                    h.plaits = match w {
                        "band" => vec![Plait::Band],
                        "thin" => vec![Plait::Thin],
                        "rows" => vec![Plait::Rows],
                        "crown" => vec![Plait::Crown],
                        _ => vec![],
                    };
                }
                numbers(part, &mut [("width", &mut h.plait_width, 0.5, 1.6)])
            }
            "lock" => {
                let mut x = Extra { angle: 0.0, length: 0.3, width: 0.05, sweep: 0.0, lift: 0.0, curl: 1.0 };
                numbers(part, &mut [
                    ("angle", &mut x.angle, -360.0, 360.0),
                    ("length", &mut x.length, 0.05, 4.5),
                    ("width", &mut x.width, 0.005, 0.25),
                    ("sweep", &mut x.sweep, -90.0, 90.0),
                    ("lift", &mut x.lift, -0.02, 0.3),
                    ("curl", &mut x.curl, -4.0, 4.0),
                ])?;
                if h.extra.len() >= 64 {
                    return Err("at most 64 extra locks".into());
                }
                h.extra.push(x);
                Ok(())
            }
            "print" => {
                let on = match name {
                    Some("sleeves") => On::Sleeves,
                    Some("bottom") => On::Bottom,
                    _ => On::Top,
                };
                let points = match get("points") {
                    Some(Arg::Points(p)) if (3..=256).contains(&p.len()) && p.iter().all(|p| p[0].abs() <= 400.0 && p[1].abs() <= 400.0) => p.iter().map(|p| [p[0], p[1]]).collect(),
                    _ => return Err("points= takes 3 to 256 places: (degrees around, height 0..1) on top and bottom, (0 shoulder..1 wrist, degrees around) on sleeves".into()),
                };
                let o = &mut self.outfit;
                if o.prints.len() >= 300 {
                    return Err("at most 300 prints".into());
                }
                let mut c = o.trim;
                paint("color", &mut c)?;
                o.prints.push(Print { on, outline: points, color: c });
                Ok(())
            }
            "wear" => {
                let (own, rest): (Vec<_>, Vec<_>) = part.args.iter().cloned().partition(|a| matches!(a.0.as_str(), "move" | "turn" | "bone"));
                let name = name.unwrap_or_default();
                let older = OLDER.contains(&name);
                let rest = if older { rest.into_iter().filter(|a| a.0 != "size").collect() } else { rest };
                if !own.is_empty() || (older && get("size").is_some()) {
                    let Some(name) = THINGS.iter().map(|t| t.0).chain(OLDER).find(|n| *n == name && *n != "gloves") else {
                        return Err(format!("\"{name}\" cannot be moved: move=, turn= and bone= are for {}", THINGS.iter().map(|t| t.0).chain(OLDER).filter(|n| *n != "gloves").collect::<Vec<_>>().join(", ")));
                    };
                    let i = self.places.iter().position(|p| p.0 == name).unwrap_or_else(|| { self.places.push((name, Place::default())); self.places.len() - 1 });
                    let p = &mut self.places[i].1;
                    if older {
                        numbers(part, &mut [("size", &mut p.size, 0.2, 5.0)])?;
                    }
                    for (k, a) in &own {
                        match (k.as_str(), a) {
                            ("move", Arg::Points(q)) if q.len() == 1 && q[0].iter().all(|c| c.abs() <= 3.0) => p.shift = Vec3::new(q[0][0], q[0][2], -q[0][1]),
                            ("move", _) => return Err("move= takes (x, y, z) in metres, up to 3: x to the character's left, -y to the front, z up".into()),
                            ("turn", Arg::Points(q)) if q.len() == 1 && q[0].iter().all(|c| c.abs() <= 360.0) => p.turn = [q[0][0], q[0][2], -q[0][1]],
                            ("turn", _) => return Err("turn= takes degrees about (x, y, z)".into()),
                            (_, Arg::Text(b)) => p.bone = (b != "usual").then(|| b.clone()),
                            _ => return Err("bone= takes the name of a bone, such as \"head\" or \"leftHand\"".into()),
                        }
                    }
                }
                self.dress(name, &Part { args: rest, ..part.clone() })
            }
            "file" => {
                self.file.apply(part)?;
                self.hair.detail = self.file.hair;
                if let Some(n) = self.file.bones {
                    self.hair.most_joints = n;
                }
                Ok(())
            }
            "expression" => {
                let on = name.ok_or("expression() needs its name: one of those there are, to change it, or a new one")?;
                if on == "none" {
                    self.faces.clear();
                    return Ok(());
                }
                let on = crate::faces::kept(on)?;
                let i = self.faces.iter().position(|f| f.0 == on).unwrap_or_else(|| {
                    let from = crate::faces::NAMED.iter().find(|n| n.0 == on).map_or(crate::head::Expression::CALM, |n| n.1);
                    self.faces.push((on, from));
                    self.faces.len() - 1
                });
                let x = &mut self.faces[i].1;
                let l = &mut x.lips;
                let (mut wide, mut aside, mut cheek, mut sneer) = (l.out[0] / 0.012, l.aside / 0.015, x.cheek[0], x.sneer[0]);
                numbers(part, &mut [
                    ("eyes", &mut x.eyes, 0.0, 1.5),
                    ("joy", &mut x.joy, 0.0, 1.0),
                    ("mouth", &mut x.mouth, 0.0, 1.3),
                    ("round", &mut x.round, 0.0, 1.0),
                    ("smile", &mut x.smile, -1.6, 1.8),
                    ("brow", &mut x.brow, -1.2, 2.2),
                    ("slant", &mut x.brow_slant, -1.6, 1.4),
                    ("wink", &mut x.wink, -1.0, 1.0),
                    ("squint", &mut x.squint, 0.0, 1.0),
                    ("puff", &mut x.puff, 0.0, 1.0),
                    ("iris", &mut x.iris, 0.4, 1.3),
                    ("wave", &mut x.wave, 0.0, 1.0),
                    ("wide", &mut wide, -0.6, 1.2),
                    ("narrow", &mut l.narrow, 0.0, 0.5),
                    ("aside", &mut aside, -1.0, 1.0),
                    ("teeth", &mut l.teeth, 0.0, 1.0),
                    ("tongue", &mut l.tongue, 0.0, 1.0),
                    ("cheek", &mut cheek, 0.0, 1.0),
                    ("sneer", &mut sneer, 0.0, 1.0),
                ])?;
                if get("wide").is_some() { l.out = [0.012 * wide; 2] }
                if get("aside").is_some() { l.aside = 0.015 * aside }
                if get("cheek").is_some() { x.cheek = [cheek; 2] }
                if get("sneer").is_some() { x.sneer = [sneer; 2] }
                Ok(())
            }
            "joint" => {
                let bone = name.ok_or("joint() needs the name of a bone, such as \"leftUpperArm\" or \"head\"")?;
                if bone == "none" {
                    self.joints.clear();
                    self.grips.clear();
                    return Ok(());
                }
                let i = self.joints.iter().position(|j| j.0 == bone).unwrap_or_else(|| { self.joints.push((bone.into(), [0.0; 3])); self.joints.len() - 1 });
                let [x, y, z] = &mut self.joints[i].1;
                numbers(part, &mut [("x", x, -360.0, 360.0), ("y", y, -360.0, 360.0), ("z", z, -360.0, 360.0)])
            }
            "reach" => {
                let grip = name.ok_or_else(|| format!("reach() needs what is taken: {}", crate::reach::GRIPS.join("|")))?;
                let Some(Arg::Points(p)) = get("at") else { return Err("reach() needs at=(x, y, z), the place in metres: x to the character's left, -y in front of it, z up from the floor".into()) };
                if p.len() != 1 || p[0].iter().any(|c| c.abs() > 20.0) {
                    return Err("at= takes one place within 20 metres".into());
                }
                self.grips.retain(|g| g.0 != grip);
                self.grips.push((grip.into(), Vec3::new(p[0][0], p[0][2], -p[0][1])));
                Ok(())
            }
            "photo" => {
                let o = &mut self.photo;
                match get("background") {
                    None => {}
                    Some(Arg::Text(t)) => (o.behind, o.own_wall) = (crate::photo::Photo::backdrop(t)?, false),
                    Some(a) => { let c = color("background", a)?; (o.behind, o.own_wall) = (Some([c, c]), false) }
                }
                match get("look") {
                    None => {}
                    Some(Arg::Text(t)) if t == "flat" || t == "studio" || t == "tension" => (o.flat, o.tension) = (t == "flat", t == "tension"),
                    Some(_) => return Err("look= takes \"studio\", with shadows and skin that light goes into, \"flat\", two plain tones, or \"tension\", how tightly clothes are held".into()),
                }
                if let Some(a) = get("floor") {
                    let Arg::Flag(on) = a else { return Err("floor= takes true or false".into()) };
                    o.floor = *on;
                }
                match get("light") {
                    None => {}
                    Some(Arg::Points(p)) if p.len() == 1 && p[0][0].abs() <= 180.0 && p[0][1].abs() <= 90.0 => o.light = Some([p[0][0], p[0][1]]),
                    Some(Arg::Text(t)) => match crate::light::MOODS.iter().position(|m| m.name == t) {
                        Some(k) => (o.mood, o.light) = (k, None),
                        None => return Err(format!("light=\"{t}\" is not one of {}, nor (degrees to the viewer's right, degrees up)", crate::light::MOODS.map(|m| m.name).join("|"))),
                    },
                    Some(_) => return Err("light= takes the name of a light such as \"sunset\", or (degrees to the viewer's right, degrees up)".into()),
                }
                numbers(part, &mut [("shadow", &mut o.shadow, 0.0, 1.5), ("soft", &mut o.soft, 0.2, 4.0), ("skin", &mut o.skin, 0.0, 3.0), ("shine", &mut o.shine, 0.0, 3.0), ("rim", &mut o.rim, 0.0, 3.0), ("occlusion", &mut o.occlusion, 0.0, 1.5), ("relief", &mut o.relief, 0.0, 3.0), ("strength", &mut o.strength, 0.0, 3.0), ("fill", &mut o.fill, 0.0, 3.0), ("bloom", &mut o.bloom, 0.0, 3.0), ("bloom_from", &mut o.bloom_from, 0.0, 1.0), ("lens", &mut o.lens, 0.0, 100.0)])?;
                paint("light_color", &mut o.light_color)?;
                paint("bloom_color", &mut o.bloom_color)
            }
            "drape" => {
                let d = &mut self.drape;
                match name {
                    None => d.on = true,
                    Some("none") => d.on = false,
                    Some(n) => (d.on, d.fine_always) = (true, match n { "fine" => Some(true), "quick" => Some(false), _ => None }),
                }
                match get("wind") {
                    None => {}
                    // Told in the scene, in metres a second and second.
                    Some(Arg::Points(p)) if p.len() == 1 && p[0].iter().all(|c| c.abs() <= 60.0) => d.wind = [p[0][0], p[0][2], -p[0][1]],
                    Some(_) => return Err("wind= takes (x, y, z), how hard it blows towards the character's left, its back and up, each up to 60; 9.8 is as strong as weight".into()),
                }
                numbers(part, &mut [("folds", &mut d.folds, 0.0, 2.5), ("weight", &mut d.weight, 0.2, 4.0)])
            }
            "layer" | "brush" | "erase" | "blur" | "bucket" | "sticker" => self.painted(part),
            "tone" => {
                let on = name.ok_or("tone() needs what to turn: all, skin, hair, eyes, clothes or the name of a piece")?;
                if on == "none" {
                    self.tones.clear();
                    return Ok(());
                }
                // Said again about the same thing it changes only what it names.
                let i = self.tones.iter().position(|t| t.on == on).unwrap_or_else(|| { self.tones.push(Tone::new(on)); self.tones.len() - 1 });
                let t = &mut self.tones[i];
                numbers(part, &mut [("hue", &mut t.hue, -180.0, 180.0), ("sat", &mut t.sat, 0.0, 4.0), ("light", &mut t.light, -1.0, 1.0), ("contrast", &mut t.contrast, 0.0, 4.0), ("mix", &mut t.mix, 0.0, 1.0)])?;
                if let Some(a) = get("color") {
                    t.color = Some(color("color", a)?);
                }
                Ok(())
            }
            "toon" => {
                let on = name.ok_or("toon() needs what it is about: all, skin, hair, eyes, clothes or the name of a piece")?;
                if on == "none" {
                    self.looks.clear();
                    return Ok(());
                }
                let i = self.looks.iter().position(|t| t.on == on).unwrap_or_else(|| { self.looks.push(Finish::new(on)); self.looks.len() - 1 });
                let l = &mut self.looks[i];
                for (k, slot, low, high) in [
                    ("line", &mut l.line, 0.0, 6.0),
                    ("dark", &mut l.dark, 0.0, 4.0),
                    ("shift", &mut l.shift, -1.0, 1.0),
                    ("soft", &mut l.soft, 0.0, 1.0),
                    ("rim", &mut l.rim, 0.0, 3.0),
                    ("rim_width", &mut l.rim_width, 0.0, 1.0),
                    ("glow", &mut l.glow, 0.0, 2.0),
                ] {
                    if let Some(a) = get(k) {
                        *slot = Some(number(k, a, low, high)?);
                    }
                }
                for (k, slot) in [("ink", &mut l.ink), ("shade", &mut l.shade), ("rim_color", &mut l.rim_color), ("glow_color", &mut l.glow_color)] {
                    if let Some(a) = get(k) {
                        *slot = Some(color(k, a)?);
                    }
                }
                Ok(())
            }
            "prop" => Err("prop() needs what it is fixed to and a mesh: prop(\"right_hand\", cyl(0.02, 1))".into()),
            _ => Ok(()),
        }
    }

    /// Layers over the pictures, and what is painted on the one named last.
    fn painted(&mut self, part: &Part) -> Result<(), String> {
        let get = |k: &str| part.args.iter().find(|a| a.0 == k).map(|a| &a.1);
        if part.kind == "layer" {
            let on = part.word.as_deref().ok_or("layer() needs the piece it lies on, such as \"top\" or \"face\"")?;
            if on == "none" {
                self.layers.clear();
                return Ok(());
            }
            let title = match get("name") { None => String::new(), Some(Arg::Text(t)) => t.clone(), Some(_) => return Err("name= takes a text".into()) };
            // Named again it is the same layer, to go on with it.
            let old = (!title.is_empty()).then(|| self.layers.iter().position(|l| l.on == on && l.name == title)).flatten();
            let i = match old {
                Some(i) => i,
                None if self.layers.len() >= MOST_LAYERS => return Err(format!("at most {MOST_LAYERS} layers")),
                None => {
                    self.layers.push(Painted { on: on.into(), name: title, blend: Blend::Normal, opacity: 1.0, locked: false, hidden: false, ops: Vec::new() });
                    self.layers.len() - 1
                }
            };
            self.at_layer = i;
            let l = &mut self.layers[i];
            if let Some(a) = get("blend") {
                l.blend = word("blend", a, &BLENDS)?;
            }
            numbers(part, &mut [("opacity", &mut l.opacity, 0.0, 1.0)])?;
            return flags(part, &mut [("locked", &mut l.locked), ("hidden", &mut l.hidden)]);
        }
        if self.layers.iter().map(|l| l.ops.len()).sum::<usize>() >= MOST_OPS {
            return Err(format!("at most {MOST_OPS} strokes and stickers"));
        }
        let mut tint = [0.1, 0.08, 0.12];
        if let Some(a) = get("color") {
            tint = color("color", a)?;
        }
        let op = match part.kind {
            "bucket" => {
                let mut b = Bucket { at: spot(get("at"))?, near: near(get("near"), 1)?.first().copied(), color: tint, reach: 0.12, opacity: 1.0 };
                numbers(part, &mut [("reach", &mut b.reach, 0.0, 1.0), ("opacity", &mut b.opacity, 0.0, 1.0)])?;
                Op::Bucket(b)
            }
            "sticker" => {
                let shape = match (part.word.as_deref(), get("image")) {
                    (Some(w), None) => Shape::Drawn(stickers::named(w).unwrap_or(0)),
                    // Read once, however often the recipe is made.
                    (None, Some(Arg::Text(t))) => crate::cache::made_once(format!("glued {:x}", crate::canvas::digest(t)), || Shape::glued(&sculta_core::picture::from_base64(t)?))?,
                    (None, Some(Arg::Bytes(b))) => crate::cache::made_once(format!("glued {:x}", crate::canvas::digest(b)), || Shape::glued(b))?,
                    (Some(_), Some(_)) => return Err("a sticker is a shape or an image=, not both".into()),
                    _ => return Err(format!("sticker() needs a shape ({}) or image= with a PNG picture", STICKER_NAMES.join("|"))),
                };
                let flat = matches!(get("flat"), Some(Arg::Flag(true)));
                let near = near(get("near"), 1)?.first().copied();
                let at = if near.is_some() { [0.5; 2] } else { spot(get("at"))?.ok_or("sticker() needs near=(x, y, z), a place in metres, or at=(u, v), one in the picture of the piece")? };
                let mut s = Sticker { shape, at, near, size: if flat { 0.1 } else { 0.06 }, turn: 0.0, color: get("color").map(|_| tint), second: None, opacity: 1.0, flip: false, flat, mirror: false };
                numbers(part, &mut [("size", &mut s.size, 0.001, 2.0), ("turn", &mut s.turn, -360.0, 360.0), ("opacity", &mut s.opacity, 0.0, 1.0)])?;
                if let Some(a) = get("second") {
                    s.second = Some(color("second", a)?);
                }
                flags(part, &mut [("flip", &mut s.flip), ("flat", &mut s.flat), ("mirror", &mut s.mirror)])?;
                Op::Sticker(s)
            }
            kind => {
                let tip = match kind { "erase" => Tip::Erase, "blur" => Tip::Blur, _ => Tip::Paint };
                let flat = matches!(get("flat"), Some(Arg::Flag(true)));
                let near = near(get("near"), 400)?;
                let mut s = Stroke { tip, points: if near.is_empty() { track(part, 4000)? } else { Vec::new() }, near, size: if flat { 0.03 } else { 0.02 }, color: tint, soft: 0.3, opacity: 1.0, flat, mirror: false };
                numbers(part, &mut [("size", &mut s.size, 0.0002, 1.0), ("soft", &mut s.soft, 0.0, 1.0), ("opacity", &mut s.opacity, 0.0, 1.0)])?;
                flags(part, &mut [("flat", &mut s.flat), ("mirror", &mut s.mirror)])?;
                Op::Stroke(s)
            }
        };
        let i = self.at_layer;
        self.layers.get_mut(i).ok_or("there is no layer yet: put layer(\"top\") or that of another piece before it")?.ops.push(op);
        Ok(())
    }

    /// Pieces and bones that are named but that this character does not have.
    pub fn missing(&self, m: &Model) -> Vec<String> {
        let have = |on: &str| crate::finish::GROUPS.contains(&on) || m.parts.iter().any(|p| p.name == on);
        let named = self.layers.iter().map(|l| ("layer", &l.on)).chain(self.tones.iter().map(|t| ("tone", &t.on))).chain(self.looks.iter().map(|t| ("toon", &t.on)));
        let mut out: Vec<String> = named.filter(|n| !have(n.1)).map(|(k, on)| format!("{k}(\"{on}\"): this character has no such piece, only {}", m.parts.iter().map(|p| p.name).collect::<Vec<_>>().join(", "))).collect();
        out.extend(self.joints.iter().filter(|j| !m.bones.iter().any(|b| b.name == j.0)).map(|j| format!("joint(\"{}\"): this character has no such bone; they are called as in VRM, such as leftUpperArm, rightHand, leftIndexProximal", j.0)));
        out.extend(self.places.iter().filter_map(|p| p.1.bone.as_ref().map(|b| (p.0, b))).filter(|p| !m.bones.iter().any(|b| b.name == *p.1)).map(|(n, b)| format!("wear(\"{n}\", bone=\"{b}\"): this character has no such bone")));
        out.extend(self.layers.iter().filter(|l| self.uncovers(l)).map(|l| format!("layer(\"{}\", blend=\"cut\") is left out: clothes are cut open only on \"woman\" and \"man\" with the measures of grown-ups", l.on)));
        out.dedup();
        out
    }

    /// Which of the fabrics of an outfit a garment is made of.
    fn cloth_of(name: &str) -> Option<usize> {
        Some(match name {
            "top" | "dress" | "sailor" | "shirt" | "tshirt" | "sweater" | "hoodie" | "blazer" | "kimono" | "tunic" | "gown" | "tabard" => 0,
            "skirt" | "shorts" | "pants" | "hose" => 1,
            "jacket" | "cardigan" | "vest" | "life_vest" | "camp_shirt" | "beach_shirt" => 2,
            "coat" | "cape" | "apron" | "kaftan" | "beach_robe" | "towel_poncho" => 3,
            "tank" | "maxi_dress" => 0,
            _ => return None,
        })
    }

    fn dress(&mut self, name: &str, part: &Part) -> Result<(), String> {
        // Suits see to their cloth themselves.
        let own = matches!(name, "swimsuit" | "bikini_top" | "bikini_bottom" | "trunks" | "rash_guard" | "wetsuit" | "burkini" | "pareo");
        let (cloth, rest): (Vec<_>, Vec<_>) = part.args.iter().cloned().partition(|a| a.0 == "fabric" && !own);
        let kind = |o: &crate::cloth::Outfit| (o.top, o.bottom, o.layer.map(|l| l.kind), o.coat.map(|c| c.kind));
        let (was, had) = (kind(&self.outfit), self.outfit.fabric);
        self.put_on(name, &Part { args: rest, ..part.clone() })?;
        // Another garment brings its own cloth.
        let now = kind(&self.outfit);
        let f = &mut self.outfit.fabric;
        for (k, other) in [was.0 != now.0, was.1 != now.1, was.2 != now.2, was.3 != now.3].into_iter().enumerate() {
            if other && f[k] == had[k] { f[k] = None }
        }
        let Some((_, a)) = cloth.first() else { return Ok(()) };
        let Some(which) = Self::cloth_of(name) else { return Err(format!("\"{name}\" takes no fabric=")) };
        f[which] = Some(word("fabric", a, &crate::fabric::FABRICS)?);
        Ok(())
    }

    /// What only grown-ups wear.
    fn grown(&self, name: &str) -> Result<(), String> {
        if crate::body::Figure::new(self.shape.settled()).whole() { Ok(()) } else { Err(format!("\"{name}\" is for the bases \"woman\" and \"man\" with grown-up measures")) }
    }

    /// Shorts for swimming: these anybody can wear.
    fn loose_trunks(&mut self, part: &Part) -> Result<(), String> {
        let get = |k: &str| part.args.iter().find(|a| a.0 == k).map(|a| &a.1);
        const KEYS: [&str; 8] = ["kind", "color", "trim", "pattern", "ink", "hem", "flare", "fabric"];
        if let Some((k, _)) = part.args.iter().find(|a| !KEYS.contains(&a.0.as_str())) { return Err(format!("\"trunks\" takes no {k}= (valid: {})", KEYS.join(", "))) }
        let o = &mut self.outfit;
        let all = [("swim", Ends::Drawn), ("board", Ends::Board), ("retro", Ends::Retro)];
        let now = all.iter().any(|a| a.1 == o.finish) && o.bottom == Bottom::Shorts;
        let finish = match get("kind") {
            None if now => o.finish,
            None => Ends::Drawn,
            Some(Arg::Text(t)) => all.iter().find(|a| a.0 == &**t).map(|a| a.1).ok_or_else(|| format!("\"trunks\" has no kind=\"{t}\" (valid: swim, board, retro, and for \"woman\" and \"man\" {})", crate::cloth::TRUNKS.join(", ")))?,
            Some(_) => return Err("kind= takes a word".into()),
        };
        if !now || finish != o.finish {
            o.trims.retain(|t| !t.below(o.bottom == Bottom::Skirt));
            o.prints.retain(|p| p.on != On::Bottom);
            (o.bottom, o.finish, o.rise, o.dress, o.smooth, o.ink[1], o.fabric[1], o.pattern) = (Bottom::Shorts, finish, 0.0, false, false, None, Some(crate::fabric::Fabric::Satin), Pattern::Plain);
            (o.bottom_color, o.bottom_trim, o.hem, o.flare) = match finish { Ends::Board => (hex(0x2f4178), hex(0xff7566), 0.380, 1.2), Ends::Retro => (hex(0xdd3f4d), hex(0xfbfcff), 0.505, 1.0), _ => (hex(0xff7566), hex(0xfbfcff), 0.455, 1.2) };
            if finish == Ends::Drawn && get("color").is_none() { o.pattern = Pattern::Woven(Weave::Palms) }
            o.fabric[1] = Some(crate::fabric::Fabric::Cotton);
            if o.suits[1].take().is_some() { o.socks = 0.0 }
        }
        if let Some(a) = get("color") { o.bottom_color = color("color", a)? }
        if let Some(a) = get("trim") { o.bottom_trim = color("trim", a)? }
        if let Some(a) = get("pattern") { o.pattern = match word("pattern", a, &WEAVES)? { Weave::Plain => Pattern::Plain, w => Pattern::Woven(w) } }
        if let Some(a) = get("ink") { o.ink[1] = Some(color("ink", a)?) }
        if let Some(a) = get("fabric") { o.fabric[1] = Some(word("fabric", a, &crate::fabric::FABRICS)?) }
        if let Some(a) = get("hem") { o.hem = number("hem", a, 0.30, 0.51)? }
        if let Some(a) = get("flare") { o.flare = number("flare", a, 0.3, 3.0)? }
        Ok(())
    }

    /// A cloth to wind round the hips, or to tie behind the neck as a dress.
    fn pareo(&mut self, part: &Part) -> Result<(), String> {
        use crate::cloth::Suit;
        let get = |k: &str| part.args.iter().find(|a| a.0 == k).map(|a| &a.1);
        const KEYS: [&str; 8] = ["kind", "color", "trim", "pattern", "ink", "hem", "flare", "fabric"];
        if let Some((k, _)) = part.args.iter().find(|a| !KEYS.contains(&a.0.as_str())) { return Err(format!("\"pareo\" takes no {k}= (valid: {})", KEYS.join(", "))) }
        let was = self.outfit.suits[0].is_some_and(|s| s.cut == "tied_dress");
        let dress = match get("kind") { None => was, Some(a) => word("kind", a, &[("skirt", false), ("dress", true)])? };
        if dress { self.grown("pareo kind=dress")? }
        let o = &mut self.outfit;
        let now = if dress { was } else { o.bottom == Bottom::Sarong && o.hem < 0.45 };
        if !now {
            o.trims.retain(|t| !t.below(o.bottom == Bottom::Skirt));
            o.prints.retain(|p| p.on != On::Bottom);
            if was { o.suits[0] = None }
            (o.finish, o.dress, o.ink[1], o.fabric[1]) = (Ends::Tailored, false, None, Some(crate::fabric::Fabric::Silk));
            (o.pattern, o.socks) = (Pattern::Woven(if dress { Weave::Dots } else { Weave::Hawaiian }), 0.0);
            // On the hips over a swimsuit, at the waist under a top.
            (o.bottom, o.rise, o.hem, o.flare, o.smooth) = if dress { (Bottom::Skirt, 0.735, 0.300, 1.25, true) } else { (Bottom::Sarong, if o.top == Top::None { 0.692 } else { 0.0 }, 0.285, 1.0, false) };
            o.bottom_color = hex(if dress { 0xff7566 } else { 0x23a8a2 });
            o.bottom_trim = o.bottom_color;
            if dress { (o.top, o.neck, o.swim) = (Top::None, Neck::None, None) }
        }
        if let Some(a) = get("color") { (o.bottom_color, o.bottom_trim) = (color("color", a)?, color("color", a)?) }
        if let Some(a) = get("trim") { o.bottom_trim = color("trim", a)? }
        if let Some(a) = get("pattern") { o.pattern = match word("pattern", a, &WEAVES)? { Weave::Plain => Pattern::Plain, w => Pattern::Woven(w) } }
        if let Some(a) = get("ink") { o.ink[1] = Some(color("ink", a)?) }
        if let Some(a) = get("fabric") { o.fabric[1] = Some(word("fabric", a, &crate::fabric::FABRICS)?) }
        if let Some(a) = get("hem") { o.hem = number("hem", a, 0.06, 0.44)? }
        if let Some(a) = get("flare") { o.flare = number("flare", a, 0.4, 2.0)? }
        if dress {
            let weave = match o.pattern { Pattern::Woven(w) => w, _ => Weave::Plain };
            o.suits[0] = Some(Suit { cut: "tied_dress", color: o.bottom_color, trim: o.bottom_trim, weave, ink: o.ink[1], fabric: o.fabric[1].unwrap_or(crate::fabric::Fabric::Silk) });
        }
        Ok(())
    }

    /// What is worn on the skin at the beach.
    fn close(&mut self, name: &str, part: &Part) -> Result<(), String> {
        use crate::cloth::{Suit, RASH, SWIM_BOTTOMS, SWIM_TOPS, TRUNKS, WETSUITS, WHOLE};
        self.grown(name)?;
        let get = |k: &str| part.args.iter().find(|a| a.0 == k).map(|a| &a.1);
        let lower = matches!(name, "bikini_bottom" | "trunks");
        let keys: &[&str] = if lower { &["kind", "color", "trim", "pattern", "ink", "fabric", "hem", "flare"] } else { &["kind", "color", "trim", "pattern", "ink", "fabric"] };
        if let Some((k, _)) = part.args.iter().find(|a| !keys.contains(&a.0.as_str())) { return Err(format!("\"{name}\" takes no {k}= (valid: {})", keys.join(", "))) }
        if name.starts_with("bikini") && self.shape.male > 0.5 { return Err(format!("\"{name}\" is for \"woman\"; a man has \"trunks\", \"rash_guard\" and \"wetsuit\"")) }
        let (all, end): (&[&'static str], &str) = match name { "swimsuit" => (&WHOLE, ""), "burkini" => (&["burkini"], ""), "bikini_top" => (&SWIM_TOPS, "_top"), "bikini_bottom" => (&SWIM_BOTTOMS, "_bottom"), "trunks" => (&TRUNKS, ""), "rash_guard" => (&RASH, "_rash"), _ => (&WETSUITS, "_wetsuit") };
        let o = &mut self.outfit;
        let slot = usize::from(lower);
        let old = o.suits[slot].filter(|s| all.contains(&s.cut));
        let cut = match get("kind") {
            None => old.map_or(all[0], |s| s.cut),
            Some(Arg::Text(t)) => *all.iter().find(|c| **c == *t || c.strip_suffix(end).is_some_and(|c| c == *t) || **c == format!("{t}ed")).ok_or_else(|| format!("\"{name}\" has no kind=\"{t}\" (valid: {})", all.iter().map(|c| c.strip_suffix(end).unwrap_or(c)).collect::<Vec<_>>().join(", ")))?,
            Some(_) => return Err("kind= takes a word".into()),
        };
        // A new cut brings its own colours, the same one is only adjusted.
        let mut s = old.filter(|s| s.cut == cut).unwrap_or_else(|| {
            let [c, t] = crate::cloth::suit_colors(cut).map(hex);
            Suit { cut, color: c, trim: t, weave: Weave::Plain, ink: None, fabric: if name == "wetsuit" { crate::fabric::Fabric::Neoprene } else if cut == "crochet" { crate::fabric::Fabric::Crochet } else { crate::fabric::Fabric::Lycra } }
        });
        if let Some(a) = get("color") { (s.color, s.trim) = (color("color", a)?, color("color", a)?) }
        if let Some(a) = get("trim") { s.trim = color("trim", a)? }
        if let Some(a) = get("pattern") { s.weave = word("pattern", a, &WEAVES)? }
        if let Some(a) = get("ink") { s.ink = Some(color("ink", a)?) }
        if let Some(a) = get("fabric") { s.fabric = word("fabric", a, &crate::fabric::FABRICS)? }
        let whole = matches!(name, "swimsuit" | "wetsuit" | "burkini");
        if old.is_none() {
            if !lower { (o.top, o.neck) = (Top::None, Neck::None); o.trims.retain(|t| t.below(true)) }
            if lower || whole { (o.bottom, o.socks) = (Bottom::None, 0.0); o.trims.retain(|t| !t.below(true)) }
        }
        o.swim = None;
        if whole { o.suits = [None; 2] }
        // A bikini goes with a bikini, not with half a suit.
        if o.suits[0].is_some_and(|s| crate::cloth::one_piece(s.cut)) { o.suits[0] = None }
        o.suits[slot] = Some(s);
        if name == "burkini" {
            // With a hood of its own.
            let e = Worn { what: crate::worn::Thing::SwimHood, color: Some(s.trim), trim: Some(s.color), size: 1.0, height: 0.90, right: false, up: false };
            self.extras.retain(|x| x.slot() != e.slot());
            self.extras.push(e);
        }
        let o = &mut self.outfit;
        // Some have a skirt of their own.
        let had = old.is_some_and(|s| skirted(s.cut));
        if skirted(cut) {
            if old.is_none_or(|s| s.cut != cut) {
                o.prints.retain(|p| p.on != On::Bottom);
                o.trims.retain(|t| !t.below(true));
                (o.bottom, o.smooth, o.rise, o.hem, o.flare, o.finish, o.dress) = match cut {
                    "skirted" => (Bottom::Skirt, true, 0.738, 0.520, 1.35, Ends::Tailored, false),
                    "burkini" => (Bottom::Skirt, true, 0.742, 0.420, 1.15, Ends::Tailored, false),
                    "pleated" => (Bottom::Skirt, false, 0.678, 0.500, 1.10, Ends::Tailored, false),
                    "sarong" => (Bottom::Sarong, false, 0.680, 0.505, 1.0, Ends::Tailored, false),
                    "tiers" => (Bottom::Skirt, true, 0.678, 0.510, 1.25, Ends::Tailored, false),
                    _ => (Bottom::Skirt, true, 0.678, 0.510, 1.45, Ends::Tailored, false),
                };
                o.fabric[1] = Some(crate::fabric::Fabric::Jersey);
            }
            (o.bottom_color, o.bottom_trim, o.ink[1]) = (s.color, s.trim, s.ink);
            o.pattern = match s.weave { Weave::Plain if cut == "pleated" => Pattern::Hem, Weave::Plain => Pattern::Plain, w => Pattern::Woven(w) };
            if o.pattern == Pattern::Hem && s.ink.is_none() { o.ink[1] = Some(s.trim) }
            if cut == "tiers" { o.trims.retain(|t| !t.below(true)); o.trims.push(Trim { kind: Kind::Ruffles, at: crate::cloth::Place::Tiers, color: s.trim, size: 1.9 }) }
            if let Some(a) = get("hem") { o.hem = number("hem", a, if cut == "burkini" { 0.30 } else { 0.42 }, 0.53)? }
            if let Some(a) = get("flare") { o.flare = number("flare", a, 0.4, 2.0)? }
        } else if had && matches!(o.bottom, Bottom::Skirt | Bottom::Sarong) {
            (o.bottom, o.rise) = (Bottom::None, 0.0);
            o.trims.retain(|t| !t.below(true));
        }
        Ok(())
    }

    fn put_on(&mut self, name: &str, part: &Part) -> Result<(), String> {
        let get = |k: &str| part.args.iter().find(|a| a.0 == k).map(|a| &a.1);
        let only = |keys: &[&str]| match part.args.iter().find(|a| !keys.contains(&a.0.as_str())) {
            Some((k, _)) if keys.is_empty() => Err(format!("\"{name}\" takes no {k}=")),
            Some((k, _)) => Err(format!("\"{name}\" takes no {k}= (valid: {}{})", keys.join(", "), if Self::cloth_of(name).is_some() { ", fabric" } else { "" })),
            None => Ok(()),
        };
        let paint = |k: &str, slot: &mut Rgb| -> Result<(), String> {
            if let Some(a) = get(k) {
                *slot = color(k, a)?;
            }
            Ok(())
        };
        let o = &mut self.outfit;
        match name {
            "top" | "dress" | "sailor" | "shirt" | "tshirt" | "sweater" | "hoodie" | "blazer" | "kimono" | "tunic" | "gown" | "tabard" => {
                let plain = matches!(name, "top" | "dress");
                only(match name {
                    "top" => &["color", "trim", "sleeves", "puff", "fit", "hem", "pattern", "ink", "neckline"],
                    "dress" => &["color", "trim", "sleeves", "puff", "fit", "hem", "pattern", "ink", "neckline", "flare", "pleats"],
                    "tunic" | "gown" | "tabard" => &["color", "trim", "sleeves", "fit", "hem"],
                    _ => &["color", "trim", "sleeves", "puff", "fit", "hem", "pattern", "ink"],
                })?;
                let top = match name {
                    "top" | "dress" => Top::Plain,
                    "sailor" => Top::Sailor,
                    "shirt" => Top::Shirt,
                    "tshirt" => Top::TShirt,
                    "sweater" => Top::Sweater,
                    "hoodie" => Top::Hoodie,
                    "tunic" => Top::Tunic,
                    "gown" => Top::Gown,
                    "tabard" => Top::Tabard,
                    "kimono" => Top::Kimono,
                    _ => Top::Blazer,
                };
                // A new garment brings its own colours and neck; the same one is only adjusted.
                if top != o.top || (name == "tshirt" && o.neckline.is_some()) {
                    (o.top, o.fit, o.top_hem, o.sleeve, o.puff) = (top, 1.0, 0.0, 0.97, 0.0);
                    (o.weave, o.ink[0]) = (Weave::Plain, None);
                    (o.top_color, o.trim, o.neck) = match top {
                        Top::Sailor => (hex(0xfbfbfd), hex(0x33457c), Neck::Bow),
                        Top::Shirt => (hex(0xfbfbfd), hex(0xffffff), Neck::None),
                        Top::TShirt => (hex(0xf2f2f4), hex(0x5a78b8), Neck::None),
                        Top::Plain => (hex(0xf2f2f4), hex(0xf2f2f4), Neck::None),
                        Top::Sweater => (hex(0xf2dfc0), hex(0x7a3b4a), Neck::Bow),
                        Top::Hoodie => (hex(0xe8a05a), hex(0xfff3e0), Neck::None),
                        Top::Blazer => (hex(0x2f3a5f), hex(0xb03040), Neck::Tie),
                        Top::Tunic => (hex(0x4f7a5c), hex(0xe0bd68), Neck::None),
                        Top::Gown => (hex(0x8c2f45), hex(0xe0bd68), Neck::None),
                        Top::Tabard => (hex(0x3d3733), hex(0xeee6da), Neck::None),
                        Top::Kimono => (hex(0xd9566e), hex(0xf0c75e), Neck::None),
                        Top::None => (o.top_color, o.trim, o.neck),
                    };
                    // What was drawn or sewn on the old one goes with it.
                    o.prints.retain(|p| p.on == On::Bottom);
                    let skirt = o.bottom == Bottom::Skirt;
                    o.trims.retain(|t| t.below(skirt));
                    o.neckline = plain.then(|| Neckline(vec![[0.0, 0.934], [0.22, 0.937], [0.40, 0.945], [0.53, 0.960], [0.58, 0.985]]));
                    if matches!(top, Top::TShirt | Top::Plain) {
                        o.sleeve = 0.32;
                    }
                    // A kimono brings its wrap, white socks and sandals, and takes them away again.
                    if top == Top::Kimono {
                        (o.bottom, o.sleeve, o.puff, o.socks, o.sock_color) = (Bottom::Wrap, 0.80, 1.0, 0.10, hex(0xfbfaf8));
                        (o.shoes, o.shoe_color, o.boot_straps) = (Shoes::Sandals, hex(0x9a6a45), Some(hex(0xb8303c)));
                    } else if o.bottom == Bottom::Wrap {
                        (o.bottom, o.hem, o.pattern) = (Bottom::Skirt, 0.47, Pattern::Plain);
                    }
                    // What belongs to another age is changed as well.
                    if matches!(top, Top::Tunic | Top::Gown) && o.bottom != Bottom::Hose {
                        (o.bottom, o.bottom_color, o.socks) = (Bottom::Hose, hex(if top == Top::Gown { 0x5d3b46 } else { 0x5b4a42 }), 0.0);
                    }
                    if matches!(top, Top::Tunic | Top::Gown) && !matches!(o.shoes, Shoes::Turnshoes | Shoes::Riding | Shoes::None) {
                        (o.shoes, o.shoe_color) = (Shoes::Turnshoes, hex(0x6e4a32));
                    }
                }
                match get("sleeves") {
                    None => {}
                    Some(Arg::Text(t)) if t == "short" && name == "kimono" => o.sleeve = 0.55,
                    Some(Arg::Text(t)) if t == "long" && name == "kimono" => o.sleeve = 0.90,
                    Some(Arg::Text(t)) if t == "short" => (o.sleeve, o.puff) = (0.32, 0.0),
                    Some(Arg::Text(t)) if t == "long" => (o.sleeve, o.puff) = (0.97, 0.0),
                    Some(Arg::Text(t)) if t == "puff" && !matches!(name, "kimono" | "tunic" | "gown" | "tabard") => (o.sleeve, o.puff) = (0.30, 1.0),
                    Some(Arg::Text(t)) if t == "none" && (plain || matches!(name, "shirt" | "tshirt")) => o.sleeve = -0.02,
                    Some(a @ Arg::Num(_)) => o.sleeve = number("sleeves", a, 0.2, 1.0)?,
                    Some(_) => return Err("sleeves= takes \"short\", \"long\", \"puff\" or a share of the arm from 0.2 to 1, and \"none\" on top, dress, shirt and tshirt".into()),
                }
                numbers(part, &mut [("puff", &mut o.puff, 0.0, 1.6)])?;
                if let Some(a) = get("pattern") {
                    o.weave = word("pattern", a, &WEAVES)?;
                }
                if let Some(a) = get("ink") {
                    o.ink[0] = Some(color("ink", a)?);
                }
                match get("neckline") {
                    None => {}
                    Some(Arg::Points(p)) if (2..=32).contains(&p.len()) && p.windows(2).all(|w| w[0][0] < w[1][0]) && p.iter().all(|p| (0.0..=1.2).contains(&p[0]) && (0.7..=1.0).contains(&p[1])) => o.neckline = Some(Neckline(p.iter().map(|p| [p[0], p[1]]).collect())),
                    Some(a) => {
                        const NECKS: [(&str, &[[f64; 2]]); 7] = [
                            ("crew", &[[0.0, 0.934], [0.22, 0.937], [0.40, 0.945], [0.53, 0.960], [0.58, 0.985]]),
                            ("scoop", &[[0.0, 0.893], [0.20, 0.897], [0.38, 0.915], [0.52, 0.945], [0.60, 0.985]]),
                            ("v", &[[0.0, 0.868], [0.28, 0.910], [0.52, 0.945], [0.60, 0.985]]),
                            ("boat", &[[0.0, 0.930], [0.45, 0.934], [0.80, 0.950], [0.84, 0.985]]),
                            ("square", &[[0.0, 0.885], [0.50, 0.888], [0.60, 0.985]]),
                            ("sweetheart", &[[0.0, 0.862], [0.12, 0.878], [0.32, 0.892], [0.52, 0.905], [0.62, 0.985]]),
                            ("straps", &[[0.0, 0.870], [0.35, 0.874], [0.56, 0.895], [0.66, 0.985]]),
                        ];
                        let n = word("neckline", a, &NECKS.map(|n| (n.0, n.1)))?;
                        o.neckline = Some(Neckline(n.to_vec()));
                    }
                }
                if plain {
                    o.dress = name == "dress";
                }
                if name == "dress" {
                    if o.bottom != Bottom::Skirt || !o.smooth {
                        o.trims.retain(|t| !t.below(o.bottom == Bottom::Skirt));
                        (o.bottom, o.smooth, o.flare, o.hem, o.pattern) = (Bottom::Skirt, true, 1.0, 0.40, Pattern::Plain);
                        o.prints.retain(|p| p.on != On::Bottom);
                    }
                    flags(part, &mut [("pleats", &mut o.dress)])?;
                    (o.smooth, o.dress) = (!matches!(get("pleats"), Some(Arg::Flag(true))), true);
                    numbers(part, &mut [("fit", &mut o.fit, 0.4, 2.5), ("hem", &mut o.hem, 0.04, 0.51), ("flare", &mut o.flare, 0.3, 2.0)])?;
                    // One cloth from the neck to the hem.
                    if get("pattern").is_some() {
                        o.pattern = if o.weave == Weave::Plain { Pattern::Plain } else { Pattern::Woven(o.weave) };
                    }
                    if get("ink").is_some() {
                        o.ink[1] = o.ink[0];
                    }
                    o.top_hem = 0.0;
                    paint("trim", &mut o.trim)?;
                    paint("color", &mut o.top_color)?;
                    o.bottom_color = o.top_color;
                    return Ok(());
                }
                let skirted = matches!(top, Top::Tunic | Top::Gown | Top::Tabard | Top::Kimono);
                numbers(part, &mut [("fit", &mut o.fit, 0.4, 2.5), ("hem", &mut o.top_hem, if skirted { 0.03 } else { 0.58 }, if skirted { 0.55 } else { 0.74 })])?;
                paint("trim", &mut o.trim)?;
                paint("color", &mut o.top_color)
            }
            "coat" => {
                only(&["color", "trim", "fit", "hem", "flare", "pattern"])?;
                let usual = Coat { kind: Long::Hooded, color: hex(0x6f7486), trim: hex(0x2b2927), weave: Weave::Plain, ink: None, fit: 1.0, hem: 0.20, flare: 1.0, flap: false };
                let c = o.coat.get_or_insert(usual);
                if c.kind != Long::Hooded { *c = usual }
                if let Some(a) = get("pattern") {
                    c.flap = word("pattern", a, &[("plain", false), ("flap", true)])?;
                }
                numbers(part, &mut [("fit", &mut c.fit, 0.7, 1.6), ("hem", &mut c.hem, 0.12, 0.50), ("flare", &mut c.flare, 0.3, 2.0)])?;
                paint("trim", &mut c.trim)?;
                paint("color", &mut c.color)
            }
            "kaftan" | "beach_robe" | "towel_poncho" => {
                only(&["color", "trim", "fit", "hem", "flare", "pattern", "ink"])?;
                let kind = match name { "kaftan" => Long::Kaftan, "beach_robe" => Long::Robe, _ => Long::Poncho };
                if o.coat.is_none_or(|c| c.kind != kind) {
                    let (color, trim, hem, flare, weave, ink) = match kind {
                        Long::Kaftan => (0xfbfaf6, 0x2f4178, 0.360, 0.75, Weave::Plain, None),
                        Long::Robe => (0xf9c3d0, 0xfbfcff, 0.330, 0.90, Weave::Leaves, None),
                        _ => (0xfbfcff, 0xff7566, 0.500, 0.55, Weave::Stripes, Some(hex(0xff7566))),
                    };
                    o.coat = Some(Coat { kind, color: hex(color), trim: hex(trim), weave, ink, fit: if kind == Long::Robe { 0.95 } else { 1.10 }, hem, flare, flap: false });
                    // What shows in the neck of a closed one is plain, and the neck is free.
                    if kind != Long::Robe && o.top != Top::None {
                        (o.top, o.top_color, o.trim, o.weave, o.sleeve, o.puff, o.neckline, o.fit, o.dress) = (Top::Plain, hex(color), hex(color), Weave::Plain, 0.32, 0.0, Some(tank_neck()), 1.0, false);
                        o.trims.retain(|t| t.below(o.bottom == Bottom::Skirt));
                        o.prints.retain(|p| p.on == On::Bottom);
                    }
                    (o.neck, o.layer, o.cape, o.apron) = (Neck::None, None, None, None);
                }
                let c = o.coat.as_mut().expect("put on");
                numbers(part, &mut [("fit", &mut c.fit, 0.7, 1.6), ("hem", &mut c.hem, 0.12, 0.52), ("flare", &mut c.flare, 0.3, 2.0)])?;
                if let Some(a) = get("pattern") { c.weave = word("pattern", a, &WEAVES)? }
                if let Some(a) = get("ink") { c.ink = Some(color("ink", a)?) }
                paint("trim", &mut c.trim)?;
                paint("color", &mut c.color)
            }
            "camp_shirt" | "beach_shirt" => {
                only(&["color", "trim", "fit", "hem", "sleeves", "pattern", "ink", "kind"])?;
                let linen = name == "beach_shirt";
                let was = o.layer.filter(|l| matches!(l.kind, Over::Camp | Over::CampShut));
                let kind = match get("kind") { Some(a) => word("kind", a, &[("open", Over::Camp), ("closed", Over::CampShut)])?, None => was.map_or(if linen { Over::Camp } else { Over::CampShut }, |l| l.kind) };
                // The two are one garment: told apart by their sleeves.
                let mut l = was.filter(|l| (l.sleeve > 0.7) == linen || get("sleeves").is_some()).unwrap_or_else(|| {
                    o.fabric[2] = Some(if linen { crate::fabric::Fabric::Linen } else { crate::fabric::Fabric::Cotton });
                    if linen { Layer { kind, color: hex(0xfbfbf8), trim: hex(0xe9e4d8), fit: 1.15, hem: 0.605, sleeve: 0.78, weave: Weave::Plain, ink: None } } else { Layer { kind, color: hex(0x2c7fa8), trim: hex(0xfbfcff), fit: 1.15, hem: 0.625, sleeve: 0.40, weave: Weave::Hawaiian, ink: None } }
                });
                l.kind = kind;
                match get("sleeves") {
                    None => {}
                    Some(Arg::Text(t)) if t == "long" => l.sleeve = 0.78,
                    Some(Arg::Text(t)) if t == "short" => l.sleeve = 0.40,
                    Some(a) => l.sleeve = number("sleeves", a, 0.3, 1.0)?,
                }
                numbers(part, &mut [("fit", &mut l.fit, 0.6, 2.0), ("hem", &mut l.hem, 0.52, 0.72)])?;
                if let Some(a) = get("pattern") { l.weave = word("pattern", a, &WEAVES)? }
                if let Some(a) = get("ink") { l.ink = Some(color("ink", a)?) }
                paint("color", &mut l.color)?;
                paint("trim", &mut l.trim)?;
                // Under it a collar or a bow has no room.
                if was.is_none() {
                    if !matches!(o.top, Top::None | Top::TShirt | Top::Plain) { (o.top, o.top_color, o.trim, o.sleeve, o.neckline, o.weave, o.puff, o.dress) = (Top::TShirt, hex(0xfbfcff), hex(0xfbfcff), 0.30, Some(tank_neck()), Weave::Plain, 0.0, false); o.trims.retain(|t| t.below(o.bottom == Bottom::Skirt)) }
                    (o.neck, o.coat) = (Neck::None, None);
                }
                o.layer = Some(l);
                Ok(())
            }
            "tank" => {
                only(&["color", "trim", "fit", "hem", "pattern", "ink"])?;
                let mine = o.top == Top::TShirt && o.sleeve <= 0.0 && o.neckline.is_some();
                if !mine {
                    let shirt = Part { args: Vec::new(), ..part.clone() };
                    self.put_on("tshirt", &shirt)?;
                    let o = &mut self.outfit;
                    (o.sleeve, o.neckline, o.fit, o.top_color, o.trim, o.weave, o.top_hem) = (-0.02, Some(tank_neck()), 1.15, hex(0xffca52), hex(0xfbfcff), Weave::Plain, 0.640);
                    // The sun going down over the sea.
                    let wave = |x: f64, y: f64| y + 0.0045 * (x * 150.0).sin();
                    let sun: Vec<[f64; 2]> = (0..=26).map(|i| { let (s, c) = (f64::from(i) / 26.0 * 3.70 - 0.28).sin_cos(); [0.032 * c, 0.834 + 0.024 * s] }).collect();
                    let sea = |y: f64, half: f64| -> Vec<[f64; 2]> { let line = |k: f64| (0..=20).map(move |i| { let x = (f64::from(i) / 10.0 - 1.0) * half; [x, wave(x, y) + k] }).collect::<Vec<_>>(); let mut p = line(0.0014); p.extend(line(-0.0014).into_iter().rev()); p };
                    o.prints.retain(|p| p.on == On::Bottom);
                    for (outline, c) in [(sun, 0xff7566), (sea(0.823, 0.048), 0x2f4178), (sea(0.814, 0.036), 0x2f4178)] {
                        // Places on a top are told in degrees round the body.
                        o.prints.push(Print { on: On::Top, outline: outline.into_iter().map(|p| [(p[0] / 0.155).to_degrees(), p[1]]).collect(), color: hex(c) });
                    }
                }
                let o = &mut self.outfit;
                numbers(part, &mut [("fit", &mut o.fit, 0.6, 1.8), ("hem", &mut o.top_hem, 0.55, 0.70)])?;
                if let Some(a) = part.args.iter().find(|a| a.0 == "pattern") { o.weave = word("pattern", &a.1, &WEAVES)? }
                if let Some(a) = part.args.iter().find(|a| a.0 == "ink") { o.ink[0] = Some(color("ink", &a.1)?) }
                if let Some(a) = part.args.iter().find(|a| a.0 == "color") { o.top_color = color("color", &a.1)? }
                if let Some(a) = part.args.iter().find(|a| a.0 == "trim") { o.trim = color("trim", &a.1)? }
                Ok(())
            }
            "maxi_dress" | "crochet_dress" => {
                only(&["color", "trim", "hem", "flare", "pattern", "ink"])?;
                let lace = name == "crochet_dress";
                if lace { self.grown(name)? }
                let given = |k: &str, or: Option<Arg>| get(k).cloned().or(or).map(|a| (k.to_string(), a));
                let word = |w: &'static str| Some(Arg::Text(w.into()));
                let mine = self.outfit.dress && self.outfit.top == Top::Plain && (self.outfit.fabric[0] == Some(crate::fabric::Fabric::Crochet)) == lace;
                let or = |a: Option<Arg>| if mine { None } else { a };
                let args: Vec<(String, Arg)> = [given("color", or(word(if lace { "#f3e6cb" } else { "#86c9ef" }))), given("trim", None), given("hem", or(Some(Arg::Num(if lace { 0.42 } else { 0.10 })))), given("flare", or(Some(Arg::Num(if lace { 0.7 } else { 1.15 })))), given("pattern", or(word(if lace { "plain" } else { "dots" }))), given("ink", None)].into_iter().flatten().collect();
                let mut args = args;
                if !mine {
                    args.push(("neckline".into(), Arg::Text(if lace { "scoop" } else { "straps" }.into())));
                    args.push(("sleeves".into(), if lace { Arg::Num(0.52) } else { Arg::Text("none".into()) }));
                    args.push(("fit".into(), Arg::Num(if lace { 1.35 } else { 1.0 })));
                    self.outfit.trims.clear();
                }
                self.put_on("dress", &Part { args, ..part.clone() })?;
                let o = &mut self.outfit;
                if !mine {
                    let cloth = if lace { crate::fabric::Fabric::Crochet } else { crate::fabric::Fabric::Cotton };
                    o.fabric[0] = Some(cloth);
                    o.fabric[1] = Some(cloth);
                    if !lace {
                        o.trims.push(Trim { kind: Kind::Ruffles, at: crate::cloth::Place::Hem, color: o.bottom_color, size: 2.4 });
                        o.trims.push(Trim { kind: Kind::Sash, at: crate::cloth::Place::Plain, color: hex(0xfbfcff), size: 0.5 });
                        o.hem = o.hem.max(0.115);
                    } else if o.swim.is_none() && o.suits.iter().all(Option::is_none) {
                        // It is worn over a swimsuit, and one can be seen through it.
                        let white = |cut| crate::cloth::Suit { cut, color: hex(0xfbfcff), trim: hex(0xfbfcff), weave: Weave::Plain, ink: None, fabric: crate::fabric::Fabric::Lycra };
                        o.suits = [Some(white("strapless")), None];
                    }
                }
                Ok(())
            }
            "no_coat" => {
                only(&[])?;
                o.coat = None;
                Ok(())
            }
            "ruffles" | "buttons" | "pockets" | "ribbon" | "sash" => {
                only(&["color", "at", "size"])?;
                let kind = match name { "ruffles" => Kind::Ruffles, "buttons" => Kind::Buttons, "pockets" => Kind::Pockets, "ribbon" => Kind::Ribbon, _ => Kind::Sash };
                let places = PLACES.iter().find(|p| p.0 == kind).map_or(&[][..], |p| p.1);
                let at = get("at").map_or(Ok(places[0].1), |a| word("at", a, places))?;
                // The same once more changes the first one.
                let one = |t: &Trim| t.kind == kind && (t.at == at || matches!(kind, Kind::Sash));
                let on = if (Trim { kind, at, color: [0.0; 3], size: 1.0 }).below(o.bottom == Bottom::Skirt) { o.bottom_color } else { o.top_color };
                let mut t = o.trims.iter().find(|t| one(t)).copied().unwrap_or(Trim { kind, at, color: if kind == Kind::Pockets { on } else { beside(on) }, size: 1.0 });
                t.at = at;
                numbers(part, &mut [("size", &mut t.size, 0.4, 2.0)])?;
                paint("color", &mut t.color)?;
                o.trims.retain(|t| !one(t));
                if o.trims.len() >= 16 {
                    return Err("at most 16 trims".into());
                }
                o.trims.push(t);
                Ok(())
            }
            "jacket" | "cardigan" | "vest" | "life_vest" => {
                only(if name == "jacket" { &["color", "trim", "fit", "hem", "sleeves", "kind"] } else if name == "cardigan" { &["color", "trim", "fit", "hem", "sleeves"] } else { &["color", "trim", "fit", "hem"] })?;
                let was = o.layer.map(|l| l.kind);
                let kind = match (name, get("kind")) {
                    ("cardigan", _) => Over::Cardigan,
                    ("vest", _) => Over::Vest,
                    ("life_vest", _) => Over::Life,
                    (_, Some(a)) => word("kind", a, &[("bomber", Over::Bomber), ("varsity", Over::Varsity), ("denim", Over::Denim)])?,
                    (_, None) => was.filter(|k| matches!(k, Over::Bomber | Over::Varsity | Over::Denim)).unwrap_or(Over::Bomber),
                };
                let (color, trim, hem) = match kind {
                    Over::Bomber => (hex(0x4b5a45), hex(0xe0a04a), 0.640),
                    Over::Varsity => (hex(0x2f4a8a), hex(0xf4f1ea), 0.640),
                    Over::Denim => (hex(0x4a6a94), hex(0xd9a558), 0.655),
                    Over::Cardigan => (hex(0xd9c3a0), hex(0xd9c3a0), 0.610),
                    Over::Life => (hex(0xff7b34), hex(0x2f4178), 0.668),
                    _ => (hex(0x33363f), hex(0xd8c27a), 0.678),
                };
                let usual = Layer { kind, color, trim, fit: 1.0, hem, sleeve: 0.965, weave: Weave::Plain, ink: None };
                let l = o.layer.get_or_insert(usual);
                if was != Some(kind) {
                    *l = usual;
                }
                match get("sleeves") {
                    None => {}
                    Some(Arg::Text(t)) if t == "long" => l.sleeve = 0.965,
                    Some(Arg::Text(t)) if t == "short" => l.sleeve = 0.45,
                    Some(a) => l.sleeve = number("sleeves", a, 0.3, 1.0)?,
                }
                numbers(part, &mut [("fit", &mut l.fit, 0.6, 2.0), ("hem", &mut l.hem, 0.52, 0.72)])?;
                paint("color", &mut l.color)?;
                if get("color").is_some() && get("trim").is_none() && kind == Over::Cardigan {
                    l.trim = l.color;
                }
                paint("trim", &mut l.trim)
            }
            "cape" => {
                only(&["color", "trim", "hem", "flare"])?;
                let k = o.cape.get_or_insert(Cape { color: hex(0x7a2436), trim: hex(0x2c2330), hem: 0.16, flare: 1.0 });
                numbers(part, &mut [("hem", &mut k.hem, 0.05, 0.62), ("flare", &mut k.flare, 0.4, 1.8)])?;
                paint("color", &mut k.color)?;
                paint("trim", &mut k.trim)
            }
            "apron" => {
                only(&["color", "trim", "hem"])?;
                let k = o.apron.get_or_insert(Apron { color: hex(0xfbfaf8), trim: hex(0xffffff), hem: 0.42 });
                numbers(part, &mut [("hem", &mut k.hem, 0.10, 0.52)])?;
                paint("color", &mut k.color)?;
                paint("trim", &mut k.trim)
            }
            "no_layers" => {
                only(&[])?;
                (o.layer, o.apron, o.cape) = (None, None, None);
                Ok(())
            }
            "no_trims" => {
                only(&[])?;
                o.trims.clear();
                Ok(())
            }
            "belt" => {
                only(&["color"])?;
                paint("color", o.belt.get_or_insert(hex(0x5f4430)))
            }
            "hose" => {
                only(&["color"])?;
                if o.bottom != Bottom::Hose {
                    (o.bottom, o.bottom_color, o.socks) = (Bottom::Hose, hex(0x5b4a42), 0.0);
                }
                paint("color", &mut o.bottom_color)
            }
            "skirt" | "pants" | "shorts" => {
                only(if name == "skirt" { &["color", "pattern", "ink", "hem", "flare", "pleats"] } else { &["color", "pattern", "ink", "hem", "flare", "kind"] })?;
                let bottom = match name {
                    "skirt" => Bottom::Skirt,
                    "pants" => Bottom::Pants,
                    _ => Bottom::Shorts,
                };
                if bottom != o.bottom || o.rise > 0.0 {
                    (o.finish, o.rise) = (Ends::Tailored, 0.0);
                    if o.suits[1].is_some_and(|s| skirted(s.cut)) { o.suits[1] = None }
                    o.trims.retain(|t| !t.below(o.bottom == Bottom::Skirt));
                    (o.bottom, o.flare, o.hem) = (bottom, 1.0, if bottom == Bottom::Shorts { 0.50 } else { 0.47 });
                    o.prints.retain(|p| p.on != On::Bottom);
                    (o.smooth, o.ink[1]) = (false, None);
                }
                if let Some(a) = get("pattern") {
                    let mut all = vec![("plain", Pattern::Plain), ("plaid", Pattern::Plaid), ("stripes", Pattern::Stripes), ("hem", Pattern::Hem)];
                    all.extend(WEAVES.iter().filter(|w| !matches!(w.1, Weave::Plain | Weave::Plaid | Weave::Stripes)).map(|w| (w.0, Pattern::Woven(w.1))));
                    o.pattern = word("pattern", a, &all)?;
                }
                if let Some(a) = get("ink") {
                    o.ink[1] = Some(color("ink", a)?);
                }
                match (get("kind"), name) {
                    (None, _) => {}
                    (Some(a), "shorts") => o.finish = word("kind", a, &[("tailored", Ends::Tailored), ("cutoff", Ends::Frayed)])?,
                    (Some(a), _) => {
                        o.finish = word("kind", a, &[("tailored", Ends::Tailored), ("linen", Ends::Drawn)])?;
                        if o.finish == Ends::Drawn && get("color").is_none() { (o.bottom_color, o.flare, o.fabric[1]) = (hex(0xead6ae), 1.5, Some(crate::fabric::Fabric::Linen)) }
                    }
                }
                if o.finish == Ends::Frayed && get("color").is_none() && o.fabric[1].is_none() { (o.bottom_color, o.fabric[1]) = (hex(0x6d93c4), Some(crate::fabric::Fabric::Denim)) }
                let mut pleats = !o.smooth;
                flags(part, &mut [("pleats", &mut pleats)])?;
                (o.smooth, o.dress) = (!pleats, false);
                numbers(part, &mut [("hem", &mut o.hem, 0.04, 0.51), ("flare", &mut o.flare, 0.3, if bottom == Bottom::Skirt { 2.0 } else { 3.0 })])?;
                paint("color", &mut o.bottom_color)
            }
            "socks" => {
                only(&["color", "height"])?;
                match get("height") {
                    None => {}
                    Some(a @ Arg::Num(_)) => o.socks = number("height", a, 0.0, 0.6)?,
                    Some(a) => o.socks = word("height", a, &[("none", 0.0), ("ankle", 0.10), ("knee", 0.33), ("thigh", 0.475), ("tights", 0.60)])?,
                }
                paint("color", &mut o.sock_color)
            }
            // In place of top and bottom, and like going without them for grown-ups alone.
            "swimsuit" if matches!(get("kind"), None | Some(Arg::Text(_))) && !matches!(get("kind"), Some(Arg::Text(k)) if k != "deep") => {
                only(&["kind", "color", "trim", "pattern", "ink", "neck", "back", "straps", "legs", "window_width", "window_height", "window_drop", "seam"])?;
                self.grown(name)?;
                let o = &mut self.outfit;
                if o.swim.is_none() {
                    (o.top, o.neck, o.bottom, o.socks) = (Top::None, Neck::None, Bottom::None, 0.0);
                    o.trims.clear();
                }
                o.suits = [None; 2];
                let s = o.swim.get_or_insert(Swim { color: hex(0x35498f), trim: hex(0x35498f), window: false, cut: SwimCut::default(), weave: Weave::Plain, ink: None });
                if let Some(a) = get("color") {
                    s.color = color("color", a)?;
                    s.trim = s.color;
                }
                match get("pattern") {
                    None => {}
                    Some(Arg::Text(t)) if t == "window" => s.window = true,
                    Some(a) => { (s.window, s.weave) = (false, word("pattern", a, &WEAVES)?) }
                }
                if let Some(a) = get("ink") { s.ink = Some(color("ink", a)?) }
                // Each ends where the suit would no longer cover what it has to.
                for (slot, (k, low, high)) in s.cut.slots().into_iter().zip(SwimCut::ENDS) {
                    if let Some(a) = get(k) {
                        *slot = number(k, a, low, high)?;
                    }
                }
                paint("trim", &mut s.trim)
            }
            "trunks" if !matches!(get("kind"), Some(Arg::Text(k)) if crate::cloth::TRUNKS.contains(&&**k)) && !(get("kind").is_none() && o.suits[1].is_some_and(|s| crate::cloth::TRUNKS.contains(&s.cut))) => self.loose_trunks(part),
            "pareo" => self.pareo(part),
            "swimsuit" | "bikini_top" | "bikini_bottom" | "trunks" | "rash_guard" | "wetsuit" | "burkini" => self.close(name, part),
            "no_swimsuit" => {
                only(&[])?;
                let bare = [o.swim.take().is_some() || o.suits[0].is_some_and(|s| !crate::cloth::SWIM_BOTTOMS.contains(&s.cut)), o.suits[1].is_some()];
                let whole = o.suits[0].is_none_or(|s| crate::cloth::one_piece(s.cut));
                o.suits = [None; 2];
                if bare[0] && o.top == Top::None { (o.top, o.top_color) = (Top::Shirt, hex(0xfbfbfd)) }
                if (bare[1] || bare[0] && whole) && o.bottom == Bottom::None { (o.bottom, o.hem) = (Bottom::Shorts, 0.50) }
                Ok(())
            }
            "rubber_boots" => {
                only(&["color", "trim"])?;
                if o.shoes != Shoes::Rubber {
                    (o.shoes, o.shoe_color, o.sole_color, o.socks) = (Shoes::Rubber, hex(0xe0c040), hex(0x26262c), 0.0);
                }
                paint("trim", &mut o.sole_color)?;
                paint("color", &mut o.shoe_color)
            }
            "flip_flops" | "slides" | "strap_sandals" | "huaraches" | "espadrilles" | "water_shoes" => {
                only(&["color", "trim"])?;
                let (shoes, c, t) = match name {
                    "flip_flops" => (Shoes::Flops, 0x86c9ef, 0x2f4178),
                    "slides" => (Shoes::Slides, 0x343849, 0xfbfcff),
                    "strap_sandals" => (Shoes::Strapped, 0xead6ae, 0xa8744a),
                    "huaraches" => (Shoes::Huaraches, 0xc99561, 0xa8744a),
                    "espadrilles" => (Shoes::Espadrilles, 0xfbfcff, 0x2f4178),
                    _ => (Shoes::Water, 0x23a8a2, 0x2f4178),
                };
                if shoes != o.shoes { (o.shoes, o.shoe_color, o.boot_straps, o.socks) = (shoes, hex(c), Some(hex(t)), 0.0) }
                if let Some(a) = get("trim") { o.boot_straps = Some(color("trim", a)?) }
                paint("color", &mut o.shoe_color)
            }
            "loafers" | "sneakers" | "boots" | "turnshoes" | "riding_boots" | "sandals" => {
                only(match name { "boots" => &["color", "trim", "height"], "sandals" => &["color", "trim"], _ => &["color"] })?;
                let (shoes, c) = match name {
                    "loafers" => (Shoes::Loafers, hex(0x6b3a2a)),
                    "sneakers" => (Shoes::Sneakers, hex(0xb8443c)),
                    "turnshoes" => (Shoes::Turnshoes, hex(0x6e4a32)),
                    "riding_boots" => (Shoes::Riding, hex(0x5a3c2a)),
                    "sandals" => (Shoes::Sandals, hex(0x9a6a45)),
                    _ => (Shoes::Boots, hex(0x4a3f4f)),
                };
                if shoes != o.shoes {
                    (o.shoes, o.shoe_color) = (shoes, c);
                    o.boot_straps = (shoes == Shoes::Sandals).then(|| hex(0xb8303c));
                }
                if let Some(a) = get("height") {
                    o.boot_straps = word("height", a, &[("usual", None), ("knee", Some(hex(0xcfa978)))])?;
                }
                match (&mut o.boot_straps, get("trim")) {
                    (Some(c), _) => paint("trim", c)?,
                    (None, Some(_)) => return Err("trim= colours the straps of boots with height=\"knee\"".into()),
                    _ => {}
                }
                paint("color", &mut o.shoe_color)
            }
            // Down to the plain body. Whoever is no grown-up, in years or in form, stays
            // dressed.
            "no_top" | "no_bottom" => {
                only(&[])?;
                if !crate::body::Figure::new(self.shape.settled()).whole() {
                    return Err(format!("\"{name}\" is for the bases \"woman\" and \"man\" with grown-up measures; everyone else stays dressed"));
                }
                if name == "no_top" {
                    (o.top, o.neck) = (Top::None, Neck::None);
                } else {
                    o.bottom = Bottom::None;
                }
                Ok(())
            }
            "barefoot" => {
                only(&[])?;
                (o.shoes, o.socks) = (Shoes::None, 0.0);
                Ok(())
            }
            "bow" | "tie" | "scarf" | "no_neckwear" => {
                only(if name == "bow" { &["color", "size"] } else { &["color"] })?;
                o.neck = match name {
                    "bow" => Neck::Bow,
                    "tie" => Neck::Tie,
                    "scarf" => Neck::Scarf,
                    _ => Neck::None,
                };
                numbers(part, &mut [("size", &mut o.neck_size, 0.5, 2.0)])?;
                paint("color", &mut o.neck_color)
            }
            "no_extras" => {
                only(&[])?;
                self.extras.clear();
                Ok(())
            }
            _ if THINGS.iter().any(|t| t.0 == name) => {
                let (slot, kinds) = THINGS.iter().enumerate().find(|(_, t)| t.0 == name).map(|(i, t)| (i, t.1)).expect("a thing");
                let mut keys = vec!["color", "trim", "size"];
                if kinds.len() > 1 {
                    keys.push("kind");
                }
                if matches!(name, "flower" | "hairpins" | "eyepatch" | "sunglasses" | "goggles" | "snorkel") {
                    keys.push("at");
                }
                if name == "gloves" {
                    keys.push("height");
                }
                only(&keys)?;
                let was = self.extras.iter().position(|e| e.slot() == slot);
                let what = match get("kind") {
                    Some(a) => word("kind", a, kinds)?,
                    None => was.map_or(kinds[0].1, |i| self.extras[i].what),
                };
                // Another kind brings its own colours; the same one is only adjusted.
                let mut e = was.map(|i| self.extras[i]).filter(|e| e.what == what).unwrap_or(Worn { what, color: None, trim: None, size: 1.0, height: 0.90, right: false, up: false });
                for (k, slot) in [("color", &mut e.color), ("trim", &mut e.trim)] {
                    if let Some(a) = get(k) {
                        *slot = Some(color(k, a)?);
                    }
                }
                numbers(part, &mut [("size", &mut e.size, 0.5, 1.6)])?;
                if let Some(a) = get("at").filter(|_| matches!(name, "sunglasses" | "goggles" | "snorkel")) {
                    e.up = word("at", a, &[("eyes", false), ("head", true)])?;
                    // Only one thing is worn before the eyes.
                } else if let Some(a) = get("at") {
                    e.right = word("at", a, &[("left", false), ("right", true)])?;
                }
                match get("height") {
                    None => {}
                    Some(a @ Arg::Num(_)) => e.height = number("height", a, 0.25, 0.95)?,
                    Some(a) => e.height = word("height", a, &[("wrist", 0.90), ("elbow", 0.60), ("long", 0.30)])?,
                }
                match was {
                    Some(i) => self.extras[i] = e,
                    None => self.extras.push(e),
                }
                // Only one pair is worn before the eyes.
                const PAIRS: [&str; 3] = ["sunglasses", "goggles", "snorkel"];
                if PAIRS.contains(&name) {
                    self.glasses = None;
                    self.extras.retain(|e| THINGS[e.slot()].0 == name || !PAIRS.contains(&THINGS[e.slot()].0));
                }
                Ok(())
            }
            "glasses" | "hair_bow" => {
                only(&["color"])?;
                let mut c = if name == "glasses" { hex(0x2a2a33) } else { o.neck_color };
                paint("color", &mut c)?;
                *(if name == "glasses" { &mut self.glasses } else { &mut self.hair_bow }) = Some(c);
                Ok(())
            }
            _ => {
                only(&[])?;
                self.cat_ears = true;
                Ok(())
            }
        }
    }

    /// Measures that fall outside what well-made figures of this kind have.
    pub fn odd_proportions(&self) -> Vec<String> {
        let f = crate::body::Figure::new(self.shape);
        let (legs, heads) = (f.y(0.575) / self.shape.height, self.shape.heads);
        let mut out = Vec::new();
        let (low, high) = if heads < 5.5 { (0.40, 0.52) } else { (0.485, 0.565) };
        if !(low..=high).contains(&legs) {
            out.push(format!("legs are {legs:.2} of the height, usual is {low}-{high} for {heads} heads: change body(legs=)"));
        }
        if !(5.5..=7.8).contains(&heads) {
            out.push(format!("{heads} heads tall reads as a {}: 6-7.5 is usual", if heads < 5.5 { "child" } else { "giant" }));
        }
        let (s, most) = (self.shape, crate::body::Figure::fullest(&self.shape));
        if s.bust.max(s.glutes) > most {
            out.push(format!("bust= and glutes= above {most} need a grown-up: base \"woman\" with 6.8 heads and 1.5 m or more"));
        }
        let tall = self.face.eye_height / self.face.eye_width;
        // The tallest named shape stays below this.
        if tall > 1.48 {
            out.push("eyes are taller than wide and look startled: lower eyes(height=) or raise eyes(lid=)".into());
        }
        out
    }
}

/// The model bent into a named pose with a named face; `grips` are the hands that hold something.
pub fn shown(m: &Model, pose: &str, face: &str, grips: &[&str]) -> Result<Model, String> {
    looking(m, pose, face, grips, [0.0; 2])
}

/// The same with the eyes turned, see [`pose::look`].
pub fn looking(m: &Model, pose: &str, face: &str, grips: &[&str], to: [f64; 2]) -> Result<Model, String> {
    handed(m, pose, face, grips, [""; 2], to)
}

/// The same with a shape for the left and the right hand, see [`pose::HANDS`]; "" leaves a hand as
/// the pose has it.
pub fn handed(m: &Model, pose: &str, face: &str, grips: &[&str], hands: [&str; 2], to: [f64; 2]) -> Result<Model, String> {
    standing(m, &Stand { pose, face, grips, hands, look: to, joints: &[], taken: &[] }).map(|s| s.0)
}

/// How a character is to stand and look.
pub struct Stand<'a> {
    pub pose: &'a str,
    /// One expression, or several with how much of each.
    pub face: &'a str,
    /// Hands that hold something.
    pub grips: &'a [&'a str],
    pub hands: [&'a str; 2],
    pub look: [f64; 2],
    /// Bones turned by hand, and what is taken somewhere.
    pub joints: &'a [(String, [f64; 3])],
    pub taken: &'a [(String, Vec3)],
}

/// The model as it is asked to stand, and the pose that makes it do so.
pub fn standing(m: &Model, s: &Stand) -> Result<(Model, pose::Pose), String> {
    let (pose, mut p) = pose::read(m, s.pose)?;
    let looks = crate::faces::mix(s.face)?;
    if let Some((n, _)) = looks.iter().find(|(n, _)| n != "calm" && !m.shapes.iter().any(|s| s.name == n)) {
        return Err(format!("face=\"{n}\" is not one of {}", FACES.join("|")));
    }
    let looks: Vec<(&str, f64)> = looks.iter().map(|(n, k)| (n.as_str(), *k)).collect();
    for (side, name) in ["left", "right"].into_iter().zip(s.hands).filter(|h| !h.1.is_empty()) {
        if !pose::hand(&mut p, side, name) {
            return Err(format!("hands=\"{name}\" is not one of {}", pose::HANDS.map(|h| h.0).join("|")));
        }
    }
    for g in s.grips {
        pose::grip(&mut p, g);
    }
    pose::look(&mut p, s.look);
    for (bone, turns) in s.joints {
        p.retain(|(n, _)| n != bone);
        p.push((bone.clone(), *turns));
    }
    let mut out = m.posed(&p, &looks);
    for (grip, goal) in s.taken {
        // Places are told on the figure as it stands on the floor.
        let hips = |b: &[crate::model::Bone]| b.iter().find(|b| b.name == "hips").map_or(Vec3::ZERO, |b| b.at);
        // It may stand on the other foot afterwards, so it is done twice.
        for _ in 0..2 {
            let sunk = m.stance(&p).1.first().copied().unwrap_or(Vec3::ZERO) - hips(&out.bones);
            p = crate::reach::solve(m, &p, grip, *goal + sunk)?;
            out = m.posed(&p, &looks);
        }
    }
    // Arms that hang beside wide hips or a wide skirt swing out until the hands are clear of them.
    let own = s.joints.iter().any(|j| j.0.contains("Arm") || j.0.contains("Shoulder")) || s.pose.contains("Arm") || !s.taken.is_empty();
    if matches!(pose, "stand" | "relaxed" | "walk" | "casual") && !own {
        for _ in 0..3 {
            let turn = ["left", "right"].map(|side| into_hips(&out, side));
            if turn == [0.0; 2] {
                break;
            }
            p.push(("leftUpperArm".into(), [0.0, 0.0, turn[0]]));
            p.push(("rightUpperArm".into(), [0.0, 0.0, -turn[1]]));
            out = m.posed(&p, &looks);
        }
    }
    Ok((out, p))
}

/// How many degrees an arm must rise for its hand to leave what is worn round the hips.
fn into_hips(m: &Model, side: &str) -> f64 {
    let at = |n: &str| m.bones.iter().find(|b| b.name == format!("{side}{n}")).map(|b| b.at);
    let (Some(top), Some(wrist), Some(palm), Some(tip)) = (at("UpperArm"), at("Hand"), at("MiddleProximal"), at("MiddleDistal")) else { return 0.0 };
    let sign = if side == "left" { 1.0 } else { -1.0 };
    let mut deep = 0.0_f64;
    for q in [wrist, palm, tip] {
        for g in m.parts.iter().filter(|p| matches!(p.name, "skirt" | "trousers" | "coat_skirt")).map(|p| &p.mesh) {
            for t in g.triangles() {
                let c = t.map(|i| g.pos[i as usize]);
                // Where the edges of the cloth cross the height of the hand, beside it.
                for (a, b) in [(c[0], c[1]), (c[1], c[2]), (c[2], c[0])] {
                    if (a.y - q.y) * (b.y - q.y) < 0.0 {
                        let e = a.lerp(b, (q.y - a.y) / (b.y - a.y));
                        if (e.z - q.z).abs() < 0.045 && e.x * sign > 0.0 {
                            // Half a hand is about two centimetres thick.
                            deep = deep.max((e.x - q.x) * sign + 0.022);
                        }
                    }
                }
            }
        }
    }
    if deep > 0.0 { (deep / (top - palm).len().max(0.1)).atan().to_degrees().min(14.0) } else { 0.0 }
}

/// Leave out what a look at one part does not need.
pub fn keep(m: &mut Model, show: &str) -> Result<(), String> {
    let head = ["face", "neck", "eye_white", "iris", "eye_shine", "lash", "brow", "lid_line", "mouth"];
    let hair = [
        "hair", "hair_cut", "hair_ties", "hair_gold", "hair_pearls", "hair_bow", "cat_ears", "hat", "hat_brim", "hat_band", "hat_bow", "hat_buckle", "headband", "ruffled_band", "flower", "flower_two", "flower_heart", "ears", "horns", "halo",
        "headphones", "hairpins", "earrings", "eyepatch", "eyepatch_band",
    ];
    let of_hair = |n: &str| hair.contains(&n) || crate::character::DYED.contains(&n);
    let wanted = |n: &str| match show {
        "all" => true,
        "body" => matches!(n, "body" | "tan_lines") || head.contains(&n),
        "bald" => head.contains(&n),
        "head" => n == "glasses" || head.contains(&n) || of_hair(n),
        _ => !of_hair(n) && !head.contains(&n) && !matches!(n, "body" | "tan_lines"),
    };
    if !SHOWS.contains(&show) {
        return Err(format!("show=\"{show}\" is not one of {}", SHOWS.join("|")));
    }
    m.parts.retain(|p| wanted(p.name));
    Ok(())
}
