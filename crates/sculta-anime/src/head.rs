//! The head: a quad mesh laid out in loops from neck to crown with real rings around the eyes,
//! and the drawn features that sit on it.
//!
//! Lengths are in head heights. The chin is at `y = 0`, the crown at `y = 1`, the face looks to
//! `+Z` and the character's left is `+X`. Contour and profile follow what well-made anime heads
//! have in common: a big round skull, a small face narrowing to a point, eyes below the middle,
//! almost no nose, and a jaw that climbs from the chin straight to the ear.

use crate::mesh::{lookup, mix, ramp, smooth, spline, v, Mesh};
use crate::paint::{edge, mix3, oval, stroke, times, tint, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::{FRAC_PI_2, PI};

/// One loop of the head: heights at the front, side and back, depth at the front, half width,
/// depth at the back, depth of the widest spot, how square the front is, and how late the loop
/// climbs from front to side.
type Loop = [f64; 9];

const LOOPS: [Loop; 20] = [
    // yf     ys     yb     zf      w      zb      zw     sq    climb
    [-0.36, -0.36, -0.36, -0.045, 0.165, -0.375, -0.21, 2.0, 1.5],
    [-0.14, -0.14, -0.14, -0.060, 0.135, -0.335, -0.20, 2.0, 1.5],
    [0.015, 0.085, 0.120, -0.055, 0.140, -0.335, -0.19, 2.0, 1.5],
    [-0.002, 0.150, 0.190, 0.005, 0.215, -0.410, -0.18, 1.8, 1.4],
    [0.010, 0.215, 0.265, 0.052, 0.292, -0.480, -0.17, 1.55, 1.45],
    [0.060, 0.270, 0.330, 0.070, 0.326, -0.525, -0.17, 1.70, 1.6],
    [0.130, 0.325, 0.395, 0.090, 0.346, -0.555, -0.17, 1.90, 2.1],
    [0.200, 0.375, 0.455, 0.097, 0.358, -0.575, -0.17, 2.05, 3.0],
    [0.270, 0.420, 0.515, 0.090, 0.367, -0.585, -0.17, 2.15, 4.2],
    [0.330, 0.465, 0.565, 0.081, 0.373, -0.588, -0.18, 2.20, 4.6],
    [0.400, 0.520, 0.615, 0.078, 0.379, -0.585, -0.18, 2.22, 4.4],
    [0.480, 0.580, 0.665, 0.087, 0.385, -0.575, -0.18, 2.22, 4.0],
    [0.560, 0.642, 0.712, 0.100, 0.389, -0.555, -0.19, 2.22, 3.2],
    [0.650, 0.708, 0.760, 0.103, 0.386, -0.530, -0.19, 2.20, 2.6],
    [0.740, 0.778, 0.812, 0.088, 0.368, -0.500, -0.20, 2.15, 2.2],
    [0.830, 0.848, 0.866, 0.050, 0.327, -0.458, -0.20, 2.08, 2.0],
    [0.910, 0.914, 0.920, -0.008, 0.258, -0.404, -0.20, 2.02, 2.0],
    [0.963, 0.963, 0.965, -0.072, 0.174, -0.338, -0.20, 2.0, 2.0],
    [0.990, 0.990, 0.990, -0.133, 0.090, -0.272, -0.20, 2.0, 2.0],
    [0.998, 0.998, 0.998, -0.172, 0.036, -0.230, -0.20, 2.0, 2.0],
];

/// What the face is doing. Every field changes positions only, never the number of vertices, so
/// two faces can be blended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Expression {
    /// 1 open eyes, 0 closed.
    pub eyes: f64,
    /// Closed eyes curve up instead of down.
    pub joy: f64,
    /// 0 closed mouth, 1 wide open.
    pub mouth: f64,
    /// Corners of the mouth, -1 down to 1 up.
    pub smile: f64,
    /// Brows, -1 lowered to 1 raised, and their slant, -1 worried to 1 angry.
    pub brow: f64,
    pub brow_slant: f64,
}

impl Expression {
    pub const CALM: Self = Self { eyes: 1.0, joy: 0.0, mouth: 0.0, smile: 0.35, brow: 0.0, brow_slant: 0.0 };
}

