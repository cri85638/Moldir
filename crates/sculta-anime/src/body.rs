//! The figure: proportions, skeleton, and one continuous quad skin that opens into arms, legs and
//! five fingers. Metres, Y up, facing `+Z`, arms straight out (the pose rigs are built in).

use crate::mesh::{lookup, mix, ramp, v, Mesh, Skin};
use crate::model::Bone;
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// Around half the torso, front to back.
pub const HALF: usize = 16;
/// Around an arm or a leg.
pub const LIMB: usize = 20;

/// Heights are shares of the chin height, everything else shares of the girth.
/// `[y, half width, front, back, squareness]`, first for a slim young woman, then a young man.
const TORSO: [[[f64; 5]; 14]; 2] = [
    [
        [0.575, 0.103, 0.049, -0.059, 2.2],
        [0.615, 0.105, 0.051, -0.063, 2.2],
        [0.655, 0.099, 0.049, -0.058, 2.2],
        [0.700, 0.086, 0.047, -0.047, 2.15],
        [0.755, 0.073, 0.045, -0.037, 2.1],
        [0.800, 0.075, 0.047, -0.039, 2.1],
        [0.850, 0.079, 0.051, -0.046, 2.15],
        [0.885, 0.079, 0.050, -0.051, 2.2],
        [0.915, 0.078, 0.042, -0.053, 2.25],
        [0.938, 0.072, 0.032, -0.051, 2.3],
        [0.955, 0.055, 0.019, -0.045, 2.2],
        [0.966, 0.0355, 0.0145, -0.0385, 2.0],
        [0.980, 0.0262, 0.0150, -0.0335, 2.0],
        [1.030, 0.0240, 0.0210, -0.0265, 2.0],
    ],
    [
        [0.560, 0.105, 0.052, -0.062, 2.3],
        [0.600, 0.106, 0.054, -0.064, 2.3],
        [0.655, 0.101, 0.053, -0.059, 2.3],
        [0.700, 0.093, 0.051, -0.049, 2.3],
        [0.755, 0.086, 0.050, -0.042, 2.3],
        [0.800, 0.091, 0.052, -0.045, 2.3],
        [0.850, 0.100, 0.056, -0.054, 2.35],
        [0.885, 0.104, 0.056, -0.060, 2.4],
        [0.915, 0.104, 0.049, -0.062, 2.45],
        [0.940, 0.097, 0.036, -0.059, 2.4],
        [0.958, 0.073, 0.022, -0.052, 2.2],
        [0.969, 0.046, 0.018, -0.045, 2.0],
        [0.984, 0.0335, 0.019, -0.040, 2.0],
        [1.030, 0.0305, 0.0255, -0.0315, 2.0],
    ],
];

/// Leg from the ankle up: `[y, half width, half depth, centre depth, centre x]`.
const LEG: [[f64; 5]; 9] = [
    [0.050, 0.0195, 0.0260, -0.0200, 0.057],
    [0.090, 0.0185, 0.0245, -0.0230, 0.057],
    [0.150, 0.0205, 0.0260, -0.0275, 0.059],
    [0.245, 0.0290, 0.0345, -0.0310, 0.061],
    [0.310, 0.0290, 0.0350, -0.0240, 0.060],
    [0.367, 0.0275, 0.0330, -0.0130, 0.058],
    [0.430, 0.0320, 0.0360, -0.0060, 0.057],
    [0.500, 0.0400, 0.0420, -0.0030, 0.057],
    [0.560, 0.0470, 0.0490, -0.0040, 0.056],
];

/// Arm along `x` from the shoulder joint (0) to the wrist (1): half height, half depth.
const ARM: [[f64; 3]; 8] = [
    [0.00, 0.0275, 0.0300],
    [0.10, 0.0255, 0.0265],
    [0.25, 0.0220, 0.0235],
    [0.46, 0.0185, 0.0200],
    [0.52, 0.0180, 0.0195],
    [0.64, 0.0185, 0.0205],
    [0.85, 0.0140, 0.0160],
    [1.00, 0.0110, 0.0145],
];

