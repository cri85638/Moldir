// Dedos: distancia (mm) entre cada hueso y el centro de la piel que se dobla ahi (donde manda a medias con su padre), y cuantos puntos manda. Mano de los dos cuerpos y varias medidas. Solo numeros.
use sculta_anime::{parts::{base, Arg, Part}}; use sculta_core::math::Vec3;
fn main() {
    for (who, a) in [("woman", vec![]), ("man", vec![]), ("girl", vec![]), ("boy", vec![]), ("man", vec![("hands", 1.22)]), ("woman", vec![("hands", 0.85)])] {
        let mut c = base(who).unwrap(); c.apply(&Part::new("body", None, a.iter().map(|(k, v)| (k.to_string(), Arg::Num(*v))).collect()).unwrap()).unwrap(); let m = c.mannequin(); let g = &m.parts.iter().find(|p| p.name == "body").unwrap().mesh; println!("== {who} {a:?} huesos {}", m.bones.len());
        for (i, b) in m.bones.iter().enumerate().filter(|(_, b)| b.name.starts_with("left") && ["Index", "Middle", "Ring", "Little", "Thumb", "Toe", "Hand", "Foot"].iter().any(|k| b.name.contains(k))) {
            let p = b.parent.unwrap(); let w = |s: &[(u8, f32); 4], k: usize| s.iter().filter(|e| e.0 as usize == k).map(|e| f64::from(e.1)).sum::<f64>();
            let (mut s, mut n, mut lo, mut hi) = (Vec3::ZERO, 0.0, Vec3::from_array([9.0; 3]), Vec3::from_array([-9.0; 3])); let mut own = 0;
            for (q, k) in g.pos.iter().zip(&g.skin) { let (x, y) = (w(k, i), w(k, p)); if x > 0.5 { own += 1; } if x > 0.25 && y > 0.25 { let f = x * y; s += *q * f; n += f; lo = lo.min(*q); hi = hi.max(*q); } }
            let mid = (lo + hi) * 0.5; let d = |c: Vec3| { let d = (b.at - c) * 1000.0; format!("{:5.1} {:5.1} {:5.1}", d.x, d.y, d.z) };
            println!("  {:24} manda {own:4} | hueso - centro x y z: {} | caja {} | ancho {:.0} {:.0}", b.name, if n > 0.0 { d(s / n) } else { "-".into() }, if n > 0.0 { d(mid) } else { "-".into() }, 1000.0 * (hi.y - lo.y), 1000.0 * (hi.z - lo.z)); }
    }
}
