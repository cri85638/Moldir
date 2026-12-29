//! Prints the measures every base, eye shape, colour, brow, hair style and garment starts from, for
//! the editor page.

use sculta_anime::body::{Figure, Shape};
use sculta_anime::character::Character;
use sculta_anime::cloth::{Outfit, Pattern, Shoes, SwimCut, Top, Weave, WEAVES};
use sculta_anime::fabric::FABRICS;
use sculta_anime::hair::free::{Comb, Form, COMBS, SECTIONS, ZONES};
use sculta_anime::parts::{base, kind, Arg, Part, BASES};
use serde_json::{json, Map, Value};

fn weave(w: Weave) -> &'static str {
    WEAVES.iter().find(|x| x.1 == w).map_or("plain", |x| x.0)
}

fn cloth(o: &Outfit, which: usize) -> &'static str {
    FABRICS.iter().find(|f| f.1 == o.fabric_of(which)).map_or("cotton", |f| f.0)
}

/// What is the same for everybody: what can be worn beside the clothes, looks, groups of locks, stickers.
fn common() -> Value {
    use sculta_anime::{faces, marks, stickers, worn};
    let hex = |c: [f64; 3]| format!("#{}", c.map(|v| format!("{:02x}", (v * 255.0).round() as u8)).concat());
    let usual = |w: &str, args: &[(&str, &str)]| {
        let mut c = base("woman").expect("base");
        c.apply(&Part::new("wear", Some(w.into()), args.iter().map(|(k, v)| ((*k).to_string(), Arg::Text((*v).into()))).collect()).expect("part")).expect("worn");
        c
    };
    let hair = base("woman").expect("base").hair.color;
    let things: Map<_, _> = worn::THINGS.iter().map(|(name, kinds)| {
        let of: Map<_, _> = kinds.iter().map(|(k, what)| {
            let e = worn::Worn { what: *what, color: None, trim: None, size: 1.0, height: 0.9, right: false, up: false };
            let [a, b] = [e.colors(hair), e.colors([0.0, 1.0, 0.0])];
            // What goes with the hair has no colour of its own.
            ((*k).to_string(), json!([0, 1].map(|i| (a[i] == b[i]).then(|| hex(a[i])))))
        }).collect();
        ((*name).to_string(), of.into())
    }).collect();
    let over = |w: &str, kind: &str| {
        let c = usual(w, if kind.is_empty() { &[] } else { std::slice::from_ref(Box::leak(Box::new(("kind", Box::leak(kind.to_string().into_boxed_str()) as &str)))) });
        let o = &c.outfit;
        match w {
            "coat" => o.coat.map(|c| json!({ "color": hex(c.color), "trim": hex(c.trim), "fit": c.fit, "hem": c.hem, "flare": c.flare })),
            "cape" => o.cape.map(|c| json!({ "color": hex(c.color), "trim": hex(c.trim), "hem": c.hem, "flare": c.flare })),
            "apron" => o.apron.map(|c| json!({ "color": hex(c.color), "trim": hex(c.trim), "hem": c.hem })),
            "belt" => o.belt.map(|c| json!({ "color": hex(c) })),
            _ => o.layer.map(|l| json!({ "color": hex(l.color), "trim": hex(l.trim), "fit": l.fit, "hem": l.hem, "sleeves": l.sleeve })),
        }.map(|mut v| { if w != "belt" { v["fabric"] = json!(cloth(o, if o.layer.is_some() { 2 } else { 3 })) } v }).expect("a layer")
    };
    let trims: Map<_, _> = [("ruffles", vec!["hem", "tiers", "neck", "cuffs", "front"]), ("buttons", vec!["front", "double"]), ("pockets", vec!["hips", "chest"]), ("ribbon", vec!["chest", "waist", "back", "hem"]), ("sash", vec!["back", "side", "front", "plain"])]
        .into_iter().map(|(w, at)| (w.to_string(), json!(at))).collect();
    let form = |f: &Form| json!({ "width": f.width, "thick": f.thick, "section": SECTIONS.iter().find(|s| s.1 == f.section).expect("section").0, "twist": f.twist, "root": f.root, "end": f.end, "taper": f.taper, "wave": f.wave, "curls": f.curls, "fine": f.fine, "layer": f.layer });
    let combs: Map<_, _> = COMBS.iter().map(|n| {
        let c = Comb::new(n);
        let mut v = form(&c.form);
        for (k, x) in [("from", c.from), ("to", c.to), ("count", c.count as f64), ("start", c.start), ("length", c.length), ("uneven", c.uneven), ("sweep", c.sweep), ("spread", c.spread), ("lift", c.lift), ("full", c.full), ("curl", c.curl), ("seed", c.seed as f64)] {
            v[k] = json!(x);
        }
        v["mirror"] = json!(c.mirror);
        ((*n).to_string(), v)
    }).collect();
    let looks: Map<_, _> = faces::NAMED.iter().map(|(n, x)| ((*n).to_string(), json!({ "eyes": x.eyes, "joy": x.joy, "mouth": x.mouth, "round": x.round, "smile": x.smile, "brow": x.brow, "slant": x.brow_slant, "wink": x.wink, "squint": x.squint, "puff": x.puff, "iris": x.iris, "wave": x.wave, "wide": x.lips.out[0] / 0.012, "narrow": x.lips.narrow, "aside": x.lips.aside / 0.015, "teeth": x.lips.teeth, "tongue": x.lips.tongue, "cheek": x.cheek[0], "sneer": x.sneer[0] }))).collect();
    json!({
        "things": things,
        "glasses": [hex(usual("glasses", &[]).glasses.expect("glasses")), null],
        "over": { "coat": { "plain": over("coat", "") }, "jacket": { "bomber": over("jacket", "bomber"), "varsity": over("jacket", "varsity"), "denim": over("jacket", "denim") }, "cardigan": { "plain": over("cardigan", "") }, "vest": { "plain": over("vest", "") }, "cape": { "plain": over("cape", "") }, "apron": { "plain": over("apron", "") }, "belt": { "plain": over("belt", "") } },
        "trims": trims,
        "beach": beach(),
        "stickers": stickers::SHAPES.iter().map(|s| json!([s.0, format!("#{:06x}", s.2), format!("#{:06x}", s.3)])).collect::<Vec<_>>(),
        "marks": marks::WORDS.iter().map(|m| (m.0.to_string(), json!({ "x": m.1[0], "y": m.1[1], "turn": m.1[2], "both": m.2, "size": 1 }))).collect::<Map<_, _>>(),
        "form": form(&Form::default()),
        "combs": combs,
        "zones": ZONES.iter().map(|z| z.0).collect::<Vec<_>>(),
        "looks": looks,
    })
}

