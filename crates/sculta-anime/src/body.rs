//! The figure: proportions, skeleton, and one continuous quad skin that opens into arms, legs and
//! five fingers. Metres, Y up, facing `+Z`, arms straight out (the pose rigs are built in).

use crate::mesh::{lookup, mix, ramp, v, Mesh, Skin};
use crate::model::Bone;
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// Where the origin of the head's coordinates lies, front to back, as a share of the girth: the
/// skull sits over the shoulders, and the neck leans forward into it from the upper back.
pub const HEAD_Z: f64 = -0.0120;
/// How far the middle of the neck lies behind the origin of the head, in head heights.
pub const NECK_Z: f64 = 0.33;
/// Around half the torso, front to back.
pub const HALF: usize = 16;
/// Around an arm or a leg.
pub const LIMB: usize = 20;

/// Heights of the landmarks as shares of the whole figure, at 6.9 heads, where they lie on people:
/// thigh and shin are equally long and the hip joint is a little above the middle. The first number
/// is the position on the body every table and every garment uses: 0 floor, 0.367 knee, 0.575
/// crotch, 0.755 waist, 0.917 shoulder, 1 chin.
const MARKS: [[f64; 2]; 8] = [[0.0, 0.0], [0.055, 0.052], [0.367, 0.296], [0.575, 0.496], [0.755, 0.676], [0.917, 0.803], [0.967, 0.834], [1.0, 0.855]];

/// `[position, half width, front, back, squareness]`, widths as shares of the girth. First a
/// slim young woman, then a young man.
const TORSO: [[[f64; 5]; 16]; 2] = [
    [
        [0.575, 0.1035, 0.0421, -0.0772, 2.7],
        [0.600, 0.1050, 0.0479, -0.0822, 2.45],
        [0.630, 0.1022, 0.0538, -0.0795, 2.15],
        [0.660, 0.0945, 0.0585, -0.0660, 2.1],
        [0.695, 0.0806, 0.0622, -0.0461, 2.05],
        [0.730, 0.0690, 0.0650, -0.0318, 2.05],
        [0.758, 0.0668, 0.0652, -0.0335, 2.05],
        [0.790, 0.0735, 0.0640, -0.0461, 2.1],
        [0.830, 0.0815, 0.0588, -0.0602, 2.15],
        [0.865, 0.0858, 0.0470, -0.0684, 2.2],
        [0.895, 0.0862, 0.0340, -0.0707, 2.25],
        [0.925, 0.0835, 0.0176, -0.0696, 2.3],
        [0.950, 0.0640, 0.0025, -0.0672, 2.2],
        [0.966, 0.0425, -0.0012, -0.0588, 2.0],
        [0.980, 0.0275, 0.0015, -0.0508, 2.0],
        [1.060, 0.0242, 0.0150, -0.0375, 2.0],
    ],
    [
        [0.575, 0.1060, 0.0455, -0.0676, 2.7],
        [0.600, 0.1048, 0.0514, -0.0747, 2.5],
        [0.630, 0.1008, 0.0562, -0.0735, 2.35],
        [0.660, 0.0955, 0.0597, -0.0676, 2.35],
        [0.695, 0.0866, 0.0612, -0.0590, 2.35],
        [0.730, 0.0822, 0.0626, -0.0535, 2.35],
        [0.758, 0.0838, 0.0638, -0.0550, 2.35],
        [0.790, 0.0905, 0.0642, -0.0616, 2.35],
        [0.830, 0.1035, 0.0615, -0.0700, 2.4],
        [0.865, 0.1090, 0.0540, -0.0747, 2.45],
        [0.895, 0.1100, 0.0440, -0.0759, 2.5],
        [0.925, 0.1060, 0.0305, -0.0735, 2.45],
        [0.950, 0.0860, 0.0130, -0.0705, 2.2],
        [0.966, 0.0560, 0.0075, -0.0628, 2.0],
        [0.980, 0.0335, 0.0070, -0.0548, 2.0],
        [1.060, 0.0286, 0.0215, -0.0405, 2.0],
    ],
];

/// The bust of a grown woman as shares of the girth: how far it stands out, how far from the
/// middle and how high it is fullest, how wide it is, and how far it runs up and down from there.
const BUST: [f64; 6] = [0.0225, 0.0380, 0.8240, 0.0310, 0.0400, 0.0250];
/// The chest muscles of a trained man and the seat of a grown woman, the same way.
const PECS: [f64; 6] = [0.0080, 0.0440, 0.8480, 0.0480, 0.0600, 0.0210];
const SEAT: [f64; 6] = [0.0125, 0.0450, 0.5830, 0.0430, 0.0600, 0.0540];

/// Leg from the ankle up, measured from the straight line between the joints:
/// `[position, inwards, outwards, forwards, backwards, depth of the line, its place sideways]`.
/// The calf hangs behind that line and is fullest above its middle, higher outside than inside;
/// the shin is nearly straight in front, and the thigh lies ahead of it.
const LEG: [[f64; 7]; 20] = [
    [0.030, 0.0135, 0.0185, 0.0215, 0.0250, -0.0180, 0.0338],
    [0.055, 0.0130, 0.0195, 0.0200, 0.0250, -0.0180, 0.0338],
    [0.086, 0.0115, 0.0200, 0.0180, 0.0250, -0.0169, 0.0347],
    [0.117, 0.0112, 0.0232, 0.0142, 0.0275, -0.0158, 0.0355],
    [0.149, 0.0138, 0.0262, 0.0142, 0.0318, -0.0147, 0.0364],
    [0.180, 0.0176, 0.0305, 0.0155, 0.0380, -0.0136, 0.0373],
    [0.211, 0.0216, 0.0339, 0.0165, 0.0430, -0.0125, 0.0382],
    [0.242, 0.0245, 0.0370, 0.0178, 0.0460, -0.0114, 0.0390],
    [0.273, 0.0252, 0.0380, 0.0184, 0.0465, -0.0103, 0.0399],
    [0.305, 0.0246, 0.0372, 0.0186, 0.0440, -0.0092, 0.0408],
    [0.336, 0.0252, 0.0350, 0.0232, 0.0380, -0.0081, 0.0416],
    [0.367, 0.0262, 0.0326, 0.0318, 0.0315, -0.0070, 0.0425],
    [0.392, 0.0278, 0.0318, 0.0378, 0.0290, -0.0074, 0.0439],
    [0.416, 0.0300, 0.0322, 0.0430, 0.0290, -0.0078, 0.0452],
    [0.441, 0.0330, 0.0338, 0.0485, 0.0300, -0.0082, 0.0466],
    [0.465, 0.0362, 0.0386, 0.0530, 0.0308, -0.0086, 0.0479],
    [0.490, 0.0402, 0.0424, 0.0560, 0.0332, -0.0090, 0.0493],
    [0.514, 0.0428, 0.0456, 0.0568, 0.0375, -0.0094, 0.0506],
    [0.539, 0.0452, 0.0480, 0.0560, 0.0450, -0.0098, 0.0520],
    [0.565, 0.0480, 0.0492, 0.0535, 0.0560, -0.0102, 0.0534],
];

/// Sideways place of the foot.
pub const FOOT_X: f64 = 0.0338;

/// Where the elbow lies between shoulder (0) and wrist (1): the upper arm is the longer part.
pub const ELBOW: f64 = 0.54;

/// Arm along `x` from the shoulder joint to the wrist: up, down, forwards and backwards from the
/// line between the joints. Biceps in front and triceps behind are fullest at different places,
/// the forearm is thickest below the elbow and turns into a flat wrist.
const ARM: [[f64; 5]; 20] = [
    [0.000, 0.0285, 0.0265, 0.0268, 0.0270],
    [0.080, 0.0282, 0.0258, 0.0262, 0.0270],
    [0.160, 0.0265, 0.0240, 0.0260, 0.0270],
    [0.216, 0.0244, 0.0235, 0.0250, 0.0262],
    [0.270, 0.0222, 0.0234, 0.0242, 0.0258],
    [0.324, 0.0205, 0.0232, 0.0238, 0.0260],
    [0.378, 0.0193, 0.0230, 0.0234, 0.0257],
    [0.432, 0.0183, 0.0229, 0.0224, 0.0249],
    [0.486, 0.0177, 0.0222, 0.0212, 0.0238],
    [0.540, 0.0179, 0.0218, 0.0204, 0.0232],
    [0.586, 0.0188, 0.0226, 0.0196, 0.0222],
    [0.632, 0.0192, 0.0229, 0.0191, 0.0218],
    [0.678, 0.0187, 0.0221, 0.0180, 0.0216],
    [0.724, 0.0180, 0.0206, 0.0165, 0.0211],
    [0.770, 0.0174, 0.0192, 0.0154, 0.0204],
    [0.816, 0.0167, 0.0178, 0.0149, 0.0195],
    [0.862, 0.0155, 0.0160, 0.0147, 0.0182],
    [0.908, 0.0140, 0.0142, 0.0148, 0.0168],
    [0.954, 0.0124, 0.0125, 0.0150, 0.0158],
    [1.000, 0.0108, 0.0112, 0.0154, 0.0156],
];