/// Shape and colour of the features.
#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub skin: Rgb,
    pub iris: Rgb,
    pub lash: Rgb,
    pub brow: Rgb,
    /// Size of the eyes, 1 for a young heroine, about 0.7 for an adult man.
    pub eye_size: f64,
    /// Rounder (0) or longer and narrower (1) eyes.
    pub eye_sharp: f64,
    /// How far the outer corner is raised, negative for drooping eyes.
    pub eye_tilt: f64,
    /// Longer jaw and wider chin, 0 to 1.
    pub jaw: f64,
    /// Colour in the cheeks, 0 to 1.
    pub blush: f64,
}

/// Upper lid from the inner to the outer corner, then the lower lid back, in eye units: `x` from
/// -1 (nose side) to 1 and `y` from -1 to 1.
const UPPER_LID: [[f64; 2]; 7] =
    [[-1.0, -0.20], [-0.87, 0.30], [-0.54, 0.70], [-0.05, 0.90], [0.42, 0.86], [0.80, 0.56], [1.0, 0.04]];
const LOWER_LID: [[f64; 2]; 7] =
    [[-1.0, -0.20], [-0.80, -0.66], [-0.45, -0.91], [0.0, -0.98], [0.42, -0.90], [0.80, -0.55], [1.0, 0.04]];
/// Half size of the eye opening and its centre.
const EYE: [f64; 2] = [0.112, 0.094];
const EYE_AT: [f64; 2] = [0.176, 0.392];

pub struct Head<'a> {
    pub face: &'a Face,
}

/// The pieces of a finished head, in head heights.
pub struct HeadParts {
    pub skin: Mesh,
    pub white: Mesh,
    pub iris: Mesh,
    pub lash: Mesh,
    pub brow: Mesh,
    /// Thin lines on the skin: the fold of the lid.
    pub line: Mesh,
    pub mouth: Mesh,
}

