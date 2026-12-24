// Pixeles de tinta en el costado de la playera, quitando piezas. Personaje vestido; solo numeros.
use sculta_anime::{parts::{base, shown, Part}, toon::{draw, Shot}, body::Figure};
use sculta_core::math::Vec3;
fn main() { let mut c = base("man").unwrap(); for w in ["tshirt", "pants"] { c.apply(&Part::new("wear", Some(w.into()), vec![]).unwrap()).unwrap(); } let f = Figure::new(c.settled().shape); let m0 = c.build();
    for (n, off, noline) in [("todo", "", ""), ("sin cuerpo", "body", ""), ("cuerpo sin linea", "", "body"), ("playera sin linea", "", "top")] { let mut m = m0.clone(); m.parts.retain(|p| p.name != off); for p in 0..m.parts.len() { if m.parts[p].name == noline { let t = m.parts[p].toon; let mut k = m.toons[t].clone(); k.line = 0.0; m.toons.push(k); m.parts[p].toon = m.toons.len() - 1; } }
        let p = shown(&m, "relaxed", "calm", &[]).unwrap(); let (w, h) = (500, 500); let px = draw(&p, &Shot { around: 0.0, up: 0.0, at: Vec3::new(0.0, f.y(0.79), 0.0), tall: 0.20 }, w, h);
        let d: Vec<(i32, i32)> = px.iter().enumerate().filter(|(_, c)| f64::from(c[0]) + f64::from(c[1]) + f64::from(c[2]) < 1.2).map(|(i, _)| (((i % w) as f64 * 0.4 - 100.0) as i32, ((i / w) as f64 * 0.4) as i32)).collect(); println!("{n}: {} {:?}", d.len(), d.iter().step_by(40).take(8).collect::<Vec<_>>()); } }
