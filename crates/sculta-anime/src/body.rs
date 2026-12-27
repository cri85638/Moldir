//! The figure: proportions, skeleton, and one continuous quad skin that opens into arms, legs and
//! five fingers. Metres, Y up, facing `+Z`, arms straight out (the pose rigs are built in).

use crate::mesh::Far;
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

/// Heights of the landmarks as shares of the whole figure, at 6.9 heads, where they lie on the
/// bodies in [`crate::bodies`]: long shins and the crotch above the middle. The first number
/// is the position on the body every table and every garment uses: 0 floor, 0.367 knee, 0.575
/// crotch, 0.755 waist, 0.917 shoulder, 1 chin.
const MARKS: [[f64; 2]; 8] = [[0.0, 0.0], [0.055, 0.0655], [0.367, 0.3250], [0.575, 0.5140], [0.755, 0.6680], [0.917, 0.8030], [0.967, 0.8340], [1.0, 0.8550]];

/// `[position, half width, front, back, squareness]`, widths as shares of the girth. First a
/// woman, then a man, measured on the bodies in [`crate::bodies`] without bust and seat.
const TORSO: [[[f64; 5]; 16]; 2] = [
    [
        [0.575, 0.1121, 0.0460, -0.0538, 2.30],
        [0.600, 0.1117, 0.0445, -0.0616, 2.45],
        [0.630, 0.1059, 0.0504, -0.0717, 2.65],
        [0.660, 0.0962, 0.0587, -0.0731, 2.90],
        [0.695, 0.0838, 0.0669, -0.0514, 2.80],
        [0.730, 0.0707, 0.0701, -0.0351, 2.30],
        [0.758, 0.0651, 0.0706, -0.0284, 2.35],
        [0.790, 0.0704, 0.0705, -0.0366, 2.20],
        [0.830, 0.0809, 0.0687, -0.0495, 2.65],
        [0.865, 0.0794, 0.0584, -0.0583, 2.80],
        [0.895, 0.0783, 0.0441, -0.0604, 2.65],
        [0.925, 0.0801, 0.0280, -0.0543, 2.75],
        [0.950, 0.0645, 0.0061, -0.0511, 1.90],
        [0.966, 0.0402, 0.0025, -0.0490, 2.20],
        [0.980, 0.0274, 0.0024, -0.0476, 2.00],
        [1.060, 0.0242, 0.0150, -0.0375, 2.00],
    ],
    [
        [0.575, 0.1036, 0.0379, -0.0640, 3.00],
        [0.600, 0.1027, 0.0389, -0.0716, 3.00],
        [0.630, 0.0999, 0.0445, -0.0781, 2.65],
        [0.660, 0.0936, 0.0507, -0.0769, 2.60],
        [0.695, 0.0855, 0.0541, -0.0655, 2.90],
        [0.730, 0.0801, 0.0547, -0.0579, 2.45],
        [0.758, 0.0762, 0.0566, -0.0555, 2.45],
        [0.790, 0.0797, 0.0561, -0.0599, 2.40],
        [0.830, 0.0881, 0.0550, -0.0664, 2.45],
        [0.865, 0.0961, 0.0468, -0.0693, 2.60],
        [0.895, 0.1023, 0.0367, -0.0686, 2.30],
        [0.925, 0.1029, 0.0245, -0.0607, 2.35],
        [0.950, 0.0828, 0.0054, -0.0548, 1.90],
        [0.966, 0.0546, 0.0020, -0.0531, 2.20],
        [0.980, 0.0350, 0.0040, -0.0498, 2.00],
        [1.060, 0.0286, 0.0215, -0.0405, 2.00],
    ],
];

/// The bust of a grown woman as shares of the girth: how far it stands out, how far from the
/// middle and how high it is fullest, how wide it is, and how far it runs up and down from there.
const BUST: [f64; 6] = [0.0235, 0.0420, 0.8520, 0.0320, 0.0400, 0.0300];
/// The chest muscles of a trained man and the seat of a grown woman, the same way.
const PECS: [f64; 6] = [0.0055, 0.0440, 0.8480, 0.0480, 0.0600, 0.0210];
const SEAT: [f64; 6] = [0.0125, 0.0450, 0.5830, 0.0430, 0.0600, 0.0540];

/// Leg from the ankle up, measured from the straight line between the joints:
/// `[position, inwards, outwards, forwards, backwards, depth of the line, its place sideways]`,
/// a woman's and a man's.
/// The calf hangs behind that line and is fullest above its middle, higher outside than inside;
/// the shin is nearly straight in front, and the thigh lies ahead of it.
const LEG: [[[f64; 7]; 20]; 2] = [
    [
        [0.030, 0.0145, 0.0172, 0.0200, 0.0285, -0.0339, 0.0333],
        [0.055, 0.0146, 0.0172, 0.0195, 0.0290, -0.0325, 0.0340],
        [0.086, 0.0158, 0.0179, 0.0177, 0.0304, -0.0307, 0.0348],
        [0.117, 0.0163, 0.0202, 0.0147, 0.0346, -0.0291, 0.0356],
        [0.149, 0.0179, 0.0233, 0.0129, 0.0405, -0.0274, 0.0365],
        [0.180, 0.0206, 0.0270, 0.0127, 0.0472, -0.0259, 0.0372],
        [0.211, 0.0242, 0.0312, 0.0133, 0.0536, -0.0244, 0.0379],
        [0.242, 0.0268, 0.0341, 0.0142, 0.0584, -0.0230, 0.0386],
        [0.273, 0.0275, 0.0355, 0.0158, 0.0612, -0.0215, 0.0393],
        [0.305, 0.0258, 0.0340, 0.0180, 0.0570, -0.0200, 0.0401],
        [0.336, 0.0235, 0.0306, 0.0201, 0.0481, -0.0185, 0.0408],
        [0.367, 0.0262, 0.0274, 0.0283, 0.0405, -0.0169, 0.0416],
        [0.392, 0.0282, 0.0275, 0.0358, 0.0379, -0.0162, 0.0429],
        [0.416, 0.0320, 0.0305, 0.0388, 0.0363, -0.0157, 0.0444],
        [0.441, 0.0345, 0.0357, 0.0434, 0.0407, -0.0152, 0.0459],
        [0.465, 0.0353, 0.0419, 0.0474, 0.0439, -0.0148, 0.0474],
        [0.490, 0.0374, 0.0478, 0.0514, 0.0475, -0.0143, 0.0490],
        [0.514, 0.0419, 0.0530, 0.0550, 0.0514, -0.0138, 0.0505],
        [0.539, 0.0456, 0.0566, 0.0575, 0.0533, -0.0133, 0.0521],
        [0.565, 0.0481, 0.0579, 0.0588, 0.0535, -0.0128, 0.0537],
    ],
    [
        [0.030, 0.0160, 0.0195, 0.0240, 0.0275, -0.0475, 0.0328],
        [0.055, 0.0162, 0.0198, 0.0250, 0.0278, -0.0453, 0.0337],
        [0.086, 0.0172, 0.0210, 0.0256, 0.0284, -0.0428, 0.0347],
        [0.117, 0.0184, 0.0241, 0.0221, 0.0334, -0.0406, 0.0357],
        [0.149, 0.0195, 0.0279, 0.0199, 0.0407, -0.0383, 0.0366],
        [0.180, 0.0220, 0.0325, 0.0195, 0.0480, -0.0362, 0.0375],
        [0.211, 0.0252, 0.0374, 0.0198, 0.0547, -0.0342, 0.0383],
        [0.242, 0.0279, 0.0417, 0.0207, 0.0593, -0.0322, 0.0391],
        [0.273, 0.0292, 0.0438, 0.0223, 0.0604, -0.0302, 0.0400],
        [0.305, 0.0279, 0.0417, 0.0239, 0.0556, -0.0281, 0.0408],
        [0.336, 0.0258, 0.0376, 0.0262, 0.0463, -0.0260, 0.0417],
        [0.367, 0.0282, 0.0345, 0.0346, 0.0403, -0.0238, 0.0426],
        [0.392, 0.0277, 0.0334, 0.0377, 0.0376, -0.0232, 0.0441],
        [0.416, 0.0329, 0.0351, 0.0409, 0.0372, -0.0228, 0.0456],
        [0.441, 0.0363, 0.0382, 0.0448, 0.0407, -0.0223, 0.0471],
        [0.465, 0.0382, 0.0416, 0.0482, 0.0433, -0.0218, 0.0487],
        [0.490, 0.0409, 0.0442, 0.0519, 0.0464, -0.0213, 0.0503],
        [0.514, 0.0446, 0.0468, 0.0553, 0.0500, -0.0208, 0.0518],
        [0.539, 0.0469, 0.0483, 0.0567, 0.0522, -0.0203, 0.0534],
        [0.565, 0.0480, 0.0484, 0.0576, 0.0515, -0.0198, 0.0550],
    ],
];

/// Sideways place of the foot.
pub const FOOT_X: f64 = 0.0338;

/// Where the elbow lies between shoulder (0) and wrist (1).
pub const ELBOW: f64 = 0.49;

/// Arm along `x` from the shoulder joint to the wrist: up, down, forwards and backwards from the
/// line between the joints. Biceps in front and triceps behind are fullest at different places,
/// the forearm is thickest below the elbow and turns into a flat wrist.
const ARM: [[[f64; 5]; 20]; 2] = [
    [
        [0.000, 0.0184, 0.0322, 0.0288, 0.0242],
        [0.080, 0.0184, 0.0322, 0.0288, 0.0242],
        [0.160, 0.0184, 0.0322, 0.0288, 0.0242],
        [0.216, 0.0184, 0.0309, 0.0280, 0.0229],
        [0.270, 0.0181, 0.0275, 0.0265, 0.0208],
        [0.324, 0.0177, 0.0247, 0.0253, 0.0190],
        [0.378, 0.0177, 0.0217, 0.0243, 0.0180],
        [0.432, 0.0166, 0.0190, 0.0233, 0.0189],
        [0.486, 0.0152, 0.0176, 0.0217, 0.0221],
        [0.540, 0.0182, 0.0193, 0.0183, 0.0237],
        [0.586, 0.0207, 0.0213, 0.0178, 0.0247],
        [0.632, 0.0219, 0.0218, 0.0209, 0.0243],
        [0.678, 0.0208, 0.0207, 0.0209, 0.0233],
        [0.724, 0.0191, 0.0186, 0.0201, 0.0221],
        [0.770, 0.0170, 0.0164, 0.0184, 0.0208],
        [0.816, 0.0147, 0.0141, 0.0165, 0.0195],
        [0.862, 0.0136, 0.0123, 0.0153, 0.0184],
        [0.908, 0.0129, 0.0106, 0.0145, 0.0174],
        [0.954, 0.0114, 0.0103, 0.0157, 0.0171],
        [1.000, 0.0102, 0.0149, 0.0231, 0.0175],
    ],
    [
        [0.000, 0.0215, 0.0318, 0.0343, 0.0255],
        [0.080, 0.0215, 0.0318, 0.0343, 0.0255],
        [0.160, 0.0215, 0.0318, 0.0343, 0.0255],
        [0.216, 0.0216, 0.0309, 0.0333, 0.0238],
        [0.270, 0.0215, 0.0285, 0.0316, 0.0217],
        [0.324, 0.0214, 0.0261, 0.0295, 0.0203],
        [0.378, 0.0207, 0.0239, 0.0270, 0.0186],
        [0.432, 0.0194, 0.0222, 0.0246, 0.0214],
        [0.486, 0.0217, 0.0221, 0.0231, 0.0245],
        [0.540, 0.0252, 0.0235, 0.0205, 0.0282],
        [0.586, 0.0259, 0.0238, 0.0235, 0.0297],
        [0.632, 0.0253, 0.0227, 0.0252, 0.0296],
        [0.678, 0.0234, 0.0210, 0.0248, 0.0286],
        [0.724, 0.0213, 0.0187, 0.0232, 0.0266],
        [0.770, 0.0193, 0.0158, 0.0211, 0.0242],
        [0.816, 0.0173, 0.0130, 0.0190, 0.0217],
        [0.862, 0.0152, 0.0109, 0.0168, 0.0202],
        [0.908, 0.0135, 0.0103, 0.0160, 0.0189],
        [0.954, 0.0118, 0.0106, 0.0160, 0.0176],
        [1.000, 0.0104, 0.0157, 0.0229, 0.0179],
    ],
];

