//! Prints the measures every base, eye shape, colour, brow, hair style and garment starts from, for
//! the editor page.

use sculta_anime::body::{Figure, Shape};
use sculta_anime::character::Character;
use sculta_anime::cloth::{Shoes, Top};
use sculta_anime::parts::{base, kind, Part, BASES};
use serde_json::{json, Map, Value};

fn values(c: &Character) -> Value {
    let (s, f, h, o) = (&c.shape, &c.face, &c.hair, &c.outfit);
    let hex = |c: [f64; 3]| format!("#{}", c.map(|v| format!("{:02x}", (v * 255.0).round() as u8)).concat());
    let [night, _, light] = f.gaze.tones(false);
    json!({
        "body": { "word": "", "sway": s.sway, "height": s.height, "heads": s.heads, "male": s.male, "legs": s.legs, "shoulders": s.shoulders, "chest": s.chest, "bust": s.bust, "glutes": s.glutes, "muscle": s.muscle, "waist": s.waist, "hips": s.hips, "arms": s.arms, "arm_width": s.arm_width, "leg_width": s.leg_width, "hands": s.hands, "feet": s.feet, "neck": s.neck, "skin": hex(f.skin), "under": hex(o.under) },
        "head": { "word": if f.sleek < 0.5 { "soft" } else { "sleek" }, "sleek": f.sleek, "forward": f.forward, "maxilla": f.maxilla, "width": f.width, "depth": f.depth, "crown": f.crown, "cheeks": f.cheeks, "jaw": f.jaw, "chin": f.chin, "point": f.point, "ears": f.ears, "blush": f.blush },
        "eyes": { "width": f.eye_width, "height": f.eye_height, "gap": f.eye_gap, "y": f.eye_y, "tilt": f.eye_tilt, "lid": f.lid, "peak": f.cut.peak, "top": f.cut.top, "bottom": f.cut.bottom, "inner": f.cut.inner, "outer": f.cut.outer, "iris": f.iris_size, "pupil": f.pupil, "shine": f.shine, "fold": f.fold, "shadow": f.shadow.map_or("#ffffff".into(), hex) },
        "lashes": { "word": f.ink.map_or("natural", |i| i.name), "size": f.lash_size, "flick": f.flick, "band": f.lash_cut[0], "wing": f.lash_cut[1], "long": f.lash_cut[2], "lower": f.lash_cut[3], "color": hex(f.lash) },
        "iris": { "color": hex(f.gaze.main), "second": hex(light), "night": hex(night), "left": hex(f.gaze.left.map_or(f.gaze.main, |l| l.0)), "style": format!("{:?}", f.gaze.style).to_lowercase(), "pupil": format!("{:?}", f.gaze.pupil).to_lowercase(), "light": format!("{:?}", f.gaze.light).to_lowercase() },
        "brows": { "size": f.brow_size, "y": f.brow_y, "tilt": f.brow_tilt, "arch": f.brow_cut.arch, "peak": f.brow_cut.peak, "corner": f.brow_cut.corner, "length": f.brow_cut.length, "inner": f.brow_cut.inner, "outer": f.brow_cut.outer, "slit": f.brow_cut.slit, "color": hex(f.brow) },
        "nose": { "size": f.nose, "y": f.nose_y },
        "mouth": { "width": f.mouth, "y": f.mouth_y },
        "hair": { "color": hex(h.color), "tips": hex(h.tips), "shine": h.shine, "volume": h.volume, "spiky": h.spiky, "layers": h.layers, "blunt": h.blunt, "part": h.part, "curl": h.curl, "wave": h.wave, "curls": h.curls, "ahoge": h.ahoge, "fillet": h.fillet, "pearls": h.pearls, "metal": hex(h.metal), "seed": h.seed },
        "bangs": { "word": format!("{:?}", h.bangs).to_lowercase(), "length": h.bang_length, "width": h.bang_width, "sweep": h.bang_sweep },
        "sidelocks": { "length": h.sides, "width": h.side_width },
        "hairback": { "length": h.back, "width": h.back_width },
        "tails": { "word": match format!("{:?}", h.tails).as_str() { "LowTwin" => "low_twin".to_string(), "HalfUp" => "half_up".to_string(), t => t.to_lowercase() }, "length": h.tail_length, "width": h.tail_width, "y": h.tail_y, "braided": h.braided, "wrapped": h.wrapped, "knotted": h.knotted },
        "braids": { "word": h.plaits.first().map_or("none".to_string(), |p| format!("{p:?}").to_lowercase()), "width": h.plait_width },
        "top": { "word": format!("{:?}", o.top).to_lowercase(), "color": hex(o.top_color), "trim": hex(o.trim), "sleeves": o.sleeve, "fit": o.fit, "hem": if o.top_hem > 0.0 { o.top_hem } else { match o.top { Top::Tunic => 0.43, Top::Gown => 0.04, _ => 0.66 } } },
        "bottom": { "word": format!("{:?}", o.bottom).to_lowercase(), "color": hex(o.bottom_color), "pattern": format!("{:?}", o.pattern).to_lowercase(), "hem": o.hem, "flare": o.flare },
        "socks": { "height": o.socks, "color": hex(o.sock_color) },
        "shoes": { "word": if o.shoes == Shoes::Riding { "riding_boots".to_string() } else { format!("{:?}", o.shoes).to_lowercase() }, "color": hex(o.shoe_color) },
        "neckwear": { "word": format!("{:?}", o.neck).to_lowercase(), "color": hex(o.neck_color), "size": o.neck_size }
    })
}