/// Position along an arm whose elbow is in its middle, for what is drawn on arms and sleeves.
pub fn even(t: f64) -> f64 {
    if t < ELBOW { 0.5 * t / ELBOW } else { 0.5 + 0.5 * (t - ELBOW) / (1.0 - ELBOW) }
}

/// Place of the arm in the picture of the skin, beside that of the neck: `t` and `k` as in
/// [`Figure::arm`].
fn arm_uv(t: f64, k: f64) -> [f32; 2] {
    [(ARM_AT + 0.25 * k / LIMB as f64) as f32, (0.03 + 0.94 * t) as f32]
}

/// Place of the torso in that picture: half way round from the front, and the position up the body.
pub fn torso_uv(a: f64, share: f64) -> [f32; 2] {
    [(0.01 + 0.58 * a / PI) as f32, (0.01 + 0.98 * (share - 0.56) / 0.44) as f32]
}

/// Place of the leg: half way round from the front, on both sides alike, and the position.
fn leg_uv(share: f64, k: f64) -> [f32; 2] {
    let a = (-54.0 + k * 360.0 / LIMB as f64).to_radians();
    [(0.61 + 0.11 * a.cos().clamp(-1.0, 1.0).acos() / PI) as f32, (0.01 + 0.98 * share / 0.60) as f32]
}

/// What a point of the picture of the skin shows.
pub enum Spot {
    /// Angle from the front (0) to the back (pi) and the position on the body.
    Torso(f64, f64),
    Leg(f64, f64),
    /// Once around from the inner front over the back, and shoulder (0) to wrist (1).
    Arm(f64, f64),
}

pub fn spot(u: f64, w: f64) -> Spot {
    let y = (w - 0.01) / 0.98;
    if u > ARM_AT - 0.005 {
        Spot::Arm((u - ARM_AT) / 0.25, (w - 0.03) / 0.94)
    } else if u > 0.60 {
        Spot::Leg((u - 0.61) / 0.11 * PI, y * 0.60)
    } else {
        Spot::Torso(((u - 0.01) / 0.58).clamp(0.0, 1.0) * PI, 0.56 + 0.44 * y)
    }
}

/// A place in that picture without any drawing.
const PLAIN: [f32; 2] = [0.725, 0.02];

/// Left edge of the arm in that picture.
pub const ARM_AT: f64 = 0.735;

/// Smooth curve through rising points, without overshoot.
fn bend(k: &[[f64; 2]], x: f64) -> f64 {
    let n = k.len();
    let i = k.windows(2).position(|w| x <= w[1][0]).unwrap_or(n - 2);
    let slope = |i: usize| (k[i + 1][1] - k[i][1]) / (k[i + 1][0] - k[i][0]);
    let at = |i: usize| if i == 0 { slope(0) } else if i == n - 1 { slope(n - 2) } else { 2.0 / (1.0 / slope(i - 1) + 1.0 / slope(i)) };
    let (h, t) = (k[i + 1][0] - k[i][0], (x - k[i][0]) / (k[i + 1][0] - k[i][0]));
    let (a, b) = (at(i) * h, at(i + 1) * h);
    let (y0, y1) = (k[i][1], k[i + 1][1]);
    y0 + t * (a + t * (3.0 * (y1 - y0) - 2.0 * a - b + t * (2.0 * (y0 - y1) + a + b)))
}

/// Fullness added to the front or the back of a form, in metres: a pair of soft mounds.
#[derive(Debug, Clone, Copy, Default)]
pub struct Swell {
    /// How far it stands out, and its fullest place: from the middle, and up.
    pub out: f64,
    pub x: f64,
    pub y: f64,
    /// Reach to the sides, up and down.
    pub wide: f64,
    pub up: f64,
    pub down: f64,
    /// Cloth spans the hollow in the middle: 0 skin, 1 a straight front.
    pub span: f64,
    /// 2 a soft bell, 4 a plate with a firm edge.
    pub firm: f64,
}

impl Swell {
    pub fn at(&self, x: f64, y: f64) -> f64 {
        if self.out <= 0.0 {
            return 0.0;
        }
        let bell = |d: f64| (-d.abs().powf(self.firm)).exp();
        let side = (x.abs() - self.x) / self.wide;
        let across = if side < 0.0 { mix(bell(side), 1.0, self.span) } else { bell(side) };
        self.out * across * bell((y - self.y) / if y > self.y { self.up } else { self.down })
    }
}

/// A closed outline that changes with height with what stands out of it, chest in front and seat
/// behind: the torso and everything worn over it.
#[derive(Debug, Clone)]
pub struct Form(pub Vec<[f64; 5]>, pub Swell, pub Swell);

impl Form {
    pub fn at(&self, a: f64, y: f64) -> Vec3 {
        let [_, w, zf, zb, n] = lookup(&self.0, y);
        let (s, c) = a.sin_cos();
        let mid = 0.5 * (zf + zb);
        let k = (s.abs().powf(n) + c.abs().powf(n)).powf(-1.0 / n);
        let x = w * s * k;
        v(x, y, mid + (if c > 0.0 { zf - mid } else { mid - zb }) * c * k + self.1.at(x, y) * ramp(0.05, 0.55, c) - self.2.at(x, y) * ramp(0.05, 0.55, -c))
    }

    /// The point pushed `off` out of the surface.
    pub fn off(&self, a: f64, y: f64, off: f64) -> Vec3 {
        let e = 0.004;
        let (da, dy) = (self.at(a + 0.02, y) - self.at(a - 0.02, y), self.at(a, y + e) - self.at(a, y - e));
        self.at(a, y) + da.cross(dy).normalized() * off
    }

    /// Angle whose point lies at sideways position `x`, on the front.
    pub fn angle(&self, x: f64, y: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, PI / 2.0);
        for _ in 0..30 {
            let m = 0.5 * (lo + hi);
            if self.at(m, y).x < x.abs() { lo = m } else { hi = m }
        }
        lo * x.signum()
    }
}

/// Every proportion on its own: 1 is the usual one, 1.1 is ten per cent more.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Metres from the floor to the crown of the head, without hair.
    pub height: f64,
    /// Heads in the height: 6.6 a teenager, 7.3 a tall man.
    pub heads: f64,
    /// 0 for a slim young woman, 1 for a young man.
    pub male: f64,
    /// Length of the legs; the torso makes up the difference.
    pub legs: f64,
    pub shoulders: f64,
    pub chest: f64,
    /// 1 the usual bust of a grown woman, 0 none, above 1 fuller. It goes with `male`.
    pub bust: f64,
    /// The same for the seat.
    pub glutes: f64,
    /// Trained muscles: 0 soft, 1 athletic, 2 very strong.
    pub muscle: f64,
    /// Made for grown-ups; teenagers keep a teenager's figure.
    pub adult: bool,
    pub waist: f64,
    pub hips: f64,
    /// Length and thickness of the arms.
    pub arms: f64,
    pub arm_width: f64,
    pub leg_width: f64,
    pub hands: f64,
    pub feet: f64,
    pub neck: f64,
}

