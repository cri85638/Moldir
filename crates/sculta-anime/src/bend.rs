//! Everything that changes the form of a head.
//!
//! The head is always built as the finished one it comes from. Each measure then takes hold of one
//! place of it and pulls the surroundings along, less and less with the distance, the way an
//! artist bends a model with a soft brush. All that sits on the head goes through the same field:
//! skin with its colours, ears, eyes, brows, mouth, hair and what is worn. So nothing comes loose
//! from anything else, and no measure leaves a step at the edge of what it moves.
//!
//! How far each measure may go was taken from ten finished anime heads: beyond that a face stops
//! looking like one. [`Face::settled`] keeps every measure, and all of them together, inside.

use crate::eyes::{BrowCut, Cut};
use crate::head::{eye, Face, Head, NECK};
use crate::mesh::{lookup, mix, ramp, v};
use sculta_core::math::Vec3;

/// The sleek face, by the height of a place on the plain one: how far it goes up, how far the whole
/// front goes back there, how far the middle comes forward and how wide that middle is, and how wide
/// the face stays. Measured on the outlines of such heads from the front and the side. The middle
/// draws the profile: a chin with a corner, a hollow, the lower lip, the crease, an upper lip that
/// stands out over it, and the nose.
type Sleek = &'static [[f64; 6]];
/// Of a woman: short nose turned up, full lips, small chin.
const SLEEK_WOMAN: Sleek = &[
    [-0.0500, 0.0000, -0.0740, 0.0000, 0.0550, 0.6200],
    [0.0000, 0.0000, -0.0740, 0.0053, 0.0550, 0.6200],
    [0.0200, 0.0000, -0.0743, 0.0053, 0.0550, 0.6200],
    [0.0400, 0.0000, -0.0747, 0.0027, 0.0550, 0.7100],
    [0.0600, 0.0000, -0.0750, -0.0015, 0.0550, 0.7800],
    [0.0860, 0.0020, -0.0750, -0.0078, 0.0550, 0.8320],
    [0.1020, 0.0060, -0.0747, -0.0076, 0.0519, 0.8686],
    [0.1120, 0.0060, -0.0732, -0.0039, 0.0500, 0.8868],
    [0.1200, 0.0062, -0.0720, 0.0100, 0.0491, 0.9014],
    [0.1262, 0.0073, -0.0711, 0.0251, 0.0484, 0.9131],
    [0.1318, 0.0094, -0.0702, 0.0207, 0.0480, 0.9238],
    [0.1375, 0.0125, -0.0694, 0.0281, 0.0478, 0.9325],
    [0.1460, 0.0150, -0.0672, 0.0329, 0.0476, 0.9410],
    [0.1540, 0.0155, -0.0648, 0.0302, 0.0474, 0.9490],
    [0.1630, 0.0145, -0.0621, 0.0204, 0.0472, 0.9563],
    [0.1720, 0.0150, -0.0589, 0.0097, 0.0457, 0.9602],
    [0.1820, 0.0170, -0.0536, 0.0012, 0.0392, 0.9645],
    [0.2030, 0.0185, -0.0426, 0.0032, 0.0294, 0.9701],
    [0.2220, 0.0240, -0.0341, 0.0027, 0.0270, 0.9731],
    [0.2340, 0.0360, -0.0287, 0.0152, 0.0270, 0.9750],
    [0.2460, 0.0485, -0.0245, 0.0390, 0.0270, 0.9760],
    [0.2520, 0.0465, -0.0230, 0.0288, 0.0270, 0.9765],
    [0.2580, 0.0448, -0.0215, 0.0212, 0.0270, 0.9770],
    [0.2670, 0.0415, -0.0192, 0.0158, 0.0273, 0.9778],
    [0.2760, 0.0390, -0.0170, 0.0111, 0.0278, 0.9783],
    [0.2840, 0.0385, -0.0154, 0.0067, 0.0282, 0.9787],
    [0.2920, 0.0395, -0.0142, 0.0036, 0.0286, 0.9791],
    [0.3420, 0.0140, -0.0089, 0.0038, 0.0336, 0.9838],
    [0.3920, 0.0030, -0.0048, -0.0062, 0.0391, 0.9905],
    [0.4420, 0.0000, 0.0000, -0.0104, 0.0407, 0.9975],
    [0.4950, 0.0000, 0.0000, -0.0040, 0.0416, 1.0000],
    [0.5600, 0.0000, 0.0000, 0.0000, 0.0427, 1.0000],
];
/// Of a man: straight bridge, firm chin, flatter lips.
const SLEEK_MAN: Sleek = &[
    [-0.0500, -0.0100, -0.0140, 0.0000, 0.0800, 1.1000],
    [0.0000, -0.0100, -0.0140, 0.0037, 0.0800, 1.1600],
    [0.0200, -0.0100, -0.0147, 0.0037, 0.0795, 1.1400],
    [0.0400, -0.0110, -0.0153, 0.0063, 0.0790, 1.1300],
    [0.0600, -0.0100, -0.0160, 0.0070, 0.0785, 1.0900],
    [0.0860, -0.0070, -0.0225, 0.0017, 0.0748, 1.0475],
    [0.1100, -0.0030, -0.0270, -0.0120, 0.0620, 1.0214],
    [0.1250, 0.0000, -0.0285, -0.0135, 0.0564, 1.0086],
    [0.1370, 0.0030, -0.0297, -0.0016, 0.0520, 0.9996],
    [0.1470, 0.0030, -0.0291, -0.0015, 0.0514, 0.9976],
    [0.1558, 0.0034, -0.0279, -0.0127, 0.0509, 0.9958],
    [0.1650, 0.0040, -0.0267, -0.0088, 0.0503, 0.9950],
    [0.1740, 0.0050, -0.0251, -0.0085, 0.0481, 0.9950],
    [0.1840, 0.0060, -0.0227, -0.0137, 0.0433, 0.9950],
    [0.1950, 0.0080, -0.0202, -0.0168, 0.0380, 0.9944],
    [0.2100, 0.0100, -0.0172, -0.0098, 0.0332, 0.9927],
    [0.2300, 0.0110, -0.0136, -0.0024, 0.0296, 0.9905],
    [0.2500, 0.0100, -0.0100, 0.0010, 0.0288, 0.9888],
    [0.2680, 0.0080, -0.0086, 0.0034, 0.0281, 0.9874],
    [0.2850, 0.0060, -0.0072, 0.0047, 0.0280, 0.9861],
    [0.3000, 0.0050, -0.0060, 0.0100, 0.0280, 0.9850],
    [0.3200, 0.0030, -0.0050, 0.0120, 0.0280, 0.9867],
    [0.3420, 0.0020, -0.0039, 0.0111, 0.0283, 0.9885],
    [0.3700, 0.0010, -0.0026, 0.0096, 0.0320, 0.9910],
    [0.4000, 0.0000, -0.0015, 0.0095, 0.0360, 0.9940],
    [0.4420, 0.0000, 0.0000, 0.0078, 0.0659, 0.9982],
    [0.4900, 0.0000, 0.0000, 0.0126, 0.1000, 1.0000],
    [0.5450, 0.0000, 0.0000, 0.0070, 0.1000, 1.0000],
    [0.6000, 0.0000, 0.0000, 0.0000, 0.1000, 1.0000],
];

