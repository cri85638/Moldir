//! Clothes in motion, for whoever shows a figure that moves: the light nets go on by a moment at a time, and
//! every garment is told as it would lie at rest. Whoever shows it lets its bones carry it from there, as
//! they carry the skin, so that what comes a little late is only the swing of the cloth and never its place.

use super::{carried, joined, near_cloth, off, ways, Boxes, Plan, Sim, World, F, LIGHT};
use crate::mesh::{Mesh, Skin};
use crate::model::Model;

/// Seconds that one small step may take.
const STEP: f32 = 1.0 / 360.0;
/// As far as the body may get between two looks at what the cloth touches, and as many looks as there may be
/// for one answer. Whoever asks seldom would otherwise see an arm leap out of its sleeve.
const LEAP: f32 = 0.04;
const LOOKS: usize = 5;
/// The least time between two looks, in seconds.
const BLINK: f32 = 1.0 / 60.0;
/// The most that a normal is turned from where it looks at rest.
const TURN: f32 = 1.1;

/// One piece as it is shown.
struct Piece {
    part: usize,
    rest: Vec<F>,
    skin: Vec<Skin>,
    nrm: Vec<F>,
    tris: Vec<[u32; 3]>,
    /// Corners that share a normal, by the first of them, and which way each of those looks at rest.
    twin: Vec<u32>,
    way: Vec<F>,
}

pub struct Live {
    /// The garments as they are cut, which follow, and the light nets that fall.
    sim: Sim,
    light: Sim,
    holds: Vec<super::Hold>,
    pieces: Vec<Piece>,
    /// Where the bones were.
    was: Vec<[f32; 12]>,
    /// The garment whose lower end is tucked into a skirt, and which of its points and how far.
    tucked: Option<(usize, Vec<(usize, f32)>)>,
}

fn sums(x: &[F], tris: &[[u32; 3]], twin: &[u32]) -> Vec<F> {
    let mut n = vec![F::default(); x.len()];
    for t in tris {
        let p = t.map(|i| x[i as usize]);
        let d = (p[1] - p[0]).cross(p[2] - p[0]);
        for i in t { n[twin[*i as usize] as usize] += d }
    }
    n
}

impl Piece {
    fn new(part: usize, g: &Mesh) -> Self {
        let rest: Vec<F> = g.pos.iter().map(|p| F::of(*p)).collect();
        let nrm: Vec<F> = g.nrm.iter().map(|n| F::of(*n)).collect();
        // Not over an edge that is sharp.
        let twin = joined(&rest, |i| { let n = nrm[i].0.map(|c| (c * 6.0).round() as i32 + 8); n[0] + 32 * n[1] + 1024 * n[2] });
        let tris: Vec<[u32; 3]> = g.triangles().collect();
        let way = sums(&rest, &tris, &twin);
        Self { part, rest, skin: g.skin.clone(), nrm, tris, twin, way }
    }

    /// Adds its places and normals to `out`, as they would be at rest for the bones to carry them to `x`.
    fn told(&self, x: &[F], bones: &[[f32; 12]], out: &mut Vec<f32>) {
        let mut s = Vec::new();
        carried(&self.rest, &self.skin, bones, &mut s);
        let back = |i: usize| {
            let d = x[i] - s[i];
            if d.dot(d) < 1e-12 { return self.rest[i] }
            let mut m = [0.0_f32; 9];
            for (b, w) in self.skin[i] {
                if w > 0.0 { let r = &bones[b as usize]; for (k, j) in [0, 1, 2, 4, 5, 6, 8, 9, 10].into_iter().enumerate() { m[k] += w * r[j] } }
            }
            let (a, b, c) = (F([m[0], m[3], m[6]]), F([m[1], m[4], m[7]]), F([m[2], m[5], m[8]]));
            let (bc, ca, ab) = (b.cross(c), c.cross(a), a.cross(b));
            let det = a.dot(bc);
            // Where a joint has folded the cloth together there is no way back.
            if det.abs() < 0.15 { return self.rest[i] }
            self.rest[i] + F([bc.dot(d) / det, ca.dot(d) / det, ab.dot(d) / det])
        };
        let p: Vec<F> = (0..x.len()).map(back).collect();
        let now = sums(&p, &self.tris, &self.twin);
        out.extend(p.iter().flat_map(|p| p.0));
        for i in 0..p.len() {
            let t = self.twin[i] as usize;
            let (from, to, n) = (self.way[t], now[t], self.nrm[i]);
            let size = from.len() * to.len();
            let axis = from.cross(to) * (1.0 / size.max(1e-20));
            let sin = axis.len();
            let n = if sin < 1e-5 { n } else {
                // What is folded right over or crushed shows no side for sure: there it turns back, or it would flicker.
                let a = sin.atan2(from.dot(to) / size);
                let a = if a < TURN { a } else { TURN * (std::f32::consts::PI - a) / (std::f32::consts::PI - TURN) } * (2.0 * to.len() / from.len()).min(1.0);
                let (axis, (s, c)) = (axis * (1.0 / sin), a.sin_cos());
                n * c + axis.cross(n) * s + axis * (axis.dot(n) * (1.0 - c))
            };
            out.extend(n.0);
        }
    }
}

/// Where the bones of a figure take its places at rest when it stands in a pose: three rows for each.
pub fn bones(m: &Model, pose: &crate::pose::Pose) -> Vec<[f32; 12]> {
    let (spin, at) = m.stance(pose);
    super::rows(m, &spin, &at)
}

