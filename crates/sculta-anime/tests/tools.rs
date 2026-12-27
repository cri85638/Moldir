//! The tools of a character editor: hair by hand, painted pictures, looks, poses and files.

use sculta_anime::character::Character;
use sculta_anime::mesh::Mesh;
use sculta_anime::model::Model;
use sculta_anime::parts::{base, Arg, Part};
use sculta_anime::vrm;

fn text(s: &str) -> Arg {
    Arg::Text(s.into())
}

fn num(n: f64) -> Arg {
    Arg::Num(n)
}

fn part(name: &str, word: &str, args: &[(&str, Arg)]) -> Part {
    let args = args.iter().map(|(k, a)| ((*k).to_string(), a.clone())).collect();
    Part::new(name, (!word.is_empty()).then(|| word.to_string()), args).unwrap_or_else(|e| panic!("{name} {word}: {e}"))
}

fn design(who: &str, parts: &[Part]) -> Character {
    let mut c = base(who).expect("base");
    for p in parts {
        c.apply(p).unwrap_or_else(|e| panic!("{p:?}: {e}"));
    }
    c
}

fn piece<'a>(m: &'a Model, name: &str) -> &'a Mesh {
    &m.parts.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name} in {:?}", m.parts.iter().map(|p| p.name).collect::<Vec<_>>())).mesh
}

/// What the file says, without its bytes.
fn json(b: &[u8]) -> serde_json::Value {
    let long = u32::from_le_bytes(b[12..16].try_into().expect("four bytes")) as usize;
    serde_json::from_slice(&b[20..20 + long]).expect("JSON")
}

fn sound(m: &Model) {
    for p in &m.parts {
        let g = &p.mesh;
        assert_eq!((g.nrm.len(), g.uv.len(), g.skin.len()), (g.pos.len(), g.pos.len(), g.pos.len()), "{}", p.name);
        assert!(g.pos.iter().chain(&g.nrm).all(|p| p.len().is_finite()) && g.quads.iter().flatten().all(|i| (*i as usize) < g.pos.len()), "{}", p.name);
        assert!(g.skin.iter().all(|s| (s.iter().map(|e| e.1).sum::<f32>() - 1.0).abs() < 1e-3 && s.iter().all(|e| (e.0 as usize) < m.bones.len())), "{}", p.name);
    }
}

const LOCK: &str = "0.10,1.05,-0.10 0.30,0.90,0.05 0.42,0.62,0.05 0.44,0.35,0.02 0.40,0.10,0.0";

#[test]
fn locks_by_hand_have_colours_of_their_own() {
    let red = part("strand", "free", &[("points", text(LOCK)), ("color", text("#c02030")), ("mirror", Arg::Flag(true))]);
    let blue = part("strands", "fringe", &[("count", num(5.0)), ("color", text("#2040c0")), ("section", text("diamond")), ("twist", num(90.0))]);
    let plain = part("strand", "free", &[("points", text(LOCK))]);
    let m = design("girl", &[part("hair", "bare", &[]), red.clone(), blue, plain]).build();
    sound(&m);
    let average = |n: &str| m.toons.iter().find(|t| t.name == n).expect("material").image.average();
    let (a, b) = (average("hair_2"), average("hair_3"));
    assert!(a[0] > 2.0 * a[2] && b[2] > 2.0 * b[0], "{a:?} {b:?}");
    let x = |n: &str| piece(&m, n).pos.iter().map(|p| p.x).fold(0.0, f64::max);
    assert!((x("hair_2") + piece(&m, "hair_2").pos.iter().map(|p| p.x).fold(0.0, f64::min)).abs() < 2e-3, "both sides");
    // Bare hair is only the cap; the style brings far more.
    let (bare, bob) = (design("girl", &[part("hair", "bare", &[])]).build(), design("girl", &[]).build());
    assert!(piece(&bare, "hair").quads.len() * 4 < piece(&bob, "hair").quads.len());
    // One colour too many is refused, not dropped.
    let mut c = design("girl", &[]);
    let many = (0..9).map(|i| c.apply(&part("strand", "free", &[("points", text(LOCK)), ("color", text(&format!("#{i}{i}4488")))]))).collect::<Vec<_>>();
    assert!(many[..8].iter().all(Result::is_ok) && many[8].as_ref().is_err_and(|e| e.contains("at most 8")));
}

#[test]
fn hair_swings_as_it_is_told() {
    let long = part("hair", "long", &[]);
    let of = |parts: &[Part]| design("girl", parts).build();
    let (usual, told) = (of(&[long.clone()]), of(&[long, part("swing", "all", &[("gravity", num(0.3))]), part("swing", "back", &[("stiff", num(0.5)), ("bones", num(3.0)), ("limit", num(60.0))])]));
    let back = |m: &Model| m.springs.iter().filter(|s| s.name.starts_with("back")).map(|s| (s.stiffness, s.gravity, s.limit, s.bones.len())).collect::<Vec<_>>();
    let (a, b) = (back(&usual), back(&told));
    assert!(!a.is_empty() && a.len() == b.len());
    // Four joints: three turn and one ends them.
    assert!(a.iter().zip(&b).all(|(a, b)| (b.0 / a.0 - 0.5).abs() < 0.02 && b.1 == 0.3 && b.2 == 60.0 && b.3 == 4), "{a:?} {b:?}");
    let j = json(&vrm::write(&told));
    let springs = j["extensions"]["VRMC_springBone"]["springs"].as_array().expect("springs");
    assert!(springs.iter().filter(|s| s["name"].as_str().is_some_and(|n| n.starts_with("fringe"))).all(|s| s["joints"][0]["gravityPower"] == 0.3));
}

#[test]
fn mistakes_with_hair_by_hand_are_answered() {
    let bad = |p: Part| design("girl", &[]).apply(&p).expect_err("should fail");
    assert!(bad(part("strand", "free", &[("points", text("0,1,0 0,1,0 0,1,0"))])).contains("one place"));
    assert!(bad(part("strand", "free", &[("points", text("0,1,0 a,1,0"))])).contains("half width"));
    assert!(bad(part("strand", "free", &[])).contains("root to the tip"));
    assert!(bad(part("strand", "free", &[("points", text(LOCK)), ("section", text("star"))])).contains("diamond"));
    assert!(bad(part("strand", "free", &[("points", text(LOCK)), ("depth", num(0.1))])).contains("picture"));
    assert!(bad(part("strands", "", &[])).contains("crown"));
    assert!(bad(part("strands", "back", &[("count", num(0.0))])).contains("1..60"));
}
