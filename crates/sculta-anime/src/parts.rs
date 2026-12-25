//! A character put together from parts. Every part has its own measures, a later part changes only
//! what it names, and each can be looked at on its own.

use crate::character::Character;
use crate::cloth::{Bottom, Coat, Neck, Pattern, Shoes, Top};
use crate::hair::{Bangs, Extra, Tails};
use crate::model::Model;
use crate::paint::{hex, mix3, times, Rgb};
use crate::pose;
use crate::traced::{Mark, Panel, Side, Traced};

/// A value as the caller wrote it.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    Num(f64),
    Text(String),
    Flag(bool),
    Color(Rgb),
    /// Rows of two or three numbers: an outline, or the widths of a volume.
    Points(Vec<[f64; 3]>),
}

/// One call such as `eyes("cat", gap=1.05)`: its name, the word in front and the keywords.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub kind: &'static str,
    pub word: Option<String>,
    pub args: Vec<(String, Arg)>,
}

/// Parts, the words they start with and their keywords.
pub const KINDS: [(&str, &[&str], &[&str]); 16] = [
    ("body", &[], &["height", "heads", "legs", "shoulders", "chest", "waist", "hips", "arms", "arm_width", "leg_width", "hands", "feet", "neck", "male", "skin"]),
    ("head", &[], &["width", "depth", "crown", "cheeks", "jaw", "chin", "point", "ears", "blush"]),
    ("eyes", &["round", "gentle", "sharp", "sleepy", "cat"], &["color", "width", "height", "gap", "y", "tilt", "lid", "iris", "pupil", "shine", "lash", "lash_color"]),
    ("brows", &[], &["color", "size", "y", "tilt"]),
    ("nose", &[], &["size", "y"]),
    ("mouth", &[], &["width", "y"]),
    ("hair", &["bob", "short", "long", "hime", "wavy", "spiky", "messy", "twin_tails", "low_twin", "ponytail", "buns", "traced"], &["color", "tips", "shine", "volume", "spiky", "curl", "wave", "ahoge", "seed", "mass", "inside", "ink", "line"]),
    ("bangs", &["straight", "swept", "parted", "spiky", "none"], &["length", "width", "sweep"]),
    ("sidelocks", &[], &["length", "width"]),
    ("hairback", &[], &["length", "width"]),
    ("tails", &["none", "twin", "low_twin", "pony", "buns"], &["length", "width", "y"]),
    ("lock", &[], &["angle", "length", "width", "sweep", "lift", "curl"]),
    ("panel", &["front", "back", "free"], &["points", "lift", "puff", "depth", "color"]),
    ("mark", &["front", "back"], &["points", "color"]),
    ("wear", &GARMENTS, &["color", "trim", "sleeves", "fit", "hem", "pattern", "flare", "height", "size"]),
    ("prop", &[], &[]),
];

const GARMENTS: [&str; 24] = [
    "sailor", "shirt", "tshirt", "sweater", "hoodie", "blazer", "tunic", "coat", "no_coat", "belt", "skirt", "pants", "shorts", "socks", "loafers", "sneakers", "boots", "bow", "tie", "scarf",
    "no_neckwear", "glasses", "cat_ears", "hair_bow",
];

pub const BASES: [&str; 5] = ["girl", "boy", "woman", "man", "chibi"];
pub const FACES: [&str; 8] = ["calm", "happy", "angry", "sad", "relaxed", "surprised", "blink", "aa"];
/// What `show=` can leave on the page.
pub const SHOWS: [&str; 5] = ["all", "body", "bald", "head", "clothes"];

pub fn kind(name: &str) -> Option<&'static (&'static str, &'static [&'static str], &'static [&'static str])> {
    KINDS.iter().find(|k| k.0 == name)
}

