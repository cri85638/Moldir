// Caras de la prenda junto a las rayitas: normales contra la vecina. Solo numeros.
use sculta_anime::{parts::{base, Part}, body::Figure};
use std::collections::HashMap;
fn main() { let mut c = base("man").unwrap(); for w in ["tshirt", "pants"] { c.apply(&Part::new("wear", Some(w.into()), vec![]).unwrap()).unwrap(); } let f = Figure::new(c.settled().shape); let m = c.build();
  let g = &m.parts.iter().find(|p| p.name == "top").unwrap().mesh; let key = |i: u32| { let p = g.pos[i as usize]; [p.x, p.y, p.z].map(|c| (c * 1e6).round() as i64) };
  let t: Vec<_> = g.triangles().collect(); let mut e: HashMap<_, Vec<usize>> = HashMap::new(); for (k, t) in t.iter().enumerate() { for (a, b) in [(0, 1), (1, 2), (2, 0)] { let (p, q) = (key(t[a]), key(t[b])); e.entry(if p < q { (p, q) } else { (q, p) }).or_default().push(k); } }
  let n = |k: usize| { let p = t[k].map(|i| g.pos[i as usize]); (p[1] - p[0]).cross(p[2] - p[0]) };
  for ((p, q), v) in &e { let mid = [0, 1, 2].map(|i| (p[i] + q[i]) as f64 / 2e6); let s = f.share(mid[1]); if mid[0] < 0.02 || !(0.67..0.90).contains(&s) || mid[0] > 0.17 { continue; } if v.len() != 2 { println!("abierta {} x{:.3} z{:.3} s{:.3}", v.len(), mid[0], mid[2], s); continue; } let (a, b) = (n(v[0]), n(v[1])); let c = a.normalized().dot(b.normalized()); if c < 0.80 || a.len() < 2e-6 { println!("quiebre {:.2} area {:.1} mm2 x{:.3} z{:.3} s{:.3}", c, a.len() * 5e5, mid[0], mid[2], s); } } }