/// The same with the upper jaw brought forward, after other models: on a woman one line from the
/// tip of the nose over the lips to the chin, the nose a little lower.
const FULL_WOMAN: Sleek = &[
    [-0.0500, 0.0020, -0.0740, 0.0000, 0.0550, 0.6200],
    [0.0000, 0.0020, -0.0740, 0.0065, 0.0550, 0.6200],
    [0.0200, 0.0020, -0.0730, 0.0065, 0.0557, 0.6200],
    [0.0400, 0.0010, -0.0720, 0.0098, 0.0564, 0.7100],
    [0.0600, 0.0000, -0.0710, 0.0151, 0.0571, 0.7900],
    [0.0860, 0.0020, -0.0651, 0.0210, 0.0580, 0.8500],
    [0.1020, -0.0010, -0.0612, 0.0253, 0.0580, 0.8941],
    [0.1120, -0.0035, -0.0572, 0.0265, 0.0580, 0.9145],
    [0.1200, -0.0045, -0.0540, 0.0295, 0.0580, 0.9309],
    [0.1262, -0.0047, -0.0515, 0.0346, 0.0580, 0.9431],
    [0.1318, -0.0033, -0.0493, 0.0324, 0.0580, 0.9538],
    [0.1375, -0.0030, -0.0470, 0.0418, 0.0578, 0.9625],
    [0.1460, -0.0025, -0.0436, 0.0422, 0.0576, 0.9710],
    [0.1540, -0.0020, -0.0404, 0.0354, 0.0574, 0.9790],
    [0.1630, -0.0010, -0.0368, 0.0271, 0.0572, 0.9857],
    [0.1720, 0.0005, -0.0333, 0.0261, 0.0570, 0.9878],
    [0.1820, 0.0020, -0.0300, 0.0291, 0.0509, 0.9901],
    [0.2030, 0.0020, -0.0232, 0.0263, 0.0382, 0.9914],
    [0.2220, 0.0020, -0.0185, 0.0136, 0.0325, 0.9905],
    [0.2340, 0.0040, -0.0155, 0.0120, 0.0310, 0.9900],
    [0.2460, 0.0050, -0.0132, 0.0208, 0.0295, 0.9883],
    [0.2520, 0.0060, -0.0125, 0.0153, 0.0290, 0.9875],
    [0.2580, 0.0065, -0.0118, 0.0115, 0.0292, 0.9867],
    [0.2670, 0.0065, -0.0106, 0.0072, 0.0293, 0.9854],
    [0.2760, 0.0075, -0.0095, 0.0031, 0.0295, 0.9846],
    [0.2840, 0.0095, -0.0087, -0.0015, 0.0297, 0.9839],
    [0.2920, 0.0120, -0.0081, -0.0030, 0.0298, 0.9833],
    [0.3420, 0.0040, -0.0049, 0.0028, 0.0342, 0.9846],
    [0.3920, 0.0010, -0.0024, -0.0013, 0.0392, 0.9905],
    [0.4420, 0.0000, 0.0000, -0.0054, 0.0407, 0.9975],
    [0.4950, 0.0000, 0.0000, -0.0040, 0.0416, 1.0000],
    [0.5600, 0.0000, 0.0000, 0.0000, 0.0427, 1.0000],
];
/// On a man a long straight nose with a level underside, lips below each other, and a long chin.
const FULL_MAN: Sleek = &[
    [-0.0500, -0.0180, -0.0140, 0.0000, 0.0850, 1.1200],
    [0.0000, -0.0180, -0.0140, 0.0252, 0.0850, 1.2000],
    [0.0200, -0.0180, -0.0147, 0.0252, 0.0848, 1.1800],
    [0.0400, -0.0180, -0.0153, 0.0222, 0.0845, 1.1600],
    [0.0600, -0.0170, -0.0160, 0.0233, 0.0843, 1.1400],
    [0.0860, -0.0130, -0.0186, 0.0202, 0.0816, 1.0850],
    [0.1100, -0.0090, -0.0195, 0.0116, 0.0720, 1.0329],
    [0.1240, -0.0075, -0.0188, 0.0104, 0.0689, 1.0089],
    [0.1340, -0.0065, -0.0183, 0.0208, 0.0667, 0.9917],
    [0.1420, -0.0050, -0.0177, 0.0281, 0.0655, 0.9830],
    [0.1482, -0.0027, -0.0166, 0.0259, 0.0650, 0.9768],
    [0.1558, -0.0023, -0.0154, 0.0158, 0.0643, 0.9692],
    [0.1600, -0.0015, -0.0147, 0.0234, 0.0639, 0.9650],
    [0.1680, -0.0020, -0.0133, 0.0262, 0.0631, 0.9623],
    [0.1760, -0.0015, -0.0122, 0.0255, 0.0624, 0.9597],
    [0.1850, 0.0000, -0.0110, 0.0199, 0.0577, 0.9567],
    [0.1940, 0.0025, -0.0098, 0.0141, 0.0500, 0.9545],
    [0.1985, 0.0055, -0.0092, 0.0151, 0.0420, 0.9540],
    [0.2030, 0.0065, -0.0088, 0.0309, 0.0340, 0.9535],
    [0.2220, -0.0005, -0.0072, 0.0434, 0.0289, 0.9514],
    [0.2340, -0.0010, -0.0063, 0.0454, 0.0282, 0.9500],
    [0.2460, -0.0015, -0.0053, 0.0281, 0.0274, 0.9518],
    [0.2520, 0.0000, -0.0049, 0.0174, 0.0271, 0.9527],
    [0.2580, 0.0010, -0.0047, 0.0077, 0.0267, 0.9536],
    [0.2670, 0.0025, -0.0043, -0.0028, 0.0262, 0.9550],
    [0.2760, 0.0040, -0.0040, -0.0071, 0.0260, 0.9564],
    [0.2840, 0.0050, -0.0036, -0.0068, 0.0260, 0.9576],
    [0.2920, 0.0065, -0.0033, -0.0042, 0.0260, 0.9588],
    [0.3420, 0.0030, -0.0023, 0.0095, 0.0263, 0.9726],
    [0.3920, 0.0000, -0.0012, 0.0106, 0.0329, 0.9850],
    [0.4420, 0.0000, 0.0000, 0.0128, 0.0648, 0.9960],
    [0.4950, 0.0000, 0.0000, 0.0150, 0.1000, 1.0000],
    [0.5450, 0.0000, 0.0000, 0.0090, 0.1000, 1.0000],
    [0.6000, 0.0000, 0.0000, 0.0000, 0.1000, 1.0000],
];

