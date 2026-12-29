// vivofoto: como foto, pero con la tela en vivo del editor (sim/live.rs) después de 90 instantes; POSE en pose=
// foto salida ancho "vista" "figura | partes" ...   cada figura es una columna; vista: full|bust|face|hand|knee|hip|back con angulo, "full:30"; las partes photo x=... valen
use sculta_anime::parts::{base, standing, Stand, Arg, Part};
use sculta_anime::toon::{draw_in, Shot};
use sculta_core::math::Vec3;
fn part(call: &str) -> Part {
    let mut w = call.split_whitespace(); let name = w.next().unwrap();
    let (k, word): (Vec<&str>, Vec<&str>) = w.partition(|w| w.contains('='));
    let args = k.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| (k.to_string(), match v { "true" => Arg::Flag(true), "false" => Arg::Flag(false), t if t.contains(',') => { let p: Vec<f64> = t.split(',').map(|c| c.parse().unwrap()).collect(); Arg::Points(vec![[p[0], p[1], p.get(2).copied().unwrap_or(0.0)]]) } t => t.parse().map_or_else(|_| Arg::Text(if k == "kind" || k == "pattern" { t.into() } else { t.replace('_', " ").into() }), Arg::Num) })).collect();
    Part::new(name, word.first().map(|w| w.to_string()), args).unwrap_or_else(|e| panic!("{call}: {e}"))
}
fn v3(x: f64, y: f64, z: f64) -> Vec3 { Vec3::new(x, y, z) }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let size: usize = a[2].parse().unwrap(); let views: Vec<&str> = a[3].split(',').collect();
    let cast = std::fs::read_to_string("cast.txt").unwrap();
    let cols: Vec<Vec<(Vec<[u8; 4]>, usize, usize)>> = std::thread::scope(|s| { let hs: Vec<_> = a[4..].iter().map(|l| { let (views, cast) = (&views, &cast); s.spawn(move || {
        let t = std::time::Instant::now();
        let mut it = l.split('|').map(str::trim); let first = it.next().unwrap(); let mut w = first.split_whitespace(); let who = w.next().unwrap(); let mut opt: Vec<(String, String)> = w.filter_map(|h| h.split_once('=').map(|(a, b)| (a.into(), b.into()))).collect();
        let mut calls: Vec<String> = Vec::new(); let mut sex = who.to_string();
        if let Some(line) = cast.lines().find(|l| l.split_whitespace().next() == Some(who)) { let mut i2 = line.split('|').map(str::trim); let mut h = i2.next().unwrap().split_whitespace(); h.next(); sex = h.next().unwrap().into(); for o in h { if let Some((a, b)) = o.split_once('=') { if !opt.iter().any(|x| x.0 == a) { opt.push((a.into(), b.into())); } } } calls.extend(i2.map(String::from)); }
        calls.extend(it.map(String::from));
        let mut c = base(&sex).unwrap(); for p in &calls { c.apply(&part(p)).unwrap_or_else(|e| panic!("{p}: {e}")); }
        assert!(calls.iter().all(|p| !p.contains("no_top") && !p.contains("no_bottom")), "siempre vestidos");
        let m = c.build(); let built = t.elapsed().as_secs_f64(); let falta = c.uncovered(&m); assert!(falta.is_empty(), "NO CUBRE: {falta:?} en {l}: no se dibuja nada");
        let get = |k: &str, d: &str| opt.iter().find(|o| o.0 == k).map_or(d.to_string(), |o| o.1.clone());
        let (mut p, _stand) = standing(&m, &Stand { pose: &get("pose", "relaxed"), face: &get("face", "calm"), grips: &[], hands: [&get("hands", ""), &get("hands", "")], look: [0.0, 0.0], joints: &c.joints, taken: &c.grips }).unwrap();
        { let pose = sculta_anime::pose::named(&get("pose", "relaxed")).unwrap(); let bones = sculta_anime::sim::live::bones(&m, &pose); let mut v = sculta_anime::sim::live::Live::new(&m, &c.wall(), &c.feels()).unwrap(); let mut o = Vec::new(); let n: usize = get("pasos", "90").parse().unwrap(); for _ in 0..n { o = v.step(&bones, 1.0 / 60.0, [0.0; 3], -1.0); }
          let mut m2 = m.clone(); let mut i = 0; for (part, n) in v.pieces() { for k in 0..n { m2.parts[part].mesh.pos[k] = Vec3::new(o[i + 3 * k] as f64, o[i + 3 * k + 1] as f64, o[i + 3 * k + 2] as f64); } i += 6 * n; m2.parts[part].mesh.smooth_normals(); }
          p = standing(&m2, &Stand { pose: &get("pose", "relaxed"), face: "calm", grips: &[], hands: ["", ""], look: [0.0, 0.0], joints: &c.joints, taken: &c.grips }).unwrap().0; }
        let hb = p.bones.iter().find(|b| b.name == "head").unwrap().at; let hh = c.shape.height / c.shape.heads; let [lo, hi] = p.bounds(); let at = |n: &str| p.bones.iter().find(|b| b.name == n).unwrap().at;
        if let Ok(e) = std::env::var("MIRA") { let q: Vec<f64> = e.split(',').map(|c| c.parse().unwrap()).collect(); let mid = at("hips") - Vec3::Y * (0.4 * hh); let k = 2.8 * hh / size as f64; let back = q[2]; let (x, y) = (back * (q[0] - size as f64 * 0.5) * k, mid.y - (q[1] - size as f64 * 0.5) * k);
            // MIRA=px,py,1|-1 : qué piezas tienen caras ahí en la vista hip:0 (1) o hip:180 (-1), de fuera adentro
            let mut all: Vec<(f64, String)> = Vec::new(); for part in &p.parts { for t in part.mesh.triangles() { let c = t.map(|i| part.mesh.pos[i as usize]); let (u, w) = (c[1] - c[0], c[2] - c[0]); let d = u.x * w.y - u.y * w.x; if d.abs() < 1e-14 { continue } let (a, b) = (x - c[0].x, y - c[0].y); let (s, r) = ((a * w.y - b * w.x) / d, (u.x * b - u.y * a) / d); if s >= 0.0 && r >= 0.0 && s + r <= 1.0 { let z = c[0].z + s * u.z + r * w.z; all.push((-back * z, format!("{} z {:.4} caras {:?}", part.name, z, t))) } } }
            all.sort_by(|a, b| a.0.total_cmp(&b.0)); eprintln!("en x {x:.4} y {y:.4}:"); for l in all.iter().take(7) { eprintln!("  {}", l.1) } }
        let mut out = Vec::new(); let t = std::time::Instant::now();
        for v in views.iter() { let (kind, ang) = v.split_once(':').unwrap_or((v, "0")); let (around, up) = ang.split_once('^').unwrap_or((ang, "0")); let (around, up): (f64, f64) = (around.parse().unwrap(), up.parse().unwrap());
            let (mid, tall, w) = match kind { "full" => (Vec3::new(0.0, 0.5 * (lo.y + hi.y), hb.z), (hi.y - lo.y) * 1.08, size * 5 / 8), "bust" => (hb + Vec3::Y * (-0.55 * hh), 3.1 * hh, size), "face" => (hb + Vec3::Y * (0.33 * hh), 1.62 * hh, size), "hand" => (at("leftMiddleProximal"), 1.0 * hh, size), "knee" => (at("leftLowerLeg"), 2.2 * hh, size), "pies" => (v3((at("leftFoot").x + at("rightFoot").x) * 0.5, at("leftFoot").y - 0.18 * hh, at("leftFoot").z + 0.2 * hh), 1.45 * hh, size), "hip" => (at("hips") - Vec3::Y * (0.4 * hh), 2.8 * hh, size), "legs" => (at("hips") - Vec3::Y * (1.6 * hh), 4.2 * hh, size), "cuello" => (hb - Vec3::Y * (0.35 * hh), 1.1 * hh, size), "falda" => (at("hips") - Vec3::Y * (0.75 * hh), 1.9 * hh, size), "ear" => (hb + Vec3::new(0.0, 0.3 * hh, 0.0), 0.8 * hh, size), "arm" => (at("leftUpperArm") - Vec3::Y * (0.4 * hh), 1.6 * hh, size), _ => panic!("{kind}") };
            let px = draw_in(&p, &c.photo, &Shot { around, up, at: mid, tall }, w, size); out.push((px.iter().map(|(c, a)| { let b = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8; [b(c[0]), b(c[1]), b(c[2]), b(*a)] }).collect(), w, size)); }
        eprintln!("{who}: malla {built:.2}s, {} vistas {:.2}s", views.len(), t.elapsed().as_secs_f64()); out }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
    // una fila por vista, una columna por figura
    let ws: Vec<usize> = (0..views.len()).map(|v| cols.iter().map(|c| c[v].1 + 6).sum()).collect(); let w = *ws.iter().max().unwrap(); let h = views.len() * (size + 6);
    let mut px = vec![[255u8; 4]; w * h];
    for (v, _) in views.iter().enumerate() { let mut x = 0; for c in &cols { let (p, cw, ch) = &c[v]; for y in 0..*ch { for i in 0..*cw { let q = p[y * cw + i]; if q[3] > 0 || true { px[(v * (size + 6) + y) * w + x + i] = q; } } } x += cw + 6; } }
    std::fs::write(&a[1], sculta_anime::paint::Image::from_rgba(w, h, px).png()).unwrap();
}
