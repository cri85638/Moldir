//! A whole body under its clothes. Where cloth lies close the skin gives way a little, and it moves
//! with the cloth over it, so it stays covered in every pose. Nothing is cut out: without the
//! clothes the body is all there.

use crate::mesh::{ramp, Mesh};
use sculta_core::math::Vec3;
use std::collections::HashMap;

/// How far outside the skin cloth still lies over it.
const OUT: f64 = 0.040;
const CELL: f64 = 0.030;

type Key = [i64; 3];

fn key(p: Vec3) -> Key {
    [p.x, p.y, p.z].map(|c| (c * 2e5).round() as i64)
}

fn cells(low: Vec3, high: Vec3) -> impl Iterator<Item = [i32; 3]> {
    let at = |c: f64| (c / CELL).floor() as i32;
    let (a, b) = ([low.x, low.y, low.z].map(at), [high.x, high.y, high.z].map(at));
    (a[0]..=b[0]).flat_map(move |x| (a[1]..=b[1]).flat_map(move |y| (a[2]..=b[2]).map(move |z| [x, y, z])))
}

/// Where a line from `p` along `n` goes through a triangle, and the shares of its corners.
fn through(p: Vec3, n: Vec3, [a, b, c]: [Vec3; 3]) -> Option<(f64, [f64; 3])> {
    let (e, f) = (b - a, c - a);
    let h = n.cross(f);
    let det = e.dot(h);
    if det.abs() < 1e-14 {
        return None;
    }
    let s = p - a;
    let u = s.dot(h) / det;
    let q = s.cross(e);
    let v = n.dot(q) / det;
    (u >= -1e-6 && v >= -1e-6 && u + v <= 1.0 + 1e-6).then(|| (f.dot(q) / det, [1.0 - u - v, u, v]))
}

/// Pieces of cloth, ready to be asked what lies over a place.
struct Cloth<'a> {
    pieces: Vec<&'a Mesh>,
    faces: Vec<(usize, [u32; 3])>,
    near: HashMap<[i32; 3], Vec<u32>>,
}

/// Cloth met on the way out of the skin: how far, which face of which piece, and where in it.
#[derive(Debug, Clone, Copy)]
pub struct Met {
    pub far: f64,
    pub piece: usize,
    pub face: [u32; 3],
    pub share: [f64; 3],
}

impl Met {
    /// How far the cloth lies outside a point of the skin, also after both were bent into a pose.
    #[must_use]
    pub fn above(&self, p: Vec3, pieces: &[&Mesh]) -> f64 {
        let c = self.face.map(|i| pieces[self.piece].pos[i as usize]);
        let at = c[0] * self.share[0] + c[1] * self.share[1] + c[2] * self.share[2];
        (at - p).dot((c[1] - c[0]).cross(c[2] - c[0]).normalized())
    }

    /// The way out of this cloth.
    #[must_use]
    pub fn out(&self, pieces: &[&Mesh]) -> Vec3 {
        let c = self.face.map(|i| pieces[self.piece].pos[i as usize]);
        (c[1] - c[0]).cross(c[2] - c[0]).normalized()
    }
}

impl<'a> Cloth<'a> {
    fn new(pieces: Vec<&'a Mesh>) -> Self {
        let mut faces: Vec<(usize, [u32; 3])> = Vec::new();
        let mut near: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (piece, g) in pieces.iter().enumerate() {
            for t in g.triangles() {
                let p = t.map(|i| g.pos[i as usize]);
                let (low, high) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
                cells(low, high).for_each(|c| near.entry(c).or_default().push(faces.len() as u32));
                faces.push((piece, t));
            }
        }
        Self { pieces, faces, near }
    }

    /// The innermost cloth on the line from `p` along `n`, from `back` metres behind it to [`OUT`]
    /// ahead. Only cloth that faces the same way counts: a lining does not.
    fn over(&self, p: Vec3, n: Vec3, back: f64) -> Option<Met> {
        let (from, to) = (p - n * back, p + n * OUT);
        let mut best: Option<Met> = None;
        for f in cells(from.min(to), from.max(to)).filter_map(|c| self.near.get(&c)).flatten() {
            let (piece, face) = self.faces[*f as usize];
            let c = face.map(|i| self.pieces[piece].pos[i as usize]);
            if (c[1] - c[0]).cross(c[2] - c[0]).normalized().dot(n) < 0.15 {
                continue;
            }
            if let Some((far, share)) = through(p, n, c).filter(|(far, _)| (-back..=OUT).contains(far)) {
                if best.as_ref().is_none_or(|b| far < b.far) {
                    best = Some(Met { far, piece, face, share });
                }
            }
        }
        best
    }
}

