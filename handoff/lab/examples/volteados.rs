// Triangulos del torso que quedan del reves en la imagen (se pisan con otros). Solo numeros.
use sculta_anime::{body::{spot, Figure, Spot}, parts::base};
fn main() { for who in ["woman", "man"] { let c = base(who).unwrap(); let f = Figure::new(c.shape); let b = f.bones(); let ring: Vec<_> = (0..12).map(|i| { let a = std::f64::consts::PI * f64::from(i) / 11.0; let p = sculta_core::math::Vec3::new(0.05 * a.sin(), f.chin - 0.02, -0.03 + 0.05 * a.cos()); [p, sculta_core::math::Vec3::new(0.0, 0.01, 0.0)] }).collect();
    let (_, p) = f.skin(&b, true, &ring, |_| true); let mut n = std::collections::BTreeMap::new(); let mut l = Vec::new();
    for t in &p { let mid = [0, 1].map(|k| t.uv.iter().map(|c| f64::from(c[k])).sum::<f64>() / 3.0); let z = match spot(mid[0], mid[1]) { Spot::Torso(..) => 0, Spot::Leg(..) => 1, Spot::Arm(..) => 2, Spot::End => 3 + usize::from(mid[0] < 0.73) };
        let q = t.uv.map(|c| [f64::from(c[0]) * 2048.0, f64::from(c[1]) * 1024.0]); let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]); let e = n.entry(z).or_insert([0, 0]); e[usize::from(area > 0.0)] += 1; if z == 0 { l.push((area, t.at, t.uv)); } }
    println!("{who} {n:?}"); let sign = if n[&0][1] > n[&0][0] { 1.0 } else { -1.0 };
    l.retain(|x| x.0 * sign < -2.0); l.sort_by(|a, b| a.1[0].y.total_cmp(&b.1[0].y)); for (a, at, uv) in l { println!("  area {a:7.0}  {}  uv {}", at.map(|p| format!("({:.3},{:.3},{:.3})", p.x, p.y, p.z)).join(" "), uv.map(|c| format!("{:.2},{:.2}", c[0], c[1])).join(" ")); } } }
