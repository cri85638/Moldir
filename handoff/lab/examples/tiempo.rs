// Cuanto tarda cada personaje y cuanto pesa. Solo numeros.
use sculta_anime::parts::{base, Arg, Part};
fn main() { for who in ["woman", "man", "girl"] { for k in 0..3 { let mut c = base(who).unwrap(); if k == 1 { c.apply(&Part::new("wear", Some("barefoot".into()), vec![]).unwrap()).unwrap(); } if k == 2 { c.apply(&Part::new("body", None, vec![("waist".into(), Arg::Num(1.1))]).unwrap()).unwrap(); }
    let t = std::time::Instant::now(); let m = c.build(); let a = t.elapsed(); let t = std::time::Instant::now(); let v = Some(sculta_anime::vrm::write(&m)); let b = t.elapsed(); println!("{who} {k}: construir {a:?} vrm {b:?} {} kB, cuerpo {} caras", v.map(|v| v.len() / 1000).unwrap_or(0), m.parts.iter().find(|p| p.name == "body").unwrap().mesh.quads.len()); } } }
