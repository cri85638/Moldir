//! The head: a quad mesh laid out in loops from neck to crown with real rings around the eyes,
//! and the drawn features that sit on it.
//!
//! Lengths are in head heights. The chin is at `y = 0`, the crown at `y = 1`, the face looks to
//! `+Z` and the character's left is `+X`. The numbers follow what well-made anime heads share: a
//! skull almost as deep as it is high, cheeks that turn back early, a small nose, eyes a little
//! below the middle and about as wide as the gap between them.

use crate::body::{spot, Figure, Spot};
use crate::kin::near;
use crate::mesh::{lookup, mix, ramp, smooth, spline, v, Mesh};
use crate::paint::{edge, hex, mix3, oval, stroke, tint, Curve, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// One loop of the head: heights at the front, side and back, depth at the front, half width,
/// depth at the back, depth of the widest spot, and how late the loop climbs from front to side.
type Loop = [f64; 8];

const LOOPS: [Loop; 20] = [
    // yf    ys     yb     zf      w      zb      zw     climb
    [-0.20, -0.20, -0.20, -0.262, 0.137, -0.528, -0.395, 1.5],
    [-0.105, -0.105, -0.105, -0.246, 0.141, -0.526, -0.385, 1.5],
    [0.020, 0.080, -0.010, -0.200, 0.154, -0.522, -0.355, 1.5],
    [0.008, 0.144, 0.070, -0.066, 0.214, -0.540, -0.335, 1.5],
    [0.009, 0.206, 0.165, 0.010, 0.268, -0.592, -0.325, 1.38],
    [0.056, 0.254, 0.255, 0.056, 0.297, -0.668, -0.325, 1.75],
    [0.130, 0.290, 0.335, 0.085, 0.320, -0.728, -0.325, 2.4],
    [0.200, 0.350, 0.415, 0.098, 0.333, -0.766, -0.325, 3.2],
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

/// Columns of the head: share of the half width in front, degrees behind.
const FRONT: [f64; 18] = [0.0, 0.032, 0.072, 0.125, 0.21, 0.295, 0.38, 0.465, 0.55, 0.635, 0.72, 0.79, 0.85, 0.90, 0.94, 0.97, 0.99, 1.0];
const BACK: [f64; 5] = [104.0, 120.0, 138.0, 158.0, 180.0];

/// Loop that runs along the edge of the jaw, from the chin to below the ear.
const JAW: f64 = 4.0;
/// The neck the table above belongs to: half width, front and back.
pub const NECK: [f64; 3] = [0.147, -0.236, -0.527];
/// Loop of the neck in which the skin of the body ends.
pub const COLLAR: f64 = 1.2;
/// Heights over the chin at which the neck of the body is measured.
pub const NECK_AT: [f64; 3] = [-0.20, -0.105, -0.02];

/// How a face falls back from its middle line: share of the way to the side, share of the depth.
/// Shallow at first, round over the cheek, then straight back along the side of the head.
const FALL: [[f64; 2]; 10] = [[0.0, 0.0], [0.14, 0.016], [0.28, 0.050], [0.42, 0.094], [0.56, 0.146], [0.70, 0.210], [0.82, 0.302], [0.91, 0.430], [0.97, 0.610], [1.0, 1.0]];

/// The same along the edge of the jaw, which turns back at once: seen from below a jaw is a
/// rounded V, not a box.
const FALL_JAW: [[f64; 2]; 10] = [[0.0, 0.0], [0.14, 0.018], [0.28, 0.072], [0.42, 0.148], [0.56, 0.240], [0.70, 0.352], [0.82, 0.510], [0.91, 0.690], [0.97, 0.880], [1.0, 1.0]];

/// How the edge of the jaw climbs from the chin to below the ear: share of the way to the side,
/// share of the height. Almost straight along the jaw, then steeper and steeper to the ear.
const RISE_JAW: [[f64; 2]; 9] = [[0.0, 0.0], [0.09, 0.012], [0.19, 0.056], [0.36, 0.172], [0.54, 0.298], [0.65, 0.375], [0.79, 0.530], [0.89, 0.710], [1.0, 1.0]];

/// How far nose and lips stand out along the middle line, and how wide.
const RELIEF: [[f64; 3]; 13] = [
    [0.095, 0.000, 0.040],
    [0.120, 0.008, 0.042],
    [0.140, 0.000, 0.042],
    [0.160, 0.010, 0.040],
    [0.185, 0.012, 0.030],
    [0.208, 0.022, 0.026],
    [0.224, 0.037, 0.026],
    [0.243, 0.044, 0.024],
    [0.261, 0.039, 0.021],
    [0.280, 0.027, 0.018],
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
    /// 0 a wide mouth, 1 a small round one.
    pub round: f64,
    /// Corners of the mouth, -1 down to 1 up.
    pub smile: f64,
    /// Brows, -1 lowered to 1 raised, and their slant, -1 worried to 1 angry.
    pub brow: f64,
    pub brow_slant: f64,
}

impl Expression {
    pub const CALM: Self = Self { eyes: 1.0, joy: 0.0, mouth: 0.0, round: 0.0, smile: 0.75, brow: 0.0, brow_slant: 0.0 };
}

/// Every feature on its own: sizes are 1 for the usual one, shifts are 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub skin: Rgb,
    /// 0 the head of a woman, 1 that of a man; between them something of both.
    pub kin: f64,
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
    // The eyes: how the lids are cut, and apart from that everything about their colour.
    pub cut: crate::eyes::Cut,
    pub gaze: crate::eyes::Gaze,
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
    /// Which way the outer lashes point: up (positive) or down.
    pub flick: f64,
    /// How the lashes are drawn, or as on the head, and for the drawn ones how much there is of
    /// the band, the wing, the length of the spikes and what lies below the eye.
    pub ink: Option<&'static crate::lashes::Ink>,
    pub lash_cut: [f64; 4],
    /// The fold over the lid, 1 the usual one, and the colour on the lid.
    pub fold: f64,
    pub shadow: Option<Rgb>,
    // Brows, nose, mouth.
    pub brow: Rgb,
    pub brow_cut: crate::eyes::BrowCut,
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
            skin: hex(0xfdeadb),
            kin: 0.0,
            width: 1.0,
            depth: 1.0,
            crown: 1.0,
            cheeks: 1.0,
            jaw: 1.0,
            chin: 1.0,
            point: 0.5,
            ears: 1.0,
            cut: Default::default(),
            gaze: Default::default(),
            eye_width: 1.0,
            eye_height: 1.0,
            eye_gap: 1.0,
            eye_y: 0.0,
            eye_tilt: 0.0,
            lid: 0.0,
            iris_size: 1.0,
            pupil: 1.0,
            shine: 1.0,
            lash: hex(0x33191c),
            lash_size: 1.0,
            flick: 0.0,
            ink: None,
            lash_cut: [1.0; 4],
            fold: 1.0,
            shadow: None,
            brow: hex(0x6b4a3f),
            brow_cut: Default::default(),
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

pub use crate::eyes::eye;

pub struct Head<'a> {
    pub face: &'a Face,
    /// Half width, front and back of the neck it sits on, in head heights, at the three heights of
    /// [`NECK_AT`].
    pub neck: [[f64; 3]; 3],
    /// How far the ears lie back against the head under long hair, 0 to 1.
    pub tuck: f64,
}

/// The pieces of a finished head, in head heights.
pub struct HeadParts {
    pub skin: Mesh,
    /// What lies below the edge of the jaw: its underside and the neck.
    pub neck: Mesh,
    pub white: Mesh,
    pub iris: Mesh,
    /// The light on the eyes.
    pub shine: Mesh,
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
            let at = |j: usize| [NECK_AT[j], self.neck[j][k]];
            l[i] += (lookup(&[at(0), at(1), at(2)], y)[1] - NECK[k]) * neck;
        }
        // At its foot the neck begins to widen into the shoulders.
        let foot = 1.0 - ramp(0.9, 2.0, r);
        l[4] *= 1.0 + 0.085 * foot;
        l[5] -= 0.005 * foot;
        // A sharp chin climbs evenly from its tip, a round one stays low before it climbs.
        l[7] *= 1.0 + 0.55 * (0.5 - f.point) * low;
        // A strong jaw has its corner higher and further back.
        l[1] += 0.55 * (f.jaw - 1.0).max(0.0) * head * (1.0 - ramp(4.5, 9.0, r));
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
        let (x, y) = (w * s, mix(yf, ys, self.rise(s.abs(), r, climb)));
        let fall = mix(lookup(&FALL_JAW, s.abs())[1], lookup(&FALL, s.abs())[1], ramp(JAW, 8.0, r) + 1.0 - ramp(2.0, 3.4, r));
        let col = FRONT.windows(2).position(|k| s.abs() <= k[1]).map_or(17.0, |i| i as f64 + (s.abs() - FRONT[i]) / (FRONT[i + 1] - FRONT[i]));
        let p = v(x, y, zf - (zf - zw) * fall + self.relief(x, y)) + self.fit(col, r, s);
        v(p.x * (1.0 + self.round_chin(p.y) * ramp(2.4, 3.4, r)), p.y, p.z)
    }

    /// How much wider the tip of the chin is than that of the plain head, `y` over the chin: a
    /// round chin is a U, a sharp one a V. A long chin gets broader too, or its tip would be drawn
    /// out to a point.
    fn round_chin(&self, y: f64) -> f64 {
        let f = self.face;
        let long = f.chin - 1.0;
        let wide = 0.90 * (0.5 - f.point) + 1.2 * long.max(0.0);
        wide * ramp(0.16, 0.02, y + 0.12 * long)
    }

    /// The way from the plain surface to that of the finished heads it follows.
    fn fit(&self, col: f64, r: f64, side: f64) -> Vec3 {
        let d = crate::kin::fit(self.face.kin, col, r);
        v(d.x * self.face.width * if side < 0.0 { -1.0 } else { 1.0 }, d.y, d.z)
    }

    /// How high loop `r` has climbed `s` of the way to the side.
    fn rise(&self, s: f64, r: f64, climb: f64) -> f64 {
        let jaw = ramp(2.6, 3.6, r) * (1.0 - ramp(4.4, 6.5, r));
        mix(s.powf(climb), lookup(&RISE_JAW, s)[1].max(0.0).powf(1.0 + 0.5 * (0.5 - self.face.point)), jaw)
    }

    /// Point of the skull at angle `a` (0 front, positive to the left) on loop `r`.
    pub fn at(&self, a: f64, r: f64) -> Vec3 {
        // Any turn: past the back the right side begins.
        let a = (a + PI).rem_euclid(2.0 * PI) - PI;
        if a.cos() > 0.0 {
            return self.front(a.sin(), r);
        }
        let [_, ys, yb, _, w, zb, zw, _] = self.row(r);
        let (sn, cs) = (a.sin().abs(), a.cos().abs());
        let k = (sn.powf(2.1) + cs.powf(2.1)).powf(-1.0 / 2.1);
        let deg = a.abs().to_degrees();
        let col = 17.0 + if deg < BACK[0] { (deg - 90.0) / (BACK[0] - 90.0) } else { BACK.windows(2).position(|b| deg <= b[1]).map_or(5.0, |i| 1.0 + i as f64 + (deg - BACK[i]) / (BACK[i + 1] - BACK[i])) };
        v(w * sn * k * a.signum(), mix(yb, ys, (sn * k).min(1.0).powi(2)), zw + (zb - zw) * cs * k) + self.fit(col, r, a)
    }

    /// Nose and lips, added to the front of the plain face.
    fn relief(&self, x: f64, y: f64) -> f64 {
        let f = self.face;
        let nose = y > 0.175;
        let y = y - if nose { 0.01 * f.nose_y } else { 0.01 * f.mouth_y };
        let [_, out, wide] = lookup(&RELIEF, y);
        // Cheek and brow stand out, the eye lies between them: that gives the far side of the face
        // its line when the head is turned.
        let swell = |at: f64, high: f64, w: f64, h: f64| (-((x.abs() - at) / w).powi(2) - ((y - high) / h).powi(2)).exp();
        let bones = 0.016 * f.cheeks * swell(0.170, 0.165, 0.080, 0.088) + 0.013 * swell(0.165, 0.505, 0.085, 0.052);
        out * if nose { f.nose } else { 1.0 } * (-(x / wide).powi(2)).exp() + bones
    }

    /// The face straight behind the front-view position `(x, y)`.
    pub fn on_face(&self, x: f64, y: f64) -> Vec3 {
        // The surface also moves a little sideways: look once, then again as far beside the place.
        let p = self.above(x, y);
        let q = self.above(2.0 * x - p.x, 2.0 * y - p.y);
        v(x, y, q.z)
    }

    fn above(&self, x: f64, y: f64) -> Vec3 {
        let (mut lo, mut hi) = (3.6, 18.0);
        for _ in 0..22 {
            let r = 0.5 * (lo + hi);
            let l = self.row(r);
            if mix(l[0], l[1], self.rise((x.abs() / l[4]).min(1.0), r, l[7])) < y { lo = r } else { hi = r }
        }
        let r = 0.5 * (lo + hi);
        self.front((x / self.row(r)[4]).clamp(-0.9999, 0.9999), r)
    }

    /// Eye units to front-view position, on the left side (`side = 1`) or the right.
    pub(crate) fn eye_at(&self, side: f64, e: [f64; 2]) -> [f64; 2] {
        self.eye_flat(side, self.flat(e))
    }

    /// Eye units in head heights from the middle of the eye, still as on the left side.
    pub(crate) fn flat(&self, e: [f64; 2]) -> [f64; 2] {
        let f = self.face;
        let [_, half] = eye(f.kin);
        let (x, y) = (e[0] * half[0] * f.eye_width, e[1] * half[1] * f.eye_height);
        let (s, c) = f.eye_tilt.to_radians().sin_cos();
        [x * c - y * s, x * s + y * c]
    }

    pub(crate) fn eye_flat(&self, side: f64, p: [f64; 2]) -> [f64; 2] {
        let f = self.face;
        let [at, _] = eye(f.kin);
        [side * (at[0] * f.eye_gap * f.width + p[0]), at[1] + 0.01 * f.eye_y + p[1]]
    }

    pub fn build(&self, e: &Expression) -> HeadParts {
        let mut line = Mesh::default();
        let mut lash = Mesh::default();
        let mut brow = Mesh::default();
        let mut white = Mesh::default();
        let mut iris = Mesh::default();
        let mut shine = Mesh::default();
        for side in [1.0, -1.0] {
            white.append(&self.white(side));
            iris.append(&self.iris(side));
            shine.append(&self.shine(side));
            lash.append(&self.lashes(side, e));
            line.append(&self.fold(side, e));
            brow.append(&self.brow(side, e));
        }
        HeadParts { skin: self.skull(e), neck: self.under(), white, iris, shine, lash, brow, line, mouth: self.mouth(e) }
    }

    /// Angles of the columns of the head: once round from the front to the left.
    pub fn columns() -> Vec<f64> {
        let mut half: Vec<f64> = FRONT.iter().map(|s| s.asin()).collect();
        half.extend(BACK.iter().map(|d| d.to_radians()));
        let n = 2 * (half.len() - 1);
        (0..n).map(|i| if i < half.len() { half[i] } else { -half[n - i] }).collect()
    }

    /// The underside of the jaw and the neck, down to the skin of the body.
    fn under(&self) -> Mesh {
        const ROWS: [f64; 11] = [COLLAR, 1.4, 1.75, 2.0, 2.3, 2.65, 3.0, 3.35, 3.7, 3.88, JAW];
        let around = Self::columns();
        let mut m = Mesh::default();
        let mut low: Option<Vec<u32>> = None;
        for r in ROWS {
            let row: Vec<u32> = around.iter().map(|a| m.vert(self.at(*a, r), [(0.01 + 0.98 * a.abs() / PI) as f32, (0.01 + 0.98 * r / JAW) as f32])).collect();
            if let Some(l) = low {
                m.stitch(&l, &row, true);
            }
            low = Some(row);
        }
        m
    }

    /// The head above the edge of the jaw with an opening for each eye, all quads except the very
    /// top.
    fn skull(&self, e: &Expression) -> Mesh {
        // The eye sits in the cells between these columns and rows.
        const COLS: std::ops::Range<usize> = 3..11;
        let around = Self::columns();
        let n = around.len();
        let angle = |i: usize| around[i];

        let mut rows: Vec<f64> = vec![JAW, 4.25, 4.5];
        let first_y = [
            0.060, 0.086, 0.110, 0.126, 0.140, 0.158, 0.182, 0.203, 0.222, 0.238, 0.258, 0.276, 0.292, 0.342, 0.392,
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
        let crown = m.vert(v(0.0, 1.0 + 0.55 * (self.face.crown - 1.0), -0.313), [0.99, 0.99]);
        for i in 0..n {
            m.tri(id(top, i), id(top, i + 1), crown);
        }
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
        // Same share of the way round for the square rim and the almond: corners to corners. The
        // rim goes 8 along the bottom, 4 up the outside, 8 back along the top and 4 down.
        let target = |k: f64| -> [f64; 2] {
            let t = match k {
                k if k <= 8.0 => 61.0 + 59.0 - mix(7.0, 53.0, k / 8.0),
                k if k < 12.0 => return self.eye_at(side, outer_corner(self, e, (k - 8.0) / 4.0)),
                k if k <= 20.0 => mix(53.0, 7.0, (k - 12.0) / 8.0),
                _ => return self.eye_at(side, inner_corner(self, e, (k - 20.0) / 4.0)),
            };
            let i = (t.floor() as usize).min(lid.len() - 1);
            let j = (i + 1) % lid.len();
            let f = t - t.floor();
            self.eye_at(side, [mix(lid[i][0], lid[j][0], f), mix(lid[i][1], lid[j][1], f)])
        };
        let face = |m: &mut Mesh, a: u32, b: u32, c: u32, d: u32| if side > 0.0 { m.quad(a, b, c, d) } else { m.quad(d, c, b, a) };
        let mut last = rim.to_vec();
        for step in [0.36, 0.72] {
            let ring: Vec<u32> = (0..n)
                .map(|k| {
                    let (p, t) = (m.pos[rim[k] as usize], target(k as f64));
                    let q = self.on_face(mix(p.x, t[0], step), mix(p.y, t[1], step));
                    m.vert(q, skin_uv(q, false))
                })
                .collect();
            for k in 0..n {
                face(m, last[k], last[(k + 1) % n], ring[(k + 1) % n], ring[k]);
            }
            last = ring;
        }
        // Twice as many points along the lids themselves, then their wall: dark under the upper
        // lashes, skin at the lower lid.
        let fine: Vec<[f64; 2]> = (0..2 * n).map(|k| target(0.5 * k as f64)).collect();
        let up = |k: usize| { let k = 0.5 * k as f64; (ramp(9.0, 11.5, k) * ramp(23.0, 18.5, k)) as f32 };
        // The black beside the upper lid goes with it: a hem of fixed width that never stretches.
        let hem: Vec<[f64; 2]> = (0..2 * n)
            .map(|k| {
                let (a, t, b) = (fine[(k + 2 * n - 1) % (2 * n)], fine[k], fine[(k + 1) % (2 * n)]);
                let (x, y) = ((b[1] - a[1]) * side, (a[0] - b[0]) * side);
                let (p, q) = (m.pos[last[k / 2] as usize], m.pos[last[(k / 2 + k % 2) % n] as usize]);
                let room = (0.5 * (p.x + q.x) - t[0]).hypot(0.5 * (p.y + q.y) - t[1]);
                let w = (0.45 * room).min(0.0062) / x.hypot(y).max(1e-9);
                [t[0] + x * w, t[1] + y * w]
            })
            .collect();
        let hem: Vec<u32> = hem.iter().map(|t| { let q = self.on_face(t[0], t[1]); m.vert(q, skin_uv(q, false)) }).collect();
        let rows = [None, Some(0.0), Some(crate::eyes::LID)].map(|deep| -> Vec<u32> {
            fine.iter()
                .enumerate()
                .map(|(k, t)| {
                    let q = self.on_face(t[0], t[1]);
                    match deep {
                        None => m.vert(q, skin_uv(q, false)),
                        Some(d) => m.vert(q - Vec3::Z * d, [RIM[0], RIM[1] + (RIM[2] - RIM[1]) * up(k)]),
                    }
                })
                .collect()
        });
        for k in 0..n {
            let (a, b, o) = (last[k], last[(k + 1) % n], &hem);
            let (p, q, r) = (o[2 * k], o[2 * k + 1], o[(2 * k + 2) % (2 * n)]);
            for t in [[a, q, p], [a, b, q], [b, r, q]] {
                if side > 0.0 { m.tri(t[0], t[1], t[2]) } else { m.tri(t[0], t[2], t[1]) }
            }
        }
        for k in 0..2 * n {
            let i = (k + 1) % (2 * n);
            face(m, hem[k], hem[i], rows[0][i], rows[0][k]);
            face(m, rows[1][k], rows[1][i], rows[2][i], rows[2][k]);
        }
    }

    fn ear(&self) -> Mesh {
        let (k, f) = (near(self.face.kin), self.face);
        let mut m = Mesh::default();
        // It grows from where it meets the head.
        let root = v(0.335, 0.33, -0.36);
        for (p, uv) in k.ear.iter().zip(&k.ear_uv) {
            let mut q = root + (*p - root) * f.ears;
            q.x -= 0.72 * self.tuck * (q.x - 0.350).max(0.0);
            let uv = if uv[0] < -0.5 { [0.99, 0.5] } else { [(EAR[0][0] + EAR[1][0] * uv[0]) as f32, (EAR[0][1] - EAR[1][1] * uv[1]) as f32] };
            m.vert(v(q.x + root.x * (f.width - 1.0), q.y, q.z), uv);
        }
        k.ear_tris.iter().for_each(|t| m.tri(t[0], t[1], t[2]));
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

    /// The fold above the upper lid, a thin line of the colour of the skin, or a darker one with a
    /// second beside it.
    fn fold(&self, side: f64, e: &Expression) -> Mesh {
        let f = self.face;
        let mut m = Mesh::default();
        let mut line = |from: f64, to: f64, high: [f64; 2], thick: f64| {
            let mut rows = [Vec::new(), Vec::new()];
            for i in 0..=14 {
                let q = f64::from(i) / 14.0;
                let p = self.lids(e, mix(from, to, q))[0];
                let y = p[1] + mix(high[0], high[1], q) * f.eye_height.powf(-0.7);
                let thick = thick * (PI * mix(0.04, 0.96, q)).sin();
                rows[0].push(self.eye_at(side, [p[0] * 1.02, y]));
                rows[1].push(self.eye_at(side, [p[0] * 1.02, y + thick]));
            }
            // Without a fold the line stays behind the skin: every face has the same parts.
            m.append(&self.patch(&rows, |_, _| if f.fold > 0.05 { 0.003 } else { -0.012 }, side));
        };
        line(0.12, 0.80, [0.62, 0.86], 0.026 * f.fold.max(0.05));
        if f.fold > 1.45 {
            line(0.62, 0.92, [0.94, 0.98], 0.020 * f.fold);
        }
        m
    }

    /// The mouth is drawn: a fine line that opens into a dark shape with a tongue.
    fn mouth(&self, e: &Expression) -> Mesh {
        const N: usize = 16;
        let f = self.face;
        let wide = mix(0.046, 0.076, f.kin) * mix(1.0, mix(1.08, 0.80, f.kin), e.mouth) * f.mouth * (1.0 - 0.52 * e.round * e.mouth.min(1.0));
        let (y0, open) = (mix(0.1345, 0.1565, f.kin) + 0.01 * f.mouth_y, 0.062 * e.mouth * f.mouth.powf(0.5));
        let mut rows: Vec<Vec<[f64; 2]>> = Vec::new();
        let lip = |x: f64| {
            let bow = (1.0 - x * x).max(0.0);
            let line = 0.0038 * bow.powf(0.5) + 0.0004;
            // At rest a man smiles less.
            let corner = 0.013 * e.smile * if e.smile == Expression::CALM.smile { mix(0.80, 0.25, f.kin) } else { 1.0 } * (x * x - 0.40);
            let top = y0 + corner + line * 0.5 + (0.007 * bow.powf(0.45) + 0.020 * e.round * bow.sqrt()) * e.mouth;
            [y0 + corner - line * 0.5 - open * (1.0 - 0.25 * e.round) * bow.powf(0.55), top]
        };
        for j in 0..=4 {
            let g = f64::from(j) / 4.0;
            rows.push(
                (0..=N)
                    .map(|i| {
                        let x = mix(-1.0, 1.0, i as f64 / N as f64);
                        let [low, top] = lip(x);
                        [x * wide, mix(low, top, g)]
                    })
                    .collect(),
            );
        }
        let mut m = self.patch(&rows, |_, _| 0.0056, 1.0);
        // The upper teeth show when it is open, a band that follows the lip.
        let teeth: Vec<Vec<[f64; 2]>> = [0.30, 0.10]
            .iter()
            .map(|g| (0..=N).map(|i| { let x = mix(-0.80, 0.80, i as f64 / N as f64); let [low, top] = lip(x); [x * wide, mix(top, low, g * e.mouth.min(1.0) * ramp(0.25, 0.6, e.mouth)) - 0.002 * g] }).collect())
            .collect();
        // Behind the line of the lips while they are shut.
        let mut band = self.patch(&teeth, |_, _| mix(-0.004, 0.0066, ramp(0.10, 0.30, e.mouth)), 1.0);
        band.uv.iter_mut().for_each(|u| *u = [0.004, 0.004]);
        m.append(&band);
        m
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

/// The neck as seen from the way round it (0 front, 1 back) and the way up (0 where it meets the
/// body, 1 the edge of the jaw): a soft shadow right under the jaw that is gone before the collar
/// bones, and the fine line of the jaw from the ear towards the chin.
pub fn paint_neck(skin: Rgb, kin: f64) -> Image {
    // Beside the jaw it has the tone of the sides of the head, below that of the body.
    let side = tint(skin, crate::kin::skin(kin, 0.49, 0.5));
    Image::paint(512, 512, |u, w| {
        let (u, w) = ((u - 0.01) / 0.98, (w - 0.01) / 0.98);
        let front = 1.0 - ramp(0.50, 0.72, u);
        let under = ramp(0.25, 0.66, w) * front;
        let c = mix3(mix3(skin, side, ramp(0.25, 0.75, w)), tint(skin, [0.965, 0.852, 0.805]), 0.90 * under);
        // Firm on a man, a hint on a woman.
        let from = mix(0.968, 0.950, kin);
        let line = ramp(from, from + 0.010, w) * ramp(0.19, 0.25, u) * (1.0 - ramp(0.480, 0.502, u));
        mix3(c, mix3(tint(skin, [0.66, 0.42, 0.39]), tint(skin, [0.40, 0.23, 0.24]), kin), 0.90 * line)
    })
}

/// Skin of the body: plain, with the few marks an inker gives bare
/// skin: collar bones, the furrow of the spine, knees, and the muscles of a trained man.
pub fn paint_body(skin: Rgb, fig: &Figure) -> Image {
    let (form, male) = (fig.torso(0.0), fig.male);
    let muscle = fig.shape.muscle;
    let strong = (muscle * male / 1.2).clamp(0.0, 1.0);
    // Where the points of the torso lie, once for a coarse net: the picture asks a million times.
    const NET: [usize; 2] = [48, 56];
    let net: Vec<Vec3> = (0..=NET[1]).flat_map(|j| (0..=NET[0]).map(move |i| (i, j))).map(|(i, j)| form.at(PI * i as f64 / NET[0] as f64, fig.y(0.56 + 0.44 * j as f64 / NET[1] as f64))).collect();
    let on = move |a: f64, share: f64| {
        let (x, y) = (a / PI * NET[0] as f64, (share - 0.56) / 0.44 * NET[1] as f64);
        let (i, j) = ((x.max(0.0) as usize).min(NET[0] - 1), (y.max(0.0) as usize).min(NET[1] - 1));
        let p = |i: usize, j: usize| net[j * (NET[0] + 1) + i];
        p(i, j).lerp(p(i + 1, j), x - i as f64).lerp(p(i, j + 1).lerp(p(i + 1, j + 1), x - i as f64), y - j as f64)
    };
    let g = fig.girth;
    let (shade, ink) = (tint(skin, [0.965, 0.830, 0.800]), tint(skin, [0.80, 0.56, 0.52]));
    let belly = [0.785, 0.752, 0.720].map(|y| Curve::new(&[[0.0040, y, 0.0008], [0.0180, y - 0.003, 0.0012], [0.0290, y + 0.001, 0.0002]]));
    let marks = [
        Curve::new(&[[0.0000, -0.0165, 0.0010], [0.0100, -0.0140, 0.0016], [0.0175, -0.0040, 0.0003]]),
        Curve::new(&[[0.0190, 0.0060, 0.0003], [0.0165, 0.0150, 0.0012], [0.0110, 0.0215, 0.0002]]),
        Curve::new(&[[0.1005, 0.0000, 0.0011], [0.0880, 0.0015, 0.0009], [0.0790, 0.0045, 0.0002]]),
        Curve::new(&[[0.1005, -0.1400, 0.0016], [0.0860, -0.1340, 0.0018], [0.0700, -0.1100, 0.0003]]),
        Curve::new(&[[0.0085, 0.9360, 0.0012], [0.0200, 0.9400, 0.0014], [0.0400, 0.9455, 0.0009], [0.0600, 0.9440, 0.0002]]),
        Curve::new(&[[0.0030, 0.8260, 0.0006], [0.0300, 0.8170, 0.0022], [0.0620, 0.8230, 0.0026], [0.0860, 0.8440, 0.0004]]),
        Curve::new(&[[0.0, 0.9050, 0.0002], [0.0, 0.8600, 0.0018], [0.0, 0.8000, 0.0010], [0.0, 0.7300, 0.0012], [0.0, 0.6900, 0.0002]]),
        Curve::new(&[[0.0330, 0.8000, 0.0002], [0.0390, 0.7600, 0.0014], [0.0370, 0.7100, 0.0014], [0.0300, 0.6600, 0.0002]]),
        Curve::new(&[[0.0840, 0.6900, 0.0002], [0.0660, 0.6550, 0.0016], [0.0430, 0.6150, 0.0002]]),
        Curve::new(&[[0.0, 0.9000, 0.0002], [0.0, 0.8200, 0.0014], [0.0, 0.7300, 0.0018], [0.0, 0.6750, 0.0002]]),
        Curve::new(&[[0.0340, 0.9050, 0.0002], [0.0300, 0.8700, 0.0014], [0.0400, 0.8400, 0.0014], [0.0580, 0.8450, 0.0002]]),
    ];
    let arm = arm_marks();
    Image::paint(1024, 1024, |u, w| match spot(u, w) {
        Spot::Arm(round, t) => arm_shade(skin, &arm, muscle, round, t),
        Spot::Leg(a, share) => {
            // Round the leg in shares of its girth, and up from the middle of the knee.
            let q = [a * 0.032, (share - 0.372) * 0.80];
            // The cap of the knee: its lower edge and a hollow to each side of it.
            let cap = marks[0].at(q, 0.0022);
            let side = marks[1].at(q, 0.0022);
            // The fold behind it.
            let fold = marks[2].at(q, 0.0022);
            let calf = marks[3].at(q, 0.0022);
            let c = mix3(skin, shade, cap.max(0.8 * side).max(0.7 * fold).max(strong * calf));
            mix3(c, ink, 0.30 * cap.max(fold))
        }
        Spot::Torso(a, share) => {
            let p = on(a, share);
            let x = p.x / g;
            let mut c = skin;
            let front = a < 0.5 * PI;
            let q = [x, share];
            if front {
                // Collar bones, from the pit of the neck to the shoulders.
                let wide = mix(1.0, 1.22, male);
                let bone = marks[4].at([x / wide, share], 0.0022);
                c = mix3(mix3(c, shade, 0.9 * bone), ink, 0.35 * bone);
                if strong > 0.05 {
                    let plate = marks[5].at(q, 0.0022);
                    let middle = marks[6].at(q, 0.0022);
                    let flank = marks[7].at(q, 0.0022);
                    let belly = belly.iter().map(|b| b.at(q, 0.0022)).fold(0.0, f64::max);
                    let groin = marks[8].at(q, 0.0022);
                    c = mix3(c, shade, strong * plate.max(0.8 * middle).max(0.7 * flank).max(0.6 * belly).max(0.7 * groin));
                }
            } else {
                let spine = marks[9].at(q, 0.0022);
                let blade = marks[10].at(q, 0.0022);
                c = mix3(c, shade, (0.75 * spine).max(mix(0.45, 0.9, strong) * blade));
            }
            c
        }
    })
}

fn arm_marks() -> Vec<Curve> {
    vec![
        Curve::new(&[[0.000, 0.232, 0.0022], [0.026, 0.228, 0.0030], [0.050, 0.210, 0.0004]]),
        Curve::new(&[[0.150, 0.188, 0.0022], [0.128, 0.194, 0.0032], [0.108, 0.176, 0.0024], [0.098, 0.146, 0.0003]]),
        Curve::new(&[[0.150, 0.262, 0.0016], [0.132, 0.266, 0.0016], [0.116, 0.260, 0.0002]]),
        Curve::new(&[[0.016, 0.066, 0.0003], [0.044, 0.112, 0.0026], [0.073, 0.150, 0.0040], [0.104, 0.116, 0.0026], [0.134, 0.072, 0.0003]]),
        Curve::new(&[[0.073, 0.150, 0.0044], [0.068, 0.186, 0.0036], [0.060, 0.224, 0.0003]]),
        Curve::new(&[[0.066, 0.244, 0.0004], [0.048, 0.284, 0.0030], [0.030, 0.336, 0.0016], [0.022, 0.380, 0.0002]]),
        Curve::new(&[[0.106, 0.262, 0.0003], [0.098, 0.306, 0.0024], [0.090, 0.366, 0.0002]]),
        Curve::new(&[[0.074, 0.110, 0.0003], [0.072, 0.160, 0.0034], [0.060, 0.226, 0.0003]]),
        Curve::new(&[[0.000, 0.252, 0.0010], [0.022, 0.250, 0.0012], [0.040, 0.243, 0.0002]]),
    ]
}

/// A trained arm as an inker shades it: the point of the shoulder muscle, the furrow between biceps
/// and triceps, their lower ends, the elbow and the long muscles of the forearm. `round` goes once
/// around from the inner front over the back, `t` from the shoulder to the wrist.
fn arm_shade(skin: Rgb, marks: &[Curve], muscle: f64, round: f64, t: f64) -> Rgb {
    let strong = (muscle / 1.2).clamp(0.0, 1.0);
    if strong < 0.05 {
        return skin;
    }
    // From the front (0) over the outer or the inner side to the back (1).
    let (outer, q) = if round < 0.35 { (false, 0.30 + 2.0 * round) } else if round > 0.85 { (false, 2.0 * round - 1.7) } else { (true, 1.7 - 2.0 * round) };
    let p = [q * 0.15, crate::body::even(t) * 0.50];
    let mut s = marks[0].at(p, 0.0022);
    s = s.max(marks[1].at(p, 0.0022));
    s = s.max(marks[2].at(p, 0.0022));
    if outer {
        s = s.max(marks[3].at(p, 0.0022));
        s = s.max(marks[4].at(p, 0.0022));
        s = s.max(marks[5].at(p, 0.0022));
        s = s.max(marks[6].at(p, 0.0022));
    } else {
        s = s.max(marks[7].at(p, 0.0022));
    }
    let crease = marks[8].at(p, 0.0022);
    let c = mix3(skin, tint(skin, [0.965, 0.830, 0.800]), s * strong);
    mix3(c, tint(skin, [0.80, 0.56, 0.52]), 0.55 * crease * strong)
}

/// Where the neck gets an ink line: not beside the edge of the jaw, which has its own.
pub fn neck_mask() -> Image {
    Image::paint(64, 64, |u, w| [f64::from(u8::from(w < 0.60 || u < 0.235)); 3])
}

fn skin_uv(p: Vec3, behind: bool) -> [f32; 2] {
    if behind { [0.99, 0.5] } else { [(p.x + 0.5) as f32, p.y.clamp(0.005, 0.99) as f32] }
}

/// Place in that picture of the walls of the lids: sideways, then the lower and the upper lid.
const RIM: [f32; 3] = [0.95, 0.28, 0.39];

/// The ear has the lower right corner of the picture: the left end and the top of its place, and its
/// size.
const EAR: [[f64; 2]; 2] = [[0.895, 0.205], [0.098, 0.198]];

/// The skin of the face with the soft colour a painter gives it: light in the middle, warm towards
/// the sides and round the eyes, a small shade for the nose and a light on the lower lip.
pub fn paint_skin(f: &Face) -> Image {
    let blush = tint(f.skin, [1.0, 0.74, 0.70]);
    let ink = tint(f.skin, [0.66, 0.40, 0.33]);
    let (nose, lip) = (0.01 * f.nose_y, mix(0.1345, 0.1565, f.kin) + 0.01 * f.mouth_y);
    let ear = near(f.kin);
    let at = eye(f.kin)[0];
    let spot = crate::eyes::Spot::new(f);
    Image::paint(1024, 1024, |u, y| {
        let q = [(u - EAR[0][0]) / EAR[1][0], (EAR[0][1] - y) / EAR[1][1]];
        if (-0.02..=1.02).contains(&q[0]) && (-0.02..=1.02).contains(&q[1]) {
            return tint(f.skin, ear.ear_pic.at(q[0], q[1]));
        }
        if u > 0.90 && (0.25..0.42).contains(&y) {
            return mix3(tint(f.skin, [0.97, 0.80, 0.75]), mix3(f.lash, tint(f.skin, [0.60, 0.38, 0.36]), 0.30), ramp(RIM[1].into(), RIM[2].into(), y));
        }
        let x = u - 0.5;
        let q = spot.unmoved(x.abs(), y);
        // Lids of their own leave less room for the red around the eyes of the plain heads.
        let worn = 1.0 - spot.near(x.abs(), y) * if f.ink.is_some() { 0.55 } else { mix(0.10, 0.25, f.kin) };
        let mut c = tint(f.skin, mix3(crate::kin::skin(f.kin, at[0], at[1] - 0.10), crate::kin::skin(f.kin, q[0].clamp(0.0, 0.5), q[1]), worn));
        let cheek = oval([x.abs(), y], [at[0] + 0.030, at[1] - 0.115], [0.060, 0.034], 6.0);
        c = mix3(c, blush, 0.55 * f.blush * edge(cheek, 0.100));
        if let Some(tone) = f.shadow {
            c = mix3(c, tint(mix3(tone, [1.0; 3], 0.12), mix3(f.skin, [1.0; 3], 0.4)), spot.lid(x.abs(), y));
        }
        c = mix3(c, f.lash, spot.rim(x.abs(), y));
        // The bridge of the nose: a fine upright shade, softer to one side.
        let q = [x, y - nose];
        let soft = oval(q, [0.011, 0.268], [0.0085, 0.026], 0.0);
        c = mix3(c, ink, 0.13 * f.nose.min(1.2) * edge(soft, 0.018));
        let bridge = stroke(q, &[[0.0, 0.246, 0.0006], [0.0, 0.264, 0.0017], [0.0, 0.305, 0.0002]]);
        c = mix3(c, ink, mix(0.50, 0.78, f.kin) * f.nose.min(1.2) * edge(bridge, 0.0036));
        // Light on the lower lip and a breath of shade below it.
        c = mix3(c, ink, 0.12 * edge(oval([x, y], [0.0, lip - 0.034], [0.022, 0.0035], 0.0), 0.010));
        mix3(c, [1.0; 3], 0.85 * edge(oval([x, y], [0.0, lip - 0.0175], [0.0085, 0.0028], 0.0), 0.0045))
    })
}

/// Where the skin gets an ink line: not around the eyes.
pub fn line_mask() -> Image {
    Image::paint(128, 128, |u, y| {
        let eye = oval([(u - 0.5).abs(), y], [0.180, 0.395], [0.15, 0.13], 0.0) < 0.0;
        if eye { [0.0; 3] } else { [1.0; 3] }
    })
}

/// Mouth: a soft line at rest, and when open dark red with the tongue low down.
pub fn paint_mouth(f: &Face) -> Image {
    let (ink, ends) = (tint(f.skin, [0.74, 0.46, 0.36]), tint(f.skin, [0.62, 0.30, 0.18]));
    Image::paint(96, 96, |u, w| {
        if u < 0.02 && w < 0.02 {
            return [0.985, 0.975, 0.970];
        }
        let x = 2.0 * u - 1.0;
        let mut p = [0.60, 0.21, 0.23];
        p = mix3(p, [0.93, 0.50, 0.49], edge(oval([x, w], [0.0, 0.08], [0.62, 0.42], 0.0), 0.06));
        let rim = (w.min(1.0 - w) * 9.0).min((1.0 - x.abs()) * 7.0);
        mix3(p, mix3(ink, ends, ramp(0.60, 0.90, x.abs())), 1.0 - ramp(0.45, 0.85, rim))
    })
}

/// Normals of the neck, turned up: its shadow is painted, so light from above must not draw a
/// second one with a straight edge down the throat. Enough stays sideways for the outline.
pub fn neck_normal(n: Vec3) -> Vec3 {
    v(0.55 * n.x, 0.85, 0.55 * n.z)
}
