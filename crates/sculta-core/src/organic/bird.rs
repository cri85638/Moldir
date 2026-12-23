//! Birds, from a sparrow to an eagle, with folded or spread wings.
//!
//! Tables are for a bird one unit tall from the floor to the top of its head, as `[y, z, radius]`
//! along the middle or `[x, y, z, radius]` on the left side.

use super::field::Rot;
use super::rig::{blob, block, eye, flat_limb, limb, turn, v, within, Figure, Sketch};
use crate::math::Vec3;

pub const SPECIES: &[&str] = &["songbird", "duck", "eagle"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Beak {
    Pointed,
    Flat,
    Hooked,
}

#[derive(Debug, Clone)]
pub struct Bird {
    plan: &'static Plan,
    /// Height from the floor to the top of the head.
    pub height: f64,
    /// 0 thin, 0.5 as usual for the species, 1 heavy.
    pub build: f64,
    /// 0 folded wings, 1 fully spread.
    pub wings: f64,
    /// Factors on the usual length of each part.
    pub neck: f64,
    pub head: f64,
    pub beak: f64,
    pub leg: f64,
    pub tail: f64,
    pub color: [f32; 3],
    /// Chest and belly.
    pub color2: [f32; 3],
    /// Head and neck.
    pub hood: [f32; 3],
    /// Beak and legs.
    pub horn: [f32; 3],
    pub eyes: [f32; 3],
}

#[derive(Debug)]
struct Plan {
    height: f64,
    body: [[f64; 3]; 5],
    wide: f64,
    neck: [[f64; 3]; 2],
    skull: [f64; 3],
    beak: Beak,
    beak_len: f64,
    beak_r: f64,
    eye: [f64; 4],
    /// Hip, knee and ankle.
    leg: [[f64; 4]; 3],
    toe: f64,
    webbed: bool,
    tail: [f64; 3],
    /// Length of a spread wing and its width at the shoulder.
    span: [f64; 2],
    color: [f32; 3],
    color2: [f32; 3],
    hood: [f32; 3],
    horn: [f32; 3],
    eyes: [f32; 3],
}

static SONGBIRD: Plan = Plan {
    height: 0.13,
    body: [[-0.20, 0.60, 0.170], [-0.08, 0.54, 0.235], [0.10, 0.48, 0.225], [0.28, 0.42, 0.140], [0.42, 0.38, 0.070]],
    wide: 0.94,
    neck: [[-0.16, 0.66, 0.190], [-0.20, 0.76, 0.175]],
    skull: [-0.215, 0.805, 0.185],
    beak: Beak::Pointed,
    beak_len: 0.17,
    beak_r: 0.048,
    eye: [0.128, -0.300, 0.845, 0.040],
    leg: [[0.085, 0.06, 0.34, 0.050], [0.095, 0.11, 0.20, 0.018], [0.095, 0.04, 0.020, 0.015]],
    toe: 0.130,
    webbed: false,
    tail: [0.48, -0.10, 0.075],
    span: [1.05, 0.42],
    color: [0.24, 0.42, 0.66],
    color2: [0.90, 0.56, 0.32],
    hood: [0.20, 0.38, 0.64],
    horn: [0.20, 0.17, 0.15],
    eyes: [0.10, 0.07, 0.05],
};

static DUCK: Plan = Plan {
    height: 0.38,
    body: [[-0.34, 0.40, 0.140], [-0.20, 0.36, 0.205], [0.08, 0.34, 0.215], [0.34, 0.37, 0.155], [0.54, 0.44, 0.060]],
    wide: 1.12,
    neck: [[-0.30, 0.48, 0.125], [-0.345, 0.70, 0.085]],
    skull: [-0.375, 0.865, 0.132],
    beak: Beak::Flat,
    beak_len: 0.215,
    beak_r: 0.060,
    eye: [0.092, -0.440, 0.905, 0.022],
    leg: [[0.105, 0.06, 0.22, 0.052], [0.110, 0.09, 0.13, 0.026], [0.110, 0.05, 0.022, 0.022]],
    toe: 0.155,
    webbed: true,
    tail: [0.17, 0.09, 0.060],
    span: [1.05, 0.34],
    color: [0.52, 0.46, 0.40],
    color2: [0.80, 0.77, 0.72],
    hood: [0.07, 0.30, 0.20],
    horn: [0.92, 0.62, 0.14],
    eyes: [0.12, 0.08, 0.05],
};

static EAGLE: Plan = Plan {
    height: 0.85,
    body: [[-0.15, 0.66, 0.130], [-0.09, 0.58, 0.175], [0.03, 0.47, 0.175], [0.15, 0.35, 0.120], [0.24, 0.27, 0.060]],
    wide: 1.02,
    neck: [[-0.12, 0.72, 0.125], [-0.155, 0.83, 0.095]],
    skull: [-0.180, 0.895, 0.098],
    beak: Beak::Hooked,
    beak_len: 0.120,
    beak_r: 0.040,
    eye: [0.068, -0.232, 0.918, 0.017],
    leg: [[0.080, 0.03, 0.32, 0.090], [0.090, 0.04, 0.18, 0.050], [0.092, 0.00, 0.030, 0.023]],
    toe: 0.100,
    webbed: false,
    tail: [0.24, -0.16, 0.070],
    span: [1.15, 0.36],
    color: [0.24, 0.16, 0.11],
    color2: [0.27, 0.18, 0.12],
    hood: [0.95, 0.94, 0.90],
    horn: [0.95, 0.72, 0.16],
    eyes: [0.90, 0.75, 0.25],
};

impl Bird {
    /// The usual bird of a species.
    ///
    /// # Errors
    /// Names the accepted species when `name` is not one.
    pub fn species(name: &str) -> Result<Self, String> {
        let plan = match name {
            "songbird" => &SONGBIRD,
            "duck" => &DUCK,
            "eagle" => &EAGLE,
            _ => return Err(format!("unknown species '{name}' (use {})", SPECIES.join(", "))),
        };
        Ok(Self {
            plan,
            height: plan.height,
            build: 0.5,
            wings: 0.0,
            neck: 1.0,
            head: 1.0,
            beak: 1.0,
            leg: 1.0,
            tail: 1.0,
            color: plan.color,
            color2: plan.color2,
            hood: plan.hood,
            horn: plan.horn,
            eyes: plan.eyes,
        })
    }

    /// Lay the bird out as clay, standing on `z = 0` and facing `-Y`.
    ///
    /// # Errors
    /// Names the first measure that is out of range.
    pub fn build(&self) -> Result<Figure, String> {
        if !self.height.is_finite() || self.height <= 0.0 {
            return Err(format!("height must be a positive number (got {})", self.height));
        }
        within("build", self.build, 0.0, 1.0)?;
        within("wings", self.wings, 0.0, 1.0)?;
        for (what, value) in
            [("neck", self.neck), ("head", self.head), ("beak", self.beak), ("leg", self.leg), ("tail", self.tail)]
        {
            within(what, value, 0.4, 3.0)?;
        }
        let p = self.plan;
        let mut sk = Sketch::default();
        let mut anchors = Vec::new();
        let g = 0.82 + 0.36 * self.build;
        // Longer legs lift everything else.
        let lift = (p.leg[0][2] - p.leg[2][2]) * (self.leg - 1.0);
        let up = Vec3::Z * lift;
        let mid = |[y, z, r]: [f64; 3]| (Vec3::new(0.0, y, z) + up, r * g);

        let body: Vec<_> = p.body.iter().map(|&b| mid(b)).collect();
        sk.add(flat_limb(&body, [p.wide, 1.0, 1.0], &Rot::IDENTITY).k(0.05).tag("body"));

        // Neck and head move together.
        let base = mid(p.neck[0]);
        let reach = Vec3::new(0.0, p.neck[1][0] - p.neck[0][0], p.neck[1][1] - p.neck[0][1]) * self.neck;
        let end = base.0 + reach;
        let hd = self.head;
        let place = |x: f64, y: f64, z: f64| end + Vec3::new(x, y - p.neck[1][0], z - p.neck[1][1]) * hd;
        let hood = self.hood;
        sk.add(limb(&[(base.0, p.neck[0][2] * g), (end, p.neck[1][2] * hd.sqrt())]).ks(0.14, 0.05).color(hood).soft(0.07).tag("head"));
        let [sy, sz, sr] = p.skull;
        sk.add(blob(place(0.0, sy, sz), [sr * 0.94 * hd, sr * 1.06 * hd, sr * hd]).k(0.05 * hd).color(hood).soft(0.03).tag("head"));

        // Beak: an upper and a lower half with the line of the mouth between them.
        let root = place(0.0, sy - sr * 0.86, sz - sr * 0.10);
        let (l, r) = (p.beak_len * self.beak * hd, p.beak_r * hd);
        let beak = |y: f64, z: f64| root + Vec3::new(0.0, -y * l, z * l);
        match p.beak {
            Beak::Pointed => {
                let top = [(beak(0.0, 0.02), r), (beak(0.55, 0.0), r * 0.58), (beak(1.0, -0.08), r * 0.14)];
                let low = [(beak(0.0, -0.20), r * 0.74), (beak(0.50, -0.16), r * 0.42), (beak(0.88, -0.11), r * 0.12)];
                sk.add(limb(&top).k(0.008).color(self.horn).soft(0.0).tag("beak"));
                sk.add(limb(&low).k(0.004).color(self.horn.map(|c| c * 0.8)).soft(0.0).tag("beak"));
            }
            Beak::Flat => {
                let top = [(beak(-0.1, 0.0), r * 0.9), (beak(0.45, -0.10), r * 0.80), (beak(0.95, -0.12), r)];
                let low = [(beak(-0.1, -0.16), r * 0.8), (beak(0.45, -0.22), r * 0.70), (beak(0.88, -0.22), r * 0.85)];
                sk.add(flat_limb(&top, [1.12, 1.0, 0.42], &Rot::IDENTITY).k(0.012).color(self.horn).soft(0.0).tag("beak"));
                sk.add(flat_limb(&low, [1.05, 1.0, 0.26], &Rot::IDENTITY).k(0.003).color(self.horn.map(|c| c * 0.8)).soft(0.0).tag("beak"));
            }
            Beak::Hooked => {
                let top = [(beak(-0.1, 0.02), r), (beak(0.50, 0.04), r * 0.86), (beak(0.92, -0.22), r * 0.46), (beak(0.96, -0.62), r * 0.10)];
                let low = [(beak(-0.1, -0.30), r * 0.72), (beak(0.55, -0.32), r * 0.44), (beak(0.74, -0.34), r * 0.22)];
                sk.add(flat_limb(&top, [0.80, 1.0, 1.0], &Rot::IDENTITY).k(0.008).color(self.horn).soft(0.0).tag("beak"));
                sk.add(flat_limb(&low, [0.80, 1.0, 1.0], &Rot::IDENTITY).k(0.003).color(self.horn.map(|c| c * 0.85)).soft(0.0).tag("beak"));
            }
        }
        let [ex, ey, ez, er] = p.eye;
        eye(&mut sk, place(ex, ey, ez), er * hd, v([0.86, -0.46, 0.10]), self.eyes, false);

        self.wing(&mut sk, up, g);
        self.tail_fan(&mut sk, body[4].0, body[4].1);
        self.legs(&mut sk, &mut anchors);

        // Lighter chest and belly.
        let front: Vec<_> = p.body[..4].iter().map(|&[y, z, r]| (Vec3::new(0.0, y - r * 0.72 * g, z - r * 0.62 * g) + up, r * 0.86 * g)).collect();
        sk.add(limb(&front).dye(self.color2).soft(0.03).on(&["body"]));

        anchors.push(("head", place(0.0, sy, sz)));
        anchors.push(("crown", place(0.0, sy, sz + sr)));
        anchors.push(("beak_tip", beak(1.0, -0.1)));
        anchors.push(("back", Vec3::new(0.0, p.body[2][0], p.body[2][1] + p.body[2][2] * g) + up));
        let mut fig = Figure { clay: sk.finish()?, anchors };
        let tall = place(0.0, sy, sz + sr).z.max(1e-9);
        let k = self.height / tall;
        fig.clay = fig.clay.into_iter().map(|c| c.scaled(k)).collect();
        for a in &mut fig.anchors {
            a.1 = a.1 * k;
        }
        // Flat undersides of the feet.
        let h = self.height;
        let mut cut = Sketch::default();
        cut.add(block(Vec3::Z * -h, [12.0 * h, 12.0 * h, 2.0 * h], 0.0).k(0.0).carve());
        fig.clay.extend(cut.finish()?);
        Ok(fig)
    }

    fn wing(&self, sk: &mut Sketch, up: Vec3, g: f64) {
        let p = self.plan;
        let w = self.wings;
        let [y0, z0, r0] = p.body[1];
        let side = r0 * p.wide * g;
        let shoulder = Vec3::new(side * 0.80, y0 + 0.02, z0 + r0 * 0.42) + up;
        let dark = self.color.map(|c| c * 0.62);
        if w < 0.02 {
            // Folded: a long shield on the flank, with the tips of the big feathers crossing behind.
            let [y2, z2, r2] = p.body[2];
            let [y4, z4, _] = p.body[4];
            let line = [
                (shoulder + Vec3::new(0.0, 0.0, -0.05), r0 * 0.42),
                (Vec3::new(r2 * p.wide * g * 0.94, y2 - 0.02, z2 + r2 * 0.20) + up, r2 * 0.56),
                (Vec3::new(r2 * p.wide * g * 0.66, (y2 + y4) * 0.56, (z2 + z4) * 0.51 + r2 * 0.10) + up, r2 * 0.40),
                (Vec3::new(0.035, y4 + 0.10, z4 + 0.045) + up, 0.022),
            ];
            sk.add(flat_limb(&line, [0.30, 1.0, 1.0], &turn(0.0, 0.0, -10.0)).k(0.010).color(self.color).tag("wings").paired());
            for i in 0..3 {
                let f = f64::from(i);
                let a = line[1].0.lerp(line[2].0, 0.25 * f) + Vec3::new(0.02, 0.0, -0.05 - 0.02 * f);
                let b = line[2].0.lerp(line[3].0, 0.45 + 0.2 * f) + Vec3::new(0.012, 0.0, -0.02);
                let mid = a.lerp(b, 0.5) + Vec3::new(0.012, 0.0, -0.012);
                let edge = [(a, 0.030), (mid, 0.030), (b, 0.012)];
                sk.add(flat_limb(&edge, [1.6, 1.0, 0.16], &Rot::IDENTITY).dye(dark).grow(-0.004).on(&["wings"]).paired());
            }
            return;
        }
        // Spread: an arm carrying a sheet of feathers that ends in separate fingers.
        let [span, chord] = p.span;
        let open = 0.35 + 0.65 * w;
        let raise = turn(0.0, 8.0 - 26.0 * w, 0.0);
        let at = |x: f64, y: f64, z: f64| shoulder + raise.apply(Vec3::new(x * span * open, y * chord, z));
        let arm = [(at(-0.02, 0.05, 0.0), 0.052), (at(0.30, -0.10, 0.02), 0.042), (at(0.62, -0.02, 0.02), 0.030), (at(0.80, 0.10, 0.01), 0.016)];
        sk.add(limb(&arm).ks(0.05, 0.01).color(self.color).tag("wings").paired());
        let feather = |root: Vec3, tip: Vec3, wide: f64| {
            let mid = root.lerp(tip, 0.55);
            let line = [(root, wide * 0.75), (mid, wide), (tip, wide * 0.42)];
            // Thin across the wing, wide along it.
            let along = (tip.x - root.x).atan2(tip.y - root.y).to_degrees();
            flat_limb(&line, [1.0, 1.0, 0.17], &turn(0.0, 8.0 - 26.0 * w, -along)).ks(0.012, 0.0015)
        };
        let count = 11;
        for i in 0..count {
            let f = f64::from(i) / f64::from(count - 1);
            // Inner feathers point back; the outer ones fan out to the side.
            let root = at(0.02 + 0.76 * f, 0.02 + 0.06 * (f * 3.1).sin(), 0.0);
            let fan = (f - 0.45).max(0.0) / 0.55;
            let reach = 0.92 + 0.20 * fan;
            let tip = at(0.03 + 0.80 * f + 0.34 * fan * fan, reach * (1.0 - 0.62 * fan * fan) + 0.05, -0.012 * f);
            let shade = if i % 2 == 0 { 1.0 } else { 0.86 };
            let tint = [0, 1, 2].map(|k| self.color[k] * shade * (1.0 - 0.30 * fan as f32));
            sk.add(feather(root, tip, 0.058 * (span / 1.1)).color(tint).tag("wings").paired());
        }
    }

    fn tail_fan(&self, sk: &mut Sketch, root: Vec3, r: f64) {
        let [len, rise, wide] = self.plan.tail;
        let spread = 1.0 + 0.9 * self.wings;
        let dir = Vec3::new(0.0, len, rise) * self.tail;
        let color = if self.plan.beak == Beak::Hooked { self.hood } else { self.color.map(|c| c * 0.80) };
        let start = root - dir.normalized() * r * 0.8;
        for (i, x) in [0.0, 0.45, 0.90].into_iter().enumerate() {
            let tip = root + dir * (1.0 - 0.06 * i as f64) + Vec3::X * (x * wide * 1.35 * spread);
            let line = [(start + Vec3::X * (x * wide * 0.35), wide * 0.45), (start.lerp(tip, 0.6), wide * 0.62), (tip, wide * 0.50)];
            let lean = rise.atan2(len).to_degrees();
            let s = flat_limb(&line, [1.0, 1.0, 0.30], &turn(lean, 0.0, 0.0)).ks(0.03, 0.004).color(color).tag("tail");
            sk.add(if i == 0 { s } else { s.paired() });
        }
    }

    fn legs(&self, sk: &mut Sketch, anchors: &mut Vec<(&'static str, Vec3)>) {
        let p = self.plan;
        // The foot stays on the floor; only what is above the ankle stretches.
        let floor = p.leg[2][2];
        let line: Vec<_> =
            p.leg.iter().map(|&[x, y, z, r]| (Vec3::new(x, y, floor + (z - floor) * self.leg), r)).collect();
        let (hip, knee, ankle) = (line[0], line[1], line[2]);
        sk.add(limb(&[hip, (knee.0, knee.1 * 1.25)]).ks(0.05, 0.01).color(self.color2).tag("legs").paired());
        sk.add(limb(&[(knee.0, knee.1), ankle]).k(0.008).color(self.horn).tag("feet").paired());
        let toe = p.toe;
        let z = ankle.1 * 0.62;
        for (deg, len) in [(-26.0, 0.92), (0.0, 1.0), (26.0, 0.92), (180.0, 0.62)] {
            let dir = turn(0.0, 0.0, deg).apply(Vec3::Y * -1.0);
            let foot = Vec3::new(ankle.0.x, ankle.0.y, z);
            let line = [(foot, ankle.1 * 0.85), (foot + dir * (toe * len * 0.6), ankle.1 * 0.72), (foot + dir * (toe * len), ankle.1 * 0.34)];
            sk.add(limb(&line).k(0.006).color(self.horn).tag("feet").paired());
        }
        if p.webbed {
            let web = Vec3::new(ankle.0.x, ankle.0.y - toe * 0.52, z * 0.8);
            sk.add(blob(web, [toe * 0.40, toe * 0.46, ankle.1 * 0.48]).k(0.008).color(self.horn).tag("feet").paired());
        }
        anchors.push(("foot_l", Vec3::new(ankle.0.x, ankle.0.y, z)));
    }
}
