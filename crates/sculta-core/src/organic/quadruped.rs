//! Four-legged animals. Every species is a table of control points for one plan of body, so a dog
//! and a horse share all the code and any mix of proportions still holds together.
//!
//! Tables are for an animal one unit tall at the withers, seen as `[y, z, radius]` along the
//! middle or `[x, y, z, radius]` on the left side.

use super::field::Rot;
use super::rig::{blob, block, eye, flat_limb, limb, turn, turned_blob, v, within, Figure, Shape, Sketch};
use crate::math::Vec3;

pub const SPECIES: &[&str] = &["dog", "cat", "horse", "bear"];
pub const POSES: &[&str] = &["stand", "walk", "run", "sit"];
pub const MARKINGS: &[&str] = &["plain", "belly", "stripes", "patches", "socks"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Stand,
    Walk,
    Run,
    Sit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Markings {
    Plain,
    /// Light chest, belly and muzzle.
    Belly,
    Stripes,
    Patches,
    /// Light lower legs and a blaze down the face.
    Socks,
}

#[derive(Debug, Clone)]
pub struct Quadruped {
    plan: &'static Plan,
    /// Height at the withers (the top of the shoulders).
    pub height: f64,
    /// 0 thin, 0.5 as usual for the species, 1 heavy.
    pub build: f64,
    /// Factors on the usual length of each part.
    pub body: f64,
    pub leg: f64,
    pub neck: f64,
    pub head: f64,
    pub snout: f64,
    pub ear: f64,
    pub tail: f64,
    /// Hanging instead of upright ears.
    pub floppy: bool,
    pub pose: Pose,
    pub markings: Markings,
    pub color: [f32; 3],
    /// Markings, and the inside of the ears.
    pub color2: [f32; 3],
    /// Mane and tail hair, hooves, nose.
    pub dark: [f32; 3],
    pub eyes: [f32; 3],
}

#[derive(Debug, PartialEq, Eq)]
enum Foot {
    Paw,
    Hoof,
}

#[derive(Debug)]
struct Plan {
    height: f64,
    trunk: [[f64; 3]; 6],
    /// Width of the trunk as a share of its depth.
    wide: f64,
    neck: [[f64; 3]; 3],
    neck_wide: f64,
    skull: [f64; 2],
    skull_r: [f64; 3],
    /// Snout, then the lower jaw below it.
    snout: [[f64; 3]; 3],
    snout_wide: f64,
    jaw: [[f64; 3]; 2],
    nose: [f64; 3],
    eye: [f64; 4],
    ear: [[f64; 4]; 3],
    floppy_ear: [[f64; 4]; 3],
    fore: [[f64; 4]; 5],
    hind: [[f64; 4]; 5],
    foot: Foot,
    /// Half width, half length and height of a paw or hoof.
    foot_r: [f64; 3],
    tail: [[f64; 3]; 5],
    mane: bool,
    floppy: bool,
    markings: Markings,
    color: [f32; 3],
    color2: [f32; 3],
    dark: [f32; 3],
    eyes: [f32; 3],
}

static DOG: Plan = Plan {
    height: 0.58,
    trunk: [
        [-0.50, 0.70, 0.150],
        [-0.34, 0.725, 0.232],
        [-0.05, 0.735, 0.212],
        [0.22, 0.765, 0.165],
        [0.42, 0.785, 0.170],
        [0.51, 0.770, 0.115],
    ],
    wide: 0.80,
    neck: [[-0.40, 0.80, 0.150], [-0.57, 1.00, 0.118], [-0.67, 1.13, 0.100]],
    neck_wide: 0.90,
    skull: [-0.745, 1.205],
    skull_r: [0.108, 0.130, 0.102],
    snout: [[-0.82, 1.175, 0.074], [-0.94, 1.145, 0.056], [-1.04, 1.135, 0.047]],
    snout_wide: 0.92,
    jaw: [[-0.80, 1.115, 0.052], [-1.00, 1.090, 0.030]],
    nose: [-1.078, 1.158, 0.026],
    eye: [0.060, -0.848, 1.232, 0.021],
    ear: [[0.072, -0.715, 1.260, 0.048], [0.086, -0.700, 1.350, 0.036], [0.092, -0.705, 1.440, 0.010]],
    floppy_ear: [[0.085, -0.725, 1.270, 0.030], [0.128, -0.740, 1.215, 0.050], [0.130, -0.760, 1.090, 0.030]],
    fore: [
        [0.115, -0.350, 0.68, 0.115],
        [0.130, -0.300, 0.50, 0.066],
        [0.132, -0.340, 0.29, 0.045],
        [0.132, -0.342, 0.17, 0.036],
        [0.132, -0.350, 0.07, 0.038],
    ],
    hind: [
        [0.100, 0.360, 0.68, 0.150],
        [0.125, 0.280, 0.49, 0.092],
        [0.128, 0.425, 0.27, 0.043],
        [0.128, 0.410, 0.16, 0.035],
        [0.128, 0.395, 0.07, 0.037],
    ],
    foot: Foot::Paw,
    foot_r: [0.054, 0.076, 0.050],
    tail: [[0.50, 0.82, 0.050], [0.64, 0.80, 0.044], [0.78, 0.84, 0.040], [0.88, 0.94, 0.030], [0.92, 1.05, 0.014]],
    mane: false,
    floppy: false,
    markings: Markings::Belly,
    color: [0.70, 0.48, 0.27],
    color2: [0.93, 0.85, 0.72],
    dark: [0.10, 0.08, 0.07],
    eyes: [0.28, 0.16, 0.08],
};

static CAT: Plan = Plan {
    height: 0.26,
    trunk: [
        [-0.62, 0.68, 0.140],
        [-0.44, 0.705, 0.215],
        [-0.08, 0.715, 0.200],
        [0.28, 0.740, 0.190],
        [0.52, 0.760, 0.200],
        [0.66, 0.745, 0.140],
    ],
    wide: 0.82,
    neck: [[-0.50, 0.80, 0.160], [-0.64, 0.95, 0.140], [-0.74, 1.05, 0.125]],
    neck_wide: 0.95,
    skull: [-0.83, 1.110],
    skull_r: [0.190, 0.175, 0.160],
    snout: [[-0.93, 1.070, 0.085], [-0.975, 1.055, 0.070], [-1.005, 1.050, 0.058]],
    snout_wide: 1.25,
    jaw: [[-0.90, 1.020, 0.060], [-0.985, 1.005, 0.036]],
    nose: [-1.058, 1.085, 0.018],
    eye: [0.088, -0.958, 1.150, 0.044],
    ear: [[0.105, -0.800, 1.200, 0.082], [0.128, -0.790, 1.300, 0.054], [0.146, -0.790, 1.400, 0.012]],
    floppy_ear: [[0.115, -0.820, 1.230, 0.060], [0.165, -0.880, 1.230, 0.056], [0.160, -0.940, 1.170, 0.020]],
    fore: [
        [0.105, -0.460, 0.66, 0.110],
        [0.118, -0.420, 0.46, 0.070],
        [0.118, -0.455, 0.26, 0.054],
        [0.118, -0.455, 0.16, 0.046],
        [0.118, -0.460, 0.07, 0.048],
    ],
    hind: [
        [0.100, 0.470, 0.64, 0.170],
        [0.128, 0.350, 0.43, 0.108],
        [0.128, 0.550, 0.24, 0.053],
        [0.128, 0.530, 0.15, 0.046],
        [0.128, 0.510, 0.07, 0.048],
    ],
    foot: Foot::Paw,
    foot_r: [0.066, 0.086, 0.056],
    tail: [[0.66, 0.80, 0.058], [0.90, 0.72, 0.052], [1.14, 0.74, 0.050], [1.32, 0.92, 0.046], [1.34, 1.12, 0.036]],
    mane: false,
    floppy: false,
    markings: Markings::Stripes,
    color: [0.62, 0.52, 0.42],
    color2: [0.30, 0.23, 0.18],
    dark: [0.72, 0.42, 0.40],
    eyes: [0.55, 0.68, 0.25],
};

static HORSE: Plan = Plan {
    height: 1.60,
    trunk: [
        [-0.47, 0.725, 0.130],
        [-0.32, 0.755, 0.215],
        [0.00, 0.745, 0.215],
        [0.26, 0.775, 0.198],
        [0.43, 0.795, 0.185],
        [0.53, 0.755, 0.120],
    ],
    wide: 0.76,
    neck: [[-0.35, 0.85, 0.205], [-0.55, 1.08, 0.150], [-0.68, 1.32, 0.105]],
    neck_wide: 0.52,
    skull: [-0.735, 1.375],
    skull_r: [0.074, 0.105, 0.098],
    snout: [[-0.78, 1.310, 0.088], [-0.88, 1.170, 0.066], [-0.965, 1.050, 0.058]],
    snout_wide: 0.80,
    jaw: [[-0.725, 1.270, 0.078], [-0.90, 1.075, 0.040]],
    nose: [-1.010, 1.060, 0.0],
    eye: [0.066, -0.808, 1.368, 0.020],
    ear: [[0.042, -0.690, 1.455, 0.026], [0.050, -0.695, 1.510, 0.024], [0.050, -0.705, 1.575, 0.007]],
    floppy_ear: [[0.050, -0.690, 1.455, 0.024], [0.110, -0.690, 1.440, 0.028], [0.165, -0.700, 1.390, 0.009]],
    fore: [
        [0.105, -0.330, 0.68, 0.110],
        [0.118, -0.300, 0.52, 0.066],
        [0.112, -0.325, 0.31, 0.045],
        [0.110, -0.322, 0.17, 0.028],
        [0.110, -0.335, 0.085, 0.034],
    ],
    hind: [
        [0.090, 0.355, 0.70, 0.165],
        [0.115, 0.300, 0.53, 0.105],
        [0.110, 0.465, 0.335, 0.048],
        [0.108, 0.450, 0.18, 0.031],
        [0.108, 0.430, 0.085, 0.036],
    ],
    foot: Foot::Hoof,
    foot_r: [0.050, 0.056, 0.060],
    tail: [[0.53, 0.86, 0.034], [0.62, 0.80, 0.050], [0.67, 0.62, 0.060], [0.67, 0.42, 0.052], [0.65, 0.26, 0.014]],
    mane: true,
    floppy: false,
    markings: Markings::Socks,
    color: [0.42, 0.22, 0.12],
    color2: [0.92, 0.89, 0.84],
    dark: [0.09, 0.06, 0.05],
    eyes: [0.10, 0.06, 0.04],
};

static BEAR: Plan = Plan {
    height: 1.05,
    trunk: [
        [-0.54, 0.62, 0.200],
        [-0.37, 0.690, 0.300],
        [0.00, 0.665, 0.305],
        [0.32, 0.670, 0.300],
        [0.50, 0.640, 0.260],
        [0.62, 0.600, 0.160],
    ],
    wide: 0.86,
    neck: [[-0.46, 0.74, 0.240], [-0.62, 0.82, 0.205], [-0.74, 0.88, 0.175]],
    neck_wide: 0.95,
    skull: [-0.84, 0.930],
    skull_r: [0.180, 0.175, 0.160],
    snout: [[-0.94, 0.890, 0.105], [-1.05, 0.865, 0.082], [-1.13, 0.855, 0.066]],
    snout_wide: 0.95,
    jaw: [[-0.92, 0.815, 0.080], [-1.08, 0.795, 0.044]],
    nose: [-1.186, 0.885, 0.036],
    eye: [0.078, -0.978, 0.980, 0.018],
    ear: [[0.118, -0.810, 1.050, 0.052], [0.128, -0.810, 1.080, 0.056], [0.132, -0.812, 1.100, 0.050]],
    floppy_ear: [[0.118, -0.810, 1.050, 0.052], [0.150, -0.830, 1.060, 0.056], [0.170, -0.850, 1.030, 0.046]],
    fore: [
        [0.170, -0.370, 0.62, 0.180],
        [0.195, -0.350, 0.42, 0.125],
        [0.200, -0.375, 0.24, 0.100],
        [0.200, -0.380, 0.15, 0.090],
        [0.200, -0.390, 0.08, 0.088],
    ],
    hind: [
        [0.150, 0.400, 0.58, 0.225],
        [0.190, 0.340, 0.38, 0.160],
        [0.195, 0.440, 0.21, 0.098],
        [0.195, 0.430, 0.14, 0.088],
        [0.195, 0.410, 0.08, 0.086],
    ],
    foot: Foot::Paw,
    foot_r: [0.104, 0.130, 0.078],
    tail: [[0.62, 0.70, 0.060], [0.655, 0.695, 0.060], [0.69, 0.685, 0.056], [0.715, 0.675, 0.048], [0.735, 0.665, 0.036]],
    mane: false,
    floppy: false,
    markings: Markings::Belly,
    color: [0.33, 0.21, 0.13],
    color2: [0.62, 0.47, 0.33],
    dark: [0.06, 0.05, 0.05],
    eyes: [0.12, 0.07, 0.04],
};

impl Quadruped {
    /// The usual animal of a species.
    ///
    /// # Errors
    /// Names the accepted species when `name` is not one.
    pub fn species(name: &str) -> Result<Self, String> {
        let plan = match name {
            "dog" => &DOG,
            "cat" => &CAT,
            "horse" => &HORSE,
            "bear" => &BEAR,
            _ => return Err(format!("unknown species '{name}' (use {})", SPECIES.join(", "))),
        };
        Ok(Self {
            plan,
            height: plan.height,
            build: 0.5,
            body: 1.0,
            leg: 1.0,
            neck: 1.0,
            head: 1.0,
            snout: 1.0,
            ear: 1.0,
            tail: 1.0,
            floppy: plan.floppy,
            pose: Pose::Stand,
            markings: plan.markings,
            color: plan.color,
            color2: plan.color2,
            dark: plan.dark,
            eyes: plan.eyes,
        })
    }

    /// Lay the animal out as clay, standing on `z = 0` and facing `-Y`.
    ///
    /// # Errors
    /// Names the first measure that is out of range.
    pub fn build(&self) -> Result<Figure, String> {
        if !self.height.is_finite() || self.height <= 0.0 {
            return Err(format!("height must be a positive number (got {})", self.height));
        }
        within("build", self.build, 0.0, 1.0)?;
        for (what, value) in [
            ("body", self.body),
            ("leg", self.leg),
            ("neck", self.neck),
            ("head", self.head),
            ("snout", self.snout),
            ("ear", self.ear),
            ("tail", self.tail),
        ] {
            within(what, value, 0.4, 2.5)?;
        }
        if self.pose == Pose::Sit && self.plan.foot == Foot::Hoof {
            return Err("a hoofed animal cannot sit (use stand, walk or run)".into());
        }
        Beast::new(self).build()
    }
}

struct Beast<'a> {
    q: &'a Quadruped,
    p: &'static Plan,
    sk: Sketch,
    /// Factor on every girth.
    girth: f64,
    /// Raise of everything above the elbows when the legs are longer.
    lift: f64,
    /// Turn of the front half about the hips when sitting, and the point it turns about.
    sit: Option<(Rot, Vec3)>,
    anchors: Vec<(&'static str, Vec3)>,
}

/// Height below which a leg stretches with `leg`; above it the body only moves up.
const LEG_TOP: f64 = 0.50;

impl<'a> Beast<'a> {
    fn new(q: &'a Quadruped) -> Self {
        let rump = q.plan.trunk[4];
        let sit = (q.pose == Pose::Sit).then(|| (turn(-40.0, 0.0, 0.0), Vec3::new(0.0, rump[0] * q.body, rump[1])));
        Self {
            q,
            p: q.plan,
            sk: Sketch::default(),
            girth: 1.0 + 0.36 * (q.build - 0.5) * 2.0_f64.powf(q.build),
            lift: LEG_TOP * (q.leg - 1.0),
            sit,
            anchors: Vec::new(),
        }
    }

    fn build(mut self) -> Result<Figure, String> {
        self.trunk();
        self.legs();
        self.neck_and_head();
        self.markings();
        let floor = !matches!(self.q.pose, Pose::Run);
        let mut fig = Figure { clay: self.sk.finish()?, anchors: self.anchors };
        // The withers end up at the height asked for whatever the legs are.
        let k = self.q.height / (1.0 + self.lift);
        fig.clay = fig.clay.into_iter().map(|c| c.scaled(k)).collect();
        for a in &mut fig.anchors {
            a.1 = a.1 * k;
        }
        fig = fig.grounded();
        if floor {
            // Flat soles, so the animal stands by itself. Feet are laid out a little too low.
            let h = self.q.height;
            fig = fig.placed(&Rot::IDENTITY, Vec3::Z * (-0.012 * h));
            let mut cut = Sketch::default();
            cut.add(block(Vec3::Z * -h, [8.0 * h * self.q.body, 8.0 * h * self.q.body, 2.0 * h], 0.0).k(0.0).carve());
            fig.clay.extend(cut.finish()?);
        }
        Ok(fig)
    }

    /// Point of the body: behind the shoulders it stretches with `body`.
    fn at(&self, x: f64, y: f64, z: f64) -> Vec3 {
        Vec3::new(x, y * self.q.body, z + self.lift)
    }

    /// The same point after sitting down.
    fn seated(&self, p: Vec3) -> Vec3 {
        match &self.sit {
            // The rump goes down to the floor.
            Some((rot, pivot)) => {
                let up = Vec3::Z * self.lift;
                rot.apply(p - *pivot - up) + *pivot - Vec3::Z * (pivot.z - self.p.trunk[4][2] * self.girth * 0.95)
            }
            None => p,
        }
    }

    fn trunk(&mut self) {
        let g = self.girth;
        let line: Vec<_> = self.p.trunk.iter().map(|&[y, z, r]| (self.seated(self.at(0.0, y, z)), r * g)).collect();
        let wide = self.p.wide * (0.85 + 0.3 * self.q.build);
        self.sk.add(flat_limb(&line, [wide, 1.0, 1.0], &Rot::IDENTITY).k(0.05).tag("body"));
        // Tail.
        let root = self.p.tail[0];
        let wag: Vec<_> = self
            .p
            .tail
            .iter()
            .map(|&[y, z, r]| {
                let off = Vec3::new(0.0, y - root[0], z - root[1]) * self.q.tail;
                let base = self.seated(self.at(0.0, root[0], root[1]));
                if self.sit.is_none() {
                    return (base + off, r);
                }
                // A sitting animal lays its tail on the floor behind it.
                let far = off.y.hypot(off.z);
                (Vec3::new(0.0, base.y + far, (base.z - far * 1.6).max(r * 0.9)), r)
            })
            .collect();
        let tail = limb(&wag).ks(0.05, 0.01).tag("tail");
        self.sk.add(if self.p.mane { tail.color(self.q.dark) } else { tail });
        if let Some(t) = wag.last() {
            self.anchors.push(("tail_tip", t.0));
        }
        self.anchors.push(("back", self.seated(self.at(0.0, 0.0, self.p.trunk[2][1] + self.p.trunk[2][2] * g))));
        self.anchors.push(("chest", self.seated(self.at(0.0, self.p.trunk[0][0] - self.p.trunk[0][2], self.p.trunk[0][1]))));
    }

    fn legs(&mut self) {
        // Swing of the left and right leg in degrees, forward positive.
        let (fore, hind) = match self.q.pose {
            Pose::Stand | Pose::Sit => ([0.0; 2], [0.0; 2]),
            Pose::Walk => ([20.0, -16.0], [-18.0, 16.0]),
            Pose::Run => ([52.0, 36.0], [-46.0, -30.0]),
        };
        let from = self.sk.len();
        let twins = fore[0] == fore[1] && hind[0] == hind[1];
        for side in 0..if twins { 1 } else { 2 } {
            let sign = if side == 0 { 1.0 } else { -1.0 };
            let front = self.leg_line(&self.p.fore, sign, fore[side], true);
            self.leg(&front, sign, fore[side], "foot_fl", side == 0, twins);
            let back = self.leg_line(&self.p.hind, sign, hind[side], false);
            self.leg(&back, sign, hind[side], "foot_bl", side == 0, twins);
        }
        if !twins {
            self.sk.pair_up(from);
        }
    }

    /// Control points of a leg from the body down, swung about its top.
    fn leg_line(&self, plan: &[[f64; 4]; 5], sign: f64, swing: f64, front: bool) -> Vec<(Vec3, f64)> {
        let g = self.girth.sqrt();
        if self.sit.is_some() {
            return self.sitting_leg(plan, sign, front, g);
        }
        let top = self.at(plan[0][0] * sign, plan[0][1], plan[0][2]);
        let rot = turn(-swing, 0.0, 0.0);
        // A swung leg reaches the floor only if it is a little longer.
        let reach = 1.0 / swing.to_radians().cos().max(0.75);
        plan.iter()
            .map(|&[x, y, z, r]| {
                let z = if z < LEG_TOP { z * self.q.leg } else { z + self.lift };
                let p = Vec3::new(x * sign, plan[0][1] * self.q.body + (y - plan[0][1]), z);
                (top + rot.apply(p - top) * reach, r * g)
            })
            .collect()
    }

    /// Straight front legs under the raised chest, or hind legs folded beside the belly.
    fn sitting_leg(&self, plan: &[[f64; 4]; 5], sign: f64, front: bool, g: f64) -> Vec<(Vec3, f64)> {
        let top = self.seated(self.at(plan[0][0] * sign, plan[0][1], plan[0][2]));
        let foot_z = plan[4][2];
        if front {
            return plan
                .iter()
                .map(|&[x, _, z, r]| {
                    let f = (plan[0][2] - z) / (plan[0][2] - foot_z);
                    (Vec3::new(x * sign, top.y - 0.03 * f, top.z + (foot_z - top.z) * f), r * g)
                })
                .collect();
        }
        let leg = self.q.leg;
        let x = plan[1][0] * sign;
        let r = |i: usize| plan[i][3] * g;
        vec![
            (Vec3::new(top.x, top.y + 0.02, top.z.max(r(0) * 0.9)), r(0)),
            (Vec3::new(x * 1.40, top.y - 0.25 * leg, 0.29 * leg), r(1)),
            (Vec3::new(x * 1.45, top.y + 0.06, 0.075), r(2)),
            (Vec3::new(x * 1.45, top.y - 0.10 * leg, foot_z), r(3)),
            (Vec3::new(x * 1.45, top.y - 0.24 * leg, foot_z), r(4)),
        ]
    }

    fn leg(&mut self, line: &[(Vec3, f64)], sign: f64, swing: f64, name: &'static str, anchor: bool, twins: bool) {
        let done = |s: Shape| if twins { s.paired() } else { s.one_sided() };
        // A folded leg is three straight pieces: one curve would double back on itself.
        if self.sit.is_some() && line[1].0.y < line[2].0.y - 0.1 {
            self.sk.add(done(limb(&line[..2]).ks(0.05, 0.03).tag("legs")));
            self.sk.add(done(limb(&line[1..3]).k(0.02).tag("legs")));
            self.sk.add(done(limb(&line[2..]).k(0.02).tag("legs")));
        } else {
            self.sk.add(done(limb(line).ks(0.05, 0.012).tag("legs")));
        }
        let [w, l, h] = self.p.foot_r;
        let (ankle, _) = line[4];
        // Feet stay level on the floor and trail when the leg is thrown back.
        let pitch = if self.q.pose == Pose::Run { -swing * 0.8 } else { 0.0 };
        let rot = turn(pitch, 0.0, 0.0);
        let at = |x: f64, y: f64, z: f64| ankle + rot.apply(Vec3::new(x * sign, y, z));
        let drop = 0.07 * if self.p.foot == Foot::Hoof { 1.2 } else { 1.0 };
        match self.p.foot {
            Foot::Paw => {
                let z = h * 0.80 - drop;
                self.sk.add(done(
                    turned_blob(at(0.0, -l * 0.35, z), [w * 0.92, l, h], [pitch, 0.0, 0.0]).k(0.03).tag("feet"),
                ));
                for (i, x) in [-0.62, -0.22, 0.22, 0.62].into_iter().enumerate() {
                    let out = if i == 0 || i == 3 { 0.86 } else { 1.10 };
                    let toe = [w * 0.27, w * 0.40, h * 0.62];
                    self.sk.add(done(turned_blob(at(w * x, -l * out, z - h * 0.16), toe, [pitch, 0.0, 0.0]).k(0.006).tag("feet")));
                }
            }
            Foot::Hoof => {
                let line = [(at(0.0, -0.012, -0.030), w * 0.74), (at(0.0, -0.034, h * 0.25 - drop), w)];
                self.sk.add(done(limb(&line).k(0.004).color(self.q.dark).tag("feet")));
            }
        }
        if anchor {
            self.anchors.push((name, at(0.0, -l * 0.5, 0.0)));
        }
    }

    fn neck_and_head(&mut self) {
        let p = self.p;
        let g = self.girth.sqrt();
        let base = self.seated(self.at(0.0, p.neck[0][0], p.neck[0][1]));
        // Sitting lifts the chest; the neck gives most of it back so the animal looks ahead.
        let ease = if self.sit.is_some() { turn(-14.0, 0.0, 0.0) } else { Rot::IDENTITY };
        let along = |[y, z, _]: [f64; 3]| {
            base + ease.apply(Vec3::new(0.0, y - p.neck[0][0], z - p.neck[0][1]) * self.q.neck)
        };
        let line: Vec<_> = p.neck.iter().map(|&n| (along(n), n[2] * g)).collect();
        self.sk.add(flat_limb(&line, [p.neck_wide, 1.0, 1.0], &Rot::IDENTITY).ks(0.15, 0.05).tag("body"));
        // Head pieces keep their places around the end of the neck.
        let end = p.neck[2];
        let tip = line[2].0;
        let hd = self.q.head;
        let place = |x: f64, y: f64, z: f64| tip + Vec3::new(x, y - end[0], z - end[1]) * hd;
        let front = p.snout[0];
        // A longer snout grows away from the face.
        let far = |y: f64, z: f64| {
            let k = self.q.snout;
            (front[0] + (y - front[0]) * k, front[1] + (z - front[1]) * k)
        };
        let skull = p.skull_r.map(|r| r * hd);
        self.sk.add(blob(place(0.0, p.skull[0], p.skull[1]), skull).k(0.05 * hd).tag("head"));
        let muzzle: Vec<_> = p
            .snout
            .iter()
            .map(|&[y, z, r]| {
                let (y, z) = far(y, z);
                (place(0.0, y, z), r * hd)
            })
            .collect();
        self.sk.add(flat_limb(&muzzle, [p.snout_wide, 1.0, 1.0], &Rot::IDENTITY).k(0.045 * hd).tag("head"));
        let jaw: Vec<_> = p
            .jaw
            .iter()
            .map(|&[y, z, r]| {
                let (y, z) = far(y, z);
                (place(0.0, y, z), r * hd)
            })
            .collect();
        self.sk.add(flat_limb(&jaw, [p.snout_wide, 1.0, 1.0], &Rot::IDENTITY).k(0.022 * hd).tag("head"));
        // Mouth line: a thin sheet between muzzle and jaw, wide enough to reach the surface.
        let seam = |f: f64| {
            let (a, b) = (muzzle[2].0.lerp(jaw[1].0, 0.62), muzzle[0].0.lerp(jaw[0].0, 0.62));
            a.lerp(b, f)
        };
        let r = muzzle[2].1 * p.snout_wide;
        let shade = self.q.color.map(|c| c * 0.35);
        let lip = [(seam(0.0), r * 1.6), (seam(0.30), r * 1.7), (seam(0.62), r * 1.5)];
        // The sheet lies along the snout, which points almost straight down on a horse.
        let back = lip[2].0 - lip[0].0;
        let tilt = turn(back.z.atan2(back.y).to_degrees(), 0.0, 0.0);
        self.sk.add(flat_limb(&lip, [1.0, 1.0, 0.0035 * hd / r], &tilt).dye(shade).grow(-0.003 * hd).on(&["head"]));
        // The nose keeps its place on the end of the snout, however long that is.
        let end_of = p.snout[2];
        let (ny, nz) = far(end_of[0], end_of[1]);
        let (ny, nz) = (ny + p.nose[0] - end_of[0], nz + p.nose[1] - end_of[1]);
        if p.nose[2] > 0.0 {
            let n = p.nose[2] * hd;
            self.sk.add(blob(place(0.0, ny, nz), [n * 1.15, n * 0.80, n * 0.85]).k(0.006 * hd).color(self.q.dark).tag("nose"));
        } else {
            // Nostrils on the sides of a soft muzzle.
            let at = place(0.030, ny + 0.012, nz + 0.012);
            self.sk.add(turned_blob(at, [0.012 * hd, 0.015 * hd, 0.020 * hd], [20.0, 0.0, 0.0]).dye(shade).grow(-0.004 * hd).on(&["head"]).paired());
        }
        let [ex, ey, ez, er] = p.eye;
        eye(&mut self.sk, place(ex, ey, ez), er * hd, v([0.55, -0.80, 0.12]), self.q.eyes, p.nose == CAT.nose);
        self.ears(&place);
        if p.mane {
            self.mane(&line, &place);
        }
        self.anchors.push(("head", place(0.0, p.skull[0], p.skull[1])));
        self.anchors.push(("nose", place(0.0, ny, nz)));
        self.anchors.push(("crown", place(0.0, p.skull[0], p.skull[1] + p.skull_r[2])));
    }

    fn ears(&mut self, place: &impl Fn(f64, f64, f64) -> Vec3) {
        let hd = self.q.head;
        let table = if self.q.floppy { &self.p.floppy_ear } else { &self.p.ear };
        let root = table[0];
        let line: Vec<_> = table
            .iter()
            .map(|&[x, y, z, r]| {
                let k = self.q.ear;
                let p = place(root[0] + (x - root[0]) * k, root[1] + (y - root[1]) * k, root[2] + (z - root[2]) * k);
                (p, r * hd * k.sqrt())
            })
            .collect();
        // Upright ears are cups open to the front; hanging ones are flaps against the cheek.
        let (flat, rot) = if self.q.floppy { ([0.36, 1.0, 1.0], turn(0.0, 0.0, -12.0)) } else { ([1.0, 0.42, 1.0], turn(0.0, 0.0, 18.0)) };
        self.sk.add(flat_limb(&line, flat, &rot).ks(0.022 * hd, 0.004 * hd).tag("ears").paired());
        if !self.q.floppy {
            let front = rot.apply(Vec3::Y * -1.0);
            let inner: Vec<_> = line.iter().map(|&(p, r)| (p + front * (r * 0.42), r * 0.62)).collect();
            let pink = [0, 1, 2].map(|i| self.q.color2[i] * 0.55 + [0.80, 0.55, 0.50][i] * 0.35);
            self.sk.add(flat_limb(&inner, [1.0, 0.45, 1.0], &rot).dye(pink).grow(-0.007 * hd).on(&["ears"]).paired());
        }
    }

    fn mane(&mut self, neck: &[(Vec3, f64)], place: &impl Fn(f64, f64, f64) -> Vec3) {
        let hd = self.q.head;
        let crest = |i: usize, lift: f64| {
            let (p, r) = neck[i];
            // Up and back from the middle of the neck to its top line.
            p + Vec3::new(0.0, 0.68, 0.73) * (r * lift)
        };
        let line = [
            (place(0.0, -0.705, 1.475), 0.038 * hd),
            (crest(2, 0.95), 0.056 * hd),
            (crest(1, 0.92), 0.066),
            (crest(0, 0.80), 0.060),
        ];
        self.sk.add(flat_limb(&line, [0.42, 1.0, 1.0], &Rot::IDENTITY).ks(0.012, 0.012).color(self.q.dark).tag("mane"));
        let lock = [
            (place(0.0, -0.715, 1.480), 0.030 * hd),
            (place(0.0, -0.800, 1.465), 0.028 * hd),
            (place(0.0, -0.850, 1.390), 0.010 * hd),
        ];
        self.sk.add(limb(&lock).k(0.010).color(self.q.dark).tag("mane"));
    }

    fn markings(&mut self) {
        let (p, g) = (self.p, self.girth);
        let light = self.q.color2;
        let fur = ["body", "legs", "head", "feet"];
        match self.q.markings {
            Markings::Plain => {}
            Markings::Belly => {
                let under: Vec<_> = p.trunk[..5]
                    .iter()
                    .enumerate()
                    .map(|(i, &[y, z, r])| {
                        let low = if i == 0 { 0.55 } else { 0.95 };
                        (self.seated(self.at(0.0, y - if i == 0 { 0.08 } else { 0.0 }, z - r * g * low)), r * g * 0.62)
                    })
                    .collect();
                self.sk.add(limb(&under).dye(light).soft(0.07).on(&["body", "legs"]));
                self.muzzle_patch(light);
            }
            Markings::Socks => {
                let sock = |line: &[[f64; 4]; 5], x: f64| {
                    [
                        (Vec3::new(x, line[3][1] * 1.0, line[3][2] * self.q.leg + 0.02), 0.075),
                        (Vec3::new(x, line[4][1], 0.0), 0.085),
                    ]
                };
                if self.q.pose == Pose::Stand {
                    self.sk.add(limb(&sock(&p.fore, p.fore[4][0])).dye(light).soft(0.012).on(&["legs"]).paired());
                    self.sk.add(limb(&sock(&p.hind, p.hind[4][0])).dye(light).soft(0.012).on(&["legs"]).paired());
                }
                self.blaze(light);
            }
            Markings::Stripes => {
                let c = light;
                for i in 0..9 {
                    let t = f64::from(i) / 8.0;
                    let y = p.trunk[0][0] + 0.06 + (p.trunk[5][0] - p.trunk[0][0] - 0.08) * t;
                    // Each stripe wraps the back and fades out down the sides.
                    let top = self.back_line(y);
                    let half = 0.20 * g;
                    let lean = 0.03 * (f64::from(i) * 2.1).sin();
                    let rib = [
                        (self.seated(self.at(-half, y + 0.05 + lean, top - 0.26 * g)), 0.006),
                        (self.seated(self.at(-half * 0.75, y + 0.02, top - 0.06 * g)), 0.017),
                        (self.seated(self.at(0.0, y, top + 0.01)), 0.022),
                        (self.seated(self.at(half * 0.75, y + 0.02, top - 0.06 * g)), 0.017),
                        (self.seated(self.at(half, y + 0.05 + lean, top - 0.26 * g)), 0.006),
                    ];
                    self.sk.add(limb(&rib).dye(c).soft(0.016).on(&["body", "legs"]));
                }
                for i in 0..5 {
                    let f = 0.22 + 0.17 * f64::from(i);
                    let root = p.tail[0];
                    let seg = (f * 4.0).floor().min(3.0) as usize;
                    let u = f * 4.0 - seg as f64;
                    let mid = |k: usize| p.tail[seg][k] + (p.tail[seg + 1][k] - p.tail[seg][k]) * u;
                    let at = self.seated(self.at(0.0, root[0], root[1]))
                        + Vec3::new(0.0, mid(0) - root[0], mid(1) - root[1]) * self.q.tail;
                    if self.sit.is_none() {
                        self.sk.add(blob(at, [0.08, 0.026, 0.08]).dye(c).soft(0.012).on(&["tail"]));
                    }
                }
                self.brow_stripes(c);
            }
            Markings::Patches => {
                for (x, y, z, r) in [
                    (0.16, -0.20, 0.86, 0.17),
                    (-0.17, 0.08, 0.80, 0.19),
                    (0.12, 0.40, 0.84, 0.16),
                    (-0.13, -0.44, 0.78, 0.13),
                    (0.17, 0.12, 0.60, 0.10),
                ] {
                    let c = self.seated(self.at(x * g, y, z));
                    self.sk.add(blob(c, [r, r * 1.15, r * 0.9]).dye(light).soft(0.02).on(&fur));
                }
            }
        }
    }

    /// Height of the back at `y`, along the middle of the trunk.
    fn back_line(&self, y: f64) -> f64 {
        let t = &self.p.trunk;
        let i = t.windows(2).position(|w| y <= w[1][0]).unwrap_or(t.len() - 2);
        let f = ((y - t[i][0]) / (t[i + 1][0] - t[i][0])).clamp(0.0, 1.0);
        let mix = |k: usize| t[i][k] + (t[i + 1][k] - t[i][k]) * f;
        mix(1) + mix(2) * self.girth
    }

    fn head_point(&self, name: &str) -> Vec3 {
        self.anchors.iter().find(|a| a.0 == name).map_or(Vec3::ZERO, |a| a.1)
    }

    fn muzzle_patch(&mut self, light: [f32; 3]) {
        let hd = self.q.head;
        let nose = self.head_point("nose");
        let r = self.p.snout[1][2] * hd;
        let k = self.q.snout;
        let line = [(nose + Vec3::new(0.0, 0.0, -0.05 * hd), r * 1.05), (nose + Vec3::new(0.0, 0.17 * hd * k, -0.05 * hd), r * 1.1)];
        self.sk.add(limb(&line).dye(light).soft(0.03 * hd).on(&["head"]));
    }

    fn blaze(&mut self, light: [f32; 3]) {
        let hd = self.q.head;
        let (nose, crown) = (self.head_point("nose"), self.head_point("crown"));
        let front = Vec3::new(0.0, -0.055, 0.045) * hd;
        let line = [(crown + front + Vec3::Z * -0.03 * hd, 0.012 * hd), (crown.lerp(nose, 0.45) + front, 0.026 * hd), (nose + Vec3::new(0.0, 0.0, 0.055) * hd, 0.022 * hd)];
        self.sk.add(limb(&line).dye(light).soft(0.010 * hd).on(&["head"]));
    }

    fn brow_stripes(&mut self, c: [f32; 3]) {
        let hd = self.q.head;
        let crown = self.head_point("crown");
        let [_, ry, _] = self.p.skull_r;
        for x in [0.0, 0.045] {
            let line = [
                (crown + Vec3::new(x * 0.7, -ry * 0.72, -0.035) * 1.0 * hd, 0.006 * hd),
                (crown + Vec3::new(x, -ry * 0.25, 0.0) * hd, 0.014 * hd),
                (crown + Vec3::new(x * 1.2, ry * 0.40, -0.01) * hd, 0.012 * hd),
            ];
            self.sk.add(limb(&line).dye(c).soft(0.010 * hd).on(&["head", "body"]).paired());
        }
    }
}
