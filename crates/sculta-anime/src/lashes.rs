//! Lashes drawn from numbers: a band along the upper lid that ends in a wing, spikes on it, and
//! what an inker puts under the eye. Lengths are in halves of the width of the eye.

use crate::mesh::Far;
use crate::eyes::eye;
use crate::head::{Expression, Head};
use crate::mesh::{mix, ramp, Mesh};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// One way to draw lashes.
#[derive(Debug, PartialEq)]
pub struct Ink {
    pub name: &'static str,
    /// Thickness of the band: at the nose, over the eye, at the temple.
    pub band: [f64; 3],
    /// The wing behind the outer corner: its length, its rise in degrees, and how much its upper
    /// and its lower edge bend.
    pub wing: [f64; 4],
    /// How far the black comes down along the lower lid at the outer corner, 0 to 1.
    pub drop: f64,
    /// Spikes on the band: place on the lid from the nose (0) to the temple (1), length, width, and
    /// how far they lean to the temple in degrees.
    pub spikes: &'static [[f64; 4]],
    /// Round bumps in place of the spikes.
    pub bumps: bool,
    /// The line of the lower lid: from, to, thickness.
    pub line: [f64; 3],
    /// Lashes below: place, gap to the lid, length, width, lean.
    pub lower: &'static [[f64; 5]],
}

const NONE: Ink = Ink { name: "", band: [0.05, 0.16, 0.16], wing: [0.20, 10.0, 0.0, 0.0], drop: 0.05, spikes: &[], bumps: false, line: [0.30, 0.70, 0.022], lower: &[] };

