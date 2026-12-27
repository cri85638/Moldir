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
    let m = design("girl", &[part("hair", "bare", &[]), red, blue, plain]).build();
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

/// Each group on a head of its own is a piece of hair, not a heap of triangles, and it stays out of the skin.
#[test]
fn groups_grow_on_every_side_of_the_head() {
    let bare = design("girl", &[part("hair", "bare", &[])]).build();
    let faces = |m: &Model| piece(m, "hair").quads.len();
    for (group, side) in [("fringe", 1.0), ("side", 1.0), ("back", -1.0), ("crown", 0.0)] {
        let m = design("girl", &[part("hair", "bare", &[]), part("strands", group, &[])]).build();
        sound(&m);
        let more = faces(&m) - faces(&bare);
        assert!((300..16_000).contains(&more), "{group}: {more} faces");
        // It grows where it says.
        let own = &piece(&m, "hair").pos;
        let z = |p: &[sculta_core::math::Vec3]| p.iter().map(|p| p.z).sum::<f64>() / p.len() as f64;
        let off = z(own) - z(&piece(&bare, "hair").pos);
        assert!(off * side >= 0.0, "{group}: moved {off:.3} m to the front");
    }
}

#[test]
fn hair_swings_as_it_is_told() {
    let long = part("hair", "long", &[]);
    let of = |parts: &[Part]| design("girl", parts).build();
    let (usual, told) = (of(std::slice::from_ref(&long)), of(&[long, part("swing", "all", &[("gravity", num(0.3))]), part("swing", "back", &[("stiff", num(0.5)), ("bones", num(3.0)), ("limit", num(60.0))])]));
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
    assert!(bad(&[layer, part("sticker", "star", &[])]).contains("at=(u, v)"));
    assert!(bad(&[part("layer", "top", &[("blend", text("mix"))])]).contains("multiply"));
    let c = design("girl", &[part("layer", "coat", &[]), part("tone", "wings", &[("hue", num(9.0))])]);
    let said = c.missing(&c.build());
    assert!(said.len() == 2 && said[0].contains("coat") && said[1].contains("skirt"), "{said:?}");
}

fn at(m: &Model, bone: &str) -> sculta_core::math::Vec3 {
    m.bones.iter().find(|b| b.name == bone).unwrap_or_else(|| panic!("no {bone}")).at
}

fn stand<'a>(c: &'a Character, pose: &'a str, face: &'a str) -> sculta_anime::parts::Stand<'a> {
    sculta_anime::parts::Stand { pose, face, grips: &[], hands: ["", ""], look: [0.0; 2], joints: &c.joints, taken: &c.grips }
}

#[test]
fn paint_on_a_garment_is_of_one_piece() {
    // A strayed pixel or a hole shows on the chest like a crumb.
    let look = |who: &str, more: &[Part]| {
        let mut all = vec![part("wear", "hoodie", &[("color", Arg::Text("#f3f0ea".into()))]), part("layer", "top", &[])];
        all.extend_from_slice(more);
        let m = design(who, &all).build();
        let p = m.parts.iter().find(|p| p.name == "top").expect("top");
        m.toons[p.toon].image.clone()
    };
    let text = |k: &'static str, t: &str| (k, Arg::Text(t.into()));
    for who in ["woman", "girl"] {
        let plain = look(who, &[]);
        let at = ("at", Arg::Points(vec![[0.57, 0.80, 0.0]]));
        for op in [part("sticker", "bolt", &[at.clone(), ("size", num(0.10)), text("color", "#3060c0")]), Part::new("brush", None, vec![("points".into(), Arg::Text("0.36,0.87 0.45,0.72 0.60,0.66".into())), ("size".into(), num(0.03)), ("soft".into(), num(0.0)), ("color".into(), Arg::Text("#c03030".into()))]).expect("brush")] {
            let now = look(who, std::slice::from_ref(&op));
            let (w, h) = (now.w, now.h);
            let on: Vec<bool> = (0..w * h).map(|i| { let uv = [(i % w) as f64 / w as f64 + 0.5 / w as f64, 1.0 - (i / w) as f64 / h as f64 - 0.5 / h as f64]; let (a, b) = (plain.sample(uv[0], uv[1]), now.sample(uv[0], uv[1])); (0..3).map(|c| (a[c] - b[c]).abs()).sum::<f64>() > 0.05 }).collect();
            let mut left = on.clone();
            let mut spots = Vec::new();
            for i in 0..w * h {
                if !std::mem::take(&mut left[i]) {
                    continue;
                }
                let (mut open, mut n) = (vec![i], 0);
                while let Some(i) = open.pop() {
                    n += 1;
                    let (x, y) = ((i % w) as isize, (i / w) as isize);
                    for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                        let (x, y) = (x + dx, y + dy);
                        if (0..w as isize).contains(&x) && (0..h as isize).contains(&y) && std::mem::take(&mut left[y as usize * w + x as usize]) {
                            open.push(y as usize * w + x as usize);
                        }
                    }
                }
                spots.push(n);
            }
            let (all, most) = (spots.iter().sum::<usize>(), spots.iter().copied().max().unwrap_or(0));
            let holes = (w..w * (h - 1)).filter(|i| !on[*i] && [i - 1, i + 1, i - w, i + w].iter().all(|k| on[*k])).count();
            assert!(most > 1000 && all - most <= 3 && holes <= 2, "{who}: {} spots, {} of {all} pixels apart, {holes} holes", spots.len(), all - most);
        }
    }
}

