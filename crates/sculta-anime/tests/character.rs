//! Characters from parts: sound meshes in every style, professional proportions, clothes that do
//! not cut through each other, parts that change nothing but themselves, and a file others read.

use sculta_anime::character::Character;
use sculta_anime::mesh::Mesh;
use sculta_anime::model::Model;
use sculta_anime::parts::{base, keep, shown, Arg, Part, BASES, FACES, KINDS, SHOWS};
use sculta_anime::{pose, vrm};
use std::f64::consts::PI;

/// A part from its call: `eyes cat gap=1.05`.
fn part(call: &str) -> Part {
    let mut words = call.split_whitespace();
    let name = words.next().expect("a name");
    let (keys, word): (Vec<&str>, Vec<&str>) = words.partition(|w| w.contains('='));
    let args = keys.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| {
        let arg = match v {
            "true" => Arg::Flag(true),
            t => t.parse().map_or_else(|_| Arg::Text(t.into()), Arg::Num),
        };
        (k.to_string(), arg)
    });
    Part::new(name, word.first().map(|w| (*w).to_string()), args.collect()).unwrap_or_else(|e| panic!("{call}: {e}"))
}

fn design(who: &str, parts: &[&str]) -> Character {
    let mut c = base(who).expect("base");
    for p in parts {
        c.apply(&part(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    }
    c
}

fn piece<'a>(m: &'a Model, name: &str) -> &'a Mesh {
    &m.parts.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name}")).mesh
}

fn bone(m: &Model, name: &str) -> [f64; 3] {
    m.bones.iter().find(|b| b.name == name).unwrap_or_else(|| panic!("no {name}")).at.to_array()
}

fn check(m: &Model, what: &str) {
    assert!((15_000..70_000).contains(&m.triangles()), "{what}: {} triangles", m.triangles());
    for p in &m.parts {
        let (g, what) = (&p.mesh, format!("{what}, {}", p.name));
        let n = g.pos.len();
        assert_eq!((g.nrm.len(), g.uv.len(), g.skin.len()), (n, n, n), "{what}: attributes");
        assert!(g.quads.iter().flatten().all(|i| (*i as usize) < n), "{what}: index out of range");
        assert!(g.pos.iter().all(|p| p.to_array().iter().all(|c| c.is_finite())), "{what}: bad position");
        assert!(g.nrm.iter().all(|n| (n.len() - 1.0).abs() < 1e-6), "{what}: bad normal");
        for s in &g.skin {
            let sum: f32 = s.iter().map(|e| e.1).sum();
            assert!((sum - 1.0).abs() < 1e-4, "{what}: weights add up to {sum}");
            assert!(s.iter().all(|e| (e.0 as usize) < m.bones.len()), "{what}: unknown bone");
        }
    }
}

#[test]
fn every_word_gives_sound_meshes() {
    // Each word of each part once, spread over the bases.
    let longest = KINDS.iter().map(|k| k.1.len()).max().expect("kinds");
    for i in 0..longest {
        let calls: Vec<String> = KINDS.iter().filter(|k| !k.1.is_empty() && !matches!(k.0, "panel" | "mark")).map(|k| format!("{} {}", k.0, k.1[i % k.1.len()])).collect();
        let calls: Vec<&str> = calls.iter().map(String::as_str).collect();
        let who = BASES[i % BASES.len()];
        check(&design(who, &calls).build(), &format!("{who} {calls:?}"));
    }
}

#[test]
fn extreme_measures_still_build() {
    for parts in [
        ["body heads=2.4 height=0.3 legs=0.6 waist=1.5", "head width=1.2 crown=1.25 chin=1.5", "eyes height=1.9 width=1.5 tilt=15", "hair wavy spiky=1 volume=2 wave=1.5", "hairback length=4.5", "wear hoodie fit=2.5"],
        ["body heads=8.5 height=2.5 legs=1.25 waist=0.7", "head width=0.8 crown=0.8 chin=0.6", "eyes height=0.5 width=0.6 lid=0.7", "hair short spiky=0 volume=0", "lock angle=180 length=4.5 width=0.25 lift=0.3", "wear skirt flare=2 hem=0.08"],
    ] {
        check(&design("girl", &parts).build(), &format!("{parts:?}"));
    }
}

