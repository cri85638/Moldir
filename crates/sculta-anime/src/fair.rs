//! Fairing: evens out where one mesh goes over into another.

use crate::mesh::Mesh;
use sculta_core::math::Vec3;

/// Evens out a surface that goes over from one mesh into another: points in the same place move as
/// one. `free` says for a point of either mesh how far it may go.
pub fn across(a: &mut Mesh, b: &mut Mesh, rounds: usize, free: [&dyn Fn(usize) -> f64; 2]) {
    let key = |p: Vec3| [p.x, p.y, p.z].map(|c| (c * 2e5).round() as i64);
    let mut ids: std::collections::HashMap<[i64; 3], usize> = std::collections::HashMap::new();
    let (mut pos, mut soft): (Vec<Vec3>, Vec<f64>) = (Vec::new(), Vec::new());
    let mut of: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
    for (k, m) in [&*a, &*b].into_iter().enumerate() {
        for (i, p) in m.pos.iter().enumerate() {
            let id = *ids.entry(key(*p)).or_insert_with(|| { pos.push(*p); soft.push(f64::MAX); pos.len() - 1 });
            soft[id] = soft[id].min(free[k](i));
            of[k].push(id);
        }
    }
    let mut near: Vec<Vec<usize>> = vec![Vec::new(); pos.len()];
    for (k, m) in [&*a, &*b].into_iter().enumerate() {
        for q in &m.quads {
            for e in 0..4 {
                let (i, j) = (of[k][q[e] as usize], of[k][q[(e + 1) % 4] as usize]);
                if i != j && (soft[i] > 0.0 || soft[j] > 0.0) {
                    if !near[i].contains(&j) { near[i].push(j); }
                    if !near[j].contains(&i) { near[j].push(i); }
                }
            }
        }
    }
    for step in 0..2 * rounds {
        let by = if step % 2 == 0 { 0.50 } else { -0.52 };
        let old = pos.clone();
        for i in (0..pos.len()).filter(|i| soft[*i] > 0.0 && !near[*i].is_empty()) {
            // Near points count for more than far ones.
            let (sum, all) = near[i].iter().fold((Vec3::ZERO, 0.0), |(s, n), j| { let w = 1.0 / (old[*j] - old[i]).len().max(1e-6); (s + old[*j] * w, n + w) });
            pos[i] = old[i] + (sum * (1.0 / all) - old[i]) * (by * soft[i]);
        }
    }
    for (k, m) in [a, b].into_iter().enumerate() {
        for (p, id) in m.pos.iter_mut().zip(&of[k]).filter(|(_, id)| soft[**id] > 0.0) {
            *p = pos[*id];
        }
    }
}