#[test]
fn expressions_can_be_changed_and_made() {
    let plain = design("girl", &[]).build();
    let c = design("girl", &[part("expression", "happy", &[("eyes", num(1.0)), ("joy", num(0.0))]), part("expression", "fiu", &[("mouth", num(0.4)), ("round", num(1.0)), ("wide", num(-0.5))])]);
    let m = c.build();
    let shape = |m: &Model, n: &str| m.shapes.iter().find(|s| s.name == n).unwrap_or_else(|| panic!("no {n}")).moves.clone();
    for s in &plain.shapes {
        assert_eq!(shape(&m, s.name) == s.moves, s.name != "happy", "{}", s.name);
    }
    assert!(m.shapes.len() == plain.shapes.len() + 1 && !shape(&m, "fiu").is_empty());
    let j = json(&vrm::write(&m));
    let e = &j["extensions"]["VRMC_vrm"]["expressions"];
    assert!(e["custom"]["fiu"]["morphTargetBinds"].is_array() && e["preset"]["fiu"].is_null() && e["preset"]["happy"]["overrideBlink"] == "none", "open eyes may blink");
    // A mix lies between its parts.
    let of = |face: &str| sculta_anime::parts::standing(&m, &stand(&c, "t", face)).expect(face).0;
    let mouth = |m: &Model| { let p = &piece(m, "mouth").pos; p.iter().map(|p| p.y).fold(f64::MIN, f64::max) - p.iter().map(|p| p.y).fold(f64::MAX, f64::min) };
    let (shut, half, open) = (mouth(&of("calm")), mouth(&of("aa:0.5")), mouth(&of("aa")));
    assert!(shut < half && half < open && sculta_anime::parts::standing(&m, &stand(&c, "t", "aa:nine")).is_err());
    let bad = |n: &str| Part::new("expression", Some(n.into()), vec![]).and_then(|p| design("girl", &[]).apply(&p)).expect_err("should fail");
    assert!(bad("lookUp").contains("means something else") && bad("JawOpen").contains("cannot be") && bad("dos palabras").contains("letters"));
}

#[test]
fn a_wink_closes_one_eye_by_itself() {
    // How far the lashes of the left and of the right eye go.
    let gone = |wink: f64| {
        let m = design("girl", &[part("expression", "fiu", &[("wink", num(wink))])]).build();
        let lash = m.parts.iter().position(|p| p.name == "lash").expect("lashes");
        let shape = m.shapes.iter().find(|s| s.name == "fiu").expect("fiu");
        let mut far = [0.0_f64; 2];
        for (k, moves) in &shape.moves {
            if *k == lash {
                for (p, d) in m.parts[lash].mesh.pos.iter().zip(moves) {
                    let side = usize::from(p.x < 0.0);
                    far[side] = far[side].max(d.len());
                }
            }
        }
        far
    };
    let ([left, still], [half, _], [other, right]) = (gone(1.0), gone(0.5), gone(-1.0));
    assert!(left > 0.004 && still < 1e-9 && other < 1e-9 && (left - right).abs() < 1e-6, "{left} {still} {other} {right}");
    assert!(half > 0.3 * left && half < 0.8 * left, "half a wink goes {half} of {left}");
}

