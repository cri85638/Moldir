//! What holds a cloth together, in the measure of a laboratory: threads across and along that give way
//! by so much for so much pull, the slant between them, and folds that want to lie flat. A net of
//! triangles stands for it; how wide its meshes are changes how finely it is drawn, not how it falls.
//!
//! Threads are the strains of each triangle along the cloth's own two ways (Müller and others, "Strain
//! based dynamics", 2014); folds are the bending of flat plates (Bergou and others, "A quadratic bending
//! model for inextensible surfaces", 2006). Both are solved as in "XPBD" (Macklin and Müller, 2016).

use crate::sim::F;
use std::collections::HashMap;

const NONE: u32 = u32::MAX;

/// How a cloth feels in the hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feel {
    /// Kilograms a square metre weighs.
    pub weight: f32,
    /// Newtons a metre's breadth of it asks for to be drawn to twice its length: across, along (as it
    /// hangs) and aslant.
    pub weft: f32,
    pub warp: f32,
    pub slant: f32,
    /// How hard it is to bend, in millionths of a newton metre.
    pub bend: f32,
    /// How thick it is, in metres, and how it rubs on what it lies on, 0 to 1.
    pub thick: f32,
    pub rub: f32,
    /// How much the air holds it.
    pub air: f32,
    /// How much of the form it was cut and sewn in it keeps, 0 (falls flat) to 1.
    pub mold: f32,
    /// How much longer its threads are than the cut asks for, along limbs and trunk and round them: the
    /// fullness that makes folds.
    pub full: [f32; 2],
}

/// A triangle of cloth: its corners, how its sides lie along weft and warp at rest, and its size.
#[derive(Debug, Clone, Copy)]
pub struct Patch {
    pub at: [u32; 3],
    /// Two rows that make sides into threads: `across = e1 * a + e2 * c`, `along = e1 * b + e2 * d`.
    way: [f32; 4],
    pub size: f32,
}

/// Two triangles that share a side, and how far from flat they are at rest.
#[derive(Debug, Clone, Copy)]
pub struct Fold {
    at: [u32; 4],
    k: [f32; 4],
    size: f32,
    still: f32,
    /// How many times harder it is than the cloth itself: what has been pressed in stays.
    hard: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Weft {
    pub patches: Vec<Patch>,
    pub folds: Vec<Fold>,
    /// One over the mass of each point; nothing for what is held.
    pub light: Vec<f32>,
    /// What stays the same from step to step, for steps of that length: what every fold gives way by, and the
    /// slant of every patch.
    ready: (f32, Vec<f32>, Vec<f32>),
}

fn cot(a: F, b: F) -> f32 {
    a.dot(b) / a.cross(b).len().max(1e-9)
}

impl Weft {
    /// Ties a net together. `along` is the way the warp runs at a place, `full` how much longer threads are
    /// in a face of some size, across and along; `held` are points that do not move by themselves.
    pub fn new(rest: &[F], tris: &[[u32; 3]], feel: &Feel, held: impl Fn(usize) -> bool, along: impl Fn(F) -> F, full: impl Fn([u32; 3], f32) -> [f32; 2]) -> Self {
        let mut patches = Vec::with_capacity(tris.len());
        let mut mass = vec![0.0_f32; rest.len()];
        for t in tris {
            let p = t.map(|i| rest[i as usize]);
            let (e1, e2) = (p[1] - p[0], p[2] - p[0]);
            let n = e1.cross(e2);
            let size = 0.5 * n.len();
            for i in t { mass[*i as usize] += size / 3.0 }
            if size < 1e-7 || t.iter().all(|i| held(*i as usize)) { continue }
            let n = n.unit();
            let mid = (p[0] + p[1] + p[2]) * (1.0 / 3.0);
            let up = along(mid);
            let up = up - n * up.dot(n);
            let up = if up.len() < 0.15 { let z = F([0.0, 0.0, 1.0]); (z - n * z.dot(n)).unit() } else { up.unit() };
            let side = up.cross(n);
            let [fu, fv] = full(*t, (2.0 * size).sqrt());
            let (a, b, c, d) = (e1.dot(side) * fu, e2.dot(side) * fu, e1.dot(up) * fv, e2.dot(up) * fv);
            let det = a * d - b * c;
            if det.abs() < 1e-9 { continue }
            patches.push(Patch { at: *t, way: [d / det, -b / det, -c / det, a / det], size });
        }
        let mut sides: HashMap<(u32, u32), (u32, u32)> = HashMap::with_capacity(2 * tris.len());
        let mut keys = Vec::with_capacity(2 * tris.len());
        for t in tris {
            for (a, b, c) in [(t[0], t[1], t[2]), (t[1], t[2], t[0]), (t[2], t[0], t[1])] {
                let k = (a.min(b), a.max(b));
                match sides.get_mut(&k) {
                    Some(e) => if e.1 == NONE { e.1 = c },
                    None => { sides.insert(k, (c, NONE)); keys.push(k) }
                }
            }
        }
        let mut folds = Vec::with_capacity(keys.len());
        for k in keys {
            let (c, d) = sides[&k];
            if d == NONE || c == d || [k.0, k.1, c, d].iter().all(|i| held(*i as usize)) { continue }
            let [a, b, c_, d_] = [k.0, k.1, c, d].map(|i| rest[i as usize]);
            let (e0, e1, e2, e3, e4) = (b - a, c_ - a, d_ - a, c_ - b, d_ - b);
            let (s1, s2) = (0.5 * e0.cross(e1).len(), 0.5 * e0.cross(e2).len());
            if s1 < 2e-7 || s2 < 2e-7 { continue }
            let (c1, c2, c3, c4) = (cot(e0, e1), cot(e0, e2), cot(e0 * -1.0, e3), cot(e0 * -1.0, e4));
            let w = [c3 + c4, c1 + c2, -c1 - c3, -c2 - c4];
            // Needles would be stiffer than anything.
            if w.iter().any(|c| c.abs() > 12.0) { continue }
            let q = a * w[0] + b * w[1] + c_ * w[2] + d_ * w[3];
            // Beyond a right angle or so it is a crease that somebody has pressed.
            let turn = e0.cross(e1).unit().dot(e2.cross(e0).unit());
            let pressed = turn < 0.55;
            folds.push(Fold { at: [k.0, k.1, c, d], k: w, size: s1 + s2, still: q.len() * if pressed { 1.0 } else { feel.mold }, hard: if pressed { 4.0 } else { 1.0 } });
        }
        let mean = mass.iter().sum::<f32>() / mass.iter().filter(|m| **m > 0.0).count().max(1) as f32;
        let light = mass.iter().enumerate().map(|(i, m)| if held(i) { 0.0 } else { 1.0 / (feel.weight * m.clamp(0.25 * mean, 4.0 * mean)).max(1e-9) }).collect();
        Self { patches, folds, light, ready: Default::default() }
    }

