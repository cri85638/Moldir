//! Clothes: cloth that falls stays off the body and covers it, whatever blows; colours without painted
//! folds, and maps of threads, seams and folds instead of them; fabrics; and pictures in a light.

use sculta_anime::avatar::{Design, Figure, Look};
use sculta_anime::character::Character;
use sculta_anime::fabric::FABRICS;
use sculta_anime::mesh::Mesh;
use sculta_anime::model::Model;
use sculta_anime::parts::{base, standing, Arg, Part, Stand};
use sculta_anime::sim;
use sculta_core::math::Vec3;
use sculta_core::scene::Avatar;
use serde_json::Value;

/// A part from its call: `wear skirt hem=0.4`, `drape quick wind=0,0,60`.
fn part(call: &str) -> Part {
    let mut words = call.split_whitespace();
    let name = words.next().expect("a name");
    let (keys, word): (Vec<&str>, Vec<&str>) = words.partition(|w| w.contains('='));
    let args = keys.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| {
        let arg = match v {
            "true" | "false" => Arg::Flag(v == "true"),
            t if t.contains(',') => {
                let mut place = [0.0; 3];
                place.iter_mut().zip(t.split(',')).for_each(|(c, t)| *c = t.parse().expect("a number"));
                Arg::Points(vec![place])
            }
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

fn figure(c: Character, pose: &str) -> Figure {
    let d = Design { character: c, props: Vec::new(), pose: pose.into(), face: "calm".into(), look: [0.0; 2], hands: Default::default() };
    Figure::new(d, &Look { show: "all", at: Vec3::ZERO, turn: 0.0 }).expect("figure")
}

fn piece<'a>(m: &'a Model, name: &str) -> &'a Mesh {
    &m.parts.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name}")).mesh
}

/// What a file says of itself, and its bytes.
fn read(file: &[u8]) -> (Value, &[u8]) {
    let n = u32::from_le_bytes(file[12..16].try_into().expect("four")) as usize;
    (serde_json::from_slice(&file[20..20 + n]).expect("json"), &file[28 + n..])
}

/// The picture with this number in a file.
fn picture(doc: &Value, bytes: &[u8], texture: &Value) -> sculta_core::picture::Picture {
    let i = doc["textures"][texture["index"].as_u64().expect("texture") as usize]["source"].as_u64().expect("source") as usize;
    let v = &doc["bufferViews"][doc["images"][i]["bufferView"].as_u64().expect("view") as usize];
    let at = v["byteOffset"].as_u64().unwrap_or(0) as usize;
    sculta_core::picture::read_png(&bytes[at..at + v["byteLength"].as_u64().expect("length") as usize]).expect("a png")
}

fn material<'a>(doc: &'a Value, name: &str) -> &'a Value {
    doc["materials"].as_array().expect("materials").iter().find(|m| m["name"] == name).unwrap_or_else(|| panic!("no {name}"))
}

/// Cloth that has fallen lies outside of the body, and its threads are about as long as they were.
#[test]
fn cloth_falls_on_the_body_and_not_into_it() {
    let looks: [(&str, &str, &[&str]); 6] = [
        ("girl", "relaxed", &["wear sweater", "wear skirt pattern=plaid"]),
        ("girl", "peace", &["wear sailor", "wear skirt"]),
        ("boy", "walk", &["wear hoodie", "wear pants"]),
        ("woman", "wave", &["wear dress hem=0.12"]),
        ("woman", "hips", &["wear kimono"]),
        ("man", "casual", &["wear tshirt", "wear pants fabric=denim", "wear cape"]),
    ];
    std::thread::scope(|s| {
        for (who, pose, parts) in looks {
            s.spawn(move || {
                let c = design(who, parts);
                let m = c.build();
                let ask = Stand { pose, face: "calm", grips: &[], hands: ["", ""], look: [0.0; 2], joints: &[], taken: &[] };
                let (mut shown, stand) = standing(&m, &ask).expect("a pose");
                let before = shown.clone();
                let quick = sim::Drape { edge: 0.0, ..Default::default() };
                let said = sim::drape(&m, &c.wall(), &stand, &mut shown, &quick, &c.feels());
                assert!(!said.is_empty(), "{who}: nothing has fallen");
                for (name, many, inside, deep, _) in said {
                    assert!(inside * 100 <= many && deep < 0.025, "{who} {pose}, {name}: {inside} of {many} points lie in the body, by up to {:.1} mm", 1000.0 * deep);
                }
                for (a, b) in before.parts.iter().zip(&shown.parts) {
                    assert_eq!((a.name, a.mesh.quads.len(), &a.mesh.uv), (b.name, b.mesh.quads.len(), &b.mesh.uv), "{who}: its cut has changed");
                    assert!(b.mesh.pos.iter().all(|p| p.to_array().iter().all(|c| c.is_finite())), "{who}, {}: a place is lost", b.name);
                    let most = a.mesh.pos.iter().zip(&b.mesh.pos).map(|(p, q)| (*p - *q).len()).fold(0.0, f64::max);
                    // Skin, hair and all that is no cloth stay as they are.
                    let hard = a.name.starts_with("hair") || matches!(a.name, "face" | "neck" | "iris" | "shoes");
                    // Skin gives way by a hair's breadth where it would look through the cloth over it.
                    let room = if hard { 0.0 } else if a.name == "body" { 0.010 } else { 0.60 };
                    assert!(most <= room, "{who}, {}: moved by {most:.3} m", a.name);
                }
            });
        }
    });
}

