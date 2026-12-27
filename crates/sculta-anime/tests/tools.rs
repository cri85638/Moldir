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

fn image<'a>(m: &'a Model, name: &str) -> &'a sculta_anime::paint::Image {
    &m.toons[m.parts.iter().find(|p| p.name == name).expect("piece").toon].image
}

/// Middle of what has a colour in the picture of a piece, and how much of the picture that is.
fn found(m: &Model, name: &str, is: impl Fn([u8; 4]) -> bool) -> ([f64; 2], f64) {
    let i = image(m, name);
    let (mut sum, mut n) = ([0.0; 2], 0.0);
    for (k, _) in i.pixels().iter().enumerate().filter(|p| is(*p.1)) {
        sum = [sum[0] + (k % i.w) as f64, sum[1] + (k / i.w) as f64];
        n += 1.0;
    }
    ([sum[0] / n / i.w as f64, 1.0 - sum[1] / n / i.h as f64], n / (i.w * i.h) as f64)
}

const RED: fn([u8; 4]) -> bool = |p| p[0] > 200 && p[1] < 40 && p[2] < 40;

#[test]
fn what_is_painted_stays_on_the_cloth() {
    let paint = [part("wear", "tshirt", &[]), part("layer", "top", &[]), part("brush", "", &[("points", text("0.50,0.78 0.52,0.80 0.54,0.78")), ("size", num(0.03)), ("color", text("#ff0000"))])];
    let of = |h: f64| design("woman", &[&paint[..], &[part("body", "", &[("height", num(h))])]].concat()).build();
    let (a, b) = (of(1.55), of(1.80));
    let ((pa, na), (pb, nb)) = (found(&a, "top", RED), found(&b, "top", RED));
    assert!(na > 1e-4 && nb > 1e-4 && (pa[0] - pb[0]).abs() < 0.01 && (pa[1] - pb[1]).abs() < 0.01, "{pa:?} {pb:?}");
    // A taller body has more cloth, so the same brush covers less of it.
    assert!(nb < na && nb > 0.6 * na, "{na} {nb}");
    // Nothing else changed, and the file carries the picture.
    let plain = design("woman", &[part("wear", "tshirt", &[]), part("body", "", &[("height", num(1.55))])]).build();
    assert!(a.parts.iter().zip(&plain.parts).all(|(p, q)| p.name == q.name && p.mesh.pos.len() == q.mesh.pos.len()));
    assert_ne!(vrm::write(&a), vrm::write(&plain));
}

#[test]
fn a_sticker_on_a_pleated_skirt_is_there_once() {
    let m = design("girl", &[part("wear", "skirt", &[]), part("layer", "skirt", &[]), part("sticker", "star", &[("at", Arg::Points(vec![[0.10, 0.80, 0.0]])), ("size", num(0.05)), ("color", text("#ff0000"))])]).build();
    sound(&m);
    let (g, i) = (piece(&m, "skirt"), image(&m, "skirt"));
    let red: Vec<_> = g
        .triangles()
        .filter_map(|t| {
            let mid = |f: &dyn Fn(usize) -> f64| t.iter().map(|k| f(*k as usize)).sum::<f64>() / 3.0;
            let c = i.at(mid(&|k| f64::from(g.uv[k][0])), mid(&|k| f64::from(g.uv[k][1])));
            RED(c).then(|| [mid(&|k| g.pos[k].x), mid(&|k| g.pos[k].y), mid(&|k| g.pos[k].z)])
        })
        .collect();
    assert!(!red.is_empty());
    assert!(red.iter().all(|p| (0..3).all(|k| (p[k] - red[0][k]).abs() < 0.06)), "it is in several places: {red:?}");
}