/// The measures finished avatars share; the bases must keep them.
#[test]
fn bases_have_professional_proportions() {
    for who in ["girl", "boy", "woman", "man"] {
        let c = design(who, &[]);
        let (m, h) = (c.build(), c.shape.height);
        for (name, low, high) in [("leftUpperLeg", 0.52, 0.56), ("leftLowerLeg", 0.305, 0.335), ("leftFoot", 0.05, 0.07), ("leftUpperArm", 0.78, 0.82)] {
            let y = bone(&m, name)[1] / h;
            assert!((low..=high).contains(&y), "{who}: {name} at {y:.3} of the height");
        }
        assert!((6.5..=7.4).contains(&c.shape.heads) && c.odd_proportions().is_empty(), "{who}: {:?}", c.odd_proportions());
        // The skull is almost as deep as it is high, the nose left out.
        let face = piece(&m, "face");
        let head = h / c.shape.heads;
        let (front, back) = face.pos.iter().filter(|p| p.y > h - 0.45 * head).fold((f64::MIN, f64::MAX), |r, p| (r.0.max(p.z), r.1.min(p.z)));
        assert!((0.84..0.95).contains(&((front - back) / head)), "{who}: skull depth {:.2}", (front - back) / head);
        // Eyes wider than high.
        let white = piece(&m, "eye_white");
        let left: Vec<_> = white.pos.iter().filter(|p| p.x > 0.0).collect();
        let span = |f: fn(&sculta_core::math::Vec3) -> f64| left.iter().map(|p| f(p)).fold(f64::MIN, f64::max) - left.iter().map(|p| f(p)).fold(f64::MAX, f64::min);
        assert!(span(|p| p.x) / span(|p| p.y) > 1.2, "{who}: startled eyes");
    }
    let odd = design("girl", &["body legs=0.8", "eyes height=1.6"]).odd_proportions();
    assert!(odd.iter().any(|w| w.contains("legs=")) && odd.iter().any(|w| w.contains("eyes(")), "{odd:?}");
}

/// Adjusting one part leaves the others exactly as they were.
#[test]
fn parts_are_independent() {
    let same = |a: &Model, b: &Model, names: &[&str]| {
        for n in names {
            assert!(piece(a, n).pos.iter().zip(&piece(b, n).pos).all(|(p, q)| (*p - *q).len() < 1e-12), "{n} moved");
        }
    };
    let moved = |a: &Model, b: &Model, n: &str| assert!(piece(a, n).pos.iter().zip(&piece(b, n).pos).any(|(p, q)| (*p - *q).len() > 1e-5), "{n} did not move");
    let clothes = ["top", "skirt", "socks", "shoes", "bow"];
    let plain = design("girl", &[]).build();
    let eyes = design("girl", &["eyes gap=1.06 height=0.9"]).build();
    same(&plain, &eyes, &clothes);
    same(&plain, &eyes, &["hair", "body", "mouth"]);
    moved(&plain, &eyes, "iris");
    let bangs = design("girl", &["bangs length=1.4"]).build();
    same(&plain, &bangs, &["face", "iris", "body"]);
    same(&plain, &bangs, &clothes);
    moved(&plain, &bangs, "hair");
    let skirt = design("girl", &["wear skirt hem=0.42"]).build();
    same(&plain, &skirt, &["face", "hair", "socks", "shoes"]);
    moved(&plain, &skirt, "skirt");
    // Naming a garment again adjusts it, and a later part keeps what an earlier one set.
    let c = design("girl", &["wear hoodie color=#112233", "wear hoodie fit=1.3", "eyes cat", "eyes gap=1.05"]);
    assert!((c.outfit.top_color[2] - 0.2).abs() < 1e-9 && (c.outfit.fit - 1.3).abs() < 1e-9);
    assert!(c.face.eye_tilt > 5.0 && (c.face.eye_gap - 1.05).abs() < 1e-9);
}