#[test]
fn every_measure_of_a_face_moves_something_by_itself() {
    // Teeth and tongue need an open mouth, and so does how round it is.
    let far = [("eyes", 0.0), ("joy", 1.0), ("squint", 1.0), ("wink", 1.0), ("iris", 0.4), ("brow", 1.0), ("slant", 1.0), ("mouth", 1.0), ("round", 1.0), ("smile", -1.0), ("wide", 1.0), ("narrow", 0.5), ("aside", 1.0), ("wave", 1.0), ("teeth", 1.0), ("tongue", 1.0), ("cheek", 1.0), ("puff", 1.0), ("sneer", 1.0)];
    let faces: Vec<String> = far.iter().map(|(k, _)| format!("only_{k}")).collect();
    let mut all = vec![part("expression", "still", &[("mouth", num(0.6))])];
    all.extend(far.iter().zip(&faces).map(|((k, x), n)| part("expression", n, &if *k == "mouth" { vec![(*k, num(*x))] } else { vec![("mouth", num(0.6)), (*k, num(*x))] })));
    let m = design("girl", &all).build();
    let of = |n: &str| &m.shapes.iter().find(|s| s.name == n).unwrap_or_else(|| panic!("no {n}")).moves;
    for n in &faces {
        let still = of("still");
        let most = of(n).iter().map(|(k, d)| {
            let was = still.iter().find(|s| s.0 == *k).map(|s| &s.1);
            d.iter().enumerate().map(|(i, d)| (*d - was.map_or(sculta_core::math::Vec3::ZERO, |w| w[i])).len()).fold(0.0, f64::max)
        }).fold(0.0, f64::max);
        assert!(most > 0.0006, "{n} moves only {most}");
    }
    // Eyes that smile are shut, and must not be shut again by a blink.
    let e = &json(&vrm::write(&m))["extensions"]["VRMC_vrm"]["expressions"]["custom"];
    assert_eq!((e["only_joy"]["overrideBlink"].as_str(), e["only_wink"]["overrideBlink"].as_str(), e["only_brow"]["overrideBlink"].as_str()), (Some("block"), Some("block"), Some("none")));
}