/// A closed outline that changes with height: the torso and everything worn over it.
#[derive(Debug, Clone)]
pub struct Form(pub Vec<[f64; 5]>);

impl Form {
    pub fn at(&self, a: f64, y: f64) -> Vec3 {
        let [_, w, zf, zb, n] = lookup(&self.0, y);
        let (s, c) = a.sin_cos();
        let mid = 0.5 * (zf + zb);
        let k = (s.abs().powf(n) + c.abs().powf(n)).powf(-1.0 / n);
        v(w * s * k, y, mid + (if c > 0.0 { zf - mid } else { mid - zb }) * c * k)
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

#[derive(Debug, Clone, Copy)]
pub struct Figure {
    /// Head height, chin height and girth unit in metres.
    pub head: f64,
    pub chin: f64,
    pub girth: f64,
    /// 0 for a slim young woman, 1 for a young man.
    pub male: f64,
}

impl Figure {
    pub fn new(height: f64, heads: f64, male: f64) -> Self {
        let head = height / heads;
        let chin = height - head;
        Self { head, chin, girth: (chin * 5.6 * head).sqrt(), male }
    }

    pub fn y(&self, share: f64) -> f64 {
        share * self.chin
    }

    pub fn g(&self, share: f64) -> f64 {
        share * self.girth
    }

    /// Where the head's own coordinates start: the chin is at `y = 0`, the spine at `z = -0.2`.
    pub fn head_at(&self, p: Vec3) -> Vec3 {
        v(p.x * self.head, self.chin + p.y * self.head, (p.z + 0.185) * self.head)
    }

    /// The torso, `grow` larger all round.
    pub fn torso(&self, grow: f64) -> Form {
        Form(
            TORSO[0]
                .iter()
                .zip(&TORSO[1])
                .map(|(f, m)| {
                    let r: Vec<f64> = f.iter().zip(m).map(|(f, m)| mix(*f, *m, self.male)).collect();
                    [self.y(r[0]), self.g(r[1]) + grow, self.g(r[2]) + grow, self.g(r[3]) - grow, r[4]]
                })
                .collect(),
        )
    }

    pub fn shoulder(&self) -> Vec3 {
        v(self.g(mix(0.073, 0.096, self.male)), self.y(0.917), self.g(-0.009))
    }

    pub fn arm_length(&self) -> f64 {
        self.girth * 0.3175
    }

    /// Point around the arm: `t` from shoulder to wrist (it may run past both), `k` in steps of
    /// the limb ring starting low at the front and turning backwards.
    pub fn arm(&self, t: f64, k: f64, grow: f64) -> Vec3 {
        let [_, h, d] = lookup(&ARM, t);
        let f = self.girth * mix(1.0, 1.22, self.male);
        let a = (-54.0 - k * 360.0 / LIMB as f64).to_radians();
        self.shoulder() + v(t * self.arm_length(), a.sin() * (h * f + grow), a.cos() * (d * f + grow))
    }

    /// Point around the leg at height `y` in metres, `k` starting at the inner front and turning
    /// outwards.
    pub fn leg(&self, y: f64, k: f64, grow: f64) -> Vec3 {
        let [_, w, d, z, x] = lookup(&LEG, y / self.chin);
        let f = self.girth * mix(1.0, 1.06, self.male);
        let a = (-54.0 + k * 360.0 / LIMB as f64).to_radians();
        v(x * self.girth + a.sin() * (w * f + grow), y, z * self.girth + a.cos() * (d * f + grow))
    }

    pub fn bones(&self) -> Vec<Bone> {
        let mut b: Vec<Bone> = Vec::new();
        let mut add = |name: &str, parent: Option<&str>, at: Vec3| {
            let parent = parent.map(|p| b.iter().position(|x| x.name == p).expect("parent bone comes first"));
            b.push(Bone { name: name.into(), parent, at, human: true });
        };
        add("hips", None, v(0.0, self.y(0.610), self.g(-0.004)));
        add("spine", Some("hips"), v(0.0, self.y(0.670), self.g(-0.006)));
        add("chest", Some("spine"), v(0.0, self.y(0.760), self.g(-0.008)));
        add("upperChest", Some("chest"), v(0.0, self.y(0.850), self.g(-0.010)));
        add("neck", Some("upperChest"), v(0.0, self.y(0.960), self.g(-0.012)));
        add("head", Some("neck"), v(0.0, self.chin + 0.10 * self.head, 0.0));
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
                v(cx * self.girth * x, self.y(y), z * self.girth)
            };
            add(&n("UpperLeg"), Some("hips"), v(self.g(0.060) * x, self.y(0.575), self.g(-0.004)));
            add(&n("LowerLeg"), Some(&n("UpperLeg")), leg(0.367));
            add(&n("Foot"), Some(&n("LowerLeg")), leg(0.055));
            add(&n("Toes"), Some(&n("Foot")), v(self.g(0.060) * x, self.y(0.015), self.g(0.060)));
        }
        b
    }

