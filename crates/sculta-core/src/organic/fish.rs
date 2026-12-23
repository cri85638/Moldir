//! Fish: a streamlined body with fins, facing `-Y` and resting on `z = 0`.
//!
//! Tables are for a fish one unit long, as `[y, z, radius]` along the middle, nose at `y = -0.5`.

use super::field::Rot;
use super::rig::{eye, flat_limb, limb, turn, v, within, Figure, Sketch};
use crate::math::Vec3;

pub const SPECIES: &[&str] = &["trout", "tropical", "shark"];

#[derive(Debug, Clone)]
pub struct Fish {
    plan: &'static Plan,
    /// Length from the nose to the end of the tail.
    pub length: f64,
    /// 0 thin, 0.5 as usual for the species, 1 heavy.
    pub build: f64,
    /// Factors on the size of the fins and of the tail.
    pub fins: f64,
    pub tail: f64,
    /// Sideways swing of the tail, in degrees.
    pub bend: f64,
    pub color: [f32; 3],
    /// Belly, or the bands of a tropical fish.
    pub color2: [f32; 3],
    pub fin_color: [f32; 3],
    pub eyes: [f32; 3],
}

#[derive(Debug)]
struct Plan {
    length: f64,
    body: [[f64; 3]; 7],
    wide: f64,
    /// Upper and lower lobe of the tail: end point and width.
    tail: [[f64; 3]; 2],
    /// Fins along the middle: root start, root end, tip (`y, z` each) and thickness.
    fins: &'static [[f64; 6]],
    /// Side fins: root, tip, width.
    side: [[f64; 3]; 2],
    side_w: f64,
    eye: [f64; 4],
    bands: bool,
    gills: usize,
    color: [f32; 3],
    color2: [f32; 3],
    fin_color: [f32; 3],
    eyes: [f32; 3],
}

static TROUT: Plan = Plan {
    length: 0.45,
    body: [
        [-0.475, -0.005, 0.022],
        [-0.40, 0.004, 0.066],
        [-0.24, 0.008, 0.108],
        [-0.02, 0.006, 0.120],
        [0.18, 0.002, 0.088],
        [0.31, 0.000, 0.050],
        [0.38, 0.000, 0.042],
    ],
    wide: 0.58,
    tail: [[0.500, 0.115, 0.048], [0.500, -0.115, 0.048]],
    fins: &[
        [-0.08, 0.110, 0.08, 0.095, 0.11, 0.200],
        [0.24, 0.060, 0.28, 0.052, 0.31, 0.085],
        [0.15, -0.080, 0.24, -0.060, 0.26, -0.140],
        [-0.02, -0.110, 0.04, -0.105, 0.08, -0.165],
    ],
    side: [[0.050, -0.255, -0.060], [0.105, -0.130, -0.095]],
    side_w: 0.026,
    eye: [0.036, -0.405, 0.026, 0.016],
    bands: false,
    gills: 1,
    color: [0.42, 0.46, 0.36],
    color2: [0.90, 0.86, 0.78],
    fin_color: [0.58, 0.44, 0.32],
    eyes: [0.80, 0.68, 0.30],
};

static TROPICAL: Plan = Plan {
    length: 0.11,
    body: [
        [-0.470, -0.010, 0.030],
        [-0.40, 0.004, 0.090],
        [-0.24, 0.012, 0.175],
        [-0.04, 0.012, 0.205],
        [0.14, 0.006, 0.145],
        [0.24, 0.000, 0.072],
        [0.30, 0.000, 0.058],
    ],
    wide: 0.42,
    tail: [[0.480, 0.110, 0.070], [0.480, -0.110, 0.070]],
    fins: &[
        [-0.20, 0.170, 0.02, 0.185, 0.10, 0.310],
        [0.02, 0.180, 0.15, 0.120, 0.24, 0.255],
        [0.00, -0.170, 0.15, -0.115, 0.22, -0.250],
        [-0.18, -0.150, -0.10, -0.175, -0.04, -0.290],
    ],
    side: [[0.070, -0.190, -0.035], [0.170, -0.060, -0.065]],
    side_w: 0.046,
    eye: [0.046, -0.372, 0.048, 0.027],
    bands: true,
    gills: 1,
    color: [0.95, 0.45, 0.10],
    color2: [0.97, 0.96, 0.94],
    fin_color: [0.96, 0.52, 0.14],
    eyes: [0.95, 0.60, 0.15],
};