#[test]
fn hands_and_feet_go_where_they_are_taken() {
    let place = |x: f64, y: f64, z: f64| ("at", Arg::Points(vec![[x, y, z]]));
    for who in ["girl", "man"] {
        let m = design(who, &[]).build();
        let long = |m: &Model, a: &str, b: &str| (at(m, a) - at(m, b)).len();
        for (grip, bone, p) in [("hand_l", "leftHand", [0.12, -0.30, 1.20]), ("hand_r", "rightHand", [-0.05, -0.28, 1.30]), ("hand_r", "rightHand", [-0.30, 0.10, 1.05]), ("foot_l", "leftFoot", [0.15, -0.35, 0.45]), ("foot_l", "leftFoot", [0.10, -0.42, 0.62]), ("foot_l", "leftFoot", [0.12, 0.30, 0.40])] {
            let c = design(who, &[part("reach", grip, &[place(p[0], p[1], p[2])])]);
            let (s, pose) = sculta_anime::parts::standing(&m, &stand(&c, "relaxed", "calm")).expect("stands");
            sound(&s);
            let goal = sculta_core::math::Vec3::new(p[0], p[2], -p[1]);
            assert!((at(&s, bone) - goal).len() < 0.004, "{who}: {grip} to {p:?} is {} off", (at(&s, bone) - goal).len());
            // Bones keep their length, and an elbow bends as elbows do.
            for (a, b) in [("leftUpperArm", "leftLowerArm"), ("rightLowerArm", "rightHand"), ("leftUpperLeg", "leftLowerLeg")] {
                assert!((long(&s, a, b) - long(&m, a, b)).abs() < 1e-9);
            }
            let knee = pose.iter().find(|t| t.0 == "leftLowerLeg").map_or(0.0, |t| t.1[0]);
            assert!(grip != "foot_l" || knee > 20.0, "the knee bends backwards: {knee}");
        }
        // Too far away: the arm points there and is straight, nothing breaks.
        let c = design(who, &[part("reach", "hand_l", &[place(5.0, 0.0, 1.3)])]);
        let (s, _) = sculta_anime::parts::standing(&m, &stand(&c, "stand", "calm")).expect("stands");
        let arm = at(&s, "leftHand") - at(&s, "leftUpperArm");
        assert!(arm.normalized().x > 0.95 && arm.len() > 0.99 * (long(&m, "leftUpperArm", "leftLowerArm") + long(&m, "leftLowerArm", "leftHand")));
        // The elbow alone, the head and the hips.
        let c = design(who, &[part("reach", "elbow_l", &[place(0.3, -0.9, 1.1)])]);
        let up = |c: &Character| sculta_anime::parts::standing(&m, &stand(c, "hips", "calm")).expect("stands").0;
        let (a, b) = (up(&design(who, &[])), up(&c));
        assert!((at(&a, "leftHand") - at(&b, "leftHand")).len() < 0.01 && at(&b, "leftLowerArm").z > at(&a, "leftLowerArm").z + 0.05, "the elbow comes forward, the hand stays");
        let low = up(&design(who, &[part("reach", "hips", &[place(0.0, 0.0, 0.45)])]));
        assert!(at(&low, "hips").y < at(&a, "hips").y - 0.2 && (at(&low, "leftFoot").y - at(&a, "leftFoot").y).abs() < 0.05, "{who} squats");
    }
}

#[test]
fn a_pose_goes_through_a_file() {
    use sculta_anime::vrma;
    let m = design("girl", &[]).build();
    let pose = sculta_anime::pose::named("peace").expect("pose");
    let first = vrma::still(&pose, &[("happy".into(), 0.7)]);
    let second = vrma::Frame { time: 1.0, hips: [0.1, -0.05, 0.0], faces: vec![], ..vrma::still(&sculta_anime::pose::named("walk").expect("pose"), &[]) };
    let file = vrma::write(&m, &[first.clone(), second.clone()]);
    let back = vrma::read(&file, 600).expect("reads");
    assert_eq!(back.len(), 31);
    let turned = |f: &vrma::Frame, n: &str| f.turns.iter().find(|t| t.0 == n).map_or([0.0, 0.0, 0.0, 1.0], |t| t.1);
    for (a, b) in [(&first, &back[0]), (&second, &back[30])] {
        for (n, q) in &a.turns {
            if n.ends_with("Eye") {
                continue;
            }
            let dot: f64 = turned(b, n).iter().zip(q).map(|(a, b)| a * b).sum();
            assert!(dot.abs() > 0.999_99, "{n} is turned otherwise");
        }
    }
    assert!((back[0].faces[0].1 - 0.7).abs() < 1e-5 && back[30].faces[0].1 == 0.0 && back[30].hips[0] > 0.05);
    // The pose of the file stands as the first one does.
    let (a, b) = (m.posed(&pose, &[]), m.posed(&vrma::pose(&back[0]), &[]));
    assert!((at(&a, "leftIndexDistal") - at(&b, "leftIndexDistal")).len() < 1e-4);
    assert!(vrma::read(b"glTF", 9).is_err() && vrma::read(&vrm::write(&m), 9).expect_err("no animation").contains("no VRM animation"));
    for n in (0..file.len()).step_by(97) {
        let _ = vrma::read(&file[..n], 9);
    }
}

