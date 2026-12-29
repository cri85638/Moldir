//! A light net for a garment, that falls in its place: a few thousand points where the garment has tens
//! of thousands, so the big folds find their form in a moment. The garment then goes with it, every
//! point by the places and turns of the points of the light net around it, as skin goes with bones.

use crate::sim::F;
use std::collections::{BinaryHeap, HashMap};

const NONE: u32 = u32::MAX;

/// A light net: its points at rest, the point of the garment each takes after, and its faces.
pub struct Light {
    pub at: Vec<F>,
    pub like: Vec<u32>,
    pub tris: Vec<[u32; 3]>,
}

/// How the points of a garment hang on a light net.
#[derive(Default)]
pub struct Hold {
    /// For each point of the garment where its shares start.
    from: Vec<u32>,
    /// A point of the light net, how much it says, and the place seen from there.
    to: Vec<(u32, f32, [f32; 3])>,
    /// For each point of the light net: neighbours and how they make its two ways across the cloth.
    ways: Vec<Vec<(u32, f32, f32)>>,
    /// Its faces, for the way out.
    tris: Vec<[u32; 3]>,
}

fn normals(at: &[F], tris: &[[u32; 3]]) -> Vec<F> {
    let mut n = vec![F::default(); at.len()];
    for t in tris {
        let p = t.map(|i| at[i as usize]);
        let c = (p[1] - p[0]).cross(p[2] - p[0]);
        for i in t { n[*i as usize] += c }
    }
    n.into_iter().map(F::unit).collect()
}

/// Draws the short edges of a net together until none is shorter than `edge`.
pub fn lighter(at: &[F], tris: &[[u32; 3]], edge: f32, apart: impl Fn(usize) -> u8) -> Light {
    let mut tris: Vec<[u32; 3]> = tris.to_vec();
    let mut alive = vec![true; tris.len()];
    let mut of: Vec<Vec<u32>> = vec![Vec::new(); at.len()];
    for (k, t) in tris.iter().enumerate() { for i in t { of[*i as usize].push(k as u32) } }
    let mut sides: HashMap<(u32, u32), u8> = HashMap::new();
    for t in &tris { for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] { *sides.entry((a.min(b), a.max(b))).or_insert(0) += 1 } }
    let mut rim = vec![false; at.len()];
    for (k, n) in &sides { if *n == 1 { rim[k.0 as usize] = true; rim[k.1 as usize] = true } }
    let long = |a: u32, b: u32| (at[a as usize] - at[b as usize]).len();
    // The shortest first; which of two edges of one length comes first is settled by their numbers.
    let key = |l: f32, a: u32, b: u32| (std::cmp::Reverse((l * 1e7) as u32), std::cmp::Reverse((a.min(b), a.max(b))));
    let mut heap: BinaryHeap<_> = sides.keys().map(|(a, b)| key(long(*a, *b), *a, *b)).filter(|k| (k.0.0 as f32) < edge * 1e7).collect();
    let mut gone = vec![false; at.len()];
    let around = |of: &[Vec<u32>], tris: &[[u32; 3]], alive: &[bool], i: u32| {
        let mut n: Vec<u32> = of[i as usize].iter().filter(|t| alive[**t as usize]).flat_map(|t| tris[*t as usize]).filter(|j| *j != i).collect();
        n.sort_unstable();
        n
    };
    while let Some((_, std::cmp::Reverse((a, b)))) = heap.pop() {
        if gone[a as usize] || gone[b as usize] || apart(a as usize) != apart(b as usize) { continue }
        let (na, nb) = (around(&of, &tris, &alive, a), around(&of, &tris, &alive, b));
        let shared = na.iter().filter(|i| **i == b).count();
        if shared == 0 { continue }
        let edge_of_cloth = shared == 1;
        // Two edges of the cloth do not grow together, and an edge stays where it is.
        let (keep, drop) = match (rim[a as usize], rim[b as usize]) {
            (true, true) if !edge_of_cloth => continue,
            (true, false) => (a, b),
            (false, true) => (b, a),
            _ => (a.min(b), a.max(b)),
        };
        let (mut ua, mut ub) = (na.clone(), nb.clone());
        ua.dedup();
        ub.dedup();
        if ua.iter().filter(|i| ub.binary_search(i).is_ok()).count() != if edge_of_cloth { 1 } else { 2 } { continue }
        // No face turns over, none grows too long.
        let bad = of[drop as usize].iter().filter(|t| alive[**t as usize]).any(|t| {
            let t = tris[*t as usize];
            if t.contains(&keep) { return false }
            let p = t.map(|i| at[i as usize]);
            let q = t.map(|i| at[if i == drop { keep } else { i } as usize]);
            let (m, n) = ((p[1] - p[0]).cross(p[2] - p[0]), (q[1] - q[0]).cross(q[2] - q[0]));
            m.unit().dot(n.unit()) < 0.35 || n.len() < 2e-6 || (0..3).any(|k| (q[k] - q[(k + 1) % 3]).len() > 2.1 * edge)
        });
        if bad { continue }
        let own = std::mem::take(&mut of[drop as usize]);
        for t in own {
            if !alive[t as usize] { continue }
            if tris[t as usize].contains(&keep) { alive[t as usize] = false; continue }
            tris[t as usize].iter_mut().filter(|i| **i == drop).for_each(|i| *i = keep);
            of[keep as usize].push(t);
        }
        gone[drop as usize] = true;
        let mut now = around(&of, &tris, &alive, keep);
        now.dedup();
        for i in now { let l = long(keep, i); if l < edge { heap.push(key(l, keep, i)) } }
    }
    let mut id = vec![NONE; at.len()];
    let (mut pos, mut like) = (Vec::new(), Vec::new());
    let mut out = Vec::new();
    for (t, _) in tris.iter().zip(&alive).filter(|x| *x.1) {
        out.push(t.map(|i| {
            if id[i as usize] == NONE { id[i as usize] = pos.len() as u32; pos.push(at[i as usize]); like.push(i) }
            id[i as usize]
        }));
    }
    Light { at: pos, like, tris: out }
}