/// Position along an arm whose elbow is in its middle, for what is drawn on arms and sleeves.
pub fn even(t: f64) -> f64 {
    if t < ELBOW { 0.5 * t / ELBOW } else { 0.5 + 0.5 * (t - ELBOW) / (1.0 - ELBOW) }
}

/// Place of the arm in the picture of the skin, beside that of the neck: `t` and `k` as in
/// [`Figure::arm`].
fn arm_uv(t: f64, k: f64) -> [f32; 2] {
    [(ARM_AT + ROUND * k / LIMB as f64) as f32, (0.38 + 0.60 * t) as f32]
}

/// How wide the half torso lies in it.
const WIDE: f64 = 0.43;

/// Place of the torso in that picture: half way round from the front, and the position up the body.
pub fn torso_uv(a: f64, share: f64) -> [f32; 2] {
    [(0.01 + WIDE * a / PI) as f32, (0.01 + 0.98 * (share - 0.56) / 0.44) as f32]
}

/// Place of the leg: once around from the inner side over the front, in steps of its ring, and the
/// position.
fn leg_uv(share: f64, k: f64) -> [f32; 2] {
    [(LEG_AT + ROUND * k / LIMB as f64) as f32, (0.19 + 0.80 * share / 0.60) as f32]
}

/// Left edge of the leg in that picture.
const LEG_AT: f64 = 0.465;
/// How wide a limb lies in it. Faces that close the ring reach a little further.
const ROUND: f64 = 0.232;

/// Places of hand, thumb and foot in that picture, seen from above and from below: left, bottom,
/// width and height. All lie along their length.
const ENDS: [[f64; 4]; 6] = [
    [0.740, 0.255, 0.240, 0.090],
    [0.740, 0.153, 0.240, 0.090],
    [0.740, 0.022, 0.114, 0.118],
    [0.866, 0.022, 0.114, 0.118],
    [0.470, 0.014, 0.115, 0.150],
    [0.595, 0.014, 0.115, 0.150],
];

/// What a point of the picture of the skin shows.
pub enum Spot {
    /// Angle from the front (0) to the back (pi), on a leg either way round, and the position on the
    /// body.
    Torso(f64, f64),
    Leg(f64, f64),
    /// Once around from the inner front over the back, and shoulder (0) to wrist (1).
    Arm(f64, f64),
    /// Hands and feet, which bring their colours along.
    End,
}

/// Whether a place in the picture lies on a hand: its back (true) or its palm.
pub fn hand_side(u: f64, w: f64) -> Option<bool> {
    (0..4).find(|k| { let [x, y, a, b] = ENDS[*k]; (x - 0.003..x + a + 0.003).contains(&u) && (y - 0.003..y + b + 0.003).contains(&w) }).map(|k| k % 2 == 0)
}

pub fn spot(u: f64, w: f64) -> Spot {
    if u > ARM_AT - 0.005 {
        if w < 0.36 { Spot::End } else { Spot::Arm((u - ARM_AT) / ROUND, (w - 0.38) / 0.60) }
    } else if u > LEG_AT - 0.010 {
        let a = (u - LEG_AT) / ROUND * 2.0 * PI - 0.5 * PI;
        if w < 0.175 { Spot::End } else { Spot::Leg(a.cos().clamp(-1.0, 1.0).acos(), (w - 0.19) / 0.80 * 0.60) }
    } else {
        Spot::Torso(((u - 0.01) / WIDE).clamp(0.0, 1.0) * PI, 0.56 + 0.44 * (w - 0.01) / 0.98)
    }
}

/// A triangle of the skin in its picture: at each corner the place there, the colour against the
/// plain one, and the place on the finished body it comes from, in shares of its height from the
/// sole to the foot of the neck.
#[derive(Debug, Clone)]
pub struct Patch {
    pub uv: [[f32; 2]; 3],
    pub tone: [[f32; 3]; 3],
    pub at: [Vec3; 3],
    pub nail: bool,
}

/// The toes from the big one to the little one, as their bones are called.
const TOE_NAMES: [&str; 5] = ["Big", "Second", "Middle", "Fourth", "Little"];
/// Where they bend on the finished bodies, a woman's and a man's, see [`crate::bodies`].
const TOES: [[[f64; 3]; 5]; 2] = [
    [[0.0210, 0.0100, 0.0530], [0.0315, 0.0105, 0.0545], [0.0403, 0.0095, 0.0530], [0.0485, 0.0085, 0.0495], [0.0560, 0.0075, 0.0450]],
    [[0.0195, 0.0095, 0.0640], [0.0305, 0.0100, 0.0655], [0.0400, 0.0090, 0.0640], [0.0490, 0.0080, 0.0600], [0.0572, 0.0072, 0.0545]],
];
/// Where the whole foot bends.
const BALL: [[f64; 3]; 2] = [[0.0370, 0.0110, 0.0400], [0.0375, 0.0105, 0.0490]];
/// How much of the turn of a hand the middle of the forearm takes along.
const TWIST: f64 = 0.55;

/// Marks a point that has no place in that picture yet.
const PLAIN: [f32; 2] = [-1.0, -1.0];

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
    /// How much rounder than a soft bell: 0 the bell, more fills its slopes so it ends in a cap.
    pub round: f64,
}

impl Swell {
    pub fn at(&self, x: f64, y: f64) -> f64 {
        if self.out <= 0.0 {
            return 0.0;
        }
        let bell = |d: f64| (-d.abs().raised(self.firm)).exp();
        let side = (x.abs() - self.x) / self.wide;
        let across = if side < 0.0 { mix(bell(side), 1.0, self.span) } else { bell(side) };
        self.out * fuller(across * bell((y - self.y) / if y > self.y { self.up } else { self.down }), self.round)
    }
}

/// Fills the slopes of a mound, 0 at its edge and 1 on top. A form that is only pulled forwards
/// becomes a cone; one that grows as a body does gets rounder with its size.
fn fuller(high: f64, round: f64) -> f64 {
    1.0 - (1.0 - high.clamp(0.0, 1.0)).raised(1.0 + round)
}

/// A closed outline that changes with height with what stands out of it, chest in front, seat
/// behind and a belly: the torso and everything worn over it.
#[derive(Debug, Clone)]
pub struct Form(pub Vec<[f64; 5]>, pub Swell, pub Swell, pub Swell, pub Option<std::sync::Arc<crate::drape::Cover>>);

impl Form {
    pub fn at(&self, a: f64, y: f64) -> Vec3 {
        let p = self.drawn(a, y);
        match &self.4 {
            Some(c) => c.at(c.way(p), y).lerp(p, c.high(y)),
            None => p,
        }
    }

    /// As the table has it, without a [`Cover`](crate::drape::Cover).
    fn drawn(&self, a: f64, y: f64) -> Vec3 {
        let [_, w, zf, zb, n] = lookup(&self.0, y);
        let (s, c) = a.sin_cos();
        let mid = 0.5 * (zf + zb);
        let k = (s.abs().raised(n) + c.abs().raised(n)).raised(-1.0 / n);
        let x = w * s * k;
        v(x, y, mid + (if c > 0.0 { zf - mid } else { mid - zb }) * c * k + (self.1.at(x, y) + self.3.at(x, y)) * ramp(0.05, 0.55, c) - self.2.at(x, y) * ramp(0.05, 0.55, -c))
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
    /// How much the bust of a grown woman swings: 0 not at all, 1 a little, as it does.
    pub sway: f64,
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
        Self { height: 1.58, heads: 6.6, male: 0.0, legs: 1.0, shoulders: 1.0, chest: 1.0, bust: 0.62, glutes: 0.55, muscle: 0.0, sway: 1.0, adult: false, waist: 1.01, hips: 0.97, arms: 1.0, arm_width: 1.0, leg_width: 1.0, hands: 1.0, feet: 1.0, neck: 1.0 }
    }
}