/// How far back the edge of the jaw of the plain head lies, by the distance from the middle: on a
/// woman and on a man.
const JAW_EDGE: [[f64; 3]; 9] = [[0.0, -0.009, -0.030], [0.029, -0.014, -0.034], [0.041, -0.030, -0.055], [0.055, -0.052, -0.080], [0.081, -0.102, -0.112], [0.109, -0.154, -0.148], [0.138, -0.206, -0.184], [0.170, -0.260, -0.232], [0.202, -0.315, -0.279]];

/// The field for one face, in head heights.
pub struct Bend {
    f: Face,
    eye: [f64; 2],
    lip: f64,
    /// Nothing is changed, so nothing needs to be worked out.
    still: bool,
}

/// How much a place belongs to a pull: all within `inner` of its middle, nothing beyond `outer`.
fn pull(p: Vec3, at: [f64; 3], inner: f64, outer: f64) -> f64 {
    let d = p - v(at[0], at[1], at[2]);
    ramp(outer, inner, d.len())
}

/// What lies beyond zero, without a corner at zero.
fn beyond(t: f64) -> f64 {
    0.5 * (t + (t * t + 0.0036).sqrt())
}

impl Bend {
    pub fn new(f: &Face) -> Self {
        let plain = Face::default();
        let forms = |f: &Face| [f.width, f.depth, f.crown, f.cheeks, f.jaw, f.chin, f.nose, f.nose_y, f.mouth, f.mouth_y, f.eye_gap, f.eye_y, f.point, f.sleek, f.forward, f.maxilla];
        Self { f: *f, eye: eye(f.kin)[0], lip: mix(0.1345, 0.1565, f.kin), still: forms(f) == forms(&plain) }
    }