/// Painting is skipped when nothing it depends on changed; the result must not differ.
#[test]
fn reused_pictures_are_the_same_pictures() {
    let first = vrm::write(&design("girl", &["wear blazer"]).build());
    let _ = design("girl", &["wear blazer color=#883322"]).build();
    assert!(first == vrm::write(&design("girl", &["wear blazer"]).build()));
}

/// Faces point outwards: a piece that encloses space has a positive volume.
#[test]
fn closed_pieces_face_outwards() {
    let m = design("girl", &["hair twin_tails", "wear glasses", "wear cat_ears", "wear scarf", "wear hair_bow"]).build();
    for name in ["hair", "hair_ties", "glasses", "cat_ears", "feet", "shoes", "soles", "scarf", "hair_bow"] {
        let g = piece(&m, name);
        let volume: f64 = g.triangles().map(|t| t.map(|i| g.pos[i as usize])).map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum();
        assert!(volume > 0.0, "{name} is inside out ({volume})");
    }
}

/// What is worn below stays under what hangs over it.
#[test]
fn skirts_and_trousers_stay_under_the_top() {
    // The two ends of the body shapes and the shortest figure; the others lie in between.
    for who in ["girl", "man", "chibi"] {
        for top in ["sailor", "shirt", "tshirt", "sweater", "hoodie", "blazer"] {
            for (bottom, part) in [("skirt", "skirt"), ("pants", "trousers")] {
                let m = design(who, &[&format!("wear {top}"), &format!("wear {bottom}")]).build();
                let (over, under) = (piece(&m, "top"), piece(&m, part));
                // Torso only: the arms are straight out.
                let side = bone(&m, "leftUpperArm")[0];
                let hem = over.pos.iter().filter(|p| p.x.abs() < side).map(|p| p.y).fold(f64::MAX, f64::min);
                let (mut cut, mut seen) = (0, 0);
                for p in under.pos.iter().filter(|p| p.y > hem + 0.012) {
                    let a = p.x.atan2(p.z);
                    // The outermost cloth of the top near this place.
                    let near = |q: &&sculta_core::math::Vec3| (q.y - p.y).abs() < 0.03 && ((q.x.atan2(q.z) - a + 3.0 * PI).rem_euclid(2.0 * PI) - PI).abs() < 0.16;
                    let out = over.pos.iter().filter(near).map(|q| q.x.hypot(q.z)).fold(0.0, f64::max);
                    // An open blazer shows what is behind its front edges.
                    if out > 0.0 && !(top == "blazer" && a.abs() < 0.5) {
                        seen += 1;
                        cut += usize::from(p.x.hypot(p.z) > out);
                    }
                }
                assert!(seen > 20 && cut == 0, "{who}: {cut} of {seen} points of the {part} stick out of the {top}");
            }
        }
    }
}

/// A walking leg pushes the skirt along instead of coming through it.
#[test]
fn legs_stay_under_the_skirt_in_every_pose() {
    let m = design("girl", &[]).build();
    for name in pose::POSES {
        let p = shown(&m, name, "calm", &[]).expect("pose");
        let (skirt, body) = (piece(&p, "skirt"), piece(&p, "body"));
        let hem = skirt.pos.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        let (mut out, mut seen) = (0, 0);
        for q in body.pos.iter().filter(|q| q.y > hem + 0.05 && q.y < hem + 0.20 && q.x.abs() < 0.16) {
            // In front: the skirt near this place must reach further forward.
            let front = skirt.pos.iter().filter(|s| (s.y - q.y).abs() < 0.03 && (s.x - q.x).abs() < 0.03).map(|s| s.z).fold(f64::MIN, f64::max);
            if front > f64::MIN {
                seen += 1;
                out += usize::from(q.z > front + 0.002);
            }
        }
        assert!(seen > 20 && out == 0, "{name}: {out} of {seen} points of the legs come through the skirt");
    }
}

