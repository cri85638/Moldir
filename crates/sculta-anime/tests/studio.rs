//! The desk of the editor: what it answers while the pointer moves is what the recipe gives afterwards.

use sculta_anime::avatar::{Design, Figure, Look};
use sculta_anime::parts::base;
use sculta_anime::studio::{part_of, Desk};
use sculta_core::math::Vec3;
use sculta_core::scene::Avatar;
use serde_json::{json, Value};

fn ask(d: &mut Desk, q: Value) -> (Value, Vec<u8>) {
    let a = d.call(&q.to_string()).unwrap_or_else(|e| panic!("{q}: {e}"));
    (a.said, a.data)
}

fn make(d: &mut Desk, parts: &[Value], hair: bool) -> (Value, Vec<u8>) {
    ask(d, json!({ "do": "make", "base": "girl", "parts": parts, "hair": hair }))
}

/// Rays that come from the front, all the same way, through places in metres.
fn front(at: &[[f64; 2]]) -> Vec<Value> {
    at.iter().map(|p| json!([p[0], p[1], 5.0, 0.0, 0.0, -1.0])).collect()
}

fn floats(v: &Value, data: &[u8]) -> Vec<f32> {
    let (at, n) = (v[0].as_u64().expect("place") as usize, v[1].as_u64().expect("length") as usize);
    data[at..at + n].chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().expect("four"))).collect()
}

fn place(v: &Value) -> Vec3 {
    let c = |i: usize| v[i].as_f64().expect("number");
    Vec3::new(c(0), c(1), c(2))
}

#[test]
fn the_desk_and_the_recipe_make_the_same_file() {
    let parts = vec![json!(["hair", "twin_tails", { "color": "#5a86c0" }]), json!(["wear", "hoodie", { "color": "#e08a3a" }]), json!(["layer", "top", {}]), json!(["sticker", "cat", { "at": [0.3, 0.6], "size": 0.08 }]), json!(["file", null, { "title": "Aoi" }])];
    let mut d = Desk::default();
    make(&mut d, &parts, false);
    let (_, file) = ask(&mut d, json!({ "do": "file", "pose": "relaxed", "face": "calm" }));
    let mut c = base("girl").expect("base");
    parts.iter().for_each(|p| c.apply(&part_of(p).expect("part")).expect("applied"));
    let design = Design { character: c, props: Vec::new(), pose: "relaxed".into(), face: "calm".into(), look: [0.0; 2], hands: Default::default() };
    let f = Figure::new(design, &Look { show: "all", at: Vec3::ZERO, turn: 0.0 }).expect("figure");
    assert!(file == f.file());
    let (n, _) = ask(&mut d, json!({ "do": "count" }));
    assert!(n["now"]["triangles"].as_u64().expect("count") > 15_000 && n["file"]["shapes"].as_u64() > n["now"]["shapes"].as_u64());
}

#[test]
fn a_file_bears_the_name_of_the_character() {
    let mut d = Desk::default();
    let meta = |d: &mut Desk, parts: &[Value], name: &str| {
        make(d, parts, false);
        let (_, b) = ask(d, json!({ "do": "file", "name": name }));
        let n = u32::from_le_bytes(b[12..16].try_into().expect("four")) as usize;
        let doc: Value = serde_json::from_slice(&b[20..20 + n]).expect("json");
        doc["extensions"]["VRMC_vrm"]["meta"].as_object().or(doc["extensions"]["VRM"]["meta"].as_object()).expect("meta").clone()
    };
    let m = meta(&mut d, &[], " Mina ");
    assert_eq!((m["name"].as_str(), m["allowExcessivelySexualUsage"].as_bool(), m["avatarPermission"].as_str()), (Some("Mina"), Some(false), Some("everyone")));
    assert_eq!(meta(&mut d, &[json!(["file", null, { "title": "Otra" }])], "Mina")["name"], "Otra");
    // In the old format it is as free as it was, until somebody asks for less.
    let m = meta(&mut d, &[json!(["file", null, { "version": "0.0" }])], "Mina");
    assert_eq!((m["title"].as_str(), m["licenseName"].as_str(), m["sexualUssageName"].as_str()), (Some("Mina"), Some("CC0"), Some("Disallow")));
    assert_eq!(meta(&mut d, &[json!(["file", null, { "version": "0.0", "credit": true }])], "Mina")["licenseName"], "CC_BY");
}