    /// How far the skull and the cheeks move: this takes the hair along.
    fn skull(&self, p: Vec3) -> Vec3 {
        let f = &self.f;
        let (s, q) = (p.x.signum(), v(p.x.abs(), p.y, p.z));
        // Sideways everything a little, the sides of the head most: the features stay together.
        let wide = (f.width - 1.0) * q.x * mix(0.62, 1.0, ramp(0.08, 0.34, q.x)) * ramp(-0.10, 0.16, p.y);
        // The back of the skull, from the ears on.
        let deep = -(f.depth - 1.0) * beyond(-0.30 - p.z) * ramp(-0.02, 0.26, p.y);
        // The crown, from the brows up.
        let high = (f.crown - 1.0) * beyond(p.y - 0.50);
        // The cheeks stand out forwards and to the side, the corner of the jaw to the side and, on
        // a strong one, down.
        let cheek = 0.36 * (f.cheeks - 1.0) * pull(q, [0.285, 0.225, -0.070], 0.02, 0.27);
        // A strong one widens all of the lower face, a slender one is drawn in below the ears.
        let jaw = if f.jaw > 1.0 { 0.30 * (f.jaw - 1.0) * pull(q, [0.250, 0.115, -0.190], 0.03, 0.26) } else { 0.27 * (f.jaw - 1.0) * pull(q, [0.275, 0.160, -0.200], 0.02, 0.215) };
        v(s * (wide + 0.93 * cheek + jaw), high - 0.22 * jaw, deep + 0.36 * cheek)
    }

    /// How far chin, nose, mouth and eyes move: the skin and what lies on it.
    fn features(&self, p: Vec3) -> Vec3 {
        let f = &self.f;
        let (s, q) = (p.x.signum(), v(p.x.abs(), p.y, p.z));
        let mut d = Vec3::ZERO;
        // The chin, down and a little forwards, and its tip, round or pointed.
        // The lips are wide: they rise and fall with their middle, or the corners would hang.
        let flat = v(0.42 * q.x, q.y, q.z);
        let long = 0.130 * (f.chin - 1.0) * pull(flat, [0.0, 0.005, -0.010], 0.035, 0.27);
        d += v(0.0, -long, 0.16 * long);
        // The lips keep their width whatever the chin does.
        let lips = 1.0 - 0.9 * pull(q, [0.0, self.lip, 0.090], 0.070, 0.140);
        // A long one, or one under a slender jaw or wide cheeks, stays as round as any.
        let round = (0.5 - f.point).max(0.0) + 0.6 * (f.chin - 1.0).max(0.0) + 0.9 * (1.0 - f.jaw).max(0.0) + 0.5 * (f.cheeks - 1.0).max(0.0);
        let thin = (f.point - 0.5).max(0.0);
        // Round is a U: broad from the tip up into the jaw, whose edge hangs lower beside it. The
        // numbers give back the outline of the round chins this head has had from the start.
        // It ends below the eyes.
        d.x += 0.96 * round * p.x * pull(q, [0.0, 0.108, -0.010], 0.076, 0.340) * lips * ramp(0.33, 0.25, p.y);
        d.y -= 0.0694 * round * pull(q, [0.1715, 0.0462, -0.050], 0.006, 0.203);
        // Pointed is a V with a slightly longer tip, which stays round itself.
        let tip = pull(q, [0.0, 0.030, -0.010], 0.05, 0.215);
        d += v(-0.30 * thin * p.x * tip * lips, -0.012 * thin * tip, 0.0);
        // The nose, out of the face, and up or down with its bridge.
        let nose = pull(q, [0.0, 0.234, 0.120], 0.012, 0.105);
        d += v(0.22 * (f.nose - 1.0) * p.x * nose, 0.0, 0.036 * (f.nose - 1.0) * nose);
        d.y += 0.01 * f.nose_y * pull(if p.y < 0.2 { flat } else { q }, [0.0, 0.250, 0.100], 0.050, 0.170);
        // The mouth with its lips.
        d.x += (f.mouth - 1.0) * p.x * pull(q, [0.0, self.lip, 0.090], 0.075, 0.165);
        d.y += 0.01 * f.mouth_y * pull(flat, [0.0, self.lip, 0.090], 0.055, 0.145);
        // Each eye goes as a whole, whatever its depth, and the brow over it with it.
        let near = |x: f64| ramp(0.225, 0.110, (x - self.eye[0]).hypot(0.92 * (p.y - self.eye[1] - 0.02))) * ramp(-0.16, -0.06, p.z);
        d.x += s * (f.eye_gap - 1.0) * self.eye[0] * near(q.x) * ramp(0.0, 0.07, q.x);
        d.y += 0.01 * f.eye_y * (near(p.x) + near(-p.x)).min(1.0);
        d
    }