/// How far the measures of these parts may go for this character: the engine keeps them there. A
/// measure that does nothing for it has none.
fn limits(c: &Character, parts: &[&str]) -> Value {
    let mut out = Map::new();
    let mut put = |part: &str, key: &str, range: Option<(f64, f64)>| {
        if parts.contains(&part) {
            let two = |v: f64| (v * 1000.0).round() / 1000.0;
            out.entry(part).or_insert_with(|| json!({}))[key] = range.map_or(Value::Null, |(low, high)| json!([two(low), two(high)]));
        }
    };
    for l in c.face.limits() {
        put(l.part, l.key, Some((l.low, l.high)));
    }
    let (s, most) = (&c.shape, Figure::fullest(&c.shape));
    let woman = s.male < 0.5;
    for (key, low, high) in Shape::LIMITS {
        put("body", key, match key {
            "bust" if !woman => None,
            "bust" | "glutes" => Some((low, high.min(most))),
            // Whoever is grown-up stays so.
            "heads" => Some(if s.adult { (6.8, high) } else { (low, 7.4) }),
            _ => Some((low, high)),
        });
    }
    put("body", "height", Some(if s.adult { (1.50, 2.05) } else { (1.35, 1.85) }));
    put("body", "sway", (s.adult && woman).then_some((0.0, 1.5)));
    put("body", "male", Some(if woman { (0.0, Shape::MIXED) } else { (1.0 - Shape::MIXED, 1.0) }));
    out.into()
}

/// Turns by the name of the bone. What belongs to the right side is given as on the left one.
fn turns(p: &sculta_anime::pose::Pose) -> Value {
    let mut out = Map::new();
    for (name, r) in p {
        let s = if name.starts_with("right") { -1.0 } else { 1.0 };
        let own: Vec<f64> = out.get(name).map_or(vec![0.0; 3], |v: &Value| v.as_array().expect("three").iter().map(|v| v.as_f64().expect("number")).collect());
        out.insert(name.clone(), json!([own[0] + r[0], own[1] + r[1] * s, own[2] + r[2] * s]));
    }
    out.into()
}

fn main() {
    use sculta_anime::pose::{hand, named, HANDS, POSES};
    let hands: Map<_, _> = HANDS.iter().map(|h| { let mut p = Vec::new(); hand(&mut p, "left", h.0); (h.0.to_string(), turns(&p)) }).collect();
    let poses: Map<_, _> = POSES.iter().map(|n| ((*n).to_string(), turns(&named(n).expect("pose")))).collect();
    let mut out = Map::new();
    for b in BASES {
        // Every word of a part with the sections it sets.
        let words = |name: &str, sections: &[&str]| {
            let one = |w: &&str| {
                let mut c = base(b).expect("base");
                // Some words are for some bases only.
                c.apply(&Part::new(name, Some((*w).into()), vec![]).expect("part")).ok()?;
                let all = values(&c);
                let mut own: Map<_, _> = sections.iter().map(|s| ((*s).to_string(), all[*s].clone())).collect();
                if matches!(name, "head" | "eyes" | "lashes" | "brows") {
                    own.insert("limits".into(), limits(&c, sections));
                }
                Some(((*w).to_string(), own.into()))
            };
            Value::Object(kind(name).expect("kind").1.iter().filter_map(one).collect())
        };
        out.insert(b.into(), json!({
            "start": values(&base(b).expect("base")),
            "limits": limits(&base(b).expect("base"), &["body", "head", "nose", "mouth", "eyes", "lashes", "brows"]),
            "hands": hands,
            "poses": poses,
            "adult": base(b).expect("base").shape.adult,
            "body": words("body", &["body"]),
            "head": words("head", &["head", "eyes", "lashes"]),
            "eyes": words("eyes", &["eyes", "lashes"]),
            "lashes": words("lashes", &["lashes"]),
            "iris": words("iris", &["iris"]),
            "brows": words("brows", &["brows"]),
            "hair": words("hair", &["hair", "bangs", "sidelocks", "hairback", "tails", "braids"]),
            "wear": words("wear", &["top", "bottom", "socks", "shoes", "neckwear"])
        }));
    }
    println!("{}", Value::Object(out));
}