/// The cloth over each point of a skin, if any, also where it lies up to `back` metres inside it.
#[must_use]
pub fn over(body: &Mesh, clothes: &[&Mesh], back: f64) -> Vec<Option<Met>> {
    let cloth = Cloth::new(clothes.to_vec());
    body.pos.iter().zip(&body.nrm).map(|(p, n)| cloth.over(*p, *n, back)).collect()
}

/// A finished garment that others are laid on.
#[derive(Debug, Default)]
pub struct Worn {
    pos: Vec<Vec3>,
    faces: Vec<[u32; 3]>,
    near: HashMap<[i32; 3], Vec<u32>>,
}

impl Worn {
    #[must_use]
    pub fn new(g: &Mesh) -> Self {
        let mut out = Self { pos: g.pos.clone(), faces: g.triangles().collect(), near: HashMap::new() };
        for (i, t) in out.faces.iter().enumerate() {
            let p = t.map(|i| out.pos[i as usize]);
            cells(p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2])).for_each(|c| out.near.entry(c).or_default().push(i as u32));
        }
        out
    }

    /// How far from `p` along `n` its outside lies, at most `reach` to either side.
    #[must_use]
    pub fn outside(&self, p: Vec3, n: Vec3, reach: f64) -> Option<f64> {
        let (from, to) = (p - n * reach, p + n * reach);
        cells(from.min(to), from.max(to))
            .filter_map(|c| self.near.get(&c))
            .flatten()
            .filter_map(|f| {
                let c = self.faces[*f as usize].map(|i| self.pos[i as usize]);
                if (c[1] - c[0]).cross(c[2] - c[0]).normalized().dot(n) < 0.10 {
                    return None;
                }
                through(p, n, c).map(|h| h.0).filter(|far| far.abs() <= reach)
            })
            .max_by(f64::total_cmp)
    }

    /// How far from `p` along `n` its nearest side to the body lies, at most `reach` to either side.
    #[must_use]
    pub fn inside(&self, p: Vec3, n: Vec3, reach: f64) -> Option<f64> {
        let (from, to) = (p - n * reach, p + n * reach);
        cells(from.min(to), from.max(to))
            .filter_map(|c| self.near.get(&c))
            .flatten()
            .filter_map(|f| through(p, n, self.faces[*f as usize].map(|i| self.pos[i as usize])).map(|h| h.0).filter(|far| far.abs() <= reach))
            .min_by(f64::total_cmp)
    }
}

/// The points of a skin: those that lie in one place are one point.
struct Net {
    /// Point of each vertex, a vertex of each point, and the points next to it.
    of: Vec<usize>,
    first: Vec<usize>,
    beside: Vec<Vec<usize>>,
}

impl Net {
    fn new(body: &Mesh) -> Self {
        let mut ids: HashMap<Key, usize> = HashMap::new();
        let mut first: Vec<usize> = Vec::new();
        let of: Vec<usize> = body.pos.iter().enumerate().map(|(i, p)| *ids.entry(key(*p)).or_insert_with(|| { first.push(i); first.len() - 1 })).collect();
        let mut beside: Vec<Vec<usize>> = vec![Vec::new(); first.len()];
        for q in &body.quads {
            for e in 0..4 {
                let (a, b) = (of[q[e] as usize], of[q[(e + 1) % 4] as usize]);
                if a != b && !beside[a].contains(&b) {
                    beside[a].push(b);
                }
                if a != b && !beside[b].contains(&a) {
                    beside[b].push(a);
                }
            }
        }
        Self { of, first, beside }
    }
}