    /// The way from the soft face to the sleek one.
    fn sleek(&self, p: Vec3) -> Vec3 {
        let f = &self.f;
        if f.sleek == 0.0 {
            return Vec3::ZERO;
        }
        let full = |set: Sleek, full: Sleek| {
            let (a, b) = (lookup(set, p.y), lookup(full, p.y));
            [0, 1, 2, 3, 4, 5].map(|i| mix(a[i], b[i], f.maxilla))
        };
        let (woman, man) = (full(SLEEK_WOMAN, FULL_WOMAN), full(SLEEK_MAN, FULL_MAN));
        let [_, up, back, out, span, wide] = [0, 1, 2, 3, 4, 5].map(|i| mix(woman[i], man[i], f.kin));
        // Nose and lips rise, cheeks and jaw stay at their height; the sides and the back of the
        // head, where the hair grows, stay altogether.
        let (x, front) = (p.x.abs(), ramp(-0.32, 0.03, p.z));
        // Beside the bridge of the nose the eyes keep their place.
        let reach = mix(0.17, 0.105, ramp(0.160, 0.230, p.y));
        let middle = ramp(reach, 0.3 * reach, x) * front;
        // The square jaw of a man reaches further back than the slender one of a woman.
        let sides = ramp(mix(-0.27, -0.40, f.kin), mix(-0.05, -0.12, f.kin), p.z);
        let mut d = v((wide - 1.0) * p.x * sides, up * middle, back * front + out * (-(x / span).powi(2)).exp() * front);
        // The chin ends in a corner.
        let tip = pull(v(0.6 * x, p.y, p.z), [0.0, 0.007, -0.010 - 0.021 * f.kin], 0.010, 0.070);
        d += v(0.0, mix(-0.001, -0.004, f.kin), mix(0.008, 0.004, f.kin)) * tip;
        // The corner of a man's jaw, out and down.
        let corner = 0.020 * f.kin * pull(v(x, p.y, p.z), [0.235, 0.150, -0.230], 0.02, 0.17);
        d += v(corner * p.x.signum(), -0.30 * corner, 0.0);
        // The edge of the jaw is its lowest line: behind it the underside climbs to the neck.
        let edge = lookup(&JAW_EDGE, x);
        let behind = mix(edge[1], edge[2], f.kin) - p.z;
        let b = behind.max(0.0);
        d.y += 0.020 * b / (b + 0.010) * ramp(-0.245, -0.200, p.z) * ramp(0.150, 0.105, p.y) * ramp(0.200, 0.155, x);
        d.z += if f.sleek > 0.0 { self.jutting(p) / f.sleek } else { 0.0 };
        if f.kin > 0.0 {
            // Bone under the skin of a man: a ridge at the brows, the eyes behind it, the cheekbone
            // and below it a cheek that falls in. From three quarters they draw the far side.
            let at = |y: f64, z: f64, side: f64, r: [f64; 2]| pull(v(x, p.y, p.z), [side, y, z], r[0], r[1]);
            let (ridge, socket) = (at(0.475, 0.045, 0.115, [0.030, 0.115]), at(0.405, 0.035, 0.060, [0.010, 0.060]));
            let (bone, cheek) = (at(0.300, -0.060, 0.235, [0.020, 0.115]), at(0.185, -0.060, 0.205, [0.020, 0.115]));
            let out = 0.012 * bone - 0.013 * cheek;
            d += v(out * p.x.signum(), 0.0, 0.013 * ridge - 0.012 * socket + 0.008 * bone - 0.006 * cheek) * f.kin;
        }
        d * f.sleek
    }

    /// How far the chin of a sleek face comes forward, in head heights.
    pub(crate) fn advance(&self) -> f64 {
        mix(mix(0.070, 0.020, self.f.kin) * self.f.forward, mix(0.080, 0.034, self.f.kin), self.f.maxilla) * self.f.sleek
    }

    /// The jaw coming forward under the upper lip: the chin all of it, the hollow over it less, the
    /// lower lip a third, the jaw less and less towards the ear.
    fn jutting(&self, p: Vec3) -> f64 {
        const LIPS: [[f64; 2]; 13] = [[-0.050, 1.0], [0.0, 1.0], [0.060, 0.98], [0.086, 0.78], [0.102, 0.69], [0.112, 0.64], [0.120, 0.50], [0.1262, 0.36], [0.1318, 0.20], [0.1375, 0.08], [0.146, 0.02], [0.154, 0.0], [1.0, 0.0]];
        let far = self.advance();
        if far == 0.0 {
            return 0.0;
        }
        let y = p.y - 0.022 * self.f.kin * ramp(0.060, 0.120, p.y);
        let middle = (-(p.x / 0.055).powi(2)).exp();
        let side = ramp(0.200, 0.030, y);
        // With the upper jaw forward the table has the middle already.
        far * mix(side, mix(lookup(&LIPS, y)[1], side, self.f.maxilla), middle) * ramp(-0.300, -0.060, p.z)
    }

    /// Where a place of the skin goes, and with it all that lies on it.
    pub fn skin(&self, p: Vec3) -> Vec3 {
        if self.still {
            return p;
        }
        // The neck stays where the body holds it.
        let free = ramp(-0.060, 0.045, p.y).max(ramp(-0.150, -0.060, p.z));
        p + (self.skull(p) + self.features(p) + self.sleek(p)) * free
    }

