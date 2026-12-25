//! The head: a quad mesh laid out in loops from neck to crown with real rings around the eyes,
//! and the drawn features that sit on it.
//!
//! Lengths are in head heights. The chin is at `y = 0`, the crown at `y = 1`, the face looks to
//! `+Z` and the character's left is `+X`. The numbers follow what well-made anime heads share: a
//! skull almost as deep as it is high, cheeks that turn back early, a small nose, eyes a little
//! below the middle and about as wide as the gap between them.

use crate::bend::Bend;
use crate::kin::near;
use crate::mesh::{lookup, mix, ramp, smooth, spline, v, Mesh};
use crate::paint::{edge, hex, mix3, oval, stroke, tint, Image, Rgb};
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
    /// 0 both eyes do it, 1 only the left one, -1 only the right one.
    pub wink: f64,
    /// A mouth that trembles: 1 bends its line into waves.
    pub wave: f64,
    /// Size of the iris: it shrinks in a fright.
    pub iris: f64,
    /// Air in the cheeks, 1 full.
    pub puff: f64,
}

impl Expression {
    /// What the eye of one side does.
    fn of_eye(&self, side: f64) -> Self {
        if self.wink * side < 0.0 { Self { eyes: Self::CALM.eyes, joy: 0.0, ..*self } } else { *self }
    }

