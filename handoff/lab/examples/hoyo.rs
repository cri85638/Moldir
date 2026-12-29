// hoyo: piel que falta sin traje encima, contada en puntos (solo numeros)
use sculta_anime::parts::{base, Arg, Part};
fn main() { for k in std::env::args().skip(1) { let (n, kind) = k.split_once(':').unwrap(); let mut c = base("woman").unwrap(); c.apply(&Part::new("wear", Some(n.into()), vec![("kind".into(), Arg::Text(kind.to_string().into()))]).unwrap()).unwrap(); let m = c.build();
  let body = m.parts.iter().find(|p| p.name == "body").unwrap(); let suits: Vec<_> = m.parts.iter().filter(|p| p.name.starts_with("swim")).collect();
  // borde abierto de la piel: aristas de una sola cara
  let key = |p: sculta_core::math::Vec3| [p.x, p.y, p.z].map(|c| (c * 1e5).round() as i64); let mut e: std::collections::HashMap<[[i64; 3]; 2], usize> = Default::default();
  for q in &body.mesh.quads { let v: Vec<_> = if q[2] == q[3] { q[..3].to_vec() } else { q.to_vec() }; for i in 0..v.len() { let (a, b) = (key(body.mesh.pos[v[i] as usize]), key(body.mesh.pos[v[(i + 1) % v.len()] as usize])); *e.entry([a.min(b), a.max(b)]).or_insert(0) += 1; } }
  let mut bad = 0; let mut far = 0.0f64; let mut at = [0i64; 3]; for (k, _) in e.iter().filter(|e| *e.1 == 1) { let p = sculta_core::math::Vec3::new(k[0][0] as f64 / 1e5, k[0][1] as f64 / 1e5, k[0][2] as f64 / 1e5); if p.y > 1.375 { continue } let d = suits.iter().flat_map(|s| s.mesh.pos.iter()).map(|q| (*q - p).len()).fold(9.0, f64::min); if d > 0.012 { bad += 1 } if d > far { far = d; at = k[0]; } }
  println!("{k}: borde {} fuera {bad} lejos {far:.4} en {at:?}", e.values().filter(|v| **v == 1).count()); } }
