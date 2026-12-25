//! Hair as artists build it: a cap close to the skull and over it tapered locks that start at the
//! crown, follow the head, then fall. Lengths are in head heights, like the head.

use crate::head::Head;
use crate::mesh::{lookup, mix, ramp, smooth, spline3, v, Mesh};
use crate::paint::{edge, hash, mix3, noise, times, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// The rounded volume the hair lies on, a little larger than the skull.
pub(crate) const MID: Vec3 = Vec3 { x: 0.0, y: 0.60, z: -0.335 };
const RADII: [f64; 4] = [0.371, 0.402, 0.447, 0.441];
/// Head heights per unit of `d` below the widest line of the head.
const DROP: f64 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bangs {
    None,
    /// Even locks down to the brows.
    Straight,
    /// Combed to one side.
    Swept,
    /// Open in the middle.
    Parted,
    /// Separate sharp points of uneven length.
    Spiky,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tails {
    None,
    Twin,
    /// Twin tails low, resting on the shoulders.
    LowTwin,
    Pony,
    Buns,
}

/// Hair in parts that change on their own: fringe, sides, back, tied hair, and any extra locks.
/// Lengths are in head heights below the middle of the head.
#[derive(Debug, Clone)]
pub struct Hair {
    pub color: Rgb,
    /// Colour the tips fade to.
    pub tips: Rgb,
    /// Strength of the painted ring of light, 0 to 1.
    pub shine: f64,
    /// Extra room between skull and hair.
    pub volume: f64,
    pub bangs: Bangs,
    /// Length and width of the fringe locks, and degrees they are combed to the character's left.
    pub bang_length: f64,
    pub bang_width: f64,
    pub bang_sweep: f64,
    /// How far the locks beside the face fall, and how wide they are.
    pub sides: f64,
    pub side_width: f64,
    /// The back: 0.45 is a short cut, 0.75 a bob, 2.5 reaches the waist.
    pub back: f64,
    pub back_width: f64,
    pub tails: Tails,
    pub tail_length: f64,
    pub tail_width: f64,
    /// Up or down on the head, in head heights.
    pub tail_y: f64,
    /// 0 smooth and combed, 1 wild and spiky.
    pub spiky: f64,
    /// Tips turn in (positive) or out (negative).
    pub curl: f64,
    /// Waves along long locks, 0 to 1.
    pub wave: f64,
    /// A single stray lock standing on the crown.
    pub ahoge: bool,
    pub seed: i64,
    pub extra: Vec<Extra>,
    /// Hair drawn after a picture; it takes the place of every generated lock.
    pub traced: Option<crate::traced::Traced>,
}

impl Default for Hair {
    fn default() -> Self {
        Self {
            color: crate::paint::hex(0x7a4a3a),
            tips: crate::paint::hex(0x9a6450),
            shine: 0.75,
            volume: 0.35,
            bangs: Bangs::Straight,
            bang_length: 1.0,
            bang_width: 1.0,
            bang_sweep: 0.0,
            sides: 0.66,
            side_width: 1.0,
            back: 0.66,
            back_width: 1.0,
            tails: Tails::None,
            tail_length: 1.8,
            tail_width: 1.0,
            tail_y: 0.0,
            spiky: 0.0,
            curl: 1.0,
            wave: 0.0,
            ahoge: false,
            seed: 1,
            extra: Vec::new(),
            traced: None,
        }
    }
}

/// One lock placed by hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extra {
    /// Degrees around the head at the forehead line, 0 front, 90 the character's left, 180 back.
    pub angle: f64,
    /// How far it falls below the middle of the head.
    pub length: f64,
    pub width: f64,
    /// Degrees it drifts sideways on its way down.
    pub sweep: f64,
    /// How far it stands off the hair below it.
    pub lift: f64,
    /// Its tip turns in (positive) or out (negative).
    pub curl: f64,
}

/// A lock: its middle line, the direction it faces and its size.
#[derive(Debug, Clone)]
struct Lock {
    path: Vec<Vec3>,
    /// How the distances below spread along the path: above 1 the points crowd at the crown.
    crowd: f64,
    /// Distance from the crown at both ends, for the painted shine.
    d: [f64; 2],
    width: f64,
    thick: f64,
    /// Width along the lock at the root, relative to the widest place.
    root: f64,
    /// Where the lock starts to narrow, 0 to 1.
    taper: f64,
    id: i64,
}

/// A chain of points a bone chain can follow.
pub type Chain = Vec<Vec3>;

#[derive(Debug, Clone, Default)]
pub struct HairParts {
    pub hair: Mesh,
    /// Per vertex: which chain it swings with and how far along it is, or none.
    pub swing: Vec<Option<(usize, f64)>>,
    pub chains: Vec<Chain>,
    /// Hair ties.
    pub ties: Mesh,
}

fn rad(deg: f64) -> f64 {
    deg.to_radians()
}

impl Hair {
    /// Point of the hair volume at angle `a` around the head (0 front, positive left), `d` from
    /// the crown (0) over the widest line (1) downwards, `lift` above the skull.
    fn shell(&self, a: f64, d: f64, lift: f64) -> Vec3 {
        let g = 0.012 + 0.045 * self.volume + lift;
        let (s, c) = a.sin_cos();
        let rz = if c > 0.0 { RADII[2] } else { RADII[3] };
        let t = d.min(1.0) * PI / 2.0;
        let y = if d <= 1.0 { (RADII[1] + g) * t.cos() } else { -(d - 1.0) * DROP };
        let out = t.sin();
        MID + v((RADII[0] + g) * s * out, y, (rz + g) * c * out)
    }

    fn rnd(&self, k: i64) -> f64 {
        hash(self.seed * 1009 + k) * 2.0 - 1.0
    }

    /// A lock lying on the volume from angle `a[0]` to `a[1]` and from `d[0]` to `d[1]`. `hook`
    /// degrees bend its last stretch sideways, `curl` pulls its tip inwards.
    #[expect(clippy::too_many_arguments, reason = "the measures of one lock")]
    fn draped(&self, id: i64, a: [f64; 2], d: [f64; 2], lift: f64, width: f64, curl: f64, hook: f64) -> Lock {
        let n = 28 + (self.wave * 8.0).round() as usize;
        let crowd = if d[1] > 1.6 { mix(1.0, 1.75, ((d[1] - 1.6) / 3.0).min(1.0)) } else { 1.0 };
        let path = (0..n)
            .map(|i| {
                let t = (i as f64 / (n - 1) as f64).powf(crowd);
                let k = mix(d[0], d[1], t);
                let ang = mix(a[0], a[1], t.powf(1.35)) + rad(hook) * ((t - 0.45) / 0.55).max(0.0).powi(2);
                let p = self.shell(ang, k, lift * smooth(t * 3.0));
                let below = (k - 1.0).max(0.0);
                let len = (d[1] - 1.0).max(0.25);
                let end = (below / len).powf(2.4);
                let radial = v(ang.sin(), 0.0, ang.cos());
                let w = self.wave * 0.045 * (below * 5.0 + a[0] * 1.6 + 0.5 * self.rnd(id + 11)).sin() * below.min(1.0);
                let side = v(ang.cos(), 0.0, -ang.sin());
                p - radial * (curl * end) + side * w + radial * (w * 0.6)
            })
            .collect();
        Lock { path, crowd, d, width, thick: 0.26, root: 0.0, taper: 0.45, id }
    }

    /// Fringe locks: angle at the hairline and at the tip in degrees, fall, half width, lift, hook.
    fn fringe(&self) -> Vec<[f64; 6]> {
        match self.bangs {
            Bangs::None => vec![],
            // A soft curtain, longest between the eyes, with thin strands breaking its edge.
            Bangs::Straight => vec![
                [-47.0, -50.0, 0.200, 0.052, 0.010, -6.0],
                [-37.0, -40.0, 0.150, 0.062, 0.024, 5.0],
                [-26.0, -27.0, 0.118, 0.060, 0.012, 6.0],
                [-15.0, -17.0, 0.150, 0.058, 0.026, 7.0],
                [-5.0, -5.0, 0.195, 0.056, 0.014, 6.0],
                [5.0, 3.0, 0.215, 0.052, 0.028, -5.0],
                [15.0, 13.0, 0.160, 0.060, 0.012, -6.0],
                [26.0, 27.0, 0.122, 0.060, 0.026, -6.0],
                [37.0, 41.0, 0.155, 0.060, 0.012, -5.0],
                [47.0, 51.0, 0.205, 0.052, 0.024, 6.0],
                [-31.0, -30.0, 0.175, 0.020, 0.034, 8.0],
                [-10.0, -13.0, 0.205, 0.018, 0.036, 6.0],
                [10.0, 11.0, 0.185, 0.018, 0.036, -8.0],
                [32.0, 32.0, 0.180, 0.020, 0.036, -7.0],
            ],
            // Long locks combed over from a parting on the right.
            Bangs::Swept => vec![
                [-50.0, -56.0, 0.260, 0.050, 0.012, -4.0],
                [-41.0, -48.0, 0.205, 0.058, 0.026, -6.0],
                [-32.0, -40.0, 0.150, 0.054, 0.012, -7.0],
                [-23.0, -29.0, 0.110, 0.046, 0.028, -6.0],
                [-13.0, 0.0, 0.140, 0.062, 0.014, 8.0],
                [-4.0, 13.0, 0.155, 0.066, 0.030, 9.0],
                [6.0, 25.0, 0.160, 0.066, 0.016, 9.0],
                [16.0, 36.0, 0.180, 0.064, 0.032, 8.0],
                [27.0, 46.0, 0.215, 0.060, 0.018, 7.0],
                [39.0, 55.0, 0.270, 0.052, 0.030, 5.0],
                [-17.0, -20.0, 0.170, 0.018, 0.038, -8.0],
                [1.0, 20.0, 0.195, 0.018, 0.040, 9.0],
                [22.0, 42.0, 0.235, 0.018, 0.040, 8.0],
            ],
            Bangs::Parted => vec![
                [-48.0, -56.0, 0.300, 0.052, 0.012, -4.0],
                [-39.0, -50.0, 0.235, 0.060, 0.026, -5.0],
                [-29.0, -43.0, 0.175, 0.060, 0.014, -8.0],
                [-17.0, -33.0, 0.115, 0.056, 0.030, -10.0],
                [17.0, 33.0, 0.115, 0.056, 0.014, 10.0],
                [29.0, 43.0, 0.175, 0.060, 0.030, 8.0],
                [39.0, 50.0, 0.235, 0.060, 0.014, 5.0],
                [48.0, 56.0, 0.300, 0.052, 0.026, 4.0],
                [-3.0, -8.0, 0.200, 0.024, 0.034, -8.0],
                [4.0, 5.0, 0.225, 0.028, 0.026, 7.0],
                [-23.0, -36.0, 0.195, 0.018, 0.040, -9.0],
                [23.0, 37.0, 0.205, 0.018, 0.040, 9.0],
            ],
            // Few large points of very different length.
            Bangs::Spiky => vec![
                [-48.0, -54.0, 0.235, 0.058, 0.012, -8.0],
                [-36.0, -44.0, 0.150, 0.066, 0.030, -9.0],
                [-23.0, -27.0, 0.205, 0.070, 0.016, -9.0],
                [-10.0, -9.0, 0.120, 0.062, 0.034, 8.0],
                [2.0, 5.0, 0.235, 0.072, 0.018, 9.0],
                [15.0, 20.0, 0.135, 0.064, 0.036, 9.0],
                [28.0, 34.0, 0.200, 0.068, 0.018, 9.0],
                [41.0, 49.0, 0.150, 0.060, 0.032, 8.0],
                [-16.0, -19.0, 0.250, 0.022, 0.042, -9.0],
                [22.0, 27.0, 0.245, 0.022, 0.042, 9.0],
            ],
        }
    }

    fn locks(&self) -> Vec<Lock> {
        let mut out: Vec<Lock> = Vec::new();
        let end = |fall: f64| 1.0 + fall / DROP;
        let sp = self.spiky;
        let mut id = 0;
        let mut next = || {
            id += 1;
            id
        };
        let tied = self.tails != Tails::None;

        // Back, two layers: the lower one is longer and fills the gaps of the upper one.
        for layer in 0..if tied { 0 } else { 2 } {
            let n = if layer == 0 { 15 } else { 14 };
            for i in 0..n {
                let k = next();
                let f = (f64::from(i) + 0.5) / f64::from(n);
                let a = rad(mix(80.0, 280.0, f)) + rad(2.5) * self.rnd(k);
                let short = if layer == 0 { 1.0 } else { mix(0.90, 0.66, sp) };
                let len = self.back * short * (1.0 + (0.065 + 0.18 * sp) * self.rnd(k + 50));
                // Hair at the nape follows the neck when it is short.
                let tuck = mix(0.085, 0.045, (self.back / 1.6).min(1.0)) * self.curl;
                let flick = -0.15 * sp * (0.6 + 0.4 * self.rnd(k + 90));
                let lift = if layer == 0 { 0.0 } else { 0.014 + 0.03 * sp };
                let drift = rad((4.0 + 7.0 * sp) * self.rnd(k + 20));
                let w = (0.092 + 0.016 * self.rnd(k + 70) + 0.03 * sp) * self.back_width;
                out.push(self.draped(k, [a, a + drift], [0.012, end(len)], lift, w, tuck + flick, 9.0 * self.rnd(k + 30)));
            }
        }

        // Wild hair has a third layer of spikes that stand off the head.
        let spikes = if tied { 0 } else { (sp * 15.0).round() as i64 };
        for i in 0..spikes {
            let k = next();
            let a = (i as f64 + 0.5) / spikes as f64 * 2.0 * PI + PI / 9.0;
            let row = i % 2;
            let (d0, d1) = if row == 0 { (0.05, 1.12) } else { (0.01, 0.72) };
            let d1 = d1 + 0.12 * self.rnd(k) - if a.cos() > 0.4 { 0.14 } else { 0.0 };
            let turn = rad(20.0) * self.rnd(k + 7);
            let path: Vec<Vec3> = (0..18)
                .map(|j| {
                    let t = f64::from(j) / 17.0;
                    let p = self.shell(a + turn * t * t, mix(d0, d1, t), 0.024);
                    let off = (p - MID).normalized();
                    p + (off * if row == 0 { 0.105 } else { 0.060 }) * (sp * t.powf(2.4))
                })
                .collect();
            out.push(Lock { path, crowd: 1.0, d: [d0, d1 + 0.25], width: 0.085 + 0.02 * self.rnd(k + 3), thick: 0.42, root: 0.0, taper: 0.38, id: k });
        }

        // Sides, in front of the ears: a few strands of different length, over a lock that closes
        // the temple.
        for s in [1.0, -1.0] {
            let k = next();
            out.push(self.draped(k, [rad(50.0) * s, rad(55.0) * s], [0.07, end(0.235 + 0.02 * self.rnd(k))], 0.0, 0.066, 0.055, 0.0));
            for (deg, len, w, lift) in [(74.0, 1.0, 0.060, 0.010), (66.0, 0.93, 0.052, 0.022), (59.0, 0.80, 0.038, 0.012), (62.5, 1.06, 0.017, 0.034)] {
                let k = next();
                let l = self.sides * len * (1.0 + 0.05 * self.rnd(k));
                let a = rad(deg) * s;
                let w = w * self.side_width;
                out.push(self.draped(k, [a * 0.94, a], [0.03, end(l)], lift, w, 0.030 * self.curl - 0.05 * sp, -5.0 * s));
            }
        }

        for [a0, a1, fall, w, lift, hook] in self.fringe() {
            let k = next();
            let fall = (0.60 - 0.496) + (fall - (0.60 - 0.496)) * self.bang_length + 0.012 * self.rnd(k);
            let lock = self.draped(k, [rad(a0) * 0.85, rad(a1 + self.bang_sweep)], [0.016, end(fall)], lift, w * self.bang_width, 0.030, hook);
            out.push(Lock { taper: if w < 0.03 { 0.30 } else { 0.40 }, ..lock });
        }

        for x in &self.extra {
            let k = next();
            out.push(self.draped(k, [rad(x.angle), rad(x.angle + x.sweep)], [0.06, end(x.length)], 0.020 + x.lift, x.width, 0.05 * x.curl, 0.0));
        }

        if self.ahoge {
            let k = next();
            let y = 0.045 * self.volume;
            let bend = [v(-0.01, 0.99 + y, -0.30), v(0.0, 1.07 + y, -0.29), v(0.03, 1.135 + y, -0.24), v(0.09, 1.16 + y, -0.15), v(0.15, 1.14 + y, -0.07), v(0.185, 1.09 + y, -0.03)];
            let path: Vec<Vec3> = (0..14).map(|i| spline3(&bend, f64::from(i) / 13.0 * 5.0)).collect();
            out.push(Lock { path, crowd: 1.0, d: [0.8, 1.3], width: 0.024, thick: 0.45, root: 0.6, taper: 0.35, id: k });
        }
        out
    }

    /// Tied hair: bundles of locks from a knot, each bundle on a chain that can swing.
    fn tails(&self, parts: &mut HairParts, clear: &dyn Fn(Vec3, bool) -> Vec3) {
        let len = self.tail_length;
        // Knot, way out of the head, sideways reach of the fall.
        let up = self.tail_y;
        let knots: Vec<(Vec3, Vec3)> = match self.tails {
            Tails::None => vec![],
            Tails::Twin => [1.0, -1.0].map(|s| (v(0.335 * s, 0.80 + up, -0.40), v(0.90 * s, 0.40, -0.25))).to_vec(),
            Tails::LowTwin => [1.0, -1.0].map(|s| (v(0.235 * s, 0.20 + up, -0.60), v(0.75 * s, -0.35, 0.15))).to_vec(),
            Tails::Pony => vec![(v(0.0, 0.86 + up, -0.735), v(0.0, 0.42, -0.95))],
            Tails::Buns => {
                for s in [1.0, -1.0] {
                    self.bun(parts, v(0.262 * s, 0.985 + 0.045 * self.volume + up, -0.335), 0.140 * self.tail_width, s);
                }
                return;
            }
        };
        for (n, (knot, out)) in knots.into_iter().enumerate() {
            let out = out.normalized();
            let across = if out.x.abs() < 0.1 { Vec3::X } else { Vec3::Z };
            let reach = if self.tails == Tails::LowTwin { 0.12 } else { 0.19 };
            let level = v(out.x, 0.0, out.z).normalized();
            let line: Chain = vec![
                knot - out * 0.05,
                knot + out * 0.06,
                knot + level * (reach * 0.92) + v(0.0, 0.035, 0.0),
                knot + level * (reach * 1.16) + v(0.0, -0.16 * len, 0.0),
                knot + level * (reach * 1.12) + v(0.0, -0.42 * len, 0.0),
                knot + level * (reach * 0.86) + v(0.0, -0.71 * len, 0.0),
                knot + level * (reach * 1.10) + v(0.0, -len, 0.0),
            ];
            let count = 11;
            for i in 0..count {
                let k = 400 + 20 * n as i64 + i;
                // Around the bundle, plus one lock in its core.
                let t = i as f64 / (count - 1) as f64 * 2.0 * PI;
                let core = i == count - 1;
                let spread = if core { 0.0 } else { 0.084 * self.tail_width };
                let off = across * (t.cos() * spread) + out * (t.sin() * spread * 0.8);
                let l = if core { 1.06 } else { 0.90 + 0.12 * self.rnd(k) };
                let path: Vec<Vec3> = (0..20)
                    .map(|j| {
                        let f = f64::from(j) / 19.0;
                        let p = spline3(&line, f * 6.0 * l.min(1.0));
                        let open = ramp(0.10, 0.45, f) * (1.0 - 0.55 * ramp(0.55, 1.0, f));
                        let w = self.wave * 0.05 * (f * 9.0 + i as f64).sin() * ramp(0.2, 0.6, f);
                        p + off * (0.30 + 0.85 * open) + across * w - out * (self.curl * 0.10 * ramp(0.7, 1.0, f))
                    })
                    .collect();
                self.add(parts, &Lock { path, crowd: 1.0, d: [0.55, 1.0 + len / DROP], width: 0.088 * self.tail_width, thick: 0.55, root: 0.34, taper: 0.45, id: k }, Some(parts.chains.len()), clear);
            }
            // The tie, a ring around the knot.
            parts.ties.append(&torus(knot + out * 0.045, out, 0.066, 0.024));
            parts.chains.push(line[1..].iter().step_by(1).copied().collect());
        }
    }

    /// A ball of coiled hair: grooves spiral from its foot to the top.
    fn bun(&self, parts: &mut HairParts, c: Vec3, r: f64, s: f64) {
        let rows: Vec<Vec<Vec3>> = (0..=16)
            .map(|j| {
                let up = PI * (f64::from(j) / 16.0 - 0.5);
                (0..=40)
                    .map(|i| {
                        let a = f64::from(i) / 40.0 * 2.0 * PI;
                        let coil = (a * 2.0 + s * up * 3.4).sin().abs().powf(0.55);
                        let k = r * (1.0 - 0.13 * (1.0 - coil) * up.cos());
                        c + v(k * up.cos() * a.sin(), k * 0.90 * up.sin(), k * up.cos() * a.cos())
                    })
                    .collect()
            })
            .collect();
        let m = Mesh::grid(&rows, |j, i| [(i as f64 / 40.0 + j as f64 * 0.012) as f32, shine_v(0.95 - 0.045 * j as f64) as f32]);
        parts.swing.extend(m.pos.iter().map(|_| None));
        parts.hair.append(&m);
        parts.ties.append(&torus(c - v(0.03 * s, r * 0.80, 0.0), v(0.15 * s, 1.0, 0.0).normalized(), 0.100, 0.022));
    }

    /// Sweep a leaf-shaped section along the lock.
    fn add(&self, parts: &mut HairParts, l: &Lock, chain: Option<usize>, clear: &dyn Fn(Vec3, bool) -> Vec3) {
        // Across and outwards, as shares of half the width; the outside is rounder.
        const SECTION: [[f64; 2]; 8] =
            [[1.0, 0.0], [0.72, 0.62], [0.26, 0.95], [-0.26, 0.95], [-0.72, 0.62], [-1.0, 0.0], [-0.45, -0.35], [0.45, -0.35]];
        let n = l.path.len();
        // A whole lock falls in front of the shoulder or behind it, whatever its waves do.
        let front = l.path[n / 2].z > MID.z + 0.08;
        let l = &Lock { path: l.path.iter().map(|p| clear(*p, front)).collect(), ..l.clone() };
        let mut rings: Vec<Vec<Vec3>> = Vec::new();
        for i in 0..n {
            let t = (i as f64 / (n - 1) as f64).powf(l.crowd);
            let along = (l.path[(i + 1).min(n - 1)] - l.path[i.saturating_sub(1)]).normalized();
            let face = l.path[i] - v(MID.x, l.path[i].y.min(MID.y + 0.1), MID.z);
            let out = match chain {
                Some(_) => (l.path[i] - spline_mid(&l.path, t)).lerp(face, 0.6),
                None => face,
            };
            let across = out.cross(along).normalized();
            let out = along.cross(across).normalized();
            // Grow out of the crown, stay full, then run to a point.
            let grow = if l.root > 0.0 { mix(l.root, 1.0, smooth(t * 3.0)) } else { (mix(l.d[0], l.d[1], t).min(1.0) * PI / 2.0).sin().max(0.12) };
            let tip = (1.0 - ((t - l.taper) / (1.0 - l.taper)).max(0.0).powf(1.6)).max(0.015);
            let w = l.width * grow * tip;
            let h = w * l.thick;
            rings.push(SECTION.iter().map(|s| l.path[i] + across * (s[0] * w) + out * (s[1] * h)).collect());
        }
        // Eight strips in the picture, each with its own strands and darker edges.
        let strip = (l.id * 5 % 8) as f64 / 8.0;
        let m = crate::mesh::tube(
            &rings,
            |u, j| {
                let d = mix(l.d[0], l.d[1], (j as f64 / (n - 1) as f64).powf(l.crowd));
                // The section goes round: fold it so both faces show the same strands.
                let x = 1.0 - (2.0 * (u + 0.001).fract() - 1.0).abs();
                [(strip + 0.125 * x) as f32, shine_v(d) as f32]
            },
            false,
            false,
        );
        let per = SECTION.len() + 1;
        parts.swing.extend((0..m.pos.len()).map(|i| chain.map(|c| (c, (i / per) as f64 / (n - 1) as f64))));
        parts.hair.append(&m);
    }

    /// `clear` moves a point of a lock out of whatever is in its way, such as the shoulders; it is
    /// told whether the lock falls in front.
    pub fn build(&self, head: &Head, clear: &dyn Fn(Vec3, bool) -> Vec3) -> HairParts {
        let mut parts = HairParts::default();
        // The cap follows the skull down to the hairline: over the forehead, in front of the ear,
        // behind it and across the nape. Degrees from the front, and the loop of the head.
        const HAIRLINE: [[f64; 2]; 9] = [[0.0, 14.6], [28.0, 14.0], [44.0, 12.2], [58.0, 10.4], [78.0, 9.2], [96.0, 9.8], [112.0, 6.4], [140.0, 4.0], [180.0, 3.5]];
        let tied = self.tails != Tails::None && self.traced.is_none();
        let lift = if tied { 0.022 + 0.030 * self.volume } else { 0.010 };
        let rows: Vec<Vec<Vec3>> = (0..=12)
            .map(|j| {
                let t = f64::from(j) / 12.0;
                (0..=40)
                    .map(|i| {
                        let a = f64::from(i) / 40.0 * 2.0 * PI - PI;
                        let r = mix(lookup(&HAIRLINE, a.abs().to_degrees())[1], 19.0, t);
                        let p = head.at(a, r);
                        let out = v(p.x, (p.y - 0.45).max(0.0), p.z + 0.335).normalized();
                        // The edge sinks into the skin, so it reads as growing hair.
                        p + out * mix(-0.004, lift, smooth(t * 5.0))
                    })
                    .collect()
            })
            .collect();
        let cap = Mesh::grid(&rows, |j, i| [(i as f64 / 8.0) as f32, shine_v(1.35 * (1.0 - j as f64 / 12.0)) as f32]);
        parts.swing.extend(cap.pos.iter().map(|_| None));
        parts.hair.append(&cap);
        if self.traced.is_some() {
            return parts;
        }
        for l in self.locks() {
            self.add(&mut parts, &l, None, clear);
        }
        self.tails(&mut parts, clear);
        parts
    }
}

/// Middle of a tail's locks is not known to one lock; its own chord is close enough for facing.
fn spline_mid(path: &[Vec3], t: f64) -> Vec3 {
    path[0].lerp(path[path.len() - 1], t)
}

fn torus(c: Vec3, axis: Vec3, r: f64, thick: f64) -> Mesh {
    let side = axis.cross(if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalized();
    let up = side.cross(axis);
    let ring = |k: usize| {
        let (s, cs) = (k as f64 / 16.0 * 2.0 * PI).sin_cos();
        let out = side * cs + up * s;
        (0..8).map(|i| {
            let (a, b) = (f64::from(i) / 8.0 * 2.0 * PI).sin_cos();
            c + out * (r + thick * b) + axis * (thick * 1.3 * a)
        }).collect::<Vec<_>>()
    };
    let rings: Vec<Vec<Vec3>> = (0..=16).map(|k| ring(k % 16)).collect();
    crate::mesh::tube(&rings, |_, _| [0.5, 0.5], false, false)
}

/// Texture height of distance `d` from the crown: the first stretch, where the shine is, gets
/// most of the picture.
fn shine_v(d: f64) -> f64 {
    if d < 1.2 { 1.0 - 0.55 * d / 1.2 } else { (0.45 - 0.45 * (d - 1.2) / 6.0).max(0.02) }
}

fn shine_d(w: f64) -> f64 {
    if w > 0.45 { (1.0 - w) / 0.55 * 1.2 } else { 1.2 + (0.45 - w) / 0.45 * 6.0 }
}

/// Calm strands, a soft ring of light around the head, deeper roots and fading tips.
pub fn paint_hair(h: &Hair) -> Image {
    let c = h.color;
    let dark = mix3(times(c, 0.66), [0.22, 0.12, 0.26], 0.14);
    let glow = mix3(c.map(|k| (k * 1.40 + 0.09).min(1.0)), [1.0, 0.98, 0.96], 0.22);
    let reach = 1.0 + h.back.max(if h.tails == Tails::None { 0.0 } else { h.tail_length }).max(0.6) / DROP;
    Image::paint(1024, 512, |u, w| {
        let d = shine_d(w);
        let x = u * 1024.0;
        let mut p = mix3(c, h.tips, 0.85 * ramp(reach * 0.40, reach * 0.97, d));
        p = mix3(p, dark, 0.42 * (1.0 - ramp(0.0, 0.55, d)));
        // Few, soft strands.
        let fine = noise(x / 7.0, 3) * 0.55 + noise(x / 19.0, 7) * 0.45;
        p = mix3(p, dark, 0.26 * ramp(0.58, 0.82, fine));
        p = mix3(p, glow, 0.13 * ramp(0.60, 0.84, 1.0 - fine));
        // The edges of a lock are a little deeper, which keeps neighbours apart.
        let edge_of = (u * 8.0).fract();
        p = mix3(p, dark, 0.38 * (1.0 - ramp(0.0, 0.10, edge_of.min(1.0 - edge_of))));
        // The ring of light has long, fine teeth and fades at both ends.
        let teeth = noise(x / 11.0, 11) * 0.6 + noise(x / 4.0, 13) * 0.4;
        let (top, low) = (0.52 + 0.05 * noise(x / 40.0, 5), 0.60 + 0.17 * teeth);
        let band = edge(top - d, 0.07) * edge(d - low, 0.05);
        mix3(p, glow, h.shine * band * ramp(0.15, 0.55, teeth))
    })
}

/// Directions of a plain ball, mixed into the normals so locks shade as one mass.
pub fn ball_normal(p: Vec3) -> Vec3 {
    let d = p - MID;
    v(d.x, (d.y * 0.8).max(-0.05), d.z)
}
