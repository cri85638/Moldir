// Cuanto se mete (mm) cada dedo de la mano izquierda en la palma y en los otros dedos, por falange, en cada forma de mano. Sobre la piel. Solo numeros.
// atraviesa [woman|man|girl|boy] [formas...]
use sculta_anime::{mesh::Mesh, parts::{base, handed}, pose::HANDS}; use sculta_core::math::Vec3;
pub const F: [&str; 5] = ["Thumb", "Index", "Middle", "Ring", "Little"];
fn near(p: Vec3, t: [Vec3; 3]) -> (f64, Vec3, bool) { // distancia, punto y si cae dentro del triangulo
    let [a, b, c] = t; let (ab, ac, ap) = (b - a, c - a, p - a); let n = ab.cross(ac); let l = n.dot(n).max(1e-18); let q = p - n * (ap.dot(n) / l); let v = (q - a).cross(ac).dot(n) / l; let w = ab.cross(q - a).dot(n) / l;
    if v >= 0.0 && w >= 0.0 && v + w <= 1.0 { return ((p - q).len(), q, true); }
    let e = |a: Vec3, b: Vec3| { let d = b - a; a + d * ((p - a).dot(d) / d.dot(d).max(1e-18)).clamp(0.0, 1.0) }; let q = [e(a, b), e(b, c), e(c, a)].into_iter().min_by(|x, y| (*x - p).len().total_cmp(&(*y - p).len())).unwrap(); ((p - q).len(), q, false) }
/// Profundidad de p tras la superficie de esos triangulos, 0 si esta fuera.
pub fn deep(p: Vec3, g: &Mesh, tris: &[[u32; 3]]) -> f64 {
    let mut best = (0.02, Vec3::ZERO, Vec3::ZERO, false); for t in tris { let c = t.map(|i| g.pos[i as usize]); let (d, q, on) = near(p, c); if d < best.0 - 1e-7 { best = (d, q, (g.nrm[t[0] as usize] + g.nrm[t[1] as usize] + g.nrm[t[2] as usize]).normalized(), on); } }
    if best.3 && (p - best.1).dot(best.2) < 0.0 { best.0 } else { 0.0 } }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let who = a.first().map_or("man", |s| s); let c = base(who).unwrap(); let m = c.build(); let g0 = &m.parts.iter().find(|p| p.name == "body").unwrap().mesh;
    let name = |i: usize| m.bones[i].name.as_str(); let main = |i: u32| { let s = g0.skin[i as usize]; name(s.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0 as usize) };
    let part = |n: &str| -> usize { if !n.starts_with("left") { return 9; } if n == "leftHand" { return 5; } F.iter().position(|f| n[4..].starts_with(f) && !n.contains("Toe")).map_or(9, |k| if n == "leftThumbMetacarpal" { 5 } else { k }) };
    let mut sets: Vec<Vec<[u32; 3]>> = vec![vec![]; 6]; for t in g0.triangles() { let k = t.map(|i| part(main(i))); if k[0] < 9 && k[0] == k[1] && k[1] == k[2] { sets[k[0]].push(t); } }
    for h in HANDS.iter().filter(|h| a.len() < 2 || a[1..].iter().any(|x| x == h.0)) { let p = handed(&m, "t", "calm", &[], [h.0, ""], [0.0; 2]).unwrap(); let g = &p.parts.iter().find(|p| p.name == "body").unwrap().mesh; let mut out = String::new();
        for f in 0..5 { let mut worst = [[0.0f64; 3]; 2]; for i in 0..g.pos.len() { let n = main(i as u32); if part(n) != f { continue; } let j = if n.ends_with("Distal") { 2 } else if n.ends_with("Intermediate") || (f == 0 && n.ends_with("Proximal")) { 1 } else { 0 }; if j == 0 { continue; }
                for k in 0..6 { if k == f || (f == 0 && k == 5 && j == 1) { continue; } let d = 1000.0 * deep(g.pos[i], g, &sets[k]); let w = &mut worst[usize::from(k < 5)][j]; *w = w.max(d); } }
            out += &format!(" | {:6} palma {:4.1} {:4.1} dedos {:4.1} {:4.1}", F[f], worst[0][1], worst[0][2], worst[1][1], worst[1][2]); }
        println!("{who:5} {:9}{out}", h.0); }
}
