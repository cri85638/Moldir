//! Hair as artists build it: a cap close to the skull and over it tapered locks that start at the
//! crown, follow the head, then fall. Lengths are in head heights, like the head.

use crate::head::Head;
use crate::mesh::{lookup, mix, ramp, smooth, spline3, v, Mesh};
use crate::paint::{edge, hash, mix3, noise, times, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// The rounded volume the hair lies on, a little larger than the skull.
const MID: Vec3 = Vec3 { x: 0.0, y: 0.56, z: -0.20 };
const RADII: [f64; 4] = [0.389, 0.44, 0.306, 0.388];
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

#[derive(Debug, Clone)]
pub struct Hair {
    pub color: Rgb,
    /// Colour the tips fade to.
    pub tips: Rgb,
    pub bangs: Bangs,
    /// How far below the middle of the head the locks beside the face end, in head heights.
    pub sides: f64,
    /// The same for the back: 0.4 is a short cut, 0.7 a bob, 2.5 reaches the waist.
    pub back: f64,
    pub tails: Tails,
    /// Length of the tails.
    pub tail_length: f64,
    /// 0 smooth and combed, 1 wild and spiky.
    pub spiky: f64,
    /// Tips turn in (positive) or out (negative).
    pub curl: f64,
    /// Waves along long locks, 0 to 1.
    pub wave: f64,
    /// Extra room between skull and hair.
    pub volume: f64,
    /// A single stray lock standing on the crown.
    pub ahoge: bool,
    pub seed: i64,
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
        let g = 0.018 + 0.05 * self.volume + lift;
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

    /// A lock lying on the volume from `(a0, d0)` to `(a1, d1)`; `curl` pulls its tip inwards.
    fn draped(&self, id: i64, a: [f64; 2], d: [f64; 2], lift: f64, width: f64, curl: f64) -> Lock {
        let n = 19 + (self.wave * 10.0).round() as usize;
        let crowd = if d[1] > 1.6 { mix(1.0, 1.75, ((d[1] - 1.6) / 3.0).min(1.0)) } else { 1.0 };
        let path = (0..n)
            .map(|i| {
                let t = (i as f64 / (n - 1) as f64).powf(crowd);
                let k = mix(d[0], d[1], t);
                let ang = mix(a[0], a[1], t.powf(1.35));
                let p = self.shell(ang, k, lift * smooth(t * 3.0));
                let below = (k - 1.0).max(0.0);
                let len = (d[1] - 1.0).max(0.25);
                let end = (below / len).powf(2.4);
                let radial = v(ang.sin(), 0.0, ang.cos());
                let w = self.wave * 0.045 * (below * 5.0 + id as f64 * 0.9).sin() * below.min(1.0);
                let side = v(ang.cos(), 0.0, -ang.sin());
                p - radial * (curl * end) + side * w + radial * (w * 0.6)
            })
            .collect();
        Lock { path, crowd, d, width, thick: 0.30, root: 0.0, taper: 0.52, id }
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
        let tied = matches!(self.tails, Tails::Twin | Tails::Pony | Tails::Buns | Tails::LowTwin);

        // Back, two layers: the lower one is longer and fills the gaps of the upper one.
        let back = self.back;
        for layer in 0..if tied { 0 } else { 2 } {
            let n = if layer == 0 { 11 } else { 10 };
            for i in 0..n {
                let k = next();
                let f = (i as f64 + 0.5) / f64::from(n);
                let a = rad(mix(82.0, 278.0, f)) + rad(3.0) * self.rnd(k);
                let short = if layer == 0 { 1.0 } else { mix(0.80, 0.62, sp) };
                let len = back * short * (1.0 + (0.05 + 0.20 * sp) * self.rnd(k + 50));
                // Hair at the nape follows the neck when it is short.
                let tuck = mix(0.10, 0.06, (back / 1.5).min(1.0)) * self.curl;
                let flick = -0.16 * sp * (0.6 + 0.4 * self.rnd(k + 90));
                let lift = if layer == 0 { 0.0 } else { 0.022 + 0.03 * sp };
                let twist = rad(7.0 * self.rnd(k + 20) * (0.5 + sp));
                out.push(self.draped(k, [a - twist, a + twist], [0.05, end(len)], lift, 0.150 + 0.03 * sp, tuck + flick));
            }
        }

        // Wild hair has a third layer of spikes that stand off the head.
        let spikes = if tied { 0 } else { (sp * 13.0).round() as i64 };
        for i in 0..spikes {
            let k = next();
            let a = (i as f64 + 0.5) / spikes as f64 * 2.0 * PI + PI / 9.0;
            let row = i % 2;
            let (d0, d1) = if row == 0 { (0.10, 1.04) } else { (0.06, 0.78) };
            let d1 = d1 + 0.10 * self.rnd(k) - if a.cos() > 0.4 { 0.12 } else { 0.0 };
            let path: Vec<Vec3> = (0..16)
                .map(|j| {
                    let t = f64::from(j) / 15.0;
                    let p = self.shell(a + rad(16.0) * self.rnd(k + 7) * t, mix(d0, d1, t), 0.03);
                    let off = (p - MID).normalized();
                    p + (off * 0.16 + v(0.0, if row == 0 { 0.05 } else { 0.10 }, 0.0)) * (sp * t.powf(2.2))
                })
                .collect();
            out.push(Lock { path, crowd: 1.0, d: [d0, d1 + 0.25], width: 0.120, thick: 0.45, root: 0.0, taper: 0.45, id: k });
        }

        // Sides, in front of the ears.
        for s in [1.0, -1.0] {
            for (deg, len, w, lift) in [(68.0, 1.0, 0.105, 0.020), (54.0, 0.80, 0.075, 0.034)] {
                let k = next();
                let l = self.sides * len * (1.0 + 0.08 * self.rnd(k));
                let a = rad(deg) * s;
                out.push(self.draped(k, [a * 0.92, a * 1.02], [0.08, end(l)], lift, w, 0.035 * self.curl - 0.05 * sp));
            }
        }

        // Fringe: angle at the forehead, where it ends, width.
        let rows: Vec<(f64, f64, f64, f64)> = match self.bangs {
            Bangs::None => vec![],
            Bangs::Straight => (0..7)
                .map(|i| {
                    let x = f64::from(i) - 3.0;
                    let uneven = 0.030 * self.rnd(700 + i64::from(i));
                    (x * 13.5, x * 14.0 + 3.0 * self.rnd(720 + i64::from(i)), 0.095 + 0.030 * (x * x / 9.0) + uneven, 0.106)
                })
                .collect(),
            Bangs::Swept => vec![
                (-46.0, -52.0, 0.17, 0.100),
                (-34.0, -44.0, 0.12, 0.105),
                (-22.0, -30.0, 0.085, 0.110),
                (-10.0, -14.0, 0.075, 0.110),
                (2.0, 5.0, 0.095, 0.115),
                (14.0, 25.0, 0.090, 0.120),
                (25.0, 42.0, 0.125, 0.115),
                (38.0, 54.0, 0.19, 0.100),
            ],
            Bangs::Parted => vec![
                (-44.0, -56.0, 0.22, 0.110),
                (-30.0, -47.0, 0.15, 0.120),
                (-14.0, -33.0, 0.07, 0.115),
                (14.0, 33.0, 0.07, 0.115),
                (30.0, 47.0, 0.15, 0.120),
                (44.0, 56.0, 0.22, 0.110),
                (1.0, 6.0, 0.14, 0.042),
            ],
            Bangs::Spiky => vec![
                (-46.0, -55.0, 0.18, 0.110),
                (-31.0, -40.0, 0.11, 0.120),
                (-17.0, -20.0, 0.16, 0.115),
                (-3.0, -2.0, 0.09, 0.110),
                (11.0, 8.0, 0.19, 0.120),
                (25.0, 31.0, 0.10, 0.115),
                (39.0, 48.0, 0.17, 0.115),
            ],
        };
        for (i, (a0, a1, fall, w)) in rows.into_iter().enumerate() {
            let k = next();
            // Every other lock lies on top, so the fringe reads as clumps and not as a curtain.
            let lift = if i % 2 == 0 { 0.014 } else { 0.036 };
            let lock = self.draped(k, [rad(a0) * 0.8, rad(a1)], [0.06, end(fall)], lift, w, 0.050);
            out.push(Lock { taper: 0.42, ..lock });
        }

        if self.ahoge {
            let k = next();
            let bend = [v(-0.01, 1.0, -0.18), v(0.0, 1.08, -0.17), v(0.03, 1.155, -0.12), v(0.09, 1.185, -0.03), v(0.15, 1.165, 0.05), v(0.185, 1.11, 0.09)];
            let path: Vec<Vec3> = (0..14).map(|i| spline3(&bend, f64::from(i) / 13.0 * 5.0)).collect();
            out.push(Lock { path, crowd: 1.0, d: [0.8, 1.3], width: 0.030, thick: 0.45, root: 0.6, taper: 0.35, id: k });
        }
        out
    }

    /// Tied hair: bundles of locks from a knot, each bundle on a chain that can swing.
    fn tails(&self, parts: &mut HairParts, clear: &dyn Fn(Vec3, bool) -> Vec3) {
        let len = self.tail_length;
        // Knot, way out of the head, sideways reach of the fall.
        let knots: Vec<(Vec3, Vec3)> = match self.tails {
            Tails::None => vec![],
            Tails::Twin => vec![(v(0.375, 0.74, -0.30), v(0.90, 0.42, -0.20)), (v(-0.375, 0.74, -0.30), v(-0.90, 0.42, -0.20))],
            Tails::LowTwin => vec![(v(0.27, 0.16, -0.40), v(0.75, -0.35, 0.30)), (v(-0.27, 0.16, -0.40), v(-0.75, -0.35, 0.30))],
            Tails::Pony => vec![(v(0.0, 0.84, -0.56), v(0.0, 0.42, -0.95))],
            Tails::Buns => {
                for s in [1.0, -1.0] {
                    self.bun(parts, v(0.275 * s, 0.985 + 0.05 * self.volume, -0.21), 0.150, s);
                }
                return;
            }
        };
        for (n, (knot, out)) in knots.into_iter().enumerate() {
            let out = out.normalized();
            let across = if out.x.abs() < 0.1 { Vec3::X } else { Vec3::Z };
            let reach = if self.tails == Tails::LowTwin { 0.12 } else { 0.21 };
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
            let count = 8;
            for i in 0..count {
                let k = 400 + 20 * n as i64 + i;
                // Around the bundle, plus one lock in its core.
                let t = i as f64 / (count - 1) as f64 * 2.0 * PI;
                let core = i == count - 1;
                let spread = if core { 0.0 } else { 0.092 };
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
                self.add(parts, &Lock { path, crowd: 1.0, d: [0.55, 1.0 + len / DROP], width: 0.135, thick: 0.55, root: 0.30, taper: 0.50, id: k }, Some(parts.chains.len()), clear);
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
        let strip = (l.id * 37 % 64) as f64 / 64.0;
        let m = crate::mesh::tube(
            &rings,
            |u, j| {
                let d = mix(l.d[0], l.d[1], (j as f64 / (n - 1) as f64).powf(l.crowd));
                // The section goes round: fold it so both faces show the same strands.
                let x = 1.0 - (2.0 * ((u + 0.06).fract()) - 1.0).abs();
                [(strip + 0.20 * x) as f32, shine_v(d) as f32]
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
        const HAIRLINE: [[f64; 2]; 9] = [[0.0, 14.6], [30.0, 14.4], [52.0, 13.2], [68.0, 10.4], [80.0, 9.6], [96.0, 9.8], [112.0, 6.4], [140.0, 4.0], [180.0, 3.5]];
        let tied = self.tails != Tails::None;
        let lift = if tied { 0.020 + 0.030 * self.volume } else { 0.012 };
        let rows: Vec<Vec<Vec3>> = (0..=12)
            .map(|j| {
                let t = f64::from(j) / 12.0;
                (0..=40)
                    .map(|i| {
                        let a = f64::from(i) / 40.0 * 2.0 * PI - PI;
                        let r = mix(lookup(&HAIRLINE, a.abs().to_degrees())[1], 18.95, t);
                        let p = head.at(a, r);
                        let out = v(p.x, (p.y - 0.45).max(0.0), p.z + 0.20).normalized();
                        // The edge sinks into the skin, so it reads as growing hair.
                        p + out * mix(-0.004, lift, smooth(t * 5.0))
                    })
                    .collect()
            })
            .collect();
        let cap = Mesh::grid(&rows, |j, i| [(i as f64 / 8.0) as f32, shine_v(1.35 * (1.0 - j as f64 / 12.0)) as f32]);
        parts.swing.extend(cap.pos.iter().map(|_| None));
        parts.hair.append(&cap);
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

/// Strands, a jagged ring of light around the head, darker roots and fading tips.
pub fn paint_hair(h: &Hair) -> Image {
    let c = h.color;
    let dark = mix3(times(c, 0.62), [0.20, 0.10, 0.28], 0.18);
    let glow = mix3(c.map(|k| (k * 1.35 + 0.10).min(1.0)), [1.0, 0.99, 0.97], 0.30);
    let reach = 1.0 + h.back.max(if h.tails == Tails::None { 0.0 } else { h.tail_length }).max(0.6) / DROP;
    Image::paint(1024, 512, |u, w| {
        let d = shine_d(w);
        let x = u * 1024.0;
        let mut p = mix3(c, h.tips, 0.9 * ramp(reach * 0.45, reach * 0.95, d));
        p = mix3(p, dark, 0.50 * (1.0 - ramp(0.05, 0.42, d)));
        // Fine strands: a few darker and lighter lines, strongest near the roots and tips.
        let fine = noise(x / 5.0, 3) * 0.6 + noise(x / 13.0, 7) * 0.4;
        p = mix3(p, dark, 0.55 * ramp(0.62, 0.80, fine));
        p = mix3(p, glow, 0.16 * ramp(0.60, 0.80, 1.0 - fine));
        // The ring of light, with teeth.
        let teeth = noise(x / 9.0, 11) * 0.65 + noise(x / 3.5, 13) * 0.35;
        let (top, low) = (0.555 + 0.06 * noise(x / 40.0, 5), 0.64 + 0.15 * teeth);
        let band = edge(top - d + 0.03 * teeth, 0.03) * edge(d - low, 0.03);
        mix3(p, glow, 0.92 * band * ramp(0.18, 0.42, teeth))
    })
}

/// Directions of a plain ball, mixed into the normals so locks shade as one mass.
pub fn ball_normal(p: Vec3) -> Vec3 {
    let d = p - MID;
    v(d.x, (d.y * 0.8).max(-0.05), d.z)
}
