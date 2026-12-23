//! The head: a quad mesh laid out in loops from neck to crown with real rings around the eyes,
//! and the drawn features that sit on it.
//!
//! Lengths are in head heights. The chin is at `y = 0`, the crown at `y = 1`, the face looks to
//! `+Z` and the character's left is `+X`. The numbers follow what well-made anime heads share: a
//! skull almost as deep as it is high, cheeks that turn back early, a small nose, eyes a little
//! below the middle and about as wide as the gap between them.

use crate::mesh::{lookup, mix, ramp, smooth, spline, v, Mesh};
use crate::paint::{edge, hex, mix3, oval, stroke, times, tint, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// One loop of the head: heights at the front, side and back, depth at the front, half width,
/// depth at the back, depth of the widest spot, and how late the loop climbs from front to side.
type Loop = [f64; 8];

const LOOPS: [Loop; 20] = [
    // yf    ys     yb     zf      w      zb      zw     climb
    [-0.20, -0.20, -0.20, -0.204, 0.137, -0.461, -0.335, 1.5],
    [-0.105, -0.105, -0.105, -0.200, 0.141, -0.465, -0.335, 1.5],
    [0.020, 0.080, -0.010, -0.180, 0.154, -0.486, -0.335, 1.5],
    [0.007, 0.128, 0.075, -0.050, 0.212, -0.522, -0.330, 1.5],
    [0.005, 0.172, 0.170, 0.024, 0.258, -0.588, -0.325, 1.42],
    [0.056, 0.230, 0.255, 0.056, 0.285, -0.668, -0.325, 1.75],
    [0.130, 0.290, 0.335, 0.085, 0.308, -0.728, -0.325, 2.4],
    [0.200, 0.350, 0.415, 0.098, 0.326, -0.766, -0.325, 3.2],
    [0.270, 0.410, 0.490, 0.092, 0.342, -0.784, -0.325, 4.2],
    [0.330, 0.460, 0.560, 0.079, 0.352, -0.788, -0.325, 4.6],
    [0.400, 0.520, 0.628, 0.073, 0.361, -0.781, -0.325, 4.4],
    [0.480, 0.582, 0.692, 0.080, 0.367, -0.764, -0.325, 4.0],
    [0.560, 0.645, 0.754, 0.094, 0.369, -0.738, -0.325, 3.2],
    [0.650, 0.715, 0.812, 0.099, 0.363, -0.702, -0.325, 2.6],
    [0.740, 0.782, 0.865, 0.080, 0.344, -0.655, -0.325, 2.2],
    [0.830, 0.852, 0.910, 0.029, 0.306, -0.600, -0.325, 2.0],
    [0.905, 0.914, 0.945, -0.040, 0.248, -0.545, -0.325, 2.0],
    [0.957, 0.960, 0.972, -0.112, 0.176, -0.488, -0.325, 2.0],
    [0.987, 0.988, 0.991, -0.184, 0.100, -0.428, -0.320, 2.0],
    [0.998, 0.998, 0.998, -0.255, 0.035, -0.370, -0.315, 2.0],
];

/// Loop that runs along the edge of the jaw, from the chin to below the ear.
const JAW: f64 = 4.0;
/// The neck the table above belongs to: half width, front and back.
pub const NECK: [f64; 3] = [0.147, -0.194, -0.470];

/// How a face falls back from its middle line: share of the way to the side, share of the depth.
/// Shallow at first, round over the cheek, then straight back along the side of the head.
const FALL: [[f64; 2]; 10] = [[0.0, 0.0], [0.14, 0.016], [0.28, 0.050], [0.42, 0.096], [0.56, 0.152], [0.70, 0.222], [0.82, 0.310], [0.91, 0.430], [0.97, 0.610], [1.0, 1.0]];

/// The same along the edge of the jaw, which turns back at once: seen from below a jaw is a
/// rounded V, not a box.
const FALL_JAW: [[f64; 2]; 10] = [[0.0, 0.0], [0.14, 0.026], [0.28, 0.085], [0.42, 0.165], [0.56, 0.255], [0.70, 0.355], [0.82, 0.465], [0.91, 0.590], [0.97, 0.750], [1.0, 1.0]];

/// How far nose and lips stand out along the middle line, and how wide.
const RELIEF: [[f64; 3]; 13] = [
    [0.095, 0.000, 0.040],
    [0.122, 0.005, 0.042],
    [0.142, 0.000, 0.042],
    [0.160, 0.009, 0.040],
    [0.185, 0.012, 0.030],
    [0.208, 0.022, 0.026],
    [0.226, 0.042, 0.025],
    [0.244, 0.050, 0.022],
    [0.258, 0.042, 0.019],
    [0.276, 0.029, 0.017],
    [0.305, 0.012, 0.017],
    [0.350, 0.003, 0.018],
    [0.410, 0.000, 0.020],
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
    pub const CALM: Self = Self { eyes: 1.0, joy: 0.0, mouth: 0.0, smile: 0.75, brow: 0.0, brow_slant: 0.0 };
}

/// Every feature on its own: sizes are 1 for the usual one, shifts are 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub skin: Rgb,
    // The head.
    pub width: f64,
    pub depth: f64,
    /// Height of the skull above the eyes.
    pub crown: f64,
    /// Fullness of the lower cheeks and width of the jaw.
    pub cheeks: f64,
    pub jaw: f64,
    /// Length of the chin and how pointed it is, 0 round to 1 sharp.
    pub chin: f64,
    pub point: f64,
    pub ears: f64,
    // The eyes.
    pub iris: Rgb,
    pub eye_width: f64,
    pub eye_height: f64,
    /// Distance between the eyes.
    pub eye_gap: f64,
    /// Up or down, in hundredths of the head.
    pub eye_y: f64,
    /// Outer corner up (positive) or down, in degrees.
    pub eye_tilt: f64,
    /// How far the upper lid is lowered, 0 to 1.
    pub lid: f64,
    pub iris_size: f64,
    pub pupil: f64,
    pub shine: f64,
    pub lash: Rgb,
    pub lash_size: f64,
    // Brows, nose, mouth.
    pub brow: Rgb,
    pub brow_y: f64,
    pub brow_size: f64,
    pub brow_tilt: f64,
    pub nose: f64,
    pub nose_y: f64,
    pub mouth: f64,
    pub mouth_y: f64,
    /// Colour in the cheeks, 0 to 1.
    pub blush: f64,
}

