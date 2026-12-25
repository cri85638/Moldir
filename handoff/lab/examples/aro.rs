// Borde de la malla del cuerpo al pie del cuello: posicion (share), angulo y sitio. Solo numeros.
use sculta_anime::{body::Figure, parts::base};
fn main() { for w in ["woman", "man", "girl"] { let f = Figure::new(base(w).unwrap().shape); let n = f.net(&f.bones()); let mut e = std::collections::HashMap::new(); for q in &n.faces { for k in 0..4 { let (a, b) = (q[k], q[(k + 1) % 4]); if a != b { *e.entry((a.min(b), a.max(b))).or_insert(0) += 1; } } }
    let mut r: Vec<u32> = e.iter().filter(|(_, c)| **c == 1).flat_map(|(k, _)| [k.0, k.1]).filter(|i| n.share[*i as usize] > 0.9 && n.arm[*i as usize] < 0.2).collect(); r.sort_unstable(); r.dedup(); r.sort_by(|a, b| n.turn[*a as usize][0].total_cmp(&n.turn[*b as usize][0]));
    println!("{w} {}", r.iter().filter(|i| n.pos[**i as usize].x > 0.0 || true).map(|i| { let i = *i as usize; format!("{:.0}:{:.3} x{:.0} z{:.0}", n.turn[i][0].to_degrees(), n.share[i], n.pos[i].x * 1e3, n.pos[i].z * 1e3) }).collect::<Vec<_>>().join(" | ")); } }