#[test]
fn garments_have_the_chest_where_the_help_says() {
    let mut d = Desk::default();
    for (who, tall) in [("girl", 1.58), ("woman", 1.68), ("man", 1.78)] {
        for top in ["shirt", "sweater", "top", "dress"] {
            ask(&mut d, json!({ "do": "make", "base": who, "parts": [["wear", top, {}]] }));
            let mut lies = |x: f64, y: f64, on: &str, at: [f64; 2]| {
                let (s, _) = ask(&mut d, json!({ "do": "pick", "ray": [x, y * tall, 5.0, 0.0, 0.0, -1.0] }));
                let (u, v) = (s["uv"][0].as_f64().unwrap_or(9.0), s["uv"][1].as_f64().unwrap_or(9.0));
                assert!(s["on"] == on && (u - at[0]).abs() < 0.04 && (v - at[1]).abs() < 0.04, "{who} in {top}: {s} instead of {on} {at:?}");
            };
            lies(0.0, 0.745, "top", [0.5, 0.79]);
            lies(0.06, 0.755, "top", [0.57, 0.81]);
            lies(0.0, 0.655, "top", [0.5, 0.65]);
            if top != "top" && top != "dress" { lies(0.3, 0.815, "top", [0.84, 0.25]) }
        }
    }
}

#[test]
fn points_of_a_loosened_lock_lie_on_it() {
    let mut d = Desk::default();
    // Long hair and a group that both fall over the shoulders.
    let group = json!(["strands", "side", { "length": 1.6, "count": 3, "lift": 0.06 }]);
    make(&mut d, &[json!(["hair", "long", {}]), json!(["wear", "hoodie", {}]), group], true);
    for ask_for in [json!({ "do": "loosen" }), json!({ "do": "loosen", "group": 0 })] {
        let (all, _) = ask(&mut d, ask_for);
        let all = all["strands"].as_array().expect("strands").clone();
        assert!(all.len() >= 3);
        let mut worst: f64 = 0.0;
        for t in &all {
            let (s, data) = ask(&mut d, json!({ "do": "lock", "part": ["strand", "free", t] }));
            let line: Vec<Vec3> = floats(&s["lines"][0], &data).chunks_exact(3).map(|c| Vec3::new(f64::from(c[0]), f64::from(c[1]), f64::from(c[2]))).collect();
            for h in s["handles"].as_array().expect("handles") {
                let p = place(h);
                worst = worst.max(line.windows(2).map(|w| { let d = w[1] - w[0]; let t = ((p - w[0]).dot(d) / d.dot(d).max(1e-12)).clamp(0.0, 1.0); (w[0] + d * t - p).len() }).fold(f64::MAX, f64::min));
            }
        }
        assert!(worst < 0.004, "a point stands {} mm beside its lock", worst * 1000.0);
    }
}