impl Default for Face {
    fn default() -> Self {
        Self {
            skin: hex(0xffeee3),
            width: 1.0,
            depth: 1.0,
            crown: 1.0,
            cheeks: 1.0,
            jaw: 1.0,
            chin: 1.0,
            point: 0.5,
            ears: 1.0,
            iris: hex(0x4a86c8),
            eye_width: 1.0,
            eye_height: 1.0,
            eye_gap: 1.0,
            eye_y: 0.0,
            eye_tilt: 0.0,
            lid: 0.0,
            iris_size: 1.0,
            pupil: 1.0,
            shine: 1.0,
            lash: hex(0x3a2830),
            lash_size: 1.0,
            brow: hex(0x6b4a3f),
            brow_y: 0.0,
            brow_size: 1.0,
            brow_tilt: 0.0,
            nose: 1.0,
            nose_y: 0.0,
            mouth: 1.0,
            mouth_y: 0.0,
            blush: 0.35,
        }
    }
}

/// Upper lid from the inner to the outer corner, then the lower lid, in eye units: `x` from -1
/// (nose side) to 1 and `y` from -1 to 1.
const UPPER_LID: [[f64; 2]; 7] =
    [[-1.0, -0.22], [-0.90, 0.26], [-0.58, 0.74], [-0.06, 1.0], [0.44, 0.90], [0.82, 0.44], [1.0, -0.14]];
const LOWER_LID: [[f64; 2]; 7] =
    [[-1.0, -0.22], [-0.84, -0.60], [-0.48, -0.88], [0.0, -1.0], [0.46, -0.93], [0.82, -0.62], [1.0, -0.14]];
/// Half size of the eye opening and its centre.
pub const EYE: [f64; 2] = [0.0760, 0.0480];
const EYE_AT: [f64; 2] = [0.169, 0.384];

