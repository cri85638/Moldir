// Forma del busto por tallas: relleno (0.50 cono, 0.67 parabola, 0.79 media esfera) y ancho a media altura (0.50 cono, 0.87 esfera), en corte vertical y horizontal. Solo numeros, mm.
use sculta_anime::parts::{base, Arg, Part};
use sculta_core::math::Vec3;
pub fn full(d: &[f64], step: f64) -> (f64, f64, f64, f64) { let h = d.iter().fold(0.0f64, |a, b| a.max(*b)); let w = |k: f64| d.iter().filter(|x| **x > k * h).count() as f64 * step; let b = w(0.08); (h, b, d.iter().map(|x| x.max(0.0)).sum::<f64>() * step / (h * b), w(0.5) / b) }
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let skin = |b: f64| { let mut c = base("woman").unwrap(); c.apply(&Part::new("body", None, vec![("bust".to_string(), Arg::Num(b))]).unwrap()).unwrap(); let (m, name) = if args.is_empty() { (c.mannequin(), "body") } else { c.apply(&Part::new("wear", Some(args[0].clone()), vec![]).unwrap()).unwrap(); (c.build(), "top") }; let g = m.parts.into_iter().find(|p| p.name == name).unwrap().mesh; g.triangles().map(|t| t.map(|i| g.pos[i as usize] * 1000.0)).filter(|t| t.iter().all(|p| p.y > 1050.0 && p.y < 1420.0)).collect::<Vec<[Vec3; 3]>>() };
    let front = |t: &[[Vec3; 3]], x: f64, y: f64| t.iter().filter_map(|[a, b, c]| { let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y); let w = |p: &Vec3, q: &Vec3| ((q.x - p.x) * (y - p.y) - (x - p.x) * (q.y - p.y)) / area; let k = [w(b, c), w(c, a), w(a, b)]; (area.abs() > 1e-9 && k.iter().all(|k| *k >= -1e-6)).then(|| k[0] * a.z + k[1] * b.z + k[2] * c.z) }).fold(-60.0, f64::max);
    let flat = skin(0.0);
    for size in [0.6, 1.0, 1.5, 2.0, 2.5, 3.0] {
        let t = skin(size); let mut tip = (0.0, 0.0, 0.0);
        for i in 0..20 { for j in 0..30 { let (x, y) = (25.0 + 5.0 * f64::from(i), 1150.0 + 5.0 * f64::from(j)); let d = front(&t, x, y); if d > tip.2 { tip = (x, y, d); } } }
        let ver: Vec<f64> = (0..64).map(|i| 1080.0 + 5.0 * f64::from(i)).map(|y| front(&t, tip.0, y) - front(&flat, tip.0, y)).collect();
        let hor: Vec<f64> = (0..27).map(|i| 1.0 + 5.0 * f64::from(i)).map(|x| front(&t, x, tip.1).max(35.0) - front(&flat, x, tip.1).max(35.0)).collect();
        let (v, h) = (full(&ver, 5.0), full(&hor, 5.0)); let on: Vec<usize> = (0..64).filter(|i| ver[*i] > 0.08 * v.0).collect();
        println!("talla {size:.1} apice {:.0},{:.0} sale {:.0} | vertical {:.0}..{:.0} base {:.0} relleno {:.2} medio {:.2} | horizontal base {:.0} relleno {:.2} medio {:.2}", tip.0, tip.1, v.0, 1080 + 5 * on[0], 1080 + 5 * on[on.len() - 1], v.1, v.2, v.3, h.1, h.2, h.3);
        println!("     v {}", ver.iter().step_by(3).map(|d| format!("{d:.0}")).collect::<Vec<_>>().join(" ")); println!("     h {}", hor.iter().step_by(2).map(|d| format!("{d:.0}")).collect::<Vec<_>>().join(" "));
    }
}
