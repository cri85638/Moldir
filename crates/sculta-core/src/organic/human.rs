//! A dressed person with adjustable proportions, pose, hair and clothes.
//!
//! Everything is laid out for a figure one unit tall and scaled at the end. The body is measured
//! in body heights; the head, whose share of the height varies with age and style, in head
//! heights from its own centre.

use super::field::Rot;
use super::rig::{blob, block, flat_limb, limb, turn, turned_blob, v, within, Figure, Shape, Sketch};
use crate::math::Vec3;

/// Angles of one arm, in degrees: `swing` forward, `out` to the side, `bend` of the elbow, and
/// `twist` of the upper arm, which turns the way the elbow bends from forward to upward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arm {
    pub swing: f64,
    pub out: f64,
    pub bend: f64,
    pub twist: f64,
}

/// Angles of one leg, in degrees: `swing` forward, `out` to the side, `bend` of the knee.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    pub swing: f64,
    pub out: f64,
    pub bend: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hair {
    None,
    Short,
    Bob,
    Long,
    Ponytail,
    Bun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outfit {
    /// T-shirt, long trousers and shoes.
    Casual,
    /// Sleeveless top, shorts and shoes.
    Sport,
    /// One plain suit from neck to wrists and ankles, a neutral base for other clothes.
    Bodysuit,
}

#[derive(Debug, Clone)]
pub struct Human {
    /// Standing height, hair included.
    pub height: f64,
    /// Height measured in heads: 7.5 adult, about 5.5 a child, 3 to 4 a cartoon.
    pub heads: f64,
    /// 0 thin, 0.5 average, 1 heavy.
    pub build: f64,
    /// 0 soft, 1 athletic.
    pub muscle: f64,
    /// 0 broad shoulders, 1 wider hips.
    pub figure: f64,
    pub arms: [Arm; 2],
    pub legs: [Leg; 2],
    /// Head turn to its left, nod down and tilt to its left, in degrees.
    pub head: [f64; 3],
    /// Forward lean of the whole body in degrees.
    pub lean: f64,
    pub hair: Hair,
    pub outfit: Outfit,
    pub skin: [f32; 3],
    pub hair_color: [f32; 3],
    pub eyes: [f32; 3],
    pub top: [f32; 3],
    pub bottom: [f32; 3],
    pub shoes: [f32; 3],
}

impl Default for Human {
    fn default() -> Self {
        Self {
            height: 1.75,
            heads: 7.5,
            build: 0.5,
            muscle: 0.4,
            figure: 0.4,
            arms: [Arm { swing: 0.0, out: 10.0, bend: 10.0, twist: 0.0 }; 2],
            legs: [Leg { swing: 0.0, out: 3.0, bend: 0.0 }; 2],
            head: [0.0; 3],
            lean: 0.0,
            hair: Hair::Short,
            outfit: Outfit::Casual,
            skin: [0.80, 0.60, 0.48],
            hair_color: [0.20, 0.13, 0.09],
            eyes: [0.30, 0.42, 0.50],
            top: [0.25, 0.42, 0.58],
            bottom: [0.22, 0.24, 0.30],
            shoes: [0.88, 0.87, 0.84],
        }
    }
}

pub const POSES: &[&str] = &["stand", "apose", "tpose", "walk", "run", "sit", "wave"];
pub const HAIR: &[&str] = &["short", "bob", "long", "ponytail", "bun", "none"];
pub const OUTFITS: &[&str] = &["casual", "sport", "bodysuit"];

impl Human {
    /// Put the limbs in one of [`POSES`]. Left is `+X`.
    ///
    /// # Errors
    /// Names the accepted poses when `name` is not one.
    pub fn pose(&mut self, name: &str) -> Result<(), String> {
        let arm = |swing, out, bend| Arm { swing, out, bend, twist: 0.0 };
        let leg = |swing, out, bend| Leg { swing, out, bend };
        (self.arms, self.legs, self.lean) = match name {
            "stand" => ([arm(0.0, 10.0, 10.0); 2], [leg(0.0, 3.0, 0.0); 2], 0.0),
            "apose" => ([arm(0.0, 40.0, 3.0); 2], [leg(0.0, 5.0, 0.0); 2], 0.0),
            "tpose" => ([arm(0.0, 90.0, 0.0); 2], [leg(0.0, 4.0, 0.0); 2], 0.0),
            "walk" => (
                [arm(-24.0, 8.0, 14.0), arm(26.0, 8.0, 24.0)],
                [leg(24.0, 1.0, 6.0), leg(-18.0, 1.0, 22.0)],
                3.0,
            ),
            "run" => (
                [arm(-42.0, 12.0, 85.0), arm(48.0, 10.0, 95.0)],
                [leg(58.0, 1.0, 72.0), leg(-24.0, 1.0, 62.0)],
                12.0,
            ),
            "sit" => ([arm(28.0, 8.0, 62.0); 2], [leg(86.0, 7.0, 86.0); 2], 0.0),
            "wave" => ([Arm { twist: 80.0, ..arm(0.0, 82.0, 98.0) }, arm(0.0, 10.0, 10.0)], [leg(0.0, 3.0, 0.0); 2], 0.0),
            _ => return Err(format!("unknown pose '{name}' (use {})", POSES.join(", "))),
        };
        Ok(())
    }

    /// Lay the figure out as clay, standing on `z = 0` and facing `-Y`.
    ///
    /// # Errors
    /// Names the first measure that is out of range.
    pub fn build(&self) -> Result<Figure, String> {
        if !self.height.is_finite() || self.height <= 0.0 {
            return Err(format!("height must be a positive number (got {})", self.height));
        }
        within("heads", self.heads, 2.5, 9.0)?;
        for (what, value) in [("build", self.build), ("muscle", self.muscle), ("figure", self.figure)] {
            within(what, value, 0.0, 1.0)?;
        }
        for a in &self.arms {
            within("arm swing", a.swing, -60.0, 180.0)?;
            within("arm out", a.out, 0.0, 180.0)?;
            within("arm bend", a.bend, 0.0, 150.0)?;
            within("arm twist", a.twist, -90.0, 120.0)?;
        }
        for l in &self.legs {
            within("leg swing", l.swing, -45.0, 120.0)?;
            within("leg out", l.out, 0.0, 60.0)?;
            within("leg bend", l.bend, 0.0, 150.0)?;
        }
        for (what, value, most) in
            [("head turn", self.head[0], 80.0), ("head nod", self.head[1], 50.0), ("head tilt", self.head[2], 40.0)]
        {
            within(what, value, -most, most)?;
        }
        within("lean", self.lean, -30.0, 60.0)?;
        Body::new(self).build()
    }
}

/// Measures derived from the settings, for a figure one unit tall.
struct Body<'a> {
    h: &'a Human,
    sk: Sketch,
    /// Head height.
    head: f64,
    /// Scale of everything below the chin.
    s: f64,
    /// Extra thickness of the limbs of short, big-headed figures.
    chub: f64,
    /// Weight from -1 (thin) to 1 (heavy).
    fat: f64,
    anchors: Vec<(&'static str, Vec3)>,
}

/// One arm or leg after posing.
struct Chain {
    joints: [Vec3; 3],
    /// Turn of the upper and lower half.
    turns: [Rot; 2],
}

impl<'a> Body<'a> {
    fn new(h: &'a Human) -> Self {
        let head = 1.0 / h.heads;
        let s = (1.0 - head) / (1.0 - 1.0 / 7.5);
        Self {
            h,
            sk: Sketch::default(),
            head,
            s,
            chub: (7.5 / h.heads).powf(0.35),
            fat: h.build * 2.0 - 1.0,
            anchors: Vec::new(),
        }
    }

    fn build(mut self) -> Result<Figure, String> {
        let lean = turn(self.h.lean, 0.0, 0.0);
        let mirrored = self.h.arms[0] == self.h.arms[1] && self.h.legs[0] == self.h.legs[1];
        self.torso();
        // Matching sides are one mirrored piece, which keeps both halves of the mesh identical.
        let from = self.sk.len();
        for side in 0..if mirrored { 1 } else { 2 } {
            self.arm(side, mirrored);
            self.leg(side, mirrored);
        }
        if !mirrored {
            self.sk.pair_up(from);
        }
        self.neck_and_head();
        let mut fig = Figure { clay: self.sk.finish()?, anchors: self.anchors };
        if mirrored {
            for (left, right) in [("hand_l", "hand_r"), ("foot_l", "foot_r")] {
                if let Some(&(_, p)) = fig.anchors.iter().find(|a| a.0 == left) {
                    fig.anchors.push((right, Vec3::new(-p.x, p.y, p.z)));
                }
            }
        }
        if self.h.lean != 0.0 {
            fig.clay = fig.clay.into_iter().map(|c| c.map_prims(|p| p.placed(&lean, Vec3::ZERO, Vec3::ZERO))).collect();
            for a in &mut fig.anchors {
                a.1 = lean.apply(a.1);
            }
        }
        let k = self.h.height;
        fig.clay = fig.clay.into_iter().map(|c| c.scaled(k)).collect();
        for a in &mut fig.anchors {
            a.1 = a.1 * k;
        }
        Ok(fig.grounded())
    }

    /// Body point: `x` and `y` in body heights, `z` as a share of the standard figure.
    fn p(&self, x: f64, y: f64, z: f64) -> Vec3 {
        Vec3::new(x, y, z) * self.s
    }

    fn torso(&mut self) {
        let (s, fat, fig) = (self.s, self.fat, self.h.figure);
        let t = s * self.chub.sqrt();
        let belly = 1.0 + if fat > 0.0 { 0.62 * fat } else { 0.16 * fat };
        let trunk = 1.0 + if fat > 0.0 { 0.30 * fat } else { 0.10 * fat };
        let hips = 1.0 + 0.16 * (fig - 0.4);
        let waist = 1.04 - 0.18 * (fig - 0.4) + 0.05 * self.h.muscle;
        let chest = 1.0 - 0.10 * (fig - 0.4) + 0.08 * (self.h.muscle - 0.4);
        // Radii are half depths; the cross-section is widened by the flat factor.
        let trunk_line = [
            (self.p(0.0, 0.006, 0.505), 0.052 * trunk * hips * t),
            (self.p(0.0, 0.006, 0.545), 0.060 * trunk * hips * t),
            (self.p(0.0, -0.004 - 0.012 * fat.max(0.0), 0.625), 0.050 * belly * waist * t),
            (self.p(0.0, 0.000, 0.715), 0.060 * trunk * chest * t),
            (self.p(0.0, 0.008, 0.775), 0.054 * trunk.sqrt() * chest * t),
            (self.p(0.0, 0.012, 0.815), 0.034 * t),
        ];
        self.sk.add(flat_limb(&trunk_line, [1.42, 1.0, 1.0], &Rot::IDENTITY).k(0.03 * s).tag("torso"));
        // Shoulder line, from the neck out over the joint.
        let sx = self.shoulder().x;
        let yoke = [
            (self.p(0.012, 0.012, 0.842), 0.021 * t),
            (Vec3::new(sx * 0.55, 0.012 * s, 0.812 * s), 0.021 * t),
            (Vec3::new(sx * 0.94, 0.008 * s, 0.787 * s), 0.020 * t),
        ];
        self.sk.add(limb(&yoke).k(0.035 * s).tag("torso").paired());
        // Chest: flat and square on a broad figure, rounder and lower on a hip-heavy one.
        let r = 0.036 + 0.004 * fig + 0.006 * self.h.muscle;
        let cz = 0.735 - 0.012 * fig;
        self.sk.add(
            blob(self.p(0.040, -0.026 - 0.010 * fig, cz), [r * 1.18 * t, r * (0.56 + 0.22 * fig) * t, r * 0.92 * t])
                .k(0.035 * s)
                .tag("torso")
                .paired(),
        );
        // Seat.
        self.sk.add(
            blob(self.p(0.040, 0.032, 0.505), [0.046 * trunk * hips * t, 0.044 * trunk * t, 0.050 * t])
                .k(0.03 * s)
                .tag("torso")
                .paired(),
        );
        self.anchors.push(("chest", self.p(0.0, -0.062 * trunk, 0.735)));
        self.anchors.push(("back", self.p(0.0, 0.066 * trunk, 0.735)));
        self.anchors.push(("waist", self.p(0.0, 0.0, 0.60)));
    }

    fn shoulder(&self) -> Vec3 {
        let wide = 0.099 - 0.011 * (self.h.figure - 0.4) + 0.008 * (self.h.muscle - 0.4) + 0.006 * self.fat;
        self.p(wide, 0.008, 0.782)
    }

    /// Joint positions of a limb hanging from `root`, given its angles.
    fn chain(root: Vec3, side: f64, [swing, out, bend, twist]: [f64; 4], len: [f64; 2]) -> Chain {
        // Down is -Z. Swinging forward turns it towards -Y, out turns it to its own side.
        let upper = turn(-swing, 0.0, 0.0).after(&turn(0.0, -out * side, 0.0)).after(&turn(0.0, 0.0, twist * side));
        let lower = upper.after(&turn(-bend, 0.0, 0.0));
        let mid = root + upper.apply(Vec3::Z * -len[0]);
        let end = mid + lower.apply(Vec3::Z * -len[1]);
        Chain { joints: [root, mid, end], turns: [upper, lower] }
    }

    fn arm(&mut self, side: usize, mirrored: bool) {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let a = self.h.arms[side];
        let s = self.s;
        let root = self.shoulder();
        let root = Vec3::new(root.x * sign, root.y, root.z);
        let len = [0.165 * s, 0.146 * s];
        let c = Self::chain(root, sign, [a.swing, a.out, a.bend, a.twist], len);
        let [r0, mid, wrist] = c.joints;
        let m = self.h.muscle;
        let t = s * self.chub * (1.0 + 0.20 * self.fat);
        let along = |from: Vec3, to: Vec3, f: f64| from.lerp(to, f);
        // Elbow bends keep the forearm bulge on the outer side.
        let bulge = c.turns[1].apply(Vec3::new(0.004 * sign, 0.0, 0.0)) * s;
        let line = [
            (r0, (0.0245 + 0.006 * m) * t),
            (along(r0, mid, 0.42), (0.0225 + 0.005 * m) * t),
            (along(r0, mid, 0.88), 0.0178 * t),
            (mid, 0.0176 * t),
            (along(mid, wrist, 0.12), 0.0182 * t),
            (along(mid, wrist, 0.32) + bulge, (0.0192 + 0.003 * m) * t),
            (along(mid, wrist, 0.80), 0.0135 * t),
            (wrist, 0.0122 * t),
        ];
        let done = |shape: Shape| if mirrored { shape.paired() } else { shape.one_sided() };
        let tag = "arms";
        self.sk.add(done(limb(&line).ks(0.045 * s, 0.006 * s).tag(tag)));
        self.hand(sign, wrist, &c.turns[1], &done);
        let sleeve = match self.h.outfit {
            Outfit::Casual => 0.62,
            Outfit::Sport => 0.0,
            Outfit::Bodysuit => 2.0,
        };
        if sleeve > 0.0 {
            // A tube around the arm; where its round end meets the arm is the cuff.
            let mut cover = vec![(r0 + (r0 - mid) * 0.6, 0.06 * t), (r0, 0.06 * t)];
            if sleeve > 1.0 {
                cover.push((mid, 0.05 * t));
                cover.push((along(mid, wrist, 0.66), 0.045 * t));
            } else {
                cover.push((along(r0, mid, sleeve - 0.25), 0.058 * t));
            }
            let grow = if sleeve > 1.0 { 0.0015 } else { 0.0055 } * s;
            self.sk.add(done(limb(&cover).dye(self.h.top).grow(grow).on(&[tag]).tag("top")));
        }
        let hand = wrist + c.turns[1].apply(Vec3::Z * -0.05 * s);
        self.anchors.push((if side == 0 { "hand_l" } else { "hand_r" }, hand));
    }

    /// Hand hanging from `wrist`: palm towards the body, thumb forward.
    fn hand(&mut self, sign: f64, wrist: Vec3, rot: &Rot, done: &impl Fn(Shape) -> Shape) {
        // Hand length; every measure below is a share of it.
        let l = 0.108 * self.s * self.chub.powf(0.6);
        let at = |x: f64, y: f64, z: f64| wrist + rot.apply(Vec3::new(x * sign, y, z) * l);
        let palm = [
            (at(0.0, 0.0, 0.02), 0.098 * l),
            (at(0.005, -0.010, -0.18), 0.150 * l),
            (at(0.0, -0.005, -0.40), 0.165 * l),
        ];
        self.sk.add(done(flat_limb(&palm, [0.62, 1.28, 1.0], rot).ks(0.10 * l, 0.03 * l).tag("hands")));
        // Base across the palm, length, thickness, spread and curl of each finger.
        let fingers = [
            (-0.172, 0.43, 0.0470, -0.050, 1.0),
            (-0.056, 0.48, 0.0490, -0.012, 1.1),
            (0.060, 0.44, 0.0465, 0.022, 1.3),
            (0.166, 0.34, 0.0415, 0.062, 1.5),
        ];
        for (y, len, r, spread, curl) in fingers {
            let start = -0.44 + 0.9 * (y + 0.05_f64).powi(2) * 1.2;
            let joint = |f: f64| at(-0.055 * curl * f * f * 1.6, y + spread * f, start - len * f);
            let line = [(joint(0.0), r * l * 1.05), (joint(0.45), r * l), (joint(0.78), r * l * 0.94), (joint(1.0), r * l * 0.80)];
            self.sk.add(done(limb(&line).ks(0.035 * l, 0.004 * l).tag("hands")));
        }
        let thumb = [
            (at(-0.02, -0.110, -0.10), 0.085 * l),
            (at(-0.06, -0.225, -0.24), 0.066 * l),
            (at(-0.085, -0.290, -0.37), 0.054 * l),
            (at(-0.095, -0.315, -0.47), 0.043 * l),
        ];
        self.sk.add(done(limb(&thumb).ks(0.08 * l, 0.004 * l).tag("hands")));
    }

    fn leg(&mut self, side: usize, mirrored: bool) {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let g = self.h.legs[side];
        let (s, m) = (self.s, self.h.muscle);
        let hip_x = 0.049 + 0.006 * (self.h.figure - 0.4) + 0.006 * self.fat.max(0.0);
        let root = self.p(hip_x * sign, 0.004, 0.500);
        let len = [0.232 * s, 0.226 * s];
        // A knee bends the other way round from an elbow.
        let c = Self::chain(root, sign, [g.swing, g.out, -g.bend, 0.0], len);
        let [r0, knee, ankle] = c.joints;
        let t = s * self.chub * (1.0 + 0.22 * self.fat);
        let up = |f: f64, y: f64| r0.lerp(knee, f) + c.turns[0].apply(Vec3::Y * y) * s;
        let low = |f: f64, y: f64| knee.lerp(ankle, f) + c.turns[1].apply(Vec3::Y * y) * s;
        let line = [
            (r0, 0.0480 * t),
            (up(0.35, -0.004), (0.0430 + 0.003 * m) * t),
            (up(0.90, -0.004), 0.0290 * t),
            (knee + c.turns[0].apply(Vec3::Y * -0.005) * s, 0.0276 * t),
            (low(0.10, -0.002), 0.0268 * t),
            (low(0.32, 0.010), (0.0285 + 0.003 * m) * t),
            (low(0.75, 0.005), 0.0185 * t),
            (low(1.0, 0.002), 0.0172 * t),
        ];
        let done = |shape: Shape| if mirrored { shape.paired() } else { shape.one_sided() };
        self.sk.add(done(limb(&line).ks(0.03 * s, 0.008 * s).tag("legs")));
        self.foot(sign, ankle, &c.turns[1], g, &done);
        let (reach, grow) = match self.h.outfit {
            Outfit::Casual => (0.80, 0.0055),
            Outfit::Sport => (0.0, 0.0075),
            Outfit::Bodysuit => (0.78, 0.0015),
        };
        let color = if self.h.outfit == Outfit::Bodysuit { self.h.top } else { self.h.bottom };
        let mut cover = vec![(r0 + (r0 - knee) * 0.5, 0.085 * t), (r0, 0.085 * t)];
        if reach > 0.0 {
            cover.push((knee, 0.075 * t));
            cover.push((low(reach, 0.0), 0.060 * t));
        } else {
            cover.push((up(0.42, 0.0), 0.080 * t));
        }
        self.sk.add(done(limb(&cover).dye(color).grow(grow * s).on(&["legs"]).tag("bottom")));
        self.anchors.push((if side == 0 { "foot_l" } else { "foot_r" }, ankle + Vec3::new(0.0, -0.04 * s, -0.02 * s)));
    }

    /// A shoe. It stays level unless the leg swings back, when only the toes touch down.
    fn foot(&mut self, sign: f64, ankle: Vec3, shin: &Rot, g: Leg, done: &impl Fn(Shape) -> Shape) {
        let l = 0.150 * self.s * self.chub.powf(0.4);
        let tip = shin.apply(Vec3::Z * -1.0);
        // How far the shin leans back; the heel lifts with it, up to a point.
        let back = tip.y.atan2(-tip.z).to_degrees();
        let pitch = if g.bend > 100.0 || back > 0.0 { (back * 0.8).min(65.0) } else { back * 0.35 };
        let rot = turn(pitch, 0.0, 6.0 * sign);
        let at = |x: f64, y: f64, z: f64| ankle + rot.apply(Vec3::new(x * sign, y, z) * l);
        let drop = -0.225;
        let color = if self.h.outfit == Outfit::Bodysuit { self.h.top } else { self.h.shoes };
        let line = [
            (at(0.0, 0.13, drop + 0.02), 0.150 * l),
            (at(0.0, -0.18, drop + 0.02), 0.145 * l),
            (at(0.01, -0.45, drop - 0.01), 0.140 * l),
            (at(-0.01, -0.64, drop - 0.03), 0.110 * l),
        ];
        self.sk.add(done(flat_limb(&line, [1.12, 1.0, 1.0], &rot).ks(0.05 * l, 0.05 * l).color(color).tag("shoes")));
        // The instep and collar join the shoe to the ankle.
        let collar = [(at(0.0, 0.02, 0.02), 0.145 * l), (at(0.0, -0.05, -0.10), 0.150 * l), (at(0.0, -0.26, drop + 0.05), 0.120 * l)];
        self.sk.add(done(limb(&collar).k(0.05 * l).color(color).tag("shoes")));
        // A flat sole gives the shoe an edge to stand on.
        let z = drop - 0.108;
        let sole = [
            (at(0.0, 0.13, z), 0.142 * l),
            (at(0.0, -0.18, z), 0.134 * l),
            (at(0.010, -0.46, z), 0.150 * l),
            (at(-0.006, -0.65, z), 0.112 * l),
        ];
        let dark = if self.h.outfit == Outfit::Bodysuit { color } else { color.map(|c| c * 0.5) };
        self.sk.add(done(flat_limb(&sole, [1.12, 1.12, 0.42], &rot).k(0.004 * l).color(dark).tag("shoes")));
    }

    fn neck_and_head(&mut self) {
        let (s, hh) = (self.s, self.head);
        let top = 1.0 - hh * 0.5;
        // The head turns about the top of the neck, behind the jaw.
        let pivot = Vec3::new(0.0, 0.010 * s, 1.0 - hh * 0.86);
        let [yaw, nod, tilt] = self.h.head;
        let rot = turn(nod, tilt, yaw);
        let t = s * self.chub.sqrt() * (1.0 + 0.10 * self.fat);
        let r = (0.0275 - 0.005 * (self.h.figure - 0.4) + 0.004 * self.h.muscle) * t;
        let neck = [
            (self.p(0.0, 0.014, 0.815), r * 1.15),
            (pivot.lerp(self.p(0.0, 0.014, 0.83), 0.4), r),
            (pivot + rot.apply(Vec3::new(0.0, 0.02, 0.30) * hh), r * 0.95),
        ];
        self.sk.add(limb(&neck).k(0.022 * s).tag("neck"));
        let center = Vec3::new(0.0, 0.004 * s, top);
        let mut face = Head { h: self.h, hh, center, pivot, rot, sk: &mut self.sk };
        face.skull();
        face.eyes();
        face.nose_and_mouth();
        face.ears();
        face.hair();
        let anchor = |p: [f64; 3]| rot.apply(center + v(p) * hh - pivot) + pivot;
        self.anchors.push(("head", anchor([0.0; 3])));
        self.anchors.push(("face", anchor([0.0, -0.36, -0.04])));
        self.anchors.push(("crown", anchor([0.0, 0.05, 0.5])));
        self.clothes_on_torso();
    }

    fn clothes_on_torso(&mut self) {
        let (s, h) = (self.s, self.h);
        let suit = h.outfit == Outfit::Bodysuit;
        let wide = 0.8 * s;
        let slab = |lo: f64, hi: f64| block(Vec3::Z * ((lo + hi) * 0.5 * s), [wide, wide, (hi - lo) * s], 0.0);
        let loose = if suit { 0.0015 } else { 0.0065 } * s;
        // The shirt hangs over the trousers, whose waistband stays hidden under it.
        let hem = if h.outfit == Outfit::Sport { 0.585 } else { 0.548 };
        self.sk.add(slab(0.30, hem + 0.002).dye(if suit { h.top } else { h.bottom }).grow(if suit { loose } else { loose * 0.6 }).on(&["torso"]).tag("bottom"));
        self.sk.add(slab(hem, 0.95).dye(h.top).grow(loose).on(&["torso", "neck"]).tag("top"));
        // A round neckline: skin again where a tube around the neck meets the chest.
        let collar = if suit { 0.036 } else { 0.044 };
        let line = [(self.p(0.0, 0.026, 0.80), collar * s), (self.p(0.0, 0.004, 0.90), collar * s)];
        self.sk.add(limb(&line).dye(h.skin).grow(-loose).on(&["torso", "neck"]).tag("neck"));
    }
}

/// Head details, in head heights from the centre of the head.
struct Head<'a, 'b> {
    h: &'a Human,
    hh: f64,
    center: Vec3,
    pivot: Vec3,
    rot: Rot,
    sk: &'b mut Sketch,
}

impl Head<'_, '_> {
    fn at(&self, p: [f64; 3]) -> Vec3 {
        self.center + v(p) * self.hh
    }

    /// Finish a piece laid out with the head upright: turn it with the neck.
    fn put(&mut self, shape: Shape) {
        let shape = if self.rot == Rot::IDENTITY { shape } else { shape.moved(&self.rot, self.pivot, Vec3::ZERO).one_sided() };
        self.sk.add(shape);
    }

    fn ball(&self, p: [f64; 3], r: [f64; 3]) -> Shape {
        self.oval(p, r, [0.0; 3])
    }

    fn oval(&self, p: [f64; 3], r: [f64; 3], deg: [f64; 3]) -> Shape {
        turned_blob(self.at(p), r.map(|x| x * self.hh), deg)
    }

    fn line(&self, pts: &[[f64; 4]]) -> Shape {
        let pts: Vec<_> = pts.iter().map(|p| (self.at([p[0], p[1], p[2]]), p[3] * self.hh)).collect();
        limb(&pts)
    }

    fn skull(&mut self) {
        let hh = self.hh;
        let fig = self.h.figure;
        let full = 1.0 + 0.10 * (self.h.build - 0.5);
        let jaw = full * (1.03 - 0.08 * fig);
        self.put(self.ball([0.0, 0.065, 0.125], [0.325, 0.395, 0.345]).k(0.05 * hh).tag("head"));
        self.put(self.ball([0.0, -0.085, -0.10], [0.252 * full, 0.275, 0.335]).k(0.12 * hh).tag("head"));
        // Jaw line, from below the ear round to the chin.
        let line = [
            [0.152 * jaw, -0.020, -0.200, 0.070],
            [0.106 * jaw, -0.120, -0.335, 0.062],
            [0.042 * jaw, -0.225, -0.405, 0.062],
            [0.000, -0.242, -0.412, 0.062],
        ];
        self.put(self.line(&line).k(0.10 * hh).tag("head").paired());
        self.put(self.ball([0.125, -0.185, -0.190], [0.105 * full, 0.095, 0.120]).k(0.10 * hh).tag("head").paired());
        self.put(self.ball([0.165, -0.235, -0.045], [0.090, 0.075, 0.062]).k(0.10 * hh).tag("head").paired());
    }

    fn eyes(&mut self) {
        let hh = self.hh;
        // Big-headed figures get bigger eyes.
        let big = (7.5 / self.h.heads).powf(0.45);
        let (x, y, z) = (0.137, -0.262, 0.030);
        let brow = [[0.040, -0.335, 0.105, 0.030], [0.125, -0.330, 0.132, 0.034], [0.220, -0.245, 0.105, 0.028]];
        self.put(self.line(&brow).k(0.07 * hh).tag("head").paired());
        self.put(self.ball([x, y - 0.090, z], [0.075 * big, 0.052, 0.050 * big]).carve().k(0.05 * hh).paired());
        let r = 0.066 * big;
        // Lids are a skin ball with an almond opening; the eyeball sits inside it.
        self.put(self.ball([x, y, z], [r * 1.10; 3]).k(0.012 * hh).tag("head").paired());
        self.put(self.oval([x + 0.003, y - r * 1.05, z - 0.008 * big], [r * 0.94, r * 0.60, r * 0.40], [0.0, -5.0, 14.0]).carve().k(0.006 * hh).paired());
        self.put(self.ball([x, y, z], [r; 3]).k(0.0).color([0.93, 0.92, 0.90]).tag("eyes").paired());
        let look = [x - 0.004, y - r, z];
        self.put(self.ball(look, [r * 0.47, r * 0.4, r * 0.47]).dye(self.h.eyes).on(&["eyes"]).paired());
        self.put(self.ball(look, [r * 0.21, r * 0.4, r * 0.21]).dye([0.03, 0.03, 0.04]).on(&["eyes"]).paired());
        let hair = self.h.hair_color.map(|c| c * 0.9);
        let line = [[0.058, -0.352, 0.118, 0.010], [0.140, -0.349, 0.150, 0.014], [0.228, -0.262, 0.122, 0.007]];
        self.put(self.line(&line).k(0.010 * hh).color(hair).tag("hair").paired());
    }

    fn nose_and_mouth(&mut self) {
        let hh = self.hh;
        let skin = self.h.skin;
        let small = (self.h.heads / 7.5).powf(0.5);
        let out = |y: f64| -0.33 + (y + 0.33) * small;
        let nose = [
            [0.0, -0.319, 0.070, 0.026],
            [0.0, out(-0.366), -0.035, 0.027],
            [0.0, out(-0.406), -0.108, 0.034],
            [0.0, out(-0.366), -0.150, 0.026],
        ];
        self.put(self.line(&nose).k(0.050 * hh).tag("head"));
        self.put(self.ball([0.038, out(-0.360), -0.130], [0.025, 0.036, 0.023]).k(0.024 * hh).tag("head").paired());
        let shade = skin.map(|c| c * 0.38);
        self.put(self.ball([0.019, out(-0.392), -0.156], [0.010, 0.018, 0.012]).dye(shade).on(&["head"]).paired());
        // Lips a little redder and darker than the skin.
        let lips = [skin[0] * 0.92, skin[1] * 0.76, skin[2] * 0.76];
        self.put(self.ball([0.0, -0.262, -0.262], [0.115, 0.080, 0.085]).k(0.07 * hh).tag("head"));
        let arc = |y: f64, z: f64, r: f64, side: [f64; 3]| {
            let [sx, sy, sz] = side;
            [[-sx, sy, sz, 0.005], [-0.036, y + 0.006, z, r], [0.0, y, z - 0.003, r], [0.036, y + 0.006, z, r], [sx, sy, sz, 0.005]]
        };
        let upper = arc(-0.341, -0.254, 0.010, [0.098, -0.288, -0.266]);
        let lower = arc(-0.334, -0.281, 0.013, [0.092, -0.288, -0.271]);
        let line = arc(-0.350, -0.266, 0.0045, [0.102, -0.292, -0.268]);
        self.put(self.line(&upper).k(0.016 * hh).color(lips).tag("lips"));
        self.put(self.line(&lower).k(0.016 * hh).color(lips).tag("lips"));
        self.put(self.line(&line).dye(lips.map(|c| c * 0.45)).grow(-0.004 * hh).on(&["lips", "head"]));
    }

    fn ears(&mut self) {
        let hh = self.hh;
        self.put(self.oval([0.325, 0.045, 0.010], [0.026, 0.066, 0.105], [8.0, 6.0, 28.0]).k(0.022 * hh).tag("head").paired());
        self.put(self.oval([0.352, 0.022, 0.018], [0.018, 0.036, 0.064], [8.0, 6.0, 28.0]).carve().k(0.014 * hh).paired());
    }

    fn hair(&mut self) {
        let hh = self.hh;
        let c = self.h.hair_color;
        let style = self.h.hair;
        if style == Hair::None {
            return;
        }
        // The cap covers the skull behind a hairline that dips at the temples.
        let cap = |s: Shape| s.color(c).tag("hair");
        self.put(cap(self.ball([0.0, 0.100, 0.155], [0.348, 0.400, 0.345]).k(0.02 * hh)));
        self.put(cap(self.oval([0.0, -0.150, 0.365], [0.240, 0.190, 0.090], [26.0, 0.0, 0.0]).k(0.09 * hh)));
        match style {
            Hair::None => {}
            Hair::Short => {
                self.put(cap(self.ball([0.0, 0.235, -0.060], [0.250, 0.215, 0.200]).k(0.08 * hh)));
            }
            Hair::Bob | Hair::Long => {
                let end = if style == Hair::Bob { -0.42 } else { -1.05 };
                let side = [
                    [0.235, -0.060, 0.330, 0.110],
                    [0.335, 0.030, 0.050, 0.095],
                    [0.325, 0.080, -0.220, 0.090],
                    [0.270, 0.130, end, 0.055],
                ];
                self.put(cap(self.line(&side).ks(0.10 * hh, 0.05 * hh)).paired());
                let back = [
                    [0.0, 0.330, 0.200, 0.200],
                    [0.0, 0.330, -0.150, 0.210],
                    [0.0, 0.300, end, 0.120],
                ];
                let pts: Vec<_> = back.iter().map(|p| (self.at([p[0], p[1], p[2]]), p[3] * hh)).collect();
                self.put(cap(flat_limb(&pts, [1.55, 0.75, 1.0], &Rot::IDENTITY).ks(0.10 * hh, 0.08 * hh)));
            }
            Hair::Ponytail => {
                let tail = [
                    [0.0, 0.440, 0.260, 0.060],
                    [0.0, 0.620, 0.230, 0.105],
                    [0.0, 0.680, -0.100, 0.115],
                    [0.0, 0.600, -0.520, 0.035],
                ];
                self.put(cap(self.line(&tail).ks(0.04 * hh, 0.02 * hh)));
                self.put(cap(self.ball([0.0, 0.215, -0.030], [0.250, 0.220, 0.200]).k(0.08 * hh)));
            }
            Hair::Bun => {
                self.put(cap(self.ball([0.0, 0.400, 0.390], [0.165, 0.155, 0.150]).k(0.025 * hh)));
                self.put(cap(self.ball([0.0, 0.215, -0.030], [0.250, 0.220, 0.200]).k(0.08 * hh)));
            }
        }
    }
}
