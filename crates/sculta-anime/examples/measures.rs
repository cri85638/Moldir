//! Prints the measures every base, eye shape and hair style starts from, for the editor page.

use sculta_anime::character::Character;
use sculta_anime::parts::{base, kind, Part, BASES};
use serde_json::{json, Map, Value};

fn values(c: &Character) -> Value {
    let (s, f, h, o) = (&c.shape, &c.face, &c.hair, &c.outfit);
    let hex = |c: [f64; 3]| format!("#{}", c.map(|v| format!("{:02x}", (v * 255.0).round() as u8)).concat());
    json!({
        "body": { "height": s.height, "heads": s.heads, "male": s.male, "legs": s.legs, "shoulders": s.shoulders, "chest": s.chest, "bust": s.bust, "glutes": s.glutes, "muscle": s.muscle, "waist": s.waist, "hips": s.hips, "arms": s.arms, "arm_width": s.arm_width, "leg_width": s.leg_width, "hands": s.hands, "feet": s.feet, "neck": s.neck, "skin": hex(f.skin) },
        "head": { "width": f.width, "depth": f.depth, "crown": f.crown, "cheeks": f.cheeks, "jaw": f.jaw, "chin": f.chin, "point": f.point, "ears": f.ears, "blush": f.blush },
        "eyes": { "color": hex(f.iris), "width": f.eye_width, "height": f.eye_height, "gap": f.eye_gap, "y": f.eye_y, "tilt": f.eye_tilt, "lid": f.lid, "iris": f.iris_size, "pupil": f.pupil, "shine": f.shine, "lash": f.lash_size, "flick": f.flick },
        "brows": { "size": f.brow_size, "y": f.brow_y, "tilt": f.brow_tilt, "color": hex(f.brow) },
        "nose": { "size": f.nose, "y": f.nose_y },
        "mouth": { "width": f.mouth, "y": f.mouth_y },
        "hair": { "color": hex(h.color), "tips": hex(h.tips), "shine": h.shine, "volume": h.volume, "spiky": h.spiky, "layers": h.layers, "blunt": h.blunt, "part": h.part, "curl": h.curl, "wave": h.wave, "ahoge": h.ahoge, "seed": h.seed },
        "bangs": { "word": format!("{:?}", h.bangs).to_lowercase(), "length": h.bang_length, "width": h.bang_width, "sweep": h.bang_sweep },
        "sidelocks": { "length": h.sides, "width": h.side_width },
        "hairback": { "length": h.back, "width": h.back_width },
        "tails": { "word": match format!("{:?}", h.tails).as_str() { "LowTwin" => "low_twin".to_string(), t => t.to_lowercase() }, "length": h.tail_length, "width": h.tail_width, "y": h.tail_y },
        "top": { "word": format!("{:?}", o.top).to_lowercase(), "color": hex(o.top_color), "trim": hex(o.trim), "sleeves": o.sleeve, "fit": o.fit },
        "bottom": { "word": format!("{:?}", o.bottom).to_lowercase(), "color": hex(o.bottom_color), "pattern": format!("{:?}", o.pattern).to_lowercase(), "hem": o.hem, "flare": o.flare },
        "socks": { "height": o.socks, "color": hex(o.sock_color) },
        "shoes": { "word": format!("{:?}", o.shoes).to_lowercase(), "color": hex(o.shoe_color) },
        "neckwear": { "word": format!("{:?}", o.neck).to_lowercase(), "color": hex(o.neck_color), "size": o.neck_size }
    })
}

fn main() {
    let mut out = Map::new();
    for b in BASES {
        let with = |name: &str, word: &str| {
            let mut c = base(b).expect("base");
            c.apply(&Part::new(name, Some(word.into()), vec![]).expect("part")).expect("word");
            values(&c)
        };
        let words = |name: &str| kind(name).expect("kind").1.iter().map(|w| ((*w).to_string(), with(name, w))).collect::<Map<_, _>>();
        out.insert(b.into(), json!({ "start": values(&base(b).expect("base")), "eyes": words("eyes"), "hair": words("hair"), "wear": words("wear") }));
    }
    println!("{}", Value::Object(out));
}
