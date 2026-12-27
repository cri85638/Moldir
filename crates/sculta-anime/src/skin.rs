//! The skin of the body as an illustrator paints it: the soft colours of finished bodies and the few
//! marks an inker gives bare skin. A teenager has a plain top and shorts in the picture itself.

use crate::mesh::Far;
use crate::body::{hand_side, spot, Figure, Patch, Spot};
use crate::mesh::{lookup, mix, ramp};
use crate::paint::{edge, mix3, oval, times, tint, Curve, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// The colours of the picture.
#[derive(Debug, Clone, Copy)]
pub struct Colours {
    pub skin: Rgb,
    /// Of the plain layer painted on whoever always stays dressed; a grown-up is one plain colour
    /// from the shoulders to the thighs, as smooth as a doll.
    pub under: Option<Rgb>,
    /// How warm the skin gets in folds and over bones: 1 as on finished bodies, 0 plain.
    pub warmth: f64,
    /// The top of the plain layer has straps; without them it does not show in an open neck.
    pub straps: bool,
    /// The lighter skin that a bikini top and shorts kept from the sun.
    pub tan: Option<Rgb>,
    pub nails: Option<Rgb>,
}

/// Edge of the plain layer around the neck and along the arm, by height: how far from the middle
/// it begins and ends.
const TOP: [[f64; 3]; 13] = [
    [0.800, -0.050, 0.200],
    [0.890, -0.034, 0.170],
    [0.898, -0.029, 0.118],
    [0.905, -0.022, 0.098],
    [0.914, -0.010, 0.085],
    [0.922, 0.002, 0.077],
    [0.929, 0.013, 0.071],
    [0.938, 0.022, 0.066],
    [0.949, 0.030, 0.0625],
    [0.961, 0.0350, 0.0600],
    [0.975, 0.0370, 0.0585],
    [0.990, 0.0370, 0.0580],
    [1.050, 0.0370, 0.0580],
];

/// How far a place of the finished body lies outside the plain layer painted on it, in shares of
/// the height from the sole to the foot of the neck, below zero on the cloth; and how far from the
/// nearest of its bands.
#[must_use]
pub fn under(at: Vec3, male: bool, straps: bool) -> [f64; 2] {
    let x = at.x.abs();
    let (low, high) = if male { (0.545, 0.716) } else { (0.583 + 0.012 * ramp(0.045, 0.095, x), 0.715) };
    let shorts = (low - at.y).max(at.y - high);
    let mut out = [shorts, (at.y - high + 0.0075).abs() - 0.0075];
    if !male && at.y > 0.75 {
        const LOW: f64 = 0.834;
        let [_, inner, outer] = lookup(&TOP, at.y);
        // Along a slope the edge is nearer than straight across.
        let across = |k: usize, d: f64| { let r = |y: f64| lookup(&TOP, y)[k]; let slope = (r(at.y + 0.002) - r(at.y - 0.002)) / 0.004; d / slope.far(1.0) };
        let edge = if straps { across(1, inner - x) } else { at.y - 0.926 };
        let top = (LOW - at.y).max(edge).max(across(2, x - outer));
        out = [top, (at.y - LOW - 0.0085).abs() - 0.0085];
    }
    out
}

/// The picture of the skin. It shows a body as it was made, so most measures of a figure leave it as
/// it is: only `male`, `muscle` and what moves its points in the picture change it.
pub fn paint(c: Colours, fig: &Figure, patches: &[Patch]) -> Image {
    let Colours { skin: brown, under: layer, warmth, straps, tan, nails } = c;
    let skin = brown;
    // On brown skin what is warm in the finished one would burn.
    let warmth = warmth * if tan.is_some() { 0.6 } else { 1.0 };
    let pale = Pale::new(&plain_figure(fig));
    let cloth = layer.unwrap_or(skin);
    let marks = Marks::new(fig);
    let plain_body = Figure::model(fig.male > 0.5);
    let hand = crate::fingers::Hand::new(&plain_body, plain_body.reach(), plain_body.sole());
    let uv: Vec<[[f32; 2]; 3]> = patches.iter().map(|p| p.uv).collect();
    let (dark, light) = (tint(cloth, [0.80, 0.77, 0.88]), mix3(cloth, [1.0; 3], 0.35));
    let male = fig.male > 0.5;
    // The ends of the bow need more of it than plain skin.
    let fine = if tan.is_some() { 2 } else { 1 };
    Image::cover(2048 * fine, 1024 * fine, skin, &uv, |n, k, [u, w]| {
        let p = &patches[n];
        let tone = [0, 1, 2].map(|i| (0..3).map(|j| k[j] * f64::from(p.tone[j][i])).sum::<f64>());
        let at = p.at[0] * k[0] + p.at[1] * k[1] + p.at[2] * k[2];
        let warmth = if layer.is_none() { warmth * plain(at, male) } else { warmth };
        let tone = tone.map(|t| 1.0 + (t - 1.0) * warmth);
        let skin = tan.map_or(brown, |light| mix3(brown, light, pale.on(at)));
        let mut bare = tint(marks.on(skin, spot(u, w)), tone);
        if let Some(above) = hand_side(u, w).filter(|_| at.x.abs() > 0.3 && at.y > 0.8) {
            bare = hand.on(bare, skin, at, above);
        }
        if let Some(c) = nails.filter(|_| p.nail) {
            // One clean colour with a light along it.
            return mix3(c, [1.0; 3], 0.10 * tone[1].clamp(0.0, 1.0));
        }
        if at.z > 0.0 && at.x.abs() < 0.03 && (0.71..0.78).contains(&at.y) {
            // The navel: a short stroke in a soft dimple.
            let far = |wide: f64, tall: f64| oval([at.x, at.y], [0.0, 0.7395], [wide, tall], 0.0);
            bare = mix3(bare, tint(skin, [0.955, 0.80, 0.765]), 0.7 * edge(far(0.0052, 0.0092), 0.0060));
            bare = mix3(bare, tint(skin, [0.80, 0.55, 0.50]), 0.75 * edge(far(0.0011, 0.0046), 0.0012));
        }
        let [far, band] = if layer.is_none() || at.y < 0.44 || at.x.abs() > 0.13 { [1.0; 2] } else { under(at, male, straps) };
        if far > 0.006 {
            return bare;
        }
        // Cloth lies a little in the skin: a soft shade beside it, its edge drawn, and a broad band
        // where it holds.
        let beside = mix3(bare, tint(skin, [0.93, 0.76, 0.72]), 0.75 * edge((far - 0.0012).abs() - 0.0009, 0.0022));
        let held = edge(band, 0.0010);
        let grey = 0.5 * (tone[1] + tone[2]);
        let mut worn = times(mix3(cloth, light, 0.55 * held), mix(1.0, grey, 0.45));
        worn = mix3(worn, dark, 0.80 * edge(band.abs() - 0.0005, 0.0010));
        worn = mix3(worn, dark, 0.75 * edge((far + 0.0042).abs() - 0.0004, 0.0009) * (1.0 - held));
        mix3(beside, worn, edge(far, 0.0012))
    })
}

fn plain_figure(fig: &Figure) -> Figure {
    Figure::model(fig.male > 0.5)
}

/// Where a bikini top and shorts kept the sun off, in the measures of the finished body. The straps
/// are pieces of their own, see [`crate::cloth::Tailor::strap_marks`].
struct Pale {
    /// Shoulder joint sideways; heights of the band of the top and of the shorts.
    joint: f64,
    band: [f64; 2],
    shorts: [f64; 2],
    bow: [Curve; 3],
}

impl Pale {
    fn new(fig: &Figure) -> Self {
        let up = |share: f64| (fig.y(share) - fig.sole()) / fig.reach();
        let j = fig.shoulder().x / fig.reach();
        Self {
            joint: j,
            band: [up(0.812), up(0.885)],
            shorts: [up(0.554), up(0.700)],
            // The tied ends of the top: a loop to the side and two ends that hang.
            bow: [
                Curve::new(&[[0.000, up(0.811), 0.0010], [0.007, up(0.8135), 0.0011], [0.0135, up(0.8080), 0.0011], [0.0110, up(0.8015), 0.0010], [0.0050, up(0.8045), 0.0010], [0.000, up(0.8090), 0.0012]]),
                Curve::new(&[[0.000, up(0.810), 0.0013], [0.0030, up(0.798), 0.0014], [0.0062, up(0.785), 0.0012]]),
                Curve::new(&[[0.000, up(0.810), 0.0012], [0.0012, up(0.797), 0.0013], [0.0015, up(0.788), 0.0011]]),
            ],
        }
    }

    /// 1 on the light skin, 0 on the brown.
    fn on(&self, at: Vec3) -> f64 {
        const SOFT: f64 = 0.0022;
        let (x, y) = (at.x.abs(), at.y);
        if x > 0.95 * self.joint && y > self.band[0] - 0.02 && y > self.band[1] - 0.05 {
            return 0.0;
        }
        let front = at.z > -0.01;
        // Shorts, a little longer outside than inside.
        let hem = self.shorts[0] + 0.010 * (0.5 - x / 0.09);
        let mut far = (hem - y).max(y - self.shorts[1]);
        // The top: across the chest in front, tied so narrow behind that nothing shows of it.
        let top = self.band[1] - 0.020 * ramp(0.45 * self.joint, 0.95 * self.joint, x) - 0.012 * ramp(0.30 * self.joint, 0.0, x);
        if front {
            far = far.min((self.band[0] - y).max(y - top));
        }
        let mut k = edge(far, SOFT);
        if front && x < 0.03 && (self.band[0] - 0.05..self.band[0] + 0.01).contains(&y) {
            k = self.bow.iter().map(|c| c.at([x, y], 0.0014)).fold(k, f64::max);
        }
        k
    }
}

/// How much of the warm and dark places of the finished body a grown-up keeps there: nothing on the
/// trunk and the hips, more and more down the thighs and towards the hands. The arms of a man stay
/// nearly plain, where these places look like stains.
fn plain(at: Vec3, male: bool) -> f64 {
    let leg = ramp(0.48, 0.30, at.y);
    let x = at.x.abs();
    let arm = if at.y < 0.80 { 0.0 } else if male { 0.20 * ramp(0.10, 0.17, x) + 0.80 * ramp(0.395, 0.435, x) } else { ramp(0.085, 0.150, x) };
    leg.max(arm)
}

/// The few marks an inker gives bare skin: collar bones, the furrow of the spine and the knees, and
/// on a trained body its muscles, in soft shades without a line.
struct Marks {
    lines: [Curve; 6],
    belly: Vec<Curve>,
    chest: Vec<Curve>,
    arm: Vec<(Curve, Option<bool>)>,
    /// How much of the muscles shows: from a trained body on, all of it on the strongest.
    strong: f64,
    /// Where the points of the torso lie, once for a coarse net: the picture asks many times.
    net: Vec<Vec3>,
    girth: f64,
    male: f64,
}

const NET: [usize; 2] = [48, 56];

impl Marks {
    fn new(fig: &Figure) -> Self {
        let plain = Figure::model(fig.male > 0.5);
        let form = plain.torso(0.0);
        Self {
            lines: [
                Curve::new(&[[0.0000, -0.0165, 0.0010], [0.0100, -0.0140, 0.0016], [0.0175, -0.0040, 0.0003]]),
                Curve::new(&[[0.0190, 0.0060, 0.0003], [0.0165, 0.0150, 0.0012], [0.0110, 0.0215, 0.0002]]),
                Curve::new(&[[0.1005, 0.0000, 0.0011], [0.0880, 0.0015, 0.0009], [0.0790, 0.0045, 0.0002]]),
                Curve::new(&[[0.0085, 0.9360, 0.0012], [0.0200, 0.9400, 0.0014], [0.0400, 0.9455, 0.0009], [0.0600, 0.9440, 0.0002]]),
                Curve::new(&[[0.0, 0.9000, 0.0002], [0.0, 0.8200, 0.0014], [0.0, 0.7300, 0.0018], [0.0, 0.6750, 0.0002]]),
                Curve::new(&[[0.0340, 0.9050, 0.0002], [0.0300, 0.8700, 0.0014], [0.0400, 0.8400, 0.0014], [0.0580, 0.8450, 0.0002]]),
            ],
            // The middle, the flanks, the three furrows across and the groin, where the form has them.
            belly: vec![
                Curve::new(&[[0.0, 0.8150, 0.0002], [0.0, 0.7900, 0.0012], [0.0, 0.7600, 0.0010], [0.0, 0.7000, 0.0008], [0.0, 0.6750, 0.0002]]),
                Curve::new(&[[0.0450, 0.8020, 0.0002], [0.0440, 0.7650, 0.0014], [0.0410, 0.7100, 0.0014], [0.0330, 0.6550, 0.0002]]),
                Curve::new(&[[0.0030, 0.7690, 0.0004], [0.0180, 0.7670, 0.0010], [0.0350, 0.7730, 0.0002]]),
                Curve::new(&[[0.0030, 0.7350, 0.0004], [0.0180, 0.7330, 0.0010], [0.0350, 0.7360, 0.0002]]),
                Curve::new(&[[0.0030, 0.7030, 0.0002], [0.0180, 0.7010, 0.0007], [0.0320, 0.7050, 0.0002]]),
                Curve::new(&[[0.0800, 0.6900, 0.0002], [0.0640, 0.6560, 0.0014], [0.0430, 0.6180, 0.0002]]),
            ],
            // The lower edge of the plates and the furrow between them.
            chest: vec![
                Curve::new(&[[0.0040, 0.8280, 0.0004], [0.0200, 0.8180, 0.0016], [0.0400, 0.8150, 0.0022], [0.0600, 0.8190, 0.0020], [0.0800, 0.8330, 0.0010], [0.0930, 0.8520, 0.0002]]),
                Curve::new(&[[0.0, 0.9080, 0.0002], [0.0, 0.8700, 0.0014], [0.0, 0.8300, 0.0006]]),
            ],
            arm: arm_marks(),
            strong: ramp(0.45, 1.70, fig.shape.muscle) * if fig.whole() { 1.0 } else { 0.0 },
            net: (0..=NET[1]).flat_map(|j| (0..=NET[0]).map(move |i| (i, j))).map(|(i, j)| form.at(PI * i as f64 / NET[0] as f64, plain.y(0.56 + 0.44 * j as f64 / NET[1] as f64))).collect(),
            girth: plain.girth,
            male: fig.male,
        }
    }

    /// The point of the torso at an angle and a height.
    fn place(&self, a: f64, share: f64) -> Vec3 {
        let (x, y) = (a / PI * NET[0] as f64, (share - 0.56) / 0.44 * NET[1] as f64);
        let (i, j) = ((x.max(0.0) as usize).min(NET[0] - 1), (y.max(0.0) as usize).min(NET[1] - 1));
        let p = |i: usize, j: usize| self.net[j * (NET[0] + 1) + i];
        p(i, j).lerp(p(i + 1, j), x - i as f64).lerp(p(i, j + 1).lerp(p(i + 1, j + 1), x - i as f64), y - j as f64)
    }

    /// The plain colour `skin` with the marks of a place in the picture.
    fn on(&self, skin: Rgb, at: Spot) -> Rgb {
        let (shade, ink) = (tint(skin, [0.965, 0.830, 0.800]), tint(skin, [0.80, 0.56, 0.52]));
        let marks = &self.lines;
        match at {
            Spot::End => skin,
            Spot::Arm(round, t) => arm_shade(skin, &self.arm, self.strong, round, t),
            Spot::Leg(a, share) => {
                // Round the leg in shares of its girth, and up from the middle of the knee.
                let q = [a * 0.032, (share - 0.372) * 0.80];
                // The cap of the knee: its lower edge and a hollow to each side of it.
                let cap = marks[0].at(q, 0.0022);
                let side = marks[1].at(q, 0.0022);
                // The fold behind it.
                let fold = marks[2].at(q, 0.0022);
                let c = mix3(skin, shade, cap.max(0.8 * side).max(0.7 * fold));
                mix3(c, ink, 0.30 * cap.max(fold))
            }
            Spot::Torso(a, share) => {
                let q = [self.place(a, share).x / self.girth, share];
                if a < 0.5 * PI {
                    // Collar bones, from the pit of the neck to the shoulders.
                    let wide = mix(1.0, 1.22, self.male);
                    let bone = marks[3].at([q[0] / wide, share], 0.0022);
                    let mut c = skin;
                    if self.strong > 0.0 {
                        let most = |l: &[Curve]| l.iter().map(|m| m.haze(q, HAZE)).fold(0.0, f64::max);
                        c = mix3(c, muscle(skin), self.strong * most(&self.belly).max(self.male * most(&self.chest)));
                    }
                    mix3(mix3(c, tint(c, [0.965, 0.830, 0.800]), 0.9 * bone), ink, 0.35 * bone)
                } else {
                    let spine = marks[4].at(q, 0.0022);
                    let blade = marks[5].at(q, 0.0022);
                    mix3(skin, shade, (0.75 * spine).max(0.45 * blade))
                }
            }
        }
    }
}

/// How far the shade of a muscle runs out to each side, in shares of the girth.
const HAZE: f64 = 0.0130;

/// The darkest place in such a shade.
fn muscle(skin: Rgb) -> Rgb {
    tint(skin, [0.945, 0.815, 0.775])
}

/// Where they lie: once around, or on the outer (true) or the inner side alone.
fn arm_marks() -> Vec<(Curve, Option<bool>)> {
    vec![
        (Curve::new(&[[0.000, 0.232, 0.0022], [0.026, 0.228, 0.0030], [0.050, 0.210, 0.0004]]), None),
        (Curve::new(&[[0.150, 0.188, 0.0022], [0.128, 0.194, 0.0032], [0.108, 0.176, 0.0024], [0.098, 0.146, 0.0003]]), None),
        (Curve::new(&[[0.150, 0.262, 0.0016], [0.132, 0.266, 0.0016], [0.116, 0.260, 0.0002]]), None),
        (Curve::new(&[[0.016, 0.066, 0.0003], [0.044, 0.112, 0.0026], [0.073, 0.150, 0.0040], [0.104, 0.116, 0.0026], [0.134, 0.072, 0.0003]]), Some(true)),
        (Curve::new(&[[0.073, 0.150, 0.0044], [0.068, 0.186, 0.0036], [0.060, 0.224, 0.0003]]), Some(true)),
        (Curve::new(&[[0.066, 0.244, 0.0004], [0.048, 0.284, 0.0030], [0.030, 0.336, 0.0016], [0.022, 0.380, 0.0002]]), Some(true)),
        (Curve::new(&[[0.106, 0.262, 0.0003], [0.098, 0.306, 0.0024], [0.090, 0.366, 0.0002]]), Some(true)),
        (Curve::new(&[[0.074, 0.110, 0.0003], [0.072, 0.160, 0.0034], [0.060, 0.226, 0.0003]]), Some(false)),
    ]
}

/// A trained arm in soft shades: the point of the shoulder muscle, the furrow between biceps and
/// triceps, their lower ends and the long muscles of the forearm. `round` goes once around from the
/// inner front over the back, `t` from the shoulder to the wrist.
fn arm_shade(skin: Rgb, marks: &[(Curve, Option<bool>)], strong: f64, round: f64, t: f64) -> Rgb {
    if strong <= 0.0 {
        return skin;
    }
    // From the front (0) over the outer or the inner side to the back (1).
    let (outer, q) = if round < 0.35 { (false, 0.30 + 2.0 * round) } else if round > 0.85 { (false, 2.0 * round - 1.7) } else { (true, 1.7 - 2.0 * round) };
    let p = [q * 0.15, crate::body::even(t) * 0.50];
    let side = |own: bool| marks.iter().filter(|m| m.1.is_none_or(|o| o == own)).map(|m| m.0.haze(p, 1.95 * HAZE)).fold(0.0, f64::max);
    mix3(skin, muscle(skin), 0.62 * strong * side(outer))
}