    fn hand(&self) -> f64 {
        self.girth * mix(1.0, 1.15, self.male)
    }

    /// Centre line of finger `f` (0 index to 3 little), `t` from knuckle to tip.
    fn finger(&self, f: usize, t: f64) -> Vec3 {
        let h = self.hand();
        let wrist = self.shoulder() + Vec3::X * self.arm_length();
        let z = [0.0148, 0.0048, -0.0052, -0.0146][f];
        let len = [0.056, 0.062, 0.057, 0.045][f];
        let start = [0.054, 0.056, 0.0535, 0.049][f];
        // Relaxed fingers bend a little down and fan out a little.
        wrist + v((start + len * t) * h, (0.001 - 0.007 * t * t) * h, (z * (1.0 + 0.22 * t)) * h)
    }

    fn thumb(&self, t: f64) -> Vec3 {
        let h = self.hand();
        let wrist = self.shoulder() + Vec3::X * self.arm_length();
        wrist + v((0.017 + 0.041 * t) * h, (-0.003 - 0.008 * t) * h, (0.016 + 0.021 * t - 0.006 * t * t) * h)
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
                let t = ramp(at - half, at + half, y / self.chin);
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
            let arm = ramp(s.x - 0.012 * g + reach, s.x + 0.030 * g + reach, x);
            let clav = 0.6 * ramp(s.x - 0.055 * g, s.x - 0.005 * g, x) * ramp(self.y(0.86), self.y(0.92), p.y);
            w.iter_mut().for_each(|e| e.1 *= (1.0 - clav) * (1.0 - arm));
            w.push((limb("Shoulder"), clav * (1.0 - arm)));
            let fore = ramp(s.x + 0.5 * l - 0.020 * g, s.x + 0.5 * l + 0.020 * g, x);
            let hand = ramp(s.x + l - 0.010 * g, s.x + l + 0.012 * g, x);
            w.push((limb("UpperArm"), arm * (1.0 - fore)));
            w.push((limb("LowerArm"), arm * fore * (1.0 - hand)));
            w.push((limb("Hand"), arm * hand));
        }
        if p.y < self.y(0.64) {
            let leg = 1.0 - ramp(self.y(0.545), self.y(0.625), p.y + 0.2 * (g * 0.06 - x).max(0.0));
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
        const YS: [f64; 15] = [0.575, 0.60, 0.63, 0.66, 0.69, 0.72, 0.75, 0.78, 0.81, 0.84, 0.862, 0.960, 0.969, 0.980, 0.998];
        let mut ys: Vec<f64> = YS.iter().chain(&ARM_ROWS).copied().filter(|y| *y > low + 0.004 && *y < high - 0.003).collect();
        ys.extend([low, high]);
        ys.sort_by(f64::total_cmp);
        ys.iter().map(|y| self.y(*y)).collect()
    }