/// Skirts hang from where the hips are widest: a hem does not stand out like that of a bell, and what is
/// cut wider lies in waves.
#[test]
fn skirts_hang_from_the_hips() {
    std::thread::scope(|s| {
        for (who, wear) in [("girl", "wear skirt pattern=plaid"), ("girl", "wear skirt pleats=false"), ("woman", "wear dress hem=0.30 fabric=silk"), ("woman", "wear skirt pleats=false hem=0.36 fabric=wool")] {
            s.spawn(move || {
                let f = figure(design(who, &[wear]), "relaxed");
                let g = piece(f.dressed(true), "skirt").clone();
                let (lo, hi) = g.pos.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)));
                let wide = |from: f64, to: f64| g.pos.iter().filter(|p| (from..=to).contains(&p.y)).map(|p| p.x.abs()).fold(0.0, f64::max);
                let (hips, hem) = (wide(hi - 0.22, hi), wide(lo, lo + 0.03));
                let angle = ((hem - hips) / (hi - 0.18 - lo).max(0.05)).atan().to_degrees();
                assert!(angle < 16.0, "{who}, {wear}: it opens by {angle:.0} degrees to the side");
            });
        }
    });
}

/// The same recipe gives the same folds.
#[test]
fn cloth_falls_the_same_way_every_time() {
    let one = || {
        let f = figure(design("girl", &["wear hoodie", "wear skirt pleats=false", "drape quick"]), "walk");
        f.dressed(false).parts.iter().flat_map(|p| p.mesh.pos.iter().flat_map(|p| p.to_array())).collect::<Vec<f64>>()
    };
    let (a, b) = std::thread::scope(|s| { let (a, b) = (s.spawn(one), s.spawn(one)); (a.join().expect("a"), b.join().expect("b")) });
    assert!(a == b);
}

/// No wind blows a hem up further than its cut allows, nor in between the legs: all round the hips it
/// hangs lower than the shorts under it, as it does in still air.
#[test]
fn no_wind_uncovers_anybody() {
    let low = |f: &Figure, m: &Model| {
        let hips = f.rest().bones.iter().find(|b| b.name == "hips").expect("hips").at;
        let mut out = [f64::MAX; 16];
        let g = piece(m, "skirt");
        for t in g.triangles() {
            for (i, j) in (0..=3).flat_map(|i| (0..=3 - i).map(move |j| (i, j))) {
                let k = [f64::from(i) / 3.0, f64::from(j) / 3.0, f64::from(3 - i - j) / 3.0];
                let p = g.pos[t[0] as usize] * k[0] + g.pos[t[1] as usize] * k[1] + g.pos[t[2] as usize] * k[2];
                let s = (((p.x - hips.x).atan2(p.z - hips.z) / std::f64::consts::TAU + 1.0).fract() * 16.0) as usize % 16;
                out[s] = f64::min(out[s], p.y);
            }
        }
        out.into_iter().fold(f64::MIN, f64::max)
    };
    std::thread::scope(|s| {
        for (who, hem) in [("girl", 0.42), ("girl", 0.51), ("woman", 0.47)] {
            let still = design(who, &[&format!("wear skirt hem={hem}"), "drape none"]);
            let f = figure(still, "relaxed");
            let (calm, crotch) = (low(&f, f.dressed(false)), f.dressed(false).bones.iter().find(|b| b.name == "leftUpperLeg").expect("leg").at.y);
            for wind in ["0,0,60", "0,-60,30", "0,60,40", "60,0,30"] {
                s.spawn(move || {
                    let f = figure(design(who, &[&format!("wear skirt hem={hem}"), &format!("drape quick wind={wind}")]), "relaxed");
                    let up = low(&f, f.dressed(false)) - calm;
                    let room = (crotch - calm).max(0.0);
                    assert!(up < 0.012 + 0.40 * room, "{who}, hem={hem}: a wind of {wind} lifts it by {:.0} mm", 1000.0 * up);
                });
            }
        }
    });
}

/// Folds are not painted: across a top of one colour the picture is as light in one place as in another.
#[test]
fn colours_have_no_folds_painted_on() {
    std::thread::scope(|s| {
        for (who, wear, name) in [("girl", "wear tshirt color=#c0c8d8", "top"), ("boy", "wear hoodie color=#c0c8d8", "top"), ("man", "wear pants color=#c0c8d8", "trousers"), ("woman", "wear dress color=#c0c8d8 pleats=false", "skirt")] {
            s.spawn(move || {
                let m = design(who, &[wear]).build();
                let p = m.parts.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name}"));
                let i = &m.toons[p.toon].image;
                // The middle of the picture, in squares of a hand's breadth: collars, cuffs and hems lie outside.
                let (n, px) = (i.w / 32, i.pixels());
                let light: Vec<f64> = (0..32 * i.h / i.w)
                    .flat_map(|y| (0..32).map(move |x| (x, y)))
                    .filter(|(x, y)| (3..13).contains(x) && (0.40..0.62).contains(&(*y as f64 * n as f64 / i.h as f64)))
                    .map(|(x, y)| {
                        let all: Vec<f64> = (0..n * n).map(|k| { let c = px[(y * n + k / n) * i.w + x * n + k % n]; f64::from(c[0]) + f64::from(c[1]) + f64::from(c[2]) }).collect();
                        all.iter().sum::<f64>() / all.len() as f64 / 765.0
                    })
                    .collect();
                let mean = light.iter().sum::<f64>() / light.len() as f64;
                let off = (light.iter().map(|l| (l - mean).powi(2)).sum::<f64>() / light.len() as f64).sqrt();
                assert!(light.len() > 8 && off < 0.022, "{who}, {name}: patches differ by {off:.3} in {} places", light.len());
            });
        }
    });
}

