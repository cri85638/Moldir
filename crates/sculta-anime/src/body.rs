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

/// Heights of the landmarks as shares of the whole figure, at 6.9 heads: what well-made anime
/// figures have in common is legs that take up more than half of it. The first number is the
/// position on the body every table and every garment uses: 0 floor, 0.367 knee, 0.575 crotch,
/// 0.755 waist, 0.917 shoulder, 1 chin.
const MARKS: [[f64; 2]; 8] = [[0.0, 0.0], [0.055, 0.060], [0.367, 0.320], [0.575, 0.507], [0.755, 0.680], [0.917, 0.803], [0.967, 0.834], [1.0, 0.855]];

/// `[position, half width, front, back, squareness]`, widths as shares of the girth. First a
/// slim young woman, then a young man.
const TORSO: [[[f64; 5]; 16]; 2] = [
    [
        [0.575, 0.1090, 0.0421, -0.0772, 2.25],
        [0.600, 0.1105, 0.0479, -0.0822, 2.2],
        [0.630, 0.1065, 0.0538, -0.0795, 2.15],
        [0.660, 0.0970, 0.0585, -0.0660, 2.1],
        [0.695, 0.0805, 0.0620, -0.0461, 2.05],
        [0.730, 0.0655, 0.0644, -0.0308, 2.05],
        [0.758, 0.0610, 0.0644, -0.0331, 2.05],
        [0.790, 0.0680, 0.0632, -0.0461, 2.1],
        [0.830, 0.0785, 0.0585, -0.0602, 2.15],
        [0.865, 0.0825, 0.0468, -0.0684, 2.2],
        [0.895, 0.0815, 0.0338, -0.0707, 2.25],
        [0.925, 0.0770, 0.0174, -0.0696, 2.3],
        [0.950, 0.0570, 0.0025, -0.0672, 2.2],
        [0.966, 0.0345, -0.0012, -0.0588, 2.0],
        [0.980, 0.0250, 0.0015, -0.0508, 2.0],
        [1.060, 0.0240, 0.0150, -0.0375, 2.0],
    ],
    [
        [0.575, 0.1075, 0.0455, -0.0676, 2.3],
        [0.600, 0.1060, 0.0514, -0.0747, 2.35],
        [0.630, 0.1015, 0.0562, -0.0735, 2.35],
        [0.660, 0.0965, 0.0597, -0.0676, 2.35],
        [0.695, 0.0900, 0.0609, -0.0604, 2.35],
        [0.730, 0.0865, 0.0621, -0.0557, 2.35],
        [0.758, 0.0880, 0.0633, -0.0569, 2.35],
        [0.790, 0.0930, 0.0640, -0.0616, 2.35],
        [0.830, 0.1015, 0.0615, -0.0700, 2.4],
        [0.865, 0.1065, 0.0540, -0.0747, 2.45],
        [0.895, 0.1070, 0.0440, -0.0759, 2.5],
        [0.925, 0.1020, 0.0305, -0.0735, 2.45],
        [0.950, 0.0800, 0.0130, -0.0705, 2.2],
        [0.966, 0.0470, 0.0075, -0.0628, 2.0],
        [0.980, 0.0292, 0.0070, -0.0548, 2.0],
        [1.060, 0.0280, 0.0215, -0.0405, 2.0],
    ],
];

/// The bust of a grown woman as shares of the girth: how far it stands out, how far from the
/// middle and how high it is fullest, how wide it is, and how far it runs up and down from there.
const BUST: [f64; 6] = [0.0225, 0.0380, 0.8240, 0.0310, 0.0400, 0.0215];
/// The chest muscles of a trained man and the seat of a grown woman, the same way.
const PECS: [f64; 6] = [0.0085, 0.0455, 0.8480, 0.0470, 0.0360, 0.0150];
const SEAT: [f64; 6] = [0.0125, 0.0450, 0.5830, 0.0430, 0.0600, 0.0540];

