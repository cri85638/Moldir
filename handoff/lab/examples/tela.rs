// tela: la textura de un traje, y su malla extendida en el plano (sin cuerpo)
use sculta_anime::parts::{base, Arg, Part};
fn main() { let a: Vec<String> = std::env::args().collect(); let mut c = base("woman").unwrap(); c.apply(&Part::new("wear", Some(a[2].clone().into()), vec![("kind".into(), Arg::Text(a[1].clone().into()))]).unwrap()).unwrap(); let m = c.build();
 let p = m.parts.iter().find(|p| p.name.starts_with("swim")).unwrap(); std::fs::write(&a[3], m.toons[p.toon].image.png()).unwrap(); 
 let mut bad = 0; let mut n = 0; for t in p.mesh.triangles() { let q = t.map(|i| p.mesh.uv[i as usize]); let ar = (q[1][0]-q[0][0])*(q[2][1]-q[0][1])-(q[1][1]-q[0][1])*(q[2][0]-q[0][0]); n += 1; if ar > 0.0 { bad += 1 } } println!("caras {n} giradas {bad}"); }