/// A file has the maps of the clothes: slopes, heights, and where it is dark, each as large as it says.
#[test]
fn files_have_maps_of_the_clothes() {
    let parts = ["wear sweater", "wear skirt pattern=plaid"];
    let file = figure(design("girl", &parts), "relaxed").file();
    let (doc, bytes) = read(&file);
    for name in ["top", "skirt"] {
        let m = material(&doc, name);
        let [n, o, h] = [&m["normalTexture"], &m["occlusionTexture"], &m["extras"]["displacementTexture"]].map(|t| picture(&doc, bytes, t));
        assert!(n.w >= 512 && [&o, &h].iter().all(|p| (p.w, p.h) == (n.w, n.h)), "{name}: {}x{}", n.w, n.h);
        let deep = m["extras"]["displacementScale"].as_f64().expect("scale");
        assert!((0.0005..0.03).contains(&deep), "{name}: {deep} m deep");
        assert!((m["extras"]["displacementBias"].as_f64().expect("bias") + 0.5 * deep).abs() < 1e-6);
        // Slopes point out of the cloth, and there are some.
        let px = &n.px;
        assert!(px.iter().all(|p| p[2] > 127), "{name}: a slope looks into the cloth");
        let steep = px.iter().filter(|p| p[0].abs_diff(128) > 12 || p[1].abs_diff(128) > 12).count();
        assert!(steep * 20 > px.len(), "{name}: only {steep} places of {} lean", px.len());
        let toon = &m["extensions"]["VRMC_materials_mtoon"]["shadingShiftTexture"];
        assert!(toon["index"] == m["occlusionTexture"]["index"] && toon["scale"].as_f64() > Some(0.0));
    }
    assert!(material(&doc, "face")["normalTexture"].is_null() && material(&doc, "body")["normalTexture"].is_null(), "skin keeps its pictures");
    let with = |more: &str| read(&figure(design("girl", &[&parts[..], &[more]].concat()), "relaxed").file()).0;
    let (none, old) = std::thread::scope(|s| { let (a, b) = (s.spawn(|| with("file maps=false")), s.spawn(|| with("file version=0.0"))); (a.join().expect("a"), b.join().expect("b")) });
    assert!(none["materials"].as_array().expect("materials").iter().all(|m| m["normalTexture"].is_null()));
    let old = old["extensions"]["VRM"]["materialProperties"].as_array().expect("properties").iter().find(|m| m["name"] == "top").expect("top");
    assert!(old["textureProperties"]["_BumpMap"].is_number() && old["textureProperties"]["_ShadingGradeTexture"].is_number());
}

/// Skirts of any length, capes and wide sleeves have bones that swing in a file, and keep out of the body.
#[test]
fn what_hangs_swings_in_files() {
    let springs = |who: &str, parts: &[&str]| {
        let (doc, _) = read(&figure(design(who, parts), "relaxed").file());
        let all = doc["extensions"]["VRMC_springBone"]["springs"].as_array().expect("springs").clone();
        let first = |s: &Value| doc["nodes"][s["joints"][0]["node"].as_u64().expect("node") as usize]["name"].as_str().unwrap_or_default().to_string();
        all.iter().map(|s| (first(s), s["joints"].as_array().map_or(0, Vec::len), s["colliderGroups"].as_array().map_or(0, Vec::len))).filter(|s| ["skirt", "cape", "sleeve_"].iter().any(|n| s.0.starts_with(n))).collect::<Vec<_>>()
    };
    let [short, long, off, cape, kimono] = std::thread::scope(|s| {
        [("girl", vec!["wear skirt hem=0.45"]), ("girl", vec!["wear dress hem=0.08"]), ("girl", vec!["wear skirt hem=0.45", "file swing=false"]), ("girl", vec!["wear pants", "wear cape hem=0.3"]), ("woman", vec!["wear kimono"])]
            .map(|(who, p)| s.spawn(move || springs(who, &p)))
            .map(|h| h.join().expect("a file"))
    });
    for swings in [&short, &long, &kimono] {
        assert!(swings.len() >= 6 && swings.iter().all(|s| s.1 >= 2 && s.2 >= 1), "{swings:?}");
    }
    let sleeves = |all: &[(String, usize, usize)]| all.iter().filter(|s| s.0.starts_with("sleeve_")).count();
    assert!(sleeves(&kimono) >= 6 && sleeves(&long) == 0, "{kimono:?}");
    assert!(off.is_empty(), "{off:?}");
    assert!(cape.len() >= 4, "{cape:?}");
}

/// What is cut close is held tightly, and the figure says so in words and in colours.
#[test]
fn tight_clothes_say_so() {
    let [close, wide] = std::thread::scope(|s| ["0.5", "1.25"].map(|fit| s.spawn(move || figure(design("woman", &[&format!("wear tshirt fit={fit}"), "wear pants", "photo look=tension"]), "t"))).map(|h| h.join().expect("a figure")));
    let top = |f: &Figure| { let t = f.fits().iter().find(|t| t.name == "top").expect("a top"); (t.map.iter().map(|v| v.max(0.0)).sum::<f32>() / t.map.len() as f32, t.off) };
    let (a, b) = (top(&close), top(&wide));
    assert!(a.0 > 3.0 * b.0 && a.1 < b.1, "close {a:?}, wide {b:?}");
    let said = close.told();
    assert!(said.contains("top=jersey") && said.contains("N/m"), "{said}");
    // From blue, which is slack, towards green and red.
    let warm = |f: &Figure| {
        let p = sculta_core::picture::read_png(&f.picture(&[], &[], "front@0,0,1.2,0.6", 200).expect("a picture")).expect("a png");
        p.px.iter().map(|c| i64::from(c[0]) + i64::from(c[1]) - 2 * i64::from(c[2])).sum::<i64>()
    };
    assert!(warm(&close) > warm(&wide), "what is tight is painted so");
}