#[test]
fn a_studio_changes_only_the_picture() {
    use sculta_anime::toon::{draw, draw_in, Shot};
    let m = design("girl", &[]).build();
    let shot = Shot { around: 0.0, up: 0.0, at: sculta_core::math::Vec3::new(0.0, 1.4, 0.0), tall: 0.5 };
    let of = |args: &[(&str, Arg)]| draw_in(&m, &design("girl", &[part("photo", "", args)]).photo, &shot, 60, 60);
    let usual = draw(&m, &shot, 60, 60);
    let same = of(&[]);
    assert!(usual.iter().zip(&same).all(|(a, b)| *a == b.0));
    let clear = of(&[("background", text("clear"))]);
    let (corner, middle) = (0, 30 * 60 + 30);
    assert!(clear[corner].1 == 0.0 && clear[middle].1 == 1.0 && (0..3).all(|k| (clear[middle].0[k] - usual[middle][k]).abs() < 1e-6));
    assert_eq!(of(&[("background", text("#ff0000"))])[corner].0, [1.0, 0.0, 0.0]);
    let sum = |p: &[([f64; 3], f64)]| p.iter().map(|c| c.0.iter().sum::<f64>()).sum::<f64>();
    assert!(sum(&of(&[("strength", num(0.4)), ("fill", num(0.4))])) < sum(&same) && sum(&of(&[("bloom", num(1.0)), ("bloom_from", num(0.4))])) > sum(&same));
    // Light from the other side shades the other half of the hair.
    let half = |p: &[([f64; 3], f64)], left: bool| (0..3600).filter(|i| (i % 60 < 30) == left && *i < 1200).map(|i| p[i].0[0]).sum::<f64>();
    let (l, r) = (of(&[("light", Arg::Points(vec![[-80.0, 10.0, 0.0]]))]), of(&[("light", Arg::Points(vec![[80.0, 10.0, 0.0]]))]));
    assert!(half(&l, true) > half(&r, true) && half(&l, false) < half(&r, false));
    assert!(Part::new("photo", None, vec![("background".into(), text("green"))]).and_then(|p| design("girl", &[]).apply(&p)).expect_err("colour").contains("clear"));
}

#[test]
fn accessories_go_where_they_are_put() {
    let hat = |more: &[(&str, Arg)]| design("girl", &[part("wear", "hat", &[&[("kind", text("witch"))], more].concat()), part("wear", "glasses", &[]), part("wear", "cat_ears", &[]), part("wear", "wings", &[])]).build();
    let (a, b) = (hat(&[]), hat(&[("move", Arg::Points(vec![[0.10, -0.05, 0.20]])), ("turn", Arg::Points(vec![[0.0, 0.0, 90.0]])), ("bone", text("chest"))]));
    let middle = |m: &Model, n: &str| { let p = &piece(m, n).pos; p.iter().fold(sculta_core::math::Vec3::ZERO, |a, p| a + *p) / p.len() as f64 };
    let d = middle(&b, "hat") - middle(&a, "hat");
    assert!((d.x - 0.10).abs() < 0.06 && (d.y - 0.20).abs() < 0.02 && (d.z - 0.05).abs() < 0.06, "{d:?}");
    let chest = b.bones.iter().position(|b| b.name == "chest").expect("chest") as u8;
    assert!(piece(&b, "hat").skin.iter().all(|s| s[0].0 == chest));
    for p in a.parts.iter().filter(|p| !p.name.starts_with("hat")) {
        assert_eq!(p.mesh.pos, piece(&b, p.name).pos, "{} moved too", p.name);
    }
    // What swings takes its bones along, and the older things can be moved as well.
    let c = design("girl", &[part("wear", "tail", &[("move", Arg::Points(vec![[0.0, 0.0, 0.3]]))]), part("wear", "glasses", &[("size", num(1.5)), ("move", Arg::Points(vec![[0.0, -0.02, 0.0]]))])]).build();
    let plain = design("girl", &[part("wear", "tail", &[]), part("wear", "glasses", &[])]).build();
    let own = plain.springs.last().expect("a tail swings").bones[1];
    assert!((c.bones[own].at.y - plain.bones[own].at.y - 0.3).abs() < 1e-9);
    let wide = |m: &Model| piece(m, "glasses").pos.iter().map(|p| p.x).fold(0.0, f64::max);
    assert!((wide(&c) / wide(&plain) - 1.5).abs() < 0.01);
    let bad = design("girl", &[]).apply(&part("wear", "hoodie", &[("bone", text("head"))])).expect_err("not a hoodie");
    assert!(bad.contains("cannot be moved") && bad.contains("wings"), "{bad}");
}

fn count(j: &serde_json::Value, what: &str) -> usize {
    j[what].as_array().map_or(0, Vec::len)
}

