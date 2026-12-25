//! The head: a quad mesh in level slices with real rings around the eyes, and the drawn features
//! that sit on it.
//!
//! Lengths are in head heights. The chin is at `y = 0`, the crown at `y = 1`, the face looks to
//! `+Z` and the character's left is `+X`. Because every slice is level, the widths of the slices
//! are the outline seen from the front and their depths are the profile.

use crate::mesh::{lookup, mix, ramp, smooth, spline, v, Mesh};
use crate::paint::Rgb;
use crate::paint::hex;
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// Slices from the chin to the crown: height, half width, depth at the front, at the widest
/// spot and at the back, and how square the front and the back corner are (2 is an ellipse).
const SLICES: [[f64; 7]; 22] = [
    [0.000, 0.016, 0.050, 0.040, 0.026, 2.0, 2.0],
    [0.010, 0.050, 0.069, 0.030, -0.002, 2.0, 2.0],
    [0.030, 0.092, 0.082, 0.004, -0.045, 2.0, 2.0],
    [0.060, 0.137, 0.087, -0.042, -0.100, 2.05, 2.0],
    [0.100, 0.184, 0.087, -0.102, -0.168, 2.12, 2.0],
    [0.145, 0.229, 0.087, -0.165, -0.235, 2.22, 2.0],
    [0.190, 0.265, 0.088, -0.220, -0.300, 2.32, 2.0],
    [0.235, 0.293, 0.086, -0.262, -0.385, 2.40, 2.0],
    [0.280, 0.314, 0.081, -0.288, -0.490, 2.45, 2.05],
    [0.330, 0.331, 0.074, -0.302, -0.575, 2.46, 2.1],
    [0.385, 0.343, 0.069, -0.308, -0.640, 2.44, 2.1],
    [0.440, 0.351, 0.073, -0.310, -0.685, 2.38, 2.1],
    [0.500, 0.358, 0.086, -0.312, -0.715, 2.30, 2.1],
    [0.570, 0.363, 0.099, -0.314, -0.732, 2.22, 2.1],
    [0.650, 0.361, 0.104, -0.314, -0.730, 2.15, 2.1],
    [0.730, 0.349, 0.094, -0.314, -0.716, 2.10, 2.1],
    [0.810, 0.323, 0.062, -0.312, -0.682, 2.05, 2.05],
    [0.880, 0.279, 0.004, -0.308, -0.621, 2.0, 2.0],
    [0.935, 0.217, -0.070, -0.303, -0.538, 2.0, 2.0],
    [0.975, 0.139, -0.158, -0.300, -0.446, 2.0, 2.0],
    [0.995, 0.063, -0.236, -0.298, -0.362, 2.0, 2.0],
    [1.000, 0.004, -0.292, -0.298, -0.302, 2.0, 2.0],
];

/// How far nose and lips stand out along the middle line, and how wide.
const RELIEF: [[f64; 3]; 15] = [
    [0.082, 0.000, 0.045],
    [0.104, 0.003, 0.042],
    [0.121, 0.011, 0.040],
    [0.137, 0.004, 0.046],
    [0.153, 0.012, 0.040],
    [0.172, 0.006, 0.028],
    [0.198, 0.009, 0.027],
    [0.215, 0.023, 0.027],
    [0.231, 0.040, 0.024],
    [0.245, 0.045, 0.020],
    [0.264, 0.033, 0.016],
    [0.292, 0.016, 0.015],
    [0.330, 0.005, 0.017],
    [0.380, 0.001, 0.020],
    [0.430, 0.000, 0.020],
];

/// What the face is doing. Every field changes positions only, never the number of vertices, so
/// two faces can be blended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Expression {
    /// 1 open eyes, 0 closed: the character's left and right.
    pub eyes: [f64; 2],
    /// Closed eyes curve up instead of down.
    pub joy: f64,
    /// 0 closed mouth, 1 wide open.
    pub mouth: f64,
    /// Corners of the mouth, -1 down to 1 up.
    pub smile: f64,
    /// Width of the mouth, 1 as usual.
    pub wide: f64,
    /// The mouth as a wave: positive a cat's, negative trembling.
    pub wave: f64,
    /// One corner of the mouth higher than the other.
    pub skew: f64,
    /// Brows, -1 lowered to 1 raised, and their slant, -1 worried to 1 angry.
    pub brow: f64,
    pub brow_slant: f64,
    /// Size of the iris, smaller when startled.
    pub iris: f64,
    /// Drawn blush and tears, which wait inside the head until they are wanted.
    pub flush: f64,
    pub tears: f64,
}

impl Expression {
    pub const CALM: Self =
        Self { eyes: [1.0; 2], joy: 0.0, mouth: 0.0, smile: 0.6, wide: 1.0, wave: 0.0, skew: 0.0, brow: 0.0, brow_slant: 0.0, iris: 1.0, flush: 0.0, tears: 0.0 };

    const fn eyes(mut self, open: f64) -> Self {
        self.eyes = [open; 2];
        self
    }

    const fn mouth(mut self, open: f64, smile: f64, wide: f64) -> Self {
        (self.mouth, self.smile, self.wide) = (open, smile, wide);
        self
    }

    const fn brows(mut self, up: f64, slant: f64) -> Self {
        (self.brow, self.brow_slant) = (up, slant);
        self
    }
}