/// Clothes in motion stay on the body, come to rest when it does, and bear an answer that comes late.
#[test]
fn cloth_in_motion_stays_on() {
    let c = design("girl", &["wear shirt", "wear skirt"]);
    let m = c.build();
    let walk = sculta_anime::pose::named("walk").expect("walk");
    let bones = |k: f64| sim::live::bones(&m, &walk.iter().map(|(n, r)| (n.clone(), r.map(|a| a * k))).collect());
    let mut live = sim::live::Live::new(&m, &c.wall(), &c.feels()).expect("clothes");
    let count: usize = live.pieces().iter().map(|p| p.1).sum();
    // Places at rest, piece by piece, without the normals that lie between them.
    let places = |live: &sim::live::Live, all: &[f32]| -> Vec<Vec3> {
        let mut at = 0;
        live.pieces().iter().flat_map(|(_, n)| { let p = &all[at..at + 3 * n]; at += 6 * n; p.chunks_exact(3).map(|p| Vec3::new(p[0].into(), p[1].into(), p[2].into())).collect::<Vec<_>>() }).collect()
    };
    let cut: Vec<Vec3> = live.pieces().iter().flat_map(|(k, _)| m.parts[*k].mesh.pos.clone()).collect();
    let mut last = Vec::new();
    // Thirty quick moments of walking, then answers that come five times in a second, then it stands still.
    for f in 0..170 {
        let (t, dt) = match f { 0..30 => (f64::from(f) / 60.0, 1.0 / 60.0), 30..50 => (0.5 + f64::from(f - 30) / 5.0, 0.05), _ => (4.5, 1.0 / 60.0) };
        let all = live.step(&bones((5.0 * t).cos()), dt, [0.0; 3], -1.0);
        assert_eq!(all.len(), 6 * count);
        assert!(all.iter().all(|v| v.is_finite()));
        let now = places(&live, &all);
        let far = now.iter().zip(&cut).map(|(a, b)| (*a - *b).len()).fold(0.0, f64::max);
        assert!(far < 0.30, "moment {f}: {far} m from where it was cut");
        if f == 169 {
            let moved = now.iter().zip(&last).map(|(a, b): (&Vec3, &Vec3)| (*a - *b).len()).fold(0.0, f64::max);
            assert!(moved < 0.002, "still moves {moved} m in a moment");
        }
        last = now;
    }
    let tight = live.tight();
    assert_eq!(tight.len(), count);
    assert!(tight.iter().filter(|t| **t > 1.5).count() < count / 50, "nothing is torn");
}

/// An apron swings with the skirt under it, which keeps all its chains, and next to a cape it has nearly as many.
#[test]
fn an_apron_takes_no_chains_from_a_skirt() {
    let chains = |parts: &[&str], name: &str| {
        let m = figure(design("girl", parts), "stand").packed();
        m.springs.iter().filter(|s| s.name.strip_prefix(name).is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))).count()
    };
    let alone = chains(&["wear shirt", "wear skirt"], "skirt");
    assert!(alone >= 14, "{alone}");
    assert_eq!(chains(&["wear shirt", "wear skirt", "wear apron"], "skirt"), alone);
    assert_eq!(chains(&["wear shirt", "wear skirt", "wear apron"], "apron"), 0);
    assert!(chains(&["wear shirt", "wear skirt", "wear apron", "wear cape"], "skirt") >= 12);
}

/// Whoever runs in a skirt keeps it round the legs: seen from four sides, next to nothing of them shows through it.
#[test]
fn a_skirt_in_motion_hides_what_is_under_it() {
    const N: usize = 120;
    let c = design("girl", &["wear shirt", "wear skirt"]);
    let mut m = c.build();
    let mut live = sim::live::Live::new(&m, &c.wall(), &c.feels()).expect("clothes");
    // As the page shows it.
    sculta_anime::dangle::spare(&mut m, false);
    let part = |n: &str| m.parts.iter().position(|p| p.name == n).unwrap_or_else(|| panic!("no {n}"));
    let (skirt, under) = (part("skirt"), [part("body"), part("undershorts")]);
    let legs: Vec<usize> = m.bones.iter().enumerate().filter(|(_, b)| b.name == "hips" || b.name.ends_with("Leg")).map(|b| b.0).collect();
    let carry = |pos: &[Vec3], skin: &[sculta_anime::mesh::Skin], b: &[[f32; 12]]| -> Vec<Vec3> {
        pos.iter().zip(skin).map(|(p, s)| s.iter().filter(|e| e.1 > 0.0).fold(Vec3::ZERO, |q, (k, w)| { let m = b[usize::from(*k)].map(f64::from); let r = |i: usize| m[i] * p.x + m[i + 1] * p.y + m[i + 2] * p.z + m[i + 3]; q + Vec3::new(r(0), r(4), r(8)) * f64::from(*w) })).collect()
    };
    let (mut shows, mut covers) = (0, 0);
    for f in 0..90 {
        let t = f64::from(f) / 30.0;
        let (a, b) = ((10.0 * t).sin(), (10.0 * t).cos());
        let pose: sculta_anime::pose::Pose = [("leftUpperLeg", 43.0 * a), ("rightUpperLeg", -43.0 * a), ("leftLowerLeg", 60.0 * b.max(0.0)), ("rightLowerLeg", 60.0 * (-b).max(0.0))].map(|(n, r)| (n.to_string(), [r, 0.0, 0.0])).into_iter().collect();
        let bones = sim::live::bones(&m, &pose);
        let all = live.step(&bones, 1.0 / 30.0, [0.0; 3], -1.0);
        if f < 30 || f % 6 != 0 { continue }
        let from = 6 * live.pieces().iter().take_while(|p| p.0 != skirt).map(|p| p.1).sum::<usize>();
        let g = &m.parts[skirt].mesh;
        let at: Vec<Vec3> = all[from..from + 3 * g.pos.len()].chunks_exact(3).map(|p| Vec3::new(p[0].into(), p[1].into(), p[2].into())).collect();
        let cloth = carry(&at, &g.skin, &bones);
        for (s, c) in [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)] {
            // How near the first thing is that lies before each dot of a picture, 0.7 m wide.
            let draw = |z: &mut Vec<f64>, p: [Vec3; 3]| {
                let q = p.map(|p| [((p.x * c - p.z * s) / 0.7 + 0.5) * N as f64, (p.y - 0.45) / 0.7 * N as f64, p.x * s + p.z * c]);
                let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
                if area < 1e-9 { return }
                let ends = |k: usize| [q.iter().map(|p| p[k]).fold(f64::MAX, f64::min).max(0.0) as usize, (q.iter().map(|p| p[k]).fold(f64::MIN, f64::max).max(0.0) as usize + 1).min(N)];
                let ([x0, x1], [y0, y1]) = (ends(0), ends(1));
                for (i, j) in (y0..y1).flat_map(|j| (x0..x1).map(move |i| (i, j))) {
                    let (x, y) = (i as f64 + 0.5, j as f64 + 0.5);
                    let w = [0, 1, 2].map(|k| { let (a, b) = (q[(k + 1) % 3], q[(k + 2) % 3]); ((a[0] - x) * (b[1] - y) - (a[1] - y) * (b[0] - x)) / area });
                    if w.iter().all(|w| *w >= 0.0) { let d = (0..3).map(|k| w[k] * q[k][2]).sum::<f64>(); z[j * N + i] = z[j * N + i].max(d) }
                }
            };
            let (mut over, mut skin) = (vec![f64::MIN; N * N], vec![f64::MIN; N * N]);
            for t in g.triangles() { draw(&mut over, t.map(|i| cloth[i as usize])) }
            for k in under {
                let g = &m.parts[k].mesh;
                let p = carry(&g.pos, &g.skin, &bones);
                let leg = |i: u32| g.skin[i as usize].iter().filter(|e| legs.contains(&usize::from(e.0))).map(|e| e.1).sum::<f32>() > 0.9;
                for t in g.triangles().filter(|t| t.iter().all(|i| leg(*i))) { draw(&mut skin, t.map(|i| p[i as usize])) }
            }
            // Only its near half: from below one sees legs before the far one.
            for (o, k) in over.iter().zip(&skin).filter(|(o, _)| **o > 0.0) { covers += 1; shows += usize::from(*k > *o + 0.0004 && *k < *o + 0.05) }
        }
    }
    assert!(covers > 50_000, "only {covers} dots of a skirt");
    assert!(shows * 250 < covers, "legs show through it at {shows} of {covers} dots");
}

