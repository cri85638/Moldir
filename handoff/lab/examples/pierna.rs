// Cuanto sobresale la piel de la forma de la pierna que siguen calcetas y botas, en milesimas del contorno, por altura y angulo.
use sculta_anime::parts::{base, Arg, Part};
fn main() {
    for (who, w) in [("woman", ""), ("woman", "curvy"), ("woman", "stout"), ("man", ""), ("man", "muscular"), ("girl", "")] {
        let mut c = base(who).unwrap(); if !w.is_empty() { c.apply(&Part::new("body", Some(w.into()), Vec::<(String, Arg)>::new()).unwrap()).unwrap(); }
        let f = sculta_anime::body::Figure::new(c.shape); let m = c.mannequin(); let b = &m.parts.iter().find(|p| p.name == "body").unwrap().mesh;
        println!("{who} {w}   filas altura, columnas k=0..19 (0 delante-dentro, gira hacia fuera)");
        let tris: Vec<[sculta_core::math::Vec3; 3]> = b.triangles().map(|t| t.map(|i| b.pos[i as usize])).collect();
        for s in [0.10, 0.14, 0.18, 0.22, 0.25, 0.28, 0.30, 0.32, 0.33, 0.35, 0.38, 0.42, 0.48, 0.53] {
            let y = f.y(s); let ring: Vec<_> = (0..20).map(|k| f.leg(y, k as f64, 0.0)).collect();
            let (cx, cz) = (ring.iter().map(|p| p.x).sum::<f64>() / 20.0, ring.iter().map(|p| p.z).sum::<f64>() / 20.0);
            let row: Vec<String> = ring.iter().map(|p| { let (dx, dz) = (p.x - cx, p.z - cz); let l = dx.hypot(dz); let (dx, dz) = (dx / l, dz / l);
                let mut far = f64::MIN;
                for t in &tris { if t.iter().all(|p| p.y > y) || t.iter().all(|p| p.y < y) || t.iter().any(|p| p.x < -1e-6) { continue; }
                    let q: Vec<_> = (0..3).filter_map(|e| { let (a, b) = (t[e], t[(e + 1) % 3]); ((a.y - y) * (b.y - y) <= 0.0 && a.y != b.y).then(|| a + (b - a) * ((y - a.y) / (b.y - a.y))) }).collect();
                    if q.len() < 2 { continue; } let (a, b) = (q[0], q[1]); let (ex, ez) = (b.x - a.x, b.z - a.z); let det = dx * ez - dz * ex; if det.abs() < 1e-12 { continue; }
                    let (ax, az) = (a.x - cx, a.z - cz); let r = (ax * ez - az * ex) / det; let u = (ax * dz - az * dx) / det; if (-1e-6..=1.000001).contains(&u) && r > 0.0 { far = far.max(r); } }
                format!("{:4.1}", 1000.0 * (far - l) / f.girth) }).collect();
            println!("{s:.2} {}", row.join(" "));
        }
    }
}