/// A smooth skirt in the place of a pleated one: round the hips in rows, as far out as the middle between
/// the outer and the inner edges of its `pleats`, if it has any. None if it does not go all the way round.
pub fn round(at: &[F], tris: &[[u32; 3]], edge: f32, pleats: bool) -> Option<Light> {
    let wide_in = if pleats { 0.17 } else { 0.05 };
    use std::f32::consts::TAU;
    let used: Vec<u32> = { let mut u: Vec<u32> = tris.iter().flatten().copied().collect(); u.sort_unstable(); u.dedup(); u };
    if used.len() < 60 { return None }
    let (lo, hi) = used.iter().map(|i| at[*i as usize].0[1]).fold((f32::MAX, f32::MIN), |a, y| (a.0.min(y), a.1.max(y)));
    let mid = used.iter().fold(F::default(), |a, i| a + at[*i as usize]) * (1.0 / used.len() as f32);
    let polar: Vec<[f32; 3]> = used.iter().map(|i| { let p = at[*i as usize] - mid; [p.0[0].atan2(p.0[2]), at[*i as usize].0[1], p.0[0].hypot(p.0[2])] }).collect();
    let turn = |a: f32, b: f32| { let d = (a - b).rem_euclid(TAU); if d > TAU / 2.0 { d - TAU } else { d } };
    let wide = polar.iter().map(|p| p[2]).fold(0.0, f32::max);
    let (rows, cols) = ((((hi - lo) / edge).ceil() as usize).clamp(4, 40), ((TAU * wide / edge).ceil() as usize).clamp(24, 96));
    let tall = (hi - lo) / rows as f32;
    let like_of = |a: f32, y: f32| used.iter().zip(&polar).min_by(|p, q| { let d = |p: &[f32; 3]| (p[1] - y).abs() + 0.4 * wide * turn(p[0], a).abs(); d(p.1).total_cmp(&d(q.1)) }).map(|b| *b.0);
    let mut pos = Vec::with_capacity((rows + 1) * cols);
    let mut like = Vec::with_capacity((rows + 1) * cols);
    for j in 0..=rows {
        // The rows of a pleated skirt lie further apart than those asked for: whatever is near counts.
        let y = lo + tall * j as f32;
        for i in 0..cols {
            let a = TAU * i as f32 / cols as f32;
            if !pleats {
                // Where a ray from the middle leaves the cloth.
                let (sn, c) = a.sin_cos();
                let y = y.clamp(lo + 1e-4, hi - 1e-4);
                let hit = tris.iter().filter_map(|t| {
                    let p = t.map(|i| at[i as usize] - mid);
                    let h = y - mid.0[1];
                    let (low, high) = (p[0].0[1].min(p[1].0[1]).min(p[2].0[1]), p[0].0[1].max(p[1].0[1]).max(p[2].0[1]));
                    if h < low || h > high { return None }
                    // The line in which it cuts the face at this height, then where the ray crosses that.
                    let mut ends = [F::default(); 2];
                    let mut n = 0;
                    for (u, v) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                        let (du, dv) = (u.0[1] - h, v.0[1] - h);
                        if (du * dv < 0.0 || (du == 0.0 && dv != 0.0)) && n < 2 { ends[n] = u + (v - u) * (du / (du - dv)); n += 1 }
                    }
                    if n < 2 { return None }
                    let side = |q: F| q.0[0] * c - q.0[2] * sn;
                    let (s0, s1) = (side(ends[0]), side(ends[1]));
                    if s0 * s1 > 0.0 || s0 == s1 { return None }
                    let q = ends[0] + (ends[1] - ends[0]) * (s0 / (s0 - s1));
                    let r = q.0[0] * sn + q.0[2] * c;
                    (r > 0.0).then_some(r)
                });
                if let Some(r) = hit.max_by(f32::total_cmp) {
                    pos.push(F([mid.0[0] + r * sn, y, mid.0[2] + r * c]));
                    like.push(like_of(a, y)?);
                    continue;
                }
            }
            let near = |far: f32| polar.iter().filter(move |p| (p[1] - y).abs() < far && turn(p[0], a).abs() < wide_in);
            let mut far = 0.55 * tall.max(edge);
            while near(far).count() < if pleats { 8 } else { 3 } { far *= 1.5; if far > 0.2 { return None } }
            // The middle of the pleats, each height by itself: a skirt grows wider downwards.
            let (mut sum, mut many) = (0.0, 0.0);
            for side in [-1.0_f32, 1.0] {
                let (mut least, mut most, mut h, mut n) = (f32::MAX, 0.0_f32, 0.0, 0.0);
                for p in near(far).filter(|p| (p[1] - y) * side >= -1e-4) { least = least.min(p[2]); most = most.max(p[2]); h += (p[1] - y).abs(); n += 1.0 }
                if n > 0.0 { let k = 1.0 / (h / n + 0.002); sum += 0.5 * (least + most) * k; many += k }
            }
            let r = sum / many;
            pos.push(F([mid.0[0] + r * a.sin(), y, mid.0[2] + r * a.cos()]));
            like.push(like_of(a, y)?);
        }
    }
    let id = |j: usize, i: usize| (j * cols + i % cols) as u32;
    let mut out = Vec::with_capacity(2 * rows * cols);
    for j in 0..rows {
        for i in 0..cols {
            // Threads run straight down, for a skirt folds along them, and only the slant changes sides.
            let (a, b, c, d) = (id(j, i), id(j, i + 1), id(j + 1, i), id(j + 1, i + 1));
            if (i + j) % 2 == 0 { out.extend([[a, b, c], [b, d, c]]) } else { out.extend([[a, b, d], [a, d, c]]) }
        }
    }
    Some(Light { at: pos, like, tris: out })
}

