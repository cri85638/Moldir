// El busto propio por tallas: apice, saliente sobre las costillas y pliegue, en mm para 1,66 m. Solo numeros.
use sculta_anime::parts::{base, Arg, Part};
use sculta_core::math::Vec3;
fn main() {
    let skin = |b: f64| { let mut c = base("woman").unwrap(); c.apply(&Part::new("body", None, vec![("bust".to_string(), Arg::Num(b))]).unwrap()).unwrap(); let m = c.mannequin(); let g = m.parts.into_iter().find(|p| p.name == "body").unwrap().mesh; g.triangles().map(|t| t.map(|i| g.pos[i as usize] * 1000.0)).collect::<Vec<[Vec3; 3]>>() };
    let front = |t: &[[Vec3; 3]], x: f64, y: f64| t.iter().filter_map(|[a, b, c]| { let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y); let w = |p: &Vec3, q: &Vec3| ((q.x - p.x) * (y - p.y) - (x - p.x) * (q.y - p.y)) / area; let k = [w(b, c), w(c, a), w(a, b)]; (area.abs() > 1e-9 && k.iter().all(|k| *k >= -1e-6)).then(|| k[0] * a.z + k[1] * b.z + k[2] * c.z) }).fold(f64::MIN, f64::max);
    let flat = skin(0.0);
    for size in [0.6, 1.0, 1.4, 1.8, 2.2, 2.6, 3.0] {
        let t = skin(size); let tip = t.iter().flatten().filter(|p| p.x > 25.0 && p.x < 190.0 && p.y > 1050.0 && p.y < 1300.0).fold(Vec3::new(0.0, 0.0, f64::MIN), |a, p| if p.z > a.z { *p } else { a });
        let d: Vec<(f64, f64)> = (0..36).map(|i| 1000.0 + 10.0 * f64::from(i)).map(|y| (y, front(&t, tip.x, y) - front(&flat, tip.x, y))).collect();
        let most = d.iter().map(|p| p.1).fold(0.0, f64::max); let on: Vec<f64> = d.iter().filter(|p| p.1 > 0.12 * most).map(|p| p.0).collect(); let (lo, hi) = (on[0], on[on.len() - 1]);
        let low = t.iter().flatten().filter(|p| p.x > 20.0 && p.x < 190.0 && p.z > front(&flat, p.x, p.y) + 12.0).map(|p| p.y).fold(f64::MAX, f64::min);
        println!("talla {size:.1} | apice x {:.0} y {:.0}  sale {most:.0} | {lo:.0}..{hi:.0}  lo mas bajo {low:.0} | arriba {:.0} abajo {:.0}  {:.0}:{:.0}", tip.x, tip.y, hi - tip.y, tip.y - lo, 100.0 * (hi - tip.y) / (hi - lo), 100.0 * (tip.y - lo) / (hi - lo));
    }
}