/// Faces by name. The first ones up to `blinkRight` are the presets of VRM.
pub const EXPRESSIONS: [(&str, Expression); 24] = {
    const C: Expression = Expression::CALM;
    [
        ("happy", Expression { joy: 1.0, ..C.eyes(0.0).mouth(0.72, 1.0, 1.15).brows(0.5, 0.0) }),
        ("angry", C.eyes(0.86).mouth(0.0, -0.9, 0.9).brows(-0.8, 1.0)),
        ("sad", C.eyes(0.74).mouth(0.0, -0.8, 0.8).brows(0.3, -1.0)),
        ("relaxed", C.eyes(0.62).mouth(0.0, 1.0, 1.05).brows(0.3, -0.25)),
        ("surprised", Expression { iris: 0.84, ..C.eyes(1.10).mouth(0.55, -0.1, 0.62).brows(1.0, -0.1) }),
        ("aa", C.mouth(1.0, 0.35, 1.0)),
        ("ih", C.mouth(0.34, 0.7, 1.15)),
        ("ou", C.mouth(0.42, -0.2, 0.42)),
        ("ee", C.mouth(0.52, 0.8, 1.05)),
        ("oh", C.mouth(0.78, -0.2, 0.64)),
        ("blink", C.eyes(0.0)),
        ("blinkLeft", Expression { eyes: [0.0, 1.0], ..C }),
        ("blinkRight", Expression { eyes: [1.0, 0.0], ..C }),
        ("smile", C.eyes(0.94).mouth(0.0, 1.2, 1.25).brows(0.35, -0.15)),
        ("grin", C.eyes(0.90).mouth(0.62, 1.1, 1.35).brows(0.2, 0.35)),
        ("laugh", Expression { joy: 1.0, ..C.eyes(0.0).mouth(1.05, 1.1, 1.30).brows(0.7, -0.2) }),
        ("wink", Expression { eyes: [0.0, 1.0], joy: 1.0, ..C.mouth(0.50, 1.1, 1.12).brows(0.4, 0.0) }),
        ("smug", Expression { skew: 1.0, ..C.eyes(0.62).mouth(0.0, 1.1, 1.15).brows(0.05, 0.55) }),
        ("shy", Expression { flush: 1.0, wave: -0.5, ..C.eyes(0.80).mouth(0.0, 0.2, 0.75).brows(0.4, -0.75) }),
        ("pout", Expression { flush: 0.8, ..C.eyes(0.86).mouth(0.0, -1.1, 0.62).brows(-0.45, 0.75) }),
        ("serious", C.eyes(0.80).mouth(0.0, -0.15, 0.95).brows(-0.5, 0.45)),
        ("sleepy", C.eyes(0.42).mouth(0.0, 0.1, 0.8).brows(0.3, -0.4)),
        ("cry", Expression { tears: 1.0, flush: 0.7, wave: -1.0, ..C.eyes(0.58).mouth(0.40, -0.9, 0.95).brows(0.4, -1.1) }),
        ("shout", C.eyes(0.92).mouth(1.25, -0.2, 1.15).brows(-0.6, 1.0)),
    ]
};

/// Shapes of eyes: how the lids run and how the lashes are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eye {
    Round,
    Gentle,
    Sharp,
    Cat,
    Sleepy,
    Narrow,
    Doll,
}

/// Lids from the inner to the outer corner in eye units: `x` from -1 (nose side) to 1, `y` from
/// -1 to 1. Then the thickness of the upper lashes at five places along the lid, and the thorns
/// they end in: place along the lid, length, and direction in degrees up from outwards.
struct Cut {
    upper: [[f64; 2]; 7],
    lower: [[f64; 2]; 7],
    lash: [f64; 5],
    thorns: &'static [[f64; 3]],
}

