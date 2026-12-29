//! The head: a quad mesh laid out in loops from neck to crown with real rings around the eyes,
//! and the drawn features that sit on it.
//!
//! Lengths are in head heights. The chin is at `y = 0`, the crown at `y = 1`, the face looks to
//! `+Z` and the character's left is `+X`. The numbers follow what well-made anime heads share: a
//! skull almost as deep as it is high, cheeks that turn back early, a small nose, eyes a little
//! below the middle and about as wide as the gap between them.

use crate::mesh::Far;
use crate::bend::Bend;
use crate::kin::near;
use crate::cache::made_once;
use crate::mesh::{lookup, mix, ramp, smooth, spline, v, Mesh};
use crate::paint::{edge, hex, mix3, oval, stroke, tint, Image, Rgb};
use sculta_core::math::Vec3;
use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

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
pub(crate) const JAW: f64 = 4.0;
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
    /// The lower lid pushed up, 1 almost to the middle of the eye.
    pub squint: f64,
    /// 0 lids and brows of both sides move, 1 only the left ones, -1 only the right ones.
    pub only: f64,
    /// Everything of the mouth but opening it.
    pub lips: Lips,
    /// The chin and what hangs on it: to the character's left, up, and forwards.
    pub jaw: [f64; 3],
    /// Left and right cheek raised, and side of the nose drawn up.
    pub cheek: [f64; 2],
    pub sneer: [f64; 2],
}

/// What lips do besides opening, in head heights; pairs are the character's left and right side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lips {
    /// Corners outwards and up.
    pub out: [f64; 2],
    pub up: [f64; 2],
    /// The edge of the upper lip drawn up, that of the lower one down.
    pub upper: [f64; 2],
    pub lower: [f64; 2],
    /// All of the mouth to the character's left, forwards and up, and how much narrower it gets.
    pub aside: f64,
    pub forward: f64,
    pub rise: f64,
    pub narrow: f64,
    /// Upper and lower lip rolled in, 1 out of sight.
    pub rolled: [f64; 2],
    /// Teeth over all of the opening.
    pub teeth: f64,
    /// 1 the tongue is out.
    pub tongue: f64,
}

impl Lips {
    pub const STILL: Self = Self { out: [0.0; 2], up: [0.0; 2], upper: [0.0; 2], lower: [0.0; 2], aside: 0.0, forward: 0.0, rise: 0.0, narrow: 0.0, rolled: [0.0; 2], teeth: 0.0, tongue: 0.0 };
}

impl Expression {
    /// What the eye of one side does.
    fn of_eye(&self, side: f64) -> Self {
        if self.only * side < 0.0 {
            return Self { eyes: Self::CALM.eyes, joy: 0.0, squint: 0.0, brow: 0.0, brow_slant: 0.0, ..*self };
        }
        // A wink closes one eye as far as it goes, and leaves the other as much at rest.
        let w = self.wink.abs();
        let e = if self.wink * side < 0.0 {
            Self { eyes: mix(self.eyes, Self::CALM.eyes, w), joy: self.joy * (1.0 - w), ..*self }
        } else if w > 0.0 {
            Self { eyes: self.eyes.min(Self::CALM.eyes * (1.0 - w)), ..*self }
        } else {
            *self
        };
        Self { eyes: e.open(), ..e }
    }

    /// How far the eyes are open: those that smile close as they do, unless they are closer already.
    pub(crate) fn open(&self) -> f64 {
        self.eyes.min(self.eyes.max(1.0) * (1.0 - self.joy))
    }

    pub const CALM: Self = Self { eyes: 1.0, joy: 0.0, mouth: 0.0, round: 0.0, smile: 0.75, brow: 0.0, brow_slant: 0.0, wink: 0.0, wave: 0.0, iris: 1.0, puff: 0.0, squint: 0.0, only: 0.0, lips: Lips::STILL, jaw: [0.0; 3], cheek: [0.0; 2], sneer: [0.0; 2] };
}

/// Every feature on its own: sizes are 1 for the usual one, shifts are 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub skin: Rgb,
    /// 0 the head of a woman, 1 that of a man; between them something of both.
    pub kin: f64,
    /// Which of the [`crate::looks::LOOKS`] it has, and how much of it.
    pub look: usize,
    pub much: f64,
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
    /// How far the tip of the chin alone is rounded off, 0 as the face was drawn to 1 blunt.
    pub tip: f64,
    pub ears: f64,
    /// Ears drawn out to a point, 0 not at all.
    pub elf: f64,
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
    /// Painted lips and how full they are; without a colour a mouth is only a line.
    pub lips: Option<Rgb>,
    pub full: f64,
    /// Colour in the cheeks, 0 to 1.
    pub blush: f64,
    /// Fine upright strokes drawn over the blush.
    pub hatch: f64,
    /// Where eyes and brows rest: single measures go only so far from there.
    pub home: crate::bend::Home,
}

