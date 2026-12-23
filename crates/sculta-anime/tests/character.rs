//! Whole characters: sound meshes in every style, clothes that do not cut through each other, and
//! a file other programs can read.

use sculta_anime::describe::{describe, Arg, BASES, FACES, KEYS};
use sculta_anime::model::Model;
use sculta_anime::{pose, vrm};
use std::f64::consts::PI;

fn args(list: &[(&str, &str)]) -> Vec<(String, Arg)> {
    list.iter()
        .map(|(k, v)| {
            let arg = match *v {
                "true" => Arg::Flag(true),
                t => t.parse().map_or_else(|_| Arg::Text(t.into()), Arg::Num),
            };
            ((*k).to_string(), arg)
        })
        .collect()
}

fn build(base: &str, list: &[(&str, &str)]) -> Model {
    describe(base, &args(list)).unwrap_or_else(|e| panic!("{base} {list:?}: {e}")).build()
}

fn check(m: &Model, what: &str) {
    assert!((15_000..60_000).contains(&m.triangles()), "{what}: {} triangles", m.triangles());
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
fn every_style_gives_sound_meshes() {
    let hair = ["bob", "short", "long", "hime", "wavy", "spiky", "messy", "twin_tails", "low_twin", "ponytail", "buns"];
    let tops = ["sailor", "shirt", "tshirt", "sweater", "hoodie", "blazer"];
    let bottoms = ["skirt", "pants", "shorts"];
    let necks = ["none", "bow", "tie", "scarf"];
    let shoes = ["loafers", "sneakers", "boots"];
    let socks = ["none", "ankle", "knee", "thigh", "tights"];
    let bangs = ["straight", "swept", "parted", "spiky", "none"];
    for (i, h) in hair.iter().enumerate() {
        let list = [
            ("hair", *h),
            ("top", tops[i % 6]),
            ("bottom", bottoms[i % 3]),
            ("neck", necks[i % 4]),
            ("shoes", shoes[(i + 1) % 3]),
            ("socks", socks[i % 5]),
            ("bangs", bangs[i % 5]),
            ("cat_ears", "true"),
            ("glasses", "true"),
            ("hair_bow", "true"),
            ("ahoge", "true"),
        ];
        let base = BASES[i % BASES.len()];
        check(&build(base, &list), &format!("{base} {list:?}"));
    }
}

#[test]
fn extreme_measures_still_build() {
    for list in [
        [("heads", "2.4"), ("height", "0.3"), ("back", "4.5"), ("spiky", "1"), ("wave", "1.5"), ("volume", "2")],
        [("heads", "8"), ("height", "2.5"), ("back", "0.3"), ("spiky", "0"), ("wave", "0"), ("volume", "0")],
    ] {
        check(&build("girl", &list), &format!("{list:?}"));
    }
}

/// Faces point outwards: a piece that encloses space has a positive volume.
#[test]
fn closed_pieces_face_outwards() {
    let m = build("girl", &[("hair", "twin_tails"), ("glasses", "true"), ("cat_ears", "true"), ("neck", "scarf"), ("hair_bow", "true")]);
    for name in ["hair", "hair_ties", "glasses", "cat_ears", "shoes", "soles", "scarf", "hair_bow"] {
        let g = &m.parts.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name}")).mesh;
        let volume: f64 = g.triangles().map(|t| t.map(|i| g.pos[i as usize])).map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum();
        assert!(volume > 0.0, "{name} is inside out ({volume})");
    }
}

/// What is worn below stays under what hangs over it.
#[test]
fn skirts_and_trousers_stay_under_the_top() {
    // The two ends of the body shapes and the shortest figure; the others lie in between.
    for base in ["girl", "man", "chibi"] {
        for top in ["sailor", "shirt", "tshirt", "sweater", "hoodie", "blazer"] {
            for (bottom, part) in [("skirt", "skirt"), ("pants", "trousers")] {
                let m = build(base, &[("top", top), ("bottom", bottom)]);
                let find = |n: &str| &m.parts.iter().find(|p| p.name == n).expect("garment").mesh;
                let (over, under) = (find("top"), find(part));
                // Torso only: the arms are straight out.
                let hip = m.bones.iter().find(|b| b.name == "leftUpperArm").expect("bone").at;
                let hem = over.pos.iter().filter(|p| p.x.abs() < hip.x).map(|p| p.y).fold(f64::MAX, f64::min);
                let mut cut = 0;
                let mut seen = 0;
                for p in under.pos.iter().filter(|p| p.y > hem + 0.012) {
                    let a = p.x.atan2(p.z);
                    // The outermost cloth of the top near this place.
                    let out = over
                        .pos
                        .iter()
                        .filter(|q| (q.y - p.y).abs() < 0.03 && ((q.x.atan2(q.z) - a + 3.0 * PI).rem_euclid(2.0 * PI) - PI).abs() < 0.16)
                        .map(|q| q.x.hypot(q.z))
                        .fold(0.0, f64::max);
                    // An open blazer shows what is behind its front edges.
                    if out > 0.0 && !(top == "blazer" && a.abs() < 0.5) {
                        seen += 1;
                        cut += usize::from(p.x.hypot(p.z) > out);
                    }
                }
                assert!(seen > 20 && cut == 0, "{base}: {cut} of {seen} points of the {part} stick out of the {top}");
            }
        }
    }
}

#[test]
fn expressions_move_the_face_and_nothing_else() {
    let m = build("girl", &[]);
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
    let height = |m: &Model| m.parts.iter().find(|p| p.name == "lash").map(|p| p.mesh.pos.iter().map(|p| p.y).fold(0.0, f64::max)).expect("lash");
    let blink = m.posed(&Vec::new(), &[("blink", 1.0)]);
    assert!(height(&m) - height(&blink) > 0.015);
}

#[test]
fn poses_keep_the_feet_on_the_ground() {
    let m = build("girl", &[]);
    for name in pose::POSES {
        let p = m.posed(&pose::named(name).expect("pose"), &[]);
        let low = p.bounds()[0].y;
        assert!(low.abs() < 1e-9, "{name}: {low}");
        check(&p, name);
        let hand = |m: &Model| m.bones.iter().find(|b| b.name == "rightHand").expect("hand").at.y;
        if name == "stand" {
            assert!(hand(&m) - hand(&p) > 0.3, "arms hang down");
        }
        if name == "wave" {
            assert!(hand(&p) > hand(&m), "the hand is up");
        }
    }
}

#[test]
fn the_file_is_a_valid_vrm() {
    let m = build("girl", &[("hair", "twin_tails")]);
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
    let err = |list: &[(&str, &str)]| describe("girl", &args(list)).expect_err("should fail");
    assert!(err(&[("hair", "mohawk")]).contains("twin_tails"));
    assert!(err(&[("haircolor", "#fff")]).contains("hair_color"));
    assert!(err(&[("heads", "20")]).contains("2.4..8"));
    assert!(err(&[("eyes", "blue")]).contains("#3f8fd6"));
    assert!(describe("robot", &[]).expect_err("base").contains("chibi"));
    // Every keyword that takes a value is understood.
    for k in KEYS {
        let e = describe("girl", &[(k.to_string(), Arg::Num(-1e9))]);
        assert!(!e.err().is_some_and(|e| e.starts_with("unknown keyword")), "{k}");
    }
    for f in FACES {
        let d = describe("girl", &args(&[("face", f)])).expect(f);
        let m = d.build();
        assert!(f == "calm" || m.shapes.iter().any(|s| s.name == f), "{f} has no shape");
    }
}