/// What is worn at the beach, by word and kind: its usual colours and measures, and which it takes.
fn beach() -> Value {
    use sculta_anime::cloth::{RASH, SWIM_BOTTOMS, SWIM_TOPS, TRUNKS, WETSUITS, WHOLE};
    let hex = |c: [f64; 3]| format!("#{}", c.map(|v| format!("{:02x}", (v * 255.0).round() as u8)).concat());
    let bare = |all: &[&'static str], end: &str| all.iter().map(|k| k.strip_suffix(end).unwrap_or(k).to_string()).collect::<Vec<_>>();
    let words: Vec<(&str, Vec<String>)> = vec![
        ("swimsuit", bare(&WHOLE, "").into_iter().filter(|k| k != "deep").collect()), ("bikini_top", bare(&SWIM_TOPS, "_top")), ("bikini_bottom", bare(&SWIM_BOTTOMS, "_bottom")), ("rash_guard", bare(&RASH, "_rash")), ("wetsuit", bare(&WETSUITS, "_wetsuit")), ("burkini", vec![]),
        ("trunks", ["swim", "board", "retro"].iter().map(|k| (*k).to_string()).chain(bare(&TRUNKS, "")).collect()), ("pareo", vec!["skirt".into(), "dress".into()]), ("shorts", vec!["cutoff".into()]), ("pants", vec!["linen".into()]),
        ("tank", vec![]), ("maxi_dress", vec![]), ("crochet_dress", vec![]), ("camp_shirt", vec!["open".into(), "closed".into()]), ("beach_shirt", vec![]), ("kaftan", vec![]), ("beach_robe", vec![]), ("towel_poncho", vec![]), ("life_vest", vec![]),
    ];
    Value::Object(words.into_iter().map(|(w, kinds)| {
        let who = if w == "trunks" { "man" } else { "woman" };
        let wear = |args: Vec<(String, Arg)>| { let mut c = base(who).expect("base"); Part::new("wear", Some(w.into()), args).and_then(|p| c.apply(&p)).map(|()| c) };
        let one = |kind: &str| {
            let with = |more: Option<(&str, Arg)>| wear((!kind.is_empty()).then(|| ("kind".to_string(), Arg::Text(kind.into()))).into_iter().chain(more.map(|(k, a)| (k.to_string(), a))).collect());
            let c = with(None).unwrap_or_else(|e| panic!("{w} {kind}: {e}"));
            let o = &c.outfit;
            let text = |t: &str| Arg::Text(t.into());
            let takes: Vec<&str> = [("color", text("#808080")), ("trim", text("#808080")), ("pattern", text("dots")), ("ink", text("#808080")), ("fabric", text("cotton")), ("hem", Arg::Num(if o.layer.is_some() { 0.62 } else if w == "tank" { 0.62 } else { 0.42 })), ("flare", Arg::Num(1.0)), ("fit", Arg::Num(1.0))]
                .into_iter().filter(|(k, a)| with(Some((k, a.clone()))).is_ok()).map(|a| a.0).collect();
            let suit = o.suits.iter().flatten().next().filter(|_| !matches!(w, "crochet_dress"));
            let (color, trim, pattern, fabric, hem, flare, fit) = match (suit, o.layer, o.coat) {
                (Some(s), ..) => (s.color, s.trim, weave(s.weave), FABRICS.iter().find(|f| f.1 == s.fabric).map_or("lycra", |f| f.0), o.hem, o.flare, 1.0),
                (_, Some(l), _) => (l.color, l.trim, weave(l.weave), cloth(o, 2), l.hem, 1.0, l.fit),
                (_, _, Some(l)) => (l.color, l.trim, weave(l.weave), cloth(o, 3), l.hem, l.flare, l.fit),
                _ if w == "tank" => (o.top_color, o.trim, weave(o.weave), cloth(o, 0), o.top_hem, 1.0, o.fit),
                _ => (o.bottom_color, if matches!(w, "maxi_dress" | "crochet_dress") { o.trim } else { o.bottom_trim }, match o.pattern { Pattern::Woven(w) => weave(w), _ => "plain" }, cloth(o, 1), o.hem, o.flare, o.fit),
            };
            json!({ "color": hex(color), "trim": hex(trim), "pattern": pattern, "fabric": fabric, "hem": hem, "flare": flare, "fit": fit, "takes": takes })
        };
        let all: Map<_, _> = if kinds.is_empty() { std::iter::once(("plain".to_string(), one(""))).collect() } else { kinds.iter().map(|k| (k.clone(), one(k))).collect() };
        (w.to_string(), all.into())
    }).collect())
}

fn values(c: &Character) -> Value {
    let (s, f, h, o) = (&c.shape, &c.face, &c.hair, &c.outfit);
    let hex = |c: [f64; 3]| format!("#{}", c.map(|v| format!("{:02x}", (v * 255.0).round() as u8)).concat());
    let [night, _, light] = f.gaze.tones(false);
    let mut out = json!({
        "body": { "word": "", "sway": s.sway, "height": s.height, "heads": s.heads, "male": s.male, "legs": s.legs, "shoulders": s.shoulders, "chest": s.chest, "bust": s.bust, "glutes": s.glutes, "muscle": s.muscle, "waist": s.waist, "hips": s.hips, "arms": s.arms, "arm_width": s.arm_width, "leg_width": s.leg_width, "hands": s.hands, "feet": s.feet, "neck": s.neck, "skin": hex(f.skin), "under": hex(o.under), "nails": c.nails.map_or("none".into(), hex) },
        "tan_lines": { "word": if c.tan.is_some() { "bikini" } else { "none" } },
        "head": { "word": sculta_anime::looks::LOOKS[f.look].name, "much": f.much, "width": f.width, "depth": f.depth, "crown": f.crown, "cheeks": f.cheeks, "jaw": f.jaw, "chin": f.chin, "point": f.point, "tip": f.tip, "ears": f.ears, "blush": f.blush, "elf": f.elf, "hatch": f.hatch },
        "eyes": { "width": f.eye_width, "height": f.eye_height, "gap": f.eye_gap, "y": f.eye_y, "tilt": f.eye_tilt, "lid": f.lid, "peak": f.cut.peak, "top": f.cut.top, "bottom": f.cut.bottom, "inner": f.cut.inner, "outer": f.cut.outer, "iris": f.iris_size, "pupil": f.pupil, "shine": f.shine, "fold": f.fold, "shadow": f.shadow.map_or("#ffffff".into(), hex) },
        "lashes": { "word": f.ink.map_or("natural", |i| i.name), "size": f.lash_size, "flick": f.flick, "band": f.lash_cut[0], "wing": f.lash_cut[1], "long": f.lash_cut[2], "lower": f.lash_cut[3], "color": hex(f.lash) },
        "iris": { "color": hex(f.gaze.main), "second": hex(light), "night": hex(night), "left": hex(f.gaze.left.map_or(f.gaze.main, |l| l.0)), "style": format!("{:?}", f.gaze.style).to_lowercase(), "pupil": format!("{:?}", f.gaze.pupil).to_lowercase(), "light": format!("{:?}", f.gaze.light).to_lowercase() },
        "brows": { "size": f.brow_size, "y": f.brow_y, "tilt": f.brow_tilt, "arch": f.brow_cut.arch, "peak": f.brow_cut.peak, "corner": f.brow_cut.corner, "length": f.brow_cut.length, "inner": f.brow_cut.inner, "outer": f.brow_cut.outer, "slit": f.brow_cut.slit, "color": hex(f.brow) },
        "nose": { "size": f.nose, "y": f.nose_y },
        "mouth": { "width": f.mouth, "y": f.mouth_y, "lips": f.lips.map_or("none".into(), hex), "full": f.full },
        "hair": { "color": hex(h.color), "tips": hex(h.tips), "shine": h.shine, "volume": h.volume, "spiky": h.spiky, "layers": h.layers, "blunt": h.blunt, "part": h.part, "curl": h.curl, "wave": h.wave, "curls": h.curls, "ahoge": h.ahoge, "fillet": h.fillet, "pearls": h.pearls, "metal": hex(h.metal), "seed": h.seed },
        "bangs": { "word": format!("{:?}", h.bangs).to_lowercase(), "length": h.bang_length, "width": h.bang_width, "sweep": h.bang_sweep },
        "sidelocks": { "length": h.sides, "width": h.side_width },
        "hairback": { "length": h.back, "width": h.back_width },
        "tails": { "word": match format!("{:?}", h.tails).as_str() { "LowTwin" => "low_twin".to_string(), "HalfUp" => "half_up".to_string(), t => t.to_lowercase() }, "length": h.tail_length, "width": h.tail_width, "y": h.tail_y, "braided": h.braided, "wrapped": h.wrapped, "knotted": h.knotted, "back": h.tail_back, "mirror": h.mirrored, "tie": h.tie.map_or("none".into(), hex) },
        "braids": { "word": h.plaits.first().map_or("none".to_string(), |p| format!("{p:?}").to_lowercase()), "width": h.plait_width },
        "top": { "word": if o.top == Top::Plain { if o.dress { "dress".into() } else { "top".into() } } else { format!("{:?}", o.top).to_lowercase() }, "color": hex(o.top_color), "trim": hex(o.trim), "sleeves": o.sleeve, "fit": o.fit, "hem": if o.top_hem > 0.0 { o.top_hem } else { match o.top { Top::Tunic => 0.43, Top::Gown => 0.04, Top::Kimono => 0.085, Top::Tabard => 0.42, _ => 0.66 } }, "puff": o.puff, "pattern": weave(o.weave), "ink": hex(o.ink[0].unwrap_or(o.trim)), "neckline": "crew" },
        "bottom": { "word": format!("{:?}", o.bottom).to_lowercase(), "color": hex(o.bottom_color), "pattern": match o.pattern { Pattern::Woven(w) => weave(w).to_string(), p => format!("{p:?}").to_lowercase() }, "hem": o.hem, "flare": o.flare, "pleats": !o.smooth, "ink": hex(o.ink[1].unwrap_or([1.0; 3])) },
        "socks": { "height": o.socks, "color": hex(o.sock_color) },
        "shoes": { "word": if o.shoes == Shoes::Riding { "riding_boots".to_string() } else if o.shoes == Shoes::Rubber { "rubber_boots".to_string() } else if let Some(n) = [(Shoes::Flops, "flip_flops"), (Shoes::Strapped, "strap_sandals"), (Shoes::Water, "water_shoes")].iter().find(|x| x.0 == o.shoes) { n.1.to_string() } else { format!("{:?}", o.shoes).to_lowercase() }, "color": hex(o.shoe_color), "trim": hex(if o.shoes == Shoes::Rubber { o.sole_color } else { o.boot_straps.unwrap_or([0.81, 0.66, 0.47]) }), "height": if o.boot_straps.is_some() { "knee" } else { "usual" } },
        "neckwear": { "word": format!("{:?}", o.neck).to_lowercase(), "color": hex(o.neck_color), "size": o.neck_size }
    });
    out["top"]["fabric"] = json!(cloth(o, 0));
    out["bottom"]["fabric"] = json!(cloth(o, 1));
    // A swimsuit comes in place of a top and has measures of its own.
    let mut cut = o.swim.map_or(SwimCut::default(), |s| s.cut);
    for (slot, (k, ..)) in cut.slots().into_iter().zip(SwimCut::ENDS) {
        out["top"][k] = json!(*slot);
    }
    out["top"]["window"] = json!(o.swim.is_some_and(|s| s.window));
    if let Some(s) = o.swim {
        for (k, x) in [("word", "swimsuit".to_string()), ("color", hex(s.color)), ("trim", hex(s.trim))] {
            out["top"][k] = json!(x);
        }
    }
    out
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
    // Our own heads have no more or less of themselves.
    put("head", "much", (c.face.look > 0).then_some((0.0, sculta_anime::looks::MOST)));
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
            // Clothes for the beach have a page and a list of their own.
            const BEACH: [&str; 17] = ["bikini_top", "bikini_bottom", "rash_guard", "wetsuit", "burkini", "trunks", "pareo", "tank", "maxi_dress", "crochet_dress", "camp_shirt", "beach_shirt", "kaftan", "beach_robe", "towel_poncho", "life_vest", "waist_bag"];
            Value::Object(kind(name).expect("kind").1.iter().filter(|w| !BEACH.contains(w)).filter_map(one).collect())
        };
        out.insert(b.into(), json!({
            "start": values(&base(b).expect("base")),
            "limits": limits(&base(b).expect("base"), &["body", "head", "nose", "mouth", "eyes", "lashes", "brows"]),
            "hands": hands,
            "poses": poses,
            "adult": base(b).expect("base").shape.adult,
            "body": words("body", &["body"]),
            "head": words("head", &["head", "eyes", "lashes", "brows", "nose", "mouth"]),
            "eyes": words("eyes", &["eyes", "lashes"]),
            "lashes": words("lashes", &["lashes"]),
            "iris": words("iris", &["iris"]),
            "brows": words("brows", &["brows"]),
            "hair": words("hair", &["hair", "bangs", "sidelocks", "hairback", "tails", "braids"]),
            "wear": words("wear", &["top", "bottom", "socks", "shoes", "neckwear"])
        }));
    }
    out.insert("all".into(), common());
    println!("{}", Value::Object(out));
}