/// The bags of wide sleeves as two sheets that hang from the arms, each in the middle between the front and
/// the back of its bag: so both of them and the lining go one way. `arm` is a place on the axis of the arms.
pub fn bags(at: &[F], tris: &[[u32; 3]], edge: f32, arm: F) -> Option<Light> {
    let used: Vec<u32> = { let mut u: Vec<u32> = tris.iter().flatten().copied().collect(); u.sort_unstable(); u.dedup(); u };
    let mut net = Light { at: Vec::new(), like: Vec::new(), tris: Vec::new() };
    for side in [1.0_f32, -1.0] {
        // Along the arm, and off it.
        let mine: Vec<(u32, f32, F)> = used.iter().map(|i| (*i, at[*i as usize].0[0] * side, F([0.0, at[*i as usize].0[1] - arm.0[1], at[*i as usize].0[2] - arm.0[2]]))).filter(|p| p.1 > 0.0).collect();
        if mine.len() < 30 { return None }
        let (lo, hi) = mine.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        let far = mine.iter().map(|p| p.2.len()).fold(0.0, f32::max);
        let way = mine.iter().filter(|p| p.2.len() > 0.8 * far).fold(F::default(), |a, p| a + p.2).unit();
        let (cols, rows) = ((((hi - lo) / edge).ceil() as usize).clamp(4, 30), ((far / edge).ceil() as usize).clamp(3, 24));
        let start = net.at.len() as u32;
        for j in 0..=rows {
            for i in 0..=cols {
                let x = lo + (hi - lo) * i as f32 / cols as f32;
                // How deep it is there, evenly from one place to the next.
                let wide = (hi - lo) / cols as f32;
                let deep = mine.iter().filter(|p| (p.1 - x).abs() < 1.1 * wide).map(|p| p.2.dot(way)).fold(0.03_f32, f32::max);
                let p = F([x * side, arm.0[1], arm.0[2]]) + way * (deep * j as f32 / rows as f32);
                net.like.push(mine.iter().min_by(|a, b| (at[a.0 as usize] - p).len().total_cmp(&(at[b.0 as usize] - p).len()))?.0);
                net.at.push(p);
            }
        }
        let id = |j: usize, i: usize| start + (j * (cols + 1) + i) as u32;
        for j in 0..rows {
            for i in 0..cols {
                let (a, b, c, d) = (id(j, i), id(j, i + 1), id(j + 1, i), id(j + 1, i + 1));
                if (i + j) % 2 == 0 { net.tris.extend([[a, b, c], [b, d, c]]) } else { net.tris.extend([[a, b, d], [a, d, c]]) }
            }
        }
    }
    Some(net)
}

