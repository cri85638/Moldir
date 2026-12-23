//! A character from names and numbers: what the `character(...)` call of the language accepts.

use crate::character::Character;
use crate::cloth::{Bottom, Neck, Pattern, Shoes, Top};
use crate::hair::{Bangs, Tails};
use crate::model::Model;
use crate::paint::{hex, mix3, times, Rgb};
use crate::pose;

/// A value as the caller wrote it.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    Num(f64),
    Text(String),
    Flag(bool),
    Color(Rgb),
}

/// A character ready to build, with the pose and the face it is shown in.
#[derive(Debug, Clone)]
pub struct Described {
    pub character: Character,
    pub pose: String,
    pub face: String,
}

pub const BASES: [&str; 5] = ["girl", "boy", "woman", "man", "chibi"];
const HAIR: [&str; 11] = ["bob", "short", "long", "hime", "wavy", "spiky", "messy", "twin_tails", "low_twin", "ponytail", "buns"];
const EYES: [&str; 4] = ["round", "sharp", "sleepy", "cat"];
pub const FACES: [&str; 8] = ["calm", "happy", "angry", "sad", "relaxed", "surprised", "blink", "aa"];

/// Every keyword, in the order they are explained.
pub const KEYS: [&str; 44] = [
    "name", "height", "heads", "skin", "eyes", "eye_shape", "eye_size", "blush", "brow", "hair", "hair_color", "tips", "bangs", "back", "sides",
    "tail", "spiky", "curl", "wave", "volume", "ahoge", "seed", "top", "top_color", "trim", "sleeves", "bottom", "bottom_color", "pattern", "hem",
    "socks", "sock_color", "shoes", "shoe_color", "neck", "neck_color", "glasses", "cat_ears", "hair_bow", "pose", "face", "wear", "at", "rot",
];

/// Keywords the caller deals with, because they need meshes or place the finished part.
pub const OUTSIDE: [&str; 3] = ["wear", "at", "rot"];

fn pick<T: Copy>(key: &str, a: &Arg, names: &[(&str, T)]) -> Result<T, String> {
    let list = || names.iter().map(|n| n.0).collect::<Vec<_>>().join("|");
    match a {
        Arg::Text(t) => names.iter().find(|n| n.0 == t.as_str()).map(|n| n.1).ok_or_else(|| format!("{key}=\"{t}\" is not one of {}", list())),
        _ => Err(format!("{key}= takes one of {}", list())),
    }
}

fn number(key: &str, a: &Arg, low: f64, high: f64) -> Result<f64, String> {
    match a {
        Arg::Num(n) if (low..=high).contains(n) => Ok(*n),
        Arg::Num(n) => Err(format!("{key}={n} is outside {low}..{high}")),
        _ => Err(format!("{key}= takes a number from {low} to {high}")),
    }
}

