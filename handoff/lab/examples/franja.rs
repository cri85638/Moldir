// Que piezas y que uv hay en una zona por detras: numeros
use sculta_anime::{body::Figure, parts::{base, Arg, Part}};
fn main() { let mut c = base("woman").unwrap(); c.apply(&Part::new("body", None, vec![("bust".into(), Arg::Num(2.3))]).unwrap()).unwrap(); for w in ["sweater", "pants"] { c.apply(&Part::new("wear", Some(w.into()), vec![]).unwrap()).unwrap(); }
    let f = Figure::new(c.settled().shape); let m = c.build();
    for p in &m.parts { let g = &p.mesh; let mut n = 0; for q in &g.quads { let c = q.iter().map(|i| g.pos[*i as usize]).fold(sculta_core::math::Vec3::ZERO, |a, b| a + b) * 0.25; let s = f.share(c.y); if (0.668..0.695).contains(&s) && c.z < -0.02 && c.x > 0.03 && c.x < 0.14 { n += 1; if p.name == "top" { println!("x{:.3} z{:.3} s{:.3} uv {:?}", c.x, c.z, s, q.map(|i| { let u = g.uv[i as usize]; [(u[0] * 1000.0) as i32, (u[1] * 1000.0) as i32] })); } } } if n > 0 { println!("== {} {n}", p.name); } } }