    /// Where a place in the hair goes. What stands or hangs off the head goes along with the place
    /// of the head beside it, and what lies on the shoulders stays there.
    pub fn hair(&self, p: Vec3) -> Vec3 {
        if self.still {
            return p;
        }
        let mid = v(0.0, 0.52, -0.33);
        let d = p - mid;
        let far = v(d.x / 0.43, d.y / 0.60, d.z / 0.52).len();
        // Locks beside a sleek face go back with it.
        let back = if self.f.sleek > 0.0 { v(0.0, 0.0, self.sleek(p).z.min(0.0)) } else { Vec3::ZERO };
        p + self.skull(if far > 1.0 { mid + d / far } else { p }) * ramp(-0.55, 0.02, p.y) + back * ramp(-0.24, -0.02, p.y)
    }

    /// Where glasses go: with the eyes, whole.
    pub fn worn(&self, p: Vec3) -> Vec3 {
        if self.still {
            return p;
        }
        let (s, f) = (p.x.signum(), &self.f);
        let lens = v(s * self.eye[0], self.eye[1], 0.10);
        let own = self.skull(lens) + v(s * (f.eye_gap - 1.0) * self.eye[0], 0.01 * f.eye_y, 0.0) + self.sleek(lens);
        let front = ramp(-0.10, 0.02, p.z);
        p + v(own.x * ramp(0.0, 0.06, p.x.abs()), own.y, own.z) * front + self.skull(p) * (1.0 - front)
    }
}

/// How the eyes and brows were before single measures changed them: those of the base, or of the
/// shape that was named.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Home {
    /// Width, height, tilt, lid, lashes, their flick, and iris.
    pub eye: [f64; 7],
    pub cut: Cut,
    /// Size, height and tilt.
    pub brow: [f64; 3],
    pub line: BrowCut,
}

/// One measure of a face: the part and key that set it, where it rests, and how far it may go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limit {
    pub part: &'static str,
    pub key: &'static str,
    pub home: f64,
    pub low: f64,
    pub high: f64,
}

/// The measures that share one room: how far they may go all together, 1 being as far as each
/// alone.
const HEAD: std::ops::Range<usize> = 0..7;
const FEATURES: std::ops::Range<usize> = 8..14;
const EYES: std::ops::Range<usize> = 14..23;
const BROWS: std::ops::Range<usize> = 33..41;

