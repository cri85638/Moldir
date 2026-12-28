// quien: dónde están los puntos bajos del cuello de la camisa bajo el abrigo. Solo números.
use sculta_anime::{body::Figure, parts::{base, Part}};
fn main() { for who in ["man", "boy"] { let mut c = base(who).unwrap(); for p in ["shirt", "coat", "pants"] { c.apply(&Part::new("wear", Some(p.into()), vec![]).unwrap()).unwrap(); } let m = c.build(); let f = Figure::new(c.shape); let g = &m.parts.iter().find(|p| p.name == "collar").unwrap().mesh;
  let mut used: Vec<u32> = g.quads.iter().flatten().copied().collect(); used.sort_unstable(); used.dedup(); let mut v: Vec<(f64, f64)> = used.iter().map(|i| g.pos[*i as usize]).filter(|p| p.x > 0.0 && p.z > 0.0).map(|p| (f.share(p.y), p.x / f.g(1.0))).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); v.dedup_by(|a, b| (a.0 - b.0).abs() < 0.0008 && (a.1 - b.1).abs() < 0.002);
  println!("{who}: {}", v.iter().take(26).map(|p| format!("({:.3} {:.3})", p.0, p.1)).collect::<Vec<_>>().join(" ")); } }
