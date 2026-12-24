// Angulos del pulgar para el puno (cruza sobre indice y medio) y para OK (yema con yema), buscados sobre los huesos. Solo numeros.
use sculta_anime::{body::Figure, mesh::Mesh, model::{Model, Part}, parts::base, pose::{hand, Pose}}; use sculta_core::math::Vec3;
fn main() {
    for who in ["woman", "man"] { let f = Figure::new(base(who).unwrap().shape); let g = f.girth; let m = Model { bones: f.bones(), parts: vec![Part { name: "p", mesh: Mesh { pos: vec![Vec3::ZERO], ..Default::default() }, toon: 0 }], ..Default::default() };
        let at = |b: &Model, n: &str| b.bones.iter().find(|x| x.name == format!("left{n}")).unwrap().at / g;
        let tip = |b: &Model, f: &str| { let (a, c) = if f == "Thumb" { ("ThumbProximal", "ThumbDistal") } else if f == "Index" { ("IndexIntermediate", "IndexDistal") } else { ("MiddleIntermediate", "MiddleDistal") }; let (a, c) = (at(b, a), at(b, c)); (c, c - a) };
        // La punta sigue el giro del ultimo hueso: se pone como hueso de mas.
        let mut m = m; for (d, len) in [("ThumbDistal", 0.0165), ("IndexDistal", 0.0125)] { let i = m.bones.iter().position(|b| b.name == format!("left{d}")).unwrap(); let (p, prev) = (m.bones[i].at, m.bones[m.bones[i].parent.unwrap()].at); let mut b = m.bones[i].clone(); b.name = format!("left{}Tip", &d[..d.len() - 6]); b.parent = Some(i); b.at = p + (p - prev).normalized() * (len * g); b.human = false; m.bones.push(b); }
        let _ = tip;
        for shape in ["fist", "ok"] {
            let run = |x: &[f64; 8]| { let mut p: Pose = vec![]; hand(&mut p, "left", shape); p.retain(|(n, _)| !n.contains("Thumb") && !(shape == "ok" && n.contains("Index"))); if shape == "ok" { for (j, k) in [("Proximal", 76.0), ("Intermediate", 98.0), ("Distal", 62.0)] { p.push((format!("leftIndex{j}"), [0.0, 0.0, -k * if j == "Distal" { x[7] } else { x[6] }])); } }
                p.push(("leftThumbMetacarpal".into(), [x[0], x[1], x[2]])); p.push(("leftThumbProximal".into(), [0.0, x[3], x[4]])); p.push(("leftThumbDistal".into(), [0.0, x[5], 0.0])); m.posed(&p, &[]) };
            let cost = |x: &[f64; 8]| { let b = run(x); let d = |a: Vec3, b: Vec3| (a - b).dot(a - b) * 1e6; let rest = x.iter().zip([0.0, 15.0, -20.0, 25.0, 0.0, 25.0, 0.0, 0.0]).take(6).map(|(a, b)| ((a - b) / 40.0).powi(2)).sum::<f64>();
                if shape == "fist" { let mid = |f: &str| (at(&b, &format!("{f}Intermediate")) + at(&b, &format!("{f}Distal"))) * 0.5; let down = Vec3::new(0.0, -0.0125, 0.0); d(at(&b, "ThumbDistal"), mid("Index") + down + Vec3::new(0.0, 0.0, 0.003)) + d(at(&b, "ThumbTip"), mid("Middle") + down) + 3.0 * rest }
                else { let (a, c) = (at(&b, "ThumbTip"), at(&b, "IndexTip")); let gap = (a - c).len(); ((gap - 0.0065) * 1e3).powi(2) * 2.0 + 3.0 * rest + 20.0 * ((x[6] - 0.5).powi(2) + (x[7] - 0.4).powi(2)) } };
            let (lo, hi) = ([-25.0, -15.0, -55.0, 0.0, -20.0, 0.0, 0.3, 0.1], [45.0, 50.0, 15.0, 65.0, 15.0, 65.0, 0.75, 0.8]);
            let mut x = [0.0, 15.0, -25.0, 30.0, 0.0, 30.0, 0.5, 0.4]; let mut c = cost(&x); let mut step = 16.0; while step > 0.2 { let mut any = false; for i in 0..8 { for s in [step, -step] { let mut y = x; y[i] = (y[i] + if i > 5 { s / 100.0 } else { s }).clamp(lo[i], hi[i]); let k = cost(&y); if k < c { (x, c, any) = (y, k, true); } } } if !any { step *= 0.5; } }
            println!("{who} {shape}: meta {:.0} {:.0} {:.0} prox {:.0} {:.0} dist {:.0} indice {:.2} {:.2} coste {c:.1}", x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]);
        } }
}