impl Shape {
    /// The measures with the range in which a body stays a well made one. Taken from finished
    /// bodies: over all their builds bones differ by a few hundredths, flesh by up to a quarter.
    pub const LIMITS: [(&'static str, f64, f64); 15] = [
        ("heads", 5.6, 8.0),
        ("legs", 0.92, 1.07),
        ("shoulders", 0.88, 1.16),
        ("chest", 0.90, 1.14),
        ("bust", 0.0, 3.0),
        ("waist", 0.86, 1.42),
        ("hips", 0.88, 1.17),
        ("glutes", 0.0, 2.3),
        ("muscle", 0.0, 2.0),
        ("arms", 0.92, 1.08),
        ("arm_width", 0.82, 1.32),
        ("leg_width", 0.82, 1.30),
        ("hands", 0.85, 1.22),
        ("feet", 0.85, 1.20),
        ("neck", 0.86, 1.26),
    ];

    /// How much a body takes at most from that of the other sex.
    pub const MIXED: f64 = 0.35;

    fn slots(&mut self) -> [&mut f64; 15] {
        [&mut self.heads, &mut self.legs, &mut self.shoulders, &mut self.chest, &mut self.bust, &mut self.waist, &mut self.hips, &mut self.glutes, &mut self.muscle, &mut self.arms, &mut self.arm_width, &mut self.leg_width, &mut self.hands, &mut self.feet, &mut self.neck]
    }

    /// These measures as a body can wear them: each within its range, and none far from what the
    /// others are like, as thick arms do not come with thin legs.
    #[must_use]
    pub fn settled(&self) -> Self {
        let mut s = *self;
        s.slots().into_iter().zip(Self::LIMITS).for_each(|(slot, (_, low, high))| *slot = slot.clamp(low, high));
        // Something of the other build suits anybody, half of each nobody.
        s.male = if s.male < 0.5 { s.male.min(Self::MIXED) } else { s.male.max(1.0 - Self::MIXED) };
        // Flesh comes everywhere at once: how far each part may be from what all of them are like.
        let much = |w: f64| 1.0 + 0.62 * (w - 1.0);
        let mean = (s.arm_width + s.leg_width + much(s.waist) + s.hips + s.chest) / 5.0;
        let near = |x: f64, apart: f64| x.clamp(mean - apart, mean + apart);
        s.arm_width = near(s.arm_width, 0.12);
        s.leg_width = near(s.leg_width, 0.10);
        s.waist = 1.0 + (near(much(s.waist), 0.13) - 1.0) / 0.62;
        s.hips = near(s.hips, 0.08);
        s.chest = near(s.chest, 0.08);
        // Muscle has its own thickness, and strong arms hang from wide shoulders with a strong neck
        // between them.
        s.arm_width -= 0.08 * (s.muscle - 1.0).max(0.0);
        let bulk = s.arm_width + 0.12 * (s.muscle - 0.6).max(0.0);
        s.shoulders = s.shoulders.clamp(0.90 + 0.55 * (bulk - 1.0), 1.10 + 0.45 * (bulk - 1.0).max(-0.1));
        s.neck = s.neck.clamp(0.90 * s.shoulders, 1.08 * s.shoulders.max(1.0) + 0.04);
        s
    }
}

/// How a bust over the usual size grows. Skin and flesh grow in every direction at once: the base
/// widens on the ribs, most to the side and upwards, while it stands out further and gets rounder.
/// Its lower fold goes down only a little.
struct Growth {
    /// Further out, in shares of the girth, and how far its middle moves outwards and up.
    out: f64,
    x: f64,
    y: f64,
    /// Times as far to the side, up and down.
    outer: f64,
    up: f64,
    down: f64,
    round: f64,
    /// What is over the usual size.
    more: f64,
}

impl Growth {
    fn of(size: f64) -> Self {
        let m = (size - 1.0).max(0.0);
        Self { out: 0.0150 * m * (1.0 - 0.04 * m), x: -0.0030 * m, y: 0.0035 * m, outer: 1.0 + 0.15 * m, up: 1.0 + 0.13 * m, down: 1.0 + 0.09 * m, round: 0.75 * m / (0.6 + m), more: m }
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
        let girth = 0.862 * shape.height * (6.9 / shape.heads).raised(0.45);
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

    /// Muscle over that of the bodies the tables were measured on: the man's is a little trained.
    fn trained(&self) -> f64 {
        self.shape.muscle - 0.6 * self.male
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
                        // Thighs thicker than the hips take these along, and slimmer ones too.
                        + 0.55 * (sh.leg_width - 1.0 - 0.9 * (sh.hips - 1.0) - 0.06 * (sh.glutes.min(Self::fullest(&sh)) - 1.0).max(0.0)) * near(0.560, 0.045)
                        + (sh.waist - 1.0).min(0.0) * near(0.755, 0.060)
                        // A stout body is wide from the ribs down into the hips, not at the belt alone.
                        + (sh.waist - 1.0).max(0.0) * (0.62 * near(0.745, 0.055) + 0.42 * near(0.690, 0.060) + 0.30 * near(0.820, 0.060))
                        + (sh.chest - 1.0) * near(0.865, 0.055)
                        + (sh.shoulders - 1.0) * near(0.930, 0.030)
                        + (sh.neck - 1.0) * ramp(0.955, 0.985, r[0])
                        // A trained back widens the ribs, the slope of the shoulders and the neck.
                        + self.trained() * (0.045 * near(0.880, 0.050) + 0.070 * near(0.948, 0.018) + 0.035 * ramp(0.955, 0.985, r[0]) - 0.040 * near(0.745, 0.060))
                        // A full bust shows from the front too.
                        + 0.020 * (sh.bust.min(Self::fullest(&sh)) - 1.0).max(0.0) * (1.0 - self.male) * near(0.815, 0.045)
                        // A fuller seat comes with wider hips.
                        + 0.040 * (sh.glutes.min(Self::fullest(&sh)) - 1.0).max(0.0) * near(0.595, 0.070);
                    [self.y(r[0]), self.g(r[1]) * k + grow, self.g(r[2]) * (0.4 + 0.6 * k) + grow, self.g(r[3]) * (0.4 + 0.6 * k) - grow, r[4]]
                })
                .collect(),
            self.front(),
            self.seat(),
            self.belly(),
            None,
        )
    }

    /// A grown-up in form and size. Only these have a whole body under their clothes, which can be
    /// taken off; what a teenager wears stays on, with nothing under it.
    pub fn whole(&self) -> bool {
        Self::fullest(&self.shape) > 1.0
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
        // A smaller one is also a little narrower. A larger one grows to all sides, see [`Growth`].
        let (reach, more) = (mix(0.88, 1.0, size.min(1.0)), Growth::of(size));
        let row = |k: usize| mix(BUST[k], PECS[k], m);
        Swell {
            out: self.g(BUST[0] * size.min(1.0) + PECS[0] * s.muscle.raised(0.56) * m + more.out),
            x: self.g(row(1) + more.x),
            y: self.y(row(2) + more.y),
            wide: self.g(row(3) * reach * more.outer),
            up: self.g(row(4) * reach * more.up),
            down: self.g(row(5) * reach * more.down),
            span: mix(0.25 / (1.0 + 60.0 * more.out), 0.55, m),
            firm: mix(2.3, 4.0, m),
            round: more.round,
        }
    }

    /// The belly of a stout figure: it stands out most a little below the navel.
    fn belly(&self) -> Swell {
        let more = (self.shape.waist - 1.04).max(0.0);
        Swell { out: self.g(mix(0.036, 0.085, self.male)) * more, x: 0.0, y: self.y(mix(0.700, 0.715, self.male)), wide: self.g(0.086), up: self.g(0.115 + 0.05 * more), down: self.g(0.098), span: 1.0, firm: 2.0, ..Swell::default() }
    }

    fn seat(&self) -> Swell {
        let s = &self.shape;
        let size = s.glutes.min(Self::fullest(s));
        let more = (size - 1.0).max(0.0);
        let [out, x, y, wide, up, down] = SEAT;
        Swell { out: self.g(out) * size, x: self.g(x + 0.002 * more), y: self.y(y), wide: self.g(wide) * (1.0 + 0.08 * more), up: self.g(up) * (1.0 + 0.08 * more), down: self.g(down) * (1.0 + 0.10 * more), span: 0.35, firm: 2.1 + 0.1 * more, ..Swell::default() }
    }

    pub fn shoulder(&self) -> Vec3 {
        v(self.g(mix(0.0801, 0.1012, self.male)) * self.shape.shoulders, self.y(mix(0.9174, 0.9129, self.male)), self.g(mix(-0.0179, -0.0203, self.male)))
    }

    pub fn arm_length(&self) -> f64 {
        self.girth * 0.3205 * self.shape.arms
    }

    /// How much of what is asked for the thickness of the arms a place on them takes: flesh and
    /// muscle come and go, the bones at elbow and wrist stay as they are.
    fn arm_flesh(&self, t: f64) -> f64 {
        let near = |at: f64, wide: f64| (-((t - at) / wide).powi(2)).exp();
        let share = (1.0 - 0.72 * ramp(0.70, 0.98, t)) * (1.0 - 0.35 * near(ELBOW, 0.075));
        1.0 + (self.shape.arm_width - 1.0) * share
    }

    /// The same for the legs: knee, ankle and foot.
    fn leg_flesh(&self, share: f64) -> f64 {
        let near = |at: f64, wide: f64| (-((share - at) / wide).powi(2)).exp();
        let part = mix(0.16, 1.0, ramp(0.060, 0.235, share)) * (1.0 - 0.32 * near(0.375, 0.040));
        1.0 + (self.shape.leg_width - 1.0) * part
    }

    /// How far the arm reaches from the line between its joints: up or down, and to the front or
    /// back, for the direction `a`.
    fn arm_round(&self, t: f64, a: f64) -> [f64; 2] {
        let row: Vec<f64> = lookup(&ARM[0], t).iter().zip(lookup(&ARM[1], t)).map(|(f, m)| mix(*f, m, self.male)).collect();
        let f = self.girth * self.arm_flesh(t);
        let (up, front) = a.sin_cos();
        let (h, d) = (if up > 0.0 { row[1] } else { row[2] }, if front > 0.0 { row[3] } else { row[4] });
        // Shoulder cap, biceps in front, triceps behind and the thick upper part of the forearm.
        let near = |at: f64, wide: f64| (-((t - at) / wide).powi(2)).exp();
        let power = self.trained()
            * (0.0028 * ramp(-0.10, 0.10, t) * (1.0 - ramp(0.72, 0.98, t))
                + 0.0044 * near(0.120, 0.120) * (0.70 + 0.30 * up)
                + 0.0054 * near(0.340, 0.130) * front.max(0.0).raised(0.7)
                + 0.0050 * near(0.270, 0.140) * (-front).max(0.0).raised(0.7)
                + 0.0036 * near(0.620, 0.095) * (0.75 + 0.25 * front.abs())
                - 0.0016 * near(0.480, 0.045));
        [(h + power) * f, (d + power) * f]
    }

    /// Point around the arm: `t` from shoulder to wrist (it may run past both), `k` in steps of
    /// the limb ring starting low at the front and turning backwards.
    pub fn arm(&self, t: f64, k: f64, grow: f64) -> Vec3 {
        let a = (-54.0 - k * 360.0 / LIMB as f64).to_radians();
        let [h, d] = self.arm_round(t, a);
        self.shoulder() + v(t * self.arm_length(), a.sin() * (h + grow), a.cos() * (d + grow))
    }

    /// The line inside the leg, sideways and in depth, and how far the leg reaches from it for the
    /// direction `a`: to the side, and to the front or back.
    fn leg_round(&self, share: f64, a: f64) -> [f64; 4] {
        let row: Vec<f64> = lookup(&LEG[0], share).iter().zip(lookup(&LEG[1], share)).map(|(f, m)| mix(*f, m, self.male)).collect();
        let (out, front) = a.sin_cos();
        // Wide hips go over into the thighs.
        let f = self.girth * (self.leg_flesh(share) + 0.60 * (self.shape.hips - 1.0) * ramp(0.440, 0.570, share));
        let (w, d) = (if out > 0.0 { row[2] } else { row[1] }, if front > 0.0 { row[3] } else { row[4] });
        let near = |at: f64, wide: f64| (-((share - at) / wide).powi(2)).exp();
        // Towards one of the four corners: the front of the thigh, the drop over the inner side of
        // the knee, and the two heads of the calf.
        let to = |x: f64, z: f64| ((out * x + front * z) / x.far(z)).max(0.0).powi(3);
        let power = self.trained() * (0.0034 * near(0.490, 0.070) * to(0.7, 1.0) + 0.0030 * near(0.412, 0.026) * to(-1.0, 0.7) + 0.0044 * near(0.270, 0.045) * to(-0.6, -1.0) + 0.0036 * near(0.290, 0.045) * to(1.0, -0.6) + 0.0012 * near(0.300, 0.300));
        // Fuller hips go over into fuller thighs without a step.
        let fuller = 0.0046 * (self.shape.glutes.min(Self::fullest(&self.shape)) - 1.0).max(0.0) * near(0.575, 0.105);
        // Stout legs stand further apart.
        let apart = 0.024 * (self.shape.leg_width - 1.0).max(0.0);
        [(row[6] + 0.45 * fuller + apart) * self.girth, row[5] * self.girth, (w + power + fuller) * f, (d + power + 0.5 * fuller) * f]
    }

    /// Point around the leg at height `y` in metres, `k` starting at the inner front and turning
    /// outwards.
    pub fn leg(&self, y: f64, k: f64, grow: f64) -> Vec3 {
        let a = (-54.0 + k * 360.0 / LIMB as f64).to_radians();
        let [x, z, w, d] = self.leg_round(self.share(y), a);
        let across = x + a.sin() * (w + grow);
        // The seat runs on into the thigh.
        v(across, y, z + a.cos() * (d + grow) - self.seat().at(across, y) * ramp(0.05, 0.55, -a.cos()))
    }

    /// The same for what lies close on the leg: with room for the two heads of the calf, which stand
    /// out behind of the plain round of the leg.
    pub fn stocking(&self, y: f64, k: f64, grow: f64) -> Vec3 {
        let s = self.share(y);
        let head = |at: f64, wide: f64, low: f64, high: f64| (1.0 - ((k - at) / wide).powi(2)).max(0.0) * ramp(low - 0.10, low, s) * ramp(high + 0.045, high, s);
        let calf = 0.0072 * head(15.6, 3.2, 0.24, 0.345) + 0.0060 * head(10.0, 2.8, 0.21, 0.29);
        self.leg(y, k, grow + calf * self.girth * self.leg_flesh(s))
    }

    /// How far the ankles stand further apart than those of the feet the shoes were drawn for.
    pub fn stance(&self) -> f64 {
        self.g(0.024) * (self.shape.leg_width - 1.0).max(0.0)
    }

    /// How far the ankle stands behind that of the foot the shoes were drawn for.
    pub fn heel(&self) -> f64 {
        self.leg_round(0.055, 0.0)[1] + self.g(0.018)
    }

    pub fn bones(&self) -> Vec<Bone> {
        let mut b: Vec<Bone> = Vec::new();
        let mut add = |name: &str, parent: Option<&str>, at: Vec3| {
            let parent = parent.map(|p| b.iter().position(|x| x.name == p).expect("parent bone comes first"));
            b.push(Bone { name: name.into(), parent, at, human: true, follows: None });
        };
        let mid = |f: [f64; 2], m: [f64; 2]| v(0.0, self.y(mix(f[0], m[0], self.male)), self.g(mix(f[1], m[1], self.male)));
        add("hips", None, mid([0.6462, -0.0093], [0.6433, -0.0162]));
        add("spine", Some("hips"), mid([0.6851, -0.0020], [0.7380, -0.0157]));
        add("chest", Some("spine"), mid([0.7694, 0.0085], [0.7909, -0.0188]));
        add("upperChest", Some("chest"), mid([0.8593, -0.0016], [0.8418, -0.0215]));
        add("neck", Some("upperChest"), v(0.0, self.y(0.960), self.g(-0.0280)));
        add("head", Some("neck"), v(0.0, self.chin + 0.12 * self.head, self.g(HEAD_Z - 0.004)));
        let (s, l) = (self.shoulder(), self.arm_length());
        let [ball, toes @ ..] = self.toes();
        for (side, x) in [("left", 1.0), ("right", -1.0)] {
            let n = |b: &str| format!("{side}{b}");
            let m = |p: Vec3| v(p.x * x, p.y, p.z);
            add(&n("Shoulder"), Some("upperChest"), v(self.g(0.0165) * x, self.y(0.9312), s.z - self.g(0.0045)));
            add(&n("UpperArm"), Some(&n("Shoulder")), m(s));
            add(&n("LowerArm"), Some(&n("UpperArm")), m(s + Vec3::X * (ELBOW * l)));
            add(&n("Hand"), Some(&n("LowerArm")), m(s + Vec3::X * l));
            for (f, name) in ["Index", "Middle", "Ring", "Little"].into_iter().enumerate() {
                let mut last = n("Hand");
                for (j, joint) in ["Proximal", "Intermediate", "Distal"].into_iter().enumerate() {
                    let bone = n(&format!("{name}{joint}"));
                    add(&bone, Some(&last), m(self.knuckle(f, j)));
                    last = bone;
                }
            }
            let mut last = n("Hand");
            for (j, joint) in ["Metacarpal", "Proximal", "Distal"].into_iter().enumerate() {
                let bone = n(&format!("Thumb{joint}"));
                add(&bone, Some(&last), m(self.knuckle(4, j)));
                last = bone;
            }
            let leg = |share: f64| { let [cx, z, ..] = self.leg_round(share, 0.0); v(cx * x, self.y(share), z) };
            add(&n("UpperLeg"), Some("hips"), v(self.g(mix(0.0568, 0.0580, self.male) + 0.024 * (self.shape.leg_width - 1.0).max(0.0)) * x, self.y(mix(0.6172, 0.6141, self.male)), self.g(mix(-0.0119, -0.0189, self.male))));
            add(&n("LowerLeg"), Some(&n("UpperLeg")), leg(0.371));
            add(&n("Foot"), Some(&n("LowerLeg")), leg(0.058));
            add(&n("Toes"), Some(&n("Foot")), m(ball));
        }
        // Bones a viewer lets swing: from where the breast hangs on the ribs out to its front.
        if let Some([root, tip]) = self.breast() {
            for (side, x) in [("left", 1.0), ("right", -1.0)] {
                let parent = b.iter().position(|b| b.name == "upperChest");
                let at = |p: Vec3| v(p.x * x, p.y, p.z);
                b.push(Bone { name: format!("{side}Bust"), parent, at: at(root), human: false, follows: None });
                b.push(Bone { name: format!("{side}BustEnd"), parent: Some(b.len() - 1), at: at(tip), human: false, follows: None });
            }
        }
        // Every toe has its bone, and half way down the forearm one turns with the hand, so that skin
        // and sleeve twist evenly between elbow and wrist.
        for (side, x) in [("left", 1.0), ("right", -1.0)] {
            let of = |n: &str| b.iter().position(|b| b.name == format!("{side}{n}"));
            let (foot, arm) = (of("Toes"), of("LowerArm"));
            for (name, at) in TOE_NAMES.iter().zip(toes) {
                b.push(Bone { name: format!("{side}{name}Toe"), parent: foot, at: v(at.x * x, at.y, at.z), human: false, follows: None });
            }
            let mid = s + Vec3::X * (mix(ELBOW, 1.0, 0.5) * l);
            b.push(Bone { name: format!("{side}LowerArmTwist"), parent: arm, at: v(mid.x * x, mid.y, mid.z), human: false, follows: Some((format!("{side}Hand"), TWIST)) });
        }
        b
    }

    /// Where the left foot bends: at its ball, then every toe from the big one to the little one.
    fn toes(&self) -> [Vec3; 6] {
        let man = self.male > 0.5;
        let (src, base) = (&crate::bodies::bodies().two[usize::from(man)], Self::model(man));
        let (plain, place) = (Self::new(Shape { legs: 1.0, ..self.shape }), Placing::new(self, &base, src, false));
        let [a, b, c, d, e] = TOES[usize::from(man)];
        [BALL[usize::from(man)], a, b, c, d, e].map(|[x, y, z]| {
            let at = v(x, y, z);
            let p = crate::bodies::Point { at, bust: Vec3::ZERO, on_bust: 0.0, pull: [(0, 0.0); 4], tone: [1.0; 3] };
            place.place(&p, plain.share(plain.sole() + at.y * plain.reach())).0
        })
    }

    /// Hands what the toes of the left foot pull together to each of them. `at` is the place on the
    /// finished body.
    fn toe_by_toe(&self, bones: &[Bone], at: Vec3, w: &mut Vec<(u8, f64)>) {
        let id = |n: &str| bones.iter().position(|b| b.name == n).map(|b| b as u8);
        let Some(all) = id("leftToes").and_then(|t| w.iter().position(|e| e.0 == t)) else { return };
        let toes = &TOES[usize::from(self.male > 0.5)];
        // Toes lie side by side and part at their tips; the skin between two goes with both.
        let part = |i: usize| ramp(-0.0016, 0.0016, at.x - 0.5 * (toes[i][0] + toes[i + 1][0]) - 0.08 * (at.z - toes[i][2]));
        let much = w[all].1;
        for (i, name) in TOE_NAMES.iter().enumerate() {
            let own = much * (if i > 0 { part(i - 1) } else { 1.0 }) * (if i < 4 { 1.0 - part(i) } else { 1.0 }) * ramp(-0.004, 0.011, at.z - toes[i][2]);
            if let Some(b) = id(&format!("left{name}Toe")).filter(|_| own > 1e-3) {
                w[all].1 -= own;
                w.push((b, own));
            }
        }
    }

    /// Hands the lower part of the forearm to the bone that turns with the hand.
    fn twisted(&self, bones: &[Bone], p: Vec3, w: &mut Vec<(u8, f64)>) {
        let side = if p.x < 0.0 { "right" } else { "left" };
        let id = |n: &str| bones.iter().position(|b| b.name == format!("{side}{n}")).map(|b| b as u8);
        let (Some(arm), Some(twist)) = (id("LowerArm"), id("LowerArmTwist")) else { return };
        let t = ((p.x.abs() - self.shoulder().x) / self.arm_length() - ELBOW) / (1.0 - ELBOW);
        let own = ramp(0.12, 0.88, t);
        if let Some(e) = w.iter_mut().find(|e| e.0 == arm).filter(|_| own > 0.0) {
            let more = e.1 * own;
            e.1 -= more;
            w.push((twist, more));
        }
    }

    /// Where the left breast of a grown woman hangs on the ribs, and its front.
    pub fn breast(&self) -> Option<[Vec3; 2]> {
        let s = self.front();
        if self.male > 0.5 || Self::fullest(&self.shape) <= 1.0 || self.shape.bust < 0.2 || self.shape.sway <= 0.0 {
            return None;
        }
        let mut ribs = self.torso(0.0);
        ribs.1.out = 0.0;
        let (x, y) = (s.x + self.g(0.0060), s.y + self.g(0.0060));
        let root = ribs.at(ribs.angle(x, y), y);
        let long = s.out + self.g(0.010);
        // It points outwards and a little up, as it does on the finished bodies.
        Some([root - Vec3::Z * self.g(0.012), root + v(0.22 * long, 0.02 * long, long)])
    }

    /// How much of the pull at a place belongs to the breast under it, all in front and none where
    /// it begins.
    fn on_breast(&self, p: Vec3) -> f64 {
        let s = self.front();
        // A wide one still ends in front of the armpit.
        let k = 1.25 / (1.0 + 0.8 * (s.wide / self.g(BUST[3]) - 1.0).max(0.0));
        let (dx, dy) = ((p.x.abs() - s.x - self.g(0.004)) / (k * s.wide), (p.y - s.y - self.g(0.004)) / if p.y > s.y { 1.08 * k * s.up } else { 1.08 * k * s.down });
        0.85 * (1.0 - ramp(0.15, 1.05, dx.far(dy))) * ramp(self.g(0.015), self.g(0.045), p.z)
    }

    /// Joint `j` of finger `f`, 0 index to 3 little, 4 the thumb.
    pub(crate) fn knuckle(&self, f: usize, j: usize) -> Vec3 {
        const AT: [[[f64; 3]; 3]; 5] = [
            [[0.0478, 0.0039, 0.0161], [0.0723, 0.0038, 0.0200], [0.0875, 0.0033, 0.0217]],
            [[0.0495, 0.0063, 0.0037], [0.0770, 0.0053, 0.0055], [0.0940, 0.0035, 0.0062]],
            [[0.0499, 0.0064, -0.0080], [0.0756, 0.0061, -0.0079], [0.0903, 0.0067, -0.0077]],
            [[0.0473, 0.0028, -0.0200], [0.0708, 0.0026, -0.0200], [0.0843, 0.0032, -0.0207]],
            [[0.0015, -0.0054, 0.0131], [0.0257, -0.0075, 0.0382], [0.0415, -0.0085, 0.0525]],
        ];
        self.shoulder() + Vec3::X * self.arm_length() + Vec3::from_array(AT[f][j]) * (self.girth * self.shape.hands)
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
            let arm = ramp(s.x - 0.030 * g + reach, s.x + 0.050 * g + reach, x);
            let clav = 0.7 * ramp(s.x - 0.060 * g, s.x - 0.005 * g, x) * ramp(self.y(0.86), self.y(0.92), p.y);
            w.iter_mut().for_each(|e| e.1 *= (1.0 - clav) * (1.0 - arm));
            w.push((limb("Shoulder"), clav * (1.0 - arm)));
            let fore = ramp(s.x + ELBOW * l - 0.032 * g, s.x + ELBOW * l + 0.032 * g, x);
            let hand = ramp(s.x + l - 0.010 * g, s.x + l + 0.012 * g, x);
            w.push((limb("UpperArm"), arm * (1.0 - fore)));
            w.push((limb("LowerArm"), arm * fore * (1.0 - hand)));
            w.push((limb("Hand"), arm * hand));
        }
        if let Some(b) = bones.iter().position(|b| b.name == if p.x < 0.0 { "rightBust" } else { "leftBust" }) {
            let own = self.on_breast(p);
            if own > 0.0 {
                w.iter_mut().for_each(|e| e.1 *= 1.0 - own);
                w.push((b as u8, own));
            }
        }
        if p.y < self.y(0.66) {
            let leg = 1.0 - ramp(self.y(0.560), self.y(0.655), p.y + 0.2 * (g * 0.05 - x).max(0.0));
            let shin = 1.0 - ramp(self.y(0.349), self.y(0.394), p.y);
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
        self.twisted(bones, p, &mut w);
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

    /// A finished body of the shape its tables were measured on.
    pub(crate) fn model(man: bool) -> Self {
        let shape = if man { Shape { height: 1.80, heads: 7.3, male: 1.0, bust: 0.0, glutes: 0.55, muscle: 0.6, adult: true, waist: 1.0, hips: 1.0, ..Shape::default() } } else { Shape { height: 1.66, heads: 7.1, bust: 1.0, glutes: 1.0, adult: true, waist: 1.0, hips: 1.0, ..Shape::default() } };
        Self::new(shape)
    }

    /// How far the hand of this figure lies from where [`crate::bodies`] has it.
    pub(crate) fn hand_shift(&self) -> Vec3 {
        let src = &crate::bodies::bodies().two[usize::from(self.male > 0.5)];
        let (m, _, _) = self.points(&self.bones());
        let i = (0..src.points.len()).max_by(|a, b| src.points[*a].at.x.total_cmp(&src.points[*b].at.x)).expect("points");
        let p = src.points[i].at;
        m.pos[i] - Vec3::new(p.x * self.reach(), p.y * self.reach() + self.sole(), p.z * self.reach())
    }

    /// From the sole to the foot of the neck, the length in which [`crate::bodies`] measures.
    pub(crate) fn reach(&self) -> f64 {
        self.y(0.960) - self.sole()
    }

    /// Every point of the finished body where it lies on this figure, the left half, with the pull of
    /// the bones; its way round the torso, the leg and the arm; and its position on the body.
    fn points(&self, bones: &[Bone]) -> (Mesh, Vec<[f64; 3]>, Vec<f64>) {
        let man = self.male > 0.5;
        let all = crate::bodies::bodies();
        let src = &all.two[usize::from(man)];
        let base = Self::model(man);
        let plain = Self::new(Shape { legs: 1.0, ..self.shape });
        let shares: Vec<f64> = src.points.iter().map(|p| plain.share(plain.sole() + p.at.y * plain.reach())).collect();
        let grown = Self::fullest(&self.shape) > 1.0;
        // Every measure takes along what lies around it, as proportional editing does in a modelling
        // program: how far each point goes from the same body with plain measures is evened out over
        // its neighbours. The finished forms stay, and no measure leaves an edge or a fold.
        let still = Self::new(Shape { shoulders: 1.0, chest: 1.0, waist: 1.0, hips: 1.0, arm_width: 1.0, leg_width: 1.0, neck: 1.0, feet: 1.0, muscle: base.shape.muscle, bust: self.shape.bust.min(1.0), glutes: self.shape.glutes.min(1.0), ..self.shape });
        let (from, to) = (Placing::new(&still, &base, src, grown), Placing::new(self, &base, src, grown));
        // Way round the torso, the leg and the arm for the picture of the skin.
        let mut turn: Vec<[f64; 3]> = Vec::with_capacity(shares.len());
        let mut moved: Vec<Vec3> = Vec::with_capacity(shares.len());
        let mut start: Vec<Vec3> = Vec::with_capacity(shares.len());
        for (p, share) in src.points.iter().zip(&shares) {
            let ((a, _), (b, ways)) = (from.place(p, *share), to.place(p, *share));
            start.push(a);
            moved.push(b - a);
            turn.push(ways);
        }
        // Hands and feet move in one piece.
        let soft: Vec<f64> = src.points.iter().zip(&shares).map(|(p, share)| (1.0 - ramp(0.86, 0.96, if p.at.y > 0.80 { along(src, p.at.x) } else { 0.0 })) * ramp(0.055, 0.110, *share)).collect();
        even_out(&mut moved, src, &soft);
        // Above a full bust the skin is drawn along as far as the collar bones and the armpit.
        let full = ramp(0.0, 0.6, self.shape.bust.min(Self::fullest(&self.shape)) - 1.0) * if man { 0.0 } else { 1.0 };
        if full > 0.0 {
            let drawn: Vec<f64> = src.points.iter().zip(&shares).map(|(p, share)| full * ramp(0.862, 0.885, *share) * ramp(-0.030, 0.005, p.at.z) * (1.0 - ramp(0.105, 0.150, p.at.x))).collect();
            for _ in 0..2 {
                even_out(&mut moved, src, &drawn);
            }
        }
        let mut m = Mesh::default();
        for ((p, a), d) in src.points.iter().zip(&start).zip(&moved) {
            let mut at = *a + *d;
            at.x = if p.at.x == 0.0 { 0.0 } else { at.x.max(self.g(0.0006)) };
            m.vert(at, PLAIN);
            let mut pull: Vec<(u8, f64)> = p.pull.iter().map(|(b, w)| (bones.iter().position(|x| x.name == all.bones[*b as usize]).expect("bone of the body") as u8, f64::from(*w))).collect();
            if let Some(b) = bones.iter().position(|b| b.name == "leftBust").filter(|_| p.on_bust > 0.0) {
                let own = 0.92 * p.on_bust * ramp(0.002, 0.026, p.bust.z) * ramp(self.g(-0.002), self.g(0.012), at.z);
                pull.iter_mut().for_each(|e| e.1 *= 1.0 - own);
                pull.push((b as u8, own));
            }
            self.toe_by_toe(bones, p.at, &mut pull);
            self.twisted(bones, at, &mut pull);
            m.skin.push(pack(pull));
        }
        (m, turn, shares)
    }

    /// The skin of the left half from the hips to the wrist, for clothes to be cut from.
    pub fn net(&self, bones: &[Bone]) -> Net {
        let src = &crate::bodies::bodies().two[usize::from(self.male > 0.5)];
        let (m, turn, share) = self.points(bones);
        let arm = src.points.iter().map(|p| if p.at.y > 0.80 { along(src, p.at.x) } else { -1.0 }).collect();
        let faces = src.quads.iter().filter(|(_, piece)| *piece == crate::bodies::Piece::Body).map(|q| q.0).collect();
        Net { pos: m.pos, skin: m.skin, turn, share, arm, faces }
    }

    /// The skin: one mesh from the neck to fingertips and, when `bare`, to the toes; otherwise it
    /// ends inside the shoe. `keep` drops what clothes hide. It ends in `collar`, the left half of a
    /// ring round the neck of the head from the front to the back: places, and which way the neck
    /// comes down there.
    ///
    /// The points are those of a body made by hand, a woman's or a man's, see [`Placing`]: with
    /// plain measures nothing changes.
    pub fn skin(&self, bones: &[Bone], bare: bool, collar: &[[Vec3; 2]], keep: impl Fn(Vec3) -> bool) -> (Mesh, Vec<Patch>) {
        let man = self.male > 0.5;
        let all = crate::bodies::bodies();
        let src = &all.two[usize::from(man)];
        let grown = Self::fullest(&self.shape) > 1.0;
        // Places along the arm.
        let along = |x: f64| along(src, x);
        let is_arm = |i: usize| src.points[i].at.y > 0.80 && along(src.points[i].at.x) > 0.02;
        let (mut m, turn, shares) = self.points(bones);
        // Torso, legs and arms have their own places in the picture of the skin: a point where two
        // of them meet is there twice, and so is one where the picture of the arm closes.
        let mut twins: std::collections::HashMap<(u32, u8), u32> = std::collections::HashMap::new();
        let mut patches: Vec<Patch> = Vec::with_capacity(2 * src.quads.len());
        let mut order: Vec<u8> = Vec::with_capacity(2 * src.quads.len());
        // Where hands and feet lie, to fill their places in the picture.
        let is_thumb = |i: u32| src.points[i as usize].pull.iter().filter(|(b, _)| all.bones[*b as usize].contains("Thumb")).map(|(_, w)| w).sum::<f32>() > 0.35;
        let end_of = |q: &[u32; 4], piece: crate::bodies::Piece| if piece.foot() { 2 } else { u8::from(q.iter().all(|i| is_thumb(*i))) };
        let ends = [0, 1, 2].map(|end| {
            let on = || src.quads.iter().filter(|q| (q.1.foot() || q.1.hand()) && end_of(&q.0, q.1) == end).flat_map(|q| q.0).map(|i| src.points[i as usize].at);
            [on().reduce(Vec3::min).expect("points"), on().reduce(Vec3::max).expect("points")]
        });
        for (q, piece) in &src.quads {
            let n = if q[2] == q[3] { 3 } else { 4 };
            let mean = |f: &dyn Fn(usize) -> f64| q[..n].iter().map(|i| f(*i as usize)).sum::<f64>() / n as f64;
            let share = mean(&|i| shares[i]);
            let limb = q[..n].iter().all(|i| is_arm(*i as usize));
            let height = mean(&|i| src.points[i].at.y);
            let on = |i: usize| src.points[q[i] as usize].at;
            let below = (on(2) - on(0)).cross(on(3) - on(1)).normalized().y;
            let kind = if piece.hand() || (limb && mean(&|i| along(src.points[i].at.x)) > 0.99) {
                5 + 2 * end_of(q, crate::bodies::Piece::Hand) + u8::from(below < 0.0)
            } else if piece.foot() {
                // The ankle and the heel go with the leg.
                if height > 0.012 && below.abs() < 0.55 && !piece.nail() && mean(&|i| src.points[i].at.z) < 0.040 { 3 } else { 9 + u8::from(below < -0.35) }
            } else if limb {
                1
            } else if share < 0.575 {
                3
            } else {
                4
            };
            let round = |i: usize| (if kind == 1 { -54.0 - turn[i][2].to_degrees() } else { 90.0 + turn[i][1].to_degrees() } / 18.0).rem_euclid(LIMB as f64);
            let closes = matches!(kind, 1 | 3) && { let k = q[..n].iter().map(|i| round(*i as usize)); k.clone().fold(f64::MIN, f64::max) - k.fold(f64::MAX, f64::min) > 0.5 * LIMB as f64 };
            let ids = q.map(|i| {
                let k = i as usize;
                let over = closes && round(k) < 0.5 * LIMB as f64;
                *twins.entry((i, 2 * kind + u8::from(over))).or_insert_with(|| {
                    let uv = match kind {
                        5.. => {
                            let ([low, high], [x, y, w, h]) = (ends[usize::from((kind - 5) / 2)], ENDS[usize::from(kind - 5)]);
                            let p = src.points[k].at;
                            let (along, across) = ((p.x - low.x) / (high.x - low.x), (p.z - low.z) / (high.z - low.z));
                            let (a, b) = if kind > 8 { (across, along) } else { (along, 1.0 - across) };
                            [(x + w * a) as f32, (y + h * b) as f32]
                        }
                        1 => arm_uv(along(src.points[k].at.x).clamp(0.0, 1.0), round(k) + if over { LIMB as f64 } else { 0.0 }),
                        3 => leg_uv(shares[k], round(k) + if over { LIMB as f64 } else { 0.0 }),
                        _ => torso_uv(turn[k][0].clamp(0.0, PI), shares[k]),
                    };
                    let (at, pull) = (m.pos[k], m.skin[k]);
                    m.skin.push(pull);
                    m.vert(at, uv)
                })
            });
            for t in [[0, 1, 2], [0, 2, 3]].iter().take(n - 2) {
                // Nails lie over the skin seen from above, and behind it from below.
                order.push(if piece.nail() { if below > 0.0 { 2 } else { 0 } } else { 1 });
                patches.push(Patch {
                    uv: t.map(|i| m.uv[ids[i] as usize]),
                    // The neck of the head goes on in the plain colour.
                    tone: t.map(|i| { let (c, k) = (src.points[q[i] as usize].tone, (ramp(0.950, 0.990, on(i).y) * ramp(0.086, 0.060, on(i).x)) as f32); if kind == 4 { c.map(|c| c + (1.0 - c) * k) } else { c } }),
                    at: t.map(on),
                    nail: piece.nail(),
                });
            }
            if !piece.foot() || bare {
                m.quads.push(ids);
            }
        }
        if !bare {
            self.leg_in_shoe(&mut m, bones);
        }
        // A slight bust leaves no edge where the full one ended, and a plain figure no folds.
        let slight = if man { 0.0 } else { (1.0 - self.shape.bust.min(Self::fullest(&self.shape))).clamp(0.0, 1.0) };
        if slight > 0.05 {
            let (low, high) = (self.y(0.775), self.y(0.890));
            m.relax((14.0 * slight).round() as usize, |p| ramp(low, low + self.g(0.020), p.y) * (1.0 - ramp(high - self.g(0.015), high, p.y)) * ramp(self.g(-0.005), self.g(0.015), p.z) * ramp(0.0, self.g(0.012), p.x));
        }
        if !grown {
            m.relax(7, |p| ramp(self.y(0.500), self.y(0.535), p.y) * (1.0 - ramp(self.y(0.600), self.y(0.640), p.y)) * (1.0 - ramp(self.g(0.050), self.g(0.085), p.x)));
        }
        self.root_of_neck(&mut m, bones, &src.rim, collar);
        m.quads = std::mem::take(&mut m.quads).into_iter().filter(|q| q.iter().any(|i| keep(m.pos[*i as usize]))).collect();
        m.compact();
        crate::fingers::articulate(&mut m, self, bones);
        let swap = |b: u8| {
            let n = &bones[b as usize].name;
            let other = if let Some(t) = n.strip_prefix("left") { format!("right{t}") } else if let Some(t) = n.strip_prefix("right") { format!("left{t}") } else { n.clone() };
            bones.iter().position(|x| x.name == other).expect("pair") as u8
        };
        // The middle line belongs to both halves: pulled by one side more, it would open in a pose.
        for (s, _) in m.skin.iter_mut().zip(&m.pos).filter(|(_, p)| p.x == 0.0) {
            let mut w: Vec<(u8, f64)> = Vec::new();
            for (b, k) in s.iter().flat_map(|e| [(e.0, f64::from(e.1)), (swap(e.0), f64::from(e.1))]) {
                match w.iter_mut().find(|e| e.0 == b) {
                    Some(e) => e.1 += k,
                    None => w.push((b, k)),
                }
            }
            *s = pack(w);
        }
        let mut r = m.mirrored();
        r.skin.iter_mut().for_each(|s| s.iter_mut().for_each(|e| e.0 = swap(e.0)));
        m.append(&r);
        let mut patches: Vec<(u8, Patch)> = order.into_iter().zip(patches).collect();
        patches.sort_by_key(|p| p.0);
        (m, patches.into_iter().map(|p| p.1).collect())
    }

    /// The muscles of belly and back on a body with more of them than most, in metres outwards.
    fn relief(&self, x: f64, y: f64, front: bool) -> f64 {
        type Mark = (&'static [[f64; 2]], f64, f64);
        // Places sideways in shares of the girth and up the body, half width, and height in
        // thousandths of the girth: ridges, and furrows below zero.
        // The rows of the belly fall on the rows of points of the bodies.
        const FRONT: [Mark; 12] = [
            (&[[0.0, 0.850], [0.0, 0.790], [0.0, 0.660]], 0.0130, -2.6),
            (&[[0.0430, 0.800], [0.0430, 0.740], [0.0390, 0.690], [0.0310, 0.645]], 0.0140, -3.4),
            (&[[0.0140, 0.792], [0.0260, 0.790]], 0.0150, 2.4),
            (&[[0.0140, 0.750], [0.0280, 0.750]], 0.0130, 2.8),
            (&[[0.0140, 0.719], [0.0280, 0.719]], 0.0130, 2.8),
            (&[[0.0130, 0.683], [0.0240, 0.683]], 0.0150, 2.4),
            (&[[0.0080, 0.768], [0.0340, 0.773]], 0.0120, -3.2),
            (&[[0.0080, 0.734], [0.0340, 0.735]], 0.0110, -3.2),
            (&[[0.0080, 0.702], [0.0330, 0.705]], 0.0110, -2.6),
            (&[[0.0640, 0.815], [0.0660, 0.785]], 0.0150, 2.4),
            (&[[0.0660, 0.745], [0.0640, 0.710]], 0.0190, 2.4),
            (&[[0.0640, 0.680], [0.0450, 0.645], [0.0330, 0.615]], 0.0140, -3.0),
        ];
        const BACK: [Mark; 6] = [
            (&[[0.0, 0.920], [0.0, 0.800], [0.0, 0.690]], 0.0150, -4.6),
            (&[[0.0220, 0.810], [0.0220, 0.750], [0.0240, 0.700]], 0.0180, 3.8),
            (&[[0.0740, 0.870], [0.0600, 0.825], [0.0440, 0.780]], 0.0260, 4.6),
            (&[[0.0480, 0.905], [0.0460, 0.880]], 0.0260, 3.4),
            (&[[0.0360, 0.845], [0.0560, 0.850]], 0.0150, -2.8),
            (&[[0.0200, 0.925], [0.0180, 0.880]], 0.0170, 2.6),
        ];
        let much = ramp(0.35, 1.70, self.trained());
        if much <= 0.0 {
            return 0.0;
        }
        let of = |marks: &[Mark]| {
            marks
                .iter()
                .map(|(line, wide, high)| {
                    let at = |k: usize| { let [a, b] = line[k.min(line.len() - 1)]; [a, self.y(b) / self.girth] };
                    let q = [x / self.girth, y / self.girth];
                    let far = (0..line.len().max(2) - 1)
                        .map(|k| {
                            let (a, b) = (at(k), at(k + 1));
                            let d = [b[0] - a[0], b[1] - a[1]];
                            let t = (((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-12)).clamp(0.0, 1.0);
                            (q[0] - a[0] - t * d[0]).far(q[1] - a[1] - t * d[1])
                        })
                        .fold(f64::MAX, f64::min);
                    high * (1.0 - (far / wide).powi(2)).max(0.0).powi(2)
                })
                .sum::<f64>()
        };
        0.0017 * self.girth * much * if front { of(&FRONT) } else { of(&BACK) }
    }

    /// How much more the chest of this figure stands out at a place than that of the finished man.
    fn plate(&self, base: &Self, x: f64, y: f64) -> f64 {
        let more = self.front().out - base.front().out * self.girth / base.girth;
        if self.male <= 0.5 || more == 0.0 {
            return 0.0;
        }
        let q = x / self.girth / self.shape.chest.max(0.5);
        // The lower edge hangs lowest under the middle of the plate and climbs to the armpit;
        // higher up it runs on into the arm.
        let edge = self.y(crate::mesh::spline(&[[0.8290], [0.8180], [0.8150], [0.8190], [0.8330], [0.8600]], (q / 0.0200).clamp(0.0, 5.0))[0]);
        let up = (y - edge) / self.girth;
        more * self.male * ramp(-0.0140, 0.0260, up) * (1.0 - 0.50 * ramp(0.024, 0.070, up)) * (1.0 - ramp(0.050, 0.098, up)) * ramp(-0.0060, 0.0220, q) * (1.0 - ramp(0.0720, 0.1060, q) * (1.0 - ramp(0.012, 0.050, up)))
    }

    /// Without its foot the leg runs on down into the shoe.
    fn leg_in_shoe(&self, m: &mut Mesh, bones: &[Bone]) {
        // A seam of the picture has every point twice: it is no edge.
        let mut first: std::collections::HashMap<[u64; 3], u32> = std::collections::HashMap::new();
        let one: Vec<u32> = m.pos.iter().zip(0..).map(|(p, i)| *first.entry([p.x, p.y, p.z].map(f64::to_bits)).or_insert(i)).collect();
        let mut used: std::collections::HashMap<(u32, u32), u32> = std::collections::HashMap::new();
        for q in &m.quads {
            let q = q.map(|i| one[i as usize]);
            for e in 0..4 {
                if q[e] != q[(e + 1) % 4] {
                    *used.entry((q[e], q[(e + 1) % 4])).or_insert(0) += 1;
                }
            }
        }
        let low = self.y(0.12);
        let edge: std::collections::HashMap<u32, u32> = used.keys().filter(|(a, b)| m.pos[*a as usize].y < low && !used.contains_key(&(*b, *a))).map(|(a, b)| (*a, *b)).collect();
        let Some(first) = edge.keys().min().copied() else { return };
        let mut high = vec![first];
        while let Some(n) = edge.get(high.last().expect("not empty")).filter(|n| **n != first && high.len() < edge.len()) {
            high.push(*n);
        }
        let around: Vec<f64> = high.iter().map(|i| { let p = m.pos[*i as usize]; let [x, z, ..] = self.leg_round(0.060, 0.0); ((p.x - x).atan2(p.z - z).to_degrees() + 54.0) / 18.0 }).collect();
        // Every point goes on down in its own column, or the leg would be wrung there.
        let ends: Vec<Vec3> = high.iter().map(|i| m.pos[*i as usize]).collect();
        let mid = ends.iter().fold(Vec3::ZERO, |a, p| a + *p) / ends.len() as f64;
        for (share, close) in [(0.045, 0.90), (0.030, 0.84)] {
            let ring: Vec<u32> = around
                .iter()
                .zip(&ends)
                .map(|(k, e)| { let p = Vec3 { y: self.y(share).min(e.y - 0.002), ..mid + (*e - mid) * close }; m.skin.push(self.skin_at(bones, p)); m.vert(p, leg_uv(share, *k)) })
                .collect();
            m.stitch(&ring, &high, true);
            high = ring;
        }
    }

    /// From the edge of the body at the foot of the neck up to the neck of the head: every column
    /// leaves in the direction in which the body arrives and ends in that of the neck.
    fn root_of_neck(&self, m: &mut Mesh, bones: &[Bone], rim: &[u32], collar: &[[Vec3; 2]]) {
        let places: Vec<Vec3> = rim.iter().map(|i| m.pos[*i as usize]).collect();
        let n = collar.len() - 1;
        let turn = |p: Vec3| p.x.max(0.0).atan2(p.z - self.g(NECK_MID));
        let around: Vec<f64> = collar.iter().map(|c| turn(c[0])).collect();
        // The points of the picture of the torso at the edge, and which way the skin comes there.
        let near = |a: Vec3, b: Vec3| (a - b).len() < 1e-9;
        let last: Vec<(u32, Vec3)> = places
            .iter()
            .map(|p| {
                let own = (0..m.pos.len()).rev().find(|i| near(m.pos[*i], *p) && m.uv[*i] != PLAIN).expect("edge of the neck") as u32;
                let mut from = (Vec3::ZERO, 0.0);
                for q in m.quads.iter().filter(|q| q.contains(&own)) {
                    for i in q.map(|i| m.pos[i as usize]) {
                        if !places.iter().any(|e| near(*e, i)) {
                            from = (from.0 + i, from.1 + 1.0);
                        }
                    }
                }
                (own, if from.1 > 0.0 { (*p - from.0 / from.1).normalized() } else { Vec3::Y })
            })
            .collect();
        const STEPS: usize = 3;
        let mut low: Vec<u32> = last.iter().map(|l| l.0).collect();
        for step in 1..STEPS {
            let t = step as f64 / STEPS as f64;
            let next: Vec<u32> = last
                .iter()
                .map(|(i, way)| {
                    let (p, uv) = (m.pos[*i as usize], m.uv[*i as usize]);
                    let a = turn(p);
                    let k = around.windows(2).position(|w| a <= w[1]).unwrap_or(n - 1);
                    let f = ((a - around[k]) / (around[k + 1] - around[k])).clamp(0.0, 1.0);
                    let (q, down) = (collar[k][0].lerp(collar[k + 1][0], f), collar[k][1].lerp(collar[k + 1][1], f).normalized());
                    let far = (q - p).len();
                    let (d0, d1) = (*way * far, down * -far);
                    let (t2, t3) = (t * t, t * t * t);
                    let mut at = p * (2.0 * t3 - 3.0 * t2 + 1.0) + d0 * (t3 - 2.0 * t2 + t) + q * (3.0 * t2 - 2.0 * t3) + d1 * (t3 - t2);
                    if p.x == 0.0 {
                        at.x = 0.0;
                    }
                    m.skin.push(self.skin_at(bones, at));
                    m.vert(at, torso_uv(f64::from(uv[0] - 0.01) / WIDE * PI, self.share(at.y)))
                })
                .collect();
            m.stitch(&low, &next, false);
            low = next;
        }
        let ring: Vec<u32> = collar.iter().enumerate().map(|(i, c)| { m.skin.push(self.skin_at(bones, c[0])); m.vert(c[0], torso_uv(PI * i as f64 / n as f64, 0.984)) }).collect();
        zip_open(m, &low, &ring, |m, i| turn(m.pos[i as usize]));
        // Neck and shoulders run into each other; the ring itself stays with the head.
        let fixed: std::collections::HashSet<[u64; 3]> = collar.iter().map(|c| c[0].to_array().map(f64::to_bits)).collect();
        m.relax(3, |p| if fixed.contains(&p.to_array().map(f64::to_bits)) { 0.0 } else { ramp(self.y(0.945), self.y(0.965), p.y) * ramp(self.g(0.020), self.g(-0.010), p.z) });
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
}

/// See [`Figure::net`].
pub struct Net {
    pub pos: Vec<Vec3>,
    pub skin: Vec<Skin>,
    /// Way round the torso from the front, round the leg and round the arm.
    pub turn: Vec<[f64; 3]>,
    /// Position on the body.
    pub share: Vec<f64>,
    /// How far down the arm, 0 shoulder to 1 wrist; below zero on the torso.
    pub arm: Vec<f64>,
    pub faces: Vec<[u32; 4]>,
}

/// How far down the arm of a finished body a place lies.
fn along(src: &crate::bodies::Body, x: f64) -> f64 {
    let [sh, el, wr] = src.arm;
    if x < el.x { ELBOW * (x - sh.x) / (el.x - sh.x) } else { ELBOW + (1.0 - ELBOW) * (x - el.x) / (wr.x - el.x) }
}

/// Rounds in which a move is shared with the neighbours.
const EVEN: usize = 5;

/// Evens out `moved` over the skin of `body`, as far as `soft` says for each point: near points
/// count more than far ones. Points in the middle stand for both halves and stay there.
fn even_out(moved: &mut [Vec3], body: &crate::bodies::Body, soft: &[f64]) {
    let at = |i: usize| body.points[i].at;
    let middle = |i: usize| at(i).x == 0.0;
    let mut near: Vec<Vec<(usize, f64)>> = vec![Vec::new(); moved.len()];
    for (q, _) in &body.quads {
        for e in 0..4 {
            let (a, b) = (q[e] as usize, q[(e + 1) % 4] as usize);
            if a != b && !near[a].iter().any(|n| n.0 == b) {
                let pull = 1.0 / (at(a) - at(b)).len().max(1e-3);
                near[a].push((b, pull));
                near[b].push((a, pull));
            }
        }
    }
    for _ in 0..EVEN {
        let old = moved.to_vec();
        for i in (0..old.len()).filter(|i| soft[*i] > 0.0 && !near[*i].is_empty()) {
            let line = middle(i);
            // Beside the middle line lies the other half, just the same.
            let (sum, n) = near[i].iter().fold((Vec3::ZERO, 0.0), |(s, n), (j, k)| { let k = if line && !middle(*j) { 2.0 * k } else { *k }; (s + old[*j] * k, n + k) });
            moved[i] = old[i].lerp(sum / n, 0.5 * soft[i]);
            if line {
                moved[i].x = 0.0;
            }
        }
    }
}

/// Puts the points of a finished body where they lie on a figure.
struct Placing<'a> {
    fig: &'a Figure,
    base: &'a Figure,
    src: &'a crate::bodies::Body,
    /// The two torsos, and that of the figure without a bust.
    mine: Form,
    theirs: Form,
    ribs: Form,
    grown: bool,
    /// How far the bust of the finished body stands out where it is fullest.
    most: f64,
    bust: Option<Spread>,
}

/// How much the bust of the finished body is rounded all over, see [`Growth::round`].
const ROUNDER: f64 = 0.20;
/// The tip of the bust, sideways and up, and how much of its length goes forwards.
const TIP: [f64; 2] = [0.0540, 0.8560];
const FORWARD: f64 = 0.93;
/// The slope above it: its reach to the middle and to the side, the height where it begins, and how
/// softly.
const SLOPE: [f64; 4] = [0.0560, 0.0560, 0.9420, 1.8];
/// How much less the skin is drawn towards the armpit than to the side or upwards.
const CORNER: f64 = 1.2;

/// How a bust larger than the usual one draws the skin around it over the ribs.
struct Spread {
    grow: Growth,
    /// How much of the usual one there is, up to 1.
    size: f64,
    /// Its middle: way round the ribs and height; metres for a step round them.
    way: f64,
    y: f64,
    step: f64,
    /// Reach of the usual one to the middle, to the side, up and down.
    reach: [f64; 4],
}

impl<'a> Placing<'a> {
    fn new(fig: &'a Figure, base: &'a Figure, src: &'a crate::bodies::Body, grown: bool) -> Self {
        let (mine, theirs) = (fig.torso(0.0), base.torso(0.0));
        let mut ribs = mine.clone();
        ribs.1.out = 0.0;
        let size = fig.shape.bust.min(Figure::fullest(&fig.shape));
        let bust = (grown && size > 0.0 && fig.male <= 0.5).then(|| {
            let (x, y) = (fig.g(BUST[1]), fig.y(BUST[2]));
            let way = ribs.angle(x, y);
            let step = (ribs.at(way + 0.05, y) - ribs.at(way - 0.05, y)).len() / 0.10;
            let mut grow = Growth::of(1.0 + (size - 1.0) * (1.0 - fig.male));
            grow.round += ROUNDER * size.min(1.0) * (1.0 - fig.male);
            Spread { grow, size: size.min(1.0) * (1.0 - fig.male), way, y, step, reach: [0.040, 0.048, 0.050, 0.050].map(|k| fig.g(k)) }
        });
        let most = src.points.iter().map(|p| p.bust.len()).fold(1e-6, f64::max);
        Self { fig, base, src, mine, theirs, ribs, grown, most, bust }
    }

    /// The place of a point and its way round torso, leg and arm. `share` is its position on the
    /// body.
    ///
    /// It keeps its place on the torso, a leg or an arm, and moves as much as that place of this
    /// figure differs from the same place of the figure the body was made for.
    fn place(&self, p: &crate::bodies::Point, share: f64) -> (Vec3, [f64; 3]) {
        let Self { fig, base, src, mine, theirs, grown, .. } = self;
        let unit = fig.girth * base.reach() / base.girth;
        let scale = fig.girth / base.girth;
        let [sh, el, wr] = src.arm;
        let y = fig.y(share);
        // A smaller bust sinks back to the ribs.
        let size = (fig.shape.bust.min(Figure::fullest(&fig.shape)) * (1.0 - fig.male)).min(1.0);
        let raw = (p.at - p.bust * (1.0 - size)) * unit;
        // On the torso.
        let (a, b) = (lookup(&mine.0, y), lookup(&theirs.0, base.y(share)));
        let (mid, was) = (0.5 * (a[2] + a[3]), 0.5 * (b[2] + b[3]) * scale);
        let side = |front: bool| if front { ((a[2] - mid) / (b[2] * scale - was)).max(0.0) } else { ((mid - a[3]) / (was - b[3] * scale)).max(0.0) };
        let depth = |z: f64| (z - was) / ((if z > was { b[2] * scale - was } else { was - b[3] * scale }).max(1e-6));
        let mut torso = v(raw.x * a[1] / (b[1] * scale), y, mid + (raw.z - was) * side(raw.z > was));
        let way = (raw.x / (b[1] * scale)).atan2(depth(raw.z));
        let mut ways = [way; 3];
        // A fuller or a slighter seat, and the plates of the chest of a man.
        let behind = ramp(0.05, 0.55, -way.cos());
        torso.z -= (fig.seat().at(torso.x, y) - base.seat().at(torso.x, base.y(share)) * scale) * behind * ramp(0.500, 0.560, share);
        torso.z += (fig.plate(base, torso.x, y) + mine.3.at(torso.x, y)) * ramp(0.05, 0.50, way.cos());
        let muscle = fig.relief(torso.x, y, way.cos() > 0.0) * ramp(0.05, 0.45, way.cos().abs());
        torso += v(if p.at.x == 0.0 { 0.0 } else { way.sin() }, 0.0, way.cos()) * muscle;
        if let Some(s) = &self.bust {
            torso += self.spread(s, p, raw - p.bust * unit * s.size, unit, y, |r| (r.x / (b[1] * scale)).atan2(depth(r.z)));
            torso.z += self.slope(s, torso) * ramp(0.15, 0.55, way.cos());
        }
        if !*grown {
            // Teenagers keep a plain figure.
            let soft = ramp(0.545, 0.600, share) * (1.0 - ramp(0.875, 0.925, share)) * (1.0 - ramp(0.80, 0.98, raw.x / (sh.x * unit)) * ramp(0.840, 0.880, share));
            let on = mine.at(way.clamp(0.0, PI), y);
            torso = torso.lerp(v(on.x, y, on.z), soft);
        }
        // On the leg.
        let mut at = torso;
        let leg = 1.0 - ramp(0.560, 0.650, share);
        if leg > 0.0 {
            let round = |f: &Figure, a: f64| f.leg_round(share, a);
            let [bx, bz, ..] = round(base, 0.0).map(|q| q * scale);
            let quarter = (raw.x - bx).signum().atan2((raw.z - bz).signum());
            let [_, _, w, d] = round(base, quarter).map(|q| q * scale);
            let a = ((raw.x - bx) / w).atan2((raw.z - bz) / d);
            let ([_, _, w, d], [x, z, w1, d1]) = (round(base, a).map(|q| q * scale), round(fig, a));
            let on = v(x + (raw.x - bx) * w1 / w, y, z + (raw.z - bz) * d1 / d);
            at = torso.lerp(on, leg);
            ways[1] = a;
        }
        // On the arm and the hand.
        let t = if p.at.x < el.x { ELBOW * (p.at.x - sh.x) / (el.x - sh.x) } else { ELBOW + (1.0 - ELBOW) * (p.at.x - el.x) / (wr.x - el.x) };
        let arm = if p.at.y > 0.80 { ramp(-0.08, 0.12, t) } else { 0.0 };
        if arm > 0.0 {
            let (lo, hi, f) = if p.at.x < el.x { (sh, el, (p.at.x - sh.x) / (el.x - sh.x)) } else { (el, wr, (p.at.x - el.x) / (wr.x - el.x)) };
            let line = lo.lerp(hi, f.clamp(0.0, 1.0)) * unit;
            let d = v(0.0, p.at.y * unit - line.y, p.at.z * unit - line.z);
            let a = d.y.atan2(d.z);
            let ([h, w], [h1, w1]) = (base.arm_round(t.clamp(0.0, 1.0), a).map(|q| q * scale), fig.arm_round(t.clamp(0.0, 1.0), a));
            let hand = ramp(0.94, 1.02, t);
            let size = fig.shape.hands;
            let on = fig.shoulder() + v(t.min(1.0) * fig.arm_length() + (p.at.x - wr.x).max(0.0) * unit * size, d.y * mix(h1 / h, size, hand), d.z * mix(w1 / w, size, hand));
            at = at.lerp(on, arm);
            ways[2] = a;
        }
        // The foot grows from the ankle, on the floor, and the ankle goes over into it.
        let foot = 1.0 - ramp(0.035, 0.085, share);
        if foot > 0.0 && fig.shape.feet != 1.0 {
            let [x, z, ..] = fig.leg_round(0.055, 0.0);
            let k = 1.0 + (fig.shape.feet - 1.0) * foot;
            at = v(x + (at.x - x) * k, fig.sole() + (at.y - fig.sole()) * mix(1.0, k, 0.5), z + (at.z - z) * k);
        }
        (at, ways)
    }

    /// What a place above the middle of a bust lacks to lie on one soft slope: from the collar bones the
    /// skin leaves the ribs little by little, runs down evenly and turns over into the round of the
    /// tip. Nowhere does the bust begin with a step.
    fn slope(&self, s: &Spread, p: Vec3) -> f64 {
        let (fig, g) = (self.fig, &s.grow);
        let high = self.most * (fig.girth * self.base.reach() / self.base.girth) * s.size * FORWARD + fig.g(g.out);
        let (x, y) = (fig.g(TIP[0]), fig.y(TIP[1]) + g.y * fig.chin);
        let dx = (p.x - x) / fig.g(if p.x < x { SLOPE[0] } else { SLOPE[1] * g.outer });
        let dy = (p.y - y) / (fig.y(SLOPE[2]) - y);
        if dy <= 0.0 || p.x > fig.g(0.080) {
            return 0.0;
        }
        let ribs = self.ribs.at(self.ribs.angle(p.x, p.y), p.y).z;
        let own = (1.0 - dx * dx - dy * dy).max(0.0).raised(SLOPE[3] + 0.45 * (2.0 - g.more).max(0.0));
        // Beside it, and at the usual size, the form of the finished body goes on.
        let near = ramp(-0.10, 0.90, g.more) * ramp(0.02, 0.45, dy) * (1.0 - ramp(0.058, 0.080, p.x / fig.girth));
        (ribs + high * own - p.z) * near
    }

    /// How far a full bust moves a point: the skin of the ribs spreads out from under it, less and
    /// less with the distance, and what stands out grows as a whole and gets rounder. `rib` is the
    /// point of the finished body without its bust.
    fn spread(&self, s: &Spread, p: &crate::bodies::Point, rib: Vec3, unit: f64, y: f64, way: impl Fn(Vec3) -> f64) -> Vec3 {
        let from = way(rib);
        let g = &s.grow;
        let (dx, dy) = ((from - s.way) * s.step, y - s.y);
        let [inner, outer, up, down] = s.reach;
        let q = [dx / if dx < 0.0 { inner } else { outer }, dy / if dy > 0.0 { up } else { down }];
        let r = q[0].far(q[1]);
        // Towards the armpit there is no room: the skin there stays, or it would crowd in folds.
        let corner = q[0].max(0.0) * q[1].max(0.0) / (r * r).max(1e-9);
        let far = (1.0 - ramp(0.85, mix(2.60, 2.00, corner), r)) * (1.0 - CORNER * corner);
        // Nothing crosses the middle, and the skin of the back stays where it is.
        let free = ramp(0.0, 0.9 * s.way, from) * (1.0 - ramp(1.35, 2.10, from));
        let step = |d: f64, k: f64| d * (k - 1.0) * far;
        let (to, high) = (from + (step(dx.max(0.0), g.outer) + self.fig.g(g.x) * far) * free / s.step, y + step(dy, if dy > 0.0 { g.up } else { g.down }) + g.y * self.fig.chin * far);
        let slid = self.ribs.at(to.clamp(0.0, PI), high) - self.ribs.at(from.clamp(0.0, PI), y);
        let long = p.bust.len();
        let out = if long < 1e-5 {
            Vec3::ZERO
        } else {
            // What comes on top points forwards: the two do not part further with their size.
            let most = self.most * unit;
            let more = p.bust * unit * s.size * ((most + self.fig.g(g.out)) / most * fuller(long / self.most, g.round) / (long / self.most) - 1.0);
            v(0.30 * more.x, more.y, more.z)
        };
        let mut d = slid + out;
        if p.at.x == 0.0 {
            d.x = 0.0;
        }
        d
    }
}

/// Triangles between two rows of different counts that both run from the front to the back.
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