impl Eye {
    const fn cut(self) -> Cut {
        match self {
            Self::Round => Cut {
                upper: [[-1.0, -0.26], [-0.90, 0.32], [-0.58, 0.78], [-0.04, 1.0], [0.50, 0.89], [0.87, 0.48], [1.0, -0.04]],
                lower: [[-1.0, -0.26], [-0.84, -0.68], [-0.46, -0.93], [0.05, -1.0], [0.54, -0.90], [0.88, -0.55], [1.0, -0.04]],
                lash: [0.03, 0.12, 0.20, 0.23, 0.13],
                thorns: &[[0.80, 0.36, 40.0], [0.92, 0.46, 22.0], [1.0, 0.46, 3.0]],
            },
            Self::Gentle => Cut {
                upper: [[-1.0, -0.14], [-0.90, 0.40], [-0.58, 0.82], [-0.06, 1.0], [0.46, 0.85], [0.84, 0.36], [1.0, -0.28]],
                lower: [[-1.0, -0.14], [-0.84, -0.60], [-0.44, -0.90], [0.08, -1.0], [0.56, -0.96], [0.88, -0.74], [1.0, -0.28]],
                lash: [0.03, 0.12, 0.19, 0.22, 0.12],
                thorns: &[[0.86, 0.34, 20.0], [0.95, 0.40, 2.0], [1.0, 0.40, -16.0]],
            },
            Self::Sharp => Cut {
                upper: [[-1.0, -0.56], [-0.80, 0.06], [-0.42, 0.60], [0.08, 0.92], [0.54, 1.0], [0.86, 0.80], [1.0, 0.36]],
                lower: [[-1.0, -0.56], [-0.74, -0.84], [-0.34, -0.98], [0.12, -0.99], [0.56, -0.74], [0.87, -0.20], [1.0, 0.36]],
                lash: [0.03, 0.11, 0.18, 0.23, 0.15],
                thorns: &[[0.86, 0.42, 52.0], [1.0, 0.62, 30.0]],
            },
            Self::Cat => Cut {
                upper: [[-1.0, -0.48], [-0.85, 0.18], [-0.48, 0.72], [0.04, 1.0], [0.54, 0.98], [0.88, 0.68], [1.0, 0.20]],
                lower: [[-1.0, -0.48], [-0.78, -0.84], [-0.38, -1.0], [0.10, -0.99], [0.57, -0.80], [0.88, -0.34], [1.0, 0.20]],
                lash: [0.03, 0.12, 0.21, 0.25, 0.16],
                thorns: &[[0.80, 0.34, 52.0], [0.91, 0.48, 38.0], [1.0, 0.58, 22.0]],
            },
            Self::Sleepy => Cut {
                upper: [[-1.0, -0.20], [-0.88, 0.24], [-0.54, 0.54], [-0.02, 0.66], [0.50, 0.60], [0.86, 0.30], [1.0, -0.14]],
                lower: [[-1.0, -0.20], [-0.84, -0.62], [-0.44, -0.91], [0.06, -1.0], [0.55, -0.94], [0.88, -0.66], [1.0, -0.14]],
                lash: [0.03, 0.13, 0.19, 0.21, 0.12],
                thorns: &[[0.86, 0.36, 20.0], [1.0, 0.44, -5.0]],
            },
            Self::Narrow => Cut {
                upper: [[-1.0, -0.48], [-0.80, 0.12], [-0.42, 0.64], [0.06, 0.94], [0.52, 0.98], [0.86, 0.68], [1.0, 0.14]],
                lower: [[-1.0, -0.48], [-0.74, -0.74], [-0.34, -0.90], [0.10, -0.94], [0.55, -0.78], [0.87, -0.36], [1.0, 0.14]],
                lash: [0.04, 0.11, 0.15, 0.18, 0.12],
                thorns: &[[1.0, 0.40, 10.0]],
            },
            Self::Doll => Cut {
                upper: [[-1.0, -0.08], [-0.94, 0.52], [-0.64, 0.88], [-0.06, 1.0], [0.54, 0.95], [0.91, 0.62], [1.0, 0.04]],
                lower: [[-1.0, -0.08], [-0.92, -0.60], [-0.56, -0.92], [0.02, -1.0], [0.57, -0.94], [0.91, -0.62], [1.0, 0.04]],
                lash: [0.04, 0.15, 0.22, 0.26, 0.15],
                thorns: &[[0.74, 0.34, 48.0], [0.86, 0.46, 30.0], [0.95, 0.48, 14.0], [1.0, 0.46, 0.0]],
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pupil {
    Oval,
    Round,
    Slit,
    Star,
    Heart,
    Cross,
    Flower,
    Ring,
    Diamond,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowCut {
    Soft,
    Thin,
    Thick,
    Straight,
    Arched,
    Short,
    Fierce,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouthCut {
    Smile,
    Flat,
    Cat,
    Smirk,
    Pout,
    Open,
}

/// Drawings on the skin of the face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    MoleEye,
    MoleMouth,
    Freckles,
    Scar,
    ScarEye,
    Bandage,
    Star,
    Heart,
    Teardrop,
    Whiskers,
    Stripes,
    Diamond,
    Flower,
    Circuit,
}

/// Every feature on its own: sizes are 1 for the usual one, shifts are 0.
#[derive(Debug, Clone, PartialEq)]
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
    /// Length of pointed ears, 0 for round ones.
    pub elf: f64,
    // The eyes.
    pub eye: Eye,
    pub iris: Rgb,
    /// Colour of the lower half of the iris, and of the other eye.
    pub iris_low: Option<Rgb>,
    pub iris_right: Option<Rgb>,
    pub white: Rgb,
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
    pub pupil_cut: Pupil,
    pub shine: f64,
    /// Own light of the iris.
    pub eye_glow: f64,
    pub lash: Rgb,
    pub lash_size: f64,
    /// Colour around the eyes, and how strong.
    pub shadow: Option<Rgb>,
    // Brows, nose, mouth.
    pub brow: Rgb,
    pub brow_cut: BrowCut,
    pub brow_y: f64,
    pub brow_size: f64,
    pub brow_tilt: f64,
    pub nose: f64,
    pub nose_y: f64,
    pub mouth: f64,
    pub mouth_y: f64,
    pub mouth_cut: MouthCut,
    pub fang: bool,
    pub lips: Option<Rgb>,
    /// Colour in the cheeks, 0 to 1.
    pub blush: f64,
    pub marks: Vec<(Mark, Rgb)>,
}

impl Default for Face {
    fn default() -> Self {
        Self {
            skin: hex(0xffede2),
            width: 1.0,
            depth: 1.0,
            crown: 1.0,
            cheeks: 1.0,
            jaw: 1.0,
            chin: 1.0,
            point: 0.5,
            ears: 1.0,
            elf: 0.0,
            eye: Eye::Round,
            iris: hex(0x4a86c8),
            iris_low: None,
            iris_right: None,
            white: hex(0xf8f8fb),
            eye_width: 1.0,
            eye_height: 1.0,
            eye_gap: 1.0,
            eye_y: 0.0,
            eye_tilt: 0.0,
            lid: 0.0,
            iris_size: 1.0,
            pupil: 1.0,
            pupil_cut: Pupil::Oval,
            shine: 1.0,
            eye_glow: 0.0,
            lash: hex(0x3a2830),
            lash_size: 1.0,
            shadow: None,
            brow: hex(0x6b4a3f),
            brow_cut: BrowCut::Soft,
            brow_y: 0.0,
            brow_size: 1.0,
            brow_tilt: 0.0,
            nose: 1.0,
            nose_y: 0.0,
            mouth: 1.0,
            mouth_y: 0.0,
            mouth_cut: MouthCut::Smile,
            fang: false,
            lips: None,
            blush: 0.35,
            marks: Vec::new(),
        }
    }
}

/// Half size of the usual eye opening and its centre.
pub const EYE: [f64; 2] = [0.0985, 0.0765];
pub const EYE_AT: [f64; 2] = [0.1740, 0.3840];
/// Half size of the usual iris.
const IRIS: [f64; 2] = [0.0615, 0.0800];

pub struct Head<'a> {
    pub face: &'a Face,
}

/// The pieces of a finished head, in head heights.
pub struct HeadParts {
    pub skin: Mesh,
    pub white: Mesh,
    /// Left and right iris, and the lights on them.
    pub iris: [Mesh; 2],
    pub light: Mesh,
    pub lash: Mesh,
    pub brow: Mesh,
    /// Thin lines on the skin: the fold of the lid, the lower lashes.
    pub line: Mesh,
    pub mouth: Mesh,
    /// Strokes of blush and tears, inside the head unless the expression brings them out.
    pub flush: Mesh,
    pub tears: Mesh,
}

/// Columns and rows of cells the eye takes the place of.
const COLS: usize = 18;
const ROWS: usize = 10;

impl Head<'_> {
    /// The slice at height `y`: half width, depths at front, side and back, squareness.
    fn slice(&self, y: f64) -> [f64; 6] {
        let f = self.face;
        // A longer chin stretches the part below the mouth, a higher crown the part above the eyes.
        let y = if y > 0.45 { 0.45 + (y - 0.45) / f.crown } else { y };
        let [_, mut w, mut zf, zs, zb, nf, nb] = lookup(&SLICES, y.clamp(0.0, 1.0));
        let low = 1.0 - ramp(0.16, 0.42, y);
        let bump = |at: f64, wide: f64| (-((y - at) / wide).powi(2)).exp();
        w *= 1.0 + (f.width - 1.0) + (f.jaw - 1.0) * low + (f.cheeks - 1.0) * bump(0.25, 0.11);
        // A pointed chin is narrow low down, a round one broad.
        w *= 1.0 - 0.75 * (f.point - 0.5) * (1.0 - ramp(0.0, 0.20, y));
        zf += 0.010 * (f.jaw - 1.0) * low;
        [w, zf, zs, zs + (zb - zs) * (1.0 + ramp(0.20, 0.40, y) * (f.depth - 1.0)), nf, nb]
    }

    /// Height of a slice after the chin has been made longer or shorter.
    fn stretch(&self, y: f64) -> f64 {
        y - 0.12 * (self.face.chin - 1.0) * (1.0 - ramp(0.0, 0.32, y))
    }

    fn unstretch(&self, y: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, 1.35);
        for _ in 0..32 {
            let m = 0.5 * (lo + hi);
            if self.stretch(m) < y { lo = m } else { hi = m }
        }
        0.5 * (lo + hi)
    }

    /// Top of the skull.
    pub fn top(&self) -> f64 {
        0.45 + 0.55 * self.face.crown
    }

    /// Point of the skull at angle `a` (0 front, positive to the left) at the height of slice `y`.
    pub fn at(&self, a: f64, y: f64) -> Vec3 {
        let [w, zf, zs, zb, nf, nb] = self.slice(y);
        let (s, c) = (a.sin().abs(), a.cos());
        let (n, z) = if c > 0.0 { (nf, zf) } else { (nb, zb) };
        let x = w * s.powf(2.0 / n) * a.sin().signum();
        self.lifted(v(x, self.stretch(y), zs + (z - zs) * c.abs().powf(if c > 0.0 { 1.0 } else { 2.0 / n })))
    }

    /// The front of the face straight behind the front-view position `(x, y)`.
    pub fn on_face(&self, x: f64, y: f64) -> Vec3 {
        let [w, zf, zs, _, nf, _] = self.slice(self.unstretch(y));
        let s = (x.abs() / w).min(0.9999);
        self.lifted(v(x, y, zs + (zf - zs) * (1.0 - s.powf(nf)).sqrt()))
    }

    /// Add nose and lips to a point of the plain face.
    fn lifted(&self, p: Vec3) -> Vec3 {
        if p.z < -0.1 {
            return p;
        }
        let f = self.face;
        let nose = p.y > 0.178;
        let y = p.y - if nose { 0.01 * f.nose_y } else { 0.01 * f.mouth_y };
        let [_, out, wide] = lookup(&RELIEF, y);
        p + Vec3::Z * (out * if nose { f.nose } else { 1.0 } * (-(p.x / wide).powi(2)).exp())
    }

    /// Half size of the eye opening.
    fn eye_size(&self) -> [f64; 2] {
        [EYE[0] * self.face.eye_width, EYE[1] * self.face.eye_height]
    }

    /// Middle of the left eye seen from the front.
    pub fn eye_middle(&self) -> [f64; 2] {
        let f = self.face;
        [EYE_AT[0] * f.eye_gap * f.width, EYE_AT[1] + 0.01 * f.eye_y]
    }

    /// Eye units to front-view position, on the left side (`side = 1`) or the right.
    fn eye_at(&self, side: f64, e: [f64; 2]) -> [f64; 2] {
        let ([w, h], [cx, cy]) = (self.eye_size(), self.eye_middle());
        let (x, y) = (e[0] * w, e[1] * h);
        let (s, c) = self.face.eye_tilt.to_radians().sin_cos();
        [side * (cx + x * c - y * s), cy + x * s + y * c]
    }

    /// Height of the lids at `t` along them, in eye units, after the expression has moved them.
    fn lids(&self, e: &Expression, side: f64, t: f64) -> [[f64; 2]; 2] {
        let cut = self.face.eye.cut();
        let (up, low) = (spline(&cut.upper, t * 6.0), spline(&cut.lower, t * 6.0));
        let shut = 1.0 - e.eyes[usize::from(side < 0.0)] * (1.0 - 0.6 * self.face.lid);
        // Closed lids meet near the lower lid, or on an arch when the eyes smile.
        let arch = (1.0 - (2.0 * t - 1.0).powi(2)) * 0.85 - 0.55;
        let meet = mix(low[1] * 0.80 + 0.02, arch, e.joy);
        let gap = 0.02;
        [[up[0], mix(up[1], meet + gap, shut)], [low[0], mix(low[1], meet - gap, shut.clamp(0.0, 1.0))]]
    }

    pub fn build(&self, e: &Expression) -> HeadParts {
        let [mut line, mut lash, mut brow, mut white, mut light, mut flush, mut tears] = [(); 7].map(|()| Mesh::default());
        for side in [1.0, -1.0] {
            white.append(&self.white(side));
            light.append(&self.light(side, e));
            let [upper, lower] = self.lashes(side, e);
            lash.append(&upper);
            line.append(&lower);
            line.append(&self.fold(side, e));
            brow.append(&self.brow(side, e));
            flush.append(&self.flush(side, e));
            tears.append(&self.tear(side, e));
        }
        HeadParts { skin: self.skull(e), white, iris: [self.iris(1.0, e), self.iris(-1.0, e)], light, lash, brow, line, mouth: self.mouth(e), flush, tears }
    }

    /// The skull with an opening for each eye, all quads except the poles.
    fn skull(&self, e: &Expression) -> Mesh {
        let ([hw, hh], [cx, cy]) = (self.eye_size(), self.eye_middle());
        // The box around the eye, with room for its tilt.
        let lean = self.face.eye_tilt.to_radians().sin().abs();
        let (bw, bh) = (1.22 * hw + 0.5 * lean * hh, 1.26 * hh + 0.8 * lean * hw);
        let eye_y = self.unstretch(cy);
        let (low, high) = ((eye_y - bh).max(0.16), (eye_y + bh).min(0.66));
        let wide = self.slice(eye_y)[0];
        let (s0, s1) = (((cx - bw) / wide).max(0.06), ((cx + bw) / wide).min(0.955));

        // Around the head: columns are lines of equal share of the half width.
        let mut half: Vec<f64> = (0..3).map(|i| s0 * f64::from(i) / 3.0).collect();
        half.extend((0..=COLS).map(|i| mix(s0, s1, i as f64 / COLS as f64)));
        let nf = self.slice(eye_y)[4];
        let mut half: Vec<f64> = half.iter().map(|s| s.powf(nf / 2.0).asin()).collect();
        let last = half[half.len() - 1];
        half.extend((1..=4).map(|i| mix(last, PI / 2.0, f64::from(i) / 4.0)));
        half.extend((1..=9).map(|i| PI / 2.0 + PI / 2.0 * f64::from(i) / 9.0));
        let n = 2 * (half.len() - 1);
        let angle = |i: usize| if i < half.len() { half[i] } else { -half[n - i] };

        // Up the head, closer together where nose and mouth are.
        let mut rows: Vec<f64> = vec![0.0015, 0.007, 0.018, 0.033, 0.052, 0.073, 0.094, 0.112, 0.126, 0.139, 0.152, 0.168, 0.186, 0.202, 0.216, 0.229, 0.242, 0.256, 0.275, 0.296];
        // The rows below the eye keep their order whatever the size of the eye is.
        let lowest = low - 0.012;
        let shrink = (lowest / 0.296).min(1.0);
        rows.iter_mut().for_each(|y| *y = if *y > 0.10 { 0.10 + (*y - 0.10) * ((lowest - 0.10) / 0.196).min(1.0) } else { *y * shrink.max(0.9) });
        let eye_row = rows.len();
        rows.extend((0..=ROWS).map(|i| mix(low, high, i as f64 / ROWS as f64)));
        let top = 0.45 + 0.55 * self.face.crown;
        rows.extend((1..=17).map(|i| {
            let t = f64::from(i) / 17.0;
            mix(high, top - 0.0015, (t * PI / 2.0).sin().powf(0.92) * 0.62 + 0.38 * t)
        }));

        let mut m = Mesh::default();
        for y in &rows {
            for i in 0..n {
                let a = angle(i);
                let p = self.at(a, *y);
                // No ink where the jaw goes over into the neck.
                let nape = *y < 0.42 && a.abs() > 1.75;
                m.vert(p, if nape { [0.98, 0.075] } else { skin_uv(p, a.abs() > 1.7) });
            }
        }
        let id = |j: usize, i: usize| (j * n + i % n) as u32;
        let first = 3;
        let hole = first..first + COLS;
        let in_eye = |j: usize, i: usize| (eye_row..eye_row + ROWS).contains(&j) && (hole.contains(&i) || hole.contains(&(n - 1 - i)));
        for j in 0..rows.len() - 1 {
            for i in 0..n {
                if !in_eye(j, i) {
                    m.quad(id(j, i), id(j, i + 1), id(j + 1, i + 1), id(j + 1, i));
                }
            }
        }
        let crown = m.vert(v(0.0, top, -0.298), [0.99, 0.99]);
        for i in 0..n {
            m.tri(id(rows.len() - 1, i), id(rows.len() - 1, i + 1), crown);
        }
        let under: Vec<u32> = (0..n).rev().map(|i| id(0, i)).collect();
        m.cap(&under, skin_uv(v(0.0, 0.0, 0.0), false));
        for side in [1.0, -1.0] {
            // Around the hole, starting at its lower inner corner and turning outwards first.
            let col = |c: usize| if side > 0.0 { c } else { n - c };
            let (c0, c1, r0, r1) = (hole.start, hole.end, eye_row, eye_row + ROWS);
            let mut rim: Vec<u32> = Vec::new();
            rim.extend((c0..c1).map(|c| id(r0, col(c))));
            rim.extend((r0..r1).map(|r| id(r, col(c1))));
            rim.extend((c0 + 1..=c1).rev().map(|c| id(r1, col(c))));
            rim.extend((r0 + 1..=r1).rev().map(|r| id(r, col(c0))));
            self.eye_rings(&mut m, &rim, side, e);
        }
        let ear = self.ear();
        m.append(&ear);
        m.append(&ear.mirrored());
        m
    }

    /// Rings of quads from the edge of the hole to the lids, and the thickness of the lids.
    fn eye_rings(&self, m: &mut Mesh, rim: &[u32], side: f64, e: &Expression) {
        let n = rim.len();
        // Where along the lids a corner of the box belongs.
        const IN: f64 = 0.10;
        const OUT: f64 = 0.90;
        let target: Vec<[f64; 2]> = (0..n)
            .map(|k| {
                // Rim order: along the bottom, up the outside, back along the top, down the inside.
                let (lid, t) = if k <= COLS {
                    (1, mix(IN, OUT, k as f64 / COLS as f64))
                } else if k < COLS + ROWS {
                    let f = (k - COLS) as f64 / ROWS as f64;
                    let round = 1.0 - (2.0 * f - 1.0).abs();
                    (usize::from(f < 0.5), mix(OUT, 1.0, smooth(round)))
                } else if k <= 2 * COLS + ROWS {
                    (0, mix(OUT, IN, (k - COLS - ROWS) as f64 / COLS as f64))
                } else {
                    let f = (k - 2 * COLS - ROWS) as f64 / ROWS as f64;
                    let round = 1.0 - (2.0 * f - 1.0).abs();
                    (usize::from(f >= 0.5), mix(IN, 0.0, smooth(round)))
                };
                self.eye_at(side, self.lids(e, side, t)[lid])
            })
            .collect();
        let mut last = rim.to_vec();
        for (step, sink) in [(0.30, 0.0), (0.60, 0.0), (0.84, 0.0), (1.0, 0.0), (1.0, 0.030)] {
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

    /// The left ear: round, or drawn out into a long point.
    fn ear(&self) -> Mesh {
        const SEG: usize = 28;
        let f = self.face;
        let at = self.at(1.62, 0.36);
        let (origin, back, up) = (v(at.x - 0.012, 0.300, -0.300), v(0.42, 0.0, -0.907), v(0.10, 0.978, -0.18));
        let out = back.cross(up).normalized();
        let tip = v(0.80, 0.42, -0.62).normalized() * (0.30 * f.elf);
        // Rings from the hollow to the rim and round behind it: size and height above the plate.
        let rings = [(0.16, -0.012), (0.42, -0.012), (0.62, -0.004), (0.76, 0.012), (0.90, 0.015), (1.0, 0.004), (0.95, -0.014), (0.70, -0.030)];
        let mut m = Mesh::default();
        for (k, (size, lift)) in rings.into_iter().enumerate() {
            let uv = if k < 3 { [0.985, 0.012] } else { [0.99, 0.5] };
            for i in 0..SEG {
                let t = i as f64 / SEG as f64 * 2.0 * PI;
                let (s, c) = t.sin_cos();
                let round = size * f.ears;
                let wide = 0.058 * (0.84 + 0.30 * s) * (1.0 - 0.18 * (1.0 - s).powi(2) * 0.25);
                // The point grows out of the upper back of the rim.
                let pull = (0.70 * s + 0.72 * c).max(0.0).powi(5) * size * size;
                let p = origin + back * (0.046 + wide * c * round) + up * (0.075 + 0.092 * s * round) + out * lift + tip * pull;
                m.vert(p, uv);
            }
        }
        let id = |j: usize, i: usize| (j * SEG + i % SEG) as u32;
        for j in 0..rings.len() - 1 {
            for i in 0..SEG {
                m.quad(id(j, i), id(j + 1, i), id(j + 1, i + 1), id(j, i + 1));
            }
        }
        let c = m.vert(origin + back * 0.046 + up * 0.075 - out * 0.013, [0.985, 0.012]);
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
            .map(|(j, r)| r.iter().enumerate().map(|(i, p)| self.on_face(p[0], p[1]) + Vec3::Z * lift(i as f64 / ni, j as f64 / nj)).collect())
            .collect();
        let mut m = Mesh::grid(&pts, |j, i| [(i as f64 / ni) as f32, (j as f64 / nj) as f32]);
        if side < 0.0 {
            m.quads.iter_mut().for_each(|q| q.reverse());
        }
        m
    }

    /// The white fills the opening from behind, flatter than the face.
    fn white(&self, side: f64) -> Mesh {
        let rows: Vec<Vec<[f64; 2]>> = (0..=8)
            .map(|j| (0..=10).map(|i| self.eye_at(side, [mix(-1.12, 1.10, f64::from(i) / 10.0), mix(-1.14, 1.12, f64::from(j) / 8.0)])).collect())
            .collect();
        self.patch(&rows, |_, _| -0.024, side)
    }

    /// Place on the iris: `x` and `y` from -1 to 1 across it.
    fn on_iris(&self, side: f64, e: &Expression, x: f64, y: f64) -> Vec3 {
        let f = self.face;
        let ([_, h], k) = (self.eye_size(), f.iris_size * e.iris);
        let (rx, ry) = (IRIS[0] * k * f.eye_width.powf(0.35), IRIS[1] * k * f.eye_height.powf(0.62));
        let c = self.eye_at(side, [-0.085, 0.0]);
        let p = [c[0] + x * rx, c[1] + 0.09 * h + y * ry];
        self.on_face(p[0], p[1])
    }

    /// The iris is a shallow bowl a little in front of the white.
    fn iris(&self, side: f64, e: &Expression) -> Mesh {
        const SEG: usize = 40;
        let mut m = Mesh::default();
        // The picture is not mirrored: both eyes catch the same light.
        let put = |x: f64, y: f64, sink: f64, m: &mut Mesh| m.vert(self.on_iris(side, e, x, y) - Vec3::Z * sink, [(0.5 + 0.5 * x) as f32, (0.5 + 0.5 * y) as f32]);
        let c = put(0.0, 0.0, 0.023, &mut m);
        let rings = [0.35, 0.7, 1.0];
        for r in rings {
            for i in 0..SEG {
                let (s, k) = (i as f64 / SEG as f64 * 2.0 * PI).sin_cos();
                put(k * r, s * r, 0.023 - 0.005 * r * r, &mut m);
            }
        }
        let id = |j: usize, i: usize| (1 + j * SEG + i % SEG) as u32;
        for i in 0..SEG {
            m.tri(c, id(0, i), id(0, i + 1));
            for j in 0..rings.len() - 1 {
                m.quad(id(j, i), id(j + 1, i), id(j + 1, i + 1), id(j, i + 1));
            }
        }
        m
    }

    /// Lights floating over the iris: a large soft-cornered one above, two small ones below.
    fn light(&self, side: f64, e: &Expression) -> Mesh {
        let k = self.face.shine;
        let mut m = Mesh::default();
        for (cx, cy, rx, ry, turn, square) in [(-0.38, 0.38, 0.250, 0.190, -24.0f64, 2.2), (0.42, -0.42, 0.100, 0.082, 0.0, 2.0), (0.20, -0.60, 0.050, 0.042, 0.0, 2.0)] {
            const SEG: usize = 24;
            let (st, ct) = turn.to_radians().sin_cos();
            let spot = |t: f64, r: f64| {
                let (s, c) = t.sin_cos();
                let q = (s.abs().powf(square) + c.abs().powf(square)).powf(-1.0 / square);
                let (x, y) = (c * q * rx * k * r, s * q * ry * k * r);
                self.on_iris(side, e, cx + x * ct - y * st, cy + x * st + y * ct) - Vec3::Z * 0.0150
            };
            let mid = m.vert(spot(0.0, 0.0), [0.5, 0.5]);
            let rim: Vec<u32> = (0..SEG).map(|i| m.vert(spot(i as f64 / SEG as f64 * 2.0 * PI, 1.0), [0.5, 0.5])).collect();
            for i in 0..SEG {
                m.tri(mid, rim[i], rim[(i + 1) % SEG]);
            }
        }
        m
    }

    /// The upper lashes, one heavy stroke that ends in curved thorns, and the lower ones, a fine
    /// line with a few ticks.
    fn lashes(&self, side: f64, e: &Expression) -> [Mesh; 2] {
        const N: usize = 40;
        let f = self.face;
        let cut = f.eye.cut();
        let open = e.eyes[usize::from(side < 0.0)].clamp(0.0, 1.0);
        let along = [0, 1, 2, 3, 4].map(|i| [0.25 * f64::from(i), cut.lash[i as usize]]);
        // Thickness is measured on the usual eye, so small eyes keep readable lashes.
        let heavy = 1.10 * f.lash_size / f.eye_height.powf(0.55);
        let slim = mix(0.70, 1.0, open);
        let mut low = Vec::new();
        let mut high = Vec::new();
        for i in 0..=N {
            let t = i as f64 / N as f64;
            let p = self.lids(e, side, t)[0];
            let q = self.lids(e, side, (t + 0.02).min(1.0))[0];
            let o = self.lids(e, side, (t - 0.02).max(0.0))[0];
            // Square to the lid, leaning outwards towards the corner.
            let (dx, dy) = (q[0] - o[0], (q[1] - o[1]) * 0.8);
            let l = dx.hypot(dy).max(1e-6);
            let thick = heavy * slim * lookup(&along, t)[1] * smooth(t * 7.0 + 0.1);
            low.push([p[0], p[1] - 0.045]);
            high.push([p[0] + (-dy / l + 0.30 * t * t) * thick, p[1] + dx / l * thick]);
        }
        let to_face = |l: &[[f64; 2]]| l.iter().map(|p| self.eye_at(side, *p)).collect::<Vec<_>>();
        let mid: Vec<[f64; 2]> = low.iter().zip(&high).map(|(a, b)| [mix(a[0], b[0], 0.5), mix(a[1], b[1], 0.5)]).collect();
        let mut upper = self.patch(&[to_face(&low), to_face(&mid), to_face(&high)], |_, j| 0.003 + 0.010 * (1.0 - (2.0 * j - 0.8).powi(2)).max(0.0), side);
        for [t, long, up] in cut.thorns {
            // A thorn grows out of the stroke, broad at its foot, and sweeps upwards.
            const K: usize = 9;
            let k = (t * N as f64).round() as usize;
            let foot = mid[k];
            let long = long * f.lash_size * mix(0.75, 1.0, open);
            let half = 0.60 * (high[k][1] - low[k][1]).hypot(high[k][0] - low[k][0]).max(0.10 * f.lash_size);
            let at = |u: f64| {
                let a = (up * mix(0.6, 1.0, open) + 15.0 * u * u - 5.0).to_radians();
                [foot[0] + long * 1.25 * u * a.cos(), foot[1] + long * 1.25 * u * a.sin()]
            };
            let rows: Vec<Vec<[f64; 2]>> = [-1.0, 0.0, 1.0]
                .iter()
                .map(|s| {
                    (0..=K)
                        .map(|i| {
                            let u = i as f64 / K as f64;
                            let (p, q) = (at(u), at(u + 0.02));
                            let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
                            let l = dx.hypot(dy).max(1e-9);
                            // The last one starts flush with the corner of the eye.
                            let half = if *s < 0.0 && *t > 0.98 { 0.45 * half } else { half };
                            let w = s * half * (1.0 - u).powf(1.10);
                            self.eye_at(side, [p[0] - dy / l * w, p[1] + dx / l * w])
                        })
                        .collect()
                })
                .collect();
            let mut thorn = self.patch(&rows, |_, _| 0.0090, side);
            thorn.uv.iter_mut().for_each(|u| *u = [0.95, 0.2]);
            upper.append(&thorn);
        }

        let mut top = Vec::new();
        let mut bottom = Vec::new();
        for i in 0..=20 {
            let g = f64::from(i) / 20.0;
            let p = self.lids(e, side, mix(0.40, 0.99, g))[1];
            let thick = 0.052 * f.lash_size.sqrt() * (PI * mix(0.0, 0.86, g.powf(1.3))).sin() * mix(0.25, 1.0, open);
            top.push([p[0], p[1] + 0.012]);
            bottom.push([p[0] + 0.02 * g, p[1] - thick]);
        }
        let mut lower = self.patch(&[to_face(&bottom), to_face(&top)], |_, _| 0.003, side);
        for (t, long, lean) in [(0.66, 0.09, 0.03), (0.77, 0.12, 0.06), (0.88, 0.14, 0.11)] {
            let p = self.lids(e, side, t)[1];
            let long = long * f.lash_size * open;
            let foot = |dx: f64, dy: f64| self.eye_at(side, [p[0] + dx, p[1] + dy]);
            lower.append(&self.patch(&[vec![foot(lean, -long - 0.03), foot(lean + 0.003, -long - 0.03)], vec![foot(-0.020, -0.01), foot(0.020, -0.01)]], |_, _| 0.003, side));
        }
        [upper, lower]
    }

    /// The fold above the upper lid, a thin skin-coloured line.
    fn fold(&self, side: f64, e: &Expression) -> Mesh {
        let mut rows = [Vec::new(), Vec::new()];
        let open = e.eyes[usize::from(side < 0.0)].clamp(0.0, 1.0);
        for i in 0..=16 {
            let f = f64::from(i) / 16.0;
            let p = self.lids(e, side, mix(0.14, 0.86, f))[0];
            let y = p[1] + mix(0.30, 0.50, f) * mix(1.6, 1.0, open);
            let thick = 0.034 * (PI * mix(0.0, 1.0, f)).sin();
            rows[0].push(self.eye_at(side, [p[0] * 1.03, y]));
            rows[1].push(self.eye_at(side, [p[0] * 1.03, y + thick]));
        }
        self.patch(&rows, |_, _| 0.003, side)
    }

    fn brow(&self, side: f64, e: &Expression) -> Mesh {
        const N: usize = 16;
        let f = self.face;
        // From the nose outwards: start, end, height of the arch and where it is, thickness and how
        // early it thins out.
        let (from, to, arch, peak, thick, thin) = match f.brow_cut {
            BrowCut::Soft => (0.084, 0.268, 0.024, 0.55, 0.0105, 0.70),
            BrowCut::Thin => (0.088, 0.266, 0.026, 0.60, 0.0065, 0.75),
            BrowCut::Thick => (0.080, 0.272, 0.022, 0.55, 0.0175, 0.62),
            BrowCut::Straight => (0.082, 0.264, 0.007, 0.50, 0.0130, 0.72),
            BrowCut::Arched => (0.086, 0.276, 0.036, 0.62, 0.0100, 0.70),
            BrowCut::Short => (0.110, 0.200, 0.010, 0.50, 0.0190, 1.10),
            BrowCut::Fierce => (0.074, 0.276, 0.026, 0.72, 0.0165, 0.60),
        };
        let slope = if f.brow_cut == BrowCut::Fierce { 0.10 } else { 0.0 };
        let lift = 0.044 * (f.eye_height - 1.0).max(-0.4);
        let mut rows = [Vec::new(), Vec::new()];
        for i in 0..=N {
            let t = i as f64 / N as f64;
            let x = mix(from, to, t) * f.width * mix(1.0, f.eye_gap, 0.6);
            let bow = arch * (1.0 - ((t - peak) / if t < peak { peak } else { 1.25 - peak }).powi(2));
            let y = 0.506 + lift + 0.01 * (f.brow_y + f.eye_y) + bow + slope * (t - 0.5) + f.brow_tilt.to_radians() * (x - 0.17)
                + 0.026 * e.brow + 0.050 * e.brow_slant * (t - 0.45);
            // Blunt near the nose, a long point outside.
            let w = thick * f.brow_size * smooth(0.35 + t * 5.0) * (1.0 - t.powf(2.2)).max(0.0).powf(thin) + 0.0004;
            rows[0].push([side * x, y - w * 0.55]);
            rows[1].push([side * x, y + w * 0.45]);
        }
        self.patch(&rows, |_, _| 0.0045, side)
    }

    /// The mouth is drawn: a fine line that opens into a dark shape with teeth and a tongue.
    fn mouth(&self, e: &Expression) -> Mesh {
        const N: usize = 24;
        let f = self.face;
        let (curve, cat, skew, size, part) = match f.mouth_cut {
            MouthCut::Smile => (0.0, 0.0, 0.0, 1.0, 0.0),
            MouthCut::Flat => (-0.55, 0.0, 0.0, 0.95, 0.0),
            MouthCut::Cat => (0.35, 1.0, 0.0, 0.95, 0.0),
            MouthCut::Smirk => (0.30, 0.0, 0.8, 1.10, 0.0),
            MouthCut::Pout => (-1.25, 0.0, 0.0, 0.62, 0.0),
            MouthCut::Open => (0.30, 0.0, 0.0, 1.0, 0.34),
        };
        let mouth = e.mouth.max(part * (1.0 - e.mouth));
        let wide = mix(0.044, 0.052, mouth.min(1.0)) * f.mouth * size * e.wide;
        let (y0, open) = (0.138 + 0.01 * f.mouth_y, 0.060 * mouth * f.mouth);
        let (smile, cat, skew) = (e.smile + curve, cat + e.wave.max(0.0), skew + e.skew);
        let shake = (-e.wave).max(0.0);
        // The contour of the upper lip: corners up or down, a dip in the middle for a cat, a tremble
        // when upset.
        let top = |x: f64| {
            let bow = (1.0 - x * x).max(0.0);
            y0 + 0.0135 * smile * (x.abs().powf(2.2) - 0.36)
                + 0.0075 * cat * ((2.0 * PI * x).cos() * -0.5 + 0.1) * bow.sqrt()
                + 0.0024 * shake * (x * 11.0).sin() * bow.sqrt()
                + 0.0060 * skew * x
                + 0.004 * mouth * bow
        };
        let low = |x: f64| top(x) - open * (1.0 - x * x).max(0.0).powf(if e.wide < 0.8 { 0.5 } else { 0.62 });
        let across = |i: usize| mix(-1.0, 1.0, i as f64 / N as f64);
        let rows: Vec<Vec<[f64; 2]>> = (0..=5).map(|j| (0..=N).map(|i| { let x = across(i); [x * wide, mix(low(x), top(x), f64::from(j) / 5.0)] }).collect()).collect();
        let mut m = self.patch(&rows, |_, _| 0.0028, 1.0);
        m.uv.iter_mut().for_each(|u| u[0] *= 0.90);
        // Its outline: a firm line above, a finer one below that only shows when it is open.
        for (at, w) in [(&top as &dyn Fn(f64) -> f64, 0.0044), (&low, 0.0026 * (mouth * 5.0).min(1.0))] {
            let line = |s: f64| (0..=N).map(|i| { let x = across(i); let t = w * (1.0 - x * x).max(0.0).powf(0.4) + 0.0002; [x * wide * 1.03, at(x) + s * t] }).collect::<Vec<_>>();
            let mut l = self.patch(&[line(-0.5), line(0.5)], |_, _| 0.0036, 1.0);
            l.uv.iter_mut().for_each(|u| *u = [0.96, 0.10]);
            m.append(&l);
        }
        if f.fang {
            // One small tooth under the upper lip.
            let x = 0.52;
            let i = ((x + 1.0) / 2.0 * N as f64).round() as usize;
            let [px, py] = rows[5][i];
            let py = py - 0.0035;
            let (w, h) = (0.0060 * f.mouth, 0.0135 * f.mouth);
            let mut t = self.patch(&[vec![[px - 0.0004, py - h], [px + 0.0004, py - h]], vec![[px - w, py], [px + w, py]]], |_, _| 0.0045, 1.0);
            t.uv.iter_mut().for_each(|u| *u = [0.96, 0.75]);
            m.append(&t);
        }
        m
    }

    /// Slanted strokes in the cheek.
    fn flush(&self, side: f64, e: &Expression) -> Mesh {
        let mut m = Mesh::default();
        let [ex, ey] = self.eye_middle();
        for k in 0..4 {
            let x = ex - 0.032 + 0.022 * f64::from(k);
            let y = ey - EYE[1] * self.face.eye_height - 0.050;
            let rows: Vec<Vec<[f64; 2]>> = [-1.0, 1.0]
                .iter()
                .map(|s: &f64| (0..=4).map(|i| { let t = f64::from(i) / 4.0; let w = 0.0021 * (PI * mix(0.06, 0.94, t)).sin() * s; [side * (x + 0.012 * (t - 0.5) + w), y + 0.032 * (t - 0.5)] }).collect())
                .collect();
            m.append(&self.patch(&[rows[1].clone(), rows[0].clone()], |_, _| mix(-0.030, 0.0035, e.flush), side));
        }
        m
    }

    /// A drop at the outer lower lid.
    fn tear(&self, side: f64, e: &Expression) -> Mesh {
        const SEG: usize = 14;
        let p = self.eye_at(side, [0.62, -0.98]);
        let mut m = Mesh::default();
        let lift = mix(-0.045, 0.006, e.tears);
        let spot = |t: f64, r: f64| {
            let (s, c) = t.sin_cos();
            // Round below, pointed above.
            let x = 0.0115 * c * r * if s > 0.0 { (1.0 - s).powf(0.8) } else { 1.0 };
            let q = [p[0] + x, p[1] - 0.012 + r * s * if s > 0.0 { 0.022 } else { 0.0115 }];
            self.on_face(q[0], q[1]) + Vec3::Z * (lift + 0.004 * (1.0 - r))
        };
        let mid = m.vert(spot(0.0, 0.0), [0.5, 0.5]);
        let rim: Vec<u32> = (0..SEG).map(|i| { let t = i as f64 / SEG as f64 * 2.0 * PI; m.vert(spot(t, 1.0), [0.5 + 0.5 * t.cos() as f32, 0.5 + 0.5 * t.sin() as f32]) }).collect();
        for i in 0..SEG {
            m.tri(mid, rim[i], rim[(i + 1) % SEG]);
        }
        m
    }
}

fn skin_uv(p: Vec3, behind: bool) -> [f32; 2] {
    if behind { [if p.x < 0.0 { 0.01 } else { 0.99 }, 0.5] } else { [(p.x + 0.5).clamp(0.02, 0.965) as f32, p.y.clamp(0.005, 0.99) as f32] }
}

/// Normals of a plain egg for the face, so its toon shadow is one clean shape.
pub fn egg_normal(p: Vec3) -> Vec3 {
    let d = p - v(0.0, 0.47, -0.30);
    v(d.x / 0.150, d.y / 0.42, d.z / 0.150)
}