impl Head<'_> {
    fn row(&self, r: f64) -> Loop {
        let mut l = spline(&LOOPS, r);
        // A longer, squarer jaw for older or male faces.
        let j = self.face.jaw;
        let low = 1.0 - ramp(0.0, 0.45, l[0]);
        l[0] -= 0.05 * j * low;
        l[4] *= 1.0 + 0.05 * j * low;
        l[7] += 0.35 * j * low * ramp(2.0, 4.0, r);
        l
    }

    /// Point of the skull at angle `a` (0 front, positive to the left) on loop `r`.
    pub fn at(&self, a: f64, r: f64) -> Vec3 {
        let [yf, ys, yb, zf, w, zb, zw, sq, climb] = self.row(r);
        let (sn, cs) = (a.abs().sin(), a.cos());
        let n = if cs > 0.0 { sq } else { 2.05 };
        let k = (sn.powf(n) + cs.abs().powf(n)).powf(-1.0 / n);
        let (sx, sz) = (k * sn, k * cs.abs());
        let side = sx.min(1.0);
        let (y, z) = if cs > 0.0 {
            (mix(yf, ys, side.powf(climb)), zw + (zf - zw) * sz)
        } else {
            (mix(yb, ys, side * side), zw + (zb - zw) * sz)
        };
        let x = w * sx * a.signum();
        v(x, y, z + if cs > 0.0 { self.relief(x, y) } else { 0.0 })
    }

    /// Nose, lips and chin, added to the front of the plain skull.
    fn relief(&self, x: f64, y: f64) -> f64 {
        let tip = 0.238;
        let up = ((0.43 - y) / (0.43 - tip)).clamp(0.0, 1.0);
        let along = if y >= tip { up.powf(2.4) } else { 1.0 - ramp(0.0, 0.040, tip - y) };
        let wide = mix(0.015, 0.024, along);
        let nose = 0.050 * along * (-(x / wide).powi(2)).exp();
        let bump = |cy: f64, sy: f64, sx: f64| (-(((y - cy) / sy).powi(2)) - (x / sx).powi(2)).exp();
        nose + 0.006 * bump(0.108, 0.018, 0.045) - 0.005 * bump(0.075, 0.018, 0.05)
    }

    /// The face straight behind the front-view position `(x, y)`.
    pub fn on_face(&self, x: f64, y: f64) -> Vec3 {
        let (mut lo, mut hi) = (3.6, 18.0);
        for _ in 0..36 {
            let r = 0.5 * (lo + hi);
            let l = self.row(r);
            let side = (x.abs() / l[4]).min(1.0);
            if mix(l[0], l[1], side.powf(l[8])) < y { lo = r } else { hi = r }
        }
        let r = 0.5 * (lo + hi);
        let l = self.row(r);
        let want = (x.abs() / l[4]).min(0.9999);
        let (mut lo, mut hi) = (0.0, FRAC_PI_2);
        for _ in 0..36 {
            let a: f64 = 0.5 * (lo + hi);
            let (s, c) = a.sin_cos();
            if s * (s.powf(l[7]) + c.powf(l[7])).powf(-1.0 / l[7]) < want { lo = a } else { hi = a }
        }
        self.at(0.5 * (lo + hi) * if x < 0.0 { -1.0 } else { 1.0 }, r)
    }

    /// Eye units to front-view position, on the left side (`side = 1`) or the right.
    fn eye_at(&self, side: f64, e: [f64; 2]) -> [f64; 2] {
        let f = self.face;
        let (w, h) = (EYE[0] * mix(1.0, f.eye_size, 0.5), EYE[1] * f.eye_size * mix(1.0, 0.72, f.eye_sharp));
        let y = EYE_AT[1] - 0.03 * (1.0 - f.eye_size) + e[1] * h + f.eye_tilt * 0.03 * e[0];
        [side * (EYE_AT[0] + e[0] * w), y]
    }

    /// Height of the lids at `x`, in eye units, after the expression has moved them.
    fn lids(e: &Expression, t: f64) -> [[f64; 2]; 2] {
        let up = spline(&UPPER_LID, t * 6.0);
        let low = spline(&LOWER_LID, t * 6.0);
        let shut = 1.0 - e.eyes;
        // Closed lids meet on the lower lid, or on an arch when the eyes smile.
        let arch = (1.0 - (2.0 * t - 1.0).powi(2)) * 0.50 - 0.25;
        let meet = mix(low[1] + 0.12, arch, e.joy);
        let gap = 0.02;
        [[up[0], mix(up[1], meet + gap, shut)], [low[0], mix(low[1], meet - gap, shut)]]
    }

    pub fn build(&self, e: &Expression) -> HeadParts {
        let mut line = Mesh::default();
        let mut lash = Mesh::default();
        let mut brow = Mesh::default();
        let mut white = Mesh::default();
        let mut iris = Mesh::default();
        for side in [1.0, -1.0] {
            white.append(&self.white(side));
            iris.append(&self.iris(side));
            for m in self.lashes(side, e) {
                lash.append(&m);
            }
            line.append(&self.fold(side, e));
            brow.append(&self.brow(side, e));
        }
        HeadParts { skin: self.skull(e), white, iris, lash, brow, line, mouth: self.mouth(e) }
    }

    /// The skull with an opening for each eye, all quads except the very top.
    fn skull(&self, e: &Expression) -> Mesh {
        const FRONT: [f64; 15] =
            [0.0, 0.032, 0.072, 0.125, 0.21, 0.295, 0.38, 0.465, 0.55, 0.635, 0.72, 0.80, 0.89, 0.965, 1.0];
        const BACK: [f64; 5] = [104.0, 120.0, 138.0, 158.0, 180.0];
        // The eye sits in the cells between these columns and rows.
        const COLS: std::ops::Range<usize> = 3..11;
        let mut half: Vec<f64> = FRONT.iter().map(|s| s.asin()).collect();
        half.extend(BACK.iter().map(|d| d.to_radians()));
        let n = 2 * (half.len() - 1);
        let angle = |i: usize| if i < half.len() { half[i] } else { -half[n - i] };

        let mut rows: Vec<f64> = vec![2.0, 2.35, 2.7, 3.05, 3.4, 3.7, 4.0];
        let first_y = [
            0.034, 0.060, 0.086, 0.110, 0.134, 0.158, 0.182, 0.203, 0.222, 0.238, 0.258, 0.276, 0.292, 0.342, 0.392,
            0.442, 0.495, 0.545, 0.600, 0.655, 0.710, 0.765, 0.815, 0.860, 0.900, 0.935, 0.962, 0.982, 0.995,
        ];
        let eye_row = rows.len() + 12;
        rows.extend(first_y.iter().map(|y| {
            let (mut lo, mut hi) = (3.8, 19.0);
            for _ in 0..40 {
                let r = 0.5 * (lo + hi);
                if spline(&LOOPS, r)[0] < *y { lo = r } else { hi = r }
            }
            0.5 * (lo + hi)
        }));

        let mut m = Mesh::default();
        for r in &rows {
            for i in 0..n {
                let a = angle(i);
                let p = self.at(a, *r);
                m.vert(p, skin_uv(p, a.abs() > 1.7));
            }
        }
        let id = |j: usize, i: usize| (j * n + i % n) as u32;
        let in_eye = |j: usize, i: usize| {
            (eye_row..eye_row + 4).contains(&j) && (COLS.contains(&i) || COLS.contains(&(n - 1 - i)))
        };
        for j in 0..rows.len() - 1 {
            for i in 0..n {
                if !in_eye(j, i) {
                    m.quad(id(j, i), id(j, i + 1), id(j + 1, i + 1), id(j + 1, i));
                }
            }
        }
        let top = rows.len() - 1;
        let crown = m.vert(v(0.0, 1.0, -0.2), [0.99, 0.99]);
        for i in 0..n {
            m.tri(id(top, i), id(top, i + 1), crown);
        }
        // Closed under the jaw, where the neck goes in.
        let under: Vec<u32> = (0..n).rev().map(|i| id(0, i)).collect();
        m.cap(&under, [0.985, 0.012]);
        for side in [1.0, -1.0] {
            // Around the hole, starting at its lower inner corner and turning outwards first.
            let col = |c: usize| if side > 0.0 { c } else { n - c };
            let (c0, c1, r0, r1) = (COLS.start, COLS.end, eye_row, eye_row + 4);
            let mut rim: Vec<u32> = Vec::new();
            rim.extend((c0..c1).map(|c| id(r0, col(c))));
            rim.extend((r0..r1).map(|r| id(r, col(c1))));
            rim.extend((c0 + 1..=c1).rev().map(|c| id(r1, col(c))));
            rim.extend((r0 + 1..=r1).rev().map(|r| id(r, col(c0))));
            self.eye_rings(&mut m, &rim, side, e);
        }
        for side in [1.0, -1.0] {
            let ear = self.ear();
            m.append(&if side > 0.0 { ear } else { ear.mirrored() });
        }
        m
    }

    /// Rings of quads from the edge of the hole to the lids, and the thickness of the lids.
    fn eye_rings(&self, m: &mut Mesh, rim: &[u32], side: f64, e: &Expression) {
        let lid: Vec<[f64; 2]> = (0..=60)
            .map(|i| Self::lids(e, f64::from(i) / 60.0)[0])
            .chain((0..60).rev().map(|i| Self::lids(e, f64::from(i) / 60.0)[1]))
            .collect();
        let n = rim.len();
        // Same share of the way round for the square rim and the almond: corners to corners.
        let target: Vec<[f64; 2]> = (0..n)
            .map(|k| {
                // Rim order: 8 along the bottom, 4 up the outside, 8 back along the top, 4 down.
                let t = match k {
                    0..=8 => 61.0 + 59.0 - mix(7.0, 53.0, k as f64 / 8.0),
                    9..=11 => return self.eye_at(side, outer_corner(e, (k as f64 - 8.0) / 4.0)),
                    12..=20 => mix(53.0, 7.0, (k as f64 - 12.0) / 8.0),
                    _ => return self.eye_at(side, inner_corner(e, (k as f64 - 20.0) / 4.0)),
                };
                let i = (t.floor() as usize).min(lid.len() - 1);
                let j = (i + 1) % lid.len();
                let f = t - t.floor();
                self.eye_at(side, [mix(lid[i][0], lid[j][0], f), mix(lid[i][1], lid[j][1], f)])
            })
            .collect();
        let mut last = rim.to_vec();
        for (step, sink) in [(0.36, 0.0), (0.72, 0.0), (1.0, 0.0), (1.0, 0.030)] {
            let ring: Vec<u32> = (0..n)
                .map(|k| {
                    let p = m.pos[rim[k] as usize];
                    let (x, y) = (mix(p.x, target[k][0], step), mix(p.y, target[k][1], step));
                    let q = self.on_face(x, y) - Vec3::Z * sink;
                    m.vert(q, skin_uv(q, false))
                })
                .collect();
            for k in 0..n {
                let (a, b, c, d) = (last[k], last[(k + 1) % n], ring[(k + 1) % n], ring[k]);
                if side > 0.0 { m.quad(a, b, c, d) } else { m.quad(d, c, b, a) }
            }
            last = ring;
        }
    }

    fn ear(&self) -> Mesh {
        const SEG: usize = 20;
        let (origin, back, up) = (v(0.352, 0.385, -0.145), v(0.50, 0.0, -0.866), v(0.05, 0.985, -0.16));
        let out = back.cross(up).normalized();
        // Rings from the hollow to the rim and round behind it: size and height above the plate.
        let rings = [(0.18, -0.020), (0.45, -0.016), (0.66, -0.002), (0.80, 0.014), (0.93, 0.013), (1.0, 0.0), (0.92, -0.020), (0.70, -0.034)];
        let mut m = Mesh::default();
        for (k, (size, lift)) in rings.into_iter().enumerate() {
            let uv = if k < 3 { [0.985, 0.012] } else { [0.99, 0.5] };
            for i in 0..SEG {
                let t = i as f64 / SEG as f64 * 2.0 * PI;
                let (s, c) = t.sin_cos();
                let wide = 0.064 * (0.86 + 0.26 * s);
                let p = origin + back * (0.050 + wide * c * size) + up * (0.004 + 0.132 * s * size) + out * lift;
                m.vert(p, uv);
            }
        }
        let id = |j: usize, i: usize| (j * SEG + i % SEG) as u32;
        for j in 0..rings.len() - 1 {
            for i in 0..SEG {
                m.quad(id(j, i), id(j + 1, i), id(j + 1, i + 1), id(j, i + 1));
            }
        }
        let c = m.vert(origin + back * 0.050 + out * -0.021, [0.985, 0.012]);
        for i in 0..SEG {
            m.tri(id(0, i), id(0, i + 1), c);
        }
        m
    }

    /// A patch lying on the face, given by front-view positions row by row, raised by `lift`.
    fn patch(&self, rows: &[Vec<[f64; 2]>], lift: impl Fn(f64, f64) -> f64, side: f64) -> Mesh {
        let (nj, ni) = (rows.len() as f64 - 1.0, rows[0].len() as f64 - 1.0);
        let pts: Vec<Vec<Vec3>> = rows
            .iter()
            .enumerate()
            .map(|(j, r)| {
                r.iter()
                    .enumerate()
                    .map(|(i, p)| self.on_face(p[0], p[1]) + Vec3::Z * lift(i as f64 / ni, j as f64 / nj))
                    .collect()
            })
            .collect();
        let mut m = Mesh::grid(&pts, |j, i| [(i as f64 / ni) as f32, (j as f64 / nj) as f32]);
        if side < 0.0 {
            m.quads.iter_mut().for_each(|q| q.reverse());
        }
        m
    }

    fn white(&self, side: f64) -> Mesh {
        let rows: Vec<Vec<[f64; 2]>> = (0..=8)
            .map(|j| (0..=10).map(|i| self.eye_at(side, [mix(-1.12, 1.10, f64::from(i) / 10.0), mix(-1.12, 1.12, f64::from(j) / 8.0)])).collect())
            .collect();
        self.patch(&rows, |_, _| -0.026, side)
    }

    /// The iris is a disc of its own a little in front of the white.
    fn iris(&self, side: f64) -> Mesh {
        const SEG: usize = 32;
        let (cx, cy, rx, ry) = (-0.04, 0.0, 0.68, 1.08);
        let mut m = Mesh::default();
        let put = |x: f64, y: f64, m: &mut Mesh| {
            let p = self.eye_at(side, [cx + x * rx * mix(1.0, 0.86, self.face.eye_sharp), cy + y * ry]);
            // The picture is not mirrored: both eyes catch the same light.
            m.vert(self.on_face(p[0], p[1]) - Vec3::Z * 0.020, [(0.5 + 0.5 * x * side) as f32, (0.5 + 0.5 * y) as f32])
        };
        let c = put(0.0, 0.0, &mut m);
        let rings = [0.35, 0.7, 1.0];
        for r in rings {
            for i in 0..SEG {
                let (s, k) = (i as f64 / SEG as f64 * 2.0 * PI).sin_cos();
                put(k * r, s * r, &mut m);
            }
        }
        let id = |j: usize, i: usize| (1 + j * SEG + i % SEG) as u32;
        for i in 0..SEG {
            m.tri(c, id(0, i), id(0, i + 1));
            for j in 0..rings.len() - 1 {
                m.quad(id(j, i), id(j + 1, i), id(j + 1, i + 1), id(j, i + 1));
            }
        }
        if side < 0.0 {
            m.quads.iter_mut().for_each(|q| if q[2] == q[3] { q.swap(0, 1) } else { q.reverse() });
        }
        m
    }

    /// The thick line of the upper lashes with its flick, and the short one below the eye.
    fn lashes(&self, side: f64, e: &Expression) -> [Mesh; 2] {
        // Along the lid: position, thickness.
        const THICK: [[f64; 2]; 7] = [[0.0, 0.02], [0.12, 0.10], [0.35, 0.17], [0.60, 0.21], [0.82, 0.27], [0.94, 0.27], [1.0, 0.24]];
        let mut low = Vec::new();
        let mut high = Vec::new();
        for i in 0..=20 {
            let t = mix(0.03, 1.0, f64::from(i) / 20.0);
            let p = Self::lids(e, t)[0];
            let thick = lookup(&THICK, t)[1] * mix(0.62, 1.0, e.eyes);
            let out = [0.42 * p[0].max(-0.2), 1.0];
            low.push([p[0], p[1] - 0.03]);
            high.push([p[0] + out[0] * thick, p[1] + out[1] * thick]);
        }
        // The flick past the outer corner.
        let (a, b) = (low[20], high[20]);
        // Sharp eyes have a shorter flick.
        let long = mix(1.34, 1.16, self.face.eye_sharp);
        let tip = [long, mix(-0.10, 0.34, e.eyes)];
        for t in [0.4, 0.75, 1.0] {
            low.push([mix(a[0], tip[0], t), mix(a[1], tip[1], t * t) - 0.02 * (1.0 - t)]);
            high.push([mix(b[0], tip[0], t), mix(b[1], tip[1], t)]);
        }
        let to_face = |l: &[[f64; 2]]| l.iter().map(|p| self.eye_at(side, *p)).collect::<Vec<_>>();
        let mid: Vec<[f64; 2]> = low.iter().zip(&high).map(|(a, b)| [mix(a[0], b[0], 0.5), mix(a[1], b[1], 0.5)]).collect();
        let upper = self.patch(&[to_face(&low), to_face(&mid), to_face(&high)], |_, j| 0.004 + 0.016 * (1.0 - (2.0 * j - 0.7).powi(2)).max(0.0), side);

        let mut top = Vec::new();
        let mut bottom = Vec::new();
        for i in 0..=10 {
            let f = f64::from(i) / 10.0;
            let p = Self::lids(e, mix(0.46, 0.985, f))[1];
            let thick = 0.075 * (PI * mix(0.05, 0.80, f)).sin() * mix(0.3, 1.0, e.eyes);
            top.push([p[0], p[1] + 0.012]);
            bottom.push([p[0] + 0.03 * f, p[1] - thick]);
        }
        let lower = self.patch(&[to_face(&bottom), to_face(&top)], |_, _| 0.004, side);
        [upper, lower]
    }

    /// The fold above the upper lid.
    fn fold(&self, side: f64, e: &Expression) -> Mesh {
        let mut rows = [Vec::new(), Vec::new()];
        for i in 0..=14 {
            let f = f64::from(i) / 14.0;
            let p = Self::lids(e, mix(0.22, 0.90, f))[0];
            let y = p[1] + mix(0.32, 0.46, f);
            let thick = 0.045 * (PI * mix(0.06, 0.94, f)).sin();
            rows[0].push(self.eye_at(side, [p[0] * 1.06, y]));
            rows[1].push(self.eye_at(side, [p[0] * 1.06, y + thick]));
        }
        self.patch(&rows, |_, _| 0.004, side)
    }

    fn brow(&self, side: f64, e: &Expression) -> Mesh {
        let mut rows = [Vec::new(), Vec::new()];
        for i in 0..=12 {
            let f = f64::from(i) / 12.0;
            let x = mix(0.075, 0.292, f);
            let arch = 0.026 * (PI * (0.15 + 0.72 * f)).sin();
            let y = 0.538 + arch - 0.018 * f + 0.030 * e.brow + 0.045 * e.brow_slant * (f - 0.45);
            let thick = 0.017 * (PI * mix(0.16, 0.985, f.powf(0.8))).sin().powf(0.7);
            rows[0].push([side * x, y - thick * 0.5]);
            rows[1].push([side * x, y + thick * 0.5]);
        }
        self.patch(&rows, |_, _| 0.005, side)
    }

    /// The mouth is drawn: a line that opens into a dark shape with a tongue.
    fn mouth(&self, e: &Expression) -> Mesh {
        const N: usize = 16;
        let wide = mix(0.050, 0.058, e.mouth);
        let (y0, open) = (0.138, 0.085 * e.mouth);
        let mut rows: Vec<Vec<[f64; 2]>> = Vec::new();
        for j in 0..=4 {
            let g = f64::from(j) / 4.0;
            rows.push(
                (0..=N)
                    .map(|i| {
                        let x = mix(-1.0, 1.0, i as f64 / N as f64);
                        let bow = (1.0 - x * x).max(0.0);
                        let line = 0.0042 * bow.powf(0.6) + 0.0006;
                        let corner = 0.020 * e.smile * (x * x - 0.45);
                        let top = y0 + corner + line * 0.5 + 0.006 * e.mouth * bow;
                        let low = y0 + corner - line * 0.5 - open * bow.powf(0.62);
                        [x * wide, mix(low, top, g)]
                    })
                    .collect(),
            );
        }
        self.patch(&rows, |_, _| 0.0035, 1.0)
    }
}