/// Lets the skin give way by `push` at each vertex, in a soft dent.
pub fn dent(body: &mut Mesh, push: &[Vec3]) {
    let net = Net::new(body);
    let mut own = vec![Vec3::ZERO; net.first.len()];
    for (k, p) in net.of.iter().zip(push) {
        if p.len() > own[*k].len() {
            own[*k] = *p;
        }
    }
    let mut sink = own.clone();
    for _ in 0..3 {
        let old = sink.clone();
        for k in 0..sink.len() {
            let mean = net.beside[k].iter().fold(Vec3::ZERO, |a, j| a + old[*j]) / net.beside[k].len().max(1) as f64;
            let soft = old[k].lerp(mean, 0.5);
            sink[k] = if own[k].len() > soft.len() { own[k] } else { soft };
        }
    }
    for i in 0..body.pos.len() {
        body.pos[i] += sink[net.of[i]];
    }
    body.smooth_normals();
}

/// Puts `body` under `clothes`: each a piece and how much the skin below a place of it moves along,
/// 1 all the way and 0 for what only hangs over it. `room` is how far the skin stays under the
/// cloth at a place, in metres, and `back` how far inside it cloth may have ended up there; `free`
/// is 0 where it must stay as it is and 1 everywhere else.
pub fn under(body: &mut Mesh, clothes: &[(&Mesh, &dyn Fn(Vec3) -> f64)], room: impl Fn(Vec3) -> f64, back: impl Fn(Vec3) -> f64, free: impl Fn(Vec3) -> f64) {
    let cloth = Cloth::new(clothes.iter().map(|c| c.0).collect());
    let Net { of, first, beside } = Net::new(body);
    let mut need = vec![0.0_f64; first.len()];
    let mut along = vec![0.0_f64; first.len()];
    let mut pull: Vec<Vec<(u8, f64)>> = vec![Vec::new(); first.len()];
    for (k, i) in first.iter().enumerate() {
        let (p, n) = (body.pos[*i], body.nrm[*i]);
        let Some(Met { far, piece, face, share }) = cloth.over(p, n, back(p)) else { continue };
        need[k] = (room(p) - far).max(0.0);
        let (g, moves) = &clothes[piece];
        along[k] = moves(p) * ramp(OUT, 0.6 * OUT, far);
        for (corner, share) in face.iter().zip(share) {
            for e in &g.skin[*corner as usize] {
                pull[k].push((e.0, f64::from(e.1) * share));
            }
        }
    }
    // A place in a fold sees no cloth straight ahead: it goes with the places around it.
    for _ in 0..4 {
        let old = pull.clone();
        for k in (0..pull.len()).filter(|k| old[*k].is_empty()) {
            let from: Vec<usize> = beside[k].iter().copied().filter(|j| !old[*j].is_empty()).collect();
            if 2 * from.len() < beside[k].len() || from.is_empty() {
                continue;
            }
            let n = from.len() as f64;
            pull[k] = from.iter().flat_map(|j| &old[*j]).map(|e| (e.0, e.1 / n)).collect();
            along[k] = from.iter().map(|j| along[*j]).sum::<f64>() / n;
            need[k] = from.iter().map(|j| need[*j]).fold(0.0, f64::max);
        }
    }
    let mean = |of: &[f64], k: usize| if beside[k].is_empty() { of[k] } else { beside[k].iter().map(|j| of[*j]).sum::<f64>() / beside[k].len() as f64 };
    // The skin gives way in a soft dent, not point by point.
    let mut sink = need.clone();
    for _ in 0..3 {
        let old = sink.clone();
        for k in 0..sink.len() {
            sink[k] = need[k].max(0.5 * old[k] + 0.5 * mean(&old, k));
        }
    }
    for _ in 0..2 {
        let old = along.clone();
        for k in 0..along.len() {
            along[k] = 0.5 * old[k] + 0.5 * mean(&old, k);
        }
    }
    for (i, k) in of.into_iter().enumerate() {
        let free = free(body.pos[i]);
        body.pos[i] = body.pos[i] - body.nrm[i] * (sink[k] * free);
        let share = ramp(0.10, 0.90, along[k]) * free;
        if share > 0.0 && !pull[k].is_empty() {
            let mut w: Vec<(u8, f64)> = Vec::new();
            for (b, s) in body.skin[i].iter().map(|e| (e.0, f64::from(e.1) * (1.0 - share))).chain(pull[k].iter().map(|e| (e.0, e.1 * share))) {
                match w.iter_mut().find(|e| e.0 == b) {
                    Some(e) => e.1 += s,
                    None => w.push((b, s)),
                }
            }
            body.skin[i] = crate::body::pack(w);
        }
    }
    body.smooth_normals();
}