impl Part {
    /// Check a call. The word may be left out.
    pub fn new(name: &str, word: Option<String>, args: Vec<(String, Arg)>) -> Result<Self, String> {
        let (kind, words, keys) = kind(name).ok_or_else(|| format!("unknown part {name}"))?;
        if let Some(w) = &word {
            if !words.contains(&w.as_str()) {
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

fn outline(part: &Part) -> Result<Vec<[f64; 2]>, String> {
    match part.args.iter().find(|a| a.0 == "points").map(|a| &a.1) {
        Some(Arg::Points(p)) if (3..=1024).contains(&p.len()) && p.iter().all(|p| p[0].abs() < 4.0 && p[1].abs() < 4.0) => Ok(p.iter().map(|p| [p[0], p[1]]).collect()),
        _ => Err("points= takes 3 to 1024 (x, y) points in head heights, y up from the chin".into()),
    }
}

fn side(name: Option<&str>) -> Side {
    match name {
        Some("back") => Side::Back,
        Some("free") => Side::Free,
        _ => Side::Front,
    }
}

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
            (s.height, s.heads) = (1.66, 7.0);
            (f.eye_height, f.eye_width, f.chin, f.blush, f.brow_size) = (0.88, 0.98, 1.06, 0.20, 1.1);
            (o.top, o.neck) = (Top::Shirt, Neck::None);
        }
        "boy" | "man" => {
            let man = name == "man";
            (s.height, s.heads, s.male) = if man { (1.80, 7.3, 1.0) } else { (1.70, 6.8, 0.75) };
            (f.eye_height, f.eye_width, f.lash_size, f.brow_size) = if man { (0.74, 0.95, 0.70, 1.7) } else { (0.88, 0.97, 0.80, 1.4) };
            (f.jaw, f.chin, f.blush, f.nose) = if man { (1.09, 1.14, 0.0, 1.1) } else { (1.04, 1.05, 0.12, 1.0) };
            (h.color, h.tips) = (hex(0x3b3b45), hex(0x54545f));
            (h.bangs, h.back, h.sides, h.spiky, h.volume) = (Bangs::Swept, 0.42, 0.30, 0.45, 0.5);
            (o.top, o.neck, o.bottom, o.bottom_color) = (Top::Shirt, Neck::None, Bottom::Pants, hex(0x39435c));
            (o.shoes, o.shoe_color, o.socks, o.sock_color) = (Shoes::Sneakers, hex(0xb8443c), 0.10, hex(0xfafafa));
        }
        "chibi" => {
            (s.height, s.heads, s.legs, s.leg_width, s.arm_width, s.hands, s.feet) = (1.0, 3.0, 0.92, 1.12, 1.10, 1.12, 1.15);
            (f.eye_height, f.eye_width, f.eye_gap, f.eye_y, f.iris_size) = (1.50, 1.24, 1.06, -2.5, 1.02);
            (f.nose, f.mouth_y, f.cheeks, f.chin, f.point, f.blush) = (0.5, -0.8, 1.05, 0.88, 0.3, 0.6);
        }
        _ => return Err(format!("\"{name}\" is not one of {}", BASES.join("|"))),
    }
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
        let (s, f, h) = (&mut self.shape, &mut self.face, &mut self.hair);
        match part.kind {
            "body" => {
                numbers(part, &mut [
                    ("height", &mut s.height, 0.3, 2.5),
                    ("heads", &mut s.heads, 2.4, 8.5),
                    ("legs", &mut s.legs, 0.6, 1.25),
                    ("shoulders", &mut s.shoulders, 0.7, 1.4),
                    ("chest", &mut s.chest, 0.8, 1.3),
                    ("waist", &mut s.waist, 0.7, 1.5),
                    ("hips", &mut s.hips, 0.8, 1.3),
                    ("arms", &mut s.arms, 0.7, 1.3),
                    ("arm_width", &mut s.arm_width, 0.6, 1.8),
                    ("leg_width", &mut s.leg_width, 0.6, 1.6),
                    ("hands", &mut s.hands, 0.6, 1.6),
                    ("feet", &mut s.feet, 0.6, 1.6),
                    ("neck", &mut s.neck, 0.7, 1.5),
                    ("male", &mut s.male, 0.0, 1.0),
                ])?;
                paint("skin", &mut f.skin)
            }
            "head" => numbers(part, &mut [
                ("width", &mut f.width, 0.8, 1.2),
                ("depth", &mut f.depth, 0.8, 1.2),
                ("crown", &mut f.crown, 0.8, 1.25),
                ("cheeks", &mut f.cheeks, 0.85, 1.2),
                ("jaw", &mut f.jaw, 0.8, 1.25),
                ("chin", &mut f.chin, 0.6, 1.5),
                ("point", &mut f.point, 0.0, 1.0),
                ("ears", &mut f.ears, 0.5, 1.6),
                ("blush", &mut f.blush, 0.0, 1.0),
            ]),
            "eyes" => {
                if let Some(w) = name {
                    (f.eye_width, f.eye_height, f.eye_tilt, f.lid, f.lash_size) = match w {
                        "round" => (1.02, 1.16, 0.0, 0.0, 1.0),
                        "gentle" => (1.03, 1.05, -4.5, 0.04, 1.0),
                        "sharp" => (1.06, 0.82, 5.0, 0.06, 1.05),
                        "sleepy" => (1.05, 0.95, -4.0, 0.28, 1.05),
                        _ => (1.06, 1.02, 7.0, 0.0, 1.2),
                    };
                }
                numbers(part, &mut [
                    ("width", &mut f.eye_width, 0.6, 1.5),
                    ("height", &mut f.eye_height, 0.5, 1.9),
                    ("gap", &mut f.eye_gap, 0.8, 1.25),
                    ("y", &mut f.eye_y, -6.0, 6.0),
                    ("tilt", &mut f.eye_tilt, -15.0, 15.0),
                    ("lid", &mut f.lid, 0.0, 0.7),
                    ("iris", &mut f.iris_size, 0.6, 1.3),
                    ("pupil", &mut f.pupil, 0.3, 1.8),
                    ("shine", &mut f.shine, 0.0, 1.8),
                    ("lash", &mut f.lash_size, 0.3, 1.8),
                ])?;
                paint("color", &mut f.iris)?;
                paint("lash_color", &mut f.lash)
            }
            "brows" => {
                numbers(part, &mut [("size", &mut f.brow_size, 0.0, 3.0), ("y", &mut f.brow_y, -5.0, 6.0), ("tilt", &mut f.brow_tilt, -25.0, 25.0)])?;
                paint("color", &mut f.brow)
            }
            "nose" => numbers(part, &mut [("size", &mut f.nose, 0.0, 1.8), ("y", &mut f.nose_y, -4.0, 4.0)]),
            "mouth" => numbers(part, &mut [("width", &mut f.mouth, 0.5, 1.8), ("y", &mut f.mouth_y, -4.0, 4.0)]),
            "hair" => {
                if let Some(w) = name {
                    (h.spiky, h.wave, h.curl, h.volume, h.tails) = (0.0, 0.0, 1.0, 0.35, Tails::None);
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
                        _ => (Bangs::Straight, 0.66, 0.66),
                    };
                    h.traced = (w == "traced").then(|| Traced::new(h));
                    match w {
                        "short" => (h.spiky, h.volume) = (0.45, 0.5),
                        "wavy" => (h.wave, h.volume) = (1.0, 0.6),
                        "spiky" => (h.spiky, h.volume) = (1.0, 0.7),
                        "messy" => (h.spiky, h.volume) = (0.65, 0.7),
                        "twin_tails" => (h.tails, h.tail_length) = (Tails::Twin, 2.0),
                        "low_twin" => (h.tails, h.tail_length) = (Tails::LowTwin, 1.3),
                        "ponytail" => (h.tails, h.tail_length, h.tail_width) = (Tails::Pony, 1.8, 1.2),
                        "buns" => h.tails = Tails::Buns,
                        _ => {}
                    }
                }
                if let Some(a) = get("color") {
                    h.color = color("color", a)?;
                    h.tips = mix3(h.color, [1.0, 0.95, 0.92], 0.18);
                    f.brow = mix3(h.color, [0.62, 0.50, 0.46], 0.35);
                    f.lash = mix3(times(h.color, 0.22), hex(0x3a2830), 0.75);
                }
                paint("tips", &mut h.tips)?;
                numbers(part, &mut [
                    ("shine", &mut h.shine, 0.0, 1.0),
                    ("volume", &mut h.volume, 0.0, 2.0),
                    ("spiky", &mut h.spiky, 0.0, 1.0),
                    ("curl", &mut h.curl, -2.0, 2.0),
                    ("wave", &mut h.wave, 0.0, 1.5),
                ])?;
                if let Some(a) = get("seed") {
                    h.seed = number("seed", a, 0.0, 1e6)? as i64;
                }
                match get("ahoge") {
                    None => {}
                    Some(Arg::Flag(b)) => h.ahoge = *b,
                    Some(_) => return Err("ahoge= takes true or false".into()),
                }
                let own = ["mass", "inside", "ink", "line"].into_iter().find(|k| get(k).is_some());
                let Some(t) = &mut h.traced else {
                    return own.map_or(Ok(()), |k| Err(format!("{k}= belongs to hair(\"traced\")")));
                };
                if name.is_some() && get("color").is_some() {
                    let fresh = Traced { mass: Vec::new(), panels: Vec::new(), marks: Vec::new(), ..Traced::new(&crate::hair::Hair { color: h.color, ..Default::default() }) };
                    *t = fresh;
                }
                match get("mass") {
                    None => {}
                    Some(Arg::Points(p)) if (2..=256).contains(&p.len()) && p.iter().all(|r| r[1] < r[2]) && p.windows(2).all(|w| w[0][0] < w[1][0]) => t.mass.clone_from(p),
                    Some(_) => return Err("mass= takes rows (y, left, right) from the lowest to the highest, left below right".into()),
                }
                numbers(part, &mut [("line", &mut t.line, 0.0, 0.05)])?;
                paint("inside", &mut t.inside)?;
                paint("ink", &mut t.ink)
            }
            "panel" | "mark" => {
                let points = outline(part)?;
                let side = side(name);
                let Some(t) = &mut h.traced else { return Err("goes on hair(\"traced\"), which must come first".into()) };
                if t.panels.len() + t.marks.len() >= 512 {
                    return Err("at most 512 panels and marks".into());
                }
                if part.kind == "mark" {
                    let mut c = t.ink;
                    paint("color", &mut c)?;
                    t.marks.push(Mark { side, outline: points, color: c });
                    return Ok(());
                }
                let mut p = Panel { side, outline: points, lift: 0.0, puff: 0.015, depth: 0.0, color: None };
                numbers(part, &mut [("lift", &mut p.lift, 0.0, 0.3), ("puff", &mut p.puff, 0.0, 0.2), ("depth", &mut p.depth, -1.0, 1.0)])?;
                if let Some(a) = get("color") {
                    p.color = Some(color("color", a)?);
                }
                t.panels.push(p);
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
                        _ => Tails::Buns,
                    };
                }
                numbers(part, &mut [("length", &mut h.tail_length, 0.4, 4.5), ("width", &mut h.tail_width, 0.4, 2.5), ("y", &mut h.tail_y, -0.5, 0.2)])
            }
            "lock" => {
                let mut x = Extra { angle: 0.0, length: 0.3, width: 0.05, sweep: 0.0, lift: 0.0, curl: 1.0 };
                numbers(part, &mut [
                    ("angle", &mut x.angle, -360.0, 360.0),
                    ("length", &mut x.length, -0.4, 4.5),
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
            "wear" => self.dress(name.unwrap_or_default(), part),
            _ => Ok(()),
        }
    }

    fn dress(&mut self, name: &str, part: &Part) -> Result<(), String> {
        let get = |k: &str| part.args.iter().find(|a| a.0 == k).map(|a| &a.1);
        let only = |keys: &[&str]| match part.args.iter().find(|a| !keys.contains(&a.0.as_str())) {
            Some((k, _)) if keys.is_empty() => Err(format!("\"{name}\" takes no {k}=")),
            Some((k, _)) => Err(format!("\"{name}\" takes no {k}= (valid: {})", keys.join(", "))),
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
            "sailor" | "shirt" | "tshirt" | "sweater" | "hoodie" | "blazer" | "tunic" => {
                only(&["color", "trim", "sleeves", "fit", "hem"])?;
                let top = match name {
                    "sailor" => Top::Sailor,
                    "shirt" => Top::Shirt,
                    "tshirt" => Top::TShirt,
                    "sweater" => Top::Sweater,
                    "hoodie" => Top::Hoodie,
                    "tunic" => Top::Tunic,
                    _ => Top::Blazer,
                };
                // A new garment brings its own colours and neck; the same one is only adjusted.
                if top != o.top {
                    (o.top, o.fit, o.top_hem, o.sleeve) = (top, 1.0, 0.0, 0.97);
                    (o.top_color, o.trim, o.neck) = match top {
                        Top::Sailor => (hex(0xfbfbfd), hex(0x33457c), Neck::Bow),
                        Top::Shirt => (hex(0xfbfbfd), hex(0xffffff), Neck::None),
                        Top::TShirt => (hex(0xf2f2f4), hex(0x5a78b8), Neck::None),
                        Top::Sweater => (hex(0xf2dfc0), hex(0x7a3b4a), Neck::Bow),
                        Top::Hoodie => (hex(0xe8a05a), hex(0xfff3e0), Neck::None),
                        Top::Tunic => (hex(0x3d3733), hex(0xeee6da), Neck::None),
                        Top::Blazer => (hex(0x2f3a5f), hex(0xb03040), Neck::Tie),
                    };
                    if top == Top::TShirt {
                        o.sleeve = 0.32;
                    }
                }
                match get("sleeves") {
                    None => {}
                    Some(Arg::Text(t)) if t == "short" => o.sleeve = 0.32,
                    Some(Arg::Text(t)) if t == "long" => o.sleeve = 0.97,
                    Some(a @ Arg::Num(_)) => o.sleeve = number("sleeves", a, 0.2, 1.0)?,
                    Some(_) => return Err("sleeves= takes \"short\", \"long\" or a share of the arm from 0.2 to 1".into()),
                }
                numbers(part, &mut [("fit", &mut o.fit, 0.4, 2.5), ("hem", &mut o.top_hem, 0.58, 0.74)])?;
                paint("trim", &mut o.trim)?;
                paint("color", &mut o.top_color)
            }
            "coat" => {
                only(&["color", "trim", "fit", "hem", "flare", "pattern"])?;
                let c = o.coat.get_or_insert(Coat { color: hex(0x6f7486), trim: hex(0x2b2927), fit: 1.0, hem: 0.20, flare: 1.0, flap: false });
                if let Some(a) = get("pattern") {
                    c.flap = word("pattern", a, &[("plain", false), ("flap", true)])?;
                }
                numbers(part, &mut [("fit", &mut c.fit, 0.7, 1.6), ("hem", &mut c.hem, 0.12, 0.50), ("flare", &mut c.flare, 0.3, 2.0)])?;
                paint("trim", &mut c.trim)?;
                paint("color", &mut c.color)
            }
            "no_coat" => {
                only(&[])?;
                o.coat = None;
                Ok(())
            }
            "belt" => {
                only(&["color"])?;
                paint("color", o.belt.get_or_insert(hex(0x5f4430)))
            }
            "skirt" | "pants" | "shorts" => {
                only(&["color", "pattern", "hem", "flare"])?;
                let bottom = match name {
                    "skirt" => Bottom::Skirt,
                    "pants" => Bottom::Pants,
                    _ => Bottom::Shorts,
                };
                if bottom != o.bottom {
                    (o.bottom, o.flare, o.hem) = (bottom, 1.0, if bottom == Bottom::Shorts { 0.50 } else { 0.47 });
                }
                if let Some(a) = get("pattern") {
                    o.pattern = word("pattern", a, &[("plain", Pattern::Plain), ("plaid", Pattern::Plaid), ("stripes", Pattern::Stripes), ("hem", Pattern::Hem)])?;
                }
                numbers(part, &mut [("hem", &mut o.hem, 0.08, 0.51), ("flare", &mut o.flare, 0.5, 2.0)])?;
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
            "loafers" | "sneakers" | "boots" => {
                only(if name == "boots" { &["color", "trim", "height"] } else { &["color"] })?;
                let (shoes, c) = match name {
                    "loafers" => (Shoes::Loafers, hex(0x6b3a2a)),
                    "sneakers" => (Shoes::Sneakers, hex(0xb8443c)),
                    _ => (Shoes::Boots, hex(0x4a3f4f)),
                };
                if shoes != o.shoes {
                    (o.shoes, o.shoe_color) = (shoes, c);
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
        let (low, high) = if heads < 4.0 { (0.28, 0.42) } else if heads < 5.5 { (0.40, 0.52) } else { (0.485, 0.565) };
        if !(low..=high).contains(&legs) {
            out.push(format!("legs are {legs:.2} of the height, usual is {low}-{high} for {heads} heads: change body(legs=)"));
        }
        if heads > 4.0 && !(5.5..=7.8).contains(&heads) {
            out.push(format!("{heads} heads tall reads as a {}: 6-7.5 is usual", if heads < 5.5 { "child or a chibi" } else { "giant" }));
        }
        let tall = self.face.eye_height / self.face.eye_width;
        if heads > 4.0 && tall > 1.25 {
            out.push("eyes are taller than wide and look startled: lower eyes(height=) or raise eyes(lid=)".into());
        }
        out
    }
}

/// The model bent into a named pose with a named face; `grips` are the hands that hold something.
pub fn shown(m: &Model, pose: &str, face: &str, grips: &[&str]) -> Result<Model, String> {
    let mut p = pose::named(pose).ok_or_else(|| format!("pose=\"{pose}\" is not one of {}", pose::POSES.join("|")))?;
    if !FACES.contains(&face) {
        return Err(format!("face=\"{face}\" is not one of {}", FACES.join("|")));
    }
    for g in grips {
        pose::grip(&mut p, g);
    }
    Ok(m.posed(&p, &[(face, 1.0)]))
}

/// Leave out what a look at one part does not need.
pub fn keep(m: &mut Model, show: &str) -> Result<(), String> {
    let head = ["face", "eye_white", "iris", "lash", "brow", "lid_line", "mouth"];
    let hair = ["hair", "hair_cut", "hair_ties", "hair_bow", "cat_ears"];
    let wanted = |n: &str| match show {
        "all" => true,
        "body" | "bald" => n == "body" || head.contains(&n),
        "head" => n == "body" || n == "glasses" || head.contains(&n) || hair.contains(&n),
        _ => !hair.contains(&n) && !head.contains(&n) && n != "body",
    };
    if !SHOWS.contains(&show) {
        return Err(format!("show=\"{show}\" is not one of {}", SHOWS.join("|")));
    }
    m.parts.retain(|p| wanted(p.name));
    if matches!(show, "bald" | "head") {
        // Only the neck of the body, so that the head fills the picture.
        let face = m.parts.iter().find(|p| p.name == "face").map(|p| p.mesh.pos.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.y), r.1.max(p.y))));
        let floor = face.map_or(f64::MIN, |(low, high)| low - 0.30 * (high - low));
        for p in m.parts.iter_mut().filter(|p| p.name == "body") {
            // The cut shows skin, not the inside of the ink line.
            (m.toons[p.toon].line, m.toons[p.toon].double_sided) = (0.0, true);
            let g = &mut p.mesh;
            let quads = std::mem::take(&mut g.quads);
            g.quads = quads.into_iter().filter(|q| q.iter().all(|i| g.pos[*i as usize].y > floor)).collect();
            // Points nothing uses any more must not count for the frame.
            let top = g.quads.first().map(|q| g.pos[q[0] as usize]);
            let mut used = vec![false; g.pos.len()];
            g.quads.iter().flatten().for_each(|i| used[*i as usize] = true);
            if let Some(top) = top {
                g.pos.iter_mut().zip(used).filter(|(_, u)| !u).for_each(|(p, _)| *p = top);
            }
        }
    }
    Ok(())
}
