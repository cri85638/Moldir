// Linea media de la piel terminada, los puntos de la boca y la costura cerca del centro: (y,z) x1000. Arg: forward
use sculta_anime::{parts::{base, Arg, Part}, head::{Expression, Head, NECK}};
fn main() { for k in [0.0, 0.5, 1.0] { let mut c = base("woman").unwrap(); c.apply(&Part::new("head", Some("sleek".into()), vec![("forward".into(), Arg::Num(k))]).unwrap()).unwrap(); let c = c.settled(); let h = Head { face: &c.face, neck: [NECK; 3], tuck: 0.0 }.build(&Expression::CALM);
  let mut l: Vec<_> = h.skin.pos.iter().filter(|p| p.x.abs() < 1e-9 && p.z > -0.12 && (0.0..0.235).contains(&p.y)).map(|p| (p.y, p.z)).collect(); l.sort_by(|a, b| b.0.total_cmp(&a.0));
  println!("== {k}\n piel {}", l.iter().map(|p| format!("{:.1}:{:.1}", 1000.0 * p.0, 1000.0 * p.1)).collect::<Vec<_>>().join(" "));
  let mut l: Vec<_> = h.mouth.pos.iter().zip(&h.mouth.uv).filter(|(p, _)| p.x.abs() < 1e-3).map(|(p, u)| (p.y, p.z, u[0] > 0.99, u[0] < 0.01)).collect(); l.sort_by(|a, b| b.0.total_cmp(&a.0));
  println!(" boca {}", l.iter().map(|p| format!("{:.1}:{:.1}{}", 1000.0 * p.0, 1000.0 * p.1, if p.2 { "s" } else if p.3 { "d" } else { "" })).collect::<Vec<_>>().join(" ")); } }
