// picos: numeros, sin imagen. En el frente del tronco de la prenda "top": cuanto se quiebra la malla (grados entre caras vecinas), en reposo y tras la fisica
use sculta_anime::parts::{base, standing, Arg, Part, Stand};
fn part(call: &str) -> Part {
    let mut w = call.split_whitespace(); let name = w.next().unwrap(); let (k, word): (Vec<&str>, Vec<&str>) = w.partition(|w| w.contains('='));
    Part::new(name, word.first().map(|w| w.to_string()), k.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| (k.to_string(), v.parse().map_or_else(|_| Arg::Text(v.into()), Arg::Num))).collect()).unwrap()
}
fn bend(g: &sculta_anime::mesh::Mesh, neck: f64, hip: f64, sx: f64) -> Vec<(f64, [f64; 3])> {
    use std::collections::HashMap; let key = |i: u32| { let p = g.pos[i as usize]; [(p.x * 2e4).round() as i64, (p.y * 2e4).round() as i64, (p.z * 2e4).round() as i64] };
    let mut e: HashMap<_, Vec<(usize, [u32; 3])>> = HashMap::new(); for (n, t) in g.triangles().enumerate() { for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] { let (a, b) = (key(a), key(b)); e.entry((a.min(b), a.max(b))).or_default().push((n, t)); } }
    let nrm = |t: [u32; 3]| { let p = t.map(|i| g.pos[i as usize]); (p[1] - p[0]).cross(p[2] - p[0]) };
    let mut out = Vec::new(); for l in e.values().filter(|l| l.len() == 2) { let (a, b) = (nrm(l[0].1), nrm(l[1].1)); if a.len() < 1e-9 || b.len() < 1e-9 { continue; } let p = g.pos[l[0].1[0] as usize]; if a.normalized().z < 0.3 || p.x.abs() > 0.75 * sx || p.y > neck - 0.09 || p.y < hip + 0.16 { continue; } out.push((a.normalized().dot(b.normalized()).clamp(-1.0, 1.0).acos().to_degrees(), [p.x, p.y - hip, p.z])); }
    out.sort_by(|a, b| b.0.total_cmp(&a.0)); out
}
fn main() {
    std::thread::scope(|s| for l in std::env::args().skip(1) { s.spawn(move || {
        let mut it = l.split('|').map(str::trim); let mut c = base(it.next().unwrap()).unwrap(); for p in it { c.apply(&part(p)).unwrap(); }
        let m = c.build(); let at = |n: &str| m.bones.iter().find(|b| b.name == n).unwrap().at; let (neck, hip, sx) = (at("neck").y, at("hips").y, at("leftUpperArm").x);
        let (mut p, stand) = standing(&m, &Stand { pose: "relaxed", face: "calm", grips: &[], hands: ["", ""], look: [0.0; 2], joints: &[], taken: &[] }).unwrap();
        let k = m.parts.iter().position(|p| p.name == "top").unwrap(); let show = |t: &str, v: Vec<(f64, [f64; 3])>| println!("{l} {t}: {} bordes, >12°: {}, >25°: {}, peores {}", v.len(), v.iter().filter(|x| x.0 > 12.0).count(), v.iter().filter(|x| x.0 > 25.0).count(), v.iter().take(5).map(|x| format!("{:.0}°({:.3},{:.3})", x.0, x.1[0], x.1[1])).collect::<Vec<_>>().join(" "));
        show("reposo", bend(&m.parts[k].mesh, neck, hip, sx));
        sculta_anime::sim::drape(&m, &c.wall(), &stand, &mut p, &Default::default(), &c.feels()); show("caida", bend(&p.parts[k].mesh, neck, hip, sx));
    }); });
}