/// Each fabric has a surface of its own and falls its own way; what is no cloth takes none.
#[test]
fn every_fabric_is_another_one() {
    // Silk and satin are as smooth as each other and shine differently.
    let seen: Vec<(&str, u64, String)> = std::thread::scope(|s| {
        FABRICS.map(|(name, _)| s.spawn(move || {
            let m = design("woman", &[&format!("wear skirt pleats=false fabric={name}")]).build();
            let toon = m.parts.iter().find(|p| p.name == "skirt").expect("skirt").toon;
            let laid = m.map(toon).and_then(|k| k.laid.clone()).unwrap_or_else(|| panic!("{name}: no threads"));
            let tile = laid.fabric.tile().unwrap_or_else(|| panic!("{name}: no scan"));
            // Threads rise and fall, by less than a millimetre, and the scan goes on where it ends.
            let high = |x: f64| tile.high([x * tile.side, 0.31 * tile.side], 0.0002);
            let all: Vec<f64> = (0..600).map(|i| high(f64::from(i) / 600.0)).collect();
            let rough = (all.iter().map(|h| h * h).sum::<f64>() / 600.0).sqrt();
            assert!((1e-6..5e-4).contains(&rough), "{name}: threads stand {rough} m high");
            assert!((high(0.0) - high(1.0)).abs() < 1e-9);
            (name, (rough * 1e12) as u64, format!("{:?}", m.stuff(toon, &m.toons[toon])))
        })).into_iter().map(|h| h.join().expect("a garment")).collect()
    });
    for (i, a) in seen.iter().enumerate() {
        assert!(seen[..i].iter().all(|b| (a.1, &a.2) != (b.1, &b.2)), "{} is like another one of {seen:?}", a.0);
    }
    // Three have no scan of their own: neoprene is faced with jersey, terry is a fleece, and crochet is knitted.
    assert!(seen.iter().map(|s| s.1).collect::<std::collections::HashSet<_>>().len() >= FABRICS.len() - 4);
    let feel = |f: &str| design("woman", &[&format!("wear skirt fabric={f}")]).feels()("skirt");
    let (silk, leather) = (feel("silk"), feel("leather"));
    assert!(silk.bend < leather.bend && silk.weight < leather.weight, "silk is softer and lighter than leather");
    let mut c = base("girl").expect("base");
    let e = c.apply(&part("wear skirt fabric=tin")).expect_err("no such cloth");
    assert!(e.contains("cotton") && e.contains("leather"), "{e}");
    assert!(c.apply(&part("wear loafers fabric=silk")).expect_err("no cloth").contains("fabric"));
    // Another garment brings its own cloth.
    let m = |parts: &[&str]| design("girl", parts).build().toons.iter().map(|t| t.image.digest()).collect::<Vec<_>>();
    assert!(m(&["wear shirt fabric=velvet", "wear hoodie"]) == m(&["wear hoodie"]));
}

