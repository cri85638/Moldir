// asoma [filtro]   Cuerpo que atraviesa la ropa: pinta la piel cubierta de verde puro y cuenta pixeles verdes en 8 vistas por postura. No guarda ninguna imagen.
use sculta_anime::{body::Figure, parts::{base, shown, Arg, Part}, toon::{draw, Shot}, paint::Image, cloth::Tailor};
use sculta_core::math::Vec3;
fn part(s: &str) -> Part { let mut w = s.split_whitespace(); let k = w.next().unwrap(); let mut word = None; let mut a = vec![]; for x in w { match x.split_once('=') { None => word = Some(x.to_string()), Some((k, v)) => a.push((k.to_string(), v.parse().map_or_else(|_| Arg::Text(v.into()), Arg::Num))) } } Part::new(k, word, a).unwrap() }
fn main() {
    let f = std::env::args().nth(1).unwrap_or_default(); let mut jobs = vec![];
    for who in ["woman", "man"] { for b in ["", "body slim", "body athletic", "body muscular", "body curvy", "body stout", "body petite"] { if who == "man" && b == "body curvy" { continue; }
        for t in ["wear tshirt|wear pants", "wear tshirt|wear shorts|wear barefoot", "wear shirt|wear skirt", "wear sweater|wear pants|wear boots", "wear hoodie|wear shorts|wear sneakers", "wear blazer|wear pants|wear sneakers", "wear sailor|wear skirt|wear loafers", "wear tunic color=#884433", "wear gown"] { let n = format!("{who}|{b}|{t}"); if n.contains(&f) { jobs.push(n); } } } }
    let jobs = std::sync::Mutex::new(jobs); let out = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop { let Some(n) = jobs.lock().unwrap().pop() else { break };
        let mut it = n.split('|'); let mut c = base(it.next().unwrap()).unwrap(); for p in it.filter(|p| !p.is_empty()) { c.apply(&part(p)).unwrap(); }
        let c = c.settled(); let fig = Figure::new(c.shape); let bones = fig.bones(); let tailor = Tailor { fig: &fig, skin: c.face.skin, bones: &bones, outfit: &c.outfit };
        let mut m = c.build(); let line = c.outfit.sleeve; if std::env::var("SIN").is_ok() { m.parts.retain(|p| p.name != "top"); }
        let i = m.parts.iter().position(|p| p.name == "body").unwrap(); let (mut own, mut hid) = (m.parts[i].mesh.clone(), m.parts[i].mesh.clone());
        // Lo que antes se quitaba es lo que no se debe ver.
        let shows = |g: &sculta_anime::mesh::Mesh, q: &[u32; 4]| q.iter().any(|i| tailor.shows_skin(g.pos[*i as usize]));
        own.quads.retain(|q| shows(&m.parts[i].mesh, q)); hid.quads.retain(|q| !shows(&m.parts[i].mesh, q)); let _ = line;
        let mut t = m.toons[m.parts[i].toon].clone(); t.image = Image::flat([0.0, 1.0, 0.0]); t.shade = [1.0; 3]; t.line = 0.0; m.toons.push(t); m.parts[i].mesh = own; m.parts.push(sculta_anime::model::Part { name: "body", mesh: hid, toon: m.toons.len() - 1 });
        let mut worst = vec![]; for pose in ["relaxed", "walk", "hips", "peace", "strong", "casual"] { let Ok(p) = shown(&m, pose, "calm", &[]) else { continue }; let [lo, hi] = p.bounds(); let mut n = 0; let mut at = String::new();
            for a in 0..6 { let around = 60.0 * f64::from(a); let tall = (hi.y - lo.y) * 1.04; let (w, h) = (330, 480); let px = draw(&p, &Shot { around, up: 0.0, at: Vec3::new(0.0, 0.5 * (hi.y + lo.y), 0.0), tall }, w, h);
                let g: Vec<usize> = px.iter().enumerate().filter(|(_, c)| f64::from(c[1]) > 1.6 * f64::from(c[0]).max(f64::from(c[2])) && f64::from(c[1]) > 0.30).map(|(i, _)| i).collect(); if g.len() > n { n = g.len(); let k = g[g.len() / 2]; at = format!("{around:.0}g x{:.2} y{:.2}", ((k % w) as f64 - 165.0) / 480.0 * tall, hi.y - (k / w) as f64 / 480.0 * tall); } }
            if n > 0 { worst.push(format!("{pose}:{n} ({at})")); } }
        out.lock().unwrap().push((n.clone(), worst)); }); });
    let mut o = out.into_inner().unwrap(); o.sort(); for (n, w) in &o { println!("{n:70} {}", if w.is_empty() { "nada".into() } else { w.join("  ") }); }
}
