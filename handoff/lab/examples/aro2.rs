// Contorno de la tela a una altura: angulo, radio de piel/faja y vertices de la prenda. Solo numeros.
use sculta_anime::{parts::{base, Part}, body::Figure};
fn main() { let mut c = base("man").unwrap(); for w in ["tshirt", "pants"] { c.apply(&Part::new("wear", Some(w.into()), vec![]).unwrap()).unwrap(); } let f = Figure::new(c.settled().shape); let m = c.build(); let s = f.skinned();
  let g = &m.parts.iter().find(|p| p.name == "top").unwrap().mesh;
  for h in [0.80, 0.78, 0.76, 0.74] { let y = f.y(h); let mut v: Vec<(f64, f64)> = vec![]; for t in g.triangles() { let p = t.map(|i| g.pos[i as usize]); for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] { if (a.y - y) * (b.y - y) < 0.0 { let q = a.lerp(b, (y - a.y) / (b.y - a.y)); if q.x >= 0.0 && q.x < 0.2 && q.z.abs() < 0.2 { v.push((s.skin.way(q), q.x.hypot(q.z - f.g(-0.004)))); } } } } v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-4);
    println!("{h}: {}", v.iter().filter(|v| v.0 < 2.0).map(|(a, r)| format!("{:.0}:{:.0}/{:.0}/{:.0}", a.to_degrees(), r * 1000.0, 1000.0 * s.skin.far(*a, y), 1000.0 * s.band.far(*a, y))).collect::<Vec<_>>().join(" ")); } }