#[test]
fn expressions_move_the_face_and_nothing_else() {
    let m = design("girl", &[]).build();
    assert_eq!(m.shapes.len(), 9);
    for s in &m.shapes {
        assert!(!s.moves.is_empty(), "{} does nothing", s.name);
        for (part, d) in &s.moves {
            let p = &m.parts[*part];
            assert!(["face", "lash", "brow", "lid_line", "mouth"].contains(&p.name), "{} moves {}", s.name, p.name);
            assert_eq!(d.len(), p.mesh.pos.len());
        }
    }
    // Shut eyes: the lashes come down over the iris.
    let height = |m: &Model| piece(m, "lash").pos.iter().map(|p| p.y).fold(0.0, f64::max);
    assert!(height(&m) - height(&m.posed(&Vec::new(), &[("blink", 1.0)])) > 0.010);
}

#[test]
fn poses_keep_the_feet_on_the_ground() {
    let m = design("girl", &[]).build();
    for name in pose::POSES {
        let p = shown(&m, name, "calm", &[]).expect("pose");
        assert!(p.bounds()[0].y.abs() < 1e-9, "{name}");
        check(&p, name);
        let hand = |m: &Model| bone(m, "rightHand")[1];
        if name == "stand" {
            assert!(hand(&m) - hand(&p) > 0.3, "arms hang down");
        }
        if name == "wave" {
            assert!(hand(&p) > hand(&m), "the hand is up");
        }
    }
}

#[test]
fn one_part_can_be_looked_at_alone() {
    let m = design("girl", &[]).build();
    let left = |show: &str| {
        let mut m = m.clone();
        keep(&mut m, show).expect(show);
        m.parts.iter().map(|p| p.name).collect::<Vec<_>>()
    };
    assert!(SHOWS.iter().all(|s| !left(s).is_empty()));
    assert!(left("bald").contains(&"face") && !left("bald").contains(&"hair"));
    assert!(left("head").contains(&"hair") && !left("head").contains(&"top"));
    // The head fills the picture: no hands or feet far below it.
    let mut head = shown(&m, "stand", "calm", &[]).expect("pose");
    keep(&mut head, "bald").expect("bald");
    let [low, high] = head.bounds();
    assert!((high.y - low.y) < 1.5 * 1.58 / 6.6, "{} high", high.y - low.y);
    assert!(left("clothes").contains(&"top") && !left("clothes").contains(&"face"));
}

#[test]
fn the_file_is_a_valid_vrm() {
    let m = design("girl", &["hair twin_tails"]).build();
    let b = vrm::write(&m);
    let word = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().expect("four bytes")) as usize;
    assert_eq!((&b[..4], word(4), word(8)), (&b"glTF"[..], 2, b.len()));
    let text = word(12);
    let j: serde_json::Value = serde_json::from_slice(&b[20..20 + text]).expect("JSON");
    let bin = word(20 + text);
    assert_eq!(28 + text + bin, b.len());
    let size = |v: &serde_json::Value| v.as_u64().unwrap_or(0) as usize;
    for v in j["bufferViews"].as_array().expect("views") {
        assert!(size(&v["byteOffset"]) + size(&v["byteLength"]) <= bin);
    }
    for a in j["accessors"].as_array().expect("accessors") {
        let parts = match a["type"].as_str() { Some("SCALAR") => 1, Some("VEC2") => 2, Some("VEC3") => 3, Some("VEC4") => 4, _ => 16 };
        let width = if size(&a["componentType"]) == 5121 { 1 } else { 4 };
        assert_eq!(size(&a["count"]) * parts * width, size(&j["bufferViews"][size(&a["bufferView"])]["byteLength"]));
    }
    // VRM 1.0 asks for these bones.
    let human = &j["extensions"]["VRMC_vrm"]["humanoid"]["humanBones"];
    for bone in ["hips", "spine", "head", "UpperLeg", "LowerLeg", "Foot", "UpperArm", "LowerArm", "Hand"] {
        let names = if bone.starts_with(char::is_uppercase) { vec![format!("left{bone}"), format!("right{bone}")] } else { vec![bone.into()] };
        assert!(names.iter().all(|n| human[n]["node"].is_u64()), "missing {bone}");
    }
    assert_eq!(j["extensions"]["VRMC_springBone"]["springs"].as_array().map(Vec::len), Some(2));
}