impl Live {
    /// The clothes of a figure at rest, ready to fall; `skin` is what they fall on.
    pub fn new(rest: &Model, skin: &Mesh, feel: &dyn Fn(&str) -> super::Feel) -> Option<Self> {
        let sim = Sim::new(rest, &Plan { skin, feel })?;
        let (light, holds) = sim.lighter(LIGHT);
        let pieces = sim.sheets.iter().map(|c| c.part).chain(sim.riders.iter().map(|r| r.part)).map(|p| Piece::new(p, &rest.parts[p].mesh)).collect();
        let tucked = Self::tucked(&sim);
        Some(Self { sim, light, holds, pieces, was: Vec::new(), tucked })
    }

    /// What of a top lies inside of a skirt at rest. No one sees it, so it can keep well away from it.
    fn tucked(sim: &Sim) -> Option<(usize, Vec<(usize, f32)>)> {
        let top = sim.sheets.iter().position(|c| c.name == "top")?;
        let skirt = sim.sheets.iter().find(|c| c.name == "skirt")?;
        let high = skirt.rest.iter().map(|p| p.0[1]).fold(f32::MIN, f32::max);
        let (nrm, boxes) = (ways(&skirt.rest, &skirt.outer), Boxes::new(&skirt.rest, &skirt.outer, 0.045));
        let inside = |p: F| near_cloth(&boxes, &skirt.rest, &skirt.outer, p, 0.045).is_some_and(|t| off(&skirt.rest, &nrm, skirt.outer[t as usize], p).2 < 0.0);
        let all: Vec<(usize, f32)> = sim.sheets[top].rest.iter().enumerate().filter(|(_, p)| p.0[1] < high - 0.010 && inside(**p)).map(|(i, p)| (i, 0.008 * super::ease(high - 0.010, high - 0.030, p.0[1]))).collect();
        (!all.is_empty()).then_some((top, all))
    }

    /// The number of each part that moves, and how many corners it has.
    pub fn pieces(&self) -> Vec<(usize, usize)> {
        self.pieces.iter().map(|p| (p.part, p.rest.len())).collect()
    }

    /// Everything goes on by `dt` seconds, to where the bones are now. Gives all pieces, one after the other,
    /// each with three numbers for the place of every corner and then three for its normal.
    pub fn step(&mut self, bones: &[[f32; 12]], dt: f32, wind: [f32; 3], floor: f32) -> Vec<f32> {
        // A figure that is suddenly somewhere else has not flown there.
        let far = self.was.first().zip(bones.first()).is_none_or(|(a, b)| (F([a[3], a[7], a[11]]) - F([b[3], b[7], b[11]])).len() > 0.5);
        if self.was.len() != bones.len() || far {
            self.light.start(bones);
            self.light.gather();
        } else if dt > 0.0 {
            let dt = dt.min(1.0 / 20.0);
            self.light.world = World { wind: F(wind), floor };
            let (mut to, mut most) = (Vec::new(), 0.0_f32);
            for c in &self.light.sheets {
                carried(&c.rest, &c.skin, bones, &mut to);
                most = to.iter().zip(&c.s).map(|(a, b)| (*a - *b).len()).fold(most, f32::max);
            }
            let looks = ((most / LEAP).ceil() as usize).clamp(1, LOOKS);
            // Each of them gives the cloth time to follow, or it would be torn along.
            let dt = dt.max(looks as f32 * BLINK);
            self.light.steps = (dt / STEP / looks as f32).ceil().max(2.0) as usize;
            for k in 1..=looks {
                let u = k as f32 / looks as f32;
                let way: Vec<[f32; 12]> = if k == looks { bones.to_vec() } else { self.was.iter().zip(bones).map(|(a, b)| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)).collect() };
                self.light.step(&way, dt / looks as f32);
            }
        }
        self.was = bones.to_vec();
        self.light.look_again();
        self.sim.trail(&self.light, &self.holds, bones);
        if let Some((k, all)) = &self.tucked {
            let c = &mut self.sim.sheets[*k];
            let out = ways(&c.x, &c.outer);
            for (i, d) in all { c.x[*i] -= out[*i] * *d }
        }
        let mut out = Vec::with_capacity(6 * self.pieces.iter().map(|p| p.rest.len()).sum::<usize>());
        for ((_, x), p) in self.sim.placed(false).into_iter().zip(&self.pieces) { p.told(&x, bones, &mut out) }
        out
    }

    /// How tightly every corner of all pieces is held, in the order of [`Self::pieces`]: below 0 it is slack, 1
    /// is as much as anybody bears, and -9 stands for what is sewn on and has no pull of its own.
    pub fn tight(&self) -> Vec<f32> {
        let own: Vec<Vec<f32>> = self.light.sheets.iter().zip(&self.holds).map(|(l, h)| h.shares(&l.pulled().0)).collect();
        let mut out: Vec<f32> = self.sim.sheets.iter().zip(&own).flat_map(|(c, t)| c.of.iter().map(|i| t[*i as usize])).collect();
        out.extend(self.sim.riders.iter().flat_map(|r| r.rest.iter().map(|_| -9.0)));
        out
    }

    /// How every garment fits at this moment.
    pub fn fits(&self) -> Vec<super::Fit> {
        self.light.fits()
    }
}
