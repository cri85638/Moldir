// telas "base | partes ; ..."  : puntos, triángulos y largo de arista de cada pieza
use sculta_anime::parts::{base, Arg, Part};
fn part(call: &str) -> Part {
    let mut w = call.split_whitespace(); let name = w.next().unwrap();
    let (k, word): (Vec<&str>, Vec<&str>) = w.partition(|w| w.contains('='));
    let args = k.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| (k.to_string(), match v { "true" => Arg::Flag(true), t => t.parse().map_or_else(|_| Arg::Text(t.into()), Arg::Num) })).collect();
    Part::new(name, word.first().map(|w| w.to_string()), args).unwrap_or_else(|e| panic!("{call}: {e}"))
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    for l in a[1].split(';') {
        let mut it = l.split('|').map(str::trim); let mut c = base(it.next().unwrap()).unwrap(); for p in it { c.apply(&part(p)).unwrap(); }
        let t = std::time::Instant::now(); let m = c.build(); println!("== {l}  {:.2}s", t.elapsed().as_secs_f64());
        for p in &m.parts { let mut e: Vec<f64> = p.mesh.triangles().flat_map(|t| [(t[0], t[1]), (t[1], t[2])]).map(|(a, b)| (p.mesh.pos[a as usize] - p.mesh.pos[b as usize]).len() * 1000.0).collect(); e.sort_by(f64::total_cmp); if e.is_empty() { continue; } let q = |k: f64| e[(k * (e.len() - 1) as f64) as usize];
            println!("{:12} puntos {:6} tri {:6} arista p10 {:5.1} p50 {:5.1} p90 {:5.1} mm  imagen {}x{} doble {}", p.name, p.mesh.pos.len(), p.mesh.triangles().count(), q(0.1), q(0.5), q(0.9), m.toons[p.toon].image.w, m.toons[p.toon].image.h, m.toons[p.toon].double_sided); }
    }
}