impl Default for Shape {
    fn default() -> Self {
        Self { height: 1.58, heads: 6.6, male: 0.0, legs: 1.0, shoulders: 1.0, chest: 1.0, bust: 0.62, glutes: 0.55, muscle: 0.0, adult: false, waist: 1.01, hips: 0.97, arms: 1.0, arm_width: 1.0, leg_width: 1.0, hands: 1.0, feet: 1.0, neck: 1.0 }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Figure {
    pub shape: Shape,
    /// Head height, chin height and girth unit in metres.
    pub head: f64,
    pub chin: f64,
    pub girth: f64,
    pub male: f64,
    /// Heights of the landmarks in metres.
    marks: [[f64; 2]; 8],
}

impl Figure {
    pub fn new(shape: Shape) -> Self {
        let head = shape.height / shape.heads;
        let chin = shape.height - head;
        // Fewer heads mean a bigger head on a body that keeps its own proportions.
        let crotch = MARKS[3][1] / MARKS[7][1];
        let legs = (crotch * shape.legs).clamp(0.30, 0.72);
        let marks = MARKS.map(|[p, h]| {
            let h = h / MARKS[7][1];
            [p, chin * if h <= crotch { h / crotch * legs } else { legs + (h - crotch) / (1.0 - crotch) * (1.0 - legs) }]
        });
        let girth = 0.862 * shape.height * (6.9 / shape.heads).powf(0.45);
        Self { shape, head, chin, girth, male: shape.male, marks }
    }

    /// Height in metres of a position on the body (see [`MARKS`]).
    pub fn y(&self, share: f64) -> f64 {
        if share > 1.0 { self.chin + (share - 1.0) * self.chin } else { bend(&self.marks, share) }
    }

    /// Position on the body of a height in metres.
    pub fn share(&self, y: f64) -> f64 {
        if y > self.chin {
            return y / self.chin;
        }
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..40 {
            let m = 0.5 * (lo + hi);
            if bend(&self.marks, m) < y { lo = m } else { hi = m }
        }
        0.5 * (lo + hi)
    }

    pub fn g(&self, share: f64) -> f64 {
        share * self.girth
    }

    /// Where the head's own coordinates start: the chin is at `y = 0`, the spine at `z = -0.2`.
    pub fn head_at(&self, p: Vec3) -> Vec3 {
        v(p.x * self.head, self.chin + p.y * self.head, (p.z + NECK_Z) * self.head + self.g(HEAD_Z))
    }

    /// Half width, front and back of the neck, in the head's own coordinates, at the heights the
    /// head asks for.
    pub fn neck(&self) -> [[f64; 3]; 3] {
        let form = self.torso(0.0).0;
        let z = |z: f64| (z - self.g(HEAD_Z)) / self.head - NECK_Z;
        crate::head::NECK_AT.map(|y| { let [_, w, front, back, _] = lookup(&form, self.chin + y * self.head); // Its lower end lies inside the body.
            let k = if y < -0.15 { 0.80 } else { 0.985 };
            let mid = 0.5 * (front + back);
            [w * k / self.head, z(mid + (front - mid) * k), z(mid + (back - mid) * k)] })
    }

    /// The torso, `grow` larger all round.
    pub fn torso(&self, grow: f64) -> Form {
        let sh = self.shape;
        Form(
            TORSO[0]
                .iter()
                .zip(&TORSO[1])
                .map(|(f, m)| {
                    let r: Vec<f64> = f.iter().zip(m).map(|(f, m)| mix(*f, *m, self.male)).collect();
                    let near = |at: f64, wide: f64| (-((r[0] - at) / wide).powi(2)).exp();
                    let k = 1.0
                        + (sh.hips - 1.0) * near(0.59, 0.075)
                        + (sh.waist - 1.0) * near(0.755, 0.060)
                        + (sh.chest - 1.0) * near(0.865, 0.055)
                        + (sh.shoulders - 1.0) * near(0.930, 0.030)
                        + (sh.neck - 1.0) * ramp(0.955, 0.985, r[0])
                        // A trained back widens the ribs, the slope of the shoulders and the neck.
                        + sh.muscle * (0.045 * near(0.880, 0.050) + 0.070 * near(0.948, 0.018) + 0.035 * ramp(0.955, 0.985, r[0]) - 0.040 * near(0.745, 0.060))
                        // A full bust shows from the front too.
                        + 0.020 * (sh.bust.min(Self::fullest(&sh)) - 1.0).max(0.0) * (1.0 - self.male) * near(0.815, 0.045)
                        // A fuller seat comes with wider hips.
                        + 0.040 * (sh.glutes.min(Self::fullest(&sh)) - 1.0).max(0.0) * near(0.595, 0.070);
                    [self.y(r[0]), self.g(r[1]) * k + grow, self.g(r[2]) * (0.4 + 0.6 * k) + grow, self.g(r[3]) * (0.4 + 0.6 * k) - grow, r[4]]
                })
                .collect(),
            self.front(),
            self.seat(),
        )
    }

    /// Full figures belong to grown-ups: whatever is asked, a teenager or a figure with the
    /// proportions of one keeps a slight one.
    pub fn fullest(shape: &Shape) -> f64 {
        if shape.adult && shape.heads >= 6.8 && shape.height >= 1.50 { 3.0 } else { 0.70 }
    }

    /// What stands out in front: the bust, or the chest muscles of a man.
    pub(crate) fn front(&self) -> Swell {
        let (s, m) = (&self.shape, self.male);
        let size = s.bust.min(Self::fullest(s)) * (1.0 - m);
        // A smaller one is also a little narrower and flatter below, a large one rounder, wider
        // and lower.
        let (reach, more) = (mix(0.88, 1.0, size.min(1.0)), (size - 1.0).max(0.0));
        let row = |k: usize| mix(BUST[k], PECS[k], m);
        Swell {
            out: self.g(BUST[0] * size * (1.0 - 0.10 * more) + PECS[0] * s.muscle.powf(0.56) * m),
            x: self.g(row(1) + 0.0035 * more),
            y: self.y(row(2) - 0.0110 * more),
            wide: self.g(row(3) * reach * (1.0 + 0.13 * more)),
            up: self.g(row(4) * reach * (1.0 + 0.10 * more)),
            down: self.g(row(5) * reach * (1.0 + 0.30 * more)),
            span: mix(0.25 / (1.0 + more), 0.55, m),
            firm: mix(2.3 + 0.45 * more, 4.0, m),
        }
    }

    fn seat(&self) -> Swell {
        let s = &self.shape;
        let size = s.glutes.min(Self::fullest(s));
        let more = (size - 1.0).max(0.0);
        let [out, x, y, wide, up, down] = SEAT;
        Swell { out: self.g(out) * size, x: self.g(x + 0.002 * more), y: self.y(y), wide: self.g(wide) * (1.0 + 0.08 * more), up: self.g(up) * (1.0 + 0.08 * more), down: self.g(down) * (1.0 + 0.10 * more), span: 0.35, firm: 2.1 + 0.1 * more }
    }

    pub fn shoulder(&self) -> Vec3 {
        v(self.g(mix(0.0830, 0.1030, self.male)) * self.shape.shoulders, self.y(0.917), self.g(-0.0165))
    }

    pub fn arm_length(&self) -> f64 {
        self.girth * 0.338 * self.shape.arms
    }

    /// Point around the arm: `t` from shoulder to wrist (it may run past both), `k` in steps of
    /// the limb ring starting low at the front and turning backwards.
    pub fn arm(&self, t: f64, k: f64, grow: f64) -> Vec3 {
        let [_, high, low, fore, aft] = lookup(&ARM, t);
        let f = self.girth * mix(1.0, 1.09, self.male) * self.shape.arm_width;
        let a = (-54.0 - k * 360.0 / LIMB as f64).to_radians();
        let (up, front) = a.sin_cos();
        let (h, d) = (if up > 0.0 { high } else { low }, if front > 0.0 { fore } else { aft });
        // Shoulder cap, biceps in front, triceps behind and the thick upper part of the forearm.
        let near = |at: f64, wide: f64| (-((t - at) / wide).powi(2)).exp();
        let power = self.shape.muscle
            * (0.0028 * ramp(-0.10, 0.10, t) * (1.0 - ramp(0.72, 0.98, t))
                + 0.0044 * near(0.120, 0.120) * (0.70 + 0.30 * up)
                + 0.0054 * near(0.375, 0.130) * front.max(0.0).powf(0.7)
                + 0.0050 * near(0.300, 0.140) * (-front).max(0.0).powf(0.7)
                + 0.0036 * near(0.650, 0.095) * (0.75 + 0.25 * front.abs())
                - 0.0016 * near(0.525, 0.045));
        // On top the shoulder goes on down from the neck instead of standing up as a cap.
        let slope = 1.0 - mix(0.22, 0.15, self.male) * ramp(0.20, 0.0, t) * up.max(0.0);
        self.shoulder() + v(t * self.arm_length(), up * ((h + power) * f * slope + grow), front * ((d + power) * f + grow))
    }

    /// Point around the leg at height `y` in metres, `k` starting at the inner front and turning
    /// outwards.
    pub fn leg(&self, y: f64, k: f64, grow: f64) -> Vec3 {
        let share = self.share(y);
        let [_, inner, outer, fore, aft, z, x] = lookup(&LEG, share);
        let f = self.girth * mix(1.0, 1.06, self.male) * self.shape.leg_width;
        let a = (-54.0 + k * 360.0 / LIMB as f64).to_radians();
        let (out, front) = a.sin_cos();
        let (w, d) = (if out > 0.0 { outer } else { inner }, if front > 0.0 { fore } else { aft });
        let near = |at: f64, wide: f64| (-((share - at) / wide).powi(2)).exp();
        // Towards one of the four corners: the front of the thigh, the drop over the inner side of
        // the knee, and the two heads of the calf.
        let to = |x: f64, z: f64| ((out * x + front * z) / x.hypot(z)).max(0.0).powi(3);
        let power = self.shape.muscle * (0.0034 * near(0.490, 0.070) * to(0.7, 1.0) + 0.0030 * near(0.412, 0.026) * to(-1.0, 0.7) + 0.0044 * near(0.270, 0.045) * to(-0.6, -1.0) + 0.0036 * near(0.290, 0.045) * to(1.0, -0.6) + 0.0012 * near(0.300, 0.300));
        // The inner face of the shin bone is flat.
        let flat = 1.0 - 0.16 * near(0.200, 0.085) * to(-1.0, 1.0) - 0.12 * near(0.575, 0.045) * to(1.0, 1.0);
        // Fuller hips go over into fuller thighs without a step.
        let fuller = 0.0046 * (self.shape.glutes.min(Self::fullest(&self.shape)) - 1.0).max(0.0) * near(0.575, 0.105);
        let across = (x + 0.45 * fuller) * self.girth * mix(1.0, 1.04, self.male) + out * ((w + power + fuller) * f * flat + grow);
        // The seat runs on into the thigh.
        let seat = self.seat().at(across, y) * ramp(0.05, 0.55, -front);
        v(across, y, z * self.girth + front * ((d + power + 0.5 * fuller) * f * flat + grow) - seat)
    }

    pub fn bones(&self) -> Vec<Bone> {
        let mut b: Vec<Bone> = Vec::new();
        let mut add = |name: &str, parent: Option<&str>, at: Vec3| {
            let parent = parent.map(|p| b.iter().position(|x| x.name == p).expect("parent bone comes first"));
            b.push(Bone { name: name.into(), parent, at, human: true });
        };
        add("hips", None, v(0.0, self.y(0.640), self.g(-0.010)));
        add("spine", Some("hips"), v(0.0, self.y(0.695), self.g(-0.002)));
        add("chest", Some("spine"), v(0.0, self.y(0.780), self.g(-0.002)));
        add("upperChest", Some("chest"), v(0.0, self.y(0.865), self.g(-0.018)));
        add("neck", Some("upperChest"), v(0.0, self.y(0.960), self.g(-0.0280)));
        add("head", Some("neck"), v(0.0, self.chin + 0.12 * self.head, self.g(HEAD_Z - 0.004)));
        let (s, l) = (self.shoulder(), self.arm_length());
        for (side, x) in [("left", 1.0), ("right", -1.0)] {
            let n = |b: &str| format!("{side}{b}");
            let m = |p: Vec3| v(p.x * x, p.y, p.z);
            add(&n("Shoulder"), Some("upperChest"), v(self.g(0.018) * x, s.y, s.z));
            add(&n("UpperArm"), Some(&n("Shoulder")), m(s));
            add(&n("LowerArm"), Some(&n("UpperArm")), m(s + Vec3::X * (ELBOW * l)));
            add(&n("Hand"), Some(&n("LowerArm")), m(s + Vec3::X * l));
            for (f, name) in ["Index", "Middle", "Ring", "Little"].into_iter().enumerate() {
                let mut last = n("Hand");
                for (j, joint) in ["Proximal", "Intermediate", "Distal"].into_iter().enumerate() {
                    let bone = n(&format!("{name}{joint}"));
                    add(&bone, Some(&last), m(self.finger(f, [0.0, 0.45, 0.75][j])));
                    last = bone;
                }
            }
            let mut last = n("Hand");
            for (j, joint) in ["Metacarpal", "Proximal", "Distal"].into_iter().enumerate() {
                let bone = n(&format!("Thumb{joint}"));
                add(&bone, Some(&last), m(self.thumb([0.0, 0.40, 0.72][j])));
                last = bone;
            }
            let leg = |y: f64| {
                let [_, _, _, _, _, z, cx] = lookup(&LEG, y);
                v(cx * self.girth * mix(1.0, 1.04, self.male) * x, self.y(y), z * self.girth)
            };
            add(&n("UpperLeg"), Some("hips"), v(self.g(0.056) * x, self.y(0.612), self.g(-0.010)));
            add(&n("LowerLeg"), Some(&n("UpperLeg")), leg(0.367));
            add(&n("Foot"), Some(&n("LowerLeg")), leg(0.055));
            add(&n("Toes"), Some(&n("Foot")), v(self.g(FOOT_X) * mix(1.0, 1.04, self.male) * x, self.y(0.015), self.g(0.050)));
        }
        b
    }

    fn hand(&self) -> f64 {
        self.girth * mix(1.07, 1.20, self.male) * self.shape.hands
    }

    /// Centre line of finger `f` (0 index to 3 little), `t` from knuckle to tip.
    fn finger(&self, f: usize, t: f64) -> Vec3 {
        let h = self.hand();
        let wrist = self.shoulder() + Vec3::X * self.arm_length();
        let z = [0.0142, 0.0047, -0.0048, -0.0138][f];
        let len = [0.0485, 0.0540, 0.0500, 0.0385][f];
        let start = [0.0500, 0.0515, 0.0495, 0.0455][f];
        // Relaxed fingers bend a little down and fan out a little.
        wrist + v((start + len * t) * h, (0.001 - (0.005 + 0.002 * f as f64) * t * t) * h, (z * (1.0 + 0.24 * t) + 0.0012 * t) * h)
    }

    fn thumb(&self, t: f64) -> Vec3 {
        let h = self.hand();
        let wrist = self.shoulder() + Vec3::X * self.arm_length();
        wrist + v((0.0165 + 0.0335 * t) * h, (-0.003 - 0.009 * t) * h, (0.0135 + 0.0325 * t - 0.0080 * t * t) * h)
    }

    /// Bone weights from the position alone; it holds for the skin and for what is worn over it.
    pub fn skin_at(&self, bones: &[Bone], p: Vec3) -> Skin {
        let id = |n: &str| bones.iter().position(|b| b.name == n).expect("known bone") as u8;
        let side = if p.x < 0.0 { "right" } else { "left" };
        let limb = |n: &str| id(&format!("{side}{n}"));
        let (x, s, l) = (p.x.abs(), self.shoulder(), self.arm_length());
        let g = self.girth;
        // Chain along the spine, each joint a soft step.
        let spine = |y: f64| {
            let steps = [("hips", 0.0), ("spine", 0.670), ("chest", 0.760), ("upperChest", 0.850), ("neck", 0.968)];
            let mut w: Vec<(u8, f64)> = vec![(id("hips"), 1.0)];
            for (n, at) in &steps[1..] {
                let half = if *n == "neck" { 0.018 } else { 0.040 };
                let t = ramp(at - half, at + half, self.share(y));
                w.iter_mut().for_each(|e| e.1 *= 1.0 - t);
                w.push((id(n), t));
            }
            let t = ramp(0.0, 0.10, (y - self.chin) / self.head);
            w.iter_mut().for_each(|e| e.1 *= 1.0 - t);
            w.push((id("head"), t));
            w
        };
        let mut w = spine(p.y);
        if p.y > self.y(0.82) && p.y < self.y(1.0) && x > g * 0.03 {
            // Under the arm the cloth stays with the ribs, on top it follows the shoulder.
            let reach = 0.030 * g * (1.0 - ramp(self.y(0.872), self.y(0.935), p.y));
            // A wide step makes a round shoulder when the arm hangs.
            let arm = ramp(s.x - 0.034 * g + reach, s.x + 0.058 * g + reach, x);
            let clav = 0.7 * ramp(s.x - 0.060 * g, s.x - 0.005 * g, x) * ramp(self.y(0.86), self.y(0.92), p.y);
            w.iter_mut().for_each(|e| e.1 *= (1.0 - clav) * (1.0 - arm));
            w.push((limb("Shoulder"), clav * (1.0 - arm)));
            let fore = ramp(s.x + ELBOW * l - 0.032 * g, s.x + ELBOW * l + 0.032 * g, x);
            let hand = ramp(s.x + l - 0.010 * g, s.x + l + 0.012 * g, x);
            w.push((limb("UpperArm"), arm * (1.0 - fore)));
            w.push((limb("LowerArm"), arm * fore * (1.0 - hand)));
            w.push((limb("Hand"), arm * hand));
        }
        if p.y < self.y(0.66) {
            let leg = 1.0 - ramp(self.y(0.560), self.y(0.655), p.y + 0.2 * (g * 0.05 - x).max(0.0));
            let shin = 1.0 - ramp(self.y(0.345), self.y(0.390), p.y);
            let foot = 1.0 - ramp(self.y(0.045), self.y(0.075), p.y);
            let toes = ramp(self.g(0.050), self.g(0.070), p.z) * foot;
            // Both legs pull on the middle line between them, not on the thighs below it.
            let own = 0.5 + 0.5 * ramp(0.0, g * 0.02, x).max(ramp(self.y(0.545), self.y(0.505), p.y));
            w.iter_mut().for_each(|e| e.1 *= 1.0 - leg);
            w.push((limb("UpperLeg"), leg * (1.0 - shin) * own));
            let other = if p.x < 0.0 { "left" } else { "right" };
            w.push((id(&format!("{other}UpperLeg")), leg * (1.0 - shin) * (1.0 - own)));
            w.push((limb("LowerLeg"), leg * shin * (1.0 - foot)));
            w.push((limb("Foot"), leg * foot * (1.0 - toes)));
            w.push((limb("Toes"), leg * toes));
        }
        pack(w)
    }

    /// Rows of the torso from `low` to `high` (metres) with the hole for the arm, left half.
    /// `open` is the angle where the front edge starts, 0 for a closed front. Returns the vertex
    /// rows and the rim of the hole.
    pub fn torso_half(&self, m: &mut Mesh, form: &Form, ys: &[f64], open: impl Fn(f64) -> f64, uv: impl Fn(f64, f64) -> [f32; 2]) -> (Vec<Vec<u32>>, Vec<u32>) {
        let rows: Vec<Vec<u32>> = ys
            .iter()
            .map(|y| {
                let pts = (0..=HALF).map(|i| {
                    let mut a = PI * i as f64 / HALF as f64;
                    let start = open(*y);
                    if i < 6 {
                        a = mix(start, PI * 6.0 / HALF as f64, i as f64 / 6.0);
                    }
                    let mut p = form.at(a, *y);
                    if (i == 0 && start == 0.0) || i == HALF {
                        p.x = 0.0;
                    }
                    (p, uv(a, *y))
                });
                m.row(pts.collect::<Vec<_>>())
            })
            .collect();
        let hole = ys.iter().position(|y| (*y - self.y(ARM_ROWS[0])).abs() < 1e-9);
        let (c0, c1) = (6, 10);
        for j in 0..ys.len() - 1 {
            for i in 0..HALF {
                if hole.is_some_and(|h| (h..h + 6).contains(&j)) && (c0..c1).contains(&i) {
                    continue;
                }
                m.quad(rows[j][i], rows[j][i + 1], rows[j + 1][i + 1], rows[j + 1][i]);
            }
        }
        let mut rim = Vec::new();
        if let Some(h) = hole {
            rim.extend((c0..c1).map(|c| rows[h][c]));
            rim.extend((h..h + 6).map(|r| rows[r][c1]));
            rim.extend((c0 + 1..=c1).rev().map(|c| rows[h + 6][c]));
            rim.extend((h + 1..=h + 6).rev().map(|r| rows[r][c0]));
        }
        (rows, rim)
    }

    /// Heights of torso rows between two shares of the chin height; they include the arm rows.
    pub fn torso_rows(&self, low: f64, high: f64) -> Vec<f64> {
        const YS: [f64; 27] = [0.575, 0.587, 0.60, 0.615, 0.63, 0.645, 0.66, 0.675, 0.69, 0.705, 0.72, 0.734, 0.748, 0.766, 0.779, 0.792, 0.801, 0.810, 0.819, 0.828, 0.838, 0.850, 0.863, 0.960, 0.969, 0.980, 0.998];
        let mut ys: Vec<f64> = YS.iter().chain(&ARM_ROWS).copied().filter(|y| *y > low + 0.004 && *y < high - 0.003).collect();
        ys.extend([low, high]);
        ys.sort_by(f64::total_cmp);
        ys.iter().map(|y| self.y(*y)).collect()
    }

    /// The skin: one mesh from the neck to fingertips and, when `bare`, to the toes; otherwise it
    /// ends inside the shoe. `keep` drops what clothes hide. It ends in `collar`, the left half of a
    /// ring round the neck of the head from the front to the back: places, and which way the neck
    /// comes down there.
    pub fn skin(&self, bones: &[Bone], bare: bool, collar: &[[Vec3; 2]], keep: impl Fn(Vec3) -> bool) -> Mesh {
        let mut m = Mesh::default();
        const TOP: f64 = 0.9560;
        let ys = self.torso_rows(0.575, TOP);
        let mut form = self.torso(0.0);
        if crate::sculpt::Torso::own_chest(self) {
            form.1.out = 0.0;
        }
        let (rows, rim) = self.torso_half(&mut m, &form, &ys, |_| 0.0, |a, y| torso_uv(a, self.share(y)));
        // Torso and legs have their own places in the picture: the row between them is there twice.
        let hips: Vec<u32> = rows[0].iter().enumerate().map(|(i, k)| m.vert(m.pos[*k as usize], leg_uv(0.575, i as f64))).collect();
        const LEGS: [f64; 26] = [0.542, 0.532, 0.518, 0.50, 0.482, 0.465, 0.447, 0.43, 0.415, 0.40, 0.388, 0.376, 0.364, 0.352, 0.338, 0.320, 0.30, 0.28, 0.26, 0.235, 0.21, 0.18, 0.15, 0.12, 0.09, 0.065];
        let shin = self.legs_half(&mut m, &hips, &LEGS, |_| 0.0, |s, k| leg_uv(s, k * LIMB as f64));
        if bare {
            self.foot_mesh(&mut m, &shin);
        } else {
            for s in [0.045, 0.03] {
                let low: Vec<u32> = (0..LIMB).map(|k| m.vert(self.leg(self.y(s), k as f64, 0.0), leg_uv(s, k as f64))).collect();
                let high = m.pos.len() as u32 - 2 * LIMB as u32;
                let above: Vec<u32> = if s > 0.04 { shin.clone() } else { (high..high + LIMB as u32).collect() };
                m.stitch(&low, &above, true);
            }
        }
        // Arm and hand. The arm has its own place in the picture, so its ends are there twice, and
        // so is the line along its inner side where the picture closes.
        let mut low: Vec<u32> = (0..=LIMB).map(|k| m.vert(m.pos[rim[k % LIMB] as usize], arm_uv(0.0, k as f64))).collect();
        for t in [0.03, 0.06, 0.09, 0.12, 0.16, 0.21, 0.26, 0.31, 0.36, 0.41, 0.45, 0.48, 0.51, 0.54, 0.57, 0.60, 0.64, 0.69, 0.75, 0.81, 0.87, 0.93, 0.98] {
            let ring: Vec<u32> = (0..=LIMB).map(|k| m.vert(self.arm(t, (k % LIMB) as f64, 0.0), arm_uv(t, k as f64))).collect();
            m.stitch(&low, &ring, false);
            low = ring;
        }
        let low: Vec<u32> = low[..LIMB].iter().map(|i| m.vert(m.pos[*i as usize], PLAIN)).collect();
        let hand_from = m.pos.len();
        self.hand_mesh(&mut m, &low);
        let mut skins: Vec<Skin> = m.pos.iter().map(|p| self.skin_at(bones, *p)).collect();
        self.finger_skin(bones, &m, hand_from, &mut skins);
        m.skin = skins;
        self.round_shoulder(&mut m);
        self.round_seat(&mut m);
        let shown = |m: &Mesh, q: &[u32; 4]| q.iter().any(|i| keep(m.pos[*i as usize]));
        // The root of the neck grows out of the last rows, whether they show or not.
        let high = torso_uv(0.0, ARM_ROWS[6])[1] - 1e-5;
        m.quads = std::mem::take(&mut m.quads).into_iter().filter(|q| shown(&m, q) || q.iter().all(|i| { let u = m.uv[*i as usize]; u[0] < 0.6 && u[1] > high })).collect();
        let naked = keep(v(0.0, self.y(0.75), self.g(0.05)));
        for _ in 0..2 {
            // Down over the hips and out over the shoulder, so the net changes where nothing shows.
            m.refine(|m, q| q.iter().all(|i| {
                let i = *i as usize;
                match m.uv[i][0] { u if u < 0.6 => true, _ if !naked => false, u if u < 0.725 => m.pos[i].y > self.y(0.455), _ => m.pos[i].x > 0.0 && m.pos[i].x < self.shoulder().x + 0.30 * self.arm_length() && m.pos[i].y > self.y(0.80) }
            }));
        }
        self.root_of_neck(&mut m, bones, TOP, collar);
        crate::sculpt::Torso::new(self).carve(&mut m);
        m.quads = std::mem::take(&mut m.quads).into_iter().filter(|q| shown(&m, q)).collect();
        m.compact();
        let mut r = m.mirrored();
        let swap = |b: u8| {
            let n = &bones[b as usize].name;
            let other = if let Some(t) = n.strip_prefix("left") { format!("right{t}") } else if let Some(t) = n.strip_prefix("right") { format!("left{t}") } else { n.clone() };
            bones.iter().position(|x| x.name == other).expect("pair") as u8
        };
        r.skin.iter_mut().for_each(|s| s.iter_mut().for_each(|e| e.0 = swap(e.0)));
        m.append(&r);
        m
    }

    /// From the last row of the torso, at `top`, up to the neck of the head: every column leaves in
    /// the direction in which the body arrives and ends in that of the neck.
    fn root_of_neck(&self, m: &mut Mesh, bones: &[Bone], top: f64, collar: &[[Vec3; 2]]) {
        let torso = |uv: [f32; 2]| uv[0] < 0.6;
        let used: std::collections::HashSet<u32> = m.quads.iter().flatten().copied().collect();
        let row = |m: &Mesh, w: f32| {
            let mut row: Vec<u32> = used.iter().copied().filter(|i| { let u = m.uv[*i as usize]; torso(u) && (u[1] - w).abs() < 1e-5 }).collect();
            row.sort_by(|a, b| m.uv[*a as usize][0].total_cmp(&m.uv[*b as usize][0]));
            row
        };
        let w = torso_uv(0.0, top)[1];
        let last = row(m, w);
        if last.len() < 3 {
            return;
        }
        // The upper back is round before the neck begins.
        let edge: std::collections::HashSet<[u64; 3]> = last.iter().map(|i| m.pos[*i as usize].to_array().map(f64::to_bits)).collect();
        m.relax(40, |p| if edge.contains(&p.to_array().map(f64::to_bits)) { 0.0 } else { ramp(self.y(0.900), self.y(0.940), p.y) * ramp(self.g(-0.035), self.g(-0.055), p.z) });
        let below = used.iter().map(|i| m.uv[*i as usize]).filter(|u| torso(*u) && u[1] < w - 1e-5).map(|u| u[1]).fold(f32::MIN, f32::max);
        let below = row(m, below);
        let n = collar.len() - 1;
        let turn = |p: Vec3| p.x.max(0.0).atan2(p.z - self.g(NECK_MID));
        let around: Vec<f64> = collar.iter().map(|c| turn(c[0])).collect();
        const STEPS: usize = 7;
        let end = torso_uv(0.0, 0.984)[1];
        let mut low = last.clone();
        for step in 1..STEPS {
            let t = step as f64 / STEPS as f64;
            let next: Vec<u32> = last
                .iter()
                .map(|i| {
                    let (p, uv) = (m.pos[*i as usize], m.uv[*i as usize]);
                    let a = turn(p);
                    let k = around.windows(2).position(|w| a <= w[1]).unwrap_or(n - 1);
                    let f = ((a - around[k]) / (around[k + 1] - around[k])).clamp(0.0, 1.0);
                    let (q, down) = (collar[k][0].lerp(collar[k + 1][0], f), collar[k][1].lerp(collar[k + 1][1], f).normalized());
                    let from = below.iter().min_by(|a, b| { let d = |i: u32| (m.uv[i as usize][0] - uv[0]).abs(); d(**a).total_cmp(&d(**b)) }).map_or(p - Vec3::Y, |i| m.pos[*i as usize]);
                    let far = (q - p).len();
                    let (d0, d1) = ((p - from).normalized() * far, down * -far);
                    let (t2, t3) = (t * t, t * t * t);
                    let mut at = p * (2.0 * t3 - 3.0 * t2 + 1.0) + d0 * (t3 - 2.0 * t2 + t) + q * (3.0 * t2 - 2.0 * t3) + d1 * (t3 - t2);
                    if p.x == 0.0 {
                        at.x = 0.0;
                    }
                    let i = m.vert(at, [uv[0], (f64::from(uv[1]) + f64::from(end - uv[1]) * t) as f32]);
                    m.skin.push(self.skin_at(bones, at));
                    i
                })
                .collect();
            m.stitch(&low, &next, false);
            low = next;
        }
        let ring: Vec<u32> = collar.iter().enumerate().map(|(i, c)| { let at = m.vert(c[0], torso_uv(PI * i as f64 / n as f64, 0.984)); m.skin.push(self.skin_at(bones, c[0])); at }).collect();
        zip_open(m, &low, &ring, |m, i| turn(m.pos[i as usize]));
        let edge: std::collections::HashSet<[u64; 3]> = collar.iter().map(|c| c[0].to_array().map(f64::to_bits)).collect();
        m.relax(10, |p| if edge.contains(&p.to_array().map(f64::to_bits)) { 0.0 } else { ramp(self.y(0.940), self.y(0.955), p.y) * ramp(0.0, self.g(0.020), p.x) });
    }

    /// The armhole is cut square into the rows of the torso: even out the places and the weights
    /// around it, so chest, shoulder blade and arm run into each other.
    pub fn round_shoulder(&self, m: &mut Mesh) {
        let (s, g) = (self.shoulder(), self.girth);
        let soft = |p: Vec3| ramp(s.x - 0.050 * g, s.x - 0.022 * g, p.x.abs()) * (1.0 - ramp(s.x + 0.030 * g, s.x + 0.062 * g, p.x.abs())) * ramp(self.y(0.835), self.y(0.875), p.y);
        m.relax(6, soft);
    }

    /// Seat and thigh meet in a round fold, also where a full seat ends above a slim leg.
    pub fn round_seat(&self, m: &mut Mesh) {
        let mid = self.g(-0.020);
        m.relax(5, |p| ramp(self.y(0.480), self.y(0.530), p.y) * (1.0 - ramp(self.y(0.590), self.y(0.630), p.y)) * ramp(mid, mid - 0.030 * self.girth, p.z) * ramp(0.004 * self.girth, 0.020 * self.girth, p.x.abs()));
    }

    /// From the bottom of a torso, half a ring, down one leg. Heights are shares of the chin
    /// height; `uv` gets the height share and the way round. Returns the last ring.
    pub fn legs_half(&self, m: &mut Mesh, hips: &[u32], shares: &[f64], grow: impl Fn(f64) -> f64, uv: impl Fn(f64, f64) -> [f32; 2]) -> Vec<u32> {
        self.legs_as(m, hips, shares, |s, k| self.leg(self.y(s), k, grow(s)), uv)
    }

    /// The same with a leg of any shape: `at` gets the height share and the step of the ring.
    pub fn legs_as(&self, m: &mut Mesh, hips: &[u32], shares: &[f64], at: impl Fn(f64, f64) -> Vec3, uv: impl Fn(f64, f64) -> [f32; 2]) -> Vec<u32> {
        let (front, back) = (m.pos[hips[0] as usize], m.pos[hips[HALF] as usize]);
        let mut high = hips.to_vec();
        for (i, (t, drop)) in [(0.25, 0.022), (0.5, 0.030), (0.75, 0.022)].into_iter().enumerate() {
            high.push(m.vert(back.lerp(front, t) - Vec3::Y * self.y(drop), uv(self.share(front.y), (17 + i) as f64 / LIMB as f64)));
        }
        for s in shares {
            let low: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let mut p = at(*s, k as f64);
                    p.x = p.x.max(self.g(0.0015));
                    // The first ring still leans on the hips.
                    if *s > 0.51 {
                        p.y += self.y(0.020) * ((p.x / self.g(0.06)) - 1.0).max(0.0) * ramp(0.590, 0.525, *s);
                    }
                    m.vert(p, uv(*s, k as f64 / LIMB as f64))
                })
                .collect();
            m.stitch(&low, &high, true);
            high = low;
        }
        high
    }