impl Default for Face {
    fn default() -> Self {
        Self {
            skin: hex(0xfdeadb),
            kin: 0.0,
            look: 0,
            much: 1.0,
            width: 1.0,
            depth: 1.0,
            crown: 1.0,
            cheeks: 1.0,
            jaw: 1.0,
            chin: 1.0,
            point: 0.5,
            tip: 0.5,
            ears: 1.0,
            elf: 0.0,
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
            lips: None,
            full: 1.0,
            blush: 0.35,
            hatch: 0.0,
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
    /// The front of the face worked out before, for whoever asks for many places of it.
    pub(crate) relief: Option<&'a Relief>,
}

/// Depths of the front of a plain face on a fine net: what [`Head::on_face`] finds, looked up.
pub(crate) struct Relief(Vec<f64>);

impl Relief {
    const STEP: f64 = 0.0075;
    const WIDE: usize = 50;
    const HIGH: usize = 108;
    const LOW: f64 = -0.03;

    pub(crate) fn new(face: &Face) -> Self {
        let h = Head::plain(face);
        Self((0..=Self::HIGH).flat_map(|j| (0..=Self::WIDE).map(move |i| (i, j))).map(|(i, j)| h.on_face(i as f64 * Self::STEP, Self::LOW + j as f64 * Self::STEP).z).collect())
    }

    fn at(&self, x: f64, y: f64) -> f64 {
        let (u, w) = ((x.abs() / Self::STEP).min(Self::WIDE as f64 - 1e-6), ((y - Self::LOW) / Self::STEP).clamp(0.0, Self::HIGH as f64 - 1e-6));
        let (i, j, f, g) = (u as usize, w as usize, u.fract(), w.fract());
        let row = |j: usize| { let k = j * (Self::WIDE + 1) + i; mix(self.0[k], self.0[k + 1], f) };
        mix(row(j), row(j + 1), g)
    }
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

impl<'a> Head<'a> {
    /// The head on the neck it was drawn with, which is all that its pictures ask for.
    pub fn plain(face: &'a Face) -> Self {
        Self { face, neck: [NECK; 3], tuck: 0.0, relief: None }
    }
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

    /// A place on the edge of the jaw, `s` of the way from the chin to below the ear.
    pub(crate) fn edge(&self, s: f64) -> Vec3 {
        self.front(s, JAW)
    }

    /// A place of the front of the plain head on loop `r`.
    pub(crate) fn shell(&self, s: f64, r: f64) -> Vec3 {
        self.front(s, r)
    }

    /// Height of the mouth at rest on the plain face, and half its width.
    pub(crate) fn mouth_place(&self) -> (f64, f64) {
        (mix(0.1345, 0.1565, self.face.kin), mouth_half(self.face))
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
        mix(s.raised(climb), lookup(&RISE_JAW, s)[1].max(0.0), jaw)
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
        let k = (sn.raised(2.1) + cs.raised(2.1)).raised(-1.0 / 2.1);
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
        if let Some(r) = self.relief {
            return v(x, y, r.at(x, y));
        }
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
        let r = self.loop_at(x, y);
        self.front((x / self.row(r)[4]).clamp(-0.9999, 0.9999), r)
    }

    /// The loop that passes the height `y` at `x`, found by halving 22 times. The first halves are the same
    /// for all places, so their loops are kept. From the eyes up heights only grow: there a guess tells the
    /// other halves, and the last two are looked at to be sure.
    fn loop_at(&self, x: f64, y: f64) -> f64 {
        const FIRST: usize = 6;
        const HALVES: usize = 22;
        let high = |r: f64, l: &Loop| mix(l[0], l[1], self.rise((x.abs() / l[4]).min(1.0), r, l[7]));
        let rows = self.first_loops();
        let ([mut lo, mut hi], [mut low, mut top]) = (ENDS, [f64::NAN; 2]);
        let mut i = 0;
        for _ in 0..FIRST {
            let r = 0.5 * (lo + hi);
            let h = high(r, &rows[i]);
            if h < y { (lo, low, i) = (r, h, 2 * i + 2) } else { (hi, top, i) = (r, h, 2 * i + 1) }
        }
        let rest = |[mut lo, mut hi]: [f64; 2], below: &dyn Fn(f64) -> bool| {
            for _ in FIRST..HALVES {
                let r = 0.5 * (lo + hi);
                if below(r) { lo = r } else { hi = r }
            }
            [lo, hi]
        };
        let at = |r: f64| high(r, &self.row(r));
        if lo > 6.5 && hi < ENDS[1] && top > low {
            let (mut a, mut b) = ([lo, low], [hi, top]);
            let mut guess = lo;
            for _ in 0..4 {
                let next = (a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1])).clamp(lo, hi);
                let near = (next - guess).abs() < 5e-7;
                guess = next;
                if near || !next.is_finite() {
                    break;
                }
                let h = at(next);
                // The two nearest tell the next.
                (a, b) = if (a[1] - y).abs() < (b[1] - y).abs() { (a, [next, h]) } else { (b, [next, h]) };
                if a[1] == b[1] {
                    break;
                }
            }
            let [l, h] = rest([lo, hi], &|r| r < guess);
            if (l == lo || at(l) < y) && (h == hi || at(h) >= y) {
                return 0.5 * (l + h);
            }
        }
        let [lo, hi] = rest([lo, hi], &|r| at(r) < y);
        0.5 * (lo + hi)
    }

    /// The loops in the middle of the first halves, each followed by those of its two halves.
    fn first_loops(&self) -> Rc<[Loop; 63]> {
        type Kept = Option<([[f64; 3]; 3], Rc<[Loop; 63]>)>;
        thread_local!(static ROWS: RefCell<Kept> = const { RefCell::new(None) });
        ROWS.with(|k| {
            let mut k = k.borrow_mut();
            if let Some((_, rows)) = k.as_ref().filter(|k| k.0 == self.neck) {
                return Rc::clone(rows);
            }
            let mut rows = [[0.0; 8]; 63];
            let mut halves = vec![ENDS];
            for i in 0..63 {
                let [lo, hi] = halves[i];
                let r = 0.5 * (lo + hi);
                rows[i] = self.row(r);
                halves.extend([[lo, r], [r, hi]]);
            }
            let rows = Rc::new(rows);
            *k = Some((self.neck, Rc::clone(&rows)));
            rows
        })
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
        for m in [&mut out.skin, &mut out.neck, &mut out.white, &mut out.iris, &mut out.shine, &mut out.lash, &mut out.brow, &mut out.line, &mut out.mouth] {
            m.pos.iter_mut().for_each(|p| *p = bend.skin(*p));
        }
        self.flesh(e, [&mut out.skin, &mut out.neck, &mut out.mouth]);
        out
    }

    /// Those pieces of a finished head that an expression moves, with where their points go: the
    /// number each has in [`HeadParts`]. `calm` is this head at rest.
    pub(crate) fn moved(&self, e: &Expression, calm: &HeadParts) -> Vec<(usize, Mesh)> {
        let rest = Expression::CALM;
        let bend = Bend::new(self.face);
        let bent = |mut m: Mesh| { m.pos.iter_mut().for_each(|p| *p = bend.skin(*p)); m };
        let both = |f: &dyn Fn(f64, &Expression) -> Mesh| { let mut m = f(1.0, &e.of_eye(1.0)); m.append(&f(-1.0, &e.of_eye(-1.0))); bent(m) };
        let lids = (e.eyes, e.joy, e.squint) != (rest.eyes, rest.joy, rest.squint);
        let mut skin = if lids { bent(self.skull(e)) } else { calm.skin.clone() };
        let (mut neck, mut mouth) = (calm.neck.clone(), bent(self.mouth(e)));
        self.flesh(e, [&mut skin, &mut neck, &mut mouth]);
        let mut out = vec![(0, skin), (1, neck), (8, mouth)];
        if lids {
            out.push((5, both(&|s, e| self.lashes(s, e))));
            out.push((7, both(&|s, e| self.fold(s, e))));
        }
        if (e.brow, e.brow_slant) != (rest.brow, rest.brow_slant) {
            out.push((6, both(&|s, e| self.brow(s, e))));
        }
        out
    }

    /// Moves the skin itself, the neck that hangs on it and the mouth that lies on it.
    fn flesh(&self, e: &Expression, [skin, neck, mouth]: [&mut Mesh; 3]) {
        let still = Expression::CALM;
        if e.puff > 0.0 {
            // Air holds the cheeks out beside the mouth.
            for p in &mut skin.pos {
                let q = [(p.x.abs() - 0.150) / 0.075, (p.y - 0.150) / 0.062];
                let k = e.puff * 0.056 * (-(q[0] * q[0] + q[1] * q[1])).exp() * ramp(0.0, 0.10, p.z);
                *p += Vec3::new(0.80 * p.x.signum(), -0.10, 0.60) * k;
            }
        }
        let lip = mix(0.1345, 0.1565, self.face.kin) + 0.01 * self.face.mouth_y;
        if e.jaw != still.jaw || e.cheek != still.cheek || e.sneer != still.sneer || e.lips.forward != 0.0 {
            let hill = |d: [f64; 2]| (-(d[0] * d[0] + d[1] * d[1])).exp();
            let to = |p: Vec3| {
                // The front of the chin goes all the way, the corner of the jaw stays, and the skin
                // of the throat gives.
                let chin = ramp(lip + 0.024, lip - 0.062, p.y) * ramp(-0.26, -0.02, p.z) * ramp(-0.17, -0.015, p.y);
                let mut d = Vec3::from_array(e.jaw) * chin;
                d.z += 0.25 * e.jaw[1] * chin;
                let side = usize::from(p.x < 0.0);
                let front = ramp(-0.06, 0.03, p.z);
                let cheek = e.cheek[side] * hill([(p.x.abs() - 0.165) / 0.060, (p.y - 0.262) / 0.036]) * front;
                d += Vec3::new(0.0, 0.0080, 0.0060) * cheek;
                let sneer = e.sneer[side] * hill([(p.x.abs() - 0.030) / 0.026, (p.y - 0.248 - 0.01 * self.face.nose_y) / 0.026]) * front;
                d += Vec3::new(0.0, 0.0070, 0.0020) * sneer;
                d.z += e.lips.forward * hill([p.x / 0.062, (p.y - lip) / 0.042]) * front;
                d
            };
            for m in [skin, neck, mouth] {
                m.pos.iter_mut().for_each(|p| *p += to(*p));
            }
        }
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
        let lips = [0.110, 0.126, 0.140, 0.158];
        let nose = [0.238, 0.258, 0.276];
        let upper_y = [0.182, 0.203, 0.222];
        let high_y = [
            0.292, 0.342, 0.392,
            0.442, 0.495, 0.545, 0.600, 0.655, 0.710, 0.765, 0.815, 0.860, 0.900, 0.935, 0.962, 0.982, 0.995,
        ];
        let eye_row = self.under_eyes();
        rows.extend([0.060, 0.086].iter().chain(&lips).chain(&upper_y).chain(&nose).chain(&high_y).map(|y| {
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
        15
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
                let room = (0.5 * (p.x + q.x) - t[0]).far(0.5 * (p.y + q.y) - t[1]);
                let w = (0.45 * room).min(0.0062) / x.far(y).max(1e-9);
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
        let [at, size] = EAR;
        // It grows from where it meets the head.
        let root = v(0.335, 0.33, -0.36);
        let [low, high] = k.ear.iter().fold([f64::MAX, f64::MIN], |r, p| [r[0].min(p.y), r[1].max(p.y)]);
        let top: Vec<Vec3> = k.ear.iter().copied().filter(|p| p.y > mix(low, high, 0.84)).collect();
        let tip = top.iter().fold(Vec3::ZERO, |a, p| a + *p) / top.len().max(1) as f64;
        for (p, uv) in k.ear.iter().zip(&k.ear_uv) {
            let mut p = *p;
            if f.elf > 0.0 {
                // The higher, the narrower, and the further out, up and back.
                let h = (p.y - low) / (high - low);
                let thin = (0.80 * f.elf).min(0.88) * h.powi(3);
                p = v(mix(p.x, tip.x, thin), p.y, mix(p.z, tip.z, thin)) + v(0.185, 0.080, -0.125) * (f.elf * h.raised(2.3));
            }
            let mut q = root + (p - root) * f.ears;
            q.x -= 0.72 * self.tuck * (1.0 - f.elf.min(1.0)) * (q.x - 0.350).max(0.0);
            let uv = if uv[0] < -0.5 { [0.99, 0.5] } else { [(at[0] + size[0] * uv[0]) as f32, (at[1] - size[1] * uv[1]) as f32] };
            m.vert(q, uv);
        }
        k.ear_tris.iter().for_each(|t| m.tri(t[0], t[1], t[2]));
        m
    }

    /// The lowest place of the left ear, before a face is changed.
    pub(crate) fn lobe(&self) -> Vec3 {
        let ear = self.ear();
        // The outermost of the lowest ones.
        let low = ear.pos.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        let near: Vec<Vec3> = ear.pos.iter().copied().filter(|p| p.y < low + 0.028).collect();
        near.iter().copied().max_by(|a, b| a.x.total_cmp(&b.x)).unwrap_or(Vec3::ZERO)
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
                let y = p[1] + mix(high[0], high[1], q) * f.eye_height.raised(-0.7);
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
        mouth_half(f) * mix(1.0, mix(1.08, 0.80, f.kin), e.mouth) * (1.0 - 0.52 * e.round * e.mouth.min(1.0)) * (1.0 - e.lips.narrow)
    }

    /// Where a place of the mouth goes, `x` of the way to its corner and `y` high: the corners and
    /// the edges of the lips move each by themselves.
    fn drawn_lip(&self, e: &Expression, wide: f64, x: f64, y: f64) -> [f64; 2] {
        let (l, a) = (&e.lips, x.abs().min(1.0));
        if *l == Lips::STILL {
            return [x * wide, y];
        }
        let both = |v: [f64; 2]| mix(v[1], v[0], ramp(-0.30, 0.30, x));
        let grown = self.face.mouth.raised(0.5);
        [x * wide + x.signum() * both(l.out) * grown * a.raised(1.4) + l.aside, y + both(l.up) * (a * a - 0.10) + l.rise * (1.0 - 0.45 * a * a)]
    }

    /// Lower and upper edge of the opening between the lips, `x` of the way to the corner.
    fn lips(&self, e: &Expression, x: f64) -> [f64; 2] {
        let f = self.face;
        let (y0, open) = (mix(0.1345, 0.1565, f.kin), 0.062 * e.mouth * f.mouth.raised(0.5));
        let bow = (1.0 - x * x).max(0.0);
        let line = 0.0038 * bow.raised(0.5) + 0.0004;
        // At rest a man smiles less.
        let corner = 0.013 * e.smile * if e.smile == Expression::CALM.smile { mix(0.80, 0.25, f.kin) } else { 1.0 } * (x * x - 0.40);
        let corner = corner + 0.0052 * e.wave * (2.0 * PI * x).cos();
        let top = y0 + corner + line * 0.5 + (0.007 * bow.raised(0.45) + 0.020 * e.round * bow.sqrt()) * e.mouth;
        let low = y0 + corner - line * 0.5 - open * (1.0 - 0.25 * e.round) * bow.raised(0.55);
        if e.lips.upper == [0.0; 2] && e.lips.lower == [0.0; 2] {
            return [low, top];
        }
        // Fullest beside the middle, on the side that moves.
        let hump = bow.sqrt() * (0.60 + 0.80 * x.abs());
        let both = |v: [f64; 2]| mix(v[1], v[0], ramp(-0.30, 0.30, x));
        [low - both(e.lips.lower) * hump, top + both(e.lips.upper) * hump]
    }

    /// The mouth is drawn: a fine line that opens into a dark shape with a tongue.
    fn mouth(&self, e: &Expression) -> Mesh {
        const N: usize = 16;
        let wide = self.mouth_wide(e);
        let mut rows: Vec<Vec<[f64; 2]>> = Vec::new();
        let lip = |x: f64| self.lips(e, x);
        let steps = 4;
        for j in 0..=steps {
            let g = f64::from(j) / f64::from(steps);
            rows.push(
                (0..=N)
                    .map(|i| {
                        let x = mix(-1.0, 1.0, i as f64 / N as f64);
                        let [low, top] = lip(x);
                        self.drawn_lip(e, wide, x, mix(low, top, g))
                    })
                    .collect(),
            );
        }
        let mut m = self.patch(&rows, |_, _| 0.0056, 1.0);
        // The upper teeth show when it is open, a band that follows the lip.
        let bite = e.lips.teeth;
        let row = |g: f64, shown: f64| -> Vec<[f64; 2]> {
            (0..=N)
                .map(|i| {
                    let x = mix(-0.80, 0.80, i as f64 / N as f64) * mix(1.0, 1.10, bite);
                    let [low, top] = lip(x);
                    self.drawn_lip(e, wide, x, mix(top, low, g * shown) - 0.002 * g * (1.0 - bite))
                })
                .collect()
        };
        let open = mix(e.mouth.min(1.0) * ramp(0.25, 0.6, e.mouth), 1.0, bite);
        // Behind the line of the lips while they are shut.
        let mut band = self.patch(&[row(mix(0.30, 0.47, bite), open), row(0.10, open)], |_, _| mix(-0.004, 0.0066, ramp(0.10, 0.30, e.mouth)) + 0.0008 * bite, 1.0);
        // The lower ones only in a grin.
        band.append(&self.patch(&[row(0.90, 1.0), row(mix(0.80, 0.53, bite), 1.0)], |_, _| mix(-0.012, 0.0074, bite.min(1.0)), 1.0));
        band.uv.iter_mut().for_each(|u| *u = [0.004, 0.004]);
        if self.face.lips.is_some() {
            // The picture has a strip for each lip under and over that of the opening.
            m.uv.iter_mut().for_each(|u| u[1] = LIP[1] as f32 + (LIP[2] - LIP[1]) as f32 * u[1]);
            for upper in [false, true] {
                let mut strip = self.painted_lip(e, wide, upper);
                strip.uv.iter_mut().for_each(|u| u[1] = if upper { mix(LIP[3], 1.0, u[1].into()) } else { LIP[0] * f64::from(u[1]) } as f32);
                m.append(&strip);
            }
        }
        m.append(&band);
        m.append(&self.tongue(e));
        m
    }

    /// The tongue, behind the lips until it comes out over the lower one, with a line round it.
    fn tongue(&self, e: &Expression) -> Mesh {
        let y0 = mix(0.1345, 0.1565, self.face.kin);
        let out = e.lips.tongue;
        let mut m = Mesh::default();
        // The colour of the line and that of the tongue in the picture of the mouth.
        let [line, flesh] = if self.face.lips.is_some() { [LIP[1] + 0.002, LIP[1] + 0.10] } else { [0.006, 0.16] };
        for (more, lift, at) in [(0.0022, 0.0074, line), (0.0, 0.0084, flesh)] {
            let rows: Vec<Vec<[f64; 2]>> = (0..=6)
                .map(|j| {
                    let t = f64::from(j) / 6.0;
                    // Round at its end.
                    let half = (0.0175 + more) * mix(0.30, 1.0, out) * (1.0 - (t.max(0.35) - 0.35).powi(2) / 0.4225).max(0.02).sqrt();
                    let y = y0 - (0.0440 + more) * out * t - 0.002 * t;
                    (0..=6).map(|i| [half * (f64::from(i) / 3.0 - 1.0), y]).collect()
                })
                .collect();
            // Rows run down here, so the patch is turned round.
            let mut p = self.patch(&rows, |i, j| mix(-0.012, lift + 0.004 * out * (PI * i).sin() * (1.0 - j * j), out.min(1.0)), -1.0);
            p.uv.iter_mut().for_each(|u| *u = [0.5, at as f32]);
            m.append(&p);
        }
        m
    }

    /// One lip in its colour, from its outer edge to the line of the mouth or from there up.
    fn painted_lip(&self, e: &Expression, wide: f64, upper: bool) -> Mesh {
        const N: usize = 20;
        let f = self.face;
        // Drawn out over an open mouth they are thinner.
        let full = f.full * mix(1.0, 1.15, f.kin) * (1.0 - 0.20 * e.mouth.min(1.0) * (1.0 - e.round)) * (1.0 - 0.75 * e.lips.rolled[usize::from(!upper)]);
        let hill = |x: f64, w: f64| (-(x / w).powi(2)).exp();
        let rows: Vec<Vec<[f64; 2]>> = (0..=3)
            .map(|j| {
                let g = f64::from(j) / 3.0;
                (0..=N)
                    .map(|i| {
                        // Closer together towards the corners.
                        let x = -(PI * i as f64 / N as f64).cos();
                        let [low, top] = self.lips(e, x);
                        let bow = (1.0 - x * x).max(0.0);
                        let y = if upper {
                            // Two gentle peaks and the dip between them.
                            top - 0.0006 + g * 0.0112 * full * bow.raised(0.85) * (1.0 - 0.24 * hill(x, 0.15) + 0.10 * hill(x.abs() - 0.28, 0.16))
                        } else {
                            low + 0.0006 - (1.0 - g) * 0.0152 * full * bow.raised(0.62)
                        };
                        self.drawn_lip(e, wide, x, y)
                    })
                    .collect()
            })
            .collect();
        self.patch(&rows, |_, j| 0.0046 + 0.0050 * e.round * e.mouth.min(1.0) + 0.0012 * (PI * j).sin(), 1.0)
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
        // The shade under the jaw is gone below the ear, where the skin of the head goes on.
        let front = 1.0 - ramp(0.38, 0.70, u);
        let under = ramp(0.25, 0.66, w) * front * (1.0 - ramp(0.40, 0.50, u) * ramp(0.72, 0.985, w));
        let c = mix3(mix3(skin, side, ramp(0.25, 0.75, w)), tint(skin, [0.965, 0.852, 0.805]), 0.90 * under);
        // Firm on a man, a hint on a woman.
        let from = mix(0.968, 0.950, kin);
        let line = ramp(from, from + 0.010, w) * ramp(0.19, 0.25, u) * (1.0 - ramp(0.480, 0.502, u));
        mix3(c, mix3(tint(skin, [0.66, 0.42, 0.39]), tint(skin, [0.40, 0.23, 0.24]), kin), 0.90 * line)
    })
}

/// Where the neck gets an ink line: not beside the edge of the jaw, which has its own.
pub fn neck_mask() -> Image {
    Image::paint(64, 256, |u, w| {
        // And the nape has one, from the hair down.
        [f64::from(u8::from(w < 0.60 || u < 0.235 || u > 0.62)); 3]
    })
}

fn skin_uv(p: Vec3, behind: bool) -> [f32; 2] {
    if behind { [0.99, 0.5] } else { [(p.x + 0.5) as f32, p.y.clamp(0.005, 0.99) as f32] }
}

/// Loops between which places on the face are looked for.
const ENDS: [f64; 2] = [3.6, 18.0];

/// Place in that picture of the walls of the lids: sideways, then the lower and the upper lid.
const RIM: [f32; 3] = [0.95, 0.28, 0.39];

/// The ear has the lower right corner of the picture: the left end and the top of its place, and its
/// size.
const EAR: [[f64; 2]; 2] = [[0.895, 0.205], [0.098, 0.198]];
/// The skin of the face with the soft colour a painter gives it: light in the middle, warm towards
/// the sides and round the eyes, a small shade for the nose and a light on the lower lip.
pub fn paint_skin(f: &Face) -> Image {
    Image::paint(1024, 1024, skin_colours(f))
}

/// The same picture, kept as long as nothing it shows changes. Lashes, lids and cheeks take up a small
/// part of it: when only their colours change, only that part is painted again.
pub fn skin_picture(f: &Face) -> Image {
    let of = f.in_paint();
    made_once(format!("face skin {of:?}"), || {
        let usual = Face::default();
        let rest = Face { lash: usual.lash, blush: usual.blush, shadow: usual.shadow, ..of };
        let (first, spots) = made_once(format!("face ground {rest:?}"), || {
            let spot = crate::eyes::Spot::new(f);
            let at = eye(f.kin)[0];
            let own = |i: &u32| {
                let (u, y) = ((f64::from(i % 1024) + 0.5) / 1024.0, 1.0 - (f64::from(i / 1024) + 0.5) / 1024.0);
                let x = (u - 0.5).abs();
                (u > 0.90 && (0.25..0.42).contains(&y)) || edge(cheek(at, x, y), 0.100) > 0.0 || spot.lid(x, y) > 0.0 || spot.rim(x, y) > 0.0
            };
            (paint_skin(f), std::sync::Arc::new((0..1024 * 1024).filter(own).collect::<Vec<u32>>()))
        });
        first.anew(&spots, skin_colours(f))
    })
}

/// How far a place lies outside of the red of a cheek.
fn cheek(eye: [f64; 2], x: f64, y: f64) -> f64 {
    oval([x, y], [eye[0] + 0.030, eye[1] - 0.115], [0.060, 0.034], 6.0)
}

/// The colour of every place of that picture.
fn skin_colours(f: &Face) -> impl Fn(f64, f64) -> Rgb + '_ {
    let blush = tint(f.skin, [1.0, 0.74, 0.70]);
    let ink = tint(f.skin, [0.66, 0.40, 0.33]);
    let lip = mix(0.1345, 0.1565, f.kin);
    let ear = near(f.kin);
    let [at_ear, ear_size] = EAR;
    let at = eye(f.kin)[0];
    let spot = crate::eyes::Spot::new(f);
    move |u, y| {
        let q = [(u - at_ear[0]) / ear_size[0], (at_ear[1] - y) / ear_size[1]];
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
        c = mix3(c, blush, 0.55 * f.blush * edge(cheek(at, x.abs(), y), 0.100));
        if f.hatch > 0.0 {
            // Eight strokes of uneven length on each cheek, leaning a little outwards.
            let far = (0..8)
                .map(|k| {
                    let (t, long) = (f64::from(k) - 3.5, 0.013 + 0.007 * crate::paint::hash(i64::from(k) + 5));
                    let foot = at[0] + 0.024 + 0.0125 * t;
                    let y0 = at[1] - 0.112 + 0.004 * crate::paint::hash(i64::from(k) + 40);
                    stroke([x.abs(), y], &[[foot + 0.0015, y0 + long, 0.0004], [foot, y0, 0.0013], [foot - 0.0015, y0 - long, 0.0002]])
                })
                .fold(f64::MAX, f64::min);
            c = mix3(c, tint(f.skin, [0.66, 0.36, 0.34]), 0.8 * f.hatch * edge(far, 0.0018));
        }
        if let Some(tone) = f.shadow {
            c = mix3(c, tint(mix3(tone, [1.0; 3], 0.12), mix3(f.skin, [1.0; 3], 0.4)), spot.lid(x.abs(), y));
        }
        c = mix3(c, f.lash, spot.rim(x.abs(), y));
        // The bridge of the nose: a fine upright shade, softer to one side.
        let q = [x, y];
        let soft = oval(q, [0.011, 0.268], [0.0085, 0.026], 0.0);
        c = mix3(c, ink, 0.13 * f.nose.min(1.2) * edge(soft, 0.018));
        let bridge = stroke(q, &[[0.0, 0.246, 0.0006], [0.0, 0.264, 0.0017], [0.0, 0.305, 0.0002]]);
        c = mix3(c, ink, mix(0.50, 0.78, f.kin) * f.nose.min(1.2) * edge(bridge, 0.0036));
        // Light on the lower lip and a breath of shade below it.
        c = mix3(c, ink, 0.12 * edge(oval([x, y], [0.0, lip - 0.034], [0.022, 0.0035], 0.0), 0.010));
        mix3(c, [1.0; 3], 0.85 * edge(oval([x, y], [0.0, lip - 0.0175], [0.0085, 0.0028], 0.0), 0.0045))
    }
}

/// Where the skin gets an ink line: not around the eyes.
pub fn line_mask() -> Image {
    Image::paint(128, 128, |u, y| [f64::from(u8::from(oval([(u - 0.5).abs(), y], [0.180, 0.395], [0.15, 0.13], 0.0) >= 0.0)); 3])
}

/// Half the width of the mouth before its own measure.
fn mouth_half(f: &Face) -> f64 {
    mix(0.046, 0.076, f.kin)
}

/// Strips of the picture of a mouth with painted lips: up to here the lower one, from here to there
/// the opening, and from the last the upper one.
const LIP: [f64; 4] = [0.18, 0.20, 0.80, 0.82];

/// Mouth: a soft line at rest, and when open dark red with the tongue low down.
pub fn paint_mouth(f: &Face) -> Image {
    let (mut ink, mut ends) = (tint(f.skin, [0.74, 0.46, 0.36]), tint(f.skin, [0.62, 0.30, 0.18]));
    if let Some(tone) = f.lips {
        (ink, ends) = (mix3(tint(tone, [0.46, 0.34, 0.36]), ink, 0.12), mix3(tint(tone, [0.50, 0.34, 0.34]), ends, 0.35));
    }
    let inside = |u: f64, w: f64| {
        let x = 2.0 * u - 1.0;
        let mut p = [0.60, 0.21, 0.23];
        p = mix3(p, [0.93, 0.50, 0.49], edge(oval([x, w], [0.0, 0.08], [0.62, 0.42], 0.0), 0.06));
        let rim = (w.min(1.0 - w) * 9.0).min((1.0 - x.abs()) * 7.0);
        mix3(p, mix3(ink, ends, ramp(0.60, 0.90, x.abs())), 1.0 - ramp(0.45, 0.85, rim))
    };
    let teeth = |u: f64, w: f64| (u < 0.02 && w < 0.02).then_some([0.985, 0.975, 0.970]);
    let Some(tone) = f.lips else {
        return Image::paint(96, 96, |u, w| teeth(u, w).unwrap_or_else(|| inside(u, w)));
    };
    let (deep, bright) = (tint(tone, [0.74, 0.62, 0.64]), mix3(tone, [1.0; 3], 0.62));
    Image::paint(160, 192, |u, w| {
        if let Some(c) = teeth(u, w) {
            return c;
        }
        let x = 2.0 * u - 1.0;
        if w > LIP[2] + 0.01 {
            // The upper lip turns away from the light.
            let q = (1.0 - w) / LIP[0];
            return mix3(mix3(tone, deep, 0.24), deep, 0.60 * ramp(0.45, 1.0, q) + 0.25 * ramp(0.70, 1.0, x.abs()));
        }
        if w < LIP[1] - 0.01 {
            let q = w / LIP[0];
            let c = mix3(tone, deep, 0.45 * ramp(0.62, 1.0, q) + 0.30 * ramp(0.22, 0.0, q) + 0.25 * ramp(0.70, 1.0, x.abs()));
            return mix3(c, bright, 0.80 * edge(oval([x, q], [-0.12, 0.56], [0.20, 0.10], 0.0), 0.10).max(0.75 * edge(oval([x, q], [0.20, 0.54], [0.06, 0.08], 0.0), 0.08)));
        }
        inside(u, ((w - LIP[1]) / (LIP[2] - LIP[1])).clamp(0.0, 1.0))
    })
}

/// Normals of the neck, turned up: its shadow is painted, so light from above must not draw a
/// second one with a straight edge down the throat. Enough stays sideways for the outline.
pub fn neck_normal(n: Vec3) -> Vec3 {
    v(0.55 * n.x, 0.85, 0.55 * n.z)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The quick way to a place on the face ends in the very same loop as halving all the way.
    #[test]
    fn a_guess_leads_to_the_same_loop() {
        let (mut n, mut seed) = (0, 1);
        for kin in [0.0, 0.4, 1.0] {
            for wide in [0.0, 0.03] {
                let f = Face { kin, ..Face::default() };
                let h = Head { neck: NECK_AT.map(|_| [NECK[0] + wide, NECK[1] + wide, NECK[2] - wide]), ..Head::plain(&f) };
                for _ in 0..40_000 {
                    seed += 2;
                    let (x, y) = (0.80 * (crate::paint::hash(seed) - 0.5), -0.10 + 1.05 * crate::paint::hash(seed + 1));
                    let (mut lo, mut hi) = (3.6, 18.0);
                    for _ in 0..22 {
                        let r = 0.5 * (lo + hi);
                        let l = h.row(r);
                        if mix(l[0], l[1], h.rise((x.abs() / l[4]).min(1.0), r, l[7])) < y { lo = r } else { hi = r }
                    }
                    let plain: f64 = 0.5 * (lo + hi);
                    assert_eq!(h.loop_at(x, y).to_bits(), plain.to_bits(), "at {x} {y}, kin {kin}");
                    n += 1;
                }
            }
        }
        assert_eq!(n, 240_000);
    }
}