/// The drawings that do not come with the head ("natural" does).
pub const INKS: [Ink; 18] = [
    // One heavy black wedge that hangs over the outer corner.
    Ink { name: "wedge", band: [0.12, 0.25, 0.42], wing: [0.80, 0.0, 0.07, 0.15], drop: 0.22, spikes: &[[0.10, 0.20, 0.12, -40.0], [0.30, 0.10, 0.16, -10.0]], line: [0.12, 0.68, 0.030], lower: &[[0.24, 0.0, 0.13, 0.07, -10.0], [0.52, 0.0, 0.15, 0.08, 6.0], [0.64, 0.0, 0.15, 0.08, 16.0]], ..NONE },
    // A long wing that sweeps up.
    Ink { name: "wing", band: [0.06, 0.23, 0.40], wing: [0.92, 28.0, -0.10, 0.10], drop: 0.18, line: [0.22, 0.64, 0.026], ..NONE },
    // One clean band that runs down round the outer corner, a thin wing and two points at the nose.
    Ink { name: "swoop", band: [0.10, 0.30, 0.20], wing: [0.48, 5.0, -0.02, 0.05], drop: 0.16, spikes: &[[0.02, 0.34, 0.13, -58.0], [0.08, 0.30, 0.12, -34.0]], line: [0.20, 0.78, 0.028], ..NONE },
    // Slim and long.
    Ink { name: "liner", band: [0.03, 0.12, 0.17], wing: [0.74, 20.0, -0.05, 0.03], drop: 0.04, line: [0.24, 0.66, 0.022], ..NONE },
    // Nothing but the line of the lid.
    Ink { name: "line", band: [0.03, 0.075, 0.085], wing: [0.14, -8.0, 0.0, 0.0], drop: 0.0, line: [0.18, 0.82, 0.026], ..NONE },
    // A thick arc with three thorns at the temple.
    Ink { name: "thorns", band: [0.06, 0.25, 0.32], wing: [0.20, 0.0, 0.0, 0.05], drop: 0.14, spikes: &[[0.72, 0.42, 0.26, 30.0], [0.86, 0.50, 0.26, 24.0], [0.99, 0.46, 0.24, 6.0]], line: [0.30, 0.72, 0.028], lower: &[[0.82, 0.02, 0.16, 0.08, 28.0], [0.73, 0.02, 0.12, 0.07, 18.0], [0.30, 0.0, 0.10, 0.06, -12.0]], ..NONE },
    // Round bumps like a cloud.
    Ink { name: "cloud", band: [0.16, 0.25, 0.32], wing: [0.12, -30.0, 0.0, 0.05], drop: 0.18, spikes: &[[0.12, 0.13, 0.27, 0.0], [0.31, 0.16, 0.36, 0.0], [0.52, 0.17, 0.38, 0.0], [0.72, 0.18, 0.36, 0.0], [0.88, 0.17, 0.32, 0.0], [1.0, 0.16, 0.27, 0.0]], bumps: true, line: [0.38, 0.62, 0.022], lower: &[[0.28, 0.05, 0.14, 0.11, -6.0], [0.50, 0.05, 0.16, 0.11, 0.0], [0.70, 0.05, 0.16, 0.11, 10.0], [0.85, 0.08, 0.18, 0.12, 24.0]] },
    // Fine single hairs all along.
    Ink { name: "hairs", band: [0.05, 0.20, 0.34], wing: [0.14, -30.0, 0.0, 0.06], drop: 0.24, spikes: &[[0.07, 0.28, 0.05, -40.0], [0.18, 0.32, 0.05, -26.0], [0.34, 0.34, 0.05, -10.0], [0.52, 0.36, 0.05, 6.0], [0.66, 0.42, 0.055, 18.0], [0.77, 0.48, 0.06, 22.0], [0.87, 0.50, 0.06, 20.0], [0.97, 0.46, 0.06, 12.0]], line: [0.0, 0.0, 0.0], lower: &[[0.24, 0.10, 0.11, 0.045, -14.0], [0.34, 0.12, 0.12, 0.045, -8.0], [0.44, 0.12, 0.13, 0.045, 0.0], [0.54, 0.12, 0.13, 0.045, 8.0], [0.64, 0.11, 0.13, 0.045, 16.0], [0.74, 0.10, 0.13, 0.045, 26.0]], ..NONE },
    // A wing torn into big points, one of them hanging free below it.
    Ink { name: "burst", band: [0.06, 0.24, 0.34], wing: [0.88, 12.0, 0.0, 0.14], drop: 0.10, spikes: &[[0.08, 0.26, 0.13, -34.0], [0.64, 0.34, 0.22, 36.0], [0.80, 0.56, 0.24, 36.0], [0.92, 0.72, 0.24, 28.0]], line: [0.32, 0.68, 0.026], lower: &[[0.95, 0.04, 0.48, 0.30, 50.0], [0.34, 0.06, 0.10, 0.05, -8.0], [0.46, 0.07, 0.11, 0.05, 0.0], [0.58, 0.06, 0.11, 0.05, 8.0]], ..NONE },
    // A straight bar with both ends cut.
    Ink { name: "bar", band: [0.26, 0.24, 0.30], wing: [0.44, 26.0, -0.02, 0.05], drop: 0.06, spikes: &[[0.03, 0.40, 0.08, -58.0], [0.10, 0.36, 0.07, -36.0], [0.88, 0.40, 0.09, 26.0]], line: [0.28, 0.72, 0.026], ..NONE },
    // Two wings, one from each lid.
    Ink { name: "fang", band: [0.05, 0.17, 0.28], wing: [0.80, 26.0, -0.08, 0.05], drop: 0.06, spikes: &[[0.40, 0.30, 0.11, 14.0], [0.53, 0.46, 0.13, 28.0], [0.84, 0.44, 0.15, 36.0]], line: [0.04, 0.98, 0.036], lower: &[[0.93, 0.0, 0.48, 0.16, 60.0], [0.76, 0.0, 0.17, 0.08, 42.0], [0.03, -0.02, 0.30, 0.15, -60.0]], ..NONE },
    // Many short strokes, sketched.
    Ink { name: "feather", band: [0.04, 0.12, 0.19], wing: [0.46, 16.0, -0.03, 0.02], drop: 0.06, spikes: &[[0.26, 0.16, 0.06, 0.0], [0.36, 0.22, 0.06, 12.0], [0.46, 0.26, 0.07, 24.0], [0.55, 0.32, 0.07, 32.0], [0.64, 0.37, 0.08, 38.0], [0.73, 0.42, 0.08, 42.0], [0.82, 0.47, 0.08, 42.0], [0.91, 0.50, 0.08, 38.0], [0.99, 0.46, 0.08, 24.0]], line: [0.08, 0.96, 0.026], lower: &[[0.46, 0.0, 0.13, 0.045, 14.0], [0.56, 0.0, 0.16, 0.045, 24.0], [0.66, 0.0, 0.19, 0.045, 34.0], [0.75, 0.0, 0.21, 0.045, 42.0], [0.84, 0.0, 0.22, 0.045, 50.0]], ..NONE },
    // A bow that hooks down round the outer corner.
    Ink { name: "hook", band: [0.03, 0.17, 0.30], wing: [0.20, -58.0, 0.02, 0.05], drop: 0.42, line: [0.34, 0.60, 0.022], ..NONE },
    // Long lashes above and below.
    Ink { name: "glam", band: [0.04, 0.15, 0.22], wing: [0.54, 18.0, -0.03, 0.03], drop: 0.06, spikes: &[[0.06, 0.26, 0.07, -36.0], [0.20, 0.32, 0.07, -18.0], [0.37, 0.38, 0.07, 0.0], [0.53, 0.45, 0.08, 14.0], [0.68, 0.54, 0.09, 26.0], [0.82, 0.62, 0.09, 32.0], [0.94, 0.62, 0.09, 28.0]], line: [0.05, 0.96, 0.030], lower: &[[0.14, 0.0, 0.20, 0.06, -36.0], [0.31, 0.0, 0.25, 0.06, -16.0], [0.48, 0.0, 0.28, 0.06, 2.0], [0.65, 0.0, 0.32, 0.06, 20.0], [0.80, 0.0, 0.35, 0.07, 36.0], [0.92, 0.0, 0.32, 0.07, 52.0]], ..NONE },
    // Black all round.
    Ink { name: "smoky", band: [0.20, 0.30, 0.44], wing: [0.52, 12.0, 0.0, 0.08], drop: 0.36, spikes: &[[0.58, 0.36, 0.13, 26.0], [0.73, 0.44, 0.13, 34.0], [0.87, 0.48, 0.13, 34.0]], line: [0.0, 1.0, 0.130], lower: &[[0.60, 0.04, 0.12, 0.10, 24.0], [0.74, 0.04, 0.14, 0.10, 36.0]], ..NONE },
    // A crown of points on both sides and three below.
    Ink { name: "crown", band: [0.10, 0.22, 0.28], wing: [0.24, -10.0, 0.0, 0.05], drop: 0.14, spikes: &[[0.04, 0.46, 0.20, -40.0], [0.15, 0.44, 0.19, -24.0], [0.80, 0.50, 0.22, 22.0], [0.93, 0.56, 0.23, 14.0]], line: [0.0, 0.0, 0.0], lower: &[[0.36, 0.05, 0.20, 0.17, -8.0], [0.50, 0.06, 0.23, 0.17, 0.0], [0.64, 0.05, 0.20, 0.17, 8.0], [0.88, 0.02, 0.36, 0.13, 42.0]], ..NONE },
    // A black roof over the eye.
    Ink { name: "heavy", band: [0.34, 0.46, 0.50], wing: [0.34, -26.0, 0.04, 0.08], drop: 0.26, spikes: &[[0.02, 0.22, 0.22, -50.0], [0.92, 0.28, 0.26, 24.0]], line: [0.16, 0.84, 0.034], lower: &[[0.86, 0.10, 0.12, 0.10, 24.0], [0.76, 0.12, 0.12, 0.10, 14.0]], ..NONE },
    // A few loose lashes at both corners.
    Ink { name: "split", band: [0.03, 0.15, 0.22], wing: [0.48, 4.0, 0.02, 0.05], drop: 0.05, spikes: &[[0.02, 0.36, 0.07, -50.0], [0.08, 0.34, 0.07, -34.0], [0.80, 0.40, 0.08, 40.0], [0.90, 0.46, 0.08, 38.0]], line: [0.24, 0.62, 0.022], lower: &[[0.66, 0.0, 0.17, 0.06, 28.0], [0.75, 0.0, 0.20, 0.06, 38.0]], ..NONE },
];