impl Hold {
    /// Hangs `points` on a light net at rest.
    pub fn new(net: &Light, points: &[F], edge: f32) -> Self {
        let n = normals(&net.at, &net.tris);
        let mut near: Vec<Vec<u32>> = vec![Vec::new(); net.at.len()];
        for t in &net.tris { for k in 0..3 { near[t[k] as usize].extend([t[(k + 1) % 3], t[(k + 2) % 3]]) } }
        near.iter_mut().for_each(|l| { l.sort_unstable(); l.dedup() });
        // Two ways across the cloth at each point, as sums of the ways to its neighbours.
        let frame: Vec<[F; 2]> = n.iter().map(|n| { let a = if n.0[1].abs() < 0.8 { F([0.0, 1.0, 0.0]) } else { F([0.0, 0.0, 1.0]) }; let u = a.cross(*n).unit(); [u, n.cross(u)] }).collect();
        let ways = (0..net.at.len())
            .map(|i| {
                let [u, v] = frame[i];
                let to: Vec<(u32, f32, f32)> = near[i].iter().map(|j| { let d = net.at[*j as usize] - net.at[i]; (*j, d.dot(u), d.dot(v)) }).collect();
                let (mut a, mut b, mut c) = (1e-9_f32, 0.0_f32, 1e-9_f32);
                for (_, x, y) in &to { a += x * x; b += x * y; c += y * y }
                let det = (a * c - b * b).max(1e-12);
                to.into_iter().map(|(j, x, y)| (j, (c * x - b * y) / det, (a * y - b * x) / det)).collect()
            })
            .collect();
        // Which face of the light net each point lies on, then all around it have a say.
        let step = 1.5 * edge;
        let cell = |p: F| p.0.map(|c| crate::sim::floor(c / step));
        let mut boxes: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (i, p) in net.at.iter().enumerate() { boxes.entry(cell(*p)).or_default().push(i as u32) }
        let far = 2.0 * edge;
        let (mut from, mut to) = (vec![0_u32], Vec::new());
        for p in points {
            let c = cell(*p);
            let mut best = (f32::MAX, NONE);
            for r in 1..=4 {
                for x in -r..=r { for y in -r..=r { for z in -r..=r {
                    for i in boxes.get(&[c[0] + x, c[1] + y, c[2] + z]).into_iter().flatten() {
                        let d = (*p - net.at[*i as usize]).len();
                        if d < best.0 { best = (d, *i) }
                    }
                } } }
                if best.0 < r as f32 * step { break }
            }
            if best.1 == NONE { from.push(to.len() as u32); continue }
            // Its neighbours and theirs: near along the cloth, not only near in space.
            let mut all: Vec<u32> = near[best.1 as usize].iter().flat_map(|j| near[*j as usize].iter().copied().chain([*j])).chain([best.1]).collect();
            all.sort_unstable();
            all.dedup();
            let reach = far.max(1.35 * best.0);
            let start = to.len();
            let mut sum = 0.0;
            for i in all {
                let d = *p - net.at[i as usize];
                let w = (1.0 - d.dot(d) / (reach * reach)).max(0.0).powi(2);
                if w <= 1e-3 && i != best.1 { continue }
                let w = w.max(1e-3);
                sum += w;
                let [u, v] = frame[i as usize];
                to.push((i, w, [d.dot(u), d.dot(v), d.dot(n[i as usize])]));
            }
            to[start..].iter_mut().for_each(|t| t.1 /= sum);
            from.push(to.len() as u32);
        }
        Self { from, to, ways, tris: net.tris.clone() }
    }

    /// Brings every point nearer to the light net, to a share of how far it stands out of it.
    pub fn flatten(&mut self, share: impl Fn(usize) -> f32) {
        for i in 0..self.from.len() - 1 {
            let k = share(i);
            for t in &mut self.to[self.from[i] as usize..self.from[i + 1] as usize] { t.2[2] *= k }
        }
    }