    /// Height of the sole over the floor: that of a thin shoe.
    pub fn sole(&self) -> f64 {
        self.g(0.0085)
    }

    /// The bare foot grown from the last ring of the leg: rings that swing from level at the ankle
    /// round the heel to upright at the instep, run forward to the ball and split into five toes.
    fn foot_mesh(&self, m: &mut Mesh, shin: &[u32]) {
        let k = self.girth * mix(1.0, 1.08, self.male) * self.shape.feet;
        // From the instep on it is longer and a little wider; the ankle fits the leg.
        let ahead = |z: f64| 1.0 + 0.12 * ramp(0.0, 0.055, z);
        let floor = self.sole();
        let c = shin.iter().fold(Vec3::ZERO, |a, i| a + m.pos[*i as usize]) / LIMB as f64;
        let at = |x: f64, y: f64, z: f64| v(c.x + x * k * (0.5 + 0.5 * ahead(z)), floor + y * k, c.z + z * k * ahead(z));
        let ankle = (c.y - floor) / k;
        // A place on a ring: `x` from the inner side (-1) to the outer (1), `q` from the instep (0)
        // to the heel or the sole (1); it keeps the order of the ring of the leg.
        let place = |i: usize| {
            let a = (-54.0 + i as f64 * 360.0 / LIMB as f64).to_radians();
            (a.sin(), 0.5 - 0.5 * a.cos())
        };
        let soft = |x: f64, p: f64| x.signum() * x.abs().powf(p);
        // Over the instep, down from the ankle, and behind it round the heel to the sole: height and
        // depth of both ends of a ring, half widths inside and outside. The joints of the ankle
        // stand out a little on both sides, the inner one higher.
        const TURN: [[f64; 6]; 9] = [
            [-0.0025, 0.0205, 0.050, -0.0262, 0.0136, 0.0194],
            [-0.0055, 0.0222, 0.040, -0.0268, 0.0164, 0.0203],
            [-0.0085, 0.0240, 0.029, -0.0290, 0.0170, 0.0204],
            [-0.0110, 0.0258, 0.0170, -0.0318, 0.0164, 0.0194],
            [-0.0132, 0.0275, 0.0060, -0.0300, 0.0164, 0.0194],
            [-0.0152, 0.0292, 0.0, -0.0215, 0.0168, 0.0200],
            [-0.0172, 0.0310, 0.0, -0.0090, 0.0172, 0.0208],
            [-0.0192, 0.0332, 0.0, 0.0050, 0.0177, 0.0220],
            [-0.0212, 0.0360, 0.0, 0.0200, 0.0182, 0.0234],
        ];
        let mut high = shin.to_vec();
        for (j, [top, front, low, back, inner, outer]) in TURN.into_iter().enumerate() {
            let flat = ramp(2.0, 6.5, j as f64);
            let ring: Vec<u32> = (0..LIMB)
                .map(|i| {
                    let (x, q) = place(i);
                    let w = if x < 0.0 { inner } else { outer };
                    // The sole is flat, the instep a round ridge.
                    let d = mix(q, soft(2.0 * q - 1.0, 0.62) * 0.5 + 0.5, flat * ramp(0.3, 0.8, q));
                    m.vert(at(soft(x, mix(1.0, 0.88, flat)) * w, mix(ankle + top, low, d), mix(front, back, d)), PLAIN)
                })
                .collect();
            m.stitch(&ring, &high, true);
            high = ring;
        }
        // Instep to ball: depth, height of the back, its place sideways, half widths, and how much
        // the inner arch lifts.
        const BACK: [[f64; 6]; 5] = [
            [0.0440, 0.0362, -0.0022, 0.0198, 0.0258, 0.0060],
            [0.0525, 0.0312, -0.0036, 0.0214, 0.0267, 0.0042],
            [0.0610, 0.0268, -0.0050, 0.0236, 0.0276, 0.0018],
            [0.0700, 0.0228, -0.0065, 0.0250, 0.0276, 0.0002],
            [0.0770, 0.0196, -0.0080, 0.0252, 0.0262, 0.0000],
        ];
        let most = ankle - 0.004;
        for [z, tall, peak, inner, outer, arch] in BACK {
            let ring: Vec<u32> = (0..LIMB)
                .map(|i| {
                    let (x, q) = place(i);
                    let wide = soft(x, 0.80) * if x < 0.0 { inner } else { outer };
                    // Higher over the big toe than over the little one.
                    let tall = tall.min(most) * (1.0 - 0.34 * ((wide - peak) / outer).max(0.0).powi(2) - 0.10 * ((peak - wide) / inner).max(0.0).powi(2));
                    let up = 0.5 + 0.5 * soft(1.0 - 2.0 * q, 0.62);
                    let lift = arch * ramp(0.2, -0.9, x) * (1.0 - up);
                    // The ball runs in an arc: the little toe starts further back.
                    let slant = ramp(0.050, 0.077, z);
                    let back = slant * (0.0125 * ramp(-0.3, 1.0, x) + 0.0030 * ramp(-0.4, -1.0, x));
                    m.vert(at(wide, (tall * up).max(lift), z - back), PLAIN)
                })
                .collect();
            m.stitch(&ring, &high, true);
            high = ring;
        }
        // Eleven places over the toes and eleven under them, taken from the last ring by the way
        // across, and a zip between the two rings.
        let last: Vec<Vec3> = high.iter().map(|i| m.pos[*i as usize]).collect();
        let (left, right) = (last.iter().map(|p| p.x).fold(f64::MAX, f64::min), last.iter().map(|p| p.x).fold(f64::MIN, f64::max));
        // Shares of the width where one toe ends and the next begins.
        const SPLIT: [f64; 6] = [0.0, 0.335, 0.525, 0.700, 0.860, 1.0];
        let across = |j: usize| { let f = j / 2; if j % 2 == 0 { SPLIT[f] } else { 0.5 * (SPLIT[f] + SPLIT[f + 1]) } };
        let slant = |s: f64| 0.0800 - 0.0140 * ramp(0.32, 1.0, s) - 0.0020 * ramp(0.30, 0.0, s);
        let tall = |s: f64| mix(0.0172, 0.0120, ramp(0.15, 1.0, s)) * k;
        // Over the toes from the inner to the outer side, then back under them.
        let mut rim = Vec::new();
        for j in 0..22 {
            let (s, up) = if j < 11 { (across(j), true) } else { (across(21 - j), false) };
            let side = (0.5 - (s - 0.5).abs()).min(0.06) / 0.06;
            // A little lower between two toes.
            let web = if (j < 11 && j % 2 == 0) || (j >= 11 && j % 2 == 1) { 0.90 } else { 1.0 };
            let y = floor + tall(s) * if up { mix(0.62, 1.0, side) * web } else { mix(0.28, 0.0, side) };
            rim.push(m.vert(v(mix(left, right, s), y, c.z + (slant(s) * ahead(1.0) + 0.002) * k), PLAIN));
        }
        // The ring of the leg starts at the inner front and runs outwards over the top.
        let turn = |p: Vec3| {
            let (x, y) = ((p.x - left) / (right - left), (p.y - floor) / k);
            let top = y > 0.0065;
            // One full turn, starting low on the inner side.
            if top { 0.02 + 0.46 * x } else { 0.98 - 0.46 * x }
        };
        let first = (0..LIMB).min_by(|a, b| turn(last[*a]).total_cmp(&turn(last[*b]))).unwrap_or(0);
        let outer: Vec<u32> = (0..LIMB).map(|i| high[(first + i) % LIMB]).collect();
        zip(m, &rim, &outer, |m, i| turn(m.pos[i as usize]));
        let mids: Vec<u32> = (1..5)
            .map(|f| {
                let (a, b) = (m.pos[rim[2 * f] as usize], m.pos[rim[21 - 2 * f] as usize]);
                m.vert(a.lerp(b, 0.5) + Vec3::Z * (0.0008 * k), PLAIN)
            })
            .collect();
        for f in 0..5 {
            let (over, under) = (|j: usize| rim[2 * f + j], |j: usize| rim[21 - 2 * f - j]);
            let s = 0.5 * (SPLIT[f] + SPLIT[f + 1]);
            let half = 0.5 * (SPLIT[f + 1] - SPLIT[f]) * (right - left);
            let long = [0.0290, 0.0288, 0.0265, 0.0240, 0.0210][f] * ahead(1.0) * k;
            let r = [0.0090, 0.0058, 0.0055, 0.0052, 0.0050][f] * k;
            let from = v(mix(left, right, s), floor + 0.5 * tall(s), c.z + slant(s) * ahead(1.0) * k);
            // The big toe leans to the others, those lean back to it and bend down at their tips.
            let lean = [0.10, 0.02, -0.05, -0.12, -0.20][f];
            let line = |t: f64| from + v(lean * long * t, (r - 0.5 * tall(s)) * ramp(0.0, 0.8, t) + if f > 0 { 0.0022 * k * (PI * t).sin() } else { 0.0 }, long * t);
            let mut low: Vec<u32> = Vec::new();
            for (j, t) in [0.0, 0.14, 0.34, 0.54, 0.72, 0.86, 0.95, 1.0].into_iter().enumerate() {
                if j == 0 {
                    let (inner, outer) = (if f == 0 { None } else { Some(mids[f - 1]) }, if f == 4 { None } else { Some(mids[f]) });
                    // Round from the inner side over the top; the outermost sides have no web.
                    low.extend(inner);
                    low.extend([over(0), over(1), over(2)]);
                    low.extend(outer);
                    low.extend([under(2), under(1), under(0)]);
                    continue;
                }
                let tip = ((t - 0.62) / 0.38_f64).max(0.0);
                let round = (1.0 - 0.80 * tip * tip) * mix(1.0, 0.94, t) * if f > 0 { 1.0 - 0.10 * (PI * t).sin() } else { 1.0 };
                let (w, h) = (mix(half * 0.96, r * 1.12, ramp(0.0, 0.5, t)) * round, r * round * if f == 0 { 0.92 } else { 1.0 });
                let n = low.len();
                let ring: Vec<u32> = (0..n)
                    .map(|i| {
                        // Same places as on the rim: sides, top and bottom.
                        let a = if f == 0 { 202.5 - 45.0 * i as f64 - 45.0 + 22.5 } else { 180.0 - 45.0 * i as f64 };
                        let a = if n == 8 { a } else if f == 0 { [150.0, 90.0, 40.0, 0.0, -40.0, -90.0, -150.0][i] } else { [180.0, 140.0, 90.0, 30.0, -30.0, -90.0, -140.0][i] };
                        let (sn, cs) = f64::to_radians(a).sin_cos();
                        let p = line(t) + v(cs * w, sn * h, 0.0);
                        m.vert(v(p.x, p.y.max(floor), p.z), PLAIN)
                    })
                    .collect();
                m.stitch(&ring, &low, true);
                low = ring;
            }
            let turned: Vec<u32> = low.iter().rev().copied().collect();
            m.cap(&turned, PLAIN);
        }
    }