    /// Works out once what all steps of that length share.
    fn get_ready(&mut self, feel: &Feel, h: f32) {
        if self.ready.0.to_bits() == h.to_bits() { return }
        let h2 = 1.0 / (h * h);
        let folds = self.folds.iter().map(|f| {
            let w = f.at.map(|i| self.light[i as usize]);
            let stiff = 3.0e-6 * feel.bend * f.hard / f.size;
            (0..4).map(|j| w[j] * f.k[j] * f.k[j]).sum::<f32>() + h2 / stiff
        });
        self.ready = (h, folds.collect(), self.patches.iter().map(|p| h2 / (feel.slant * p.size)).collect());
    }

    /// One small step of `h` seconds: every thread and fold pulls once. `feel` is the same every time.
    pub fn pull(&mut self, x: &mut [F], feel: &Feel, h: f32) {
        self.get_ready(feel, h);
        let h2 = 1.0 / (h * h);
        for (f, sum) in self.folds.iter().zip(&self.ready.1) {
            let i = f.at.map(|i| i as usize);
            let w = i.map(|i| self.light[i]);
            let q = x[i[0]] * f.k[0] + x[i[1]] * f.k[1] + x[i[2]] * f.k[2] + x[i[3]] * f.k[3];
            let l = q.len();
            if l < 1e-7 { continue }
            let go = q * ((f.still - l) / (sum * l));
            for j in 0..4 { x[i[j]] += go * (f.k[j] * w[j]) }
        }
        for (p, slant) in self.patches.iter().zip(&self.ready.2) {
            let i = p.at.map(|i| i as usize);
            let w = i.map(|i| self.light[i]);
            let [a, b, c, d] = p.way;
            // The slant first, then along, then across.
            {
                let (e1, e2) = (x[i[1]] - x[i[0]], x[i[2]] - x[i[0]]);
                let (u, v) = (e1 * a + e2 * c, e1 * b + e2 * d);
                let (g1, g2) = (v * a + u * b, v * c + u * d);
                let g0 = (g1 + g2) * -1.0;
                let sum = w[0] * g0.dot(g0) + w[1] * g1.dot(g1) + w[2] * g2.dot(g2) + slant;
                let go = -u.dot(v) / sum;
                x[i[0]] += g0 * (w[0] * go);
                x[i[1]] += g1 * (w[1] * go);
                x[i[2]] += g2 * (w[2] * go);
            }
            for (a, c, k) in [(b, d, feel.warp), (a, c, feel.weft)] {
                let (e1, e2) = (x[i[1]] - x[i[0]], x[i[2]] - x[i[0]]);
                let u = e1 * a + e2 * c;
                let l = u.len();
                if l < 1e-6 { continue }
                let off = l - 1.0;
                // Pressed together it gives way sideways before its threads do; drawn far they lock.
                let k = if off < 0.0 { 0.12 * k } else { k * (1.0 + (off * 7.0).powi(2)) };
                let sum = w[0] * (a + c) * (a + c) + w[1] * a * a + w[2] * c * c + h2 / (k * p.size);
                let go = u * (-off / (sum * l));
                x[i[0]] -= go * (w[0] * (a + c));
                x[i[1]] += go * (w[1] * a);
                x[i[2]] += go * (w[2] * c);
            }
        }
    }

    /// How far each triangle is drawn, across and along: 0 as it was cut, 0.1 a tenth longer.
    pub fn drawn<'a>(&'a self, x: &'a [F]) -> impl Iterator<Item = (&'a Patch, [f32; 2])> + 'a {
        self.patches.iter().map(|p| {
            let i = p.at.map(|i| i as usize);
            let (e1, e2) = (x[i[1]] - x[i[0]], x[i[2]] - x[i[0]]);
            let [a, b, c, d] = p.way;
            (p, [(e1 * a + e2 * c).len() - 1.0, (e1 * b + e2 * d).len() - 1.0])
        })
    }
}
