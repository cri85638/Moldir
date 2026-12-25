// Cuanto sube (mm de cabeza x1000) cada fila de debajo de la mandibula respecto al borde, por columna. >0 = por encima del borde (bien)
use sculta_anime::head::{Expression, Face, Head, NECK};
fn main() { for kin in [0.0, 1.0] { for sl in [0.0, 1.0] { let f = Face { kin, sleek: sl, ..Face::default() }; let h = Head { face: &f, neck: [NECK; 3], tuck: 0.0 }; let p = h.build(&Expression::CALM); let n = Head::columns().len(); let g = &p.neck; let rows = g.pos.len() / n; println!("kin {kin} sleek {sl}");
  for r in (3..rows - 1).rev() { println!("  fila {r}: {}", (0..14).map(|i| { let (q, e) = (g.pos[r * n + i], g.pos[(rows - 1) * n + i]); format!("{:4.0}/{:<4.0}", 1000.0 * (q.y - e.y), 1000.0 * (e.z - q.z)) }).collect::<Vec<_>>().join(" ")); }
  println!("  borde y: {}", (0..14).map(|i| format!("{:4.0}@{:<4.0}", 1000.0 * g.pos[(rows - 1) * n + i].y, 1000.0 * g.pos[(rows - 1) * n + i].x)).collect::<Vec<_>>().join(" ")); } } }