    /// Palm, four fingers and a thumb grown from the wrist ring.
    fn hand_mesh(&self, m: &mut Mesh, wrist: &[u32]) {
        let h = self.hand();
        let at = self.shoulder() + Vec3::X * self.arm_length();
        // Bottom runs from the thumb side to the little finger, then the top runs back.
        let place = |x: f64, wide: f64, thick: f64, k: usize| {
            let j = |j: usize| mix(1.0, -1.0, j as f64 / 8.0);
            let (z, y) = match k {
                17 => (1.10, 0.0),
                7 => (-1.10, 0.0),
                8..=16 => (j(16 - k), 1.0),
                _ => (j((k + 2) % LIMB), -1.0),
            };
            let round = (1.0 - 0.35 * z.abs().powi(3)).max(0.0);
            at + v(x * h, y * thick * round * h, z * wide * h)
        };
        let mut low = wrist.to_vec();
        let mut rows = Vec::new();
        for (x, wide, thick) in [(0.006, 0.0140, 0.0100), (0.016, 0.0165, 0.0098), (0.0255, 0.0184, 0.0092), (0.0375, 0.0190, 0.0082), (0.0465, 0.0185, 0.0072)] {
            let ring: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let mut p = place(x, wide, thick, k);
                    // Knuckles run in an arc, the little finger starts lower.
                    if x > 0.043 {
                        p.x -= 0.26 * (p.z - at.z - 0.002 * h).powi(2) / (0.02 * h);
                    }
                    m.vert(p, PLAIN)
                })
                .collect();
            rows.push(ring.clone());
            low = ring;
        }
        let all: Vec<Vec<u32>> = std::iter::once(wrist.to_vec()).chain(rows).collect();
        for j in 0..all.len() - 1 {
            for k in 0..LIMB {
                // The thumb grows out of four cells on the front.
                if (2..4).contains(&j) && (16..18).contains(&k) {
                    continue;
                }
                let n = (k + 1) % LIMB;
                m.quad(all[j][k], all[j][n], all[j + 1][n], all[j + 1][k]);
            }
        }
        let rim = [all[2][16], all[2][17], all[2][18], all[3][18], all[4][18], all[4][17], all[4][16], all[3][16]];
        let dir = (self.thumb(1.0) - self.thumb(0.0)).normalized();
        Self::digit(m, &rim, |t| self.thumb(t), dir, 0.0064 * h, &[0.22, 0.38, 0.52, 0.68, 0.80, 0.92, 1.0]);
        // Webs between the fingers.
        let mids: Vec<u32> = (1..4)
            .map(|i| {
                let (a, b) = (m.pos[low[16 - 2 * i] as usize], m.pos[low[(18 + 2 * i) % LIMB] as usize]);
                m.vert(a.lerp(b, 0.5) + Vec3::X * (0.001 * h), PLAIN)
            })
            .collect();
        for f in 0..4 {
            let j0 = 2 * f;
            let (front, back) = (if f == 0 { low[17] } else { mids[f - 1] }, if f == 3 { low[7] } else { mids[f] });
            let (b, t) = (|j: usize| low[(18 + j) % LIMB], |j: usize| low[16 - j]);
            let rim = [front, b(j0), b(j0 + 1), b(j0 + 2), back, t(j0 + 2), t(j0 + 1), t(j0)];
            let r = [0.0055, 0.0056, 0.0053, 0.0047][f] * h;
            Self::digit(m, &rim, |t| self.finger(f, t), Vec3::X, r, &[0.12, 0.38, 0.47, 0.56, 0.72, 0.80, 0.92, 1.0]);
        }
    }

    /// A finger from its rim to a rounded tip.
    fn digit(m: &mut Mesh, rim: &[u32], line: impl Fn(f64) -> Vec3, dir: Vec3, r: f64, ts: &[f64]) {
        // Turn from where the rim starts, square to the finger.
        let mid = rim.iter().fold(Vec3::ZERO, |a, i| a + m.pos[*i as usize]) / rim.len() as f64;
        let first = m.pos[rim[0] as usize] - mid;
        let side = (first - dir * first.dot(dir)).normalized();
        let up = dir.cross(side);
        let mut low = rim.to_vec();
        for t in ts {
            let tip = ((t - 0.80) / 0.20).max(0.0);
            let k = r * mix(1.06, 0.74, *t) * (1.0 - 0.60 * tip * tip);
            let ring: Vec<u32> = (0..8)
                .map(|i| {
                    let a = f64::from(i) * PI / 4.0;
                    m.vert(line(*t) + side * (a.cos() * k) + up * (a.sin() * k), PLAIN)
                })
                .collect();
            m.stitch(&low, &ring, true);
            low = ring;
        }
        m.cap(&low, PLAIN);
    }

    fn finger_skin(&self, bones: &[Bone], m: &Mesh, from: usize, skins: &mut [Skin]) {
        let id = |n: String| bones.iter().position(|b| b.name == n).expect("finger bone") as u8;
        let hand = id("leftHand".into());
        for (p, skin) in m.pos.iter().zip(skins).skip(from) {
            let p = *p;
            // Nearest of the five centre lines, and how far along it.
            let near = |line: &dyn Fn(f64) -> Vec3| {
                (0..=20).map(|k| f64::from(k) / 20.0).map(|t| ((line(t) - p).len(), t)).fold((f64::MAX, 0.0), |a, b| if b.0 < a.0 { b } else { a })
            };
            let mut best = (f64::MAX, 0.0, 0);
            for f in 0..5 {
                let (d, t) = if f == 4 { near(&|t| self.thumb(t)) } else { near(&|t| self.finger(f, t)) };
                if d < best.0 {
                    best = (d, t, f);
                }
            }
            let (_, t, f) = best;
            let name = ["Index", "Middle", "Ring", "Little", "Thumb"][f];
            let joints = if f == 4 { ["Metacarpal", "Proximal", "Distal"] } else { ["Proximal", "Intermediate", "Distal"] };
            let on = ramp(0.0, 0.10, t);
            let (a, b) = (ramp(0.38, 0.52, t), ramp(0.68, 0.82, t));
            let bone = |j: usize| id(format!("left{name}{}", joints[j]));
            *skin = pack(vec![(hand, 1.0 - on), (bone(0), on * (1.0 - a)), (bone(1), on * a * (1.0 - b)), (bone(2), on * b)]);
        }
    }
}

