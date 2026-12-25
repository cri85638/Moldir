// lab cast.txt outdir view...   view: face|bald|body|full + angles, e.g. bald:0,45,90  full:0,45
use sculta_anime::parts::{base, keep, Arg, Part};
use sculta_anime::toon::{draw, Shot};
use sculta_core::math::Vec3;
fn part(call: &str) -> Part {
    let mut w = call.split_whitespace(); let name = w.next().unwrap();
    let (k, word): (Vec<&str>, Vec<&str>) = w.partition(|w| w.contains('='));
    let args = k.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| (k.to_string(), match v { "true" => Arg::Flag(true), t => t.parse().map_or_else(|_| Arg::Text(t.into()), Arg::Num) })).collect();
    Part::new(name, word.first().map(|w| w.to_string()), args).unwrap_or_else(|e| panic!("{call}: {e}"))
}
fn main() {
    if std::env::var("GRID").is_ok() {
        // Our head as a grid of points for fithead.py: row, column, position. Plain face, plain neck.
        let f = sculta_anime::head::Face::default();
        let h = sculta_anime::head::Head { face: &f, neck: [sculta_anime::head::NECK; 3], tuck: 0.0 };
        for j in 0..=38 { let r = 0.5 * j as f64; for (i, a) in sculta_anime::head::Head::columns().iter().take(23).enumerate() { let p = h.at(*a, r); println!("{j} {i} {:.6} {:.6} {:.6}", p.x, p.y, p.z); } }
        return;
    }
    let a: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&a[1]).unwrap(); let out = a[2].clone(); std::fs::create_dir_all(&out).unwrap();
    let only: Option<Vec<String>> = std::env::var("ONLY").ok().map(|o| o.split(',').map(String::from).collect());
    let size: usize = std::env::var("SIZE").ok().and_then(|s| s.parse().ok()).unwrap_or(420);
    std::thread::scope(|s| for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let (out, views) = (out.clone(), &a[3..]); let only = &only;
        s.spawn(move || {
            let mut it = line.split('|').map(str::trim); let mut head = it.next().unwrap().split_whitespace();
            let (name, who) = (head.next().unwrap(), head.next().unwrap());
            if only.as_ref().is_some_and(|o| !o.iter().any(|o| o == name)) { return; }
            let opt: Vec<(&str, &str)> = head.filter_map(|h| h.split_once('=')).collect();
            let get = |k: &str, d: &'static str| opt.iter().find(|o| o.0 == k).map_or(d.to_string(), |o| o.1.to_string());
            let mut c = base(who).unwrap(); c.name = name.into();
            for p in it { c.apply(&part(p)).unwrap_or_else(|e| panic!("{p}: {e}")); }
            let only_head = views.iter().all(|v| ["ojo:", "lado:", "bald:"].iter().any(|k| v.starts_with(k)));
            let m = if only_head { let fig = sculta_anime::body::Figure::new(c.shape); let mut m = sculta_anime::model::Model { name: name.into(), bones: fig.bones(), ..Default::default() }; let ink = sculta_anime::paint::mix3(sculta_anime::paint::times(c.face.skin, 0.36), [0.36, 0.12, 0.14], 0.5); c.head(&mut m, &fig, 0.0042 * fig.head.min(0.30), ink); m } else { c.build() }; if std::env::var("VRM").is_ok() { std::fs::write(format!("{out}/{name}.vrm"), sculta_anime::vrm::write(&m)).unwrap(); }
            if std::env::var("CALVA").is_ok() {
                let mut b = c.build(); b.parts.retain(|p| p.name != "hair"); b.springs.clear();
                std::fs::write(format!("{out}/{name}.vrm"), sculta_anime::vrm::write(&b)).unwrap();
                let f = sculta_anime::body::Figure::new(c.shape); let o = f.head_at(Vec3::ZERO); let x = f.head_at(Vec3::new(1.0, 0.0, 0.0));
                std::fs::write(format!("{out}/{name}.json"), format!("{{\"o\":[{},{},{}],\"h\":{}}}", o.x, o.y, o.z, x.x - o.x)).unwrap();
            }
            let man = if std::env::var("MAN").is_ok() || std::env::var("OBJ").is_ok() || views.iter().any(|v| v.starts_with("body")) { c.mannequin() } else { Default::default() };
            if std::env::var("MANVRM").is_ok() { std::fs::write(format!("{out}/{name}_man.vrm"), sculta_anime::vrm::write(&man)).unwrap(); }
            if std::env::var("OBJ").is_ok() {
                // The bare body for anat.py: vertices, faces, and the joints as comments.
                let g = &man.parts[0].mesh; let mut o = String::new();
                for b in &man.bones { o += &format!("#j {} {:.5} {:.5} {:.5}\n", b.name, b.at.x, b.at.y, b.at.z); }
                o += &format!("#height {}\n#chin {}\n", c.shape.height, c.shape.height - c.shape.height / c.shape.heads);
                for p in &g.pos { o += &format!("v {:.6} {:.6} {:.6}\n", p.x, p.y, p.z); }
                for t in g.triangles() { o += &format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1); }
                std::fs::write(format!("{out}/{name}.obj"), o).unwrap();
            }
            for v in views {
                let (kind, angles) = v.split_once(':').unwrap();
                let src = if kind == "body" || (std::env::var("MAN").is_ok() && kind != "full") { &man } else { &m };
                let to: Vec<f64> = get("look", "0,0").split(',').map(|v| v.parse().unwrap()).collect();
                let mut p = sculta_anime::parts::handed(src, &get("pose", if only_head { "t" } else { "relaxed" }), &get("face", "calm"), &[], [&get("hands", ""), &get("hands", "")], [to[0], to[1]]).unwrap();
                if matches!(kind, "bald" | "ojo" | "lado") { keep(&mut p, "bald").unwrap(); }
                let hb = p.bones.iter().find(|b| b.name == "head").unwrap().at; let head_h = c.shape.height / c.shape.heads;
                let [lo, hi] = p.bounds();
                if std::env::var("TALL").is_ok() { std::fs::write(format!("{out}/{name}.tall"), format!("{} {}", hi.y - lo.y, c.shape.height)).unwrap(); }
                for ang in angles.split(',') {
                    let (ang, up) = ang.split_once('^').map_or((ang, "0"), |x| x);
                    let (around, up): (f64, f64) = (ang.parse().unwrap(), up.parse().unwrap());
                    let (shot, w, h) = if matches!(kind, "body" | "full") { if std::env::var("FIJO").is_ok() { (Shot { around, up, at: Vec3::new(0.0, lo.y + 0.98, hb.z), tall: 2.06 }, size * 10 / 14, size * 2 * 10 / 12) } else { (Shot { around, up, at: Vec3::new(0.0, 0.5 * (lo.y + hi.y), hb.z), tall: (hi.y - lo.y) * 1.05 }, size * 10 / 16, size * 2 * 10 / 12) } }
                        else if kind == "cara" { (Shot { around, up, at: hb + Vec3::new(0.0, 0.36 * head_h, 0.10 * head_h), tall: 1.02 * head_h }, size, size) }
                        else if kind == "bust" { (Shot { around, up, at: hb + Vec3::Y * (-0.55 * head_h), tall: 3.1 * head_h }, size, size) }
                        else if kind == "hand" { let h = p.bones.iter().find(|b| b.name == "leftMiddleProximal").unwrap().at; (Shot { around, up, at: h, tall: 1.0 * head_h }, size, size) }
                        else if kind == "foot" { let h = p.bones.iter().find(|b| b.name == "leftFoot").unwrap().at; (Shot { around, up, at: h + Vec3::new(0.0, -0.02, 0.05), tall: 1.3 * head_h }, size, size) }
                        else if kind == "knee" { let h = p.bones.iter().find(|b| b.name == "leftLowerLeg").unwrap().at; (Shot { around, up, at: Vec3::new(0.0, h.y, h.z), tall: 2.2 * head_h }, size, size) }
                        else if kind == "hip" { let h = p.bones.iter().find(|b| b.name == "hips").unwrap().at; (Shot { around, up, at: h - Vec3::Y * (0.4 * head_h), tall: 2.4 * head_h }, size, size) }
                        else if kind == "arm" { let h = p.bones.iter().find(|b| b.name == "leftUpperArm").unwrap().at; (Shot { around, up, at: h - Vec3::Y * (0.25 * head_h), tall: 1.3 * head_h }, size, size) }
                        else if kind == "lado" { (Shot { around, up, at: hb + Vec3::new(0.155 * head_h, 0.27 * head_h, 0.40 * head_h), tall: 0.34 * head_h }, size, size) }
                        else if matches!(kind, "eye" | "ojo") { (Shot { around, up, at: hb + Vec3::Y * (0.27 * head_h), tall: 0.68 * head_h }, size, size) }
                        else { (Shot { around, up, at: hb + Vec3::Y * (0.33 * head_h), tall: 1.62 * head_h }, size, size) };
                    let px = draw(&p, &shot, w, h);
                    std::fs::write(format!("{out}/{name}_{kind}_{around}_{up}.png"), sculta_anime::paint::Image::from_pixels(w, h, &px).png()).unwrap();
                }
            }
        });
    });
}