#[test]
fn paint_lands_where_a_place_in_metres_says() {
    let mut d = Desk::default();
    let colour = |d: &mut Desk, from: [f64; 3], way: [f64; 3]| ask(d, json!({ "do": "colour", "ray": [from[0], from[1], from[2], way[0], way[1], way[2]] })).0["colour"].as_str().unwrap_or("").to_string();
    let red = |c: &str| { let p = |i: usize| i64::from_str_radix(&c[i..i + 2], 16).unwrap_or(0); c.len() == 7 && p(1) > 150 && p(3) < 90 && p(5) < 110 };
    // Places as the language has them: x to the left, -y in front, z up.
    let on = |who: &str, piece: &str, more: &[Value]| { let mut all = vec![json!(["wear", "sweater", { "color": "#ffffff" }]), json!(["wear", "skirt", { "color": "#203050" }]), json!(["layer", piece, {}])]; all.extend_from_slice(more); json!({ "do": "make", "base": who, "parts": all }) };
    let spot = |p: [f64; 3]| json!(["sticker", "circle", { "near": p, "size": 0.07, "color": "#d02040" }]);
    for (who, k) in [("woman", 1.0), ("girl", 1.58 / 1.68)] {
        // The front, over the pleats, and the side of a skirt; the chest, the back and a sleeve from above.
        for (piece, p, from, way) in [("skirt", [0.05, -0.4, 0.88], [0.05, 0.88, 2.0], [0.0, 0.0, -1.0]), ("skirt", [0.4, 0.0, 0.86], [2.0, 0.86, 0.0], [-1.0, 0.0, 0.0]), ("top", [0.07, -0.3, 1.12], [0.07, 1.12, 2.0], [0.0, 0.0, -1.0]), ("top", [0.0, 0.4, 1.20], [0.0, 1.20, -2.0], [0.0, 0.0, 1.0]), ("top", [0.36, 0.02, 1.7], [0.36, 2.2, -0.02], [0.0, -1.0, 0.0])] {
            let (p, from) = (p.map(|c| c * k), from.map(|c| c * k));
            ask(&mut d, on(who, piece, &[spot(p)]));
            let there = colour(&mut d, from, way);
            assert!(red(&there), "{who}: {piece} at {p:?} is {there}");
        }
        // A line stays at its height all the way over the pleats.
        ask(&mut d, on(who, "skirt", &[json!(["brush", null, { "near": [[-0.15 * k, -0.4, 0.88 * k], [0.15 * k, -0.4, 0.88 * k]], "size": 0.02, "color": "#d02040", "soft": 0 }])]));
        let hit = (-13..=13).filter(|i| red(&colour(&mut d, [f64::from(*i) * 0.01 * k, 0.88 * k, 2.0], [0.0, 0.0, -1.0]))).count();
        assert!(hit >= 25, "{who}: the line has gaps, {hit} of 27 places");
        assert!(!red(&colour(&mut d, [0.0, 0.92 * k, 2.0], [0.0, 0.0, -1.0])));
    }
}

#[test]
fn only_what_changed_is_sent() {
    let mut d = Desk::default();
    let of = |c: &str, back: f64, waist: f64| vec![json!(["body", null, { "waist": waist }]), json!(["hair", "long", { "color": c }]), json!(["hairback", null, { "length": back }]), json!(["wear", "hoodie", {}])];
    let (first, data) = make(&mut d, &of("#5a86c0", 1.5, 1.0), true);
    assert_eq!(first["kind"], "all");
    assert!(first["file"][1].as_u64() > Some(100_000) && data.len() > 4_000_000);
    let kind = |d: &mut Desk, p: Vec<Value>, hair: bool| { let (s, b) = make(d, &p, hair); (s["kind"].as_str().expect("kind").to_string(), s["pictures"].as_array().map_or(0, Vec::len), b.len()) };
    assert_eq!(kind(&mut d, of("#5a86c0", 1.5, 1.0), true), ("same".into(), 0, 0));
    let (k, n, size) = kind(&mut d, of("#c03050", 1.5, 1.0), false);
    assert!(k == "paint" && (1..=6).contains(&n) && size < data.len() / 2, "{k} {n} {size}");
    let (k, _, size) = kind(&mut d, of("#c03050", 1.9, 1.0), true);
    assert!(k == "hair" && size < 6_000_000, "{k} {size}");
    // The page asks for the rest when it is done with the hair.
    let (k, ..) = kind(&mut d, of("#c03050", 1.6, 1.0), false);
    assert_eq!(k, "all");
    assert_eq!(kind(&mut d, of("#c03050", 1.6, 0.95), true).0, "all");
    let (s, _) = ask(&mut d, json!({ "do": "again" }));
    assert!(s["kind"] == "all" && s["pictures"].as_array().map_or(0, Vec::len) > 8);
}