#[test]
fn files_say_who_made_them_and_are_as_light_as_asked() {
    use sculta_anime::{slim, vrm};
    let look = [part("hair", "long", &[]), part("wear", "hoodie", &[]), part("wear", "skirt", &[]), part("wear", "ruffles", &[]), part("wear", "boots", &[])];
    let of = |args: &[(&str, Arg)]| { let c = design("woman", &[&look[..], &[part("file", "", args)]].concat()); let m = c.build(); (slim::slimmed(m, &c.file), c.file) };
    let (full, plain) = of(&[]);
    assert_eq!(vrm::write_as(&full, &plain, None), vrm::write(&full), "nothing asked for, nothing changed");
    // Who made it.
    let (m, o) = of(&[("title", text("Luna")), ("author", text("Ana; Leo")), ("avatar", text("me")), ("trade", text("personal")), ("change", text("no")), ("credit", Arg::Flag(true)), ("share", Arg::Flag(false))]);
    let meta = json(&vrm::write_as(&m, &o, None))["extensions"]["VRMC_vrm"]["meta"].clone();
    assert_eq!((meta["name"].as_str(), meta["authors"][1].as_str(), meta["avatarPermission"].as_str(), meta["commercialUsage"].as_str()), (Some("Luna"), Some("Leo"), Some("onlyAuthor"), Some("personalNonProfit")));
    assert!(meta["modification"] == "prohibited" && meta["creditNotation"] == "required" && meta["allowRedistribution"] == false && meta["allowExcessivelySexualUsage"] == false);
    // Fewer triangles and joints in the hair, nothing else touched.
    let (light, _) = of(&[("hair", num(0.5)), ("bones", num(40.0))]);
    let of_hair = |m: &Model| piece(m, "hair").triangles().count();
    assert!(of_hair(&light) * 10 < of_hair(&full) * 6, "{} of {}", of_hair(&light), of_hair(&full));
    assert!(light.bones.iter().filter(|b| b.name.starts_with("hair")).count() <= 40 && piece(&light, "top").pos == piece(&full, "top").pos);
    // Skin no one sees.
    let (dressed, _) = of(&[("hidden", Arg::Flag(true))]);
    sound(&dressed);
    assert!(piece(&dressed, "body").triangles().count() * 10 < piece(&full, "body").triangles().count() * 8);
    // One picture: few materials, all faces and looks still there.
    let (one, o) = of(&[("atlas", num(1024.0))]);
    sound(&one);
    assert!(one.parts.len() <= 3 && one.triangles() == full.triangles() && one.shapes.len() == full.shapes.len());
    let j = json(&vrm::write_as(&one, &o, None));
    assert!(count(&j, "materials") <= 3 && count(&j, "images") <= 9 && full.parts.len() > 12);
    let moved = |m: &Model, n: &str| -> f64 { m.shapes.iter().find(|s| s.name == n).expect(n).moves.iter().flat_map(|x| &x.1).map(|d| d.len()).sum() };
    assert!(["happy", "blink", "aa"].iter().all(|n| (moved(&one, n) / moved(&full, n) - 1.0).abs() < 0.02), "faces move as before");
    // It still looks the same.
    let shot = sculta_anime::toon::Shot { around: 20.0, up: 0.0, at: sculta_core::math::Vec3::new(0.0, 0.85, 0.0), tall: 1.8 };
    let (a, b) = (sculta_anime::toon::draw(&full, &shot, 90, 180), sculta_anime::toon::draw(&one, &shot, 90, 180));
    let off = a.iter().zip(&b).map(|(a, b)| (0..3).map(|k| (a[k] - b[k]).abs()).sum::<f64>() / 3.0).sum::<f64>() / a.len() as f64;
    assert!(off < 0.02, "off by {off}");
    let (small, _) = of(&[("texture", num(256.0))]);
    assert!(small.toons.iter().all(|t| t.image.w.max(t.image.h) <= 256));
    let bad = |a: &[(&str, Arg)]| design("girl", &[]).apply(&part("file", "", a)).expect_err("should fail");
    assert!(bad(&[("version", text("2"))]).contains("0.0") && bad(&[("atlas", num(1000.0))]).contains("1024") && bad(&[("trade", text("all"))]).contains("company"));
}