/// Lights by name change the picture, `flat` gives two plain tones, and skin takes light in.
#[test]
fn a_picture_has_its_light() {
    let shot = |parts: &[&str]| figure(design("girl", &[parts, &["drape none"]].concat()), "relaxed").picture(&[], &[], "front@0,0,1.28,0.75", 200).expect("a picture");
    let all: Vec<Vec<u8>> = std::thread::scope(|s| {
        let asked: [&[&str]; 9] = [&[], &["photo look=flat"], &["photo light=sunset"], &["photo light=night"], &["photo light=30,40"], &["photo shadow=0"], &["photo skin=0"], &["photo occlusion=0"], &["photo floor=false background=clear"]];
        asked.map(|p| s.spawn(move || shot(p))).into_iter().map(|h| h.join().expect("a picture")).collect()
    });
    for (i, a) in all.iter().enumerate() {
        assert!(all[..i].iter().all(|b| a != b), "picture {i} is the same as one before");
        assert!(sculta_core::picture::read_png(a).is_ok(), "picture {i} cannot be read");
    }
    let mut c = base("girl").expect("base");
    assert!(c.apply(&part("photo light=candle")).expect_err("no such light").contains("sunset"));
    assert!(c.apply(&part("photo look=oil")).expect_err("no such look").contains("flat"));
    assert!(c.apply(&part("drape wind=0,0,90")).is_err() && Part::new("drape", Some("gone".into()), Vec::new()).is_err());
}

/// What is written as a picture is read as the same one: with and without holes, and grey.
#[test]
fn pictures_are_written_without_loss() {
    use sculta_anime::paint::Image;
    let (w, h) = (97, 61);
    for kind in 0..4_usize {
        let px: Vec<[u8; 4]> = (0..w * h).map(|i| {
            let (x, y) = (i % w, i / w);
            let n = ((i as u32).wrapping_mul(2_654_435_761) >> 13) as u8;
            match kind { 0 => [n, n, n, 255], 1 => [(x * 2) as u8, (y * 4) as u8, n, 255], 2 => [n, 7, (x + y) as u8, n | 1], _ => [40, 80, 120, 255] }
        }).collect();
        let p = sculta_core::picture::read_png(Image::from_rgba(w, h, px.clone()).png()).expect("a png");
        assert!((p.w, p.h) == (w, h) && p.px == px, "kind {kind}");
    }
}

/// Every cut of a suit covers what it is there to cover, seen from in front and from behind: checked by
/// numbers, for each of these words and kinds.
fn suits_cover(who: &str, with: &[&str], word: &str, kinds: &[&str]) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| while let Some(kind) = kinds.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let mut c = design(who, with);
                c.apply(&Part::new("wear", Some(word.into()), vec![("kind".into(), Arg::Text((*kind).into()))]).expect("a part")).unwrap_or_else(|e| panic!("{word} {kind}: {e}"));
                let c = c.without_hair();
                let m = c.build();
                assert!(c.uncovered(&m).is_empty(), "{who}, {word} kind={kind} leaves open: {:?}", c.uncovered(&m));
            });
        }
    });
}

#[test]
fn whole_suits_cover() {
    suits_cover("woman", &[], "swimsuit", &["deep", "sport", "halter", "strapless", "one_shoulder", "skirted"]);
    suits_cover("woman", &[], "burkini", &["burkini"]);
    suits_cover("woman", &[], "wetsuit", &["long", "short"]);
    suits_cover("woman", &["wear bikini_bottom"], "rash_guard", &["long", "short"]);
}

#[test]
fn bikini_tops_cover() {
    suits_cover("woman", &["wear bikini_bottom"], "bikini_top", &[
        "triangle", "string", "wrap", "bandeau", "sport", "flounce", "tankini", "high_neck", "one_shoulder", "cup", "tie", "cross_back", "square", "short_sleeve", "long_sleeve", "zip", "off_shoulder", "frill_straps", "two_tier", "peplum", "gathered", "big_bow", "ring", "fringe", "sailor", "buttons",
        "one_frill", "crochet",
    ]);
}

#[test]
fn bikini_bottoms_cover() {
    suits_cover("woman", &["wear bikini_top"], "bikini_bottom", &["classic", "string", "high", "shorty", "side_tie", "skirt", "bike", "frill", "wrap", "rings", "belted", "ruched", "drawstring", "bow", "fringe", "tiers", "pleated", "sarong", "runner"]);
}

#[test]
fn suits_for_men_cover() {
    suits_cover("man", &[], "trunks", &["brief", "boxer", "jammer"]);
    suits_cover("man", &[], "wetsuit", &["long", "short"]);
}

/// What is not there is told, or the four above would say nothing.
#[test]
fn what_is_left_open_is_told() {
    let c = design("woman", &["wear swimsuit kind=sport"]);
    let mut m = c.build();
    assert!(c.uncovered(&m).is_empty());
    m.parts.retain(|p| p.name != "swimsuit");
    assert_eq!(c.uncovered(&m), ["bust", "crotch", "seat"]);
}

/// Close clothes are pulled over the body, not painted on it: they lie on what stands out and go straight
/// across what lies between. How tightly they are held is told like that of any other cloth.
#[test]
fn close_clothes_span_hollows() {
    for parts in [&["wear swimsuit kind=sport"][..], &["wear bikini_bottom", "wear bikini_top kind=bandeau"]] {
        let c = design("woman", parts);
        let (m, wall) = (c.build(), c.wall());
        let cloth = m.parts.iter().find(|p| matches!(p.name, "swimsuit" | "swim_top")).expect("a suit");
        let tip = wall.pos.iter().filter(|p| p.x > 0.0 && p.y > 0.76 * c.shape.height * 0.9).max_by(|a, b| a.z.total_cmp(&b.z)).copied().expect("skin");
        // The foremost place at a height and a distance from the middle.
        let front = |g: &Mesh, x: f64| {
            g.triangles().filter_map(|t| {
                let p = t.map(|i| g.pos[i as usize]);
                let (a, b) = (p[1] - p[0], p[2] - p[0]);
                let all = a.x * b.y - b.x * a.y;
                let (dx, dy) = (x - p[0].x, tip.y - p[0].y);
                let (u, w) = ((dx * b.y - b.x * dy) / all, (a.x * dy - dx * a.y) / all);
                (all.abs() > 1e-12 && u >= 0.0 && w >= 0.0 && u + w <= 1.0).then(|| p[0].z + a.z * u + b.z * w)
            }).fold(f64::MIN, f64::max)
        };
        let gap = |x: f64| front(&cloth.mesh, x) - front(&wall, x);
        assert!(gap(tip.x) < 0.008, "{parts:?} stands {:.1} mm off where it is held", 1000.0 * gap(tip.x));
        assert!(gap(1e-4) > 0.012, "{parts:?} goes in between: {:.1} mm", 1000.0 * gap(1e-4));
        let told = c.pressed(&m);
        assert!(told.iter().any(|f| f.tight > 0.2 && f.map.len() == cloth.mesh.pos.len()), "{parts:?}: {told:?}");
    }
}

