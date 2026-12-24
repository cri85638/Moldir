// Paso del pecho al busto, de la punta hacia arriba: pendiente mas echada (grados desde la vertical, 90 = repisa), quiebro hondo mas fuerte en 16 mm (grados) y su altura sobre la punta. En cruz y con los brazos abajo. Solo numeros.
use sculta_anime::{mesh::Mesh, parts::{base, Arg, Part}, pose};
use sculta_core::math::Vec3;
fn main() {
    let raw = std::env::args().nth(1).is_some();
    for size in [0.7, 1.0, 1.3, 1.6, 2.0, 2.3, 2.6, 3.0] { let mut c = base("woman").unwrap(); c.apply(&Part::new("body", None, vec![("bust".into(), Arg::Num(size))]).unwrap()).unwrap(); let m = c.mannequin();
        for p in ["t", "relaxed"] { let b = m.posed(&pose::named(p).unwrap(), &[]); let g: &Mesh = &b.parts.iter().find(|p| p.name == "body").unwrap().mesh;
            let tris: Vec<[Vec3; 3]> = g.triangles().map(|t| t.map(|i| g.pos[i as usize] * 1000.0)).filter(|t| t.iter().all(|p| p.x > -20.0 && p.x < 135.0 && p.y > 1150.0 && p.y < 1400.0 && p.z > -10.0)).collect();
            let cut = |x: Option<f64>, y: f64| -> f64 { match x {
                Some(x) => tris.iter().filter_map(|[a, b, c]| { let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y); let w = |p: &Vec3, q: &Vec3| ((q.x - p.x) * (y - p.y) - (x - p.x) * (q.y - p.y)) / area; let k = [w(b, c), w(c, a), w(a, b)]; (area.abs() > 1e-9 && k.iter().all(|k| *k >= -1e-6)).then(|| k[0] * a.z + k[1] * b.z + k[2] * c.z) }).fold(-99.0, f64::max),
                None => tris.iter().flat_map(|p| [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])]).filter(|(a, b)| (a.y - y) * (b.y - y) < 0.0 && a.x < 112.0).map(|(a, b)| a.lerp(b, (y - a.y) / (b.y - a.y)).z).fold(-99.0, f64::max) } };
            let line = |x: Option<f64>| { let z: Vec<f64> = (0..32).map(|i| cut(x, 1240.0 + 4.0 * f64::from(i))).collect(); let slope: Vec<f64> = z.windows(3).map(|w| ((w[0] - w[2]) / 8.0).atan().to_degrees()).collect(); let ok = z.iter().position(|z| *z < -50.0).unwrap_or(32).saturating_sub(2).min(28); let steep = slope[..ok].iter().fold(0.0, |a: f64, b| a.max(*b)); let (mut kink, mut at) = (0.0, 0); for i in 0..ok.saturating_sub(4) { let k = slope[i] - slope[i + 4]; if k > kink { kink = k; at = 4 * i + 12; } } (steep, kink, at, z) };
            let n = |x: Option<f64>| { let (s, k, at, _) = line(x); format!("{s:3.0} {k:3.0} a {at:3}") };
            println!("talla {size:.1} {p:8} | lado {} | x40 {} | x55 {} | x70 {} | x85 {}", n(None), n(Some(40.0)), n(Some(55.0)), n(Some(70.0)), n(Some(85.0)));
            if raw && p == "relaxed" { println!("      z lado {}", line(None).3.iter().step_by(2).map(|z| format!("{z:.0}")).collect::<Vec<_>>().join(" ")); }
        } }
}
