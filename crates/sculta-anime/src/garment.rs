//! Cloth cut from the skin itself: the net of a finished body, lifted off it, so that shoulders and
//! armpits lie and bend in cloth as they do in skin. A garment is sliced along clean lines, opened
//! where it opens, and its edges are turned in.

use crate::body::{pack, Net};
use crate::mesh::{ramp, v, Mesh, Uv};
use sculta_core::math::Vec3;
use std::collections::HashMap;

/// A point of the cloth with its place on the body it was cut from.
#[derive(Debug, Clone)]
pub struct Point {
    pub at: Vec3,
    /// The place on the skin below, and the way out of it.
    pub skin: Vec3,
    pub out: Vec3,
    /// Way round the torso, 0 in front to pi behind; position on the body; how far down the arm;
    /// way round the leg.
    pub way: f64,
    pub share: f64,
    pub arm: f64,
    pub leg: f64,
    /// How far inside the edge of its cut it lies, for those who note it: it stays so when the edge is evened out.
    pub deep: f64,
    pub pull: Vec<(u8, f64)>,
    /// Where it lies in the flat panels it is part of, in metres, once they are laid out.
    pub flat: [[f64; 2]; PANELS],
}

/// Front and back of the trunk with the legs, front and back of a sleeve.
pub const PANELS: usize = 4;

impl Point {
    /// Adds up pulls of the same bone.
    pub fn gather(&mut self) {
        let mut one: Vec<(u8, f64)> = Vec::new();
        for (b, w) in self.pull.drain(..) {
            match one.iter_mut().find(|e| e.0 == b) {
                Some(e) => e.1 += w,
                None => one.push((b, w)),
            }
        }
        self.pull = one;
    }

    fn mixed(of: &[(&Self, f64)]) -> Self {
        let sum = |f: &dyn Fn(&Self) -> f64| of.iter().map(|(p, k)| f(p) * k).sum::<f64>();
        let place = |f: &dyn Fn(&Self) -> Vec3| {
            let q = of.iter().fold(Vec3::ZERO, |a, (p, k)| a + f(p) * *k);
            // What lies between two points of the middle line lies on it.
            if of.iter().all(|(p, _)| f(p).x == 0.0) { v(0.0, q.y, q.z) } else { q }
        };
        let mut pull: Vec<(u8, f64)> = Vec::new();
        for (b, w) in of.iter().flat_map(|(p, k)| p.pull.iter().map(move |e| (e.0, e.1 * k))) {
            match pull.iter_mut().find(|e| e.0 == b) {
                Some(e) => e.1 += w,
                None => pull.push((b, w)),
            }
        }
        // Round a leg the way may pass its end.
        let first = of[0].0.leg;
        let near = |a: f64| a - ((a - first) / std::f64::consts::TAU).round() * std::f64::consts::TAU;
        Self { at: place(&|p| p.at), skin: place(&|p| p.skin), out: place(&|p| p.out), way: sum(&|p| p.way), share: sum(&|p| p.share), arm: sum(&|p| p.arm), leg: sum(&|p| near(p.leg)), deep: sum(&|p| p.deep), pull, flat: std::array::from_fn(|k| [0, 1].map(|c| sum(&|p| p.flat[k][c]))) }
    }
}

/// A surface to lie on, by the cells its triangles touch.
pub struct Ground<'a> {
    pos: &'a [Vec3],
    near: HashMap<[i32; 3], Vec<[u32; 3]>>,
}

/// Edge of a cell, in metres, and how many of them are looked through.
const CELL: f64 = 0.012;
const FAR: i32 = 4;

fn cell(p: Vec3) -> [i32; 3] { [p.x, p.y, p.z].map(|c| (c / CELL).floor() as i32) }

impl<'a> Ground<'a> {
    /// Only what lies near one of the places is kept.
    pub fn new(pos: &'a [Vec3], faces: impl Iterator<Item = [u32; 3]>, places: &[Vec3]) -> Self {
        let mut near: HashMap<[i32; 3], Vec<[u32; 3]>> = HashMap::new();
        let Some(first) = places.first() else { return Self { pos, near } };
        let bounds = |p: &[Vec3]| p.iter().fold((p[0], p[0]), |(a, b), p| (a.min(*p), b.max(*p)));
        let room = v(1.0, 1.0, 1.0) * (f64::from(FAR) * CELL);
        let (low, high) = places.iter().fold((*first, *first), |(a, b), p| (a.min(*p), b.max(*p)));
        let (low, high) = (low - room, high + room);
        for t in faces.filter(|t| t[1] != t[2]) {
            let (a, b) = bounds(&t.map(|i| pos[i as usize]));
            if a.x > high.x || a.y > high.y || a.z > high.z || b.x < low.x || b.y < low.y || b.z < low.z {
                continue;
            }
            let (a, b) = (cell(a), cell(b));
            for x in a[0]..=b[0] { for y in a[1]..=b[1] { for z in a[2]..=b[2] { near.entry([x, y, z]).or_default().push(t) } } }
        }
        Self { pos, near }
    }

    /// How far the nearest place of it lies, if it is not far away, and the bones it goes with.
    pub fn under(&self, p: Vec3, skin: &[crate::mesh::Skin]) -> Option<(f64, Vec<(u8, f64)>)> {
        let c = cell(p);
        let mut best: Option<(f64, [u32; 3], [f64; 3])> = None;
        for far in 0..FAR {
            // What was found lies nearer than anything in the cells further out.
            if best.is_some_and(|b| b.0 < f64::from(far - 1).max(0.0) * CELL) { break }
            for x in -far..=far { for y in -far..=far { for z in -far..=far {
                if x.abs().max(y.abs()).max(z.abs()) != far { continue }
                for t in self.near.get(&[c[0] + x, c[1] + y, c[2] + z]).into_iter().flatten() {
                    let q = t.map(|i| self.pos[i as usize]);
                    let s = crate::canvas::closest(p, q);
                    let d = (q[0] * s[0] + q[1] * s[1] + q[2] * s[2] - p).len();
                    if best.is_none_or(|b| d < b.0) { best = Some((d, *t, s)) }
                }
            } } }
        }
        best.map(|(d, t, s)| (d, t.iter().zip(s).flat_map(|(i, s)| skin[*i as usize].iter().filter(|e| e.1 > 0.0).map(move |e| (e.0, f64::from(e.1) * s))).collect()))
    }
}