/// Cloth worn on the skin goes where the skin under it goes when an arm is taken aside, forward or down: a point
/// that was moved along the skin while it was cut must not go on with the bones of the place it came from.
#[test]
fn suits_go_with_the_skin_beside_an_arm() {
    for (who, word, kind, name) in [("woman", "bikini_top", "sport_top", "swim_top"), ("woman", "swimsuit", "sport", "swimsuit"), ("woman", "bikini_top", "square", "swim_top")] {
        let mut c = design(who, &[]);
        c.apply(&Part::new("wear", Some(word.into()), vec![("kind".into(), Arg::Text(kind.into()))]).expect("a part")).expect("wears it");
        let m = c.without_hair().build();
        let (cloth, body) = (piece(&m, name), piece(&m, "body"));
        let joint = m.bones.iter().find(|b| b.name == "leftUpperArm").expect("an arm").at;
        let tris: Vec<[usize; 3]> = body.triangles().map(|t| t.map(|i| i as usize)).filter(|t| (body.pos[t[0]] - joint).len() < 0.16).collect();
        let out = |pos: &[Vec3], t: [usize; 3]| (pos[t[1]] - pos[t[0]]).cross(pos[t[2]] - pos[t[0]]).normalized();
        // Every place of the cloth round the armhole with the skin it lies on.
        let on: Vec<(usize, [usize; 3], [f64; 3], f64)> = (0..cloth.pos.len()).filter(|i| { let p = cloth.pos[*i]; p.x > 0.60 * joint.x && (p - joint).len() < 0.11 }).filter_map(|i| {
            let p = cloth.pos[i];
            tris.iter().filter_map(|t| {
                let (a, u, w) = (body.pos[t[0]], body.pos[t[1]] - body.pos[t[0]], body.pos[t[2]] - body.pos[t[0]]);
                let n = out(&body.pos, *t);
                let far = (p - a).dot(n);
                let q = p - a - n * far;
                let (uu, uw, ww, qu, qw) = (u.dot(u), u.dot(w), w.dot(w), q.dot(u), q.dot(w));
                let d = uu * ww - uw * uw;
                let (s, r) = ((qu * ww - qw * uw) / d, (qw * uu - qu * uw) / d);
                (far.abs() < 0.007 && s > -0.02 && r > -0.02 && s + r < 1.02).then_some((i, *t, [1.0 - s - r, s, r], far))
            }).min_by(|a, b| a.3.abs().total_cmp(&b.3.abs()))
        }).collect();
        assert!(on.len() > 150, "{word} {kind}: only {} places lie on the skin", on.len());
        for turn in [[0.0, 0.0, -68.0], [0.0, -60.0, -20.0], [0.0, 0.0, 30.0], [20.0, -45.0, -50.0]] {
            let p = m.posed(&vec![("leftUpperArm".to_string(), turn)], &[]);
            let (cloth, body) = (piece(&p, name), piece(&p, "body"));
            let mut off: Vec<f64> = on.iter().map(|(i, t, k, far)| {
                let foot = (0..3).fold(Vec3::ZERO, |s, j| s + body.pos[t[j]] * k[j]);
                (cloth.pos[*i] - foot - out(&body.pos, *t) * *far).len()
            }).collect();
            off.sort_by(f64::total_cmp);
            let (most, usual) = (off[off.len() * 97 / 100], off[off.len() / 2]);
            assert!(most < 0.0045, "{word} {kind}, arm {turn:?}: the cloth goes {:.1} mm off its place on the skin, {:.1} usually", 1000.0 * most, 1000.0 * usual);
        }
    }
}

/// The straps of a top without sleeves go over the shoulders from front to back.
#[test]
fn straps_go_over_the_shoulder() {
    for (who, word) in [("woman", "tank"), ("man", "tank"), ("woman", "maxi_dress")] {
        let m = design(who, &[&format!("wear {word}")]).without_hair().build();
        let joint = m.bones.iter().find(|b| b.name == "leftUpperArm").expect("an arm").at;
        let cloth: Vec<&Mesh> = m.parts.iter().filter(|p| matches!(p.name, "top" | "dress" | "kaftan" | "coat")).map(|p| &p.mesh).collect();
        assert!(!cloth.is_empty(), "{word}: {:?}", m.parts.iter().map(|p| p.name).collect::<Vec<_>>());
        // From a hand's breadth before the joint to behind it there is cloth all the way.
        for k in -4..=3 {
            let z = joint.z - 0.010 + 0.008 * f64::from(k);
            let there = cloth.iter().flat_map(|m| &m.pos).any(|p| (p.z - z).abs() < 0.006 && p.y > joint.y && (0.45..0.90).contains(&(p.x / joint.x)));
            assert!(there, "{who}, {word}: no strap at {z:.3} beside the joint at {:.3}", joint.z);
        }
    }
}

