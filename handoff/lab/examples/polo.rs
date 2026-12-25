// Busto por tallas: curva de la parte de arriba (0 recta, mas = mas redonda), x de la punta y separacion, y cuanto se amontona o dobla la malla junto a la axila. Solo numeros, mm.
use sculta_anime::{body::Figure, parts::{base, Arg, Part}}; use sculta_core::math::Vec3; use std::collections::HashMap;
fn main() {
    let make = |b: f64| { let mut c = base("woman").unwrap(); c.apply(&Part::new("body", None, vec![("bust".to_string(), Arg::Num(b))]).unwrap()).unwrap(); (c.mannequin().parts.into_iter().find(|p| p.name == "body").unwrap().mesh, Figure::new(c.shape)) };
    let (rest, f) = make(1.0); let g = f.girth;
    let mut first = HashMap::new(); let id: Vec<usize> = rest.pos.iter().enumerate().map(|(i, p)| *first.entry([p.x, p.y, p.z].map(|c| (c * 1e5).round() as i64)).or_insert(i)).collect();
    let near = |p: Vec3| p.x > 0.055 * g && p.x < 0.105 * g && (0.865..0.945).contains(&f.share(p.y)) && p.z > -0.02 * g;
    let bends = |m: &sculta_anime::mesh::Mesh| { let mut e: HashMap<[usize; 2], Vec<Vec3>> = HashMap::new(); for t in m.triangles() { let p = t.map(|i| m.pos[i as usize]); let n = (p[1] - p[0]).cross(p[2] - p[0]); if n.len() < 1e-10 { continue; } for (a, b) in [(0, 1), (1, 2), (2, 0)] { let (a, b) = (id[t[a] as usize], id[t[b] as usize]); e.entry([a.min(b), a.max(b)]).or_default().push(n.normalized()); } } e.into_iter().filter(|(_, v)| v.len() == 2).map(|(k, v)| (k, v[0].dot(v[1]).clamp(-1.0, 1.0).acos().to_degrees())).collect::<HashMap<_, _>>() };
    let was = bends(&rest);
    for size in [0.5, 1.0, 1.3, 1.6, 2.0, 2.3, 3.0] {
        let (m, _) = make(size);
        let tip = m.pos.iter().filter(|p| p.x > 0.02 * g && p.x < 0.10 * g && (0.80..0.90).contains(&f.share(p.y))).fold(Vec3::ZERO, |a, p| if p.z > a.z { *p } else { a });
        let front = |y: f64| m.triangles().flat_map(|t| { let p = t.map(|i| m.pos[i as usize]); let c: Vec<Vec3> = (0..3).filter_map(|k| { let (a, b) = (p[k], p[(k + 1) % 3]); let x = tip.x + 1e-6; ((a.x - x) * (b.x - x) < 0.0).then(|| a.lerp(b, (x - a.x) / (b.x - a.x))) }).collect(); if c.len() == 2 && (c[0].y - y) * (c[1].y - y) <= 0.0 { Some(c[0].lerp(c[1], (y - c[0].y) / (c[1].y - c[0].y)).z) } else { None } }).fold(f64::MIN, f64::max);
        // Cuanto sobresale la silueta de arriba sobre la recta de la punta a 85 mm mas arriba.
        let top = front(tip.y + 0.085); let over: Vec<f64> = (1..8).map(|i| f64::from(i) / 8.0).map(|t| 1000.0 * (front(tip.y + 0.085 * t) - (tip.z + (top - tip.z) * t))).collect();
        let now = bends(&m); let mut more: Vec<f64> = now.iter().filter(|(k, _)| k.iter().all(|i| near(rest.pos[*i]))).filter_map(|(k, d)| was.get(k).map(|w| d - w)).collect(); more.sort_by(f64::total_cmp);
        let mut len: Vec<f64> = was.keys().filter(|k| k.iter().all(|i| near(rest.pos[*i]))).map(|[a, b]| (m.pos[*a] - m.pos[*b]).len() / (rest.pos[*a] - rest.pos[*b]).len().max(1e-6)).collect(); len.sort_by(f64::total_cmp);
        println!("talla {size:.1} punta x {:.0} y {:.0} z {:.0} | arriba sobre la recta {} | axila: dobla de mas 95% {:.1} max {:.1}, aprieta 5% {:.2} min {:.2}", 1000.0 * tip.x, 1000.0 * tip.y, 1000.0 * tip.z, over.iter().map(|d| format!("{d:.0}")).collect::<Vec<_>>().join(" "), more[more.len() * 95 / 100], more[more.len() - 1], len[len.len() / 20], len[0]);
    }
}