#[test]
fn mistakes_are_answered_with_the_choices() {
    let word = |name: &str, w: &str| Part::new(name, Some(w.into()), vec![]).expect_err("should fail");
    assert!(word("hair", "mohawk").contains("twin_tails") && word("wear", "armor").contains("hoodie") && word("body", "tall").contains("heads"));
    let key = Part::new("eyes", None, vec![("colour".into(), Arg::Num(1.0))]).expect_err("key");
    assert!(key.contains("color") && key.contains("gap"));
    let bad = |call: &str| base("girl").expect("girl").apply(&part(call)).expect_err("should fail");
    assert!(bad("body heads=20").contains("2.4..8.5"));
    assert!(bad("eyes color=blue").contains("#3f8fd6"));
    assert!(bad("wear socks fit=1").contains("height"));
    assert!(base("robot").expect_err("base").contains("chibi"));
    let m = design("girl", &[]).build();
    assert!(shown(&m, "dance", "calm", &[]).expect_err("pose").contains("walk") && shown(&m, "t", "smug", &[]).expect_err("face").contains("happy"));
    assert!(FACES.iter().all(|f| *f == "calm" || m.shapes.iter().any(|s| s.name == *f)));
    // Every number a part lists is understood: out of range is an error, never ignored.
    for (name, words, keys) in KINDS.iter().filter(|k| k.0 != "wear") {
        for k in keys.iter() {
            let p = Part::new(name, words.first().map(|w| (*w).to_string()), vec![((*k).to_string(), Arg::Num(-1e9))]).expect("part");
            assert!(base("girl").expect("girl").apply(&p).is_err(), "{name}({k}=) is ignored");
        }
    }
}

#[test]
fn a_coat_goes_over_any_top_and_comes_off_again() {
    for top in ["wear tunic", "wear hoodie", "wear shirt"] {
        let bare = design("boy", &[top]).build();
        let worn = design("boy", &[top, "wear coat", "wear belt"]).build();
        check(&worn, top);
        for n in ["coat", "coat_skirt", "cuffs", "belt"] {
            assert!(!piece(&worn, n).quads.is_empty(), "{n} over {top}");
        }
        // The sleeves of the top are hidden, or they would push through those of the coat.
        assert!(piece(&worn, "top").quads.len() < piece(&bare, "top").quads.len(), "{top}");
        let off = design("boy", &[top, "wear coat", "wear no_coat"]).build();
        assert_eq!(off.parts.len(), bare.parts.len(), "{top}");
    }
}

#[test]
fn traced_hair_follows_its_outline() {
    let square = Arg::Points(vec![[-0.3, 0.6, 0.0], [0.3, 0.6, 0.0], [0.3, 0.9, 0.0], [-0.3, 0.9, 0.0]]);
    let mut c = design("boy", &["hair traced"]);
    for side in ["front", "back", "free"] {
        c.apply(&Part::new("panel", Some(side.into()), vec![("points".into(), square.clone())]).expect("panel")).expect("applies");
    }
    c.apply(&Part::new("mark", Some("front".into()), vec![("points".into(), square)]).expect("mark")).expect("applies");
    let m = c.build();
    check(&m, "traced");
    assert!(!piece(&m, "hair_cut").quads.is_empty());
    // Without the traced base there is nothing to lay a panel on, and a preset takes its place.
    assert!(design("boy", &[]).apply(&part("panel front")).is_err());
    assert!(design("boy", &["hair traced", "hair short"]).hair.traced.is_none());
}