/// Paints like a hand, then makes the character again from what the desk said: nothing may change.
#[test]
fn what_is_painted_live_is_what_the_recipe_paints() {
    let mut d = Desk::default();
    let mut parts = vec![json!(["wear", "hoodie", {}]), json!(["layer", "top", { "name": "bajo", "blend": "multiply", "opacity": 0.8 }]), json!(["brush", null, { "points": "0.2,0.4 0.4,0.4", "size": 0.03, "color": "#2040c0" }]), json!(["layer", "top", { "name": "mano" }]), json!(["layer", "top", { "name": "alto", "opacity": 0.6 }]), json!(["sticker", "star", { "at": [0.26, 0.55], "size": 0.1 }])];
    make(&mut d, &parts, false);
    let at = |parts: &[Value]| parts.iter().position(|p| p[2]["name"] == "alto").expect("layer");
    // Down the chest and out into the air, over the neck and back in two moves.
    let zigzag: Vec<[f64; 2]> = (0..40).map(|i| { let t = f64::from(i) / 39.0; [0.16 * (9.0 * t).sin(), 1.22 - 0.22 * t] }).collect();
    for part in [json!(["brush", null, { "size": 0.018, "color": "#c02030", "soft": 0.4 }]), json!(["erase", null, { "size": 0.03, "opacity": 0.7 }]), json!(["blur", null, { "size": 0.05 }]), json!(["brush", null, { "size": 0.012, "color": "#20a040", "mirror": true, "opacity": 0.5 }])] {
        let go = |phase: &str, rays: &[[f64; 2]]| json!({ "do": "paint", "phase": phase, "layer": 1, "part": part, "rays": front(rays) });
        let (s, b) = ask(&mut d, go("start", &zigzag[..3]));
        assert!(s["area"].is_array() && !b.is_empty(), "{part}: nothing to see at once");
        ask(&mut d, go("move", &zigzag[3..21]));
        let (s, _) = ask(&mut d, go("move", &zigzag[21..]));
        let area = s["area"].as_array().expect("area").iter().map(|x| x.as_u64().expect("number")).collect::<Vec<_>>();
        assert!(area[2] - area[0] < 1800, "{part}: {area:?}");
        let (s, b) = ask(&mut d, go("end", &[]));
        assert!(!b.is_empty() && s["id"].is_string());
        let strokes = s["points"].as_array().expect("points").clone();
        assert!(!strokes.is_empty(), "{part}");
        for p in strokes {
            let mut new = part.clone();
            new[2]["points"] = p;
            let i = at(&parts);
            parts.insert(i, new);
        }
        let (s, _) = make(&mut d, &parts, false);
        assert_eq!(s["kind"], "same", "{part}: the recipe paints something else");
    }
    // The bucket and a sticker that is dragged about before it is let go.
    let go = |phase: &str, part: &Value, at: [f64; 2]| json!({ "do": "paint", "phase": phase, "layer": 1, "part": part, "rays": front(&[at]) });
    let star = json!(["sticker", "heart", { "size": 0.06, "turn": 20.0, "color": "#e04080" }]);
    for p in [[0.0, 1.1], [0.05, 1.12], [0.08, 1.05]] {
        assert!(!ask(&mut d, go("stick", &star, p)).1.is_empty());
    }
    let (s, _) = ask(&mut d, go("stuck", &star, [0.06, 1.08]));
    let mut new = star;
    new[2]["at"] = s["at"].clone();
    let i = at(&parts);
    parts.insert(i, new);
    let pour = json!(["bucket", null, { "color": "#f0e0a0", "reach": 0.2 }]);
    let (s, _) = ask(&mut d, go("pour", &pour, [-0.10, 1.0]));
    let mut new = pour;
    new[2]["at"] = s["at"].clone();
    parts.insert(i + 1, new);
    assert_eq!(make(&mut d, &parts, false).0["kind"], "same");
    // And made from nothing it is the same picture.
    let id = |s: &Value| s["toons"].as_array().expect("toons").iter().find(|t| t["name"] == "top").expect("top")["map"].clone();
    let mut fresh = Desk::default();
    let (a, _) = make(&mut fresh, &parts, false);
    let (b, _) = ask(&mut d, json!({ "do": "again" }));
    assert_eq!(id(&a), id(&b));
    // A gesture that is given up leaves nothing.
    ask(&mut d, json!({ "do": "paint", "phase": "start", "layer": 1, "part": ["brush", null, { "size": 0.05 }], "rays": front(&zigzag[..9]) }));
    ask(&mut d, json!({ "do": "paint", "phase": "cancel", "layer": 1 }));
    let (s, _) = ask(&mut d, json!({ "do": "colour", "on": "top", "uv": [0.26, 0.55] }));
    assert!(s["colour"].is_string());
    assert_eq!(make(&mut d, &parts, false).0["kind"], "same");
}