pub struct Head<'a> {
    pub face: &'a Face,
    /// Half width, front and back of the neck it sits on, in head heights.
    pub neck: [f64; 3],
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
        let f = self.face;
        let mut l = spline(&LOOPS, r);
        let head = ramp(2.0, 3.2, r);
        let (low, y) = (1.0 - ramp(0.16, 0.42, l[1]), l[0]);
        // Width of the jaw below the ears, and of the cheeks between jaw and eyes.
        l[4] *= 1.0 + head * ((f.width - 1.0) + (f.jaw - 1.0) * low + (f.cheeks - 1.0) * (-((l[1] - 0.27) / 0.10).powi(2)).exp());
        // The neck of a strong man is wider than that of a girl.
        let neck = 1.0 - ramp(1.6, 4.6, r);
        for (k, i) in [4, 3, 5].into_iter().enumerate() {
            l[i] += (self.neck[k] - NECK[k]) * neck;
        }
        // A sharp chin climbs evenly from its tip, a round one stays low before it climbs.
        l[7] *= 1.0 + 0.55 * (0.5 - f.point) * low;
        // Depth from the widest spot forwards stays, the back of the skull moves.
        l[5] = l[6] + (l[5] - l[6]) * (1.0 + head * (f.depth - 1.0));
        for (k, at) in l.iter_mut().take(3).enumerate() {
            let h = *at;
            *at = if h > 0.45 { 0.45 + (h - 0.45) * f.crown } else { h - 0.12 * (f.chin - 1.0) * (1.0 - ramp(0.0, 0.30, y)) * head * if k == 0 { 1.0 } else { 0.4 } };
        }
        l
    }

    /// Point on the front of loop `r`, `s` of the way from the middle (0) to the side (1).
    fn front(&self, s: f64, r: f64) -> Vec3 {
        let [yf, ys, _, zf, w, _, zw, climb] = self.row(r);
        let (x, y) = (w * s, mix(yf, ys, s.abs().powf(climb)));
        let fall = mix(lookup(&FALL_JAW, s.abs())[1], lookup(&FALL, s.abs())[1], ramp(JAW, 8.0, r) + 1.0 - ramp(2.0, 3.4, r));
        v(x, y, zf - (zf - zw) * fall + self.relief(x, y))
    }

    /// Point of the skull at angle `a` (0 front, positive to the left) on loop `r`.
    pub fn at(&self, a: f64, r: f64) -> Vec3 {
        if a.cos() > 0.0 {
            return self.front(a.sin(), r);
        }
        let [_, ys, yb, _, w, zb, zw, _] = self.row(r);
        let (sn, cs) = (a.sin().abs(), a.cos().abs());
        let k = (sn.powf(2.1) + cs.powf(2.1)).powf(-1.0 / 2.1);
        v(w * sn * k * a.signum(), mix(yb, ys, (sn * k).min(1.0).powi(2)), zw + (zb - zw) * cs * k)
    }

    /// Nose and lips, added to the front of the plain face.
    fn relief(&self, x: f64, y: f64) -> f64 {
        let f = self.face;
        let nose = y > 0.175;
        let y = y - if nose { 0.01 * f.nose_y } else { 0.01 * f.mouth_y };
        let [_, out, wide] = lookup(&RELIEF, y);
        out * if nose { f.nose } else { 1.0 } * (-(x / wide).powi(2)).exp()
    }

    /// The face straight behind the front-view position `(x, y)`.
    pub fn on_face(&self, x: f64, y: f64) -> Vec3 {
        let (mut lo, mut hi) = (3.6, 18.0);
        for _ in 0..36 {
            let r = 0.5 * (lo + hi);
            let l = self.row(r);
            if mix(l[0], l[1], (x.abs() / l[4]).min(1.0).powf(l[7])) < y { lo = r } else { hi = r }
        }
        let r = 0.5 * (lo + hi);
        self.front((x / self.row(r)[4]).clamp(-0.9999, 0.9999), r)
    }

    /// Eye units to front-view position, on the left side (`side = 1`) or the right.
    fn eye_at(&self, side: f64, e: [f64; 2]) -> [f64; 2] {
        let f = self.face;
        let (x, y) = (e[0] * EYE[0] * f.eye_width, e[1] * EYE[1] * f.eye_height);
        let (s, c) = f.eye_tilt.to_radians().sin_cos();
        [side * (EYE_AT[0] * f.eye_gap * f.width + x * c - y * s), EYE_AT[1] + 0.01 * f.eye_y + x * s + y * c]
    }

    /// Height of the lids at `x`, in eye units, after the expression has moved them.
    fn lids(&self, e: &Expression, t: f64) -> [[f64; 2]; 2] {
        let up = spline(&UPPER_LID, t * 6.0);
        let low = spline(&LOWER_LID, t * 6.0);
        let shut = 1.0 - e.eyes * (1.0 - 0.6 * self.face.lid);
        // Closed lids meet on the lower lid, or on an arch when the eyes smile.
        let arch = (1.0 - (2.0 * t - 1.0).powi(2)) * 0.75 - 0.45;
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
            let [upper, lower] = self.lashes(side, e);
            lash.append(&upper);
            line.append(&lower);
            line.append(&self.fold(side, e));
            brow.append(&self.brow(side, e));
        }
        HeadParts { skin: self.skull(e), white, iris, lash, brow, line, mouth: self.mouth(e) }
    }

    /// The skull with an opening for each eye, all quads except the very top.
    fn skull(&self, e: &Expression) -> Mesh {
        const FRONT: [f64; 15] =
            [0.0, 0.032, 0.072, 0.125, 0.21, 0.295, 0.38, 0.465, 0.55, 0.635, 0.72, 0.80, 0.885, 0.955, 1.0];
        const BACK: [f64; 5] = [104.0, 120.0, 138.0, 158.0, 180.0];
        // The eye sits in the cells between these columns and rows.
        const COLS: std::ops::Range<usize> = 3..11;
        let mut half: Vec<f64> = FRONT.iter().map(|s| s.asin()).collect();
        half.extend(BACK.iter().map(|d| d.to_radians()));
        let n = 2 * (half.len() - 1);
        let angle = |i: usize| if i < half.len() { half[i] } else { -half[n - i] };

        // The edge of the jaw is there twice: what lies below has its own place in the picture.
        let mut rows: Vec<f64> = vec![0.0, 1.0, 1.4, 1.75, 2.0, 2.3, 2.65, 3.0, 3.35, 3.7, JAW, JAW, 4.25, 4.5];
        let below = rows.iter().position(|r| *r == JAW).expect("jaw");
        let first_y = [
            0.060, 0.086, 0.110, 0.134, 0.158, 0.182, 0.203, 0.222, 0.238, 0.258, 0.276, 0.292, 0.342, 0.392,
            0.442, 0.495, 0.545, 0.600, 0.655, 0.710, 0.765, 0.815, 0.860, 0.900, 0.935, 0.962, 0.982, 0.995,
        ];
        let eye_row = rows.len() + 11;
        rows.extend(first_y.iter().map(|y| {
            let (mut lo, mut hi) = (3.8, 19.0);
            for _ in 0..40 {
                let r = 0.5 * (lo + hi);
                if spline(&LOOPS, r)[0] < *y { lo = r } else { hi = r }
            }
            0.5 * (lo + hi)
        }));

        let mut m = Mesh::default();
        for (j, r) in rows.iter().enumerate() {
            for i in 0..n {
                let a = angle(i);
                let p = self.at(a, *r);
                m.vert(p, if j <= below { neck_uv(a, p.y) } else { skin_uv(p, a.abs() > 1.7) });
            }
        }
        let id = |j: usize, i: usize| (j * n + i % n) as u32;
        let in_eye = |j: usize, i: usize| {
            (eye_row..eye_row + 4).contains(&j) && (COLS.contains(&i) || COLS.contains(&(n - 1 - i)))
        };
        for j in 0..rows.len() - 1 {
            for i in 0..n {
                if j != below && !in_eye(j, i) {
                    m.quad(id(j, i), id(j, i + 1), id(j + 1, i + 1), id(j + 1, i));
                }
            }
        }
        let top = rows.len() - 1;
        let crown = m.vert(v(0.0, 1.0 + 0.55 * (self.face.crown - 1.0), -0.313), [0.99, 0.99]);
        for i in 0..n {
            m.tri(id(top, i), id(top, i + 1), crown);
        }
        // Closed inside the neck of the body.
        let under: Vec<u32> = (0..n).rev().map(|i| id(0, i)).collect();
        m.cap(&under, neck_uv(0.0, NECK_LOW));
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
            .map(|i| self.lids(e, f64::from(i) / 60.0)[0])
            .chain((0..60).rev().map(|i| self.lids(e, f64::from(i) / 60.0)[1]))
            .collect();
        let n = rim.len();
        // Same share of the way round for the square rim and the almond: corners to corners.
        let target: Vec<[f64; 2]> = (0..n)
            .map(|k| {
                // Rim order: 8 along the bottom, 4 up the outside, 8 back along the top, 4 down.
                let t = match k {
                    0..=8 => 61.0 + 59.0 - mix(7.0, 53.0, k as f64 / 8.0),
                    9..=11 => return self.eye_at(side, outer_corner(self, e, (k as f64 - 8.0) / 4.0)),
                    12..=20 => mix(53.0, 7.0, (k as f64 - 12.0) / 8.0),
                    _ => return self.eye_at(side, inner_corner(self, e, (k as f64 - 20.0) / 4.0)),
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
        let (origin, back, up) = (v(0.338 * self.face.width, 0.372, -0.315), v(0.46, 0.0, -0.888), v(0.08, 0.975, -0.21));
        let out = back.cross(up).normalized();
        // Rings from the hollow to the rim and round behind it: size and height above the plate.
        let rings = [(0.18, -0.020), (0.45, -0.016), (0.66, -0.002), (0.80, 0.014), (0.93, 0.013), (1.0, 0.0), (0.92, -0.020), (0.70, -0.034)];
        let mut m = Mesh::default();
        for (k, (size, lift)) in rings.into_iter().enumerate() {
            let uv = if k < 3 { [0.985, 0.012] } else { [0.99, 0.5] };
            for i in 0..SEG {
                let t = i as f64 / SEG as f64 * 2.0 * PI;
                let (s, c) = t.sin_cos();
                let size = size * self.face.ears;
                let wide = 0.066 * (0.86 + 0.26 * s);
                // The hollow lies low and towards the face, the fold above it stays skin.
                let low = ramp(0.85, 0.40, size);
                let p = origin + back * (0.050 - 0.010 * low + wide * c * size * (1.0 - 0.18 * low)) + up * (0.004 - 0.026 * low + 0.136 * s * size * (1.0 - 0.12 * low)) + out * lift;
                m.vert(p, uv);
            }
        }
        let id = |j: usize, i: usize| (j * SEG + i % SEG) as u32;
        for j in 0..rings.len() - 1 {
            for i in 0..SEG {
                m.quad(id(j, i), id(j + 1, i), id(j + 1, i + 1), id(j, i + 1));
            }
        }
        let c = m.vert(origin + back * 0.040 - up * 0.022 + out * -0.021, [0.985, 0.012]);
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
            .map(|j| (0..=10).map(|i| self.eye_at(side, [mix(-1.10, 1.08, f64::from(i) / 10.0), mix(-1.12, 1.10, f64::from(j) / 8.0)])).collect())
            .collect();
        self.patch(&rows, |_, _| -0.026, side)
    }

    /// The iris is a disc of its own a little in front of the white.
    fn iris(&self, side: f64) -> Mesh {
        const SEG: usize = 32;
        let k = self.face.iris_size;
        // The iris stays round when the lids close in on it.
        let tall = self.face.eye_height;
        let (cx, cy, rx, ry) = (-0.11, 0.08, 0.605 * k, 1.13 * k * mix(1.0, tall, 0.45) / tall);
        let mut m = Mesh::default();
        let put = |x: f64, y: f64, m: &mut Mesh| {
            let p = self.eye_at(side, [cx + x * rx, cy + y * ry]);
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

    /// The upper lashes, one soft stroke that is heaviest near the outer corner and ends below it,
    /// and a hint of the lower ones.
    fn lashes(&self, side: f64, e: &Expression) -> [Mesh; 2] {
        // Along the lid: position, thickness.
        const THICK: [[f64; 2]; 8] = [[0.0, 0.03], [0.10, 0.08], [0.30, 0.15], [0.55, 0.22], [0.75, 0.29], [0.88, 0.33], [0.96, 0.29], [1.0, 0.21]];
        let mut low = Vec::new();
        let mut high = Vec::new();
        for i in 0..=22 {
            let t = f64::from(i) / 22.0;
            let p = self.lids(e, t)[0];
            let thick = 1.1 * lookup(&THICK, t)[1] * self.face.lash_size * mix(0.70, 1.0, e.eyes.min(1.0));
            let out = [0.62 * p[0] * p[0].abs(), 1.0 - 0.35 * p[0].abs().powi(3)];
            low.push([p[0], p[1] - 0.04]);
            high.push([p[0] + out[0] * thick, p[1] + out[1] * thick]);
        }
        // The stroke runs a little past the corner and comes to a point.
        let (a, b) = (low[22], high[22]);
        let tip = [1.30, b[1] - mix(-0.02, 0.24, e.eyes.min(1.0))];
        for t in [0.45, 0.8, 1.0] {
            low.push([mix(a[0], tip[0], t), mix(a[1], tip[1], t * t)]);
            high.push([mix(b[0], tip[0], t), mix(b[1], tip[1], t * t)]);
        }
        let to_face = |l: &[[f64; 2]]| l.iter().map(|p| self.eye_at(side, *p)).collect::<Vec<_>>();
        let mid: Vec<[f64; 2]> = low.iter().zip(&high).map(|(a, b)| [mix(a[0], b[0], 0.5), mix(a[1], b[1], 0.5)]).collect();
        let upper = self.patch(&[to_face(&low), to_face(&mid), to_face(&high)], |_, j| 0.003 + 0.011 * (1.0 - (2.0 * j - 0.7).powi(2)).max(0.0), side);

        let mut top = Vec::new();
        let mut bottom = Vec::new();
        for i in 0..=10 {
            let f = f64::from(i) / 10.0;
            let p = self.lids(e, mix(0.55, 0.97, f))[1];
            let thick = 0.055 * (PI * mix(0.03, 0.72, f)).sin() * mix(0.3, 1.0, e.eyes.min(1.0));
            top.push([p[0], p[1] + 0.01]);
            bottom.push([p[0] + 0.02 * f, p[1] - thick]);
        }
        let lower = self.patch(&[to_face(&bottom), to_face(&top)], |_, _| 0.003, side);
        [upper, lower]
    }

    /// The fold above the upper lid, a thin skin-coloured line.
    fn fold(&self, side: f64, e: &Expression) -> Mesh {
        let mut rows = [Vec::new(), Vec::new()];
        for i in 0..=14 {
            let f = f64::from(i) / 14.0;
            let p = self.lids(e, mix(0.12, 0.80, f))[0];
            let y = p[1] + mix(0.30, 0.52, f);
            let thick = 0.040 * (PI * mix(0.04, 0.96, f)).sin();
            rows[0].push(self.eye_at(side, [p[0] * 1.02, y]));
            rows[1].push(self.eye_at(side, [p[0] * 1.02, y + thick]));
        }
        self.patch(&rows, |_, _| 0.003, side)
    }

    fn brow(&self, side: f64, e: &Expression) -> Mesh {
        let f = self.face;
        let mut rows = [Vec::new(), Vec::new()];
        for i in 0..=12 {
            let t = f64::from(i) / 12.0;
            let x = mix(0.088, 0.246, t) * f.width;
            let arch = 0.024 * (PI * (0.10 + 0.72 * t)).sin();
            let y = 0.474 + 0.01 * (f.brow_y + f.eye_y) + arch - 0.010 * t + f.brow_tilt.to_radians() * (x - 0.16) + 0.026 * e.brow + 0.042 * e.brow_slant * (t - 0.45);
            let thick = 0.0082 * f.brow_size * (PI * mix(0.14, 0.985, t.powf(0.75))).sin().powf(0.8);
            rows[0].push([side * x, y - thick * 0.5]);
            rows[1].push([side * x, y + thick * 0.5]);
        }
        self.patch(&rows, |_, _| 0.004, side)
    }

    /// The mouth is drawn: a fine line that opens into a dark shape with a tongue.
    fn mouth(&self, e: &Expression) -> Mesh {
        const N: usize = 16;
        let f = self.face;
        let wide = mix(0.046, 0.050, e.mouth) * f.mouth;
        let (y0, open) = (0.139 + 0.01 * f.mouth_y, 0.062 * e.mouth * f.mouth);
        let mut rows: Vec<Vec<[f64; 2]>> = Vec::new();
        for j in 0..=4 {
            let g = f64::from(j) / 4.0;
            rows.push(
                (0..=N)
                    .map(|i| {
                        let x = mix(-1.0, 1.0, i as f64 / N as f64);
                        let bow = (1.0 - x * x).max(0.0);
                        let line = 0.0038 * bow.powf(0.5) + 0.0004;
                        let corner = 0.013 * e.smile * (x * x - 0.40);
                        let top = y0 + corner + line * 0.5 + 0.004 * e.mouth * bow;
                        let low = y0 + corner - line * 0.5 - open * bow.powf(0.55);
                        [x * wide, mix(low, top, g)]
                    })
                    .collect(),
            );
        }
        self.patch(&rows, |_, _| 0.0030, 1.0)
    }
}

/// Points on the short sides of the eye opening, `f` from the lower to the upper lid outside and
/// from the upper to the lower inside.
fn outer_corner(h: &Head, e: &Expression, f: f64) -> [f64; 2] {
    let k = 1.0 - (2.0 * f - 1.0).abs();
    let [up, low] = h.lids(e, mix(0.883, 1.0, smooth(k)));
    if f < 0.5 { low } else { up }
}

fn inner_corner(h: &Head, e: &Expression, f: f64) -> [f64; 2] {
    let k = 1.0 - (2.0 * f - 1.0).abs();
    let [up, low] = h.lids(e, mix(0.117, 0.0, smooth(k)));
    if f < 0.5 { up } else { low }
}

/// The shadow the head throws on the neck, which is what makes a jaw readable: `round` runs from
/// the throat (0) to the nape (1), `h` is the height over the chin in head heights. It ends on a
/// curve that rises to the ear.
pub fn neck_shade(skin: Rgb, round: f64, h: f64) -> Rgb {
    let low = -0.085 - 0.035 * (2.6 * PI * round).cos() + 0.36 * ramp(0.36, 0.66, round);
    // Where the edge climbs, a step across is a big step up: keep it equally crisp on the skin.
    let soft = 0.010 + 0.075 * ramp(0.36, 0.46, round) * ramp(0.70, 0.58, round);
    mix3(skin, tint(skin, [0.965, 0.835, 0.810]), edge(low - h, soft))
}

/// The skin below the edge of the jaw has a strip of its own at the side of the picture: across it
/// runs the way round the neck, from the front to the back, and up it the height.
const NECK_U: [f64; 2] = [0.895, 0.965];
const NECK_LOW: f64 = -0.20;
const NECK_HIGH: f64 = 0.20;

fn neck_uv(a: f64, y: f64) -> [f32; 2] {
    [mix(NECK_U[0], NECK_U[1], a.abs() / PI) as f32, ((y - NECK_LOW) / (NECK_HIGH - NECK_LOW)).clamp(0.002, 0.998) as f32]
}

fn skin_uv(p: Vec3, behind: bool) -> [f32; 2] {
    if behind { [if p.x < 0.0 { 0.01 } else { 0.99 }, 0.5] } else { [(p.x + 0.5) as f32, p.y.clamp(0.005, 0.99) as f32] }
}

/// A breath of colour in the cheeks and the small shade that stands for the nose.
pub fn paint_skin(f: &Face) -> Image {
    let warm = tint(f.skin, [0.985, 0.835, 0.800]);
    let blush = tint(f.skin, [1.0, 0.72, 0.69]);
    let nose = 0.232 + 0.01 * f.nose_y;
    Image::paint(1024, 1024, |u, y| {
        let x = u - 0.5;
        let mut c = f.skin;
        let cheek = oval([x.abs(), y], [0.212, 0.272], [0.070, 0.038], 6.0);
        c = mix3(c, blush, 0.60 * f.blush * edge(cheek, 0.100));
        // A few fine slanted strokes, as in ink drawings.
        for k in 0..4 {
            let x0 = 0.182 + 0.019 * f64::from(k);
            let d = stroke([x.abs(), y], &[[x0 - 0.007, 0.256, 0.0003], [x0, 0.271, 0.0008], [x0 + 0.006, 0.286, 0.0003]]);
            c = mix3(c, tint(f.skin, [0.97, 0.64, 0.62]), 0.65 * f.blush * edge(d, 0.0022));
        }
        c = mix3(c, warm, 0.55 * edge(oval([x, y], [0.0, nose - 0.006], [0.016, 0.0075], 0.0), 0.012));
        c = mix3(c, times(warm, 0.80), 0.45 * edge(oval([x, y], [0.0, nose - 0.010], [0.0036, 0.0016], 0.0), 0.003));
        // Shade under the lower lip.
        c = mix3(c, warm, 0.30 * edge(oval([x, y], [0.0, 0.110 + 0.01 * f.mouth_y], [0.022, 0.0035], 0.0), 0.008));
        if u > NECK_U[0] - 0.01 && u < NECK_U[1] + 0.005 {
            return neck_shade(f.skin, (u - NECK_U[0]) / (NECK_U[1] - NECK_U[0]), mix(NECK_LOW, NECK_HIGH, y));
        }
        if u > 0.97 && y < 0.03 {
            c = tint(f.skin, [0.975, 0.835, 0.800]);
        }
        mix3(c, warm, 0.75 * ramp(0.56, 0.76, y))
    })
}

/// Where the skin gets an ink line: not around the eyes nor inside the ears.
pub fn line_mask() -> Image {
    Image::paint(128, 128, |u, y| {
        let eye = oval([(u - 0.5).abs(), y], [EYE_AT[0], EYE_AT[1]], [0.15, 0.12], 0.0) < 0.0;
        // Nor where the skin of the head goes over into that of the body.
        let seam = (NECK_U[0] - 0.01..NECK_U[1] + 0.005).contains(&u) && y < (-0.045 - NECK_LOW) / (NECK_HIGH - NECK_LOW);
        if eye || seam || (u > 0.97 && y < 0.10) { [0.0; 3] } else { [1.0; 3] }
    })
}

pub fn paint_white(f: &Face) -> Image {
    let shade = mix3([0.66, 0.67, 0.78], f.skin, 0.25);
    Image::paint(64, 64, |_, y| mix3([0.955, 0.955, 0.970], shade, 0.80 * ramp(0.50, 0.86, y)))
}

/// A drawn iris: night above, light gathering below, a fine rim, an upright pupil and small,
/// crisp highlights.
pub fn paint_iris(f: &Face) -> Image {
    let c = f.iris;
    let deep = mix3(times(c, 0.26), [0.09, 0.07, 0.17], 0.40);
    let mid = times(c, 0.80);
    let light = mix3(c.map(|k| (k * 1.18 + 0.06).min(1.0)), [1.0, 0.98, 0.90], 0.32);
    Image::paint(384, 384, |u, w| {
        let (x, y) = (2.0 * u - 1.0, 2.0 * w - 1.0);
        let r = x.hypot(y);
        let mut p = mix3(light, mid, ramp(-0.70, 0.05, y));
        p = mix3(p, deep, 0.95 * ramp(0.02, 0.62, y + 0.10 * x * x));
        // A ring around the pupil, brighter below.
        let ring = (r - 0.50).abs() - 0.05;
        p = mix3(p, light, 0.38 * edge(ring, 0.16) * (1.0 - ramp(-0.35, 0.25, y)));
        // Fine rays near the lower rim.
        let a = y.atan2(x);
        let ray = 0.5 + 0.5 * (a * 31.0 + 1.3 * (a * 7.0).sin()).sin();
        p = mix3(p, deep, 0.20 * ray * ramp(0.55, 0.85, r) * (1.0 - ramp(-0.1, 0.4, y)));
        // Light pooled at the bottom.
        p = mix3(p, mix3(light, [1.0; 3], 0.45), 0.55 * edge(oval([x, y], [0.0, -0.66], [0.40, 0.17], 0.0), 0.22));
        p = mix3(p, deep, 0.90 * ramp(0.86, 0.96, r));
        let pupil = [0.225 * f.pupil, 0.315 * f.pupil];
        p = mix3(p, times(deep, 0.45), edge(oval([x, y], [0.0, 0.03], pupil, 0.0), 0.05));
        // The lid's shadow.
        p = mix3(p, times(deep, 0.60), 0.75 * ramp(0.45, 0.85, y));
        let s = f.shine;
        p = mix3(p, [1.0; 3], edge(oval([x, y], [-0.34, 0.40], [0.175 * s, 0.150 * s], -18.0), 0.035));
        p = mix3(p, [1.0; 3], 0.95 * edge(oval([x, y], [0.37, -0.40], [0.088 * s, 0.088 * s], 0.0), 0.035));
        mix3(p, [1.0; 3], 0.85 * edge(oval([x, y], [0.20, -0.52], [0.042 * s, 0.042 * s], 0.0), 0.030))
    })
}

/// Mouth: a soft line at rest, and when open dark red with the tongue low down.
pub fn paint_mouth(f: &Face) -> Image {
    let ink = tint(f.skin, [0.80, 0.52, 0.50]);
    Image::paint(96, 96, |u, w| {
        let x = 2.0 * u - 1.0;
        let mut p = [0.60, 0.21, 0.23];
        p = mix3(p, [0.93, 0.50, 0.49], edge(oval([x, w], [0.0, 0.08], [0.62, 0.42], 0.0), 0.06));
        let rim = (w.min(1.0 - w) * 9.0).min((1.0 - x.abs()) * 7.0);
        mix3(p, ink, 1.0 - ramp(0.45, 0.85, rim))
    })
}

/// Normals of a plain egg for the face, so its toon shadow is one clean shape.
pub fn egg_normal(p: Vec3) -> Vec3 {
    let d = p - v(0.0, 0.48, -0.30);
    v(d.x / 0.180, d.y / 0.36, d.z / 0.150)
}