/// Points on the short sides of the eye opening, `f` from the lower to the upper lid outside and
/// from the upper to the lower inside.
fn outer_corner(e: &Expression, f: f64) -> [f64; 2] {
    let k = 1.0 - (2.0 * f - 1.0).abs();
    let [up, low] = Head::lids(e, mix(0.883, 1.0, smooth(k)));
    if f < 0.5 { low } else { up }
}

fn inner_corner(e: &Expression, f: f64) -> [f64; 2] {
    let k = 1.0 - (2.0 * f - 1.0).abs();
    let [up, low] = Head::lids(e, mix(0.117, 0.0, smooth(k)));
    if f < 0.5 { up } else { low }
}

fn skin_uv(p: Vec3, behind: bool) -> [f32; 2] {
    if behind { [if p.x < 0.0 { 0.01 } else { 0.99 }, 0.5] } else { [(p.x + 0.5) as f32, p.y.clamp(0.005, 0.99) as f32] }
}

/// Blush, the small shade that stands for the nose, and the soft shadow of the fringe.
pub fn paint_skin(f: &Face) -> Image {
    let warm = tint(f.skin, [1.0, 0.80, 0.76]);
    let blush = tint(f.skin, [1.0, 0.70, 0.68]);
    Image::paint(768, 768, |u, y| {
        let x = u - 0.5;
        let mut c = f.skin;
        let cheek = oval([x.abs(), y], [0.232, 0.262], [0.085, 0.045], 8.0);
        c = mix3(c, blush, 0.75 * f.blush * edge(cheek, 0.080));
        // Two short strokes on each cheek, as in ink drawings.
        for k in 0..2 {
            let x0 = 0.222 + 0.026 * f64::from(k);
            let d = stroke([x.abs(), y], &[[x0 - 0.008, 0.248, 0.0006], [x0, 0.260, 0.0016], [x0 + 0.007, 0.272, 0.0005]]);
            c = mix3(c, tint(f.skin, [0.96, 0.58, 0.56]), 1.1 * f.blush * edge(d, 0.002));
        }
        c = mix3(c, warm, 0.80 * edge(oval([x, y], [0.0, 0.217], [0.020, 0.0085], 0.0), 0.006));
        c = mix3(c, times(warm, 0.86), 0.75 * edge(oval([x, y], [0.0, 0.2165], [0.008, 0.0035], 0.0), 0.003));
        c = mix3(c, [1.0; 3], 0.55 * edge(oval([x, y], [0.004, 0.243], [0.006, 0.006], 0.0), 0.005));
        c = mix3(c, warm, 0.35 * edge(oval([x, y], [0.0, 0.100], [0.034, 0.006], 0.0), 0.008));
        if u > 0.97 && y < 0.03 {
            c = tint(f.skin, [0.97, 0.76, 0.72]);
        }
        mix3(c, warm, 0.55 * ramp(0.56, 0.80, y))
    })
}