fn flag(key: &str, a: &Arg) -> Result<bool, String> {
    match a {
        Arg::Flag(b) => Ok(*b),
        _ => Err(format!("{key}= takes true or false")),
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

/// `true` for the default colour, a colour, or `false` for none.
fn maybe(key: &str, a: &Arg, default: Rgb) -> Result<Option<Rgb>, String> {
    match a {
        Arg::Flag(b) => Ok(b.then_some(default)),
        _ => color(key, a).map(Some),
    }
}

/// Read a description. `args` are the keywords as written; the order does not matter.
pub fn describe(base: &str, args: &[(String, Arg)]) -> Result<Described, String> {
    if let Some((k, _)) = args.iter().find(|(k, _)| !KEYS.contains(&k.as_str())) {
        return Err(format!("unknown keyword {k}= (valid: {})", KEYS.join(", ")));
    }
    let get = |k: &str| args.iter().find(|a| a.0 == k).map(|a| &a.1);
    let mut c = Character::default();
    let mut pose = "relaxed".to_string();
    match base {
        "girl" => {}
        "woman" => {
            (c.height, c.heads) = (1.66, 6.6);
            (c.face.eye_size, c.face.eye_sharp, c.face.jaw, c.face.blush) = (0.86, 0.35, 0.30, 0.25);
            c.outfit.top = Top::Shirt;
        }
        "boy" | "man" => {
            let man = base == "man";
            (c.height, c.heads, c.male) = if man { (1.80, 7.1, 1.0) } else { (1.70, 6.4, 0.85) };
            (c.face.eye_size, c.face.eye_sharp, c.face.jaw, c.face.blush) = if man { (0.66, 0.85, 1.0, 0.0) } else { (0.78, 0.65, 0.65, 0.10) };
            (c.hair.color, c.hair.tips) = (hex(0x3b3b45), hex(0x54545f));
            c.outfit.top = Top::Shirt;
            c.outfit.bottom = Bottom::Pants;
            c.outfit.bottom_color = hex(0x39435c);
        }
        "chibi" => {
            (c.height, c.heads) = (0.95, 2.9);
            c.face.eye_size = 1.12;
            pose = "stand".into();
        }
        _ => return Err(format!("\"{base}\" is not one of {}", BASES.join("|"))),
    }

    // Hair: a style sets every measure, single measures then change it.
    let style = match get("hair") {
        Some(a) => pick("hair", a, &HAIR.map(|h| (h, h)))?,
        None if c.male > 0.5 => "short",
        None => "bob",
    };
    let h = &mut c.hair;
    match style {
        "bob" => {}
        "short" => (h.bangs, h.back, h.sides, h.spiky, h.volume) = (Bangs::Swept, 0.40, 0.26, 0.45, 0.6),
        "long" => (h.back, h.sides) = (2.1, 0.95),
        "hime" => (h.back, h.sides, h.curl) = (2.5, 0.60, 0.2),
        "wavy" => (h.bangs, h.back, h.sides, h.wave, h.volume) = (Bangs::Swept, 1.7, 1.1, 1.0, 0.8),
        "spiky" => (h.bangs, h.back, h.sides, h.spiky, h.volume) = (Bangs::Spiky, 0.42, 0.28, 1.0, 0.9),
        "messy" => (h.bangs, h.back, h.sides, h.spiky, h.volume) = (Bangs::Swept, 0.55, 0.45, 0.70, 0.9),
        "twin_tails" => (h.bangs, h.tails, h.tail_length, h.sides) = (Bangs::Swept, Tails::Twin, 2.0, 0.70),
        "low_twin" => (h.tails, h.tail_length, h.sides) = (Tails::LowTwin, 1.3, 0.65),
        "ponytail" => (h.bangs, h.tails, h.tail_length, h.sides) = (Bangs::Parted, Tails::Pony, 1.7, 0.62),
        _ => (h.tails, h.sides) = (Tails::Buns, 0.62),
    }
    if let Some(a) = get("hair_color") {
        h.color = color("hair_color", a)?;
        h.tips = mix3(h.color, [1.0, 0.95, 0.92], 0.18);
    }
    if let Some(a) = get("tips") {
        h.tips = color("tips", a)?;
    }
    if let Some(a) = get("bangs") {
        h.bangs = pick("bangs", a, &[("straight", Bangs::Straight), ("swept", Bangs::Swept), ("parted", Bangs::Parted), ("spiky", Bangs::Spiky), ("none", Bangs::None)])?;
    }
    for (key, slot, low, high) in [
        ("back", &mut h.back, 0.3, 4.5),
        ("sides", &mut h.sides, 0.1, 3.5),
        ("tail", &mut h.tail_length, 0.4, 4.5),
        ("spiky", &mut h.spiky, 0.0, 1.0),
        ("curl", &mut h.curl, -2.0, 2.0),
        ("wave", &mut h.wave, 0.0, 1.5),
        ("volume", &mut h.volume, 0.0, 2.0),
    ] {
        if let Some(a) = get(key) {
            *slot = number(key, a, low, high)?;
        }
    }
    if let Some(a) = get("ahoge") {
        h.ahoge = flag("ahoge", a)?;
    }
    if let Some(a) = get("seed") {
        h.seed = number("seed", a, 0.0, 1e6)? as i64;
    }

    // Face.
    let f = &mut c.face;
    f.brow = mix3(times(h.color, 0.72), [0.25, 0.15, 0.16], 0.25);
    f.lash = mix3(times(h.color, 0.22), hex(0x33222e), 0.75);
    if let Some(a) = get("eye_shape") {
        (f.eye_size, f.eye_sharp, f.eye_tilt) = match pick("eye_shape", a, &EYES.map(|e| (e, e)))? {
            "round" => (1.0_f64.max(f.eye_size), 0.0, 0.3),
            "sharp" => (f.eye_size * 0.86, 0.85, 1.0),
            "sleepy" => (f.eye_size * 0.90, 0.55, -0.8),
            _ => (f.eye_size, 0.25, 1.6),
        };
    }
    if let Some(a) = get("eye_size") {
        f.eye_size = number("eye_size", a, 0.5, 1.25)?;
    }
    if let Some(a) = get("blush") {
        f.blush = number("blush", a, 0.0, 1.0)?;
    }
    for (key, slot) in [("skin", &mut f.skin), ("eyes", &mut f.iris), ("brow", &mut f.brow)] {
        if let Some(a) = get(key) {
            *slot = color(key, a)?;
        }
    }

    // Clothes: the top brings matching defaults.
    let o = &mut c.outfit;
    if let Some(a) = get("top") {
        o.top = pick(
            "top",
            a,
            &[("sailor", Top::Sailor), ("shirt", Top::Shirt), ("tshirt", Top::TShirt), ("sweater", Top::Sweater), ("hoodie", Top::Hoodie), ("blazer", Top::Blazer)],
        )?;
    }
    match o.top {
        Top::Sailor => {}
        Top::Shirt => (o.neck, o.trim) = (Neck::None, hex(0xffffff)),
        Top::TShirt => (o.neck, o.top_color, o.trim, o.sleeve) = (Neck::None, hex(0x30323f), hex(0xffc857), 0.34),
        Top::Sweater => (o.top_color, o.trim) = (hex(0xf6e3c0), hex(0x7a3b4a)),
        Top::Hoodie => (o.neck, o.top_color, o.trim) = (Neck::None, hex(0xe8903a), hex(0xfff3e0)),
        Top::Blazer => (o.neck, o.neck_color, o.top_color, o.trim) = (Neck::Tie, hex(0xb03040), hex(0x2f3a5f), hex(0xb03040)),
    }
    if let Some(a) = get("bottom") {
        o.bottom = pick("bottom", a, &[("skirt", Bottom::Skirt), ("pants", Bottom::Pants), ("shorts", Bottom::Shorts)])?;
    }
    if o.bottom != Bottom::Skirt {
        (o.shoes, o.shoe_color) = (Shoes::Sneakers, hex(0xc7413b));
        (o.socks, o.sock_color) = (if o.bottom == Bottom::Pants { 0.10 } else { 0.16 }, hex(0xfafafa));
        o.hem = 0.45;
    }
    match get("sleeves") {
        Some(Arg::Text(t)) if t == "short" => o.sleeve = 0.34,
        Some(Arg::Text(t)) if t == "long" => o.sleeve = 0.97,
        Some(a @ Arg::Num(_)) => o.sleeve = number("sleeves", a, 0.2, 1.0)?,
        Some(_) => return Err("sleeves= takes \"short\", \"long\" or a share of the arm from 0.2 to 1".into()),
        None => {}
    }
    if let Some(a) = get("pattern") {
        o.pattern = pick("pattern", a, &[("plain", Pattern::Plain), ("plaid", Pattern::Plaid), ("stripes", Pattern::Stripes), ("hem", Pattern::Hem)])?;
    }
    if let Some(a) = get("hem") {
        o.hem = if o.bottom == Bottom::Skirt { number("hem", a, 0.08, 0.50)? } else { number("hem", a, 0.12, 0.50)? };
    }
    match get("socks") {
        Some(a @ Arg::Num(_)) => o.socks = number("socks", a, 0.0, 0.6)?,
        Some(a) => o.socks = pick("socks", a, &[("none", 0.0), ("ankle", 0.10), ("knee", 0.33), ("thigh", 0.475), ("tights", 0.60)])?,
        None => {}
    }
    if let Some(a) = get("shoes") {
        o.shoes = pick("shoes", a, &[("loafers", Shoes::Loafers), ("sneakers", Shoes::Sneakers), ("boots", Shoes::Boots)])?;
        o.shoe_color = match o.shoes {
            Shoes::Loafers => hex(0x6b3a2a),
            Shoes::Sneakers => hex(0xc7413b),
            Shoes::Boots => hex(0x4a3f4f),
        };
    }
    if let Some(a) = get("neck") {
        o.neck = pick("neck", a, &[("none", Neck::None), ("bow", Neck::Bow), ("tie", Neck::Tie), ("scarf", Neck::Scarf)])?;
    }
    for (key, slot) in [
        ("top_color", &mut o.top_color),
        ("trim", &mut o.trim),
        ("bottom_color", &mut o.bottom_color),
        ("sock_color", &mut o.sock_color),
        ("shoe_color", &mut o.shoe_color),
        ("neck_color", &mut o.neck_color),
    ] {
        if let Some(a) = get(key) {
            *slot = color(key, a)?;
        }
    }

    // The rest.
    if let Some(a) = get("height") {
        c.height = number("height", a, 0.3, 2.5)?;
    }
    if let Some(a) = get("heads") {
        c.heads = number("heads", a, 2.4, 8.0)?;
    }
    if let Some(a) = get("glasses") {
        c.glasses = maybe("glasses", a, hex(0x2a2a33))?;
    }
    if let Some(a) = get("cat_ears") {
        c.cat_ears = flag("cat_ears", a)?;
    }
    if let Some(a) = get("hair_bow") {
        c.hair_bow = maybe("hair_bow", a, c.outfit.neck_color)?;
    }
    if let Some(a) = get("pose") {
        pose = pick("pose", a, &pose::POSES.map(|p| (p, p)))?.to_string();
    }
    let face = get("face").map_or(Ok("calm"), |a| pick("face", a, &FACES.map(|f| (f, f))))?.to_string();
    if let Some(a) = get("name") {
        let Arg::Text(t) = a else { return Err("name= takes a text".into()) };
        c.name.clone_from(t);
    }
    Ok(Described { character: c, pose, face })
}

impl Described {
    /// The model in the pose rigs need, and the same one as it is shown.
    pub fn build(&self) -> Model {
        self.character.build()
    }

    /// `grips` are the sides ("left", "right") whose hand holds something.
    pub fn shown(&self, m: &Model, grips: &[&str]) -> Model {
        let mut p = pose::named(&self.pose).unwrap_or_default();
        for g in grips {
            pose::grip(&mut p, g);
        }
        m.posed(&p, &[(self.face.as_str(), 1.0)])
    }
}