/// What is sewn on cloth goes with the cloth it lies on: up to a finger's breadth over it wholly, and with its own
/// bones from two.
pub fn ride(m: &mut Mesh, on: &Mesh) {
    let ground = Ground::new(&on.pos, on.triangles(), &m.pos);
    for (p, skin) in m.pos.iter().zip(&mut m.skin) {
        let Some((far, pull)) = ground.under(*p, &on.skin) else { continue };
        let own = ramp(0.034, 0.016, far);
        if own <= 0.0 { continue }
        let mut one: Vec<(u8, f64)> = Vec::new();
        for (b, w) in pull.into_iter().map(|e| (e.0, e.1 * own)).chain(skin.iter().map(|e| (e.0, f64::from(e.1) * (1.0 - own)))) {
            match one.iter_mut().find(|e| e.0 == b) { Some(e) => e.1 += w, None => one.push((b, w)) }
        }
        *skin = pack(one);
    }
}

/// The left half of a garment.
#[derive(Debug, Clone, Default)]
pub struct Cloth {
    pub points: Vec<Point>,
    /// Corners counter-clockwise from outside, three or more.
    pub faces: Vec<Vec<u32>>,
    /// How many of the faces are cloth; the rest line its edges.
    outer: usize,
}

impl Cloth {
    /// The skin where `keep` says so for all corners of a face.
    pub fn new(net: &Net, keep: impl Fn(&Point) -> bool) -> Self {
        let points: Vec<Point> = (0..net.pos.len())
            .map(|i| Point {
                at: net.pos[i],
                skin: net.pos[i],
                out: Vec3::ZERO,
                way: net.turn[i][0].clamp(0.0, std::f64::consts::PI),
                share: net.share[i],
                arm: net.arm[i],
                leg: net.turn[i][1],
                deep: 0.0,
                pull: net.skin[i].iter().filter(|e| e.1 > 0.0).map(|e| (e.0, f64::from(e.1))).collect(),
                flat: [[0.0; 2]; PANELS],
            })
            .collect();
        let faces = net.faces.iter().filter(|q| q.iter().all(|i| keep(&points[*i as usize]))).map(|q| if q[2] == q[3] { q[..3].to_vec() } else { q.to_vec() }).collect();
        let mut c = Self { points, faces, outer: 0 };
        c.tidy();
        c.outwards();
        c
    }

    /// Leaves out what no face uses.
    fn tidy(&mut self) {
        let mut to: HashMap<u32, u32> = HashMap::new();
        let mut points = Vec::new();
        for i in self.faces.iter_mut().flatten() {
            let n = to.len() as u32;
            let new = *to.entry(*i).or_insert(n);
            if new == n && new as usize == points.len() {
                points.push(self.points[*i as usize].clone());
            }
            *i = new;
        }
        self.points = points;
    }

    /// Sets the way out of the skin from the skin itself.
    fn outwards(&mut self) {
        let mut sum = vec![Vec3::ZERO; self.points.len()];
        for f in &self.faces {
            let p: Vec<Vec3> = f.iter().map(|i| self.points[*i as usize].skin).collect();
            let n = (1..p.len() - 1).fold(Vec3::ZERO, |a, i| a + (p[i] - p[0]).cross(p[i + 1] - p[0]));
            f.iter().for_each(|i| sum[*i as usize] += n);
        }
        for (p, n) in self.points.iter_mut().zip(sum) {
            // On the middle line both halves meet.
            p.out = if p.skin.x == 0.0 { v(0.0, n.y, n.z) } else { n }.normalized();
        }
    }

    fn edges(&self) -> HashMap<(u32, u32), Vec<usize>> {
        let mut e: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        for (n, f) in self.faces.iter().enumerate() {
            for (a, b) in f.iter().zip(f.iter().cycle().skip(1)) {
                e.entry((*a.min(b), *a.max(b))).or_default().push(n);
            }
        }
        e
    }

    /// Makes the net twice as fine where `there` says so for a corner of a face, and rounds it, as
    /// modelling programs do.
    pub fn finer(&mut self, there: impl Fn(&Point) -> bool) {
        self.split(there, true);
    }

    /// The same without rounding it: every new point lies on the skin as it is, so that what is worn
    /// close to it never sinks in.
    pub fn denser(&mut self, there: impl Fn(&Point) -> bool) {
        self.split(there, false);
    }

    fn split(&mut self, there: impl Fn(&Point) -> bool, round: bool) {
        let fine: Vec<bool> = self.faces.iter().map(|f| f.iter().any(|i| there(&self.points[*i as usize]))).collect();
        let edges = self.edges();
        let old = self.points.clone();
        let middles: Vec<Option<u32>> = self
            .faces
            .iter()
            .zip(&fine)
            .map(|(f, on)| {
                on.then(|| {
                    let k = 1.0 / f.len() as f64;
                    self.points.push(Point::mixed(&f.iter().map(|i| (&old[*i as usize], k)).collect::<Vec<_>>()));
                    (self.points.len() - 1) as u32
                })
            })
            .collect();
        let mut half: HashMap<(u32, u32), u32> = HashMap::new();
        let mut order: Vec<(&(u32, u32), &Vec<usize>)> = edges.iter().filter(|(_, f)| f.iter().any(|f| fine[*f])).collect();
        order.sort_unstable_by_key(|e| *e.0);
        for (e, faces) in order {
            let (a, b) = (&old[e.0 as usize], &old[e.1 as usize]);
            let inside = round && faces.len() == 2 && faces.iter().all(|f| fine[*f]);
            let p = if inside {
                let [c, d] = [middles[faces[0]], middles[faces[1]]].map(|m| self.points[m.expect("fine") as usize].clone());
                Point::mixed(&[(a, 0.25), (b, 0.25), (&c, 0.25), (&d, 0.25)])
            } else {
                Point::mixed(&[(a, 0.5), (b, 0.5)])
            };
            self.points.push(p);
            half.insert(*e, (self.points.len() - 1) as u32);
        }
        // Old points move towards what surrounds them, where all of that is fine.
        let mut around: HashMap<u32, (Vec<usize>, Vec<u32>, bool)> = HashMap::new();
        for ((a, b), faces) in &edges {
            for (i, o) in [(a, b), (b, a)] {
                let e = around.entry(*i).or_insert((Vec::new(), Vec::new(), true));
                e.1.push(*o);
                e.0.extend(faces);
                e.2 &= faces.len() == 2 && faces.iter().all(|f| fine[*f]);
            }
        }
        for (i, (mut faces, mut to, whole)) in around {
            if !whole || !round {
                continue;
            }
            faces.sort_unstable();
            faces.dedup();
            to.sort_unstable();
            let n = to.len() as f64;
            let mids: Vec<Point> = faces.iter().map(|f| self.points[middles[*f].expect("fine") as usize].clone()).collect();
            let mut of: Vec<(&Point, f64)> = vec![(&old[i as usize], (n - 2.0) / n)];
            of.extend(mids.iter().map(|m| (m, 1.0 / (n * faces.len() as f64))));
            of.extend(to.iter().map(|o| (&old[*o as usize], 1.0 / (n * n))));
            self.points[i as usize] = Point::mixed(&of);
        }
        let key = |a: u32, b: u32| (a.min(b), a.max(b));
        let mut faces = Vec::with_capacity(4 * self.faces.len());
        for (f, mid) in self.faces.iter().zip(&middles) {
            let n = f.len();
            if let Some(mid) = mid {
                for k in 0..n {
                    let (last, next) = (f[(k + n - 1) % n], f[(k + 1) % n]);
                    faces.push(vec![f[k], half[&key(f[k], next)], *mid, half[&key(last, f[k])]]);
                }
            } else {
                // A neighbour takes the new points of its edges in.
                faces.push((0..n).flat_map(|k| std::iter::once(f[k]).chain(half.get(&key(f[k], f[(k + 1) % n])).copied())).collect());
            }
        }
        self.faces = faces;
        self.outwards();
    }