pub fn ink(name: &str) -> Option<&'static Ink> {
    INKS.iter().find(|i| i.name == name)
}

impl Ink {
    /// Longest of the spikes over the middle of the eye, in half eyes.
    pub(crate) fn tallest(&self) -> f64 {
        self.spikes.iter().filter(|k| (0.15..0.85).contains(&k[0])).map(|k| k[1]).fold(0.0, f64::max)
    }

    /// Thickness of the band at `t` on the way from the nose to the temple.
    pub(crate) fn thick(&self, t: f64) -> f64 {
        let [a, b, c] = self.band;
        mix(mix(a, b, ramp(0.0, 0.38, t)), c, ramp(0.50, 1.0, t)) * mix(0.12, 1.0, ramp(-0.03, 0.12, t))
    }
}

impl Head<'_> {
    /// The lashes of one eye after `d`. They follow the lids, so they close with the eye.
    pub(crate) fn drawn(&self, side: f64, e: &Expression, d: &Ink) -> Mesh {
        let f = self.face;
        let u = eye(f.kin)[1][0];
        let [band, wing, long, low] = f.lash_cut;
        let size = f.lash_size;
        let open = e.eyes.clamp(0.0, 1.0);
        let lid = |k: usize, t: f64| self.flat(self.lids(e, t.clamp(0.0, 1.0))[k]);
        // Direction across the upper lid, away from the eye.
        let across = |k: usize, t: f64| {
            let (a, b) = (lid(k, t - 0.03), lid(k, t + 0.03));
            let (x, y) = (b[0] - a[0], b[1] - a[1]);
            let l = x.far(y).max(1e-9) * if k == 0 { 1.0 } else { -1.0 };
            [-y / l, x / l]
        };
        let turn = |v: [f64; 2], deg: f64| { let (s, c) = (-deg).to_radians().sin_cos(); [v[0] * c - v[1] * s, v[0] * s + v[1] * c] };
        let go = |p: [f64; 2], v: [f64; 2], l: f64| [p[0] + v[0] * l, p[1] + v[1] * l];
        let thick = |t: f64| {
            u * size * band * mix(0.62, 1.0, open) * d.thick(t)
        };
        let mut m = Mesh::default();
        let put = |p: [f64; 2], lift: f64, m: &mut Mesh| {
            let s = self.eye_flat(side, p);
            m.vert(self.beside(s[0], s[1]) + Vec3::Z * lift, [0.5, 0.5])
        };

        // The band, from just inside the eye outwards.
        const N: usize = 30;
        let mut last = [0u32; 3];
        for i in 0..=N {
            let t = i as f64 / N as f64;
            let (p, n) = (lid(0, t), across(0, t));
            let now = [put(go(p, n, -0.035 * u), 0.0035, &mut m), put(go(p, n, 0.5 * thick(t)), 0.0085, &mut m), put(go(p, n, thick(t)), 0.0060, &mut m)];
            if i > 0 {
                m.quad(last[0], now[0], now[1], last[1]);
                m.quad(last[1], now[1], now[2], last[2]);
            }
            last = now;
        }

        // The wing: from the corner, seen as a stretch of the lids, to one point.
        let corner = lid(0, 1.0);
        let len = u * size * wing * d.wing[0];
        let rise = (d.wing[1] + 40.0 * f.flick) * mix(0.35, 1.0, open);
        let dir = { let (s, c) = (rise + f.eye_tilt).to_radians().sin_cos(); [c, s] };
        let tip = go(corner, dir, len);
        const J: usize = 8;
        const K: usize = 8;
        let root: Vec<[f64; 2]> = (0..=J)
            .map(|j| {
                if j < 2 {
                    go(corner, across(0, 1.0), thick(1.0) * (1.0 - 0.5 * j as f64))
                } else if j == 2 {
                    go(corner, across(0, 1.0), -0.035 * u)
                } else {
                    let t = 1.0 - d.drop * mix(0.4, 1.0, open) * (j - 2) as f64 / (J - 2) as f64;
                    go(lid(1, t), across(1, t), -0.02 * u)
                }
            })
            .collect();
        let up = [-dir[1], dir[0]];
        let rows: Vec<Vec<u32>> = (0..=K)
            .map(|k| {
                let q = k as f64 / K as f64;
                (0..=J)
                    .map(|j| {
                        let bend = mix(d.wing[2], d.wing[3], j as f64 / J as f64) * u * 4.0 * q * (1.0 - q);
                        let p = [mix(root[j][0], tip[0], q), mix(root[j][1], tip[1], q)];
                        put(go(p, up, bend), 0.0060 + 0.008 * q + if j == 1 { 0.0025 * (1.0 - q) } else { 0.0 }, &mut m)
                    })
                    .collect()
            })
            .collect();
        for r in rows.windows(2) {
            for j in 0..J {
                m.quad(r[0][j], r[0][j + 1], r[1][j + 1], r[1][j]);
            }
        }

        // Spikes, bent up a little; on a shut eye they hang.
        for [t, l, w, lean] in d.spikes.iter().copied() {
            let (p, n) = (lid(0, t), across(0, t));
            let along = [n[1], -n[0]];
            let n = if d.bumps { n } else { turn(n, lean) };
            let n = [n[0], n[1] * mix(mix(-0.55, 0.30, e.joy), 1.0, open)];
            let l = u * size * long * l * mix(0.30 + 0.60 * t, 1.0, open);
            let w = 0.5 * u * size * w;
            let from = go(p, across(0, t), thick(t) * mix(0.25, if d.bumps { 0.75 } else { 0.55 }, open));
            if d.bumps {
                let mid = put(from, 0.0070, &mut m);
                let arc: Vec<u32> = (0..=8).map(|i| { let (s, c) = (PI * f64::from(i) / 8.0).sin_cos(); put(go(go(from, along, w * c), n, (l + 0.25 * thick(t)) * s), 0.0070, &mut m) }).collect();
                arc.windows(2).for_each(|a| m.tri(mid, a[0], a[1]));
                continue;
            }
            let l = l + 0.45 * thick(t);
            let mut last: Option<[u32; 2]> = None;
            for k in 0..=4 {
                let q = f64::from(k) / 4.0;
                // It leaves along the lid and turns up.
                let c = go(go(from, n, l * q), along, 0.16 * l * (q - q * q) * (t - 0.40).signum());
                let half = w * (1.0 - q).raised(0.8);
                let now = [put(go(c, along, half), 0.0065 + 0.014 * q, &mut m), put(go(c, along, -half), 0.0065 + 0.014 * q, &mut m)];
                if let Some(o) = last {
                    m.quad(o[0], o[1], now[1], now[0]);
                }
                last = Some(now);
            }
        }

        // Under the eye: a line that thins out at both ends, and loose strokes. Nothing hangs from
        // eyes that smile.
        let low_long = low * (1.0 - 0.98 * e.joy * (1.0 - open));
        let [from, to, w] = d.line;
        if w * low > 0.0 && to > from {
            let mut last: Option<[u32; 2]> = None;
            for i in 0..=24 {
                let q = f64::from(i) / 24.0;
                let t = mix(from, to, q);
                let (p, n) = (lid(1, t), across(1, t));
                let w = u * size * low.min(1.6) * w * (PI * mix(0.06, 0.94, q)).sin().raised(0.5);
                let now = [put(go(p, n, -0.4 * w), 0.0045, &mut m), put(go(p, n, 0.6 * w), 0.0045, &mut m)];
                if let Some(o) = last {
                    m.quad(o[0], o[1], now[1], now[0]);
                }
                last = Some(now);
            }
        }
        for [t, gap, l, w, lean] in d.lower.iter().copied() {
            let (p, n) = (lid(1, t), across(1, t));
            let along = [-n[1], n[0]];
            let n = turn(n, -lean);
            let (l, w) = (u * size * low_long * l, 0.5 * u * size * low_long.min(1.6) * w);
            let from = go(p, across(1, t), u * gap * mix(1.0 - e.joy, 1.0, open));
            let a = [put(go(from, along, w), 0.0045, &mut m), put(go(from, along, -w), 0.0045, &mut m)];
            let c = go(from, n, 0.55 * l);
            let b = [put(go(c, along, 0.62 * w), 0.0055, &mut m), put(go(c, along, -0.62 * w), 0.0055, &mut m)];
            let z = put(go(from, n, l), 0.0090, &mut m);
            m.quad(a[0], a[1], b[1], b[0]);
            m.tri(b[0], b[1], z);
        }
        m
    }
}