    /// What the points of the light net say, at every point that hangs on it.
    pub fn shares(&self, v: &[f32]) -> Vec<f32> {
        (0..self.from.len() - 1).map(|i| self.to[self.from[i] as usize..self.from[i + 1] as usize].iter().map(|t| t.1 * v[t.0 as usize]).sum()).collect()
    }

    /// How far the points stand out of the light net: nine in ten of them no further than this.
    pub fn out(&self) -> f32 {
        let mut far: Vec<f32> = (0..self.from.len() - 1).map(|i| self.to[self.from[i] as usize..self.from[i + 1] as usize].iter().map(|t| t.1 * t.2[2]).sum::<f32>()).collect();
        far.sort_by(f32::total_cmp);
        far.get(far.len() * 9 / 10).copied().unwrap_or(0.0).clamp(0.0, 0.02)
    }

    /// The point of the light net that says most about a point of the garment.
    pub fn most(&self, i: usize) -> Option<usize> {
        self.to[self.from[i] as usize..self.from[i + 1] as usize].iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|t| t.0 as usize)
    }

    /// Where the points are when the light net lies like this.
    pub fn place(&self, x: &[F], mut put: impl FnMut(usize, F)) {
        let n = normals(x, &self.tris);
        let frame: Vec<[F; 2]> = self.ways.iter().enumerate().map(|(i, w)| w.iter().fold([F::default(); 2], |[u, v], (j, a, b)| { let d = x[*j as usize] - x[i]; [u + d * *a, v + d * *b] })).collect();
        for i in 0..self.from.len() - 1 {
            let all = &self.to[self.from[i] as usize..self.from[i + 1] as usize];
            if all.is_empty() { continue }
            let p = all.iter().fold(F::default(), |s, (j, w, [a, b, c])| {
                let j = *j as usize;
                s + (x[j] + frame[j][0] * *a + frame[j][1] * *b + n[j] * *c) * *w
            });
            put(i, p);
        }
    }
}

/// What stands out furthest of a pleated skirt, by the way round and the height: whatever is worn over it
/// lies on the edges of its pleats, not in between.
pub struct Edges {
    mid: F,
    low: f32,
    tall: f32,
    rows: usize,
    far: Vec<f32>,
}

const ROUND: usize = 72;

impl Edges {
    pub fn new(x: &[F], mid: [f32; 2]) -> Self {
        let (lo, hi) = x.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.0[1]), a.1.max(p.0[1])));
        let rows = (((hi - lo) / 0.020).ceil() as usize).clamp(1, 80);
        let mut e = Self { mid: F([mid[0], 0.0, mid[1]]), low: lo, tall: (hi - lo).max(1e-4) / rows as f32, rows, far: vec![0.0; (rows + 1) * ROUND] };
        for p in x {
            let (u, v, r) = e.seen(*p);
            let (i, j) = (u as usize % ROUND, (v as usize).min(rows));
            // It counts for all four places around it.
            for (i, j) in [(i, j), ((i + 1) % ROUND, j), (i, (j + 1).min(rows)), ((i + 1) % ROUND, (j + 1).min(rows))] {
                let k = j * ROUND + i;
                e.far[k] = e.far[k].max(r);
            }
        }
        e
    }

    fn seen(&self, p: F) -> (f32, f32, f32) {
        let d = p - self.mid;
        (d.0[0].atan2(d.0[2]).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * ROUND as f32, (p.0[1] - self.low) / self.tall, d.0[0].hypot(d.0[2]))
    }

    /// How far a point is beyond the edges, below zero between them, and the way out.
    pub fn beyond(&self, p: F) -> Option<(f32, F)> {
        let (u, v, r) = self.seen(p);
        if v < -0.5 || v > self.rows as f32 + 0.5 || r < 1e-3 { return None }
        let (v, i) = (v.clamp(0.0, self.rows as f32), u as usize % ROUND);
        let j = (v as usize).min(self.rows - 1);
        let (a, b) = (u.fract(), v - j as f32);
        let at = |j: usize, i: usize| self.far[j * ROUND + i % ROUND];
        let far = (at(j, i) * (1.0 - a) + at(j, i + 1) * a) * (1.0 - b) + (at(j + 1, i) * (1.0 - a) + at(j + 1, i + 1) * a) * b;
        let d = p - self.mid;
        (far > 0.0).then(|| (r - far, F([d.0[0] / r, 0.0, d.0[2] / r])))
    }
}