    pub const CALM: Self = Self { eyes: 1.0, joy: 0.0, mouth: 0.0, round: 0.0, smile: 0.75, brow: 0.0, brow_slant: 0.0, wink: 0.0, wave: 0.0, iris: 1.0, puff: 0.0 };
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
    /// 0 the soft face, 1 the sleek one: a straight jaw that runs to a small chin far behind the
    /// brow, and a short nose high up.
    pub sleek: f64,
    /// How far the chin of a sleek face comes forward, 0 set back to 1 as far as in life.
    pub forward: f64,
    /// How far the upper jaw of a sleek face comes forward, and the whole jaw with it: 1 as usual,
    /// 0 leaves both back, where `forward` moves the chin alone.
    pub maxilla: f64,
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
    /// Where eyes and brows rest: single measures go only so far from there.
    pub home: crate::bend::Home,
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
            sleek: 0.0,
            forward: 0.0,
            maxilla: 1.0,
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
            home: Default::default(),
        }
        .at_home()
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
        let mut l = spline(&LOOPS, r);
        let y = l[0];
        // The neck of a strong man is wider than that of a girl.
        let neck = 1.0 - ramp(1.6, 4.6, r);
        for (k, i) in [4, 3, 5].into_iter().enumerate() {
            let at = |j: usize| [NECK_AT[j], self.neck[j][k]];
            l[i] += (lookup(&[at(0), at(1), at(2)], y)[1] - NECK[k]) * neck;
        }
        l
    }

    /// Point on the front of loop `r`, `s` of the way from the middle (0) to the side (1).
    fn front(&self, s: f64, r: f64) -> Vec3 {
        let [yf, ys, _, zf, w, _, zw, climb] = self.row(r);
        let (x, y) = (w * s, mix(yf, ys, self.rise(s.abs(), r, climb)));
        let fall = mix(lookup(&FALL_JAW, s.abs())[1], lookup(&FALL, s.abs())[1], ramp(JAW, 8.0, r) + 1.0 - ramp(2.0, 3.4, r));
        let col = FRONT.windows(2).position(|k| s.abs() <= k[1]).map_or(17.0, |i| i as f64 + (s.abs() - FRONT[i]) / (FRONT[i + 1] - FRONT[i]));
        v(x, y, zf - (zf - zw) * fall + self.relief(x, y)) + self.fit(col, r, s)
    }

    /// The outline of the lower face of the plain head from the front, from the chin along the jaw
    /// and up the cheek.
    pub(crate) fn outline(&self) -> Vec<Vec3> {
        let jaw = (0..=14).map(|i| self.front(f64::from(i) / 14.0, JAW));
        jaw.chain([4.6, 5.3, 6.1, 7.0, 8.0].map(|r| self.front(1.0, r))).collect()
    }

    /// The way from the plain surface to that of the finished heads it follows.
    fn fit(&self, col: f64, r: f64, side: f64) -> Vec3 {
        let d = crate::kin::fit(self.face.kin, col, r);
        v(d.x * if side < 0.0 { -1.0 } else { 1.0 }, d.y, d.z)
    }

    /// How high loop `r` has climbed `s` of the way to the side.
    fn rise(&self, s: f64, r: f64, climb: f64) -> f64 {
        let jaw = ramp(2.6, 3.6, r) * (1.0 - ramp(4.4, 6.5, r));
        mix(s.powf(climb), lookup(&RISE_JAW, s)[1].max(0.0), jaw)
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
        let [_, out, wide] = lookup(&RELIEF, y);
        // Cheek and brow stand out, the eye lies between them: that gives the far side of the face
        // its line when the head is turned.
        let swell = |at: f64, high: f64, w: f64, h: f64| (-((x.abs() - at) / w).powi(2) - ((y - high) / h).powi(2)).exp();
        let bones = 0.016 * swell(0.170, 0.165, 0.080, 0.088) + 0.013 * swell(0.165, 0.505, 0.085, 0.052);
        out * (-(x / wide).powi(2)).exp() + bones
    }

    /// The face straight behind the front-view position `(x, y)`.
    pub fn on_face(&self, x: f64, y: f64) -> Vec3 {
        // The surface also moves a little sideways: look once, then again as far beside the place.
        let p = self.above(x, y);
        let q = self.above(2.0 * x - p.x, 2.0 * y - p.y);
        v(x, y, q.z)
    }

    /// The same for a lash: past the edge of the face it stands out straight beside the temple
    /// instead of running back along it.
    pub(crate) fn beside(&self, x: f64, y: f64) -> Vec3 {
        const EDGE: f64 = 0.292;
        if x.abs() <= EDGE {
            return self.on_face(x, y);
        }
        let (a, b) = (self.on_face((EDGE - 0.03) * x.signum(), y), self.on_face(EDGE * x.signum(), y));
        v(x, y, b.z + (b.z - a.z) / 0.03 * (x.abs() - EDGE))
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
        let [at, _] = eye(self.face.kin);
        [side * (at[0] + p[0]), at[1] + p[1]]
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
            let e = &e.of_eye(side);
            lash.append(&self.lashes(side, e));
            line.append(&self.fold(side, e));
            brow.append(&self.brow(side, e));
        }
        let mut out = HeadParts { skin: self.skull(e), neck: self.under(), white, iris, shine, lash, brow, line, mouth: self.mouth(e) };
        // Built as the finished head it comes from; now its own form, with all that lies on it.
        let bend = Bend::new(self.face);
        let mouth_lift: Vec<f64> = if self.face.sleek > 0.0 { out.mouth.pos.iter().map(|p| p.z - self.on_face(p.x, p.y).z).collect() } else { Vec::new() };
        for m in [&mut out.skin, &mut out.neck, &mut out.white, &mut out.iris, &mut out.shine, &mut out.lash, &mut out.brow, &mut out.line, &mut out.mouth] {
            m.pos.iter_mut().for_each(|p| *p = bend.skin(*p));
        }
        if e.puff > 0.0 {
            // Air holds the cheeks out beside the mouth.
            for p in &mut out.skin.pos {
                let q = [(p.x.abs() - 0.150) / 0.075, (p.y - 0.150) / 0.062];
                let k = e.puff * 0.056 * (-(q[0] * q[0] + q[1] * q[1])).exp() * ramp(0.0, 0.10, p.z);
                *p += Vec3::new(0.80 * p.x.signum(), -0.10, 0.60) * k;
            }
        }
        if self.face.sleek > 0.0 {
            // Lips and nose keep their form, all round them runs in even curves.
            let lift = 0.022 * self.face.kin;
            // A longer or more pointed chin was asked for by itself: then it keeps that form.
            let own = ramp(0.0, 0.06, (self.face.chin - 1.03).abs().max(0.15 * (self.face.point - 0.35).abs()) - 0.03);
            let s = self.face.sleek * (1.0 - own);
            let chin = [s * (1.0 - self.face.kin), s * self.face.kin];
            let free = |p: Vec3| {
                let x = p.x.abs();
                let lips = ramp(0.094, 0.104, p.y - 0.5 * lift) * ramp(0.095, 0.060, x);
                let nose = ramp(0.185, 0.205, p.y) * ramp(0.080, 0.050, x);
                (1.0 - lips) * (1.0 - nose) * ramp(0.292, 0.255, p.y)
            };
            let skin_at = crate::fair::lower_face(&mut out.skin, &mut out.neck, Self::columns().len(), self.under_eyes(), chin, bend.advance(), self.face.maxilla, free, self.follow(e));
            // What is drawn of the mouth lies on the skin as it is now.
            for (p, high) in out.mouth.pos.iter_mut().zip(&mouth_lift) {
                if let Some(z) = skin_at(p.x, p.y) {
                    p.z = z + high;
                }
            }
        }
        out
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
        // Lips that stand out need more rows than a flat mouth.
        let lips: &[f64] = if self.face.sleek > 0.0 { &[0.102, 0.112, 0.120, 0.1262, 0.1318, 0.1375, 0.146, 0.154, 0.163, 0.172] } else { &[0.110, 0.126, 0.140, 0.158] };
        let lift = if self.face.sleek > 0.0 { 0.022 * self.face.kin } else { 0.0 };
        // The tip of the nose and its bridge are drawn in curves too.
        let nose: &[f64] = if self.face.sleek > 0.0 { &[0.234, 0.246, 0.252, 0.258, 0.267, 0.276, 0.284] } else { &[0.238, 0.258, 0.276] };
        // One row lies in the crease, right under the line of the mouth.
        let crease = if self.face.sleek > 0.0 { 0.0020 * self.face.kin } else { 0.0 };
        let upper_y = [0.182 + 0.75 * lift, 0.203, 0.222];
        let high_y = [
            0.292, 0.342, 0.392,
            0.442, 0.495, 0.545, 0.600, 0.655, 0.710, 0.765, 0.815, 0.860, 0.900, 0.935, 0.962, 0.982, 0.995,
        ];
        let eye_row = self.under_eyes();
        rows.extend([0.060, 0.086 + 0.5 * lift].iter().chain(&lips.iter().map(|y| y + lift + crease * (-((y - 0.1318) / 0.010).powi(2)).exp()).collect::<Vec<_>>()).chain(&upper_y).chain(nose).chain(&high_y).map(|y| {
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
        let crown = m.vert(v(0.0, 1.0, -0.313), [0.99, 0.99]);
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
            self.eye_rings(&mut m, &rim, side, &e.of_eye(side));
        }
        for side in [1.0, -1.0] {
            let ear = self.ear();
            m.append(&if side > 0.0 { ear } else { ear.mirrored() });
        }
        m
    }

    /// Row of the skull in which the opening for the eyes begins.
    fn under_eyes(&self) -> usize {
        if self.face.sleek > 0.0 { 25 } else { 15 }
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
        let [at, size] = ear_place(f);
        // It grows from where it meets the head.
        let root = v(0.335, 0.33, -0.36);
        for (p, uv) in k.ear.iter().zip(&k.ear_uv) {
            let mut q = root + (*p - root) * f.ears;
            q.x -= 0.72 * self.tuck * (q.x - 0.350).max(0.0);
            let uv = if uv[0] < -0.5 { [0.99, 0.5] } else { [(at[0] + size[0] * uv[0]) as f32, (at[1] - size[1] * uv[1]) as f32] };
            m.vert(q, uv);
        }
        k.ear_tris.iter().for_each(|t| m.tri(t[0], t[1], t[2]));
        if drawn_ear(f) {
            crate::fair::rounded(&mut m, 1.030);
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

    /// Half the width of the mouth in an expression.
    fn mouth_wide(&self, e: &Expression) -> f64 {
        let f = self.face;
        mouth_half(f) * mix(1.0, mix(1.08, 0.80, f.kin), e.mouth) * (1.0 - 0.52 * e.round * e.mouth.min(1.0))
    }

    /// Lower and upper edge of the opening between the lips, `x` of the way to the corner.
    fn lips(&self, e: &Expression, x: f64) -> [f64; 2] {
        let f = self.face;
        let (y0, open) = (mix(0.1345, 0.1565, f.kin), 0.062 * e.mouth * f.mouth.powf(0.5) * mix(1.0, mix(1.10, 1.0, f.kin), f.sleek));
        let bow = (1.0 - x * x).max(0.0);
        let line = mix(0.0038, 0.0012, f.sleek) * bow.powf(mix(0.5, 0.8, f.sleek)) + 0.0004;
        // At rest a man smiles less.
        let corner = if f.sleek > 0.0 { mix(0.013 * e.smile * if e.smile == Expression::CALM.smile { mix(0.80, 0.25, f.kin) } else { 1.0 } * (x * x - 0.40), mouth_line(x, e.smile, f.kin), f.sleek) } else { 0.013 * e.smile * if e.smile == Expression::CALM.smile { mix(0.80, 0.25, f.kin) } else { 1.0 } * (x * x - 0.40) };
        let corner = corner + 0.0052 * e.wave * (2.0 * PI * x).cos();
        let top = y0 + corner + line * 0.5 + (0.007 * bow.powf(0.45) + 0.020 * e.round * bow.sqrt()) * e.mouth;
        [y0 + corner - line * 0.5 - open * (1.0 - 0.25 * e.round) * bow.powf(mix(0.55, 0.47, f.sleek)), top]
    }

    /// Where the skin round the mouth goes in an expression, sideways and up: the lips stay beside
    /// the opening, and what lies between them and the nose and the chin gives way.
    fn follow<'a>(&'a self, e: &'a Expression) -> impl Fn(f64, f64) -> [f64; 2] + 'a {
        let (wide, now) = (self.mouth_wide(&Expression::CALM), self.mouth_wide(e));
        let calm = *e == Expression::CALM;
        move |x, y| {
            let t = x.abs() / wide;
            let side = ramp(1.9, 1.0, t);
            if calm || side == 0.0 {
                return [0.0; 2];
            }
            let t = t.min(1.0);
            let ([low, top], [low_to, top_to]) = (self.lips(&Expression::CALM, t), self.lips(e, t));
            let mid = 0.5 * (low + top);
            let (fall, up) = if y >= mid {
                (ramp(0.046, 0.018, y - mid), top_to - top)
            } else {
                // All the way to the chin, evenly, or a wide open mouth would fold the skin.
                // A lip that stretches gets thinner.
                let far = mid - y;
                (if far < 0.022 { 1.0 - 0.10 * far / 0.022 } else { 0.90 * (1.0 - (far - 0.022) / (mid - 0.044)).clamp(0.0, 1.0) }, low_to - low)
            };
            [(now / wide - 1.0) * x * side * fall, up * side * fall]
        }
    }

    /// The mouth is drawn: a fine line that opens into a dark shape with a tongue.
    fn mouth(&self, e: &Expression) -> Mesh {
        const N: usize = 16;
        let f = self.face;
        let wide = self.mouth_wide(e);
        let mut rows: Vec<Vec<[f64; 2]>> = Vec::new();
        let lip = |x: f64| self.lips(e, x);
        let steps = if f.sleek > 0.0 { 10 } else { 4 };
        for j in 0..=steps {
            let g = f64::from(j) / f64::from(steps);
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
        // Open, it stands off a little more: the skin behind it is stretched.
        let more = 0.0045 * f.sleek * e.mouth.min(1.0);
        let lift = mix(0.0056, 0.0040, f.sleek) + more;
        let mut m = self.patch(&rows, |_, _| lift, 1.0);
        // The upper teeth show when it is open, a band that follows the lip.
        // Over lips with a form it takes more rows to follow them.
        let down: &[f64] = if f.sleek > 0.0 { &[0.30, 0.25, 0.20, 0.15, 0.10] } else { &[0.30, 0.10] };
        let teeth: Vec<Vec<[f64; 2]>> = down
            .iter()
            .map(|g| (0..=N).map(|i| { let x = mix(-0.80, 0.80, i as f64 / N as f64); let [low, top] = lip(x); [x * wide, mix(top, low, g * e.mouth.min(1.0) * ramp(0.25, 0.6, e.mouth)) - 0.002 * g] }).collect())
            .collect();
        // Behind the line of the lips while they are shut.
        let mut band = self.patch(&teeth, |_, _| mix(-0.004, if f.sleek > 0.0 { 0.0086 + more } else { 0.0066 }, ramp(0.10, 0.30, e.mouth)), 1.0);
        band.uv.iter_mut().for_each(|u| *u = [0.004, 0.004]);
        m.append(&band);
        if f.sleek > 0.0 {
            // The line between the lips lies over the shut mouth and stays with the upper one.
            let seam: Vec<Vec<[f64; 2]>> = [1.0, 0.5, 0.0]
                .iter()
                .map(|g| (0..=2 * N).map(|i| { let x = mix(-1.0, 1.0, i as f64 / (2 * N) as f64); let bow = (1.0 - x * x).max(0.0); [x * wide, lip(x)[1] + 0.0002 - g * (0.0011 * bow.powf(0.8) + 0.0009)] }).collect())
                .collect();
            let mut seam = self.patch(&seam, |_, _| 0.0050, 1.0);
            seam.uv.iter_mut().for_each(|u| *u = [0.996, 0.996]);
            m.append(&seam);
        }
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
/// `sleek` draws the edge of the jaw as firm as the outline, all the way from the ear to the chin.
pub fn paint_neck(skin: Rgb, kin: f64, sleek: f64) -> Image {
    // Beside the jaw it has the tone of the sides of the head, below that of the body.
    let side = tint(skin, crate::kin::skin(kin, 0.49, 0.5));
    Image::paint(512, 512, |u, w| {
        let (u, w) = ((u - 0.01) / 0.98, (w - 0.01) / 0.98);
        // The shade under the jaw is gone below the ear, where the skin of the head goes on.
        let front = 1.0 - ramp(0.38, 0.70, u);
        let under = ramp(0.25, 0.66, w) * front * (1.0 - ramp(0.40, 0.50, u) * ramp(0.72, 0.985, w));
        let c = mix3(mix3(skin, side, ramp(0.25, 0.75, w)), tint(skin, mix3([0.965, 0.852, 0.805], [0.945, 0.800, 0.750], sleek)), 0.90 * under);
        // Firm on a man, a hint on a woman.
        let kin = kin.max(sleek);
        let from = mix(0.968, 0.950, kin);
        let line = ramp(from, from + 0.010, w) * ramp(mix(0.19, 0.09, sleek), mix(0.25, 0.15, sleek), u) * (1.0 - ramp(0.480, 0.502, u));
        mix3(c, mix3(tint(skin, [0.66, 0.42, 0.39]), tint(skin, [0.40, 0.23, 0.24]), kin), 0.90 * line)
    })
}

/// Where the neck gets an ink line: not beside the edge of the jaw, which has its own.
/// Under a sleek face the ink runs along the edge where the strip beside it is turned away, and the
/// drawn line lies on that strip where it is seen: together they never break and never double.
pub fn neck_mask(sleek: bool) -> Image {
    Image::paint(64, 256, |u, w| {
        // Under the chin the lowest line lies behind the edge and comes up to it further out.
        let beside = if sleek { u < 0.48 && w > mix(0.50, 0.957, ramp(0.050, 0.135, u)) } else { u < 0.235 };
        // And the nape has one, from the hair down.
        [f64::from(u8::from(w < 0.60 || beside || u > 0.62)); 3]
    })
}

fn skin_uv(p: Vec3, behind: bool) -> [f32; 2] {
    if behind { [0.99, 0.5] } else { [(p.x + 0.5) as f32, p.y.clamp(0.005, 0.99) as f32] }
}

/// Place in that picture of the walls of the lids: sideways, then the lower and the upper lid.
const RIM: [f32; 3] = [0.95, 0.28, 0.39];

/// The ear has the lower right corner of the picture: the left end and the top of its place, and its
/// size.
const EAR: [[f64; 2]; 2] = [[0.895, 0.205], [0.098, 0.198]];
/// The same for an ear that is drawn: twice as wide, for clean lines.
const EAR_DRAWN: [[f64; 2]; 2] = [[0.791, 0.205], [0.202, 0.198]];

/// Whether the ears are round and drawn with lines, as a sleek face has them. Pictures are kept for
/// quarters of [`Face::sleek`], see [`Face::in_paint`].
fn drawn_ear(f: &Face) -> bool {
    (4.0 * f.sleek).round() > 0.0
}

fn ear_place(f: &Face) -> [[f64; 2]; 2] {
    if drawn_ear(f) { EAR_DRAWN } else { EAR }
}

/// An ear with clean lines: the rolled rim, the fold inside it, the bump in front and the hollow.
/// `up` runs from the lobe to the top, `back` from the face to the rim.
fn ear_drawing(f: &Face) -> impl Fn(f64, f64) -> Rgb + '_ {
    let [furrow, fold, rim, rolled, inner, bump] = [
        crate::paint::Curve::new(&[[0.044, 0.176, 0.004], [0.054, 0.226, 0.010], [0.086, 0.249, 0.011], [0.120, 0.226, 0.010], [0.137, 0.180, 0.008], [0.132, 0.132, 0.004], [0.112, 0.088, 0.001]]),
        crate::paint::Curve::new(&[[0.092, 0.205, 0.003], [0.112, 0.172, 0.006], [0.106, 0.118, 0.006], [0.084, 0.070, 0.002]]),
        crate::paint::Curve::new(&[[0.066, 0.268, 0.002], [0.106, 0.266, 0.004], [0.144, 0.226, 0.005], [0.157, 0.170, 0.004], [0.146, 0.120, 0.001]]),
        crate::paint::Curve::new(&[[0.060, 0.146, 0.0002], [0.037, 0.170, 0.0013], [0.046, 0.226, 0.0017], [0.086, 0.258, 0.0017], [0.126, 0.234, 0.0017], [0.145, 0.182, 0.0014], [0.137, 0.132, 0.0002]]),
        crate::paint::Curve::new(&[[0.090, 0.186, 0.0002], [0.100, 0.150, 0.0013], [0.090, 0.104, 0.0014], [0.066, 0.068, 0.0010], [0.046, 0.066, 0.0002]]),
        crate::paint::Curve::new(&[[0.036, 0.146, 0.0002], [0.046, 0.120, 0.0013], [0.038, 0.090, 0.0002]]),
    ];
    let (shade, deep, ink) = (tint(f.skin, [0.960, 0.800, 0.735]), tint(f.skin, [0.900, 0.665, 0.600]), tint(f.skin, [0.560, 0.330, 0.310]));
    let light = mix3(f.skin, [1.0; 3], 0.45);
    move |up, back| {
        // In head heights, back from the cheek and up from the lobe.
        let p = [0.027 * up + 0.150 * back, 0.295 * up - 0.034 * back];
        // From the tone of the cheek beside it to that of the ear, a little warmer.
        let high = mix(0.194, 0.246, f.kin) + p[1];
        let side = planes(tint(f.skin, crate::kin::skin(f.kin, 0.335, high)), f, 0.325, high, f.sleek * f.kin);
        let mut c = mix3(side, tint(f.skin, [0.995, 0.905, 0.865]), ramp(0.006, 0.048, p[0]));
        // The furrow inside the rim, and the hollow in the middle.
        c = mix3(c, shade, 0.85 * edge(furrow.dist(p), 0.012));
        let hollow = oval(p, [0.064, 0.116], [0.030, 0.050], -14.0);
        c = mix3(c, shade, edge(hollow, 0.012));
        c = mix3(c, deep, 0.75 * edge(oval(p, [0.054, 0.112], [0.018, 0.034], -10.0), 0.018));
        // The fold between them and the rolled rim catch the light, the lobe has a little red.
        c = mix3(c, light, 0.60 * edge(fold.dist(p), 0.012));
        c = mix3(c, light, 0.65 * edge(rim.dist(p), 0.012));
        c = mix3(c, tint(f.skin, [1.0, 0.80, 0.76]), 0.35 * edge(oval(p, [0.050, 0.032], [0.026, 0.020], 0.0), 0.040));
        // Lines, thin at their ends.
        let line = |c: &crate::paint::Curve| edge(c.dist(p), 0.0030);
        mix3(c, ink, 0.80 * line(&rolled).max(0.90 * line(&inner)).max(0.85 * line(&bump)))
    }
}

/// The skin of the face with the soft colour a painter gives it: light in the middle, warm towards
/// the sides and round the eyes, a small shade for the nose and a light on the lower lip.
pub fn paint_skin(f: &Face) -> Image {
    let blush = tint(f.skin, [1.0, 0.74, 0.70]);
    let ink = tint(f.skin, [0.66, 0.40, 0.33]);
    let lip = mix(0.1345, 0.1565, f.kin);
    let ear = near(f.kin);
    let [at_ear, ear_size] = ear_place(f);
    let drawing = ear_drawing(f);
    let at = eye(f.kin)[0];
    let spot = crate::eyes::Spot::new(f);
    Image::paint(1024, 1024, |u, y| {
        let q = [(u - at_ear[0]) / ear_size[0], (at_ear[1] - y) / ear_size[1]];
        if (-0.02..=1.02).contains(&q[0]) && (-0.02..=1.02).contains(&q[1]) {
            return if drawn_ear(f) { drawing(q[0], q[1]) } else { tint(f.skin, ear.ear_pic.at(q[0], q[1])) };
        }
        if u > 0.90 && (0.25..0.42).contains(&y) {
            return mix3(tint(f.skin, [0.97, 0.80, 0.75]), mix3(f.lash, tint(f.skin, [0.60, 0.38, 0.36]), 0.30), ramp(RIM[1].into(), RIM[2].into(), y));
        }
        let x = u - 0.5;
        let q = spot.unmoved(x.abs(), y);
        // Lids of their own leave less room for the red around the eyes of the plain heads.
        let worn = 1.0 - spot.near(x.abs(), y) * if f.ink.is_some() { 0.55 } else { mix(0.10, mix(0.25, 0.80, f.sleek), f.kin) };
        let mut c = tint(f.skin, mix3(crate::kin::skin(f.kin, at[0], at[1] - 0.10), crate::kin::skin(f.kin, q[0].clamp(0.0, 0.5), q[1]), worn));
        let cheek = oval([x.abs(), y], [at[0] + 0.030, at[1] - 0.115], [0.060, 0.034], 6.0);
        c = mix3(c, blush, 0.55 * f.blush * edge(cheek, 0.100));
        if let Some(tone) = f.shadow {
            c = mix3(c, tint(mix3(tone, [1.0; 3], 0.12), mix3(f.skin, [1.0; 3], 0.4)), spot.lid(x.abs(), y));
        }
        c = mix3(c, f.lash, spot.rim(x.abs(), y));
        // The bridge of the nose: a fine upright shade, softer to one side.
        let q = [x, y];
        if f.sleek > 0.0 {
            // On a sleek face the line alone draws it.
            let clear = tint(f.skin, crate::kin::skin(f.kin, 0.105, 0.265));
            c = mix3(c, clear, 0.70 * f.sleek * edge(oval(q, [0.0, 0.226], [0.030, 0.024], 0.0), 0.050));
        }
        let soft = oval(q, [0.011, 0.268], [0.0085, 0.026], 0.0);
        c = mix3(c, ink, mix(0.13, 0.05, f.sleek) * f.nose.min(1.2) * edge(soft, 0.018));
        let bridge = stroke(q, &[[0.0, 0.246, 0.0006], [0.0, 0.264, 0.0017], [0.0, 0.305, 0.0002]]);
        // From the front the long nose of a man shows its underside: two wings and no line above.
        let long = f.sleek * f.maxilla * f.kin;
        let wing = stroke([x.abs(), y], &[[0.0085, 0.2065, 0.0003], [0.0150, 0.2075, 0.0013], [0.0225, 0.2105, 0.0003]]);
        c = mix3(c, ink, 0.85 * long * edge(wing, 0.0024));
        c = mix3(c, ink, (1.0 - 0.75 * long) * mix(0.50, 0.78, f.kin) * f.nose.min(1.2) * edge(bridge, 0.0036));
        if f.sleek * f.kin > 0.0 {
            c = planes(c, f, x, y, f.sleek * f.kin);
        }
        if f.sleek > 0.0 {
            // Lips with a form. Both follow the line of the mouth from corner to corner; `up` and
            // `low` are the heights over and under it, in shares of what the lip is high there.
            let (s, man) = (f.sleek, f.kin);
            let half = mouth_half(f);
            let t = (x.abs() / half).min(1.2);
            let line = lip + mouth_line(x / half, crate::head::Expression::CALM.smile, man);
            // Behind the corners of a man's mouth the skin of the plain head has a strong tone.
            let clear = tint(f.skin, crate::kin::skin(man, 0.125, 0.120));
            c = mix3(c, clear, 0.80 * s * man * edge(oval([x.abs(), y], [0.078, lip - 0.002], [0.018, 0.016], 0.0), 0.022));
            // Both run out in a point, or from the side the colour would end in a blunt patch.
            let taper = |round: f64| (1.0 - t.min(1.0).powf(round)).max(0.0);
            // Two crests beside the dip under the nose, then a long fall to the corner.
            let bump = |at: f64, wide: f64| (-((t - at) / wide).powi(2)).exp() + (-((t + at) / wide).powi(2)).exp();
            let crest = mix(0.0138, 0.0118, man) + 0.0030 * bump(0.23, 0.16);
            let (over, under) = (crest * taper(1.7) * mix(1.0, 0.76, man), mix(0.0192, 0.0148, man) * taper(1.9).powf(1.05));
            let (up, low) = ((y - line) / over.max(1e-5), (line - y) / under.max(1e-5));
            let within = |k: f64, high: f64| if k < 0.0 { 0.0 } else { ramp(1.0 + 0.0022 / high.max(1e-4), 1.0 - 0.0022 / high.max(1e-4), k) } * ramp(1.02, 0.90, t);
            let rose = tint(f.skin, mix3([0.90, 0.56, 0.55], [0.90, 0.70, 0.63], man));
            let deep = tint(f.skin, mix3([0.78, 0.40, 0.40], [0.78, 0.55, 0.48], man));
            // The upper lip turns down, away from the light; the lower one catches it.
            let (a, b) = (within(up, over), within(low, under));
            let body = s * mix(1.0, 0.42, man);
            c = mix3(c, mix3(deep, rose, ramp(0.0, 0.95, up)), 0.62 * body * a);
            c = mix3(c, mix3(deep, rose, ramp(-0.10, 0.45, low)), 0.52 * body * b);
            // The hollow over the chin, and a little shade in the corners.
            c = mix3(c, ink, 0.20 * s * edge(oval(q, [0.0, line - mix(0.0258, 0.0232, man)], [0.52 * half, 0.0032], 0.0), 0.0095));
            c = mix3(c, ink, 0.16 * s * edge(oval([x.abs(), y], [0.98 * half, lip + mouth_line(1.0, crate::head::Expression::CALM.smile, man) - 0.0004], [0.0018, 0.0016], 0.0), 0.0060));
            // A broad soft light on the lower lip and a small bright one in it.
            let shine = mix(1.0, 0.16, man) * s;
            c = mix3(c, [1.0; 3], 0.34 * shine * edge(oval(q, [0.0, lip - 0.0128], [0.40 * half, 0.0032], 0.0), 0.0060));
            return mix3(c, [1.0; 3], 0.80 * shine * edge(oval(q, [-0.10 * half, lip - 0.0120], [0.18 * half, 0.0015], 0.0), 0.0024));
        }
        // Light on the lower lip and a breath of shade below it.
        c = mix3(c, ink, 0.12 * edge(oval([x, y], [0.0, lip - 0.034], [0.022, 0.0035], 0.0), 0.010));
        mix3(c, [1.0; 3], 0.85 * edge(oval([x, y], [0.0, lip - 0.0175], [0.0085, 0.0028], 0.0), 0.0045))
    })
}

/// The planes of a man's face, `much` of them from 0 to 1. Light comes from the front and above: what
/// turns to the side or down lies in a warm shade with one clear edge, what faces it gets a light.
fn planes(c: Rgb, f: &Face, x: f64, y: f64, much: f64) -> Rgb {
    let (shade, deep) = (tint(f.skin, [0.945, 0.795, 0.735]), tint(f.skin, [0.860, 0.640, 0.575]));
    let a = x.abs();
    // Behind the temples the skin has one tone, which the neck shares.
    let much = much * ramp(0.470, 0.390, a);
    let bell = |t: f64, at: f64, wide: f64| (-((t - at) / wide).powi(2)).exp();
    let mut dark = 0.0f64;
    // Under the brow beside the bridge, where the eye lies deep.
    dark = dark.max(0.80 * edge(oval([a, y], [0.057, 0.428], [0.014, 0.044], 26.0), 0.042));
    // The sides of the nose, from there down to the wings; one of them a little more.
    let side = lookup(&[[0.200, 0.026], [0.225, 0.027], [0.260, 0.021], [0.320, 0.017], [0.380, 0.021], [0.430, 0.034]], y)[1];
    let flank = ramp(side - 0.013, side - 0.006, a) * ramp(side + 0.020, side + 0.002, a) * ramp(0.198, 0.214, y) * ramp(0.440, 0.400, y);
    dark = dark.max(flank * if x > 0.0 { 0.66 } else { 0.46 });
    // Below the cheekbone, from before the ear down towards the corner of the mouth.
    let line = lookup(&[[0.100, 0.112], [0.160, 0.166], [0.220, 0.222], [0.270, 0.276], [0.300, 0.325], [0.325, 0.390], [0.350, 0.450]], a)[1];
    let below = (line - y) * 0.74;
    // It narrows to a point on the way.
    let long = mix(0.016, 0.100, ramp(0.120, 0.290, a));
    dark = dark.max(0.56 * ramp(0.0, mix(0.022, 0.110, ramp(0.262, 0.318, a)), below) * ramp(long, 0.35 * long, below) * ramp(0.120, 0.250, a));
    // The temple, and the forehead under the hair.
    dark = dark.max(0.42 * ramp(0.255, 0.320, a) * bell(y, 0.455, 0.090));
    dark = dark.max(0.42 * ramp(0.515, 0.640, y));
    // Along the jaw, and under the lower lip.
    let jaw = lookup(&[[0.0, 0.004], [0.055, 0.016], [0.081, 0.034], [0.109, 0.056], [0.138, 0.080], [0.170, 0.112], [0.202, 0.150], [0.230, 0.190], [0.270, 0.260]], a.min(0.27))[1];
    dark = dark.max(0.55 * ramp(0.050, 0.004, y - jaw) * ramp(0.030, 0.080, a) * ramp(0.284, 0.225, a));
    let mut c = mix3(c, shade, much * dark);
    // The shadow of the nose falls on the lip.
    let cast = edge(oval([x - 0.002, y], [0.0, 0.1965], [0.0215, 0.0062], 0.0), 0.0085);
    c = mix3(c, deep, 0.42 * much * cast);
    // Light down the ridge of the nose, on its tip, the cheekbones, the brow and the chin.
    let ridge = bell(x, -0.0015, 0.0062) * ramp(0.236, 0.262, y) * ramp(0.420, 0.360, y);
    let spot = edge(oval([x, y], [-0.002, 0.2345], [0.0058, 0.0062], 0.0), 0.0075);
    let bone = edge(oval([a, y], [0.222, 0.298], [0.044, 0.013], 40.0), 0.034);
    let chin = edge(oval([x, y], [0.0, 0.052], [0.030, 0.014], 0.0), 0.034);
    let light = (0.55 * ridge).max(0.75 * spot).max(0.42 * bone).max(0.34 * chin);
    mix3(c, mix3(f.skin, [1.0; 3], 0.72), much * light)
}

/// Where the skin gets an ink line: not around the eyes, and not between formed lips, where it is
/// stretched behind an open mouth.
pub fn line_mask(f: &Face) -> Image {
    let (lip, half, size) = (mix(0.1345, 0.1565, f.kin), mouth_half(f), if f.sleek > 0.0 { 512 } else { 128 });
    Image::paint(size, size, |u, y| {
        let x = u - 0.5;
        let eye = oval([x.abs(), y], [0.180, 0.395], [0.15, 0.13], 0.0) < 0.0;
        let line = lip + mouth_line(x / half, Expression::CALM.smile, f.kin);
        let between = f.sleek > 0.0 && x.abs() < 1.05 * half && (-0.0045..0.0075).contains(&(y - line));
        if eye || between { [0.0; 3] } else { [1.0; 3] }
    })
}

/// Half the width of the mouth before its own measure: a sleek face has a wider one.
fn mouth_half(f: &Face) -> f64 {
    mix(mix(0.046, 0.059, f.sleek), 0.076, f.kin)
}

/// How the line of a mouth with formed lips runs, by the share of the way to the corner: over the
/// middle of the lower lip it dips, beside that it rises a little, and the corners follow the smile.
fn mouth_line(x: f64, smile: f64, kin: f64) -> f64 {
    let t = x.abs().min(1.0);
    let own = if smile == Expression::CALM.smile { mix(0.62, 0.20, kin) } else { 1.0 };
    let bump = |at: f64, wide: f64| (-((t - at) / wide).powi(2)).exp() + (-((t + at) / wide).powi(2)).exp();
    let wave = 0.0009 * bump(0.42, 0.24) - 0.0003 * bump(0.0, 0.22);
    0.013 * smile * own * (t * t - 0.40) + wave * mix(1.0, 0.55, kin)
}

/// Mouth: a soft line at rest, and when open dark red with the tongue low down.
pub fn paint_mouth(f: &Face) -> Image {
    let (ink, ends) = (tint(f.skin, [0.74, 0.46, 0.36]), tint(f.skin, [0.62, 0.30, 0.18]));
    Image::paint(96, 96, |u, w| {
        if u > 0.98 && w > 0.98 {
            return tint(f.skin, mix3([0.56, 0.24, 0.24], [0.52, 0.29, 0.25], f.kin));
        }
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