/// Triangles between two rings of different counts that start together and turn the same way, the
/// `low` one first as in [`Mesh::stitch`]. `at` gives the way round, 0 to 1.
fn zip(m: &mut Mesh, low: &[u32], high: &[u32], at: impl Fn(&Mesh, u32) -> f64) {
    let (a, b): (Vec<f64>, Vec<f64>) = (low.iter().map(|i| at(m, *i)).collect(), high.iter().map(|i| at(m, *i)).collect());
    let (mut i, mut j) = (0, 0);
    while i < low.len() || j < high.len() {
        let next = |x: &[f64], i: usize| if i + 1 < x.len() { x[i + 1] } else { 1.0 + x[0] };
        let (p, q) = (low[i % low.len()], high[j % high.len()]);
        if j == high.len() || (i < low.len() && next(&a, i) <= next(&b, j)) {
            m.tri(p, low[(i + 1) % low.len()], q);
            i += 1;
        } else {
            m.tri(p, high[(j + 1) % high.len()], q);
            j += 1;
        }
    }
}

/// The same between two open rows that both run from the front to the back.
fn zip_open(m: &mut Mesh, low: &[u32], high: &[u32], at: impl Fn(&Mesh, u32) -> f64) {
    let (mut i, mut j) = (0, 0);
    while i + 1 < low.len() || j + 1 < high.len() {
        let next = |m: &Mesh, x: &[u32], i: usize| if i + 1 < x.len() { at(m, x[i + 1]) } else { f64::MAX };
        if next(m, low, i) <= next(m, high, j) {
            m.tri(low[i], low[i + 1], high[j]);
            i += 1;
        } else {
            m.tri(low[i], high[j + 1], high[j]);
            j += 1;
        }
    }
}

/// Middle of the neck where the body goes over into it, front to back.
const NECK_MID: f64 = -0.026;

/// Rows of the hole for the arm.
pub const ARM_ROWS: [f64; 7] = [0.876, 0.890, 0.903, 0.916, 0.929, 0.941, 0.951];

/// Keep the four strongest weights and make them add up to one.
pub fn pack(mut w: Vec<(u8, f64)>) -> Skin {
    w.sort_by(|a, b| b.1.total_cmp(&a.1));
    w.truncate(4);
    let sum: f64 = w.iter().map(|e| e.1).sum();
    let mut out = [(0u8, 0.0f32); 4];
    for (o, e) in out.iter_mut().zip(&w) {
        if e.1 > 1e-4 {
            *o = (e.0, (e.1 / sum) as f32);
        }
    }
    let rest: f32 = 1.0 - out[1..].iter().map(|e| e.1).sum::<f32>();
    out[0].1 = rest;
    out
}