/// How many cells of a net seen from four sides show the second mesh in front of the first, and how many the first
/// covers, between two heights.
fn looks_out(over: (&Mesh, &[Vec3]), under: (&Mesh, &[Vec3]), [low, high]: [f64; 2]) -> [usize; 2] {
    const N: usize = 260;
    let mut out = [0, 0];
    for side in 0..4 {
        let see = |p: Vec3| match side { 0 => [p.x, p.y, p.z], 1 => [-p.x, p.y, -p.z], 2 => [p.z, p.y, -p.x], _ => [-p.z, p.y, p.x] };
        let deep = |(m, pos): (&Mesh, &[Vec3])| {
            let mut z = vec![f64::MIN; N * N];
            for t in m.triangles() {
                let q = t.map(|i| { let [x, y, z] = see(pos[i as usize]); [(x / 0.5 + 0.5) * N as f64, (y - low) / (high - low) * N as f64, z] });
                let d = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
                // Only what faces us, and below nothing far behind: through an open jacket its back is seen from inside.
                if d < 1e-12 { continue }
                let ends = |k: usize| { let (a, b) = q.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[k]), b.max(p[k]))); (a.floor().clamp(0.0, N as f64) as usize, b.ceil().clamp(0.0, N as f64) as usize) };
                let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
                for y in y0..y1 { for x in x0..x1 {
                    let (a, b) = (x as f64 + 0.5 - q[0][0], y as f64 + 0.5 - q[0][1]);
                    let (s, r) = ((a * (q[2][1] - q[0][1]) - b * (q[2][0] - q[0][0])) / d, ((q[1][0] - q[0][0]) * b - (q[1][1] - q[0][1]) * a) / d);
                    if s >= 0.0 && r >= 0.0 && s + r <= 1.0 { let v = q[0][2] + s * (q[1][2] - q[0][2]) + r * (q[2][2] - q[0][2]); let c = &mut z[y * N + x]; *c = c.max(v) }
                } }
            }
            z
        };
        for (a, b) in deep(over).iter().zip(deep(under)) { if *a > -1.0 { out[1] += 1; out[0] += usize::from(b > a + 0.0002 && b < a + 0.040) } }
    }
    out
}

/// What is worn under a shirt or a jacket does not look out through it on the page either, nor a shirt through the
/// trousers it is tucked into, standing or walking.
#[test]
fn layers_in_motion_keep_their_order() {
    for (who, parts, over, under) in [("woman", &["wear tshirt", "wear shorts"][..], "top", "trousers"), ("man", &["wear hoodie", "wear pants"], "top", "trousers"), ("girl", &["wear tshirt", "wear shorts", "wear cardigan"], "jacket", "trousers"), ("boy", &["wear shirt", "wear pants"], "trousers", "top")] {
        let c = design(who, parts);
        let m = c.build();
        let mut live = sim::live::Live::new(&m, &c.wall(), &c.feels()).expect("clothes");
        let part = |n: &str| m.parts.iter().position(|p| p.name == n).unwrap_or_else(|| panic!("no {n} in {:?}", m.parts.iter().map(|p| p.name).collect::<Vec<_>>()));
        let (over, under) = (part(over), part(under));
        let walk = sculta_anime::pose::named("walk").expect("walk");
        for f in 0..75 {
            let k = if f < 40 { 0.0 } else { (0.2 * f64::from(f - 40)).sin() };
            let all = live.step(&sim::live::bones(&m, &walk.iter().filter(|(n, _)| n.ends_with("Leg")).map(|(n, r)| (n.clone(), r.map(|a| a * k))).collect()), 1.0 / 30.0, [0.0; 3], -1.0);
            if f != 39 && f != 74 { continue }
            // At rest, for legs and what covers them go the same way.
            let at = |k: usize| -> Vec<Vec3> { let from = 6 * live.pieces().iter().take_while(|p| p.0 != k).map(|p| p.1).sum::<usize>(); all[from..from + 3 * m.parts[k].mesh.pos.len()].chunks_exact(3).map(|p| Vec3::new(p[0].into(), p[1].into(), p[2].into())).collect() };
            let (a, b) = (at(over), at(under));
            let hip = m.bones.iter().find(|b| b.name == "hips").expect("hips").at.y;
            let ends = if over < under { [hip - 0.10, a.iter().map(|p| p.y).fold(f64::MIN, f64::max) - 0.004] } else { [a.iter().map(|p| p.y).fold(f64::MAX, f64::min) + 0.008, hip + 0.12] };
            let [out, covers] = looks_out((&m.parts[over].mesh, &a), (&m.parts[under].mesh, &b), ends);
            assert!(covers > 4000 && out * 1500 < covers, "{who} {parts:?}, moment {f}: {out} of {covers} cells show the {}", m.parts[under].name);
        }
    }
}

/// A suit worn under shorts or trousers does not come through them.
#[test]
fn shorts_hide_the_suit_below() {
    for (word, kind) in [("bikini_bottom", "classic"), ("bikini_bottom", "side_tie"), ("bikini_bottom", "frill"), ("swimsuit", "sport")] {
        let mut c = design("woman", &["wear bikini_top"]);
        if word == "swimsuit" { c = design("woman", &[]) }
        c.apply(&Part::new("wear", Some(word.into()), vec![("kind".into(), Arg::Text(kind.into()))]).expect("a part")).expect("wears it");
        c.apply(&part("wear shorts")).expect("wears it");
        let m = c.without_hair().build();
        let shorts = piece(&m, "trousers");
        let ends = [shorts.pos.iter().map(|p| p.y).fold(f64::MAX, f64::min) + 0.01, shorts.pos.iter().map(|p| p.y).fold(f64::MIN, f64::max) - 0.004];
        for p in m.parts.iter().filter(|p| !matches!(p.name, "trousers" | "body")) {
            let [out, covers] = looks_out((shorts, &shorts.pos), (&p.mesh, &p.mesh.pos), ends);
            assert!(covers > 4000 && out * 1500 < covers, "{word} {kind}: {out} of {covers} cells show the {}", p.name);
        }
    }
}