#[test]
fn painting_goes_over_a_piece_that_had_no_place_for_it() {
    // A pleated skirt repeats its picture; with a layer on it every pleat gets a place of its own.
    let mut d = Desk::default();
    let parts = [json!(["layer", "skirt", {}])];
    let (s, _) = make(&mut d, &parts, false);
    assert!(s["pieces"].as_array().expect("pieces").iter().any(|p| p["name"] == "skirt" && p["canvas"] == true));
    let (p, _) = ask(&mut d, json!({ "do": "pick", "ray": front(&[[0.03, 0.80]])[0] }));
    assert_eq!(p["on"], "skirt");
    let go = |phase: &str, x: &[f64]| json!({ "do": "paint", "phase": phase, "layer": 0, "part": ["brush", null, { "size": 0.02, "color": "#ff0000" }], "rays": front(&x.iter().map(|x| [*x, 0.80]).collect::<Vec<_>>()) });
    ask(&mut d, go("start", &[-0.10, -0.05]));
    ask(&mut d, go("move", &[0.0, 0.05, 0.10]));
    let (s, _) = ask(&mut d, go("end", &[]));
    let strokes = s["points"].as_array().expect("points");
    let mut all = parts.to_vec();
    all.extend(strokes.iter().map(|p| json!(["brush", null, { "size": 0.02, "color": "#ff0000", "points": p }])));
    assert_eq!(make(&mut d, &all, false).0["kind"], "same");
    let (c, _) = ask(&mut d, json!({ "do": "colour", "ray": front(&[[0.03, 0.80]])[0] }));
    assert_eq!(c["colour"], "#ff0000");
    let (n, b) = ask(&mut d, json!({ "do": "net", "on": "skirt" }));
    let uv = floats(&n["lines"], &b);
    assert!(uv.len() > 400 && uv.iter().all(|c| (0.0..=1.0).contains(c)));
}

#[test]
fn a_lock_is_drawn_under_the_pointer_and_changed_by_hand() {
    let mut d = Desk::default();
    make(&mut d, &[json!(["hair", "bare", {}]), json!(["head", null, { "width": 1.06, "crown": 1.05 }])], true);
    let part = json!(["strand", "free", { "width": 0.05 }]);
    // From the parting over the brow down beside the cheek, as seen from the front.
    let line: Vec<[f64; 2]> = (0..30).map(|i| { let t = f64::from(i) / 29.0; [0.02 + 0.10 * t.sqrt(), 1.50 - 0.22 * t * t - 0.02 * t] }).collect();
    let (mut s, mut b) = (Value::Null, Vec::new());
    for (i, w) in line.chunks(5).enumerate() {
        (s, b) = ask(&mut d, json!({ "do": "draw", "start": i == 0, "rays": front(w), "lift": 0.03, "part": part }));
    }
    let pos = floats(&s["pos"], &b);
    assert!(pos.len() > 300 && pos.iter().all(|c| c.is_finite()));
    let middle = floats(&s["lines"][0], &b);
    let near = |x: f64, y: f64, line: &[f32]| line.chunks_exact(3).map(|p| (f64::from(p[0]) - x).hypot(f64::from(p[1]) - y)).fold(f64::MAX, f64::min);
    for p in &line[8..] {
        assert!(near(p[0], p[1], &middle) < 0.012, "{p:?} is {:.3} m off", near(p[0], p[1], &middle));
    }
    // The recipe takes it as it is, and it is there to be touched.
    let mut own = part;
    own[2]["points"] = s["points"].clone();
    let parts = vec![json!(["hair", "bare", {}]), json!(["head", null, { "width": 1.06, "crown": 1.05 }]), own.clone()];
    make(&mut d, &parts, true);
    let (hit, _) = ask(&mut d, json!({ "do": "strand", "ray": front(&[line[20]])[0] }));
    assert_eq!((&hit["group"], &hit["number"]), (&json!(false), &json!(0)));
    assert_eq!(ask(&mut d, json!({ "do": "strand", "ray": front(&[[-0.3, 1.2]])[0] })).0, json!({}));
    // A point follows the pointer.
    let (old, _) = ask(&mut d, json!({ "do": "lock", "part": own }));
    let to = place(&old["handles"][2]) + Vec3::new(0.02, 0.01, 0.0);
    let (new, _) = ask(&mut d, json!({ "do": "lock", "part": own, "change": { "handle": 2, "ray": [to.x, to.y, 3.0, 0.0, 0.0, -1.0] } }));
    assert!((place(&new["handles"][2]) - to).len() < 1e-3, "{} {to:?}", new["handles"][2]);
    assert!((place(&new["handles"][0]) - place(&old["handles"][0])).len() < 1e-4);
    // Moved as a whole, drawn out, mirrored, with a point more.
    let (new, _) = ask(&mut d, json!({ "do": "lock", "part": own, "change": { "matrix": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0.03, 0, 0.01, 1] } }));
    for (a, b) in new["handles"].as_array().expect("handles").iter().zip(old["handles"].as_array().expect("handles")) {
        assert!((place(a) - place(b) - Vec3::new(0.03, 0.0, 0.01)).len() < 1e-3);
    }
    let long = |s: &Value| s["long"].as_f64().expect("length");
    for (k, by) in [(1.5, 1.5), (0.6, 0.6)] {
        let (new, _) = ask(&mut d, json!({ "do": "lock", "part": own, "change": { "longer": k } }));
        assert!((long(&new) / long(&old) - by).abs() < 0.08, "{k}: {}", long(&new) / long(&old));
    }
    let (new, _) = ask(&mut d, json!({ "do": "lock", "part": own, "change": { "flip": true, "insert": 0.5 } }));
    assert_eq!(new["handles"].as_array().map(Vec::len), old["handles"].as_array().map(|h| h.len() + 1));
    assert!(place(&new["handles"][2]).x < 0.0);
    // Drawn over: it goes the new way.
    let bow: Vec<[f64; 2]> = (0..16).map(|i| { let p = line[12 + i]; [p[0] + 0.03 * (f64::from(i as i32) / 15.0 * std::f64::consts::PI).sin(), p[1]] }).collect();
    let (new, b) = ask(&mut d, json!({ "do": "lock", "part": own, "change": { "retouch": front(&bow) } }));
    let middle = floats(&new["lines"][0], &b);
    assert!(near(bow[8][0], bow[8][1], &middle) < 0.015, "{}", near(bow[8][0], bow[8][1], &middle));
    assert!(d.call(&json!({ "do": "lock", "part": ["strand", "free", {}] }).to_string()).is_err_and(|e| e.contains("points=")));
}