/// Where the skin gets an ink line: not around the eyes nor inside the ears.
pub fn line_mask() -> Image {
    Image::paint(128, 128, |u, y| {
        let eye = oval([(u - 0.5).abs(), y], [EYE_AT[0], EYE_AT[1]], [0.16, 0.14], 0.0) < 0.0;
        if eye || (u > 0.95 && y < 0.05) { [0.0; 3] } else { [1.0; 3] }
    })
}

pub fn paint_white(f: &Face) -> Image {
    let shade = mix3([0.70, 0.72, 0.84], f.skin, 0.18);
    Image::paint(64, 64, |_, y| mix3([0.985, 0.985, 0.995], shade, 0.85 * ramp(0.56, 0.86, y)))
}

/// A drawn iris: dark above, glowing below, a crisp rim, a pupil and two highlights.
pub fn paint_iris(f: &Face) -> Image {
    let c = f.iris;
    let deep = mix3(times(c, 0.30), [0.10, 0.06, 0.20], 0.35);
    let light = mix3(c, [1.0, 1.0, 0.94], 0.50);
    Image::paint(320, 320, |u, w| {
        let (x, y) = (2.0 * u - 1.0, 2.0 * w - 1.0);
        let r = x.hypot(y);
        let mut p = mix3(light, c, ramp(-0.85, -0.10, y));
        p = mix3(p, deep, 0.88 * ramp(0.0, 0.85, y));
        // Fine rays between pupil and rim.
        let a = y.atan2(x);
        let ray = 0.5 + 0.5 * (a * 23.0 + 1.7 * (a * 5.0).sin()).sin();
        p = mix3(p, light, 0.22 * ray * ramp(0.38, 0.62, r) * (1.0 - ramp(0.70, 0.88, r)) * (1.0 - ramp(-0.2, 0.4, y)));
        // The glow at the bottom, a crescent of light.
        let glow = oval([x, y], [0.0, -0.56], [0.52, 0.27], 0.0);
        p = mix3(p, mix3(c, [1.0; 3], 0.72), 0.62 * edge(glow, 0.30));
        p = mix3(p, deep, 0.92 * ramp(0.80, 0.93, r));
        p = mix3(p, times(deep, 0.55), edge(oval([x, y], [0.0, 0.06], [0.27, 0.33], 0.0), 0.07));
        p = mix3(p, c, 0.55 * edge(oval([x, y], [0.0, -0.08], [0.13, 0.13], 0.0), 0.12));
        p = mix3(p, times(deep, 0.5), 0.70 * ramp(0.52, 0.88, y));
        p = mix3(p, [1.0; 3], edge(oval([x, y], [-0.36, 0.42], [0.25, 0.29], -24.0), 0.04));
        p = mix3(p, [1.0; 3], edge(oval([x, y], [0.40, -0.36], [0.12, 0.13], 0.0), 0.04));
        mix3(p, [1.0; 3], 0.8 * edge(oval([x, y], [0.30, 0.52], [0.07, 0.08], 0.0), 0.04))
    })
}

/// Mouth: ink around the edge, dark red inside and the tongue low down.
pub fn paint_mouth(f: &Face) -> Image {
    let ink = mix3(times(f.skin, 0.42), [0.42, 0.12, 0.14], 0.6);
    Image::paint(96, 96, |u, w| {
        let x = 2.0 * u - 1.0;
        let mut p = [0.56, 0.17, 0.20];
        p = mix3(p, [0.93, 0.47, 0.47], edge(oval([x, w], [0.0, 0.10], [0.62, 0.42], 0.0), 0.06));
        let rim = (w.min(1.0 - w) * 8.0).min((1.0 - x.abs()) * 6.0);
        mix3(p, ink, 1.0 - ramp(0.45, 0.85, rim))
    })
}

/// Normals of a plain egg for the face, so its toon shadow is one clean shape.
pub fn egg_normal(p: Vec3) -> Vec3 {
    let d = p - v(0.0, 0.46, -0.20);
    v(d.x / 0.150, d.y / 0.34, d.z / 0.098)
}

