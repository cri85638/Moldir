// mapas salida.png pieza[,pieza] "figura | partes" : color, normales, altura y oclusion de cada pieza; VRM=archivo guarda el .vrm con ellos
use sculta_anime::{avatar::{Design, Figure, Look}, parts::{base, Arg, Part}};
fn part(call: &str) -> Part { let mut w = call.split_whitespace(); let name = w.next().unwrap(); let (k, word): (Vec<&str>, Vec<&str>) = w.partition(|w| w.contains('=')); Part::new(name, word.first().map(|w| w.to_string()), k.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| (k.to_string(), match v { "true" => Arg::Flag(true), "false" => Arg::Flag(false), v => v.parse().map_or_else(|_| Arg::Text(v.into()), Arg::Num) })).collect()).unwrap() }
fn names_ok(n: &str) -> bool { matches!(n, "top" | "trousers" | "skirt" | "body") }
fn main() { let a: Vec<String> = std::env::args().collect(); let mut it = a[3].split('|').map(str::trim); let mut c = base(it.next().unwrap()).unwrap(); for p in it { c.apply(&part(p)).unwrap(); }
    let f = Figure::new(Design { character: c, props: vec![], pose: "relaxed".into(), face: "calm".into(), look: [0.0; 2], hands: Default::default() }, &Look { show: "all", at: sculta_core::math::Vec3::ZERO, turn: 0.0 }).unwrap();
    let t = std::time::Instant::now(); let maps = f.maps(); println!("mapas {:.2}s", t.elapsed().as_secs_f64());
    { let o = sculta_anime::maps::open(f.rest()); for (k, p) in f.rest().parts.iter().enumerate() { if !names_ok(p.name) { continue; } let v = &o[k]; let n: f64 = p.mesh.nrm.iter().zip(&p.mesh.pos).map(|(n, q)| n.x * (q.x - if p.name == "trousers" { q.x.signum() * 0.09 } else { 0.0 }) + n.z * q.z).sum::<f64>(); println!("  {} abierto media {:.2} normales hacia fuera {}", p.name, v.iter().sum::<f32>() / v.len() as f32, n > 0.0); } }
    let names: Vec<&str> = a[2].split(',').collect(); let n = 640; let mut px = vec![[255u8; 4]; 4 * n * names.len() * n];
    for (r, name) in names.iter().enumerate() { let m = f.rest(); let p = m.parts.iter().find(|p| p.name == *name).unwrap(); let k = maps[p.toon].as_ref().unwrap(); println!("{name}: altura total {:.1} mm, imagen {}x{}", k.deep * 1000.0, k.normal.w, k.normal.h);
        for (c, i) in [&m.toons[p.toon].image, &k.normal, &k.height, &k.occlusion].into_iter().enumerate() { for y in 0..n { for x in 0..n { px[(r * n + y) * 4 * n + c * n + x] = i.at((x as f64 + 0.5) / n as f64, 1.0 - (y as f64 + 0.5) / n as f64); } } } }
    std::fs::write(&a[1], sculta_anime::paint::Image::from_rgba(4 * n, n * names.len(), px).png()).unwrap();
    if let Ok(v) = std::env::var("VRM") { use sculta_core::scene::Avatar; let b = f.file(); println!("vrm {:.1} MB", b.len() as f64 / 1e6); std::fs::write(v, b).unwrap(); }
}