#[test]
fn holes_reach_the_file_and_the_picture() {
    let cut = [part("wear", "tshirt", &[]), part("wear", "skirt", &[]), part("layer", "top", &[("blend", text("cut"))]), part("brush", "", &[("points", text("0.5,0.7 0.55,0.7")), ("size", num(0.05)), ("soft", num(0.0))])];
    let m = design("woman", &cut).build();
    assert_eq!(image(&m, "top").holes(), Some(false));
    // Teenagers stay dressed, whatever is painted.
    for who in ["girl", "boy"] {
        let c = design(who, &cut);
        let m = c.build();
        assert!(image(&m, "top").holes().is_none() && c.missing(&m).iter().any(|w| w.contains("grown-ups")), "{who}");
    }
    let j = json(&vrm::write(&m));
    let of = |n: &str| j["materials"].as_array().expect("materials").iter().find(|m| m["name"] == n).expect("material").clone();
    assert_eq!((of("top")["alphaMode"].as_str(), of("skirt")["alphaMode"].as_str()), (Some("MASK"), None));
}

#[test]
fn colours_are_turned_and_lines_drawn_as_told() {
    let m = design("girl", &[
        part("hair", "", &[("color", text("#b03030"))]),
        part("tone", "hair", &[("hue", num(120.0))]),
        part("tone", "clothes", &[("sat", num(0.0))]),
        part("toon", "hair", &[("line", num(0.0)), ("rim", num(0.8)), ("rim_color", text("#80c0ff"))]),
        part("toon", "skin", &[("dark", num(0.0))]),
        part("toon", "all", &[("soft", num(0.4))]),
        part("toon", "iris", &[("glow", num(0.5))]),
    ])
    .build();
    let plain = design("girl", &[part("hair", "", &[("color", text("#b03030"))])]).build();
    let c = image(&m, "hair").average();
    assert!(c[1] > 1.5 * c[0], "red hair turned green: {c:?}");
    let t = image(&m, "top").average();
    assert!((t[0] - t[2]).abs() < 0.01, "clothes without colour: {t:?}");
    assert_eq!(image(&m, "face").digest(), image(&plain, "face").digest());
    let toon = |m: &Model, n: &str| m.toons.iter().find(|t| t.name == n).expect("toon").clone();
    assert!(toon(&m, "hair").line == 0.0 && toon(&m, "top").line == toon(&plain, "top").line && toon(&m, "body").shade == [1.0; 3]);
    let j = json(&vrm::write(&m));
    let of = |n: &str| j["materials"].as_array().expect("materials").iter().find(|m| m["name"] == n).expect("material").clone();
    let hair = &of("hair")["extensions"]["VRMC_materials_mtoon"];
    assert!(hair["parametricRimColorFactor"][2].as_f64() > hair["parametricRimColorFactor"][0].as_f64() && (hair["shadingToonyFactor"].as_f64().expect("number") - 0.6).abs() < 1e-9);
    assert!(of("iris")["emissiveFactor"].is_array() && of("top")["emissiveFactor"].is_null());
}

#[test]
fn mistakes_with_paint_are_answered() {
    let bad = |parts: &[Part]| { let mut c = design("girl", &[]); parts.iter().map(|p| c.apply(p)).find_map(Result::err).expect("should fail") };
    let layer = part("layer", "top", &[]);
    assert!(bad(&[part("brush", "", &[("points", text("0.5,0.5"))])]).contains("no layer yet"));
    assert!(bad(&[layer.clone(), part("brush", "", &[("points", text("0.5"))])]).contains("(u, v)"));
    assert!(bad(&[layer.clone(), part("brush", "", &[("points", text("0.5,1.5"))])]).contains("0 to 1"));
    assert!(bad(&[layer.clone(), part("sticker", "", &[("at", Arg::Points(vec![[0.5, 0.5, 0.0]])), ("image", text("data:image/png;base64,AAAA"))])]).contains("not a PNG"));
    assert!(bad(&[layer.clone(), part("sticker", "star", &[])]).contains("at=(u, v)"));
    assert!(bad(&[part("layer", "top", &[("blend", text("mix"))])]).contains("multiply"));
    let c = design("girl", &[part("layer", "coat", &[]), part("tone", "wings", &[("hue", num(9.0))])]);
    let said = c.missing(&c.build());
    assert!(said.len() == 2 && said[0].contains("coat") && said[1].contains("skirt"), "{said:?}");
}