/// Leg from the ankle up: `[position, half width, half depth, centre depth, centre x]`.
const LEG: [[f64; 5]; 13] = [
    [0.040, 0.0160, 0.0235, -0.0200, FOOT_X],
    [0.075, 0.0150, 0.0215, -0.0235, 0.0342],
    [0.110, 0.0160, 0.0225, -0.0260, 0.0350],
    [0.155, 0.0195, 0.0255, -0.0285, 0.0362],
    [0.205, 0.0245, 0.0300, -0.0305, 0.0376],
    [0.250, 0.0278, 0.0338, -0.0300, 0.0390],
    [0.295, 0.0272, 0.0338, -0.0245, 0.0400],
    [0.340, 0.0246, 0.0308, -0.0140, 0.0405],
    [0.367, 0.0252, 0.0315, -0.0085, 0.0414],
    [0.400, 0.0277, 0.0336, -0.0062, 0.0432],
    [0.450, 0.0330, 0.0385, -0.0045, 0.0465],
    [0.510, 0.0424, 0.0470, -0.0085, 0.0520],
    [0.565, 0.0510, 0.0540, -0.0150, 0.0565],
];

/// Sideways place of the foot.
pub const FOOT_X: f64 = 0.0338;

/// Arm along `x` from the shoulder joint (0) to the wrist (1): half height, half depth.
const ARM: [[f64; 3]; 9] = [
    [0.00, 0.0255, 0.0265],
    [0.08, 0.0238, 0.0240],
    [0.22, 0.0200, 0.0208],
    [0.40, 0.0176, 0.0186],
    [0.50, 0.0165, 0.0180],
    [0.60, 0.0176, 0.0190],
    [0.72, 0.0165, 0.0178],
    [0.88, 0.0124, 0.0144],
    [1.00, 0.0106, 0.0136],
];