static SHARK: Plan = Plan {
    length: 3.2,
    body: [
        [-0.480, 0.012, 0.020],
        [-0.41, 0.008, 0.052],
        [-0.26, 0.004, 0.084],
        [-0.06, 0.002, 0.096],
        [0.14, 0.006, 0.070],
        [0.29, 0.012, 0.036],
        [0.36, 0.016, 0.026],
    ],
    wide: 0.92,
    tail: [[0.500, 0.190, 0.034], [0.445, -0.085, 0.028]],
    fins: &[
        [-0.09, 0.090, 0.03, 0.082, 0.07, 0.215],
        [0.25, 0.045, 0.29, 0.040, 0.315, 0.070],
        [0.22, -0.035, 0.26, -0.026, 0.285, -0.062],
    ],
    side: [[0.070, -0.165, -0.040], [0.265, 0.000, -0.105]],
    side_w: 0.040,
    eye: [0.045, -0.385, 0.024, 0.0085],
    bands: false,
    gills: 5,
    color: [0.36, 0.42, 0.48],
    color2: [0.92, 0.93, 0.93],
    fin_color: [0.34, 0.40, 0.46],
    eyes: [0.05, 0.05, 0.06],
};

impl Fish {
    /// The usual fish of a species.
    ///
    /// # Errors
    /// Names the accepted species when `name` is not one.
    pub fn species(name: &str) -> Result<Self, String> {
        let plan = match name {
            "trout" => &TROUT,
            "tropical" => &TROPICAL,
            "shark" => &SHARK,
            _ => return Err(format!("unknown species '{name}' (use {})", SPECIES.join(", "))),
        };
        Ok(Self {
            plan,
            length: plan.length,
            build: 0.5,
            fins: 1.0,
            tail: 1.0,
            bend: 0.0,
            color: plan.color,
            color2: plan.color2,
            fin_color: plan.fin_color,
            eyes: plan.eyes,
        })
    }

    /// Lay the fish out as clay, resting on `z = 0` and facing `-Y`.
    ///
    /// # Errors
    /// Names the first measure that is out of range.
    pub fn build(&self) -> Result<Figure, String> {
        if !self.length.is_finite() || self.length <= 0.0 {
            return Err(format!("length must be a positive number (got {})", self.length));
        }
        within("build", self.build, 0.0, 1.0)?;
        within("fins", self.fins, 0.3, 2.5)?;
        within("tail", self.tail, 0.3, 2.5)?;
        within("bend", self.bend, -50.0, 50.0)?;
        let p = self.plan;
        let g = 0.78 + 0.44 * self.build;
        let mut sk = Sketch::default();
        // The body curves more and more towards the tail.
        let sway = |y: f64| {
            let f = ((y + 0.15) / 0.6).max(0.0);
            Vec3::X * (self.bend.to_radians().tan() * 0.32 * f * f)
        };
        let at = |x: f64, y: f64, z: f64| Vec3::new(x, y, z) + sway(y);
        // Paired pieces would mirror the curve as well, so a bent fish lists both sides itself.
        let straight = self.bend == 0.0;

        let body: Vec<_> = p.body.iter().map(|&[y, z, r]| (at(0.0, y, z), r * g)).collect();
        sk.add(flat_limb(&body, [p.wide, 1.0, 1.0], &Rot::IDENTITY).k(0.02).tag("body"));

        // Thin fins, all of them leaves of clay standing in the middle plane.
        let thin = 0.17;
        let root = p.body[6];
        for &[y, z, w] in &p.tail {
            let k = self.tail;
            let far = |f: f64, lift: f64| at(0.0, root[0] + (y - root[0]) * k * f, root[1] + (z - root[1]) * k * f * lift);
            let lobe = [(at(0.0, root[0] - 0.05, root[1]), root[2] * 0.85), (far(0.55, 0.80), w * k), (far(1.0, 1.0), w * 0.35 * k)];
            sk.add(flat_limb(&lobe, [thin, 1.0, 1.0], &Rot::IDENTITY).ks(0.02, 0.004).color(self.fin_color).tag("fins"));
        }
        for &[y0, z0, y1, z1, y2, z2] in p.fins {
            let mid = (z0 + z1) * 0.5;
            let tip = at(0.0, y1 + (y2 - y1) * self.fins, mid + (z2 - mid) * self.fins);
            let wide = (y1 - y0) * 0.5;
            // Blades from both ends of the root meet at the tip and close the leaf between them.
            for (f, r) in [(0.0, 0.40), (0.5, 0.55), (1.0, 0.45)] {
                let foot = at(0.0, y0 + (y1 - y0) * f, (z0 + (z1 - z0) * f) * 0.86);
                let blade = [(foot, wide * r + 0.006), (foot.lerp(tip, 0.55), wide * 0.42 + 0.004), (tip, 0.010)];
                sk.add(flat_limb(&blade, [thin * 0.045 / (wide * 0.5 + 0.01).max(0.03), 1.0, 1.0], &Rot::IDENTITY).ks(0.012, 0.012).color(self.fin_color).tag("fins"));
            }
        }
        for side in if straight { &[1.0][..] } else { &[1.0, -1.0][..] } {
            let [a, b] = p.side;
            let foot = Vec3::new(a[0] * side * g * 0.8, a[1], a[2]);
            let tip = foot + (Vec3::new(b[0] * side, b[1], b[2]) - Vec3::new(a[0] * side, a[1], a[2])) * self.fins;
            let line = [(foot, p.side_w * 0.8), (foot.lerp(tip, 0.45), p.side_w), (tip, p.side_w * 0.35)];
            let drop = (b[2] - a[2]).atan2(b[0] - a[0]).to_degrees();
            let s = flat_limb(&line, [1.0, 1.0, 0.18], &turn(0.0, -drop * side, 0.0)).ks(0.012, 0.003).color(self.fin_color).tag("fins");
            sk.add(if straight { s.paired() } else { s.one_sided() });
        }
        let [ex, ey, ez, er] = p.eye;
        eye(&mut sk, v([ex * g.sqrt(), ey, ez]), er, v([0.92, -0.38, 0.12]), self.eyes, false);

        self.finish_skin(&mut sk, g);

        let anchors = vec![
            ("head", v([0.0, p.body[1][0], p.body[1][1]])),
            ("back", v([0.0, p.body[3][0], p.body[3][1] + p.body[3][2] * g])),
            ("tail", at(0.0, p.tail[0][0], 0.0)),
        ];
        let mut fig = Figure { clay: sk.finish()?, anchors };
        let k = self.length;
        fig.clay = fig.clay.into_iter().map(|c| c.scaled(k)).collect();
        for a in &mut fig.anchors {
            a.1 = a.1 * k;
        }
        Ok(fig.grounded())
    }

