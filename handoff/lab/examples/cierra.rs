// Busca, dedo por dedo, los angulos con los que la yema toca la palma sin entrar en ella, en los cuatro cuerpos a la vez. Solo numeros. cierra [forma del pulgar]
#[path = "atraviesa.rs"] #[allow(dead_code)] mod atraviesa;
use atraviesa::{deep, F}; use sculta_anime::{mesh::Mesh, model::{Model, Part}, parts::base, pose::{hand, Pose}};
fn main() {
    let shape = std::env::args().nth(1).unwrap_or("fist".into());
    let hands: Vec<(Model, Vec<Vec<[u32; 3]>>, Vec<usize>, Vec<bool>)> = ["man", "woman", "girl", "boy"].iter().map(|w| { let m = base(w).unwrap().build(); let g = &m.parts.iter().find(|p| p.name == "body").unwrap().mesh; let wrist = m.bones.iter().find(|b| b.name == "leftHand").unwrap().at.x - 0.02;
        let mut id = vec![u32::MAX; g.pos.len()]; let mut h = Mesh::default(); for i in 0..g.pos.len() { if g.pos[i].x > wrist { id[i] = h.pos.len() as u32; h.pos.push(g.pos[i]); h.nrm.push(g.nrm[i]); h.uv.push(g.uv[i]); h.skin.push(g.skin[i]); } }
        let main = |s: [(u8, f32); 4]| m.bones[s.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0 as usize].name.clone(); let part = |n: &str| if n == "leftThumbMetacarpal" || !F.iter().any(|f| n[4..].starts_with(f)) { 5 } else { F.iter().position(|f| n[4..].starts_with(f)).unwrap() };
        let names: Vec<String> = h.skin.iter().map(|s| main(*s)).collect(); let of: Vec<usize> = names.iter().map(|n| part(n)).collect(); let far: Vec<bool> = names.iter().map(|n| n.ends_with("Distal") || n.ends_with("Intermediate")).collect(); let mut sets = vec![vec![]; 6];
        for t in g.triangles() { let k = t.map(|i| id[i as usize]); if k.contains(&u32::MAX) { continue; } let q = k.map(|i| of[i as usize]); if q[0] == q[1] && q[1] == q[2] { sets[q[0]].push(k); } }
        (Model { bones: m.bones.clone(), parts: vec![Part { name: "body", mesh: h, toon: 0 }], ..Default::default() }, sets, of, far) }).collect();
    // Por dedo: lo mas metido en la palma, y lo cerca que queda.
    let run = |a: [f64; 3]| -> [[f64; 2]; 4] { let all: Vec<[[f64; 2]; 4]> = std::thread::scope(|s| hands.iter().map(|(m, sets, of, far)| s.spawn(move || { let mut p: Pose = vec![]; hand(&mut p, "left", &std::env::args().nth(1).unwrap_or("fist".into())); p.retain(|(n, _)| n.contains("Thumb")); for f in &F[1..] { for (j, k) in ["Proximal", "Intermediate", "Distal"].iter().zip(a) { p.push((format!("left{f}{j}"), [0.0, 0.0, -k])); } }
            let g = &m.posed(&p, &[]).parts[0].mesh; let mut out = [[0.0f64, 9.0]; 4]; for i in 0..g.pos.len() { if far[i] && (1..5).contains(&of[i]) { let o = &mut out[of[i] - 1]; o[0] = o[0].max(1000.0 * deep(g.pos[i], g, &sets[5])); for t in &sets[5] { for v in t { o[1] = o[1].min((g.pos[*v as usize] - g.pos[i]).len()); } } } } out })).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let mut o = [[0.0f64, 0.0f64]; 4]; for a in all { for f in 0..4 { o[f][0] = o[f][0].max(a[f][0]); o[f][1] = o[f][1].max(1000.0 * a[f][1]); } } o };
    println!("forma del pulgar: {shape}"); let mut best = [(f64::MIN, [0.0; 3], [0.0; 2]); 4];
    for prox in [70.0, 75.0, 80.0, 85.0, 90.0] { for inter in [70.0, 76.0, 82.0, 88.0, 94.0, 100.0] { for dist in [10.0, 18.0, 26.0, 34.0, 42.0, 50.0] { let o = run([prox, inter, dist]); for f in 0..4 { let [d, near] = o[f];
        // Cerrado, tocando y con una curva repartida.
        let score = 0.5 * prox + inter + 0.6 * dist - 25.0 * (d - 0.6).max(0.0) - 1.5 * near - 0.02 * (dist - 30.0).powi(2); if score > best[f].0 { best[f] = (score, [prox, inter, dist], o[f]); } } } } }
    for f in 0..4 { println!("{:7} {:?} entra {:.1} mm, queda a {:.1} mm", F[f + 1], best[f].1, best[f].2[0], best[f].2[1]); }
}