    /// Draws a line of points where `far` passes zero, so that the cloth can turn or end there.
    pub fn slice(&mut self, far: impl Fn(&Point) -> f64) {
        const NEAR: f64 = 1e-7;
        let mut d: Vec<f64> = self.points.iter().map(&far).collect();
        d.iter_mut().filter(|d| d.abs() < NEAR).for_each(|d| *d = 0.0);
        let mut cut: HashMap<(u32, u32), u32> = HashMap::new();
        let mut faces = Vec::with_capacity(self.faces.len());
        for f in std::mem::take(&mut self.faces) {
            if !(f.iter().any(|i| d[*i as usize] < 0.0) && f.iter().any(|i| d[*i as usize] > 0.0)) {
                faces.push(f);
                continue;
            }
            let mut ring: Vec<u32> = Vec::with_capacity(f.len() + 2);
            for (a, b) in f.iter().zip(f.iter().cycle().skip(1)) {
                ring.push(*a);
                let (da, db) = (d[*a as usize], d[*b as usize]);
                if da * db < 0.0 {
                    let new = *cut.entry((*a.min(b), *a.max(b))).or_insert_with(|| {
                        let t = da / (da - db);
                        self.points.push(Point::mixed(&[(&self.points[*a as usize], 1.0 - t), (&self.points[*b as usize], t)]));
                        d.push(0.0);
                        (self.points.len() - 1) as u32
                    });
                    ring.push(new);
                }
            }
            for side in [1.0, -1.0] {
                let part: Vec<u32> = ring.iter().copied().filter(|i| d[*i as usize] * side >= 0.0).collect();
                if part.len() > 2 {
                    faces.push(part);
                }
            }
        }
        self.faces = faces;
    }

    /// Cuts away where `far` is below zero.
    pub fn cut(&mut self, far: impl Fn(&Point) -> f64) {
        self.slice(&far);
        let points = &self.points;
        self.faces.retain(|f| f.iter().map(|i| far(&points[*i as usize])).sum::<f64>() > 1e-9);
        self.tidy();
    }

    /// Moves every point to where `f` puts it.
    pub fn shape(&mut self, f: impl Fn(&Point) -> Vec3) {
        for p in &mut self.points {
            let at = f(p);
            p.at = if p.skin.x == 0.0 { v(0.0, at.y, at.z) } else { v(at.x.max(0.0), at.y, at.z) };
        }
    }

    /// Evens the cloth out `rounds` times as far as `soft` says, 0 to 1: it spans hollows and lies
    /// smooth over what stands out.
    pub fn iron(&mut self, rounds: usize, soft: impl Fn(&Point) -> f64) {
        let k: Vec<f64> = self.points.iter().map(soft).collect();
        let edges = self.edges();
        let mut near: Vec<Vec<u32>> = vec![Vec::new(); self.points.len()];
        let mut rim = vec![false; self.points.len()];
        for ((a, b), faces) in &edges {
            near[*a as usize].push(*b);
            near[*b as usize].push(*a);
            let middle = [a, b].iter().all(|i| self.points[**i as usize].skin.x == 0.0);
            if faces.len() == 1 && !middle {
                (rim[*a as usize], rim[*b as usize]) = (true, true);
            }
        }
        near.iter_mut().for_each(|n| n.sort_unstable());
        for _ in 0..rounds {
            let old: Vec<Vec3> = self.points.iter().map(|p| p.at).collect();
            for i in (0..old.len()).filter(|i| k[*i] > 0.0 && !near[*i].is_empty() && !rim[*i]) {
                let line = self.points[i].skin.x == 0.0;
                let (sum, n) = near[i].iter().fold((Vec3::ZERO, 0.0), |(s, n), j| {
                    let w = if line && self.points[*j as usize].skin.x != 0.0 { 2.0 } else { 1.0 };
                    (s + old[*j as usize] * w, n + w)
                });
                let q = old[i].lerp(sum / n, 0.5 * k[i]);
                self.points[i].at = if line { v(0.0, q.y, q.z) } else { q };
            }
        }
    }