/// How far a line from chin to cheek falls inwards of a straight one, at its deepest place.
fn hollow(edge: &[Vec3]) -> f64 {
    let mut most = 0.0f64;
    for far in [3, 5] {
        for i in far..edge.len() - far {
            let (a, b, p) = (edge[i - far], edge[i + far], edge[i]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            // Left of the way up is inside the face.
            most = most.max(((p.y - a.y) * dx - (p.x - a.x) * dy) / dx.hypot(dy).max(1e-9));
        }
    }
    most
}

impl Face {
    /// How hollow the outline of the plain head is, and that of this face.
    pub fn hollows(&self) -> [f64; 2] {
        let plain = Face { kin: self.kin, ..Self::default() };
        let edge = Head { face: &plain, neck: [NECK; 3], tuck: 0.0 }.outline();
        let b = Bend::new(self);
        [hollow(&edge), hollow(&edge.iter().map(|p| b.skin(*p)).collect::<Vec<_>>())]
    }

    /// What of a face its pictures show: without the measures that bend skin and picture alike,
    /// without the colours of the iris, and without the brows, which are a piece of their own.
    pub fn in_paint(&self) -> Self {
        let p = Self::default();
        let home = Home { brow: p.home.brow, line: p.home.line, ..self.home };
        Self {
            home,
            gaze: p.gaze,
            brow: p.brow,
            brow_cut: p.brow_cut,
            brow_y: p.brow_y,
            brow_size: p.brow_size,
            brow_tilt: p.brow_tilt,
            width: p.width,
            depth: p.depth,
            crown: p.crown,
            cheeks: p.cheeks,
            jaw: p.jaw,
            chin: p.chin,
            point: p.point,
            ears: p.ears,
            // Only the shade of the nose: a few steps of it do.
            sleek: (4.0 * self.sleek).round() / 4.0,
            forward: p.forward,
            maxilla: (4.0 * self.maxilla).round() / 4.0,
            nose_y: p.nose_y,
            mouth: p.mouth,
            mouth_y: p.mouth_y,
            eye_gap: p.eye_gap,
            eye_y: p.eye_y,
            ..*self
        }
    }

    /// Note the present eyes and brows as where they rest.
    pub fn at_home(mut self) -> Self {
        self.home = Home {
            eye: [self.eye_width, self.eye_height, self.eye_tilt, self.lid, self.lash_size, self.flick, self.iris_size],
            cut: self.cut,
            brow: [self.brow_size, self.brow_y, self.brow_tilt],
            line: self.brow_cut,
        };
        self
    }

    /// Every measure with its limits. Those of the head lie around the finished heads; eyes and
    /// brows may go a way from the shape that was chosen.
    pub fn limits(&self) -> [Limit; 45] {
        let h = &self.home;
        let at = |part, key, home: f64, low: f64, high: f64| Limit { part, key, home: home.clamp(low, high), low, high };
        // A share of the chosen shape, or a way from it, but never past what suits any eye.
        let by = |part, key, home: f64, [a, b]: [f64; 2], [low, high]: [f64; 2]| at(part, key, home, (home * a).max(low.min(home)), (home * b).min(high.max(home)));
        let off = |part, key, home: f64, [a, b]: [f64; 2], [low, high]: [f64; 2]| at(part, key, home, (home + a).max(low.min(home)), (home + b).min(high.max(home)));
        let ([wide, tall, tilt, lid, lash, flick, iris], [size, y, slant], c, b) = (h.eye, h.brow, &h.cut, &h.line);
        [
            at("head", "width", 1.0, 0.90, 1.10),
            at("head", "depth", 1.0, 0.87, 1.13),
            at("head", "crown", 1.0, 0.91, 1.12),
            at("head", "cheeks", 1.0, 0.87, 1.13),
            at("head", "jaw", 1.0, 0.86, 1.15),
            at("head", "chin", 1.0, 0.76, 1.26),
            at("head", "point", 0.5, 0.0, 1.0),
            at("head", "ears", 1.0, 0.78, 1.25),
            at("nose", "size", 1.0, 0.40, 1.50),
            at("nose", "y", 0.0, -2.0, 2.0),
            at("mouth", "width", 1.0, 0.68, 1.45),
            at("mouth", "y", 0.0, -1.7, 1.8),
            at("eyes", "gap", 1.0, 0.92, 1.09),
            at("eyes", "y", 0.0, -2.0, 2.0),
            by("eyes", "width", wide, [0.88, 1.12], [0.76, 1.20]),
            by("eyes", "height", tall, [0.82, 1.18], [0.55, 1.42]),
            off("eyes", "tilt", tilt, [-5.0, 5.0], [-11.0, 10.0]),
            off("eyes", "lid", lid, [-0.20, 0.30], [0.0, 0.46]),
            off("eyes", "peak", c.peak, [-0.45, 0.45], [-0.60, 0.70]),
            off("eyes", "top", c.top, [-0.55, 0.55], [-0.75, 1.0]),
            off("eyes", "bottom", c.bottom, [-0.45, 0.45], [-0.70, 0.60]),
            off("eyes", "inner", c.inner, [-0.22, 0.22], [-0.38, 0.28]),
            off("eyes", "outer", c.outer, [-0.24, 0.24], [-0.38, 0.40]),
            by("eyes", "iris", iris, [0.85, 1.14], [0.80, 1.18]),
            at("eyes", "pupil", 1.0, 0.60, 1.45),
            at("eyes", "shine", 1.0, 0.0, 1.50),
            at("eyes", "fold", self.fold.min(1.9), 0.0, 1.9),
            by("lashes", "size", lash, [0.60, 1.35], [0.50, 1.45]),
            off("lashes", "flick", flick, [-0.35, 0.35], [-0.50, 0.60]),
            at("lashes", "band", 1.0, 0.50, 1.60),
            at("lashes", "wing", 1.0, 0.0, 1.50),
            at("lashes", "long", 1.0, 0.30, 1.50),
            at("lashes", "lower", 1.0, 0.0, 1.40),
            by("brows", "size", size, [0.50, 1.60], [0.35, 2.60]),
            off("brows", "y", y, [-1.4, 2.2], [-1.6, 3.0]),
            off("brows", "tilt", slant, [-8.0, 8.0], [-14.0, 14.0]),
            off("brows", "arch", b.arch, [-0.50, 0.70], [0.0, 1.80]),
            off("brows", "peak", b.peak, [-0.20, 0.20], [0.30, 0.84]),
            by("brows", "length", b.length, [0.82, 1.14], [0.15, 1.26]),
            off("brows", "inner", b.inner, [-0.45, 0.45], [0.0, 2.0]),
            off("brows", "outer", b.outer, [-0.45, 0.45], [0.0, 1.4]),
            at("brows", "corner", b.corner, 0.0, 1.0),
            at("head", "sleek", 0.0, 0.0, 1.0),
            at("head", "forward", 0.0, 0.0, 1.0),
            at("head", "maxilla", 1.0, 0.0, 1.0),
        ]
    }

    /// The same measures, to be set.
    fn slots(&mut self) -> [&mut f64; 45] {
        let [band, wing, long, lower] = &mut self.lash_cut;
        let (c, b) = (&mut self.cut, &mut self.brow_cut);
        [
            &mut self.width, &mut self.depth, &mut self.crown, &mut self.cheeks, &mut self.jaw, &mut self.chin, &mut self.point, &mut self.ears,
            &mut self.nose, &mut self.nose_y, &mut self.mouth, &mut self.mouth_y, &mut self.eye_gap, &mut self.eye_y,
            &mut self.eye_width, &mut self.eye_height, &mut self.eye_tilt, &mut self.lid, &mut c.peak, &mut c.top, &mut c.bottom, &mut c.inner, &mut c.outer,
            &mut self.iris_size, &mut self.pupil, &mut self.shine, &mut self.fold, &mut self.lash_size, &mut self.flick, band, wing, long, lower,
            &mut self.brow_size, &mut self.brow_y, &mut self.brow_tilt, &mut b.arch, &mut b.peak, &mut b.length, &mut b.inner, &mut b.outer, &mut b.corner,
            &mut self.sleek, &mut self.forward, &mut self.maxilla,
        ]
    }

    /// The nearest good-looking face: every measure within its limits, no crowd of extreme ones at
    /// once, and the features clear of each other.
    pub fn settled(&self) -> Self {
        let mut f = *self;
        let limits = f.limits();
        let mut slots = f.slots();
        for (x, l) in slots.iter_mut().zip(&limits) {
            **x = x.clamp(l.low, l.high);
        }
        // One measure may go all the way, and two; the more there are, the less of each.
        for (group, most) in [(HEAD, 1.40), (FEATURES, 1.60), (EYES, 1.50), (BROWS, 1.60)] {
            let way = |x: f64, l: &Limit| if x > l.home { (x - l.home) / (l.high - l.home).max(1e-9) } else { (x - l.home) / (l.home - l.low).max(1e-9) };
            let far = group.clone().map(|i| way(*slots[i], &limits[i]).powi(2)).sum::<f64>().sqrt();
            if far > most {
                for i in group {
                    *slots[i] = limits[i].home + (*slots[i] - limits[i].home) * most / far;
                }
            }
        }
        // From the cheeks to the chin a face is full: what would make a hollow in its outline, or a
        // knob of the chin, goes back until there is none.
        let plain = Face { kin: f.kin, ..Self::default() };
        let edge = Head { face: &plain, neck: [NECK; 3], tuck: 0.0 }.outline();
        // As much as the finished faces of the cast have.
        let most = hollow(&edge) + 0.0095;
        for _ in 0..12 {
            let b = Bend::new(&f);
            if hollow(&edge.iter().map(|p| b.skin(*p)).collect::<Vec<_>>()) <= most {
                break;
            }
            for (x, l) in [&mut f.cheeks, &mut f.jaw, &mut f.chin, &mut f.point].into_iter().zip(&limits[3..7]) {
                *x = l.home + (*x - l.home) * 0.87;
            }
        }
        // Lips keep clear of the nose and of the edge of the chin.
        let (lip, nose) = (mix(0.1345, 0.1565, f.kin), mix(0.232, 0.250, f.kin));
        let gap = (nose + 0.01 * f.nose_y) - (lip + 0.01 * f.mouth_y);
        let short = (0.082 - gap).max(0.0);
        f.nose_y += 50.0 * short;
        f.mouth_y -= 50.0 * short;
        let rest = lip + 0.01 * f.mouth_y + 0.075 * (f.chin - 1.0);
        f.mouth_y += 100.0 * (0.108 - rest).max(0.0);
        // An eye is never taller than round, small ones do not drift apart, and the brow lies over
        // the lashes.
        f.eye_height = f.eye_height.min(1.46 * f.eye_width);
        f.eye_gap = f.eye_gap.min(1.09 - 0.60 * (0.95 - f.eye_width).max(0.0));
        let [at, half] = eye(f.kin);
        let over = f.ink.map_or(0.030 * f.lash_size, |d| half[0] * f.lash_size * (f.lash_cut[0] * d.thick(0.5) + if d.bumps { 1.15 } else { 0.62 } * f.lash_cut[2] * d.tallest()));
        let lid = at[1] + half[1] * f.eye_height * (1.0 - 0.45 * f.lid) + over;
        let low = crate::kin::level(f.kin) + 0.01 * f.brow_y - 0.0060 * f.brow_size;
        f.brow_y += 100.0 * (lid + 0.008 - low).clamp(0.0, 0.045);
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_face_is_left_alone_and_the_neck_always() {
        let plain = Bend::new(&Face::default());
        let odd = Bend::new(&Face { width: 1.08, depth: 0.9, crown: 1.09, jaw: 1.14, chin: 1.2, point: 0.0, mouth: 1.3, ..Default::default() });
        for i in 0..60 {
            let a = f64::from(i) / 60.0 * std::f64::consts::TAU;
            let p = v(0.36 * a.sin(), 0.5 + 0.4 * (3.0 * a).cos(), -0.33 + 0.4 * a.cos());
            assert_eq!((plain.skin(p), plain.hair(p)), (p, p));
            // Where the skin of the body begins nothing may move, or a gap would open.
            let ring = v(0.14 * a.sin(), -0.066, -0.39 + 0.145 * a.cos());
            assert!((odd.skin(ring) - ring).len() < 1e-12, "{ring:?}");
        }
    }

    #[test]
    fn no_measure_folds_the_skin() {
        // Neighbouring places keep their order: the field never squeezes a stretch to nothing.
        let all = Face::default().limits();
        for (i, l) in all.iter().enumerate().filter(|(i, l)| *i < 14 || l.key == "sleek") {
            for x in [l.low, l.high] {
                let mut f = Face::default();
                *f.slots()[i] = x;
                let b = Bend::new(&f);
                for k in 0..4000 {
                    let r = |n: u32| f64::from((k * 7919 + n * 104_729) % 10_007) / 10_007.0;
                    let p = v(0.8 * r(1) - 0.4, 1.1 * r(2) - 0.05, 0.95 * r(3) - 0.80);
                    for d in [Vec3::X, Vec3::Y, Vec3::Z] {
                        let k = ((b.skin(p + d * 1e-4) - b.skin(p)) * 1e4).dot(d);
                        assert!((0.45..1.7).contains(&k), "{} {} = {x}: a stretch of {k:.2} at {p:?}", l.part, l.key);
                    }
                }
            }
        }
    }
}
