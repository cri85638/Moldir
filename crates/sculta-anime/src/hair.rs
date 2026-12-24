//! Hair as artists build it: a cap close to the skull and over it tapered locks that start at the
//! crown, follow the head, then fall. Lengths are in head heights, like the head.

use crate::head::Head;
use crate::mesh::{lookup, mix, ramp, smooth, spline3, v, Mesh};
use crate::paint::{edge, hash, mix3, noise, times, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// The rounded volume the hair lies on, a little larger than the skull.
const MID: Vec3 = Vec3 { x: 0.0, y: 0.60, z: -0.335 };
const RADII: [f64; 4] = [0.371, 0.402, 0.447, 0.441];
/// Head heights per unit of `d` below the widest line of the head.
const DROP: f64 = 0.5;

/// Where hair grows: over the forehead, in front of the ear, behind it and across the nape.
/// Degrees from the front, and the loop of the head.
const HAIRLINE: [[f64; 2]; 10] = [[0.0, 14.6], [28.0, 14.0], [44.0, 12.2], [58.0, 10.4], [78.0, 9.2], [94.0, 9.8], [106.0, 7.6], [122.0, 5.7], [145.0, 4.4], [180.0, 3.9]];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bangs {
    None,
    /// Even locks down to the brows.
    Straight,
    /// Combed to one side.
    Swept,
    /// Open in the middle.
    Parted,
    /// Separate sharp points of uneven length.
    Spiky,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tails {
    None,
    Twin,
    /// Twin tails low, resting on the shoulders.
    LowTwin,
    Pony,
    Buns,
}

/// Hair in parts that change on their own: fringe, sides, back, tied hair, and any extra locks.
/// Lengths are in head heights below the middle of the head.
#[derive(Debug, Clone)]
pub struct Hair {
    pub color: Rgb,
    /// Colour the tips fade to.
    pub tips: Rgb,
    /// Strength of the painted ring of light, 0 to 1.
    pub shine: f64,
    /// Extra room between skull and hair.
    pub volume: f64,
    pub bangs: Bangs,
    /// Length and width of the fringe locks, and degrees they are combed to the character's left.
    pub bang_length: f64,
    pub bang_width: f64,
    pub bang_sweep: f64,
    /// How far the locks beside the face fall, and how wide they are.
    pub sides: f64,
    pub side_width: f64,
    /// The back: 0.45 is a short cut, 0.75 a bob, 2.5 reaches the waist.
    pub back: f64,
    pub back_width: f64,
    pub tails: Tails,
    pub tail_length: f64,
    pub tail_width: f64,
    /// Up or down on the head, in head heights.
    pub tail_y: f64,
    /// 0 smooth and combed, 1 wild and spiky.
    pub spiky: f64,
    /// 0 all one length, 1 cut in steps that lie over each other like shingles.
    pub layers: f64,
    /// 0 locks end in points, 1 they are cut straight.
    pub blunt: f64,
    /// Degrees the parting and the fuller side are moved to the character's left.
    pub part: f64,
    /// Tips turn in (positive) or out (negative).
    pub curl: f64,
    /// Waves along long locks, 0 to 1.
    pub wave: f64,
    /// A single stray lock standing on the crown.
    pub ahoge: bool,
    pub seed: i64,
    pub extra: Vec<Extra>,
}

impl Default for Hair {
    fn default() -> Self {
        Self {
            color: crate::paint::hex(0x7a4a3a),
            tips: crate::paint::hex(0x9a6450),
            shine: 0.75,
            volume: 0.35,
            bangs: Bangs::Straight,
            bang_length: 1.0,
            bang_width: 1.0,
            bang_sweep: 0.0,
            sides: 0.66,
            side_width: 1.0,
            back: 0.66,
            back_width: 1.0,
            tails: Tails::None,
            tail_length: 1.8,
            tail_width: 1.0,
            tail_y: 0.0,
            spiky: 0.0,
            layers: 0.25,
            blunt: 0.0,
            part: 0.0,
            curl: 1.0,
            wave: 0.0,
            ahoge: false,
            seed: 1,
            extra: Vec::new(),
        }
    }
}

/// One lock placed by hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extra {
    /// Degrees around the head at the forehead line, 0 front, 90 the character's left, 180 back.
    pub angle: f64,
    /// How far it falls below the middle of the head.
    pub length: f64,
    pub width: f64,
    /// Degrees it drifts sideways on its way down.
    pub sweep: f64,
    /// How far it stands off the hair below it.
    pub lift: f64,
    /// Its tip turns in (positive) or out (negative).
    pub curl: f64,
}

/// A lock: its middle line, the direction it faces and its size.
#[derive(Debug, Clone)]
struct Lock {
    path: Vec<Vec3>,
    /// How far along the lock each point lies, 0 to 1; none for even steps.
    steps: Vec<f64>,
    /// Distance from the crown at both ends, for the painted shine.
    d: [f64; 2],
    width: f64,
    thick: f64,
    /// Width along the lock at the root, relative to the widest place.
    root: f64,
    /// Where the lock starts to narrow, 0 to 1, and how wide it still is at the end.
    taper: f64,
    end: f64,
    id: i64,
    /// Lies under others and is darker.
    under: bool,
}

/// How far the back of the head draws in below its widest line: height, share of the width there.
const NAPE: [[f64; 2]; 7] = [[-0.10, 0.36], [0.075, 0.44], [0.170, 0.58], [0.255, 0.75], [0.335, 0.88], [0.415, 0.955], [0.600, 1.0]];

/// Lengths of neighbouring locks. A rhythm of long, short and middling ones reads as cut hair,
/// equal ones as a brush.
const BEAT: [f64; 8] = [1.0, 0.84, 1.07, 0.91, 0.78, 1.03, 0.88, 0.97];
/// Their widths: few large ones lead, small ones fill in.
const WIDTHS: [f64; 8] = [1.25, 0.78, 1.05, 0.66, 1.30, 0.85, 1.10, 0.72];

/// A chain of points a bone chain can follow.
pub type Chain = Vec<Vec3>;

#[derive(Debug, Clone, Default)]
pub struct HairParts {
    pub hair: Mesh,
    /// Per vertex: which chain it swings with and how far along it is, or none.
    pub swing: Vec<Option<(usize, f64)>>,
    pub chains: Vec<Chain>,
    /// Hair ties.
    pub ties: Mesh,
}

fn rad(deg: f64) -> f64 {
    deg.to_radians()
}

impl Hair {
    /// Whether loose long hair lies over the ears, 0 to 1.
    pub fn over_ears(&self) -> f64 {
        if matches!(self.tails, Tails::None) { crate::mesh::ramp(0.60, 0.95, self.back) } else { 0.0 }
    }

    /// Point of the hair volume at angle `a` around the head (0 front, positive left), `d` from
    /// the crown (0) over the widest line (1) downwards, `lift` above the skull.
    fn shell(&self, a: f64, d: f64, lift: f64) -> Vec3 {
        let g = 0.012 + 0.045 * self.volume + lift;
        let (s, c) = a.sin_cos();
        let rz = if c > 0.0 { RADII[2] } else { RADII[3] };
        let t = d.min(1.0) * PI / 2.0;
        // Hair stands highest over the crown, wild hair most of all.
        let y = if d <= 1.0 { (RADII[1] + g + 0.020 + 0.055 * self.spiky) * t.cos() } else { -(d - 1.0) * DROP };
        // Short hair follows the back of the head into the nape, long hair falls clear of it.
        let hug = 0.94 - 0.80 * ramp(0.46, 0.64, self.back);
        let draw = mix(1.0, lookup(&NAPE, MID.y + y)[1], hug * ramp(0.30, -0.35, c));
        let out = t.sin() * if d > 1.0 { draw } else { 1.0 };
        MID + v((RADII[0] + g) * s * out, y, (rz + g) * c * out)
    }

    fn rnd(&self, k: i64) -> f64 {
        hash(self.seed * 1009 + k) * 2.0 - 1.0
    }

    /// A lock lying on the volume from angle `a[0]` to `a[1]` and from `d[0]` to `d[1]`. `hook`
    /// degrees bend its last stretch sideways, `curl` pulls its tip inwards.
    #[expect(clippy::too_many_arguments, reason = "the measures of one lock")]
    fn draped(&self, id: i64, a: [f64; 2], d: [f64; 2], lift: f64, width: f64, curl: f64, hook: f64) -> Lock {
        // Long locks keep enough points for the round of the head.
        let round = ((1.15 - d[0]) / (d[1] - d[0])).clamp(0.0, 1.0);
        let (near, far) = if round > 0.80 { (26, 0) } else { (15, 14 + (self.wave * 8.0).round() as usize) };
        let steps: Vec<f64> = if far == 0 { (0..near).map(|i| i as f64 / (near - 1) as f64).collect() } else { (0..near).map(|i| round * i as f64 / near as f64).chain((0..far).map(|i| mix(round, 1.0, i as f64 / (far - 1) as f64))).collect() };
        let path = steps
            .iter()
            .map(|t| {
                let t = *t;
                let k = mix(d[0], d[1], t);
                let ang = mix(a[0], a[1], t.powf(1.35)) + rad(hook) * ((t - 0.45) / 0.55).max(0.0).powi(2);
                // The root comes out from under its neighbours.
                let p = self.shell(ang, k, lift * smooth(t * 3.0) - 0.034 * (1.0 - smooth(t * 7.0)));
                let below = (k - 1.0).max(0.0);
                let len = (d[1] - 1.0).max(0.25);
                let end = (below / len).powf(2.4);
                let radial = v(ang.sin(), 0.0, ang.cos());
                let w = self.wave * 0.045 * (below * 5.0 + a[0] * 1.6 + 0.5 * self.rnd(id + 11)).sin() * below.min(1.0);
                let side = v(ang.cos(), 0.0, -ang.sin());
                p - radial * (curl * end) + side * w + radial * (w * 0.6)
            })
            .collect();
        Lock { path, steps, d, width, thick: 0.24, root: 0.0, taper: 0.50, end: 0.0, id, under: false }
    }

    /// A lock with the smaller ones that split off it towards the end, so that a wide lock ends in
    /// several points of its own.
    #[expect(clippy::too_many_arguments, reason = "the measures of one lock")]
    fn clump(&self, out: &mut Vec<Lock>, id: i64, a: [f64; 2], d: [f64; 2], lift: f64, width: f64, curl: f64, hook: f64) {
        let main = self.draped(id, a, d, lift, width, curl, hook);
        let under = lift <= 0.012 * self.spiky + 1e-9;
        out.push(Lock { under, taper: mix(0.52, 0.90, self.blunt), end: 0.26 * self.blunt, ..main });
        if width < 0.05 {
            return;
        }
        if self.blunt > 0.5 {
            // A straight cut is softened by a few finer ends.
            let s = if id % 2 == 0 { 1.0 } else { -1.0 };
            let end = self.draped(id * 10 + 500, [a[0], a[1] + s * 0.7 * width / (RADII[0] + 0.05)], [d[0], d[1] + 0.05], lift + 0.004, 0.26 * width, curl, hook);
            out.push(Lock { taper: 0.80, under, ..end });
            return;
        }
        let spread = width / (RADII[0] + 0.05);
        for (n, s) in [1.0, -1.0].into_iter().enumerate() {
            let k = id * 10 + 500 + n as i64;
            // The larger split leads on one side, now left, now right.
            let lead = if (id + n as i64) % 2 == 0 { 1.0 } else { 0.72 };
            let len = d[0] + (d[1] - d[0]) * (0.90 + 0.07 * self.rnd(k)) * mix(0.93, 1.0, lead);
            // Under the main lock at first, it comes out beside it where that one narrows.
            let child = self.draped(k, [a[0] + s * spread * 0.40, a[1] + s * spread * 0.62], [d[0], len], lift - 0.007, width * 0.52 * lead, curl * 1.15, hook + s * (5.0 + 9.0 * self.spiky));
            out.push(Lock { taper: 0.42, under, ..child });
        }
    }

    /// Fringe locks: angle at the root and at the tip in degrees, fall, half width, lift, hook, and
    /// how far from the crown the root lies. Each has one lock that leads, and gaps beside it.
    fn fringe(&self) -> Vec<[f64; 7]> {
        match self.bangs {
            Bangs::None => vec![],
            // Cut in one line, with narrow slits.
            Bangs::Straight if self.blunt > 0.5 => vec![
                [-46.0, -47.0, 0.128, 0.078, 0.012, 0.0, 0.02],
                [-29.0, -29.0, 0.118, 0.076, 0.022, 0.0, 0.02],
                [-12.0, -12.0, 0.124, 0.078, 0.012, 0.0, 0.02],
                [5.0, 5.0, 0.116, 0.074, 0.024, 0.0, 0.02],
                [21.0, 21.0, 0.126, 0.076, 0.012, 0.0, 0.02],
                [36.0, 37.0, 0.118, 0.074, 0.022, 0.0, 0.02],
                [49.0, 50.0, 0.132, 0.064, 0.012, 0.0, 0.02],
            ],
            // Soft and full, the longest lock between the eyes but not in the middle.
            Bangs::Straight => vec![
                [-49.0, -53.0, 0.265, 0.062, 0.012, -6.0, 0.02],
                [-35.0, -38.0, 0.172, 0.088, 0.026, 7.0, 0.02],
                [-20.0, -21.0, 0.114, 0.066, 0.012, 9.0, 0.02],
                [-4.0, -6.0, 0.222, 0.088, 0.032, 9.0, 0.02],
                [13.0, 15.0, 0.112, 0.062, 0.014, -8.0, 0.02],
                [27.0, 31.0, 0.170, 0.092, 0.028, -9.0, 0.02],
                [44.0, 49.0, 0.245, 0.066, 0.012, 6.0, 0.02],
                [-12.0, -16.0, 0.160, 0.017, 0.042, -11.0, 0.05],
                [20.0, 18.0, 0.156, 0.016, 0.042, 9.0, 0.05],
            ],
            // Thrown over from a parting on the right, in long arcs.
            Bangs::Swept => vec![
                [44.0, 57.0, 0.345, 0.070, 0.004, 5.0, 0.03],
                [22.0, 50.0, 0.290, 0.090, 0.018, 8.0, 0.04],
                [-2.0, 42.0, 0.235, 0.094, 0.030, 11.0, 0.08],
                [-18.0, 29.0, 0.188, 0.092, 0.016, 13.0, 0.20],
                [-21.0, 12.0, 0.150, 0.082, 0.032, 13.0, 0.38],
                [-21.0, -5.0, 0.172, 0.066, 0.018, 11.0, 0.46],
                [-44.0, -56.0, 0.330, 0.066, 0.004, -4.0, 0.03],
                [-27.0, -49.0, 0.270, 0.074, 0.016, -6.0, 0.10],
                [-23.0, -38.0, 0.185, 0.070, 0.030, -8.0, 0.34],
                [-21.0, 20.0, 0.168, 0.018, 0.046, 14.0, 0.34],
                [-22.0, -29.0, 0.166, 0.016, 0.044, -10.0, 0.42],
                [-21.0, 3.0, 0.190, 0.015, 0.044, 12.0, 0.45],
            ],
            // A curtain, open over the brow and long beside the cheeks.
            Bangs::Parted => vec![
                [46.0, 62.0, 0.460, 0.060, 0.006, 3.0, 0.03],
                [24.0, 52.0, 0.350, 0.084, 0.024, 7.0, 0.06],
                [5.0, 37.0, 0.215, 0.078, 0.014, 11.0, 0.32],
                [6.0, 22.0, 0.118, 0.060, 0.032, 15.0, 0.46],
                [-42.0, -60.0, 0.430, 0.062, 0.008, -3.0, 0.03],
                [-20.0, -50.0, 0.310, 0.086, 0.022, -8.0, 0.06],
                [3.0, -34.0, 0.190, 0.078, 0.012, -11.0, 0.32],
                [2.0, -18.0, 0.128, 0.056, 0.034, -14.0, 0.46],
                [2.0, -7.0, 0.205, 0.026, 0.042, -10.0, 0.40],
                [6.0, 13.0, 0.175, 0.016, 0.044, 9.0, 0.45],
            ],
            // Few large points of very different length.
            Bangs::Spiky => vec![
                [-51.0, -57.0, 0.285, 0.066, 0.012, -8.0, 0.02],
                [-33.0, -43.0, 0.150, 0.090, 0.034, -11.0, 0.02],
                [-15.0, -15.0, 0.240, 0.088, 0.016, 10.0, 0.02],
                [4.0, 10.0, 0.128, 0.084, 0.036, 12.0, 0.02],
                [19.0, 21.0, 0.226, 0.080, 0.018, -10.0, 0.02],
                [37.0, 47.0, 0.160, 0.084, 0.034, 10.0, 0.02],
                [53.0, 60.0, 0.275, 0.058, 0.012, 7.0, 0.02],
                [-5.0, -7.0, 0.225, 0.019, 0.046, -12.0, 0.05],
                [28.0, 35.0, 0.176, 0.019, 0.046, 11.0, 0.05],
            ],
        }
    }

    fn locks(&self) -> Vec<Lock> {
        let mut out: Vec<Lock> = Vec::new();
        let end = |fall: f64| 1.0 + fall / DROP;
        let sp = self.spiky;
        let mut id = 0;
        let mut next = || {
            id += 1;
            id
        };
        let tied = self.tails != Tails::None;
        let turn_in = mix(0.115, 0.050, ramp(0.6, 1.6, self.back)) * self.curl;

        // Back. The lowest step has the full length and closes the outline; the steps above it are
        // shorter, fewer and stand off a little more.
        let steps = if tied { 0 } else if self.layers > 0.6 { 3 } else { 2 };
        for step in 0..steps {
            let count = [8, 6, 5][step];
            let short = [1.0, mix(0.93, 0.60, self.layers), mix(0.85, 0.26, self.layers)][step];
            for i in 0..count {
                let k = next();
                let beat = (i + 3 * step + self.seed.rem_euclid(8) as usize) % 8;
                let f = (i as f64 + 0.5) / count as f64;
                let a = rad(mix(76.0, 284.0, f)) + rad(4.0) * self.rnd(k);
                let uneven = mix(mix(0.16, 1.0, self.layers.max(sp)), 0.11, self.blunt);
                // The hem hangs lowest in the middle.
                let arc = 1.0 - 0.10 * ramp(0.9, 2.0, self.back) * (2.0 * f - 1.0).powi(2);
                let spread = 0.21 * ramp(0.9, 1.9, self.back) * (a - PI);
                let len = self.back * short * arc * mix(1.0, BEAT[beat], uneven) * (1.0 + 0.02 * self.rnd(k + 50) * (1.0 - self.blunt));
                let lift = [0.0, 0.016, 0.030][step] + 0.012 * sp;
                let flick = -0.17 * sp * (0.7 + 0.3 * self.rnd(k + 90));
                let drift = rad((5.0 + 10.0 * sp) * self.rnd(k + 20) * (1.0 - self.blunt));
                let w = [0.122, 0.128, 0.118][step] * mix(1.0, WIDTHS[beat], 0.75 * (1.0 - self.blunt)) * self.back_width;
                // Roots lie spread over the top of the head: from one point hair looks like a cap.
                let root = [0.05, 0.07, 0.12][step] + 0.20 * hash(self.seed * 71 + k * 3 + 1);
                // Now and then a lock crosses its neighbour.
                let drift = drift + if step > 0 && beat % 4 == 2 { rad(15.0) * (1.0 - self.blunt) * if i % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
                self.clump(&mut out, k, [a, a + drift + spread], [root, end(len)], lift, w, turn_in + flick, (8.0 + 8.0 * sp) * self.rnd(k + 30) * (1.0 - self.blunt));
            }
        }

        // Wild hair stands off the crown in a few large spikes, thrown over to one side: angle,
        // root, tip, reach, half width, turn.
        const SPIKES: [[f64; 6]; 10] = [
            [150.0, 0.08, 1.04, 0.165, 0.135, 17.0],
            [210.0, 0.07, 0.98, 0.190, 0.140, -10.0],
            [100.0, 0.10, 1.12, 0.120, 0.118, -13.0],
            [262.0, 0.10, 1.14, 0.130, 0.122, 17.0],
            [182.0, 0.09, 0.80, 0.120, 0.130, 24.0],
            [128.0, 0.10, 0.84, 0.090, 0.112, -18.0],
            [236.0, 0.10, 0.82, 0.105, 0.118, 21.0],
            [60.0, 0.10, 0.98, 0.060, 0.106, 15.0],
            [302.0, 0.10, 1.00, 0.070, 0.110, -13.0],
            [336.0, 0.12, 0.74, 0.045, 0.080, 22.0],
        ];
        if !tied && sp > 0.05 {
            let some = (SPIKES.len() as f64 * (0.45 + 0.55 * sp)).round() as usize;
            for [a, d0, d1, reach, w, turn] in SPIKES.into_iter().take(some) {
                let k = next();
                let (a, turn) = (rad(a + 7.0 * self.rnd(k)), rad(turn + 8.0 * self.rnd(k + 7)));
                let reach = reach * sp * (1.0 + 0.18 * self.rnd(k + 5));
                let path: Vec<Vec3> = (0..20)
                    .map(|j| {
                        let t = f64::from(j) / 19.0;
                        let p = self.shell(a + turn * t * t, mix(d0, d1, t), 0.034 * smooth(t * 3.0) - 0.040 * (1.0 - smooth(t * 6.0)));
                        let off = (p - MID).normalized();
                        p + (off + Vec3::Y * 0.06) * (reach * t.powf(2.4))
                    })
                    .collect();
                out.push(Lock { path, steps: Vec::new(), d: [d0, d1 + 0.2], width: w, thick: 0.34, root: 0.0, taper: 0.40, end: 0.0, id: k, under: false });
            }
        }

        // Beside the face: one leading lock, a shorter one over it and a loose strand. The two
        // sides differ, as they do on people.
        for s in [1.0, -1.0] {
            let k = next();
            out.push(self.draped(k, [rad(52.0) * s, rad(57.0) * s], [0.07, end(0.235 + 0.02 * self.rnd(k))], 0.0, 0.070, 0.055, 0.0));
            let fuller = if s * (self.part + 1.0) > 0.0 { 1.0 } else { 0.0 };
            let lead = mix(73.0, 64.0, self.blunt);
            for (deg, len, w, lift, curl) in [(lead, 1.0, mix(0.076, 0.092, self.blunt), 0.010, 1.0), (64.0, mix(0.80, 0.90, fuller), 0.056, 0.026, 1.4), (58.0, mix(1.05, 0.70, fuller), 0.021, 0.022, 0.6)] {
                let k = next();
                // A loose strand has no place beside a straight cut.
                if self.blunt > 0.5 && w < 0.03 {
                    continue;
                }
                let blunt = self.blunt * f64::from(u8::from(w > 0.02));
                let l = self.sides * mix(len, 0.98, blunt) * (1.0 + 0.04 * self.rnd(k) * (1.0 - blunt));
                let a = rad(deg) * s;
                let lock = self.draped(k, [a * 0.94, a], [0.05 + 0.14 * hash(self.seed * 37 + k), end(l)], lift, w * self.side_width, curl * (0.034 * self.curl - 0.06 * sp), -6.0 * s * (1.0 - blunt));
                out.push(Lock { taper: mix(0.46, 0.95, blunt), end: 0.86 * blunt, thick: mix(0.24, 0.46, blunt), ..lock });
            }
        }

        for [a0, a1, fall, w, lift, hook, root] in self.fringe() {
            let k = next();
            let fall = (0.60 - 0.496) + (fall - (0.60 - 0.496)) * self.bang_length + 0.008 * self.rnd(k) * (1.0 - self.blunt);
            // Moving the parting carries the roots with it and the tips half the way.
            let (a0, a1) = (a0 + self.part * ramp(0.05, 0.12, root), a1 + 0.35 * self.part * ramp(0.05, 0.12, root) + self.bang_sweep);
            let deep = if root < 0.06 { 0.05 + 0.16 * hash(self.seed * 53 + k * 7) } else { 0.0 };
            let lock = self.draped(k, [rad(a0) * if root < 0.06 { 0.85 } else { 1.0 }, rad(a1)], [root + deep, end(fall)], lift, w * self.bang_width, 0.030, hook);
            let taper = if self.bangs == Bangs::Spiky { 0.24 } else if w < 0.03 { 0.25 } else { 0.42 };
            out.push(Lock { taper: mix(taper, 0.95, self.blunt), end: 0.90 * self.blunt, ..lock });
        }

        for x in &self.extra {
            let k = next();
            out.push(self.draped(k, [rad(x.angle), rad(x.angle + x.sweep)], [0.06, end(x.length)], 0.020 + x.lift, x.width, 0.05 * x.curl, 0.0));
        }

        if self.ahoge {
            let k = next();
            let y = 0.045 * self.volume;
            let bend = [v(-0.01, 0.99 + y, -0.30), v(0.0, 1.07 + y, -0.29), v(0.03, 1.135 + y, -0.24), v(0.09, 1.16 + y, -0.15), v(0.15, 1.14 + y, -0.07), v(0.185, 1.09 + y, -0.03)];
            let path: Vec<Vec3> = (0..14).map(|i| spline3(&bend, f64::from(i) / 13.0 * 5.0)).collect();
            out.push(Lock { path, steps: Vec::new(), d: [0.8, 1.3], width: 0.030, thick: 0.45, root: 0.5, taper: 0.30, end: 0.0, id: k, under: false });
        }
        out
    }

    /// How far the cap stands off the skull: tied hair is the cap, loose hair covers it.
    fn cap_lift(&self) -> f64 {
        if self.tails == Tails::None { 0.010 } else { 0.022 + 0.030 * self.volume }
    }

    /// Fine short tufts along the hairline of the neck, where the hair above does not hide it.
    fn nape(&self, head: &Head) -> Vec<Lock> {
        if self.tails == Tails::None && self.back > 0.60 {
            return vec![];
        }
        (0..17i64)
            .map(|i| {
                let k = 700 + i;
                let deg = mix(110.0, 250.0, i as f64 / 16.0) + 3.0 * self.rnd(k);
                let row = lookup(&HAIRLINE, 180.0 - (deg - 180.0).abs())[1];
                let long = 0.55 + 0.75 * (BEAT[(i % 8) as usize] - 0.6) + 0.15 * self.rnd(k + 40);
                let path: Vec<Vec3> = (0..10)
                    .map(|j| {
                        let t = f64::from(j) / 9.0;
                        let a = rad(deg + (deg - 180.0) * -0.10 * t + 5.0 * self.rnd(k + 20) * t * t);
                        let p = head.at(a, (row + 1.9 - (1.9 + long) * t).max(0.8));
                        p + v(p.x, 0.0, p.z - MID.z).normalized() * (0.010 * (PI * mix(0.15, 0.95, t)).sin() - 0.018 * (1.0 - smooth(t * 3.0)))
                    })
                    .collect();
                Lock { path, steps: Vec::new(), d: [1.0, 1.5], width: 0.034 + 0.008 * self.rnd(k + 60), thick: 0.22, root: 0.60, taper: 0.46, end: 0.0, id: k, under: false }
            })
            .collect()
    }

    /// Hair combed to a knot from where `starts` say (degrees around, loop of the head; 0 for the
    /// hairline): flat locks along the skull that show where it is drawn to.
    fn combed(&self, head: &Head, knot: Vec3, starts: &[[f64; 2]], first: i64) -> Vec<Lock> {
        // Over the cap all the way; at the hairline it comes out of the skin.
        let cap = self.cap_lift() + 0.012;
        starts
            .iter()
            .enumerate()
            .map(|(i, [deg, row])| {
                let k = first + i as i64;
                let edge = 180.0 - (deg.rem_euclid(360.0) - 180.0).abs();
                let from = head.at(rad(*deg), if *row > 0.0 { *row } else { lookup(&HAIRLINE, edge)[1] - 0.10 });
                let (p0, p1) = (from - MID, knot - MID);
                let path: Vec<Vec3> = (0..18)
                    .map(|j| {
                        let t = f64::from(j) / 17.0;
                        let dir = p0.normalized().lerp(p1.normalized(), t).normalized();
                        // As far out as the skull is on the way, a little fuller in the middle.
                        let skull = 1.0 / ((dir.x / RADII[0]).powi(2) + (dir.y / RADII[1]).powi(2) + (dir.z / RADII[3]).powi(2)).sqrt();
                        let r = mix(p0.len(), skull, ramp(0.0, 0.45, t)).max(mix(p0.len(), p1.len(), t).min(skull));
                        let lift = if *row > 0.0 { cap - 0.016 * (1.0 - smooth(t * 5.0)) } else { mix(-0.008, cap, smooth(t * 3.5)) };
                        MID + dir * (r + lift + 0.005 * (i % 2) as f64)
                    })
                    .collect();
                Lock { path, steps: Vec::new(), d: [1.15, 0.66], width: 0.098 * WIDTHS[(k % 8) as usize].max(0.85), thick: 0.12, root: 0.42, taper: 0.55, end: 0.34, id: k, under: false }
            })
            .collect()
    }

    /// Tied hair: bundles of locks from a knot, each bundle on a chain that can swing.
    fn tails(&self, parts: &mut HairParts, head: &Head, clear: &dyn Fn(Vec3, bool) -> Vec3) {
        let len = self.tail_length;
        // Knot, way out of the head, sideways reach of the fall.
        let up = self.tail_y;
        let knots: Vec<(Vec3, Vec3)> = match self.tails {
            Tails::None => vec![],
            Tails::Twin => [1.0, -1.0].map(|s| (v(0.335 * s, 0.80 + up, -0.40), v(0.90 * s, 0.40, -0.25))).to_vec(),
            Tails::LowTwin => [1.0, -1.0].map(|s| (v(0.232 * s, 0.215 + up, -0.565), v(0.62 * s, -0.62, 0.20))).to_vec(),
            Tails::Pony => vec![(v(0.0, 0.86 + up, -0.735), v(0.0, 0.42, -0.95))],
            Tails::Buns => {
                for s in [1.0, -1.0] {
                    let knot = v(0.262 * s, 0.985 + 0.045 * self.volume + up, -0.335);
                    for l in self.combed(head, knot - Vec3::Y * 0.05, &Self::half(s), 300 + 20 * i64::from(s > 0.0)) {
                        self.add(parts, &l, None, clear);
                    }
                    self.bun(parts, v(0.262 * s, 0.985 + 0.045 * self.volume + up, -0.335), 0.140 * self.tail_width, s);
                }
                return;
            }
        };
        for (n, (knot, out)) in knots.into_iter().enumerate() {
            let starts: Vec<[f64; 2]> = match self.tails {
                Tails::Pony => (0..15).map(|i| [mix(66.0, 294.0, (f64::from(i) + 0.5) / 15.0), 0.0]).collect(),
                Tails::LowTwin => Self::half(out.x.signum())[2..].to_vec(),
                _ => Self::half(out.x.signum()).to_vec(),
            };
            for l in self.combed(head, knot - out.normalized() * 0.03, &starts, 300 + 20 * n as i64) {
                self.add(parts, &l, None, clear);
            }
            let out = out.normalized();
            let across = if out.x.abs() < 0.1 { Vec3::X } else { Vec3::Z };
            let reach = 0.19;
            let level = v(out.x, 0.0, out.z).normalized();
            let line: Chain = if self.tails == Tails::LowTwin {
                // Down at once and forward over the shoulder.
                vec![
                    knot - out * 0.05,
                    knot + out * 0.05,
                    knot + level * 0.075 + v(0.0, -0.10 * len, 0.02),
                    knot + level * 0.115 + v(0.0, -0.28 * len, 0.06),
                    knot + level * 0.120 + v(0.0, -0.50 * len, 0.10),
                    knot + level * 0.080 + v(0.0, -0.75 * len, 0.13),
                    knot + level * 0.105 + v(0.0, -len, 0.15),
                ]
            } else {
                // Up and out of the knot, over in an arc, and down in a long S.
                vec![
                    knot - out * 0.05,
                    knot + out * 0.06,
                    knot + level * (reach * 0.95) + v(0.0, 0.040, 0.0),
                    knot + level * (reach * 1.42) + v(0.0, -0.14 * len, 0.0),
                    knot + level * (reach * 1.50) + v(0.0, -0.40 * len, 0.0),
                    knot + level * (reach * 0.98) + v(0.0, -0.70 * len, 0.0),
                    knot + level * (reach * 1.35) + v(0.0, -len, 0.0),
                ]
            };
            // A few large locks of different length around a core, turning about each other a
            // little on the way down, and two loose strands.
            const TAIL: [[f64; 3]; 10] = [
                [0.00, 1.00, 1.15], [0.17, 0.80, 0.95], [0.33, 0.94, 1.20], [0.50, 0.72, 1.00], [0.66, 1.04, 1.10], [0.83, 0.86, 1.00],
                [0.0, 1.06, 1.10], [0.42, 0.62, 0.75], [0.25, 1.10, 0.24], [0.75, 0.90, 0.22],
            ];
            for (i, [around, l, wide]) in TAIL.into_iter().enumerate() {
                let k = 400 + 20 * n as i64 + i as i64;
                let core = i == 6;
                let spread = if core { 0.0 } else if i > 7 { 0.120 } else { 0.092 } * self.tail_width;
                let l = l * (1.0 + 0.04 * self.rnd(k));
                let path: Vec<Vec3> = (0..24)
                    .map(|j| {
                        let f = f64::from(j) / 23.0;
                        let t = (around + 0.16 * f) * 2.0 * PI;
                        let off = across * (t.cos() * spread) + out * (t.sin() * spread * 0.85);
                        let p = spline3(&line, f * 6.0 * l.min(1.0)) - Vec3::Y * (len * (l - 1.0).max(0.0) * f.powi(4));
                        // Tight at the knot, fullest above the middle, then drawn together.
                        let open = 0.22 + 1.05 * ramp(0.06, 0.38, f) * (1.0 - 0.60 * ramp(0.52, 1.0, f));
                        let w = self.wave * 0.050 * (f * 9.0 + 0.5 * i as f64).sin() * ramp(0.2, 0.6, f);
                        // Tips part, each its own way.
                        let part = off * (0.55 * ramp(0.72, 1.0, f));
                        p + off * open + part + across * w - out * (self.curl * 0.10 * ramp(0.7, 1.0, f))
                    })
                    .collect();
                self.add(parts, &Lock { path, steps: Vec::new(), d: [0.55, 1.0 + len / DROP], width: 0.098 * wide * self.tail_width, thick: 0.50, root: 0.32, taper: 0.46, end: 0.0, id: k, under: false }, Some(parts.chains.len()), clear);
            }
            // The tie, a ring around the knot.
            parts.ties.append(&torus(knot + out * 0.045, out, 0.066, 0.024));
            parts.chains.push(line[1..].iter().step_by(1).copied().collect());
        }
    }

    /// Where the hair of one side comes from when it is parted down the back: the hairline behind
    /// the ear and the parting itself.
    fn half(s: f64) -> [[f64; 2]; 9] {
        [[98.0 * s, 0.0], [118.0 * s, 0.0], [138.0 * s, 0.0], [158.0 * s, 0.0], [174.0 * s, 4.6], [176.0 * s, 7.0], [176.0 * s, 9.6], [176.0 * s, 12.2], [175.0 * s, 14.8]]
    }

    /// A ball of coiled hair: grooves spiral from its foot to the top.
    fn bun(&self, parts: &mut HairParts, c: Vec3, r: f64, s: f64) {
        let rows: Vec<Vec<Vec3>> = (0..=16)
            .map(|j| {
                let up = PI * (f64::from(j) / 16.0 - 0.5);
                (0..=40)
                    .map(|i| {
                        let a = f64::from(i) / 40.0 * 2.0 * PI;
                        let coil = (a * 2.0 + s * up * 3.4).sin().abs().powf(0.55);
                        let k = r * (1.0 - 0.13 * (1.0 - coil) * up.cos());
                        c + v(k * up.cos() * a.sin(), k * 0.90 * up.sin(), k * up.cos() * a.cos())
                    })
                    .collect()
            })
            .collect();
        let m = Mesh::grid(&rows, |j, i| [(i as f64 / 40.0 + j as f64 * 0.012) as f32, shine_v(0.95 - 0.045 * j as f64) as f32]);
        parts.swing.extend(m.pos.iter().map(|_| None));
        parts.hair.append(&m);
        parts.ties.append(&torus(c - v(0.03 * s, r * 0.80, 0.0), v(0.15 * s, 1.0, 0.0).normalized(), 0.100, 0.022));
    }

    /// Sweep a leaf-shaped section along the lock.
    fn add(&self, parts: &mut HairParts, l: &Lock, chain: Option<usize>, clear: &dyn Fn(Vec3, bool) -> Vec3) {
        // Across and outwards, as shares of half the width; the outside is rounder.
        const SECTION: [[f64; 2]; 8] =
            [[1.0, 0.0], [0.72, 0.62], [0.26, 0.95], [-0.26, 0.95], [-0.72, 0.62], [-1.0, 0.0], [-0.45, -0.35], [0.45, -0.35]];
        let n = l.path.len();
        // A whole lock falls in front of the shoulder or behind it, whatever its waves do.
        let front = l.path[n / 2].z > MID.z + 0.08;
        let l = &Lock { path: l.path.iter().map(|p| clear(*p, front)).collect(), ..l.clone() };
        let along_lock = |i: usize| l.steps.get(i).copied().unwrap_or(i as f64 / (n - 1) as f64);
        let mut rings: Vec<Vec<Vec3>> = Vec::new();
        for i in 0..n {
            let t = along_lock(i);
            let along = (l.path[(i + 1).min(n - 1)] - l.path[i.saturating_sub(1)]).normalized();
            let face = l.path[i] - v(MID.x, l.path[i].y.min(MID.y + 0.1), MID.z);
            let out = match chain {
                Some(_) => (l.path[i] - spline_mid(&l.path, t)).lerp(face, 0.6),
                None => face,
            };
            let across = out.cross(along).normalized();
            let out = along.cross(across).normalized();
            // Grow out of the crown, stay full, then run to a point.
            let grow = if l.root > 0.0 { mix(l.root, 1.0, smooth(t * 3.0)) } else { (mix(l.d[0], l.d[1], t).min(1.0) * PI / 2.0).sin().max(0.12) * mix(0.30, 1.0, smooth((t + 0.02) * 6.0)) };
            let tip = mix(1.0, l.end, ((t - l.taper) / (1.0 - l.taper)).max(0.0).powf(1.45)).max(0.015);
            let w = l.width * grow * tip;
            let h = w * l.thick;
            // A wide lock bends around the head with its edges.
            let bend = if chain.is_none() { w * w / 0.95 } else { 0.0 };
            rings.push(SECTION.iter().map(|s| l.path[i] + across * (s[0] * w) + out * (s[1] * h - s[0] * s[0] * bend)).collect());
        }
        // Eight strips in the picture, each with its own strands and darker edges.
        let strip = if l.under { 0.0 } else { (1 + l.id * 5 % 7) as f64 / 8.0 };
        let m = crate::mesh::tube(
            &rings,
            |u, j| {
                let d = mix(l.d[0], l.d[1], along_lock(j.min(n - 1)));
                // The section goes round: fold it so both faces show the same strands.
                let x = 1.0 - (2.0 * (u + 0.001).fract() - 1.0).abs();
                [(strip + 0.125 * x) as f32, shine_v(d) as f32]
            },
            false,
            l.end > 0.0,
        );
        let per = SECTION.len() + 1;
        parts.swing.extend((0..m.pos.len()).map(|i| chain.map(|c| (c, ((i / per) as f64 / (n - 1) as f64).min(1.0)))));
        parts.hair.append(&m);
    }

    /// `clear` moves a point of a lock out of whatever is in its way, such as the shoulders; it is
    /// told whether the lock falls in front.
    pub fn build(&self, head: &Head, clear: &dyn Fn(Vec3, bool) -> Vec3) -> HairParts {
        let mut parts = HairParts::default();
        let lift = self.cap_lift();
        // Under loose hair it fills the crown, where the roots of the locks lie apart.
        let crown = if self.tails == Tails::None { 0.022 + 0.030 * self.volume + 0.050 * self.spiky } else { 0.012 };
        let mut rows: Vec<Vec<Vec3>> = (0..=12)
            .map(|j| {
                let t = f64::from(j) / 12.0;
                (0..=40)
                    .map(|i| {
                        let a = f64::from(i) / 40.0 * 2.0 * PI - PI;
                        let r = mix(lookup(&HAIRLINE, a.abs().to_degrees())[1], 19.0, t);
                        let p = head.at(a, r);
                        let out = v(p.x, (p.y - 0.45).max(0.0), p.z + 0.335).normalized();
                        // The edge sinks into the skin, so it reads as growing hair.
                        p + out * mix(-0.003, lift + crown * ramp(0.50, 0.95, t), smooth(t * 5.0))
                    })
                    .collect()
            })
            .collect();
        // Closed over the crown.
        let top = rows[12].iter().fold(Vec3::ZERO, |a, p| a + *p) / rows[12].len() as f64;
        rows.push(vec![top + Vec3::Y * 0.002; rows[12].len()]);
        // To and fro over the bright strips of the picture; the first one is for locks underneath.
        let across = |i: usize| 1.0 - 0.125 * ((i % 14) as f64 - 7.0).abs();
        let cap = Mesh::grid(&rows, |j, i| [mix(across(i), 0.56, ramp(9.0, 12.0, j as f64)) as f32, shine_v(1.35 * (1.0 - (j as f64 / 12.0).min(1.0))) as f32]);
        parts.swing.extend(cap.pos.iter().map(|_| None));
        parts.hair.append(&cap);
        for l in self.locks().into_iter().chain(self.nape(head)) {
            self.add(&mut parts, &l, None, clear);
        }
        self.tails(&mut parts, head, clear);
        parts
    }
}

/// Middle of a tail's locks is not known to one lock; its own chord is close enough for facing.
fn spline_mid(path: &[Vec3], t: f64) -> Vec3 {
    path[0].lerp(path[path.len() - 1], t)
}

fn torus(c: Vec3, axis: Vec3, r: f64, thick: f64) -> Mesh {
    let side = axis.cross(if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalized();
    let up = side.cross(axis);
    let ring = |k: usize| {
        let (s, cs) = (k as f64 / 16.0 * 2.0 * PI).sin_cos();
        let out = side * cs + up * s;
        (0..8).map(|i| {
            let (a, b) = (f64::from(i) / 8.0 * 2.0 * PI).sin_cos();
            c + out * (r + thick * b) + axis * (thick * 1.3 * a)
        }).collect::<Vec<_>>()
    };
    let rings: Vec<Vec<Vec3>> = (0..=16).map(|k| ring(k % 16)).collect();
    crate::mesh::tube(&rings, |_, _| [0.5, 0.5], false, false)
}

/// Texture height of distance `d` from the crown: the first stretch, where the shine is, gets
/// most of the picture.
fn shine_v(d: f64) -> f64 {
    if d < 1.2 { 1.0 - 0.55 * d / 1.2 } else { (0.45 - 0.45 * (d - 1.2) / 6.0).max(0.02) }
}

fn shine_d(w: f64) -> f64 {
    if w > 0.45 { (1.0 - w) / 0.55 * 1.2 } else { 1.2 + (0.45 - w) / 0.45 * 6.0 }
}

/// Calm strands, a soft ring of light around the head, deeper roots and fading tips.
pub fn paint_hair(h: &Hair) -> Image {
    let c = h.color;
    let dark = mix3(times(c, 0.66), [0.22, 0.12, 0.26], 0.14);
    let glow = mix3(c.map(|k| (k * 1.40 + 0.09).min(1.0)), [1.0, 0.98, 0.96], 0.22);
    let reach = 1.0 + h.back.max(if h.tails == Tails::None { 0.0 } else { h.tail_length }).max(0.6) / DROP;
    Image::paint(1024, 512, |u, w| {
        let d = shine_d(w);
        let x = u * 1024.0;
        // Locks underneath are darker at the roots; where the upper ones end they are the hair.
        let c = if u < 0.125 { times(c, mix(mix(0.80, 0.90, h.spiky), 1.0, ramp(reach * 0.12, reach * 0.42, d))) } else { c };
        let mut p = mix3(c, h.tips, 0.85 * ramp(reach * 0.40, reach * 0.97, d));
        p = mix3(p, dark, 0.42 * (1.0 - ramp(0.0, 0.55, d)));
        // Few, soft strands.
        let fine = noise(x / 7.0, 3) * 0.55 + noise(x / 19.0, 7) * 0.45;
        p = mix3(p, dark, 0.26 * ramp(0.58, 0.82, fine));
        p = mix3(p, glow, 0.13 * ramp(0.60, 0.84, 1.0 - fine));
        // The edges of a lock are a little deeper, which keeps neighbours apart.
        let edge_of = (u * 8.0).fract();
        p = mix3(p, dark, 0.38 * (1.0 - ramp(0.0, 0.10, edge_of.min(1.0 - edge_of))));
        // The ring of light has long, fine teeth and fades at both ends.
        let teeth = noise(x / 13.0, 11) * 0.65 + noise(x / 5.0, 13) * 0.35;
        // Every lock catches the light at its own height and for its own length, some hardly.
        let own = (u * 8.0) as i64;
        let (rise, long) = (0.10 * hash(own + 31) - 0.05, 0.45 + 0.75 * hash(own + 77));
        let (top, low) = (0.52 + rise + 0.05 * noise(x / 40.0, 5), 0.58 + rise + 0.17 * long * teeth);
        let across = edge((edge_of - 0.5).abs() - 0.24 - 0.12 * long, 0.16);
        let band = edge(top - d, 0.06) * edge(d - low, 0.04) * across;
        mix3(p, glow, h.shine * band * ramp(0.10, 0.45, teeth))
    })
}

/// Directions of a plain ball, mixed into the normals so locks shade as one mass.
pub fn ball_normal(p: Vec3) -> Vec3 {
    let d = p - MID;
    v(d.x, (d.y * 0.8).max(-0.05), d.z)
}