    /// Takes knots out of the net where `there` says so: edges shorter than `least` are drawn together,
    /// the shortest first, as long as the cloth stays one sheet.
    pub fn untie(&mut self, least: f64, there: impl Fn(&Point) -> bool) {
        let mut stuck: std::collections::HashSet<(u32, u32)> = std::collections::HashSet::new();
        loop {
            let edges = self.edges();
            let mut rim = vec![false; self.points.len()];
            for ((a, b), f) in &edges {
                if f.len() == 1 && ![a, b].iter().all(|i| self.points[**i as usize].skin.x == 0.0) {
                    (rim[*a as usize], rim[*b as usize]) = (true, true);
                }
            }
            let long = |e: &(u32, u32)| (self.points[e.0 as usize].skin - self.points[e.1 as usize].skin).len();
            let next = edges
                .keys()
                .filter(|e| !stuck.contains(*e) && [e.0, e.1].iter().all(|i| !rim[*i as usize] && there(&self.points[*i as usize])))
                .map(|e| (long(e), *e))
                .filter(|e| e.0 < least)
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let Some((_, (a, b))) = next else { break };
            // Whoever neighbours both must share a triangle with them, and no face may hold both apart.
            let beside = |i: u32| -> Vec<u32> { edges.keys().filter_map(|e| if e.0 == i { Some(e.1) } else if e.1 == i { Some(e.0) } else { None }).collect() };
            let near = beside(b);
            let good = beside(a).into_iter().filter(|c| near.contains(c)).all(|c| self.faces.iter().any(|f| f.len() == 3 && f.contains(&a) && f.contains(&b) && f.contains(&c)))
                && self.faces.iter().filter(|f| f.contains(&a) && f.contains(&b)).count() == edges[&(a, b)].len();
            let line = [a, b].map(|i| self.points[i as usize].skin.x == 0.0);
            if !good || (line[0] && line[1]) {
                stuck.insert((a, b));
                continue;
            }
            let (p, q) = (&self.points[a as usize], &self.points[b as usize]);
            let one = if line[0] { p.clone() } else if line[1] { q.clone() } else { Point::mixed(&[(p, 0.5), (q, 0.5)]) };
            self.points[a as usize] = one;
            for f in &mut self.faces {
                if f.contains(&b) {
                    f.iter_mut().filter(|i| **i == b).for_each(|i| *i = a);
                    f.dedup();
                    if f.len() > 1 && f[0] == f[f.len() - 1] { f.pop(); }
                }
            }
            self.faces.retain(|f| f.len() > 2);
        }
        self.tidy();
        self.outwards();
    }

    /// Lays the net out evenly over the skin where `soft` says so, 0 to 1. A body has knots of tiny faces
    /// where its form asks for them; cloth is woven the same everywhere.
    pub fn spread(&mut self, rounds: usize, soft: impl Fn(&Point) -> f64) {
        const KEEP: f64 = 0.75;
        let k: Vec<f64> = self.points.iter().map(soft).collect();
        let mut near: Vec<Vec<u32>> = vec![Vec::new(); self.points.len()];
        let mut rim = vec![false; self.points.len()];
        for ((a, b), faces) in &self.edges() {
            near[*a as usize].push(*b);
            near[*b as usize].push(*a);
            if faces.len() == 1 && ![a, b].iter().all(|i| self.points[**i as usize].skin.x == 0.0) {
                (rim[*a as usize], rim[*b as usize]) = (true, true);
            }
        }
        near.iter_mut().for_each(|n| n.sort_unstable());
        for round in 0..rounds {
            if round % 10 == 0 {
                self.outwards();
            }
            let old: Vec<(Vec3, f64, f64, f64)> = self.points.iter().map(|p| (p.skin, p.way, p.share, p.arm)).collect();
            for i in (0..old.len()).filter(|i| k[*i] > 0.0 && !near[*i].is_empty() && !rim[*i]) {
                let line = old[i].0.x == 0.0;
                let (mut sum, mut n) = ((Vec3::ZERO, 0.0, 0.0, 0.0), 0.0);
                for j in &near[i] {
                    let (o, w) = (&old[*j as usize], if line && old[*j as usize].0.x != 0.0 { 2.0 } else { 1.0 });
                    sum = (sum.0 + o.0 * w, sum.1 + o.1 * w, sum.2 + o.2 * w, sum.3 + o.3 * w);
                    n += w;
                }
                let (t, p) = (0.5 * k[i], &mut self.points[i]);
                // Along the skin freely, out of it hardly: a chest keeps its form.
                let step = (sum.0 / n - old[i].0) * t;
                let q = old[i].0 + step - p.out * (KEEP * step.dot(p.out));
                p.skin = if line { v(0.0, q.y, q.z) } else { q };
                if !line { p.way = old[i].1 + (sum.1 / n - old[i].1) * t }
                p.share = old[i].2 + (sum.2 / n - old[i].2) * t;
                p.arm = old[i].3 + (sum.3 / n - old[i].3) * t;
            }
        }
        for p in &mut self.points { p.at = p.skin }
        self.outwards();
    }

    /// Spans hollows where `soft` says so, 0 to 1: cloth that is pulled goes straight from one rise to the next and
    /// never deeper into the skin. An open edge spans as a cord does, from its own neighbours, and evens out along
    /// the skin too; the cloth beside it comes along.
    pub fn taut(&mut self, rounds: usize, soft: impl Fn(&Point) -> f64) {
        let k: Vec<f64> = self.points.iter().map(|p| if p.at.x > 0.0 { soft(p) } else { 0.0 }).collect();
        let mut near: Vec<Vec<u32>> = vec![Vec::new(); k.len()];
        for (a, b) in self.edges().keys() {
            if k[*a as usize] > 0.0 { near[*a as usize].push(*b) }
            if k[*b as usize] > 0.0 { near[*b as usize].push(*a) }
        }
        let mut rim: HashMap<u32, Vec<u32>> = HashMap::new();
        for (a, b) in self.rim() {
            rim.entry(a).or_default().push(b);
            rim.entry(b).or_default().push(a);
        }
        let mut edge = vec![false; k.len()];
        for (i, n) in rim {
            edge[i as usize] = true;
            near[i as usize] = if n.len() == 2 { n } else { Vec::new() };
        }
        near.iter_mut().for_each(|n| n.sort_unstable());
        let from: Vec<Vec3> = self.points.iter().map(|p| p.at).collect();
        for _ in 0..rounds {
            let old: Vec<Vec3> = self.points.iter().map(|p| p.at).collect();
            for (i, n) in near.iter().enumerate().filter(|(i, n)| k[*i] > 0.0 && !n.is_empty()) {
                let mean = |f: &dyn Fn(usize) -> Vec3| n.iter().fold(Vec3::ZERO, |s, j| s + f(*j as usize)) / n.len() as f64;
                let (mid, out) = (mean(&|j| old[j]), self.points[i].out);
                self.points[i].at = if edge[i] {
                    let q = old[i] + (mid - old[i]) * (0.5 * k[i]);
                    q - out * (q - from[i]).dot(out).min(0.0)
                } else {
                    let come = mean(&|j| old[j] - from[j]) * (0.92 * k[i]);
                    let up = (old[i] - from[i]).dot(out) + (mid - old[i]).dot(out).max(0.0) * k[i];
                    from[i] + come - out * come.dot(out) + out * up
                };
            }
        }
        self.shift_picture(&from);
    }