    /// Belly or bands, gill covers and mouth.
    fn finish_skin(&self, sk: &mut Sketch, g: f64) {
        let p = self.plan;
        if p.bands {
            let edge = self.color.map(|c| c * 0.12);
            for (y, w) in [(-0.27, 0.034), (0.00, 0.040), (0.235, 0.022)] {
                let line = [(v([0.0, y - 0.015, -0.30]), 1.0), (v([0.0, y + 0.02, 0.0]), 1.0), (v([0.0, y - 0.01, 0.30]), 1.0)];
                for (grow, tint) in [(1.42, edge), (1.0, self.color2)] {
                    let band: Vec<_> = line.iter().map(|&(p, _)| (p, w * grow)).collect();
                    sk.add(flat_limb(&band, [8.0, 1.0, 1.0], &Rot::IDENTITY).dye(tint).on(&["body"]));
                }
            }
        } else {
            let under: Vec<_> = p.body[..6].iter().map(|&[y, z, r]| (v([0.0, y, z - r * g * 1.02]), r * g * 0.92)).collect();
            sk.add(limb(&under).dye(self.color2).soft(0.022).on(&["body"]));
        }
        let shade = self.color.map(|c| c * 0.42);
        for i in 0..p.gills {
            let y = if p.gills > 1 { -0.245 + 0.018 * i as f64 } else { p.body[2][0] - 0.035 };
            let r = p.body[2][2] * g;
            let line = [(v([0.0, y - 0.012, r * 0.52]), 0.0030), (v([0.0, y + 0.012, 0.0]), 0.0032), (v([0.0, y - 0.018, -r * 0.62]), 0.0030)];
            sk.add(flat_limb(&line, [60.0, 1.0, 1.0], &Rot::IDENTITY).dye(shade).grow(-0.0022).on(&["body"]));
        }
        // A sheet through the snout leaves the line of the mouth on both sides.
        let [y0, z0, r0] = p.body[0];
        let low = if p.gills > 1 { -0.030 } else { -0.006 };
        let mouth = [(v([0.0, y0 - 0.02, z0 + low]), r0 * 2.0), (v([0.0, y0 + 0.045, z0 + low - 0.010]), r0 * 2.2)];
        sk.add(flat_limb(&mouth, [1.0, 1.0, 0.0013 / r0], &Rot::IDENTITY).dye(shade).grow(-0.0022).on(&["body"]));
    }
}
