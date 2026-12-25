// Perfil en reposo (linea media) de la cabeza sin medidas, y borde de la mandibula y su parte de abajo, en alturas de cabeza. Arg: kin [sleek]
use sculta_anime::head::{Expression, Face, Head, NECK};
fn main() { let a: Vec<f64> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect(); let f = Face { kin: a[0], sleek: a.get(1).copied().unwrap_or(0.0), ..Face::default() }; let h = Head { face: &f, neck: [NECK; 3], tuck: 0.0 };
  println!("S {}", (1..46).map(|i| { let y = f64::from(i) * 0.01; format!("{:.2}:{:.0}", y, 1000.0 * h.on_face(0.0, y).z) }).collect::<Vec<_>>().join(" "));
  let p = h.build(&Expression::CALM); let n = Head::columns().len(); let g = &p.neck; let rows = g.pos.len() / n;
  println!("borde (x,y,z) {}", (0..=n / 2).map(|i| { let q = g.pos[(rows - 1) * n + i]; format!("({:.0},{:.0},{:.0})", 1000.0 * q.x, 1000.0 * q.y, 1000.0 * q.z) }).collect::<Vec<_>>().join(" "));
  println!("abajo en el centro (y,z) {}", (0..rows).map(|r| { let q = g.pos[r * n]; format!("({:.0},{:.0})", 1000.0 * q.y, 1000.0 * q.z) }).collect::<Vec<_>>().join(" "));
  println!("filas al centro (y,z) {}", (0..24).map(|r| { let q = p.skin.pos[r * n]; format!("({:.0},{:.0})", 1000.0 * q.y, 1000.0 * q.z) }).collect::<Vec<_>>().join(" ")); }