    /// Takes the picture along where points were moved over the cloth from these places, or it would be drawn out there.
    fn shift_picture(&mut self, from: &[Vec3]) {
        let moved: Vec<bool> = self.points.iter().zip(from).map(|(p, q)| (p.at - *q).len() > 1e-5).collect();
        let mut near: HashMap<u32, Vec<u32>> = HashMap::new();
        for (a, b) in self.edges().into_keys() {
            if moved[a as usize] { near.entry(a).or_default().push(b) }
            if moved[b as usize] { near.entry(b).or_default().push(a) }
        }
        let flat: Vec<[[f64; 2]; PANELS]> = self.points.iter().map(|p| p.flat).collect();
        for (i, mut n) in near {
            let i = i as usize;
            n.sort_unstable();
            let out = self.points[i].out;
            let e = out.cross(if out.y.abs() < 0.8 { Vec3::Y } else { Vec3::X }).normalized();
            let ways = [e, out.cross(e)];
            let on = |d: Vec3| ways.map(|w| d.dot(w));
            let go = on(self.points[i].at - from[i]);
            for k in 0..PANELS {
                // How the picture runs here, from the points round this one that lie in the same panel.
                let (mut m, mut r) = ([0.0; 3], [[0.0; 2]; 2]);
                for j in &n {
                    let j = *j as usize;
                    let (d, q) = (on(from[j] - from[i]), [0, 1].map(|c| flat[j][k][c] - flat[i][k][c]));
                    if q[0].hypot(q[1]) > 3.0 * d[0].hypot(d[1]) + 1e-6 { continue }
                    m = [m[0] + d[0] * d[0], m[1] + d[0] * d[1], m[2] + d[1] * d[1]];
                    for c in 0..2 { for w in 0..2 { r[c][w] += q[c] * d[w] } }
                }
                let det = m[0] * m[2] - m[1] * m[1];
                if det < 1e-3 * (m[0] + m[2]).powi(2) || det <= 0.0 { continue }
                for c in 0..2 {
                    let (a, b) = ((r[c][0] * m[2] - r[c][1] * m[1]) / det, (r[c][1] * m[0] - r[c][0] * m[1]) / det);
                    self.points[i].flat[k][c] = flat[i][k][c] + a * go[0] + b * go[1];
                }
            }
        }
    }

    /// Notes how far from the open edge points lie now, as far as `soft` says, 0 to 1.
    pub fn deepen(&mut self, soft: impl Fn(&Point) -> f64) {
        let k: Vec<f64> = self.points.iter().map(soft).collect();
        let edge: Vec<[Vec3; 2]> = self.rim().into_iter().filter(|(a, b)| k[*a as usize].max(k[*b as usize]) > 0.0).map(|(a, b)| [self.points[a as usize].at, self.points[b as usize].at]).collect();
        for (p, k) in self.points.iter_mut().zip(k).filter(|(_, k)| *k > 0.0) {
            let far = edge.iter().map(|[a, b]| { let d = *b - *a; let t = ((p.at - *a).dot(d) / d.dot(d).max(1e-12)).clamp(0.0, 1.0); (p.at - *a - d * t).len() }).fold(f64::MAX, f64::min);
            // Further in than a hand's breadth it does not matter.
            if far < 0.05 { p.deep += (far - p.deep) * k }
        }
    }