#[test]
fn a_style_falls_apart_into_locks_that_look_the_same() {
    let mut d = Desk::default();
    let style = vec![json!(["hair", "long", {}]), json!(["strands", "crown", { "count": 5 }])];
    let (_, before) = make(&mut d, &style, false);
    let (group, _) = ask(&mut d, json!({ "do": "loosen", "group": 0 }));
    assert_eq!(group["strands"].as_array().map(Vec::len), Some(5));
    let (all, _) = ask(&mut d, json!({ "do": "loosen" }));
    let all = all["strands"].as_array().expect("strands").clone();
    assert!(all.len() > 40 && before.len() > 1000, "{} locks", all.len());
    let mut parts = vec![json!(["hair", "long", { "own": false }])];
    parts.extend(all.into_iter().map(|a| json!(["strand", "free", a])));
    make(&mut d, &parts, false);
    let (lines, b) = ask(&mut d, json!({ "do": "strands" }));
    let low = lines["strands"].as_array().expect("strands").iter().flat_map(|l| floats(&l["line"], &b).chunks_exact(3).map(|p| p[1]).collect::<Vec<_>>()).fold(f32::MAX, f32::min);
    assert!((0.6..1.15).contains(&low), "long hair ends at {low}");
}

#[test]
fn a_hand_goes_where_it_is_taken_and_a_pose_through_a_file() {
    let mut d = Desk::default();
    make(&mut d, &[], false);
    let (s, _) = ask(&mut d, json!({ "do": "reach", "grip": "hand_l", "to": [0.25, 1.35, 0.25], "pose": { "leftUpperArm": [0.0, 0.0, -60.0] } }));
    let turns = s["pose"].as_object().expect("pose");
    assert!(turns.contains_key("leftUpperArm") && turns.contains_key("leftLowerArm") && !turns.contains_key("rightUpperArm"), "{turns:?}");
    assert!(d.call(&json!({ "do": "reach", "grip": "nose", "to": [0, 0, 0] }).to_string()).is_err_and(|e| e.contains("hand_l")));
    let frames = json!([{ "time": 0.0, "turns": { "head": [0.0, 0.0, 0.0, 1.0] }, "hips": [0, 0, 0], "faces": { "happy": 0.5 } }, { "time": 0.5, "turns": { "head": [0.0, 0.3826834, 0.0, 0.9238795] }, "hips": [0.0, 0.05, 0.0], "faces": { "happy": 1.0 } }]);
    let (_, file) = ask(&mut d, json!({ "do": "motion", "frames": frames }));
    assert_eq!(&file[..4], b"glTF");
    let (s, _) = ask(&mut d, json!({ "do": "play", "data": base64(&file) }));
    let back = s["frames"].as_array().expect("frames");
    let last = back.last().expect("a moment");
    assert!((last["turns"]["head"][1].as_f64().expect("turn").abs() - 0.3827).abs() < 1e-3 && (last["hips"][1].as_f64().expect("hips") - 0.05).abs() < 1e-3 && last["faces"]["happy"] == 1.0, "{last}");
}

fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    b.chunks(3).flat_map(|c| { let n = c.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - c.len())); (0..4).map(move |i| if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }) }).collect()
}

#[test]
fn questions_that_make_no_sense_are_answered_with_words() {
    let mut d = Desk::default();
    let mut bad = |q: Value| d.call(&q.to_string()).err().unwrap_or_else(|| panic!("{q} was answered"));
    assert!(bad(json!({ "do": "paint", "phase": "start", "layer": 0 })).contains("no character"));
    assert!(bad(json!({ "do": "make", "base": "robot" })).contains("woman"));
    assert!(bad(json!({ "do": "make", "parts": [["wear", "armor", {}]] })).contains("hoodie"));
    assert!(bad(json!({ "do": "make", "parts": [["prop", "head", { "file": "hat.glb" }]] })).contains("hat.glb"));
    assert!(bad(json!({ "do": "sing" })).contains("sing"));
}

#[test]
fn the_desk_tells_the_maps_of_the_clothes() {
    let mut d = Desk::default();
    make(&mut d, &[json!(["wear", "sweater", {}]), json!(["wear", "skirt", {}])], false);
    let (r, data) = ask(&mut d, json!({ "do": "weave" }));
    let all = r["weaves"].as_array().expect("maps").clone();
    let top = all.iter().find(|w| w["name"] == "top").expect("top");
    let (at, n, side) = (top["at"][0].as_u64().expect("place") as usize, top["at"][1].as_u64().expect("length") as usize, |k: &str| top[k].as_u64().expect("side") as usize);
    assert_eq!(n, 4 * side("w") * side("h"));
    let px: Vec<&[u8]> = data[at..at + n].chunks_exact(4).collect();
    // Red and green lean the surface, blue says where threads show, and the last how open a place is.
    let lean = |v: u8| (f64::from(v) / 127.5 - 1.0).powi(2);
    assert!(px.iter().all(|p| lean(p[0]) + lean(p[1]) < 1.02) && px.iter().any(|p| lean(p[0]) + lean(p[1]) > 0.02));
    assert!(px.iter().any(|p| p[2] > 200) && px.iter().any(|p| p[2] < 60), "threads on the cloth and none on its seams");
    assert!(px.iter().any(|p| p[3] > 240) && px.iter().any(|p| p[3] < 225), "{:?}", px.iter().map(|p| p[3]).min());
    // The scans of its fabrics come along, and where every corner lies on them.
    let tiles: Vec<&str> = r["tiles"].as_array().expect("scans").iter().filter_map(|t| t["name"].as_str()).collect();
    let woven = r["woven"].as_array().expect("places");
    assert!(tiles.contains(&"knit") && woven.iter().any(|w| w["name"] == "top" && w["tile"] == "knit"), "{tiles:?}");
    for t in r["tiles"].as_array().expect("scans") { assert!((0.05..0.5).contains(&t["side"].as_f64().expect("metres")) && t["at"][1].as_u64() == t["w"].as_u64().zip(t["h"].as_u64()).map(|(w, h)| 4 * w * h)) }
    // What the page has is not sent again.
    let known: Vec<Value> = all.iter().chain(r["tiles"].as_array().expect("scans")).map(|w| w["id"].clone()).collect();
    let (again, _) = ask(&mut d, json!({ "do": "weave", "known": known }));
    assert!(["weaves", "tiles"].iter().all(|k| again[k].as_array().expect("pictures").iter().all(|w| w["at"].is_null())));
}