#[test]
fn the_older_format_holds_the_same_figure() {
    let c = design("girl", &[part("hair", "twin_tails", &[]), part("file", "", &[("version", text("0.0")), ("title", text("Mina"))]), part("expression", "fiu", &[("mouth", num(0.5))])]);
    let m = c.build();
    let j = json(&vrm::write_as(&m, &c.file, None));
    let v = &j["extensions"]["VRM"];
    assert!(v["meta"]["title"] == "Mina" && v["meta"]["sexualUssageName"] == "Disallow" && j["extensions"]["VRMC_vrm"].is_null());
    let human: Vec<&str> = v["humanoid"]["humanBones"].as_array().expect("bones").iter().filter_map(|b| b["bone"].as_str()).collect();
    for b in ["hips", "head", "leftHand", "rightFoot", "leftThumbProximal", "leftThumbIntermediate", "leftThumbDistal", "leftEye", "upperChest"] {
        assert!(human.contains(&b), "no {b}");
    }
    assert!(!human.iter().any(|b| b.contains("Metacarpal")));
    // It looks the other way: the left hand lies on the other side.
    let hand = v["humanoid"]["humanBones"].as_array().expect("bones").iter().find(|b| b["bone"] == "leftUpperArm").expect("arm")["node"].as_u64().expect("node") as usize;
    assert!(j["nodes"][hand]["translation"][0].as_f64().expect("x") < 0.0);
    let faces = v["blendShapeMaster"]["blendShapeGroups"].as_array().expect("faces");
    let preset = |n: &str| faces.iter().find(|f| f["presetName"] == n).is_some_and(|f| !f["binds"].as_array().expect("binds").is_empty());
    assert!(["joy", "angry", "sorrow", "fun", "a", "i", "u", "e", "o", "blink", "blink_l", "blink_r"].iter().all(|n| preset(n)) && faces.iter().any(|f| f["name"] == "fiu"));
    assert_eq!(v["materialProperties"].as_array().map(Vec::len), Some(m.toons.len()));
    assert_eq!(v["secondaryAnimation"]["boneGroups"].as_array().map(Vec::len), Some(m.springs.len()));
}

/// What is kept from one build to the next must not show: after a row of changes the character is the
/// one that is made from nothing.
#[test]
fn a_change_gives_what_a_fresh_start_gives() {
    let mut c = design("girl", &[part("hair", "long", &[]), part("wear", "hoodie", &[])]);
    let first = vrm::write(&c.build());
    let mut fresh = Vec::new();
    let mut kept = vec![first.clone()];
    for p in [
        part("hair", "", &[("color", text("#5a86c0"))]),
        part("lashes", "", &[("color", text("#204080"))]),
        part("head", "", &[("blush", num(0.9))]),
        part("eyes", "", &[("shadow", text("#a060c0"))]),
        part("mouth", "", &[("lips", text("#c03050"))]),
        part("iris", "ruby", &[("light", text("window"))]),
        part("brows", "", &[("color", text("#306030"))]),
        part("body", "", &[("skin", text("#d8a888"))]),
        part("eyes", "cat", &[("gap", num(1.04))]),
    ] {
        c.apply(&p).expect("part");
        let own = c.clone();
        fresh.push(std::thread::spawn(move || vrm::write(&own.build())));
        kept.push(vrm::write(&c.build()));
    }
    for (i, f) in fresh.into_iter().enumerate() {
        assert!(f.join().expect("built") == kept[i + 1], "change {i} leaves something of the one before");
        assert!(kept[i] != kept[i + 1], "change {i} does nothing");
    }
    assert!(first == vrm::write(&design("girl", &[part("hair", "long", &[]), part("wear", "hoodie", &[])]).build()));
}