/// Place of the arm in the picture of the skin, beside that of the neck: `t` and `k` as in
/// [`Figure::arm`].
fn arm_uv(t: f64, k: f64) -> [f32; 2] {
    [(ARM_AT + 0.25 * k / LIMB as f64) as f32, (0.03 + 0.94 * t) as f32]
}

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
        Self { height: 1.58, heads: 6.6, male: 0.0, legs: 1.0, shoulders: 1.0, chest: 1.0, bust: 0.62, glutes: 0.55, muscle: 0.0, adult: false, waist: 1.04, hips: 0.97, arms: 1.0, arm_width: 1.0, leg_width: 1.0, hands: 1.0, feet: 1.0, neck: 1.0 }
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

    /// Half width, front and back of the neck below the jaw, in the head's own coordinates.
    pub fn neck(&self) -> [f64; 3] {
        let [_, w, front, back, _] = lookup(&self.torso(0.0).0, self.y(0.980));
        let z = |z: f64| (z - self.g(HEAD_Z)) / self.head - NECK_Z;
        [w / self.head, z(front), z(back)]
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
    fn front(&self) -> Swell {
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
        v(self.g(mix(0.0740, 0.0985, self.male)) * self.shape.shoulders, self.y(0.917), self.g(-0.0165))
    }

    pub fn arm_length(&self) -> f64 {
        self.girth * 0.334 * self.shape.arms
    }

    /// Point around the arm: `t` from shoulder to wrist (it may run past both), `k` in steps of
    /// the limb ring starting low at the front and turning backwards.
    pub fn arm(&self, t: f64, k: f64, grow: f64) -> Vec3 {
        let [_, h, d] = lookup(&ARM, t);
        let f = self.girth * mix(1.0, 1.25, self.male) * self.shape.arm_width;
        let a = (-54.0 - k * 360.0 / LIMB as f64).to_radians();
        let (up, front) = a.sin_cos();
        // Shoulder cap, biceps in front, triceps behind and the thick upper part of the forearm.
        let near = |at: f64, wide: f64| (-((t - at) / wide).powi(2)).exp();
        let power = self.shape.muscle
            * (0.0030 * ramp(-0.10, 0.10, t) * (1.0 - ramp(0.70, 0.98, t))
                + 0.0044 * near(0.120, 0.120) * (0.70 + 0.30 * up)
                + 0.0050 * near(0.350, 0.125) * front.max(0.0).powf(0.7)
                + 0.0046 * near(0.290, 0.140) * (-front).max(0.0).powf(0.7)
                + 0.0034 * near(0.625, 0.105) * (0.75 + 0.25 * front.abs())
                - 0.0016 * near(0.485, 0.045));
        // On top the shoulder goes on down from the neck instead of standing up as a cap.
        let slope = 1.0 - 0.34 * self.male * ramp(0.18, 0.0, t) * up.max(0.0);
        self.shoulder() + v(t * self.arm_length(), up * ((h + power) * f * slope + grow), front * ((d + power) * f + grow))
    }

    /// Point around the leg at height `y` in metres, `k` starting at the inner front and turning
    /// outwards.
    pub fn leg(&self, y: f64, k: f64, grow: f64) -> Vec3 {
        let [_, w, d, z, x] = lookup(&LEG, self.share(y));
        let f = self.girth * mix(1.0, 1.06, self.male) * self.shape.leg_width;
        let a = (-54.0 + k * 360.0 / LIMB as f64).to_radians();
        let near = |at: f64, wide: f64| (-((self.share(y) - at) / wide).powi(2)).exp();
        let power = self.shape.muscle * (0.0030 * near(0.470, 0.080) + 0.0032 * near(0.265, 0.050));
        // Fuller hips go over into fuller thighs without a step.
        let fuller = 0.0046 * (self.shape.glutes.min(Self::fullest(&self.shape)) - 1.0).max(0.0) * near(0.575, 0.105);
        let across = (x + 0.45 * fuller) * self.girth * mix(1.0, 1.02, self.male) + a.sin() * ((w + power + fuller) * f + grow);
        // The seat runs on into the thigh.
        let seat = self.seat().at(across, y) * ramp(0.05, 0.55, -a.cos());
        v(across, y, z * self.girth + a.cos() * ((d + power + 0.5 * fuller) * f + grow) - seat)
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
            add(&n("LowerArm"), Some(&n("UpperArm")), m(s + Vec3::X * (0.5 * l)));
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
                let [_, _, _, z, cx] = lookup(&LEG, y);
                v(cx * self.girth * mix(1.0, 1.02, self.male) * x, self.y(y), z * self.girth)
            };
            add(&n("UpperLeg"), Some("hips"), v(self.g(0.053) * x, self.y(0.612), self.g(-0.010)));
            add(&n("LowerLeg"), Some(&n("UpperLeg")), leg(0.367));
            add(&n("Foot"), Some(&n("LowerLeg")), leg(0.055));
            add(&n("Toes"), Some(&n("Foot")), v(self.g(FOOT_X) * mix(1.0, 1.02, self.male) * x, self.y(0.015), self.g(0.050)));
        }
        b
    }

    fn hand(&self) -> f64 {
        self.girth * mix(1.0, 1.15, self.male) * self.shape.hands
    }

    /// Centre line of finger `f` (0 index to 3 little), `t` from knuckle to tip.
    fn finger(&self, f: usize, t: f64) -> Vec3 {
        let h = self.hand();
        let wrist = self.shoulder() + Vec3::X * self.arm_length();
        let z = [0.0142, 0.0047, -0.0048, -0.0138][f];
        let len = [0.0485, 0.0540, 0.0500, 0.0385][f];
        let start = [0.0500, 0.0515, 0.0495, 0.0455][f];
        // Relaxed fingers bend a little down and fan out a little.
        wrist + v((start + len * t) * h, (0.001 - (0.005 + 0.002 * f as f64) * t * t) * h, (z * (1.0 + 0.44 * t) + 0.0012 * t) * h)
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
            let fore = ramp(s.x + 0.5 * l - 0.020 * g, s.x + 0.5 * l + 0.020 * g, x);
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
            // Both legs pull on the middle line.
            let own = 0.5 + 0.5 * ramp(0.0, g * 0.02, x);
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
        const YS: [f64; 23] = [0.575, 0.587, 0.60, 0.615, 0.63, 0.645, 0.66, 0.675, 0.69, 0.72, 0.748, 0.766, 0.779, 0.792, 0.806, 0.820, 0.834, 0.848, 0.862, 0.960, 0.969, 0.980, 0.998];
        let mut ys: Vec<f64> = YS.iter().chain(&ARM_ROWS).copied().filter(|y| *y > low + 0.004 && *y < high - 0.003).collect();
        ys.extend([low, high]);
        ys.sort_by(f64::total_cmp);
        ys.iter().map(|y| self.y(*y)).collect()
    }

    /// The skin: one mesh from the neck to fingertips and ankles. `keep` drops what clothes hide.
    pub fn skin(&self, bones: &[Bone], keep: impl Fn(Vec3) -> bool) -> Mesh {
        let mut m = Mesh::default();
        let flat = |_: f64, _: f64| [0.02, 0.02];
        // It ends inside the jaw, where the head brings its own neck; the top carries its shadow.
        let ys = self.torso_rows(0.575, 0.982);
        let (rows, rim) = self.torso_half(&mut m, &self.torso(0.0), &ys, |_| 0.0, |a, y| {
            let p = self.torso(0.0).at(a, y);
            crate::head::neck_uv(v(0.0, (y - self.chin) / self.head, (p.z - self.g(HEAD_Z)) / self.head - NECK_Z))
        });
        const LEGS: [f64; 20] = [0.542, 0.532, 0.518, 0.50, 0.482, 0.465, 0.43, 0.40, 0.382, 0.365, 0.348, 0.325, 0.29, 0.25, 0.21, 0.17, 0.13, 0.09, 0.055, 0.03];
        self.legs_half(&mut m, &rows[0], &LEGS, |_| 0.0, flat);
        // Arm and hand. The arm has its own place in the picture, so its ends are there twice, and
        // so is the line along its inner side where the picture closes.
        let mut low: Vec<u32> = (0..=LIMB).map(|k| m.vert(m.pos[rim[k % LIMB] as usize], arm_uv(0.0, k as f64))).collect();
        for t in [0.03, 0.065, 0.10, 0.15, 0.21, 0.26, 0.31, 0.36, 0.41, 0.46, 0.50, 0.54, 0.60, 0.70, 0.80, 0.90, 0.97] {
            let ring: Vec<u32> = (0..=LIMB).map(|k| m.vert(self.arm(t, (k % LIMB) as f64, 0.0), arm_uv(t, k as f64))).collect();
            m.stitch(&low, &ring, false);
            low = ring;
        }
        let low: Vec<u32> = low[..LIMB].iter().map(|i| m.vert(m.pos[*i as usize], [0.02, 0.02])).collect();
        let hand_from = m.pos.len();
        self.hand_mesh(&mut m, &low);
        let mut skins: Vec<Skin> = m.pos.iter().map(|p| self.skin_at(bones, *p)).collect();
        self.finger_skin(bones, &m, hand_from, &mut skins);
        m.skin = skins;
        m.quads.retain(|q| q.iter().any(|i| keep(m.pos[*i as usize])));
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

    /// From the bottom of a torso, half a ring, down one leg. Heights are shares of the chin
    /// height; `uv` gets the height share and the way round. Returns the last ring.
    pub fn legs_half(&self, m: &mut Mesh, hips: &[u32], shares: &[f64], grow: impl Fn(f64) -> f64, uv: impl Fn(f64, f64) -> [f32; 2]) -> Vec<u32> {
        let (front, back) = (m.pos[hips[0] as usize], m.pos[hips[HALF] as usize]);
        let mut high = hips.to_vec();
        for (i, (t, drop)) in [(0.25, 0.022), (0.5, 0.030), (0.75, 0.022)].into_iter().enumerate() {
            high.push(m.vert(back.lerp(front, t) - Vec3::Y * self.y(drop), uv(self.share(front.y), (17 + i) as f64 / LIMB as f64)));
        }
        for s in shares {
            let low: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let mut p = self.leg(self.y(*s), k as f64, grow(*s));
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
                    m.vert(p, [0.02, 0.02])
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
                m.vert(a.lerp(b, 0.5) + Vec3::X * (0.001 * h), [0.02, 0.02])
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
                    m.vert(line(*t) + side * (a.cos() * k) + up * (a.sin() * k), [0.02, 0.02])
                })
                .collect();
            m.stitch(&low, &ring, true);
            low = ring;
        }
        m.cap(&low, [0.02, 0.02]);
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