/// Clothes hang on the desk, and are told moment by moment how they lie.
#[test]
fn clothes_swing_on_the_desk() {
    let mut d = Desk::default();
    assert!(d.call(&json!({ "do": "hang" }).to_string()).is_err(), "nobody is there");
    make(&mut d, &[json!(["wear", "sweater", {}]), json!(["wear", "skirt", {}])], false);
    let (r, _) = ask(&mut d, json!({ "do": "hang" }));
    let (pieces, bones) = (r["pieces"].as_array().expect("pieces").clone(), r["bones"].as_array().expect("bones").len());
    assert!(["top", "skirt"].iter().all(|n| pieces.iter().any(|p| p["name"] == *n)));
    let count: usize = pieces.iter().map(|p| p["n"].as_u64().expect("corners") as usize).sum();
    let still: Vec<f64> = (0..bones).flat_map(|_| [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]).collect();
    let (_, a) = ask(&mut d, json!({ "do": "swing", "at": still, "dt": 0.016 }));
    assert_eq!(a.len(), 4 * 6 * count);
    let (r, b) = ask(&mut d, json!({ "do": "swing", "at": still, "dt": 0.016, "wind": [0, 0, 8], "tight": true, "say": true }));
    assert_eq!(b.len(), 4 * 7 * count);
    assert!(b[..a.len()] != a[..], "it moves");
    let top = r["fits"].as_array().expect("fits").iter().find(|f| f["name"] == "top").expect("top").clone();
    assert!(top["cloth"] == "knit" && top["weight"].as_f64().expect("grams") > 200.0, "{top}");
    // Bones that are missing, and another figure without anything hung.
    assert!(d.call(&json!({ "do": "swing", "at": [1, 2, 3], "dt": 0.016 }).to_string()).is_err());
    make(&mut d, &[json!(["wear", "tshirt", {}])], false);
    assert!(d.call(&json!({ "do": "swing", "at": still, "dt": 0.016 }).to_string()).is_err());
}

#[test]
fn the_desk_takes_a_final_picture() {
    let d = &mut Desk::default();
    // The camera is told from the hips. Nothing has to be on the desk.
    let q = |more: Value| {
        let mut q = json!({ "do": "take", "base": "girl", "parts": [["wear", "tshirt", {}], ["wear", "shorts", {}], ["photo", Value::Null, { "background": "clear" }], ["drape", "quick", {}]], "joints": [["leftUpperArm", 0, 0, -70], ["rightUpperArm", 0, 0, 70]], "eye": [0.4, 0.1, 4.6], "at": [0, -0.1, 0], "lens": 22, "w": 90, "h": 120 });
        more.as_object().expect("keys").iter().for_each(|(k, v)| q[k] = v.clone());
        q
    };
    let (r, a) = ask(d, q(json!({})));
    assert_eq!((r["w"].as_u64(), r["h"].as_u64(), a.len()), (Some(90), Some(120), 4 * 90 * 120));
    let solid = |a: &[u8]| a.chunks_exact(4).map(|p| p[3] > 128).collect::<Vec<bool>>();
    let there = solid(&a);
    let row = |y: usize| there[y * 90..(y + 1) * 90].iter().filter(|p| **p).count();
    assert!(!there[0] && there[60 * 90 + 45] && row(2) == 0 && (0..120).any(|y| row(y) > 12), "the figure stands in the middle");
    // From nearer it fills more of the picture; another pose is another picture.
    let (_, near) = ask(d, q(json!({ "eye": [0.2, 0.1, 2.3] })));
    assert!(solid(&near).iter().filter(|p| **p).count() > 2 * there.iter().filter(|p| **p).count());
    let (_, up) = ask(d, q(json!({ "joints": [["leftUpperArm", 0, 0, 40]] })));
    assert!(solid(&up) != there);
    for bad in [json!({ "eye": [0, 0, 0], "at": [0, 0, 0] }), json!({ "w": 4096, "h": 4096 }), json!({ "eye": "there" }), json!({ "joints": [[1, 2]] })] {
        assert!(d.call(&q(bad.clone()).to_string()).is_err(), "{bad}");
    }
}