/// The same for clothes, garment by garment and colour by colour.
#[test]
fn a_new_colour_leaves_nothing_of_the_old_one() {
    use sculta_anime::{body::Figure, cloth::Tailor};
    let look = |c: &Character| {
        let c = c.settled();
        let fig = Figure::new(c.shape);
        let bones = fig.bones();
        let all = Tailor { fig: &fig, skin: c.face.skin, bones: &bones, outfit: &c.outfit, bench: Default::default() }.build();
        all.iter().map(|p| (p.name, p.mesh.pos.len(), p.image.digest())).collect::<Vec<_>>()
    };
    let c = |k: &'static str, v: &str| (k, text(v));
    let sets: Vec<Vec<Part>> = vec![
        vec![part("wear", "sailor", &[]), part("wear", "sailor", &[c("color", "#406080")]), part("wear", "sailor", &[c("trim", "#a02040")]), part("wear", "bow", &[c("color", "#20a060")]), part("wear", "skirt", &[c("color", "#805020"), ("pattern", text("plaid"))]), part("wear", "skirt", &[c("ink", "#f0f0a0")]), part("wear", "socks", &[c("color", "#f0f0f0")]), part("wear", "loafers", &[c("color", "#202020")]), part("body", "", &[c("skin", "#c89070")])],
        vec![part("wear", "hoodie", &[]), part("wear", "hoodie", &[c("trim", "#a02040")]), part("wear", "hoodie", &[c("ink", "#2040a0"), ("pattern", text("stripes"))]), part("wear", "pants", &[c("color", "#506070")]), part("wear", "sneakers", &[]), part("wear", "sneakers", &[c("color", "#3060c0")]), part("wear", "scarf", &[c("color", "#308060")])],
        vec![part("wear", "dress", &[("pattern", text("dots"))]), part("wear", "dress", &[c("color", "#8060a0")]), part("wear", "dress", &[c("ink", "#fff0a0")]), part("wear", "ruffles", &[]), part("wear", "ruffles", &[c("color", "#f0a0c0")]), part("wear", "sash", &[c("color", "#403060")]), part("print", "top", &[("points", Arg::Points(vec![[-20.0, 0.84, 0.0], [20.0, 0.84, 0.0], [0.0, 0.78, 0.0]])), c("color", "#c03040")])],
        vec![part("wear", "kimono", &[]), part("wear", "kimono", &[c("color", "#304a80")]), part("wear", "kimono", &[c("trim", "#c0a040")]), part("wear", "kimono", &[c("ink", "#f0d0d0"), ("pattern", text("stripes"))]), part("wear", "skirt", &[c("color", "#c8283a"), ("hem", num(0.09))])],
        vec![part("wear", "blazer", &[]), part("wear", "blazer", &[c("trim", "#30a0b0")]), part("wear", "tie", &[c("color", "#208040")]), part("wear", "jacket", &[]), part("wear", "jacket", &[c("trim", "#f04040")]), part("wear", "cape", &[]), part("wear", "cape", &[c("trim", "#40a0f0")]), part("wear", "apron", &[c("color", "#a0c0a0")])],
        vec![part("wear", "tunic", &[]), part("wear", "tunic", &[c("color", "#604080")]), part("wear", "tunic", &[c("trim", "#e08040")]), part("wear", "hose", &[c("color", "#304050")]), part("wear", "belt", &[c("color", "#c0a080")]), part("wear", "turnshoes", &[c("color", "#205030")]), part("wear", "coat", &[]), part("wear", "coat", &[c("color", "#506040")]), part("wear", "boots", &[("height", text("knee"))]), part("wear", "boots", &[c("trim", "#e0e0e0")])],
        vec![part("wear", "gown", &[]), part("wear", "gown", &[c("color", "#304a80")]), part("wear", "gown", &[c("trim", "#c0a040")]), part("wear", "sandals", &[]), part("wear", "sandals", &[c("trim", "#40c0c0")]), part("wear", "tabard", &[]), part("wear", "tabard", &[c("color", "#405060")]), part("wear", "tabard", &[c("trim", "#a0f0a0")])],
    ];
    std::thread::scope(|s| {
        for set in &sets {
            s.spawn(move || {
                let mut c = design("girl", &[]);
                look(&c);
                for p in set {
                    c.apply(p).expect("part");
                    let kept = look(&c);
                    let fresh = std::thread::scope(|s| s.spawn(|| look(&c)).join().expect("sewn"));
                    assert_eq!(kept, fresh, "{p:?}");
                }
            });
        }
    });
}
