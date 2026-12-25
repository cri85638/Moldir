// Cada ajuste del cuerpo a sus topes: cuanto se doblan las aristas de mas respecto al cuerpo normal (grados), y donde. Con argumento, solo los controles que lo contengan. Solo numeros.
use sculta_anime::{body::{Figure, Shape}, parts::{base, Arg, Part}};
use sculta_core::math::Vec3; use std::collections::HashMap;
fn main() {
    let only = std::env::args().nth(1).unwrap_or_default();
    for who in ["woman", "man"] {
        let make = |a: &[(&str, f64)]| { let mut c = base(who).unwrap(); c.apply(&Part::new("body", None, a.iter().map(|(k, v)| (k.to_string(), Arg::Num(*v))).collect()).unwrap()).unwrap(); let c = c.settled(); (c.mannequin().parts.into_iter().find(|p| p.name == "body").unwrap().mesh, Figure::new(c.shape)) };
        let (rest, fr) = make(&[]);
        let key = |p: Vec3| [p.x, p.y, p.z].map(|c| (c * 1e5).round() as i64);
        let mut ids = HashMap::new(); let id: Vec<u32> = rest.pos.iter().map(|p| { let n = ids.len() as u32; *ids.entry(key(*p)).or_insert(n) }).collect();
        let bends = |m: &sculta_anime::mesh::Mesh| { let mut e: HashMap<[u32; 2], (Vec<Vec3>, u32)> = HashMap::new(); for t in m.triangles() { let p = t.map(|i| m.pos[i as usize]); let n = (p[1] - p[0]).cross(p[2] - p[0]); if n.len() < 1e-10 { continue; } for (a, b) in [(0, 1), (1, 2), (2, 0)] { let k = [id[t[a] as usize].min(id[t[b] as usize]), id[t[a] as usize].max(id[t[b] as usize])]; let x = e.entry(k).or_insert((vec![], t[a])); x.0.push(n.normalized()); } } e.into_iter().filter(|(_, v)| v.0.len() == 2).map(|(k, v)| (k, (v.0[0].dot(v.0[1]).clamp(-1.0, 1.0).acos().to_degrees(), v.1))).collect::<HashMap<_, _>>() };
        let was = bends(&rest);
        for (name, lo, hi) in Shape::LIMITS.iter().filter(|l| l.0.contains(&only)) { for v in [*lo, 0.5 * (lo + hi), *hi] {
            let (m, f) = make(&[(name, v)]); let now = bends(&m); let mut d: Vec<(f64, u32)> = now.iter().filter_map(|(k, x)| was.get(k).map(|w| (x.0 - w.0, x.1))).filter(|(_, i)| { let p = rest.pos[*i as usize]; p.x.abs() < 0.36 * fr.girth && fr.share(p.y) > 0.08 }).collect(); d.sort_by(|a, b| a.0.total_cmp(&b.0)); let n = d.len();
            let _ = f; let at = |i: u32| { let p = rest.pos[i as usize]; format!("x{:.2} y{:.2} {}", p.x.abs() / fr.girth, fr.share(p.y), if p.z > 0.0 { "delante" } else { "detras" }) };
            println!("{who:5} {name:9} {v:.2} | 95% {:4.1} 99% {:4.1} 99.8% {:5.1} en {} | max {:5.1} en {}", d[n * 95 / 100].0, d[n * 99 / 100].0, d[n * 998 / 1000].0, at(d[n * 998 / 1000].1), d[n - 1].0, at(d[n - 1].1)); } }
    }
}