    /// Gives every point the bones of the skin it lies on now, as far as `soft` says, 0 to 1. A point that was moved
    /// along the skin would go on with the place it came from, and under an arm that turns a finger's breadth is much.
    pub fn follow(&mut self, net: &Net, soft: impl Fn(&Point) -> f64) {
        let own: Vec<f64> = self.points.iter().map(|p| if p.at.x > 0.0 { soft(p).clamp(0.0, 1.0) } else { 0.0 }).collect();
        let places: Vec<Vec3> = self.points.iter().zip(&own).filter(|(_, k)| **k > 0.0).map(|(p, _)| p.at).collect();
        let ground = Ground::new(&net.pos, net.faces.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]), &places);
        for (p, k) in self.points.iter_mut().zip(own).filter(|(_, k)| *k > 0.0) {
            if let Some((_, pull)) = ground.under(p.at, &net.skin) {
                p.pull.iter_mut().for_each(|e| e.1 *= 1.0 - k);
                p.pull.extend(pull.into_iter().map(|e| (e.0, e.1 * k)));
                p.gather();
            }
        }
    }

    /// Lays the picture smoothly over the cloth where `there` says so, from the way it lies all round:
    /// threads and stripes run on across a knot of the net as if it were not there.
    pub fn lay_picture(&mut self, rounds: usize, there: impl Fn(&Point) -> bool) {
        let free: Vec<bool> = self.points.iter().map(there).collect();
        let mut pull: HashMap<(u32, u32), f64> = HashMap::new();
        for f in &self.faces {
            for i in 1..f.len() - 1 {
                let t = [f[0], f[i], f[i + 1]];
                for k in 0..3 {
                    // Across from each corner, the more the wider it opens the less it holds.
                    let (o, a, b) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                    let p = |i: u32| self.points[i as usize].at;
                    let (u, w) = (p(a) - p(o), p(b) - p(o));
                    *pull.entry((a.min(b), a.max(b))).or_insert(0.0) += u.dot(w) / u.cross(w).len().max(1e-9);
                }
            }
        }
        let mut near: Vec<Vec<(u32, f64)>> = vec![Vec::new(); self.points.len()];
        let mut all: Vec<_> = pull.into_iter().collect();
        all.sort_unstable_by_key(|e| e.0);
        for ((a, b), w) in all {
            let w = w.clamp(0.05, 8.0);
            near[a as usize].push((b, w));
            near[b as usize].push((a, w));
        }
        for _ in 0..rounds {
            for i in (0..self.points.len()).filter(|i| free[*i] && !near[*i].is_empty()) {
                let line = self.points[i].skin.x == 0.0;
                let sum = near[i].iter().fold([0.0; 3], |s, (j, w)| { let p = &self.points[*j as usize]; let w = if line && p.skin.x != 0.0 { 2.0 * w } else { *w }; [s[0] + p.way * w, s[1] + p.share * w, s[2] + w] });
                let p = &mut self.points[i];
                // A little further than the mean, to be there sooner.
                if !line { p.way += 1.6 * (sum[0] / sum[2] - p.way) }
                p.share += 1.6 * (sum[1] / sum[2] - p.share);
            }
        }
    }

    /// Spreads each panel out flat, as a pattern for sewing is: no thread gets longer than another, so
    /// that a print is as large on a shoulder as on the back. `panel` sorts the faces and `start` says
    /// roughly where a point lies in one. The middle line stays straight.
    pub fn flatten(&mut self, panel: impl Fn(&[&Point]) -> usize, start: impl Fn(usize, &Point) -> [f64; 2]) {
        struct Face { n: [usize; 3], flat: [[f64; 2]; 3], much: f64 }
        let sorted: Vec<usize> = self.faces.iter().map(|f| panel(&f.iter().map(|i| &self.points[*i as usize]).collect::<Vec<_>>())).collect();
        for k in 0..PANELS {
            let mut faces: Vec<Face> = Vec::new();
            for f in self.faces.iter().zip(&sorted).filter(|(_, p)| **p == k).map(|(f, _)| f) {
                for i in 1..f.len() - 1 {
                    let n = [f[0], f[i], f[i + 1]].map(|i| i as usize);
                    let p = n.map(|i| self.points[i].at);
                    let (a, b) = (p[1] - p[0], p[2] - p[0]);
                    let (l, area) = (a.len(), a.cross(b).len());
                    if l < 1e-7 || area < 1e-10 { continue }
                    faces.push(Face { n, flat: [[0.0, 0.0], [l, 0.0], [a.dot(b) / l, area / l]], much: area.sqrt() });
                }
            }
            if faces.is_empty() { continue }
            let mut at: Vec<[f64; 2]> = self.points.iter().map(|p| start(k, p)).collect();
            // Panels are seen from outside, or their faces would have to turn over.
            let way: f64 = faces.iter().map(|f| { let q = f.n.map(|i| at[i]); ((q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0])).signum() * f.much }).sum::<f64>().signum();
            faces.iter_mut().for_each(|f| f.flat[2][1] *= way);
            let line: Vec<bool> = self.points.iter().map(|p| p.skin.x == 0.0).collect();
            let mean = |at: &[[f64; 2]]| { let (s, n) = faces.iter().flat_map(|f| f.n).fold((0.0, 0.0), |(s, n), i| (s + at[i][1], n + 1.0)); s / n };
            let high = mean(&at);
            let mut old = at.clone();
            for round in 0..140 {
                let mut sum = vec![[0.0_f64; 3]; at.len()];
                for f in &faces {
                    let q = f.n.map(|i| at[i]);
                    let mid = |p: &[[f64; 2]; 3]| [0, 1].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0);
                    let (c, d) = (mid(&q), mid(&f.flat));
                    let (mut re, mut im) = (0.0, 0.0);
                    for (q, x) in q.iter().zip(&f.flat) {
                        let (a, b) = ([q[0] - c[0], q[1] - c[1]], [x[0] - d[0], x[1] - d[1]]);
                        re += a[0] * b[0] + a[1] * b[1];
                        im += a[1] * b[0] - a[0] * b[1];
                    }
                    let l = re.hypot(im).max(1e-18);
                    let (re, im) = (re / l, im / l);
                    for (i, x) in f.n.iter().zip(&f.flat) {
                        let b = [x[0] - d[0], x[1] - d[1]];
                        let s = &mut sum[*i];
                        s[0] += f.much * (c[0] + re * b[0] - im * b[1]);
                        s[1] += f.much * (c[1] + im * b[0] + re * b[1]);
                        s[2] += f.much;
                    }
                }
                let swing = if round < 125 { 0.85 } else { 0.0 };
                for (((p, s), o), line) in at.iter_mut().zip(&sum).zip(&mut old).zip(&line).filter(|x| x.0.0.1[2] > 0.0) {
                    let go = [s[0] / s[2], s[1] / s[2]];
                    let new = [if *line { 0.0 } else { go[0] + swing * (p[0] - o[0]) }, go[1] + swing * (p[1] - o[1])];
                    (*o, *p) = (*p, new);
                }
            }
            let off = high - mean(&at);
            for f in &faces { for i in f.n { self.points[i].flat[k] = [at[i][0], at[i][1] + off] } }
        }
    }

    /// Edges that belong to one face alone, as that face runs, without the middle line.
    fn rim(&self) -> Vec<(u32, u32)> {
        let mut used: std::collections::HashSet<(u32, u32)> = std::collections::HashSet::new();
        let sides = |f: &[u32]| f.iter().copied().zip(f.iter().copied().cycle().skip(1)).take(f.len()).collect::<Vec<_>>();
        for f in &self.faces {
            used.extend(sides(f));
        }
        self.faces.iter().flat_map(|f| sides(f)).filter(|(a, b)| !used.contains(&(*b, *a)) && !(self.points[*a as usize].at.x == 0.0 && self.points[*b as usize].at.x == 0.0)).collect()
    }

    /// Evens an open edge out along itself: a cut runs from line to line of the net and would be ragged.
    pub fn even_edge(&mut self, rounds: usize, there: impl Fn(&Point) -> bool) {
        // Scraps that hang on by one side only stand out of the line.
        for _ in 0..3 {
            let rim: std::collections::HashSet<(u32, u32)> = self.rim().into_iter().collect();
            let before = self.faces.len();
            let points = &self.points;
            self.faces.retain(|f| {
                let open = (0..f.len()).filter(|i| rim.contains(&(f[*i], f[(i + 1) % f.len()]))).count();
                open + 1 < f.len() || !f.iter().all(|i| there(&points[*i as usize]))
            });
            if self.faces.len() == before {
                break;
            }
        }
        let mut near: HashMap<u32, Vec<u32>> = HashMap::new();
        for (a, b) in self.rim() {
            if there(&self.points[a as usize]) && there(&self.points[b as usize]) {
                near.entry(a).or_default().push(b);
                near.entry(b).or_default().push(a);
            }
        }
        let mut line: Vec<(u32, [u32; 2])> = near.into_iter().filter_map(|(i, n)| <[u32; 2]>::try_from(n).ok().map(|n| (i, n))).filter(|(i, _)| self.points[*i as usize].skin.x > 0.0).collect();
        line.sort_unstable();
        let from: Vec<Vec3> = self.points.iter().map(|p| p.at).collect();
        for step in 0..2 * rounds {
            // There and a little back, so that the opening does not grow.
            let by = if step % 2 == 0 { 0.50 } else { -0.46 };
            let to: Vec<Vec3> = line.iter().map(|(i, [a, b])| { let p = self.points[*i as usize].at; p + ((self.points[*a as usize].at + self.points[*b as usize].at) * 0.5 - p) * by }).collect();
            for ((i, _), q) in line.iter().zip(to) {
                self.points[*i as usize].at = q;
            }
        }
        // The next row comes along half the way, or the edge would fold over it.
        let on: std::collections::HashSet<u32> = line.iter().map(|(i, _)| *i).collect();
        let mut along: HashMap<u32, (Vec3, f64)> = HashMap::new();
        for f in &self.faces {
            for (k, a) in f.iter().enumerate() {
                let b = f[(k + 1) % f.len()];
                for (a, b) in [(*a, b), (b, *a)] {
                    if on.contains(&a) && !on.contains(&b) && from[b as usize].x > 0.0 {
                        let e = along.entry(b).or_insert((Vec3::ZERO, 0.0));
                        *e = (e.0 + self.points[a as usize].at - from[a as usize], e.1 + 1.0);
                    }
                }
            }
        }
        for (i, (by, n)) in along {
            self.points[i as usize].at = from[i as usize] + by * (0.5 / n);
        }
        // Where a face turned over all the same, its points stay where they were cut.
        for _ in 0..3 {
            let facing = |at: &dyn Fn(u32) -> Vec3, f: &[u32]| (1..f.len() - 1).fold(Vec3::ZERO, |n, k| n + (at(f[k]) - at(f[0])).cross(at(f[k + 1]) - at(f[0])));
            let over: Vec<u32> = self.faces.iter().filter(|f| { let (a, b) = (facing(&|i| from[i as usize], f), facing(&|i| self.points[i as usize].at, f)); a.dot(b) < 0.25 * a.len() * b.len() }).flat_map(|f| f.iter().copied()).collect();
            if over.is_empty() {
                break;
            }
            over.iter().for_each(|i| self.points[*i as usize].at = from[*i as usize]);
        }
    }

    /// The points along an open edge that starts on the middle line, or at an opening beside it, in
    /// front where `there` holds, in the order in which they follow each other to the back.
    pub fn edge(&self, there: impl Fn(&Point) -> bool) -> Vec<u32> {
        let mut next: HashMap<u32, u32> = HashMap::new();
        for (a, b) in self.rim() {
            if there(&self.points[a as usize]) && there(&self.points[b as usize]) {
                // Seen from outside an upper edge runs from right to left, from the back to the front.
                next.insert(b, a);
            }
        }
        let ends: std::collections::HashSet<u32> = next.values().copied().collect();
        let Some(first) = next.keys().filter(|i| !ends.contains(i)).min_by(|a, b| self.points[**a as usize].way.total_cmp(&self.points[**b as usize].way)) else { return Vec::new() };
        let mut out = vec![*first];
        while let Some(n) = next.get(out.last().expect("not empty")).filter(|_| out.len() <= next.len()) {
            out.push(*n);
        }
        out
    }

    /// Which way the cloth comes to a point of its edge.
    pub fn arrives(&self, row: &[u32]) -> Vec<Vec3> {
        let on: std::collections::HashSet<u32> = row.iter().copied().collect();
        let mut from: HashMap<u32, Vec3> = HashMap::new();
        for f in self.faces.iter().filter(|f| f.iter().any(|i| on.contains(i))) {
            for i in f.iter().filter(|i| on.contains(i)) {
                for o in f.iter().filter(|o| !on.contains(o)) {
                    *from.entry(*i).or_insert(Vec3::ZERO) += (self.points[*i as usize].at - self.points[*o as usize].at).normalized();
                }
            }
        }
        row.iter().map(|i| from.get(i).map_or(Vec3::Y, |d| if self.points[*i as usize].at.x == 0.0 { v(0.0, d.y, d.z) } else { *d }.normalized())).collect()
    }

    /// Goes on from an edge with one more row of points, above it seen from outside.
    pub fn grow(&mut self, row: &[u32], next: Vec<Point>) -> Vec<u32> {
        let first = self.points.len() as u32;
        self.points.extend(next);
        let new: Vec<u32> = (0..row.len() as u32).map(|i| first + i).collect();
        for i in 0..row.len() - 1 {
            self.faces.push(vec![row[i], row[i + 1], new[i + 1], new[i]]);
        }
        new
    }

    /// Lifts it off what it lies on.
    pub fn raise(&mut self, by: f64) { self.raise_as(|_| by) }

    /// The same by as much as `by` says for each point.
    pub fn raise_as(&mut self, by: impl Fn(&Point) -> f64) {
        let mut sum = vec![Vec3::ZERO; self.points.len()];
        for f in &self.faces {
            let p: Vec<Vec3> = f.iter().map(|i| self.points[*i as usize].at).collect();
            let n = (1..p.len() - 1).fold(Vec3::ZERO, |a, i| a + (p[i] - p[0]).cross(p[i + 1] - p[0]));
            f.iter().for_each(|i| sum[*i as usize] += n);
        }
        for (p, n) in self.points.iter_mut().zip(sum) {
            let q = p.at + n.normalized() * by(p);
            p.at = if p.at.x == 0.0 { v(0.0, q.y, q.z) } else { q };
        }
    }

    /// Gives the cloth an inside of its own where `there` holds for a whole face, `thick` behind it.
    /// Call it after [`Cloth::hem`].
    pub fn line(&mut self, thick: f64, there: impl Fn(&Point) -> bool) {
        let mut sum = vec![Vec3::ZERO; self.points.len()];
        for f in &self.faces[..self.outer] {
            let p: Vec<Vec3> = f.iter().map(|i| self.points[*i as usize].at).collect();
            let n = (1..p.len() - 1).fold(Vec3::ZERO, |a, i| a + (p[i] - p[0]).cross(p[i + 1] - p[0]));
            f.iter().for_each(|i| sum[*i as usize] += n);
        }
        let mut inside: HashMap<u32, u32> = HashMap::new();
        for n in 0..self.outer {
            if !self.faces[n].iter().all(|i| there(&self.points[*i as usize])) {
                continue;
            }
            let back: Vec<u32> = self.faces[n]
                .clone()
                .into_iter()
                .rev()
                .map(|i| {
                    *inside.entry(i).or_insert_with(|| {
                        let p = &self.points[i as usize];
                        let q = crate::garment::Point { at: p.at - sum[i as usize].normalized() * thick, ..p.clone() };
                        self.points.push(q);
                        (self.points.len() - 1) as u32
                    })
                })
                .collect();
            self.faces.push(back);
        }
    }

    /// Turns all open edges in: cloth has thickness, and what is seen of its inside is lined.
    /// `deep` says how far the lining goes back from an edge.
    /// How many metres of cloth lie between the neck and a place of the trunk, by the way round it and by its share
    /// of the height of the skin below. A print has to go by that: over shoulders and under a bust the same share is
    /// a longer way. And how high the cloth lies there, for what runs level all round, as stripes do.
    pub fn down(&self) -> impl Fn(f64, f64) -> [f64; 2] + use<> {
        const TURNS: usize = 32;
        const ROWS: usize = 44;
        const ENDS: [f64; 2] = [0.985, 0.600];
        let row = |s: f64| (ENDS[0] - s) / (ENDS[0] - ENDS[1]) * (ROWS - 1) as f64;
        let mut table = vec![[[0.0_f64; 2]; ROWS]; TURNS];
        for (k, col) in table.iter_mut().enumerate() {
            let a = std::f64::consts::PI * k as f64 / (TURNS - 1) as f64;
            // The mean of what lies near, by how far off it is.
            let mut at = vec![[0.0_f64; 3]; ROWS];
            for p in self.points.iter().filter(|p| p.arm < 0.03 && (p.way - a).abs() < 0.50) {
                let r = row(p.share);
                for j in (r - 2.0).ceil().max(0.0) as usize..=((r + 2.0).max(0.0) as usize).min(ROWS - 1) {
                    let w = (-((r - j as f64) / 0.9).powi(2) - ((p.way - a) / 0.22).powi(2)).exp();
                    at[j] = [at[j][0] + w * p.at.x.hypot(p.at.z), at[j][1] + w * p.at.y, at[j][2] + w];
                }
            }
            let mut last: Option<[f64; 2]> = None;
            let mut sum = 0.0;
            for (j, [r, y, w]) in at.into_iter().enumerate() {
                if w > 1e-4 {
                    let now = [r / w, y / w];
                    if let Some(l) = last { sum += (now[0] - l[0]).hypot(now[1] - l[1]) }
                    last = Some(now);
                }
                col[j] = [sum, last.map_or(f64::NAN, |l| l[1])];
            }
            // Above the first of it nothing is known of its height.
            let first = col.iter().find(|c| c[1].is_finite()).map_or(0.0, |c| c[1]);
            col.iter_mut().filter(|c| !c[1].is_finite()).for_each(|c| c[1] = first);
        }
        // From one side to the other it goes evenly.
        for _ in 0..6 {
            let old = table.clone();
            for (i, col) in table.iter_mut().enumerate() {
                let (a, b) = (&old[i.saturating_sub(1)], &old[(i + 1).min(TURNS - 1)]);
                for (j, c) in col.iter_mut().enumerate() { *c = [0, 1].map(|k| 0.5 * c[k] + 0.25 * (a[j][k] + b[j][k])) }
            }
        }
        move |a, s| {
            let (x, y) = ((a.abs() / std::f64::consts::PI).min(1.0) * (TURNS - 1) as f64, row(s).clamp(0.0, (ROWS - 1) as f64));
            let (i, j) = ((x as usize).min(TURNS - 2), (y as usize).min(ROWS - 2));
            let (f, g) = (x - i as f64, y - j as f64);
            [0, 1].map(|k| { let col = |i: usize| table[i][j][k] * (1.0 - g) + table[i][j + 1][k] * g; col(i) * (1.0 - f) + col(i + 1) * f })
        }
    }

    pub fn hem(&mut self, thick: f64, deep: impl Fn(&Point) -> f64) {
        let rim = self.rim();
        self.outer = self.faces.len();
        let mut sum = vec![Vec3::ZERO; self.points.len()];
        for f in &self.faces {
            let p: Vec<Vec3> = f.iter().map(|i| self.points[*i as usize].at).collect();
            let n = (1..p.len() - 1).fold(Vec3::ZERO, |a, i| a + (p[i] - p[0]).cross(p[i + 1] - p[0]));
            f.iter().for_each(|i| sum[*i as usize] += n);
        }
        // The way back into the cloth from each point of an edge.
        let mut back: HashMap<u32, Vec3> = HashMap::new();
        for (a, b) in &rim {
            let (p, q) = (self.points[*a as usize].at, self.points[*b as usize].at);
            for i in [a, b] {
                *back.entry(*i).or_insert(Vec3::ZERO) += sum[*i as usize].normalized().cross(q - p);
            }
        }
        let mut lined: HashMap<u32, [u32; 2]> = HashMap::new();
        let mut order: Vec<u32> = back.keys().copied().collect();
        order.sort_unstable();
        for i in order {
            let p = self.points[i as usize].clone();
            let line = p.at.x == 0.0;
            let flat = |d: Vec3| if line { v(0.0, d.y, d.z) } else { d };
            let (n, d) = (flat(sum[i as usize]).normalized(), flat(back[&i]).normalized());
            let far = deep(&p);
            let make = |at: Vec3| Point { at: if line { v(0.0, at.y, at.z) } else { v(at.x.max(0.0), at.y, at.z) }, ..p.clone() };
            let (one, two) = (make(p.at - n * thick), make(p.at - n * (thick + 0.0010 + 0.14 * far) + d * far));
            self.points.extend([one, two]);
            let k = self.points.len() as u32;
            lined.insert(i, [k - 2, k - 1]);
        }
        for (a, b) in rim {
            let ([a1, a2], [b1, b2]) = (lined[&a], lined[&b]);
            self.faces.push(vec![b, a, a1, b1]);
            self.faces.push(vec![b1, a1, a2, b2]);
        }
    }

    /// The finished left half. `kind` sorts the faces, told whether one is lining, and `uv` gives
    /// every corner its place in the picture for the kind of its face.
    pub fn mesh(&self, kind: impl Fn(&[&Point], bool) -> u8, uv: impl Fn(u8, &Point) -> Uv) -> Mesh {
        let mut m = Mesh::default();
        let mut twins: HashMap<(u32, u8), u32> = HashMap::new();
        for (n, f) in self.faces.iter().enumerate() {
            let k = kind(&f.iter().map(|i| &self.points[*i as usize]).collect::<Vec<_>>(), n >= self.outer);
            let ids: Vec<u32> = f
                .iter()
                .map(|i| {
                    *twins.entry((*i, k)).or_insert_with(|| {
                        let p = &self.points[*i as usize];
                        m.skin.push(pack(p.pull.clone()));
                        m.vert(p.at, uv(k, p))
                    })
                })
                .collect();
            let n = ids.len();
            if n == 3 {
                m.tri(ids[0], ids[1], ids[2]);
            } else {
                // More corners than four come from a cut: split them from the first one.
                m.quad(ids[0], ids[1], ids[2], ids[3]);
                (3..n - 1).for_each(|i| m.tri(ids[0], ids[i], ids[i + 1]));
            }
        }
        m
    }
}