    /// The skin: one mesh from the neck to fingertips and ankles. `keep` drops what clothes hide.
    pub fn skin(&self, bones: &[Bone], keep: impl Fn(Vec3) -> bool) -> Mesh {
        let mut m = Mesh::default();
        let flat = |_: f64, _: f64| [0.5, 0.5];
        let ys = self.torso_rows(0.575, 1.03);
        let (rows, rim) = self.torso_half(&mut m, &self.torso(0.0), &ys, |_| 0.0, flat);
        const LEGS: [f64; 17] = [0.525, 0.50, 0.465, 0.43, 0.40, 0.382, 0.365, 0.348, 0.325, 0.29, 0.25, 0.21, 0.17, 0.13, 0.09, 0.055, 0.03];
        self.legs_half(&mut m, &rows[0], &LEGS, |_| 0.0, flat);
        // Arm and hand.
        let mut low = rim;
        for t in [0.03, 0.10, 0.20, 0.31, 0.41, 0.46, 0.50, 0.54, 0.60, 0.70, 0.80, 0.90, 0.97] {
            let ring: Vec<u32> = (0..LIMB).map(|k| m.vert(self.arm(t, k as f64, 0.0), [0.5, 0.5])).collect();
            m.stitch(&low, &ring, true);
            low = ring;
        }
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
            high.push(m.vert(back.lerp(front, t) - Vec3::Y * self.y(drop), uv(front.y / self.chin, (17 + i) as f64 / LIMB as f64)));
        }
        for s in shares {
            let low: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let mut p = self.leg(self.y(*s), k as f64, grow(*s));
                    p.x = p.x.max(self.g(0.0015));
                    // The first ring still leans on the hips.
                    if *s > 0.52 {
                        p.y += self.y(0.020) * ((p.x / self.g(0.06)) - 1.0).max(0.0);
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
        for (x, wide, thick) in [(0.006, 0.0140, 0.0100), (0.016, 0.0165, 0.0098), (0.027, 0.0188, 0.0092), (0.040, 0.0196, 0.0082), (0.050, 0.0192, 0.0074)] {
            let ring: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let mut p = place(x, wide, thick, k);
                    // Knuckles run in an arc, the little finger starts lower.
                    if x > 0.045 {
                        p.x -= 0.26 * (p.z - at.z - 0.002 * h).powi(2) / (0.02 * h);
                    }
                    m.vert(p, [0.5, 0.5])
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
        Self::digit(m, &rim, |t| self.thumb(t), dir, 0.0082 * h, &[0.22, 0.38, 0.52, 0.68, 0.80, 0.92, 1.0]);
        // Webs between the fingers.
        let mids: Vec<u32> = (1..4)
            .map(|i| {
                let (a, b) = (m.pos[low[16 - 2 * i] as usize], m.pos[low[(18 + 2 * i) % LIMB] as usize]);
                m.vert(a.lerp(b, 0.5) + Vec3::X * (0.001 * h), [0.5, 0.5])
            })
            .collect();
        for f in 0..4 {
            let j0 = 2 * f;
            let (front, back) = (if f == 0 { low[17] } else { mids[f - 1] }, if f == 3 { low[7] } else { mids[f] });
            let (b, t) = (|j: usize| low[(18 + j) % LIMB], |j: usize| low[16 - j]);
            let rim = [front, b(j0), b(j0 + 1), b(j0 + 2), back, t(j0 + 2), t(j0 + 1), t(j0)];
            let r = [0.0062, 0.0063, 0.0060, 0.0053][f] * h;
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
            let k = r * mix(1.0, 0.86, *t) * (1.0 - 0.62 * tip * tip);
            let ring: Vec<u32> = (0..8)
                .map(|i| {
                    let a = f64::from(i) * PI / 4.0;
                    m.vert(line(*t) + side * (a.cos() * k) + up * (a.sin() * k), [0.5, 0.5])
                })
                .collect();
            m.stitch(&low, &ring, true);
            low = ring;
        }
        m.cap(&low, [0.5, 0.5]);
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
