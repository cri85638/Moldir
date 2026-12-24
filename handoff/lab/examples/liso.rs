// Suavidad de la piel del busto por tallas: angulos entre caras, estiramiento y perfil. Solo numeros.
use sculta_anime::parts::{base, Arg, Part};
use sculta_core::math::Vec3;
use std::collections::HashMap;
fn main() {
    let build = |a: &[(&str, f64)]| { let mut c = base("woman").unwrap(); c.apply(&Part::new("body", None, a.iter().map(|(k, v)| (k.to_string(), Arg::Num(*v))).collect()).unwrap()).unwrap(); c.mannequin().parts.into_iter().find(|p| p.name == "body").unwrap().mesh };
    let rest = build(&[("bust", 1.0)]);
    for size in [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0] {
        let m = build(&[("bust", size)]); let on = |p: Vec3| p.z > 0.03 && p.y > 1.12 && p.y < 1.36 && p.x > 0.0 && p.x < 0.14;
        let mut e: HashMap<[u32; 2], Vec<Vec3>> = HashMap::new(); let mut long = (9.0f64, 0.0f64);
        let key = |p: Vec3| [(p.x * 1e5).round() as i64, (p.y * 1e5).round() as i64, (p.z * 1e5).round() as i64]; let mut ids: HashMap<[i64; 3], u32> = HashMap::new();
        for (t, r) in m.triangles().zip(rest.triangles()) { let p = t.map(|i| m.pos[i as usize]); if !p.iter().all(|p| on(*p)) { continue; }
            let n = (p[1] - p[0]).cross(p[2] - p[0]); if n.len() < 1e-9 { continue; } let q = r.map(|i| rest.pos[i as usize]);
            let id = p.map(|p| { let k = ids.len() as u32; *ids.entry(key(p)).or_insert(k) });
            for (a, b) in [(0, 1), (1, 2), (2, 0)] { let k = [id[a].min(id[b]), id[a].max(id[b])]; e.entry(k).or_default().push(n.normalized()); let s = (p[a] - p[b]).len() / (q[a] - q[b]).len().max(1e-9); long = (long.0.min(s), long.1.max(s)); } }
        let mut a: Vec<f64> = e.values().filter(|n| n.len() == 2).map(|n| n[0].dot(n[1]).clamp(-1.0, 1.0).acos().to_degrees()).collect(); a.sort_by(f64::total_cmp);
        let front = |x: f64, y: f64| m.triangles().filter_map(|t| { let [a, b, c] = t.map(|i| m.pos[i as usize]); let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y); let w = |p: &Vec3, q: &Vec3| ((q.x - p.x) * (y - p.y) - (x - p.x) * (q.y - p.y)) / area; let k = [w(&b, &c), w(&c, &a), w(&a, &b)]; (area.abs() > 1e-9 && k.iter().all(|k| *k >= -1e-6)).then(|| k[0] * a.z + k[1] * b.z + k[2] * c.z) }).fold(f64::MIN, f64::max);
        println!("talla {size:.1} angulos 50% {:.1} 95% {:.1} max {:.1} | estira {:.2}..{:.2}", a[a.len() / 2], a[a.len() * 95 / 100], a[a.len() - 1], long.0, long.1);
        println!("   perfil x=66: {}", (0..14).map(|i| 1.10 + 0.02 * f64::from(i)).map(|y| format!("{:.0}", 1000.0 * front(0.066, y))).collect::<Vec<_>>().join(" "));
        println!("   corte y=1234: {}", (0..9).map(|i| 0.002 + 0.015 * f64::from(i)).map(|x| format!("{:.0}", 1000.0 * front(x, 1.234))).collect::<Vec<_>>().join(" "));
    }
}
