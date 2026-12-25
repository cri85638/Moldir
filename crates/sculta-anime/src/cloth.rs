//! Clothes: every garment is its own mesh over the figure, with turned-in edges, drawn seams and
//! drawn folds.

use crate::body::{Figure, Form, LIMB};
use crate::mesh::{lookup, mix, ramp, smooth, spline, v, Mesh, Skin};
use crate::model::Bone;
use crate::paint::{edge, hex, mix3, oval, stroke, times, tint, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Top {
    Sailor,
    Shirt,
    TShirt,
    Sweater,
    Hoodie,
    Blazer,
    /// Band collar and a skirt that ends in a point in front.
    Tunic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bottom {
    Skirt,
    Pants,
    Shorts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shoes {
    Loafers,
    Sneakers,
    Boots,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Neck {
    None,
    Bow,
    Tie,
    Scarf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    Plain,
    Plaid,
    Stripes,
    /// One line near the hem.
    Hem,
}

#[derive(Debug, Clone)]
pub struct Outfit {
    pub top: Top,
    pub top_color: Rgb,
    /// Collar, cuffs, hood lining.
    pub trim: Rgb,
    /// Where the sleeves end, 0 shoulder to 1 wrist.
    pub sleeve: f64,
    /// Room between body and top, 1 as usual; and its hem as a position on the body, 0 for the
    /// usual one.
    pub fit: f64,
    pub top_hem: f64,
    pub bottom: Bottom,
    pub bottom_color: Rgb,
    pub pattern: Pattern,
    /// Hem of the skirt or shorts as a share of the chin height; the knee is at 0.37.
    pub hem: f64,
    /// Width of the skirt or the trouser legs, 1 as usual.
    pub flare: f64,
    /// Top of the socks, the same way; 0 for bare legs, 0.6 for tights.
    pub socks: f64,
    pub sock_color: Rgb,
    pub shoes: Shoes,
    pub shoe_color: Rgb,
    pub neck: Neck,
    pub neck_color: Rgb,
    pub neck_size: f64,
    /// Straps wound round knee-high boots; none for the usual laced ones.
    pub boot_straps: Option<Rgb>,
    pub coat: Option<Coat>,
    pub belt: Option<Rgb>,
}

/// A long hooded coat worn open over everything else.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coat {
    pub color: Rgb,
    /// Front edges, cuffs and hood lining.
    pub trim: Rgb,
    pub fit: f64,
    pub hem: f64,
    pub flare: f64,
    /// A buttoned flap across the chest.
    pub flap: bool,
}

/// Where the skirts of coat and tunic leave the body and start to fall.
const FALL: f64 = 0.665;

/// Skirt outline by height share: half width, front, back.
const SKIRT: [[f64; 4]; 8] = [
    [0.080, 0.170, 0.125, -0.140],
    [0.300, 0.146, 0.106, -0.116],
    [0.420, 0.135, 0.096, -0.103],
    [0.500, 0.127, 0.087, -0.093],
    [0.580, 0.117, 0.076, -0.082],
    [0.650, 0.101, 0.068, -0.070],
    [0.710, 0.080, 0.067, -0.044],
    [0.768, 0.0660, 0.0670, -0.0230],
];

/// How much higher the inner edge of a pleat hangs, as a share of the girth.
const PLEAT: f64 = 0.0045;

/// A finished garment part.
pub struct Piece {
    pub name: &'static str,
    pub mesh: Mesh,
    pub image: Image,
    pub double_sided: bool,
}

/// What a point of a top's picture shows.
#[derive(Debug, Clone, Copy)]
enum Spot {
    /// Angle around the body (0 front, positive left) and height share.
    Torso(f64, f64),
    /// Along the arm (0 to 1.1) and around it (0 to 1, starting low at the front).
    Sleeve(f64, f64),
}

const Y0: f64 = 0.55;
const Y1: f64 = 1.0;

fn torso_uv(a: f64, share: f64) -> [f32; 2] {
    [(0.5 + a / (2.0 * PI)) as f32, (0.40 + 0.60 * (share - Y0) / (Y1 - Y0)) as f32]
}

fn sleeve_uv(t: f64, k: f64) -> [f32; 2] {
    // Front and back share the picture, so there is no seam under the arm.
    let k = 1.0 - (2.0 * k - 1.0).abs();
    [(0.5 + 0.125 * k) as f32, (0.37 * (1.0 - t / 1.1)) as f32]
}

fn spot(u: f64, w: f64) -> Spot {
    if w > 0.385 {
        Spot::Torso((u - 0.5) * 2.0 * PI, Y0 + (w - 0.40) / 0.60 * (Y1 - Y0))
    } else {
        Spot::Sleeve(1.1 * (1.0 - w / 0.37), ((u - 0.5).abs() * 8.0).min(1.0))
    }
}

/// Cloth in shadow: the same colour a step darker and cooler.
fn shade_of(c: Rgb) -> Rgb {
    tint(c, [0.80, 0.77, 0.88])
}

/// Drawn folds of a top: under the arm, at the waist and inside the elbow, 0 to 1.
fn folds(s: Spot) -> f64 {
    let line = |p: [f64; 2], pts: &[[f64; 3]]| edge(stroke(p, pts), 0.0022);
    match s {
        Spot::Torso(a, y) => {
            let p = [a.abs() * 0.09, y];
            let front = [
                line(p, &[[0.122, 0.872, 0.0004], [0.092, 0.868, 0.0022], [0.060, 0.852, 0.0003]]),
                line(p, &[[0.128, 0.858, 0.0004], [0.104, 0.846, 0.0024], [0.080, 0.822, 0.0003]]),
                line(p, &[[0.118, 0.775, 0.0003], [0.092, 0.768, 0.0020], [0.058, 0.776, 0.0003]]),
                line(p, &[[0.150, 0.745, 0.0003], [0.115, 0.738, 0.0022], [0.085, 0.748, 0.0003]]),
                line(p, &[[0.215, 0.860, 0.0003], [0.236, 0.820, 0.0022], [0.262, 0.790, 0.0003]]),
                line(p, &[[0.190, 0.770, 0.0003], [0.225, 0.762, 0.0020], [0.262, 0.772, 0.0003]]),
            ];
            front.into_iter().fold(0.0, f64::max)
        }
        Spot::Sleeve(t, k) => {
            let p = [t * 0.30, k * 0.08];
            let f = [
                line(p, &[[0.128, 0.004, 0.0004], [0.140, 0.026, 0.0016], [0.134, 0.050, 0.0003]]),
                line(p, &[[0.158, 0.002, 0.0004], [0.150, 0.022, 0.0015], [0.160, 0.044, 0.0003]]),
                line(p, &[[0.262, 0.010, 0.0004], [0.255, 0.030, 0.0013], [0.262, 0.052, 0.0003]]),
            ];
            f.into_iter().fold(0.0, f64::max)
        }
    }
}

/// How a top is cut.
struct Cut {
    hem: f64,
    neck: f64,
    /// Room between body and cloth, in metres.
    ease: f64,
    /// 0 follows the waist, 1 hangs straight from the chest.
    loose: f64,
    sleeve: f64,
    sleeve_ease: f64,
    /// Wide open sleeves without a cuff of their own.
    bell: bool,
    /// Extra fullness just above the cuff.
    puff: f64,
}

pub struct Tailor<'a> {
    pub fig: &'a Figure,
    pub skin: Rgb,
    pub bones: &'a [Bone],
    pub outfit: &'a Outfit,
}

impl Tailor<'_> {
    fn cut(&self) -> Cut {
        let s = self.outfit.sleeve;
        let o = self.outfit;
        let c = |hem, neck, ease: f64, loose, sleeve_ease: f64, puff| Cut { hem: if o.top_hem > 0.0 { o.top_hem } else { hem }, neck, ease: ease * o.fit, loose, sleeve: s, sleeve_ease: sleeve_ease * o.fit, bell: false, puff };
        match self.outfit.top {
            Top::Sailor => c(0.700, 0.962, 0.0070, 0.62, 0.0080, 0.005),
            Top::Shirt => c(0.700, 0.974, 0.0055, 0.45, 0.0070, 0.005),
            Top::TShirt => c(0.655, 0.964, 0.0080, 0.75, 0.0120, 0.0),
            Top::Sweater => c(0.660, 0.962, 0.0110, 0.75, 0.0110, 0.006),
            Top::Hoodie => c(0.632, 0.966, 0.0170, 0.95, 0.0160, 0.008),
            Top::Blazer => c(0.622, 0.964, 0.0130, 0.62, 0.0120, 0.0),
            Top::Tunic => c(0.640, 0.966, 0.0060, 0.35, 0.0070, 0.0),
        }
    }

    fn form(&self, c: &Cut) -> Form {
        let (f, o) = (self.fig, self.outfit);
        let mut form = f.torso(c.ease);
        let chest = lookup(&form.0, f.y(0.862));
        for r in &mut form.0 {
            let share = f.share(r[0]);
            if share < 0.862 {
                r[1] = mix(r[1], r[1].max(chest[1] * 0.985), c.loose);
                r[2] = mix(r[2], r[2].max(chest[2] * 0.97), c.loose);
                r[3] = mix(r[3], r[3].min(chest[3] * 0.98), c.loose);
            }
            if share < 0.768 && self.outfit.bottom != Bottom::Skirt {
                let [_, w, zf, zb, _] = lookup(&f.torso(0.0).0, r[0]);
                let gap = 0.0125;
                r[1] = r[1].max(w + gap);
                r[2] = r[2].max(zf + gap);
                r[3] = r[3].min(zb - gap);
            }
            if share < 0.768 && self.outfit.bottom == Bottom::Skirt {
                // Hang over the skirt, not through it.
                let [_, w, zf, zb] = lookup(&SKIRT, share);
                let wide = mix(1.0, 1.10, f.male) * 1.05 * f.shape.hips * mix(1.0, o.flare, ramp(0.72, 0.58, share));
                let gap = 0.007;
                r[1] = r[1].max(f.g(w * wide) + gap);
                r[2] = r[2].max(f.g(zf * wide) + gap);
                r[3] = r[3].min(f.g(zb * wide) - gap);
                r[4] = r[4].min(2.1);
            }
            if share > 0.945 {
                // Close to the neck the cloth lies on the shoulders.
                let k = 0.35 * c.ease;
                (r[1], r[2], r[3]) = (r[1] - c.ease + k + 0.004, r[2] - c.ease + k + 0.003, r[3] + c.ease - k - 0.003);
                r[0] += 0.4 * c.ease;
            }
        }
        form
    }

    fn weigh(&self, m: &mut Mesh) {
        m.paint_skin(|p| self.fig.skin_at(self.bones, p));
    }

    /// Torso and sleeves of a top. `open` is where its front edge runs, as an angle by height.
    fn shell(&self, c: &Cut, form: &Form, open: impl Fn(f64) -> f64) -> Mesh {
        let f = self.fig;
        let mut m = Mesh::default();
        let ys = f.torso_rows(c.hem, c.neck);
        let uv = |a: f64, y: f64| torso_uv(a, f.share(y));
        let (rows, rim) = f.torso_half(&mut m, form, &ys, |y| open(f.share(y)), uv);
        // Turn the hem and the neck edge inwards so the cloth has thickness.
        let inner = |m: &mut Mesh, row: &[u32], dy: f64| -> Vec<u32> {
            row.iter()
                .map(|i| {
                    let (p, uv) = (m.pos[*i as usize], m.uv[*i as usize]);
                    let mid = v(0.0, p.y, f.g(-0.01));
                    let d = (p - mid).normalized();
                    let q = p - d * 0.006 + Vec3::Y * dy;
                    m.vert(v(if p.x == 0.0 { 0.0 } else { q.x }, q.y, q.z), uv)
                })
                .collect()
        };
        let low = inner(&mut m, &rows[0], 0.003);
        m.stitch(&low, &rows[0], false);
        let deep = inner(&mut m, &low, 0.045);
        m.stitch(&deep, &low, false);
        let last = rows.last().expect("rows");
        let high = inner(&mut m, last, -0.002);
        m.stitch(last, &high, false);

        // Sleeve.
        // The body of a wide coat reaches past the first rings of the arm, so its sleeve starts
        // further out, on a rim of its own in the picture.
        let mut ring: Vec<u32> = if c.bell { rim.iter().enumerate().map(|(k, i)| m.vert(m.pos[*i as usize], sleeve_uv(0.02, k as f64 / LIMB as f64))).collect() } else { rim };
        let end = c.sleeve;
        let long = end > 0.75 && !c.bell;
        let mut ts: Vec<f64> = [0.03, 0.09, 0.17, 0.26, 0.35, 0.42, 0.47, 0.51, 0.56, 0.63, 0.72, 0.81].into_iter().filter(|t| *t < end - 0.03 && (!c.bell || *t > 0.10)).collect();
        if long {
            ts.extend([end - 0.085, end - 0.045, end - 0.040]);
        }
        ts.push(end);
        for t in &ts {
            let cuff = long && *t > end - 0.043;
            let flare = if long { 0.0 } else { 0.35 * c.sleeve_ease * t / end };
            let grow = if cuff { c.sleeve_ease * 0.45 } else { c.sleeve_ease * ramp(-0.12, 0.12, *t) + flare + c.puff * ramp(0.35, 0.85, *t) + 0.003 * (1.0 - ramp(0.0, 0.15, *t)) };
            let next: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let mut p = f.arm(*t, k as f64, grow);
                    // Loose cloth hangs a little below the arm.
                    p.y -= 0.25 * grow * ramp(0.1, 0.4, *t);
                    m.vert(p, sleeve_uv(*t, k as f64 / LIMB as f64))
                })
                .collect();
            m.stitch(&ring, &next, true);
            ring = next;
        }
        for (t, less) in [(end - 0.002, 0.0035), (end - 0.10, 0.006)] {
            let g = c.sleeve_ease * if long { 0.45 } else { 1.35 } - less;
            let next: Vec<u32> = (0..LIMB).map(|k| m.vert(f.arm(t, k as f64, g), sleeve_uv(end, k as f64 / LIMB as f64))).collect();
            m.stitch(&ring, &next, true);
            ring = next;
        }
        let mut m = m.both_sides();
        self.weigh(&mut m);
        m
    }

    /// Cloth lying on a form: rows of (angle, height share), `off` metres above it.
    fn drape(&self, form: &Form, rows: &[Vec<[f64; 2]>], off: impl Fn(f64, f64) -> f64) -> Mesh {
        let (nj, ni) = (rows.len() as f64 - 1.0, rows[0].len() as f64 - 1.0);
        let pts: Vec<Vec<Vec3>> = rows
            .iter()
            .enumerate()
            .map(|(j, r)| r.iter().enumerate().map(|(i, p)| form.off(p[0], self.fig.y(p[1]), off(i as f64 / ni, j as f64 / nj))).collect())
            .collect();
        let mut m = Mesh::grid(&pts, |j, i| [(i as f64 / ni) as f32, (j as f64 / nj) as f32]);
        m.thicken(0.0016);
        self.weigh(&mut m);
        m
    }

    /// A strip between two curves over the left half, mirrored to the right. Curves are keyed
    /// from the front (0) to the back (1) and give (angle in degrees, height share).
    fn strip(&self, form: &Form, outer: &[[f64; 2]], inner: &[[f64; 2]], n: usize, off: impl Fn(f64, f64) -> f64) -> Mesh {
        let rows: Vec<Vec<[f64; 2]>> = (0..=5)
            .map(|j| {
                (0..=n)
                    .map(|i| {
                        let t = i as f64 / n as f64;
                        let a = spline(outer, t * (outer.len() - 1) as f64);
                        let b = spline(inner, t * (inner.len() - 1) as f64);
                        let k = f64::from(j) / 5.0;
                        [mix(a[0], b[0], k).to_radians(), mix(a[1], b[1], k)]
                    })
                    .collect()
            })
            .collect();
        let half = self.drape(form, &rows, off);
        let mut other = half.mirrored();
        self.weigh(&mut other);
        let mut m = half;
        m.append(&other);
        m
    }

    /// Everything worn, in drawing order.
    pub fn build(&self) -> Vec<Piece> {
        let mut out = Vec::new();
        let coated = self.outfit.coat.is_some();
        self.legs(&mut out);
        self.lower(&mut out);
        let first = out.len();
        self.upper(&mut out);
        if coated {
            // Under a coat only the front and the neck of a top show; the rest would push through.
            let f = self.fig;
            let seen = |p: Vec3| p.x.abs() < f.g(0.062) && (p.z > 0.0 || p.y > f.y(0.955));
            for p in out[first..].iter_mut().filter(|p| p.name == "top") {
                let g = &mut p.mesh;
                g.quads.retain(|q| q.iter().all(|i| seen(g.pos[*i as usize])));
            }
        }
        self.feet(&mut out);
        self.coat(&mut out);
        self.belt(&mut out);
        out
    }

    /// What is left of the skin once the clothes are on.
    pub fn shows_skin(&self, p: Vec3) -> bool {
        let f = self.fig;
        let o = self.outfit;
        let share = f.share(p.y);
        if share > 0.80 && p.x.abs() > f.g(0.09) {
            let t = (p.x.abs() - f.shoulder().x) / f.arm_length();
            return t > if o.coat.is_some() { 0.90 } else { o.sleeve - 0.06 };
        }
        if share > 0.6 {
            // Only the neck, and the throat in a sailor's V.
            let throat = o.top == Top::Sailor && share > 0.895 && p.z > 0.0 && p.x.abs() < f.g(0.062);
            return throat || (share > 0.957 && p.x.abs() < f.g(0.060));
        }
        let covered = match o.bottom {
            Bottom::Skirt => 0.575,
            Bottom::Pants => 0.0,
            Bottom::Shorts => o.hem + 0.02,
        };
        let boot = if o.shoes == Shoes::Boots && o.boot_straps.is_some() { 0.24 } else { 0.0 };
        share < covered && share > boot && share > o.socks - 0.02 && share > 0.02
    }

    fn upper(&self, out: &mut Vec<Piece>) {
        let o = self.outfit;
        let c = self.cut();
        let form = self.form(&c);
        let base = o.top_color;
        let dark = shade_of(base);
        let ink = times(base, 0.52);
        let long = o.sleeve > 0.75;
        // Drawing shared by all tops: folds, side seam, shoulder seam and cuffs.
        let common = move |s: Spot, mut p: Rgb| -> Rgb {
            p = mix3(p, dark, 0.95 * folds(s));
            match s {
                Spot::Torso(a, y) => {
                    p = mix3(p, dark, 0.55 * edge((a.abs() - PI * 0.53).abs() * 0.09 - 0.0006, 0.0015));
                    mix3(p, dark, 0.9 * edge((y - c.hem - 0.014).abs() - 0.0006, 0.0012))
                }
                Spot::Sleeve(t, _) => {
                    p = mix3(p, dark, 0.8 * edge((t - 0.035).abs() * 0.3 - 0.0007, 0.0014));
                    if long { p } else { mix3(p, dark, 0.8 * edge((o.sleeve - 0.05 - t).abs() * 0.3 - 0.0006, 0.0012)) }
                }
            }
        };
        let closed = |_: f64| 0.0;
        let push = |out: &mut Vec<Piece>, name, mesh, image| out.push(Piece { name, mesh, image, double_sided: true });
        let cuff = move |s: Spot| matches!(s, Spot::Sleeve(t, _) if t > o.sleeve - 0.042);
        let paint = |f: &dyn Fn(Spot) -> Rgb| Image::paint(1024, 1024, |u, w| f(spot(u, w)));
        match o.top {
            Top::Sailor => {
                push(out, "top", self.shell(&c, &form, |y| Self::v_open(y, 0.866, 0.962, 52.0)), paint(&|s| {
                    let mut p = common(s, base);
                    if cuff(s) {
                        p = o.trim;
                        if let Spot::Sleeve(t, _) = s {
                            for k in [0.012, 0.022] {
                                p = mix3(p, [1.0; 3], edge((o.sleeve - k - t).abs() * 0.3 - 0.0008, 0.0008));
                            }
                        }
                    }
                    p
                }));
                let outer = [[0.0, 0.852], [22.0, 0.868], [44.0, 0.892], [62.0, 0.918], [80.0, 0.934], [100.0, 0.930], [118.0, 0.912], [128.0, 0.880], [140.0, 0.868], [160.0, 0.867], [180.0, 0.867]];
                let inner = [[0.0, 0.884], [24.0, 0.912], [42.0, 0.938], [62.0, 0.957], [84.0, 0.965], [105.0, 0.967], [122.0, 0.967], [138.0, 0.967], [152.0, 0.967], [166.0, 0.967], [180.0, 0.967]];
                let collar = self.strip(&form, &outer, &inner, 34, |i, j| 0.0045 + 0.004 * (PI * j).sin() + 0.0055 * (PI * i).sin().powi(2) * (1.0 - j));
                push(out, "collar", collar, Image::paint(64, 256, |_, w| {
                    let mut p = o.trim;
                    for k in [0.13, 0.22] {
                        p = mix3(p, [1.0; 3], edge((w - k).abs() - 0.016, 0.012));
                    }
                    p
                }));
                // The cloth that fills the V.
                let dickey: Vec<Vec<[f64; 2]>> = (0..=6)
                    .map(|j| {
                        let t = f64::from(j) / 6.0;
                        (0..=10).map(|i| [mix(-1.0, 1.0, f64::from(i) / 10.0) * mix(4.0, 37.0, t).to_radians(), mix(0.862, 0.916, t)]).collect()
                    })
                    .collect();
                push(out, "dickey", self.drape(&form, &dickey, |_, _| 0.0012), Image::paint(32, 64, |_, w| mix3(base, o.trim, edge((w - 0.86).abs() - 0.03, 0.02))));
                self.neckwear(out, &form, 0.866, 0.185);
            }
            Top::Shirt => {
                push(out, "top", self.shell(&c, &form, closed), paint(&|s| Self::placket(common(s, base), s, dark, ink, 0.70)));
                self.shirt_collar(out, &form, base, false);
                self.neckwear(out, &form, 0.950, 0.185);
            }
            Top::TShirt => {
                push(out, "top", self.shell(&c, &form, closed), paint(&|s| {
                    let mut p = common(s, base);
                    if let Spot::Torso(a, y) = s {
                        // A star on the chest.
                        let q = [a * 0.09, y - 0.845];
                        // One tenth of it is a wedge between a point and a notch.
                        let (r, t) = (q[0].hypot(q[1]), q[0].atan2(q[1]));
                        let t = (t.rem_euclid(PI * 0.4) - PI * 0.2).abs();
                        let t = PI * 0.2 - t;
                        let (point, notch) = ([0.029, 0.0], [0.0118 * (PI * 0.2).cos(), 0.0118 * (PI * 0.2).sin()]);
                        let (dx, dy) = (notch[0] - point[0], notch[1] - point[1]);
                        let side = ((r * t.cos() - point[0]) * dy - (r * t.sin() - point[1]) * dx) / dx.hypot(dy);
                        p = mix3(p, o.trim, edge(side, 0.0012));
                        p = mix3(p, o.trim, edge(0.951 - y, 0.001));
                    }
                    if let Spot::Sleeve(t, _) = s {
                        p = mix3(p, o.trim, edge(o.sleeve - 0.045 - t, 0.004));
                    }
                    p
                }));
                self.neckwear(out, &form, 0.950, 0.185);
            }
            Top::Sweater => {
                self.under_shirt(out);
                let neck = |y: f64| Self::v_open(y, 0.868, 0.962, 30.0);
                push(out, "top", self.shell(&c, &form, neck), paint(&|s| {
                    let mut p = common(s, base);
                    let rib = |x: f64| 0.35 * ramp(0.55, 0.9, (x * 2.0 * PI).sin());
                    match s {
                        Spot::Torso(a, y) => {
                            let v_edge = (a.abs() - neck(y)) * 0.09;
                            if y > 0.868 && v_edge < 0.013 {
                                p = mix3(o.trim, dark, 0.8 * edge((v_edge - 0.010).abs() - 0.0005, 0.001));
                            }
                            if y < 0.690 {
                                p = mix3(p, dark, rib(a * 26.0));
                                p = mix3(p, o.trim, edge((y - 0.683).abs() - 0.003, 0.0012));
                            }
                        }
                        Spot::Sleeve(t, k) if cuff(s) => p = mix3(p, dark, rib(k * 13.0) + 0.0 * t),
                        Spot::Sleeve(..) => {}
                    }
                    p
                }));
            }
            Top::Hoodie => {
                self.hoodie(out, &c, &form, &common);
                self.neckwear(out, &form, 0.940, 0.185);
            }
            Top::Tunic => self.tunic(out, &c, &form, &common),
            Top::Blazer => {
                self.under_shirt(out);
                let neck = |y: f64| if y < 0.660 { 0.55 * ((0.660 - y) / 0.04).max(0.0).powi(2) * 0.6 } else { Self::v_open(y, 0.790, 0.962, 34.0) };
                push(out, "top", self.shell(&c, &form, neck), paint(&|s| {
                    let mut p = common(s, base);
                    match s {
                        Spot::Torso(a, y) => {
                            p = mix3(p, ink, 0.7 * edge((a - 0.02).abs() * 0.09 - if y < 0.790 { 0.0008 } else { -1.0 }, 0.0012));
                            for b in [0.775, 0.735, 0.695] {
                                let d = oval([a * 0.09, y], [0.012, b], [0.0062, 0.0062], 0.0);
                                p = mix3(p, ink, edge(d - 0.0012, 0.001));
                                p = mix3(p, hex(0xf0c75e), edge(d, 0.001));
                                p = mix3(p, [1.0, 0.96, 0.78], edge(oval([a * 0.09, y], [0.010, b + 0.002], [0.002, 0.002], 0.0), 0.0012));
                            }
                            // Pockets and a crest.
                            for side in [-1.0, 1.0] {
                                let q = [a * side * 0.09, y];
                                let d = (q[0] - 0.066).abs().max(0.0) - 0.024;
                                let top = (q[1] - 0.700).abs() - 0.0009;
                                p = mix3(p, ink, 0.8 * edge(d.max(top), 0.0012));
                                p = mix3(p, ink, 0.6 * edge(d.max((q[1] - 0.688).abs() - 0.0006), 0.0012));
                            }
                            let q = [a * 0.09 - 0.062, y - 0.858];
                            let shield = q[0].abs().max(-q[1] * 0.9 + q[0].abs() * 0.6).max(q[1]) - 0.0115;
                            p = mix3(p, hex(0xf0c75e), edge(shield, 0.001));
                            p = mix3(p, o.trim, edge(shield + 0.0025, 0.001));
                            p = mix3(p, hex(0xf0c75e), edge(oval(q, [0.0, 0.001], [0.0045, 0.0045], 0.0), 0.001));
                        }
                        Spot::Sleeve(t, k) => {
                            for b in [0.025, 0.055] {
                                p = mix3(p, hex(0xf0c75e), edge(oval([t * 0.3, k * 0.08], [(o.sleeve - b) * 0.3, 0.052], [0.0036, 0.0036], 0.0), 0.001));
                            }
                        }
                    }
                    p
                }));
                let outer = [[0.5, 0.788], [16.0, 0.822], [33.0, 0.862], [46.0, 0.896], [41.0, 0.909], [54.0, 0.918], [76.0, 0.938], [100.0, 0.944], [135.0, 0.943], [180.0, 0.942]];
                let inner = [[0.0, 0.790], [9.0, 0.825], [17.0, 0.862], [24.0, 0.895], [28.0, 0.913], [32.0, 0.930], [52.0, 0.955], [90.0, 0.964], [135.0, 0.966], [180.0, 0.966]];
                let lapel = self.strip(&form, &outer, &inner, 40, |_, j| 0.0035 + 0.005 * (PI * j).sin());
                push(out, "lapel", lapel, Image::paint(256, 64, |u, w| {
                    let p = mix3(times(base, 0.94), dark, 0.8 * edge((w - 0.07).abs() - 0.012, 0.02));
                    mix3(p, ink, 0.8 * edge((u - 0.425).abs() - 0.004, 0.004))
                }));
            }
        }
    }

    /// Front edge of a V neck: closed below `low`, `wide` degrees at `high`.
    fn v_open(y: f64, low: f64, high: f64, wide: f64) -> f64 {
        wide.to_radians() * ((y - low) / (high - low)).clamp(0.0, 1.0).powf(0.85)
    }

    fn placket(mut p: Rgb, s: Spot, dark: Rgb, ink: Rgb, low: f64) -> Rgb {
        if let Spot::Torso(a, y) = s {
            let x = a * 0.09;
            for e in [-0.008, 0.008] {
                p = mix3(p, dark, 0.9 * edge((x - e).abs() - 0.0005, 0.0011));
            }
            for i in 0..6 {
                let b = low + 0.035 + 0.040 * f64::from(i);
                p = mix3(p, ink, 0.8 * edge(oval([x, y], [0.0, b], [0.0032, 0.0032], 0.0), 0.0012));
                p = mix3(p, [1.0; 3], edge(oval([x, y], [0.0, b], [0.0022, 0.0022], 0.0), 0.0010));
            }
        }
        p
    }

    /// A white shirt whose collar and front show under a sweater or blazer.
    fn under_shirt(&self, out: &mut Vec<Piece>) {
        let c = Cut { hem: 0.74, neck: 0.974, ease: 0.0045, loose: 0.2, sleeve: 0.25, sleeve_ease: 0.003, bell: false, puff: 0.0 };
        let form = self.form(&c);
        let white = hex(0xfafafc);
        let (dark, ink) = (shade_of(white), hex(0x8c90a8));
        let mut m = self.shell(&c, &form, |_| 0.0);
        // Only the front and the neck are ever seen.
        let g = self.fig;
        let keep = |p: Vec3| p.y > g.y(0.76) && p.x.abs() < g.g(0.066) && (p.z > 0.0 || p.y > g.y(0.95));
        m.quads.retain(|q| q.iter().all(|i| keep(m.pos[*i as usize])));
        out.push(Piece { name: "shirt", mesh: m, image: Image::paint(512, 512, |u, w| Self::placket(white, spot(u, w), dark, ink, 0.70)), double_sided: true });
        self.shirt_collar(out, &form, white, true);
        if self.outfit.neck == Neck::Bow {
            // A bow lies on the outer layer.
            self.neckwear(out, &self.form(&self.cut()), 0.940, 0.0);
        } else {
            self.neckwear(out, &form, 0.950, if self.outfit.top == Top::Blazer { 0.142 } else { 0.110 });
        }
    }

    /// `tucked` keeps it inside the neck of what is worn over the shirt.
    fn shirt_collar(&self, out: &mut Vec<Piece>, form: &Form, c: Rgb, tucked: bool) {
        let outer = if tucked {
            [[15.0, 0.922], [25.0, 0.945], [48.0, 0.966], [90.0, 0.971], [135.0, 0.971], [180.0, 0.971]]
        } else {
            [[25.0, 0.913], [34.0, 0.938], [54.0, 0.956], [90.0, 0.963], [135.0, 0.963], [180.0, 0.962]]
        };
        let inner = [[2.0, 0.958], [18.0, 0.966], [50.0, 0.976], [90.0, 0.981], [135.0, 0.984], [180.0, 0.985]];
        let m = self.strip(form, &outer, &inner, 24, |i, j| 0.0045 + 0.0040 * (1.0 - j) + 0.002 * (1.0 - i));
        let dark = shade_of(c);
        out.push(Piece { name: "collar", mesh: m, image: Image::paint(64, 64, |_, w| mix3(c, dark, 0.8 * edge((w - 0.12).abs() - 0.02, 0.03))), double_sided: true });
    }

    fn hoodie(&self, out: &mut Vec<Piece>, c: &Cut, form: &Form, common: &dyn Fn(Spot, Rgb) -> Rgb) {
        let o = self.outfit;
        let base = o.top_color;
        let dark = shade_of(base);
        let mesh = self.shell(c, form, |_| 0.0);
        let image = Image::paint(1024, 1024, |u, w| {
            let s = spot(u, w);
            let mut p = common(s, base);
            let rib = |x: f64| 0.6 * ramp(0.4, 0.9, (x * 2.0 * PI).sin());
            match s {
                Spot::Torso(a, y) if y < 0.660 => {
                    p = mix3(base, dark, rib(a * 22.0));
                    p = mix3(p, times(base, 0.6), edge((y - 0.660).abs() - 0.0008, 0.0012));
                }
                Spot::Sleeve(t, k) if t > o.sleeve - 0.042 => p = mix3(base, dark, rib(k * 10.0)),
                _ => {}
            }
            p
        });
        out.push(Piece { name: "top", mesh, image, double_sided: true });
        // Pouch pocket.
        let rows: Vec<Vec<[f64; 2]>> = (0..=8)
            .map(|j| {
                let t = f64::from(j) / 8.0;
                let half = if t < 0.45 { 43.0 } else { mix(43.0, 27.0, smooth((t - 0.45) / 0.55)) };
                (0..=14).map(|i| [mix(-half, half, f64::from(i) / 14.0).to_radians(), mix(0.666, 0.752, t)]).collect()
            })
            .collect();
        let pocket = self.drape(form, &rows, |i, j| 0.0025 + 0.005 * (PI * i).sin() * (0.4 + 0.6 * (PI * j * 0.9).sin()));
        out.push(Piece {
            name: "pocket",
            mesh: pocket,
            image: Image::paint(128, 64, |u, w| mix3(base, dark, 0.9 * edge((w - 0.93).abs().min(((u - 0.5).abs() - 0.47).abs()) - 0.008, 0.02))),
            double_sided: true,
        });
        self.hood(out, base, o.trim, 1.0);
        let f = self.fig;
        // Drawstrings, unless a scarf hangs over them.
        if o.neck == Neck::Scarf {
            return;
        }
        let mut cords = Mesh::default();
        for (s, end) in [(1.0, 0.842), (-1.0, 0.856)] {
            let path: Vec<Vec3> = (0..=10)
                .map(|i| {
                    let t = f64::from(i) / 10.0;
                    let y = mix(0.945, end, t);
                    let x = f.g(mix(0.015, 0.021, t)) * s;
                    form.off(form.angle(x, f.y(y)), f.y(y), 0.0055 + 0.004 * (1.0 - t))
                })
                .collect();
            cords.append(&cord(&path, |t| if t > 0.90 { 0.0044 } else { 0.0028 }));
        }
        self.weigh(&mut cords);
        out.push(Piece { name: "cords", mesh: cords, image: Image::flat(mix3([1.0; 3], o.trim, 0.12)), double_sided: false });
    }

    /// The hood lying on the back: a soft roll, thin at the throat, full and hanging behind.
    fn hood(&self, out: &mut Vec<Piece>, base: Rgb, lining: Rgb, size: f64) {
        let f = self.fig;
        let n = 36;
        let rings: Vec<Vec<Vec3>> = (0..=n)
            .map(|i| {
                let t = i as f64 / n as f64;
                let a = mix(-172.0, 172.0, t).to_radians();
                // `a` runs round the back: 0 is the nape.
                let around = PI + a;
                let back = 0.5 + 0.5 * a.cos();
                let (sn, cs) = around.sin_cos();
                let grow = mix(1.0, 1.16, f.male);
                // A larger hood is also fuller at the throat, where its halves meet in a V.
                let front = 0.028 * (size - 1.0) * (1.0 - back);
                let c0 = v(f.g((0.047 + 0.036 * (size - 1.0)) * grow) * sn, f.y(mix(0.946 - 0.030 * (size - 1.0), 0.965, ramp(0.0, 0.5, back))), f.g(-0.012) + f.g(if cs > 0.0 { 0.040 } else { 0.044 }) * cs);
                let out_dir = v(sn, 0.0, cs);
                let (wide, tall) = (size * f.g(mix(0.011, 0.032, back.powf(1.3)) + front), size * f.g(mix(0.013, 0.032, back) + front));
                let mid = c0 + out_dir * (wide * mix(0.30, 0.80, back));
                (0..12)
                    .map(|k| {
                        let (s, q) = (f64::from(k) / 12.0 * 2.0 * PI).sin_cos();
                        // The bottom of the hood sags into a soft point behind.
                        let sag = f.g(0.045) * back.powi(5) * (-s).max(0.0);
                        mid + out_dir * (q * wide) + Vec3::Y * (s * tall - sag)
                    })
                    .collect()
            })
            .collect();
        let mut hood = crate::mesh::tube(&rings, |u, j| [u as f32, j as f32 / n as f32], true, true);
        hood.quads.iter_mut().for_each(|q| if q[2] == q[3] { q.swap(0, 1) } else { q.reverse() });
        // Stiff across the shoulders, whatever the arms do.
        hood.paint_skin(|p| self.fig.skin_at(self.bones, v(p.x * 0.35, p.y, p.z)));
        out.push(Piece {
            name: "hood",
            mesh: hood,
            image: Image::paint(128, 64, |u, _| {
                let inside = ramp(0.26, 0.30, u) * (1.0 - ramp(0.55, 0.60, u));
                mix3(base, lining, inside)
            }),
            double_sided: true,
        });
    }

    fn neckwear(&self, out: &mut Vec<Piece>, form: &Form, y: f64, drop: f64) {
        let o = self.outfit;
        let c = o.neck_color;
        let dark = shade_of(c);
        let f = self.fig;
        match o.neck {
            Neck::None => {}
            Neck::Tie => {
                // Knot, then a blade that widens and ends in a point.
                const BLADE: [[f64; 2]; 8] = [[0.0, 0.0085], [0.05, 0.0098], [0.10, 0.0072], [0.14, 0.0068], [0.50, 0.0125], [0.86, 0.0160], [0.93, 0.0120], [1.0, 0.0004]];
                let low = y - drop;
                let rows: Vec<Vec<[f64; 2]>> = (0..=22)
                    .map(|j| {
                        let t = 1.0 - f64::from(j) / 22.0;
                        let share = mix(y + 0.004, low, t);
                        let half = f.g(lookup(&BLADE, t)[1]);
                        (0..=6).map(|i| [form.angle(mix(-half, half, f64::from(i) / 6.0), f.y(share)), share]).collect()
                    })
                    .collect();
                let m = self.drape(form, &rows, |i, j| 0.0055 + 0.0045 * (PI * i).sin() + 0.004 * ramp(0.86, 0.95, j));
                out.push(Piece {
                    name: "tie",
                    mesh: m,
                    image: Image::paint(128, 512, |u, w| {
                        let stripe = ((u * 0.16 + w) * 11.0).fract();
                        let p = mix3(c, mix3(c, [1.0; 3], 0.60), edge((stripe - 0.5).abs() - 0.09, 0.03));
                        mix3(p, times(c, 0.45), edge((w - 0.885).abs() - 0.005, 0.005))
                    }),
                    double_sided: true,
                });
            }
            Neck::Bow => {
                let y = y - 0.012;
                let at = form.off(0.0, f.y(y), 0.013);
                let mut m = bow(at, f.g(0.042) * o.neck_size);
                // Two ribbon ends hang from the knot.
                for s in [1.0, -1.0] {
                    let rows: Vec<Vec<[f64; 2]>> = (0..=8)
                        .map(|j| {
                            let t = 1.0 - f64::from(j) / 8.0;
                            let (mid, half) = (f.g(mix(0.004, 0.020, t)), f.g(mix(0.004, 0.0115, t)));
                            (0..=4)
                                .map(|i| {
                                    let k = mix(-1.0, 1.0, f64::from(i) / 4.0);
                                    let share = y - 0.074 * t - 0.007 * t.powi(6) * (k.abs() - 0.5) * 2.0;
                                    [form.angle(s * mid + k * half, f.y(share)), share]
                                })
                                .collect()
                        })
                        .collect();
                    let mut end = self.drape(form, &rows, |i, _| 0.0055 + 0.003 * (PI * i).sin());
                    end.uv.iter_mut().for_each(|u| *u = [0.02 + 0.10 * u[0], u[1]]);
                    m.append(&end);
                }
                self.weigh(&mut m);
                out.push(Piece {
                    name: "bow",
                    mesh: m,
                    image: Image::paint(256, 128, |u, w| {
                        // Creases fan out from the knot.
                        let x = (u - 0.5).abs() * 2.0;
                        let crease = |k: f64| edge(((w - 0.5) - k * (x + 0.25)).abs() - 0.012 * (1.0 - x), 0.02);
                        mix3(c, dark, if u > 0.13 { 0.9 * crease(0.16).max(crease(-0.12)).max(crease(0.36)) * (1.0 - ramp(0.45, 0.75, x)) } else { 0.0 })
                    }),
                    double_sided: true,
                });
            }
            Neck::Scarf => {
                let n = 40;
                let rings: Vec<Vec<Vec3>> = (0..=n)
                    .map(|i| {
                        let a = i as f64 / n as f64 * 2.0 * PI;
                        let (s, k) = a.sin_cos();
                        let mid = v(f.g(0.050) * s, f.y(0.972) + f.g(0.008) * (-k), f.g(-0.010) + f.g(0.052) * k);
                        let out_dir = v(s, 0.0, k);
                        (0..10)
                            .map(|q| {
                                let (t, r) = (f64::from(q) / 10.0 * 2.0 * PI).sin_cos();
                                let lump = 1.0 + 0.07 * (a * 5.0 + r * 2.0).sin();
                                mid + out_dir * (r * f.g(0.019) * lump) + Vec3::Y * (t * f.g(0.025) * lump)
                            })
                            .collect()
                    })
                    .collect();
                let mut m = crate::mesh::tube(&rings, |u, j| [u as f32, j as f32 / n as f32], false, false);
                m.quads.iter_mut().for_each(|q| q.reverse());
                let rows: Vec<Vec<[f64; 2]>> = (0..=12)
                    .map(|j| {
                        let t = 1.0 - f64::from(j) / 12.0;
                        let share = mix(0.955, 0.745, t);
                        let (mid, half) = (f.g(mix(0.026, 0.040, t)), f.g(mix(0.017, 0.022, t)));
                        (0..=5).map(|i| [form.angle(mid + mix(-half, half, f64::from(i) / 5.0), f.y(share)), share]).collect()
                    })
                    .collect();
                let mut end = self.drape(form, &rows, |i, j| 0.006 + 0.006 * (PI * i).sin() + 0.012 * ramp(0.75, 1.0, j));
                end.uv.iter_mut().for_each(|u| *u = [u[1], u[0]]);
                m.append(&end);
                self.weigh(&mut m);
                out.push(Piece {
                    name: "scarf",
                    mesh: m,
                    image: Image::paint(256, 64, |u, _| mix3(mix3(c, dark, 0.5 * ramp(0.6, 0.95, (u * 60.0 * PI).sin())), mix3(c, [1.0; 3], 0.75), edge((u - 0.10).abs() - 0.02, 0.004))),
                    double_sided: true,
                });
            }
        }
    }

    fn lower(&self, out: &mut Vec<Piece>) {
        let (f, o) = (self.fig, self.outfit);
        let c = o.bottom_color;
        let dark = shade_of(c);
        if o.bottom == Bottom::Skirt {
            let (mesh, image) = self.skirt();
            out.push(Piece { name: "skirt", mesh, image, double_sided: true });
            // Plain shorts under every skirt.
            let mut m = Mesh::default();
            // Low and tight at the hips, where a raised leg would push them through the pleats.
            let form = f.torso(-0.005);
            let ys = f.torso_rows(0.575, 0.612);
            let (rows, _) = f.torso_half(&mut m, &form, &ys, |_| 0.0, |_, _| [0.5, 0.5]);
            f.legs_half(&mut m, &rows[0], &[0.525, 0.512, 0.500], |_| 0.0015, |_, _| [0.5, 0.5]);
            let mut m = m.both_sides();
            self.weigh(&mut m);
            out.push(Piece { name: "undershorts", mesh: m, image: Image::flat(times(c, 0.45)), double_sided: true });
            return;
        }
        let shorts = o.bottom == Bottom::Shorts;
        let hem = if shorts { o.hem } else { 0.048 };
        let mut m = Mesh::default();
        let mut form = f.torso(0.0055);
        // Room at the seat, none at the waist.
        form.0.iter_mut().for_each(|r| r[1] += 0.002);
        let ys = f.torso_rows(0.575, 0.762);
        let uv = |s: f64, k: f64| [(0.5 + 0.5 * k) as f32, (s / 0.80) as f32];
        let (rows, _) = f.torso_half(&mut m, &form, &ys, |_| 0.0, |a, y| uv(f.share(y), a / PI * 0.8));
        let mut shares: Vec<f64> = [0.525, 0.50, 0.465, 0.43, 0.40, 0.382, 0.365, 0.348, 0.325, 0.29, 0.25, 0.21, 0.17, 0.13, 0.09].into_iter().filter(|s| *s > hem + 0.012).collect();
        shares.push(hem);
        // Trousers fall straight from the thigh: the calf and knee get more room.
        let grow = |s: f64| if shorts { 0.0065 + 0.014 * ramp(0.53, hem, s) } else { 0.0065 + f.g(mix(0.0, 0.0115 * o.flare, ramp(0.50, 0.14, s))) + f.g(0.004) * ramp(0.30, 0.40, s) * (1.0 - ramp(0.40, 0.50, s)) };
        let end = f.legs_half(&mut m, &rows[0], &shares, grow, uv);
        let mut high = end;
        for (dy, less) in [(0.003, 0.004), (0.05, 0.006)] {
            let low: Vec<u32> = (0..LIMB).map(|k| m.vert(f.leg(f.y(hem) + dy, k as f64, grow(hem) - less), uv(hem, k as f64 / LIMB as f64))).collect();
            m.stitch(&low, &high, true);
            high = low;
        }
        let mut m = m.both_sides();
        self.weigh(&mut m);
        let ink = times(c, 0.5);
        let image = Image::paint(1024, 1024, |u, w| {
            let (k, s) = ((u - 0.5).abs() * 2.0, w * 0.80);
            let mut p = c;
            // Crease, knee and ankle folds, side seam, hem, waistband.
            let q = [k * 0.30, s];
            let fold = |pts: &[[f64; 3]]| edge(stroke(q, pts), 0.003);
            for d in [
                fold(&[[0.030, 0.540, 0.0004], [0.055, 0.525, 0.0030], [0.085, 0.527, 0.0003]]),
                fold(&[[0.020, 0.505, 0.0004], [0.050, 0.497, 0.0026], [0.078, 0.502, 0.0003]]),
                fold(&[[0.025, 0.375, 0.0004], [0.050, 0.367, 0.0028], [0.085, 0.374, 0.0003]]),
                fold(&[[0.180, 0.385, 0.0004], [0.205, 0.372, 0.0030], [0.235, 0.378, 0.0003]]),
                fold(&[[0.185, 0.352, 0.0004], [0.210, 0.344, 0.0026], [0.232, 0.352, 0.0003]]),
                fold(&[[0.030, 0.100, 0.0004], [0.060, 0.090, 0.0030], [0.100, 0.098, 0.0003]]),
                fold(&[[0.150, 0.120, 0.0004], [0.180, 0.106, 0.0030], [0.215, 0.112, 0.0003]]),
            ] {
                if s > hem + 0.01 {
                    p = mix3(p, dark, 0.95 * d);
                }
            }
            p = mix3(p, dark, 0.7 * edge((k - 0.40).abs() * 0.3 - 0.0007, 0.0014));
            p = mix3(p, dark, 0.9 * edge((s - hem - 0.016).abs() - 0.0007, 0.0012));
            if shorts && o.pattern == Pattern::Hem {
                p = mix3(p, hex(0x2b2927), edge(s - hem - 0.040, 0.0015));
            }
            if s > 0.738 {
                p = mix3(times(c, 0.92), ink, edge((s - 0.739).abs() - 0.0008, 0.0012));
            }
            if s > 0.575 {
                p = mix3(p, ink, 0.8 * edge((k * 0.3 - 0.0).abs() - 0.0006, 0.0012));
                p = mix3(p, ink, 0.7 * edge(stroke(q, &[[0.052, 0.735, 0.0008], [0.085, 0.690, 0.0008]]), 0.0012));
            }
            p
        });
        out.push(Piece { name: "trousers", mesh: m, image, double_sided: true });
    }

    /// Knife pleats: flat faces with a sharp step between them.
    fn skirt(&self) -> (Mesh, Image) {
        let (f, o) = (self.fig, self.outfit);
        let pleats = 24;
        let rows = 9;
        let point = |a: f64, s: f64, step: f64| {
            let wide = mix(1.0, 1.10, f.male) * f.shape.hips * mix(1.0, o.flare, ramp(0.72, 0.58, s));
            let [_, w, zf, zb] = lookup(&SKIRT, s);
            let (sn, cs) = a.sin_cos();
            let mid = 0.5 * (zf + zb);
            let open = ramp(0.75, o.hem, s);
            let k = 1.0 + (step - 0.5) * 0.125 * open;
            v(f.g(w * k * wide) * sn, f.y(s) + f.g(PLEAT) * (1.0 - step) * open, f.g(mid + (if cs > 0.0 { zf - mid } else { mid - zb }) * cs * k * mix(1.0, wide, 0.8)))
        };
        let share = |j: usize| mix(o.hem, 0.768, j as f64 / rows as f64);
        let mut m = Mesh::default();
        let strip = |m: &mut Mesh, a: [f64; 2], step: [f64; 2], n: usize, us: [f64; 2]| {
            let mut last: Option<Vec<u32>> = None;
            for j in 0..=rows {
                let s = share(j);
                let row = m.row((0..=n).map(|i| {
                    let t = i as f64 / n as f64;
                    {
                        let p = point(mix(a[0], a[1], t), s, mix(step[0], step[1], t));
                        // The pattern stays level where a pleat hangs higher.
                        let rise = (f.share(p.y) - s) / (0.768 - o.hem);
                        (p, [mix(us[0], us[1], t) as f32, (j as f64 / rows as f64 + rise) as f32])
                    }
                }).collect::<Vec<_>>());
                if let Some(l) = last {
                    m.stitch(&l, &row, false);
                }
                last = Some(row);
            }
        };
        for p in 0..pleats {
            let one = 2.0 * PI / f64::from(pleats);
            let a = f64::from(p) * one;
            strip(&mut m, [a, a + one], [1.0, 0.0], 3, [0.0, 0.94]);
            strip(&mut m, [a + one, a + one], [0.0, 1.0], 1, [0.94, 1.0]);
        }
        // Each strip keeps its own normals, so the steps stay crisp.
        m.nrm = {
            let mut n = vec![Vec3::ZERO; m.pos.len()];
            for q in &m.quads {
                let p = q.map(|i| m.pos[i as usize]);
                let d = (p[2] - p[0]).cross(p[3] - p[1]);
                q.iter().for_each(|i| n[*i as usize] += d);
            }
            n.iter().map(|d| d.normalized()).collect()
        };
        self.weigh_skirt(&mut m);
        let c = o.bottom_color;
        let (dark, light) = (shade_of(c), mix3(c, [1.0; 3], 0.75));
        let tall = 0.768 - o.hem;
        let image = Image::paint(64, 512, |u, w| {
            let y = w * tall;
            let mut p = c;
            match o.pattern {
                Pattern::Plain => {}
                Pattern::Hem => {
                    p = mix3(p, light, edge((y - 0.026).abs() - 0.0035, 0.0015));
                    p = mix3(p, light, edge((y - 0.038).abs() - 0.0012, 0.0015));
                }
                Pattern::Stripes => p = mix3(p, light, edge(((y / 0.036).fract() - 0.5).abs() - 0.14, 0.04)),
                Pattern::Plaid => {
                    let (a, b) = ((u * 1.0).fract(), (y / 0.052).fract());
                    let band = |t: f64| edge((t - 0.5).abs() - 0.20, 0.03);
                    p = mix3(p, times(c, 0.62), 0.55 * band(a));
                    p = mix3(p, times(c, 0.62), 0.55 * band(b));
                    p = mix3(p, light, 0.85 * edge((a - 0.5).abs() - 0.018, 0.02));
                    p = mix3(p, light, 0.85 * edge((b - 0.5).abs() - 0.022, 0.03));
                }
            }
            // The step is in shadow and the fold is drawn as a line.
            p = mix3(p, dark, 0.95 * ramp(0.70, 0.93, u) * ramp(0.95, 0.60, w));
            p = mix3(p, times(c, 0.45), 0.85 * edge((u - 0.955).abs() - 0.02, 0.02) * ramp(1.0, 0.86, w));
            if w > 0.93 { mix3(times(c, 0.86), times(c, 0.45), edge((w - 0.932).abs() - 0.002, 0.002)) } else { p }
        });
        (m, image)
    }

    /// Cloth that hangs from the hips and goes along with the thighs.
    fn weigh_skirt(&self, m: &mut Mesh) {
        let f = self.fig;
        let id = |n: &str| self.bones.iter().position(|b| b.name == n).expect("bone") as u8;
        let (hips, left, right, spine) = (id("hips"), id("leftUpperLeg"), id("rightUpperLeg"), id("spine"));
        m.paint_skin(|p| -> Skin {
            let s = f.share(p.y);
            // The cloth over a thigh goes with it, the folds between the legs hang back.
            let over = ramp(0.0, 0.045, p.x.abs() / f.girth);
            let leg = mix(0.78, 0.86, over) * (1.0 - ramp(0.535, 0.655, s));
            let l = ramp(-0.075, 0.075, p.x / f.girth);
            let up = 0.5 * ramp(0.70, 0.77, s);
            crate::body::pack(vec![(hips, (1.0 - leg) * (1.0 - up)), (spine, (1.0 - leg) * up), (left, leg * l), (right, leg * (1.0 - l))])
        });
    }

    /// A point of cloth that lies on `form` down to the hips and then falls to `hem`, `wide` times
    /// (sideways, front, back) further out there.
    fn hang(&self, form: &Form, a: f64, s: f64, hem: f64, wide: [f64; 3], off: f64) -> Vec3 {
        let f = self.fig;
        let [_, w, zf, zb, n] = lookup(&form.0, f.y(s.max(FALL)));
        let t = ((FALL - s) / (FALL - hem)).max(0.0);
        // Soft folds open towards the hem.
        let fold = 1.0 + 0.040 * wide[0] / 0.05 * t * (a * 9.0).cos();
        let (w, zf, zb) = (w + f.g(wide[0]) * t, zf + f.g(wide[1]) * t, zb - f.g(wide[2]) * t);
        let (sn, cs) = a.sin_cos();
        let mid = 0.5 * (zf + zb);
        let k = (sn.abs().powf(n) + cs.abs().powf(n)).powf(-1.0 / n) * fold;
        let out = v(sn, 0.0, cs) * off;
        v(w * sn * k, f.y(s), mid + (if cs > 0.0 { zf - mid } else { mid - zb }) * cs * k) + out
    }

    fn tunic(&self, out: &mut Vec<Piece>, c: &Cut, form: &Form, common: &dyn Fn(Spot, Rgb) -> Rgb) {
        let (f, o) = (self.fig, self.outfit);
        let (base, line) = (o.top_color, o.trim);
        out.push(Piece { name: "top", mesh: self.shell(c, form, |_| 0.0), image: Image::paint(1024, 1024, |u, w| common(spot(u, w), base)), double_sided: true });
        // The skirt: short at the sides, a point in front.
        let hem = |a: f64| 0.370 + 0.120 * ((a.abs() / 0.85).min(1.0)) - 0.03 * ramp(1.6, PI, a.abs());
        let (nj, ni) = (14, 72);
        let rows: Vec<Vec<Vec3>> = (0..=nj)
            .map(|j| {
                (0..=ni)
                    .map(|i| {
                        let a = mix(-PI, PI, f64::from(i) / f64::from(ni));
                        self.hang(form, a, mix(hem(a), FALL + 0.012, f64::from(j) / f64::from(nj)), 0.38, [0.010, 0.012, 0.010], 0.0012)
                    })
                    .collect()
            })
            .collect();
        let mut m = Mesh::grid(&rows, |j, i| [(i as f64 / f64::from(ni)) as f32, (j as f64 / f64::from(nj)) as f32]);
        m.thicken(0.003);
        self.weigh_skirt(&mut m);
        out.push(Piece {
            name: "tunic",
            mesh: m,
            image: Image::paint(1024, 512, |u, w| {
                let a = (u - 0.5) * 2.0 * PI;
                let up = w * (FALL + 0.012 - hem(a));
                let gap = edge(0.075 - a.abs(), 0.01);
                let p = mix3(base, line, edge((up - 0.034).abs() - 0.0062, 0.0015) * gap);
                // A diamond where the two lines would meet.
                mix3(p, line, edge(a.abs() / 0.050 + (up - 0.036).abs() / 0.021 - 1.0, 0.06))
            }),
            double_sided: true,
        });
        // A white band collar with a brown edge and tab.
        let neck = f.torso(0.0050);
        let rows: Vec<Vec<[f64; 2]>> = (0..=5).map(|j| (0..=40).map(|i| [mix(-PI, PI, f64::from(i) / 40.0), mix(0.956, 0.991, f64::from(j) / 5.0)]).collect()).collect();
        let collar = self.drape(&neck, &rows, |_, j| 0.002 + 0.004 * j);
        let brown = hex(0x8a6238);
        out.push(Piece {
            name: "collar",
            mesh: collar,
            image: Image::paint(512, 64, |u, w| {
                let tab = edge((u - 0.5).abs() - 0.030, 0.004);
                mix3(mix3(hex(0xf1ece4), brown, edge(0.72 - w, 0.05).max(tab)), times(brown, 0.45), edge(((u - 0.5).abs() - 0.031).abs() - 0.003, 0.004))
            }),
            double_sided: true,
        });
    }

    fn coat_form(&self, k: &Coat) -> (Cut, Form) {
        let c = Cut { hem: 0.655, neck: 0.962, ease: 0.0210 * k.fit, loose: 0.55, sleeve: 0.80, sleeve_ease: 0.0210 * k.fit, bell: true, puff: 0.012 };
        let form = self.form(&c);
        (c, form)
    }

    fn coat_wide(k: &Coat) -> [f64; 3] {
        [0.062 * k.flare, 0.042 * k.flare, 0.060 * k.flare]
    }

    fn coat(&self, out: &mut Vec<Piece>) {
        let Some(k) = &self.outfit.coat else { return };
        let f = self.fig;
        let (c, form) = self.coat_form(k);
        let wide = Self::coat_wide(k);
        let (base, trim) = (k.color, k.trim);
        let (dark, ink, white) = (shade_of(base), times(base, 0.42), hex(0xeee6da));
        // Closed on the chest, open from there to the hem.
        let hem = k.hem;
        let open = move |s: f64| if s > 0.90 { 0.50 * ramp(0.922, 0.962, s) } else if s > FALL { 0.36 * ((0.815 - s) / (0.815 - FALL)).max(0.0) } else { mix(0.36, 0.60, (FALL - s) / (FALL - hem)) };
        let seams = move |mut p: Rgb, a: f64| {
            for at in [0.78, 1.22, 2.35] {
                p = mix3(p, ink, 0.75 * edge((a.abs() - at).abs() * 0.15 - 0.0009, 0.0014));
            }
            p
        };
        out.push(Piece {
            name: "coat",
            mesh: self.shell(&c, &form, open),
            image: Image::paint(1024, 1024, |u, w| {
                let s = spot(u, w);
                let p = mix3(base, dark, 0.9 * folds(s));
                match s {
                    Spot::Torso(a, y) => {
                        let p = if y < 0.93 { seams(p, a) } else { p };
                        if y < 0.815 { mix3(p, trim, edge((a.abs() - open(y)) * 0.14 - 0.021, 0.0015)) } else { p }
                    }
                    Spot::Sleeve(t, _) => mix3(p, ink, 0.8 * edge((t - 0.035).abs() * 0.3 - 0.0008, 0.0014)),
                }
            }),
            double_sided: true,
        });
        let (nj, ni) = (18, 80);
        let rows: Vec<Vec<Vec3>> = (0..=nj)
            .map(|j| {
                let s = mix(hem, FALL + 0.008, f64::from(j) / f64::from(nj));
                (0..=ni).map(|i| self.hang(&form, mix(open(s) - 2.0 * PI, -open(s), f64::from(i) / f64::from(ni)), s, hem, wide, 0.0008)).collect()
            })
            .collect();
        let mut m = Mesh::grid(&rows, |j, i| [(i as f64 / f64::from(ni)) as f32, (0.5 + 0.5 * j as f64 / f64::from(nj)) as f32]);
        let n = m.uv.len();
        m.thicken(0.005);
        // The inside has its own colour in the lower half of the picture.
        m.uv[n..].iter_mut().for_each(|u| u[1] = 0.25);
        self.weigh_skirt(&mut m);
        let lining = mix3(times(base, 0.52), trim, 0.10);
        out.push(Piece {
            name: "coat_skirt",
            mesh: m,
            image: Image::paint(2048, 512, |u, w| {
                if w < 0.49 {
                    return lining;
                }
                let s = mix(hem, FALL + 0.008, (w - 0.5) * 2.0);
                let a = mix(open(s), PI, 1.0 - (2.0 * u - 1.0).abs());
                let r = mix(0.145, 0.235, ((FALL - s) / (FALL - hem)).max(0.0));
                mix3(seams(base, a), trim, edge((a - open(s)) * r - 0.023, 0.0015))
            }),
            double_sided: true,
        });
        // Wide turned-back cuffs with a light edge.
        let mut m = Mesh::default();
        let mut low: Option<Vec<u32>> = None;
        for (i, (t, grow)) in [(0.70, 0.030), (0.705, 0.0455), (0.727, 0.0470), (0.732, 0.0450), (0.82, 0.0470), (0.950, 0.0490), (0.953, 0.0440), (0.81, 0.0400)].into_iter().enumerate() {
            let row: Vec<u32> = (0..LIMB)
                .map(|q| {
                    let mut p = f.arm(t, q as f64, grow * k.fit);
                    p.y -= 0.010;
                    m.vert(p, [0.5, ((i as f64 + 0.5) / 8.0) as f32])
                })
                .collect();
            if let Some(l) = low {
                m.stitch(&l, &row, true);
            }
            low = Some(row);
        }
        let mut m = m.both_sides();
        self.weigh(&mut m);
        out.push(Piece { name: "cuffs", mesh: m, image: Image::paint(8, 256, |_, w| if w < 0.375 { white } else { trim }), double_sided: true });
        self.hood(out, base, trim, 1.25);
        if k.flap {
            self.flap(out, &form, base, trim);
        }
    }

    /// A framed flap over the chest with a button on each side and two tabs below it.
    fn flap(&self, out: &mut Vec<Piece>, form: &Form, base: Rgb, trim: Rgb) {
        let f = self.fig;
        let patch = |x: [f64; 2], y: [f64; 2], off: f64| {
            let rows: Vec<Vec<[f64; 2]>> = (0..=6)
                .map(|j| {
                    let s = mix(y[0], y[1], f64::from(j) / 6.0);
                    (0..=20).map(|i| [form.angle(f.g(mix(x[0], x[1], f64::from(i) / 20.0)), f.y(s)), s]).collect()
                })
                .collect();
            let mut m = self.drape(form, &rows, |_, _| off);
            // Stiff: it stays flat between the shoulders.
            self.weigh(&mut m);
            m
        };
        let frame = |wide: f64, tall: f64, edge_w: f64| {
            Image::paint(512, 256, move |u, w| {
                let d = ((0.5 - (u - 0.5).abs()) * wide).min((0.5 - (w - 0.5).abs()) * tall);
                mix3(base, trim, edge(d - edge_w, 0.0015))
            })
        };
        for s in [1.0, -1.0] {
            let x = if s > 0.0 { [0.016, 0.070] } else { [-0.070, -0.016] };
            out.push(Piece { name: "flap_tab", mesh: patch(x, [0.778, 0.830], 0.0060), image: frame(0.082, 0.050, 0.011), double_sided: true });
            let x = if s > 0.0 { [0.056, 0.066] } else { [-0.066, -0.056] };
            out.push(Piece { name: "flap_strap", mesh: patch(x, [0.890, 0.945], 0.0050), image: Image::flat(trim), double_sided: true });
        }
        out.push(Piece { name: "flap", mesh: patch([-0.076, 0.076], [0.806, 0.898], 0.0120), image: frame(0.222, 0.108, 0.0135), double_sided: true });
        let mut m = Mesh::default();
        for x in [-0.040, 0.040] {
            let y = f.y(0.856);
            let at = form.off(form.angle(f.g(x), y), y, 0.012);
            let face = (at - form.at(form.angle(f.g(x), y), y)).normalized();
            let side = Vec3::Y.cross(face).normalized();
            let up = face.cross(side);
            let rings: Vec<Vec<Vec3>> = [(0.0165, 0.0), (0.0175, 0.004), (0.0150, 0.0085), (0.0080, 0.0105)]
                .iter()
                .map(|(r, h)| (0..20).map(|q| { let (s, c) = (f64::from(q) / 20.0 * 2.0 * PI).sin_cos(); at + side * (c * r) + up * (s * r) + face * *h }).collect())
                .collect();
            m.append(&crate::mesh::tube(&rings, |_, _| [0.5, 0.5], true, true));
        }
        self.weigh(&mut m);
        out.push(Piece { name: "buttons", mesh: m, image: Image::flat(times(trim, 0.8)), double_sided: false });
    }

    /// A belt lying on the hips, over the coat if there is one, with its long end hanging down.
    fn belt(&self, out: &mut Vec<Piece>) {
        let o = self.outfit;
        let Some(c) = o.belt else { return };
        let f = self.fig;
        let (form, hem, wide) = match &o.coat {
            Some(k) => (self.coat_form(k).1, k.hem, Self::coat_wide(k)),
            None => (self.form(&self.cut()), 0.38, [0.010, 0.012, 0.010]),
        };
        let ink = times(c, 0.5);
        // Lower in front, a little higher on the left hip.
        let mid = |a: f64| 0.674 - 0.026 * (0.5 + 0.5 * a.cos()).powi(3) + 0.007 * a.sin();
        let rows: Vec<Vec<Vec3>> = (0..=4)
            .map(|j| (0..=80).map(|i| { let a = mix(-PI, PI, f64::from(i) / 80.0); self.hang(&form, a, mid(a) + mix(-0.0130, 0.0130, f64::from(j) / 4.0), hem, wide, 0.0090) }).collect())
            .collect();
        let mut belt = Mesh::grid(&rows, |j, i| [i as f32 / 80.0, j as f32 / 4.0]);
        belt.thicken(0.006);
        self.weigh_skirt(&mut belt);
        let edges = move |w: f64| mix3(c, ink, 0.8 * edge(((w - 0.5).abs() - 0.42).abs() - 0.012, 0.02));
        out.push(Piece { name: "belt", mesh: belt, image: Image::paint(16, 128, |_, w| edges(w)), double_sided: true });
        // The end comes out of a knot; `t` runs down it.
        let strip = |x: [f64; 2], s: [f64; 2], half: [f64; 2], off: f64, n: i32| {
            let rows: Vec<Vec<Vec3>> = (0..=n)
                .map(|j| {
                    let t = 1.0 - f64::from(j) / f64::from(n);
                    let (x, s, half) = (mix(x[0], x[1], t), mix(s[0], s[1], t), mix(half[0], half[1], t));
                    (0..=4).map(|i| self.hang(&form, form.angle(f.g(x) + half * mix(-1.0, 1.0, f64::from(i) / 4.0), f.y(FALL)), s, hem, wide, off)).collect()
                })
                .collect();
            let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 4.0, 1.0 - j as f32 / n as f32]);
            m.thicken(0.005);
            self.weigh_skirt(&mut m);
            m
        };
        out.push(Piece {
            name: "belt_end",
            mesh: strip([-0.004, -0.016], [0.645, 0.405], [0.014, 0.012], 0.013, 16),
            image: Image::paint(64, 512, |u, w| if w > 0.945 { hex(0xb9bcc2) } else { edges(u) }),
            double_sided: true,
        });
        out.push(Piece { name: "belt_knot", mesh: strip([0.010, -0.004], [0.666, 0.628], [0.016, 0.022], 0.0185, 6), image: Image::paint(64, 64, |u, _| edges(u)), double_sided: true });
        let at = self.hang(&form, form.angle(f.g(-0.004), f.y(FALL)), 0.644, hem, wide, 0.019);
        let rings: Vec<Vec<Vec3>> = [(0.0085, 0.0), (0.0080, 0.004), (0.0045, 0.006)].iter().map(|(r, h)| (0..14).map(|q| { let (s, c) = (f64::from(q) / 14.0 * 2.0 * PI).sin_cos(); at + v(c * r, s * r, *h) }).collect()).collect();
        let mut stud = crate::mesh::tube(&rings, |_, _| [0.5, 0.5], true, true);
        self.weigh_skirt(&mut stud);
        out.push(Piece { name: "belt_stud", mesh: stud, image: Image::flat(hex(0xb9bcc2)), double_sided: false });
    }

    fn legs(&self, out: &mut Vec<Piece>) {
        let (f, o) = (self.fig, self.outfit);
        if o.socks <= 0.02 {
            return;
        }
        let top = o.socks.min(0.56);
        let mut m = Mesh::default();
        let mut shares: Vec<f64> = [0.03, 0.055, 0.09, 0.13, 0.17, 0.21, 0.25, 0.29, 0.325, 0.348, 0.365, 0.382, 0.40, 0.43, 0.465, 0.50, 0.53].into_iter().filter(|s| *s < top - 0.026).collect();
        let band = top < 0.55;
        shares.extend(if band { vec![top - 0.024, top - 0.022, top] } else { vec![top] });
        let mut low: Option<Vec<u32>> = None;
        let count = shares.len();
        for (i, s) in shares.into_iter().chain([top - 0.002]).enumerate() {
            let grow = if i == count { -0.001 } else if band && s > top - 0.023 { 0.0042 } else { 0.0022 };
            let row: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let mut p = f.leg(f.y(s), k as f64, grow);
                    p.x = p.x.max(f.g(0.001));
                    m.vert(p, [(k as f64 / LIMB as f64) as f32, (s / 0.6) as f32])
                })
                .collect();
            if let Some(l) = low {
                m.stitch(&l, &row, true);
            }
            low = Some(row);
        }
        let mut m = m.both_sides();
        self.weigh(&mut m);
        let c = o.sock_color;
        let dark = shade_of(c);
        out.push(Piece {
            name: "socks",
            mesh: m,
            image: Image::paint(64, 512, |_, w| {
                let s = w * 0.6;
                if band { mix3(c, dark, 0.9 * edge((s - top + 0.0225).abs() - 0.0012, 0.0015)) } else { c }
            }),
            double_sided: true,
        });
    }

    fn feet(&self, out: &mut Vec<Piece>) {
        let (f, o) = (self.fig, self.outfit);
        let c = o.shoe_color;
        let boots = o.shoes == Shoes::Boots;
        let sneakers = o.shoes == Shoes::Sneakers;
        let fat = f.g(if sneakers { 0.0025 } else { 0.0 });
        // Heel to toe: depth, half width, height, sideways shift.
        const UPPER: [[f64; 5]; 11] = [
            [0.0, -0.0560, 0.0075, 0.030, 0.000],
            [0.1, -0.0530, 0.0175, 0.046, 0.000],
            [0.2, -0.0425, 0.0212, 0.054, 0.000],
            [0.3, -0.0260, 0.0218, 0.057, 0.000],
            [0.4, -0.0070, 0.0214, 0.053, 0.001],
            [0.5, 0.0140, 0.0225, 0.042, 0.002],
            [0.6, 0.0350, 0.0250, 0.033, 0.003],
            [0.7, 0.0550, 0.0265, 0.028, 0.003],
            [0.8, 0.0725, 0.0245, 0.024, 0.001],
            [0.9, 0.0855, 0.0180, 0.020, -0.002],
            [1.0, 0.0925, 0.0030, 0.0085, -0.004],
        ];
        let cx = f.g(0.0455) * mix(1.0, 1.10, f.male);
        let k = f.shape.feet;
        let sole = f.g(if sneakers { 0.0145 } else { 0.0085 });
        // Where a low shoe ends: the instep and the ankle stay free.
        const LOW: [[f64; 2]; 6] = [[0.0, 0.030], [0.12, 0.034], [0.30, 0.029], [0.44, 0.027], [0.56, 0.036], [0.62, 0.060]];
        let section = |t: f64, grow: f64, flat: Option<[f64; 2]>, low_cut: bool| -> Vec<Vec3> {
            let [_, z, w, h, dx] = lookup(&UPPER, t);
            // The foot is flatter than the shoe over the toes.
            let h = if grow < 0.0 { h * (1.0 - 0.30 * ramp(0.46, 0.62, t)) } else { h };
            let (z, w, dx) = (-0.022 + (z + 0.022) * k, w * k * mix(1.0, 1.12, f.male), dx * k);
            (0..18)
                .map(|k| {
                    let (s, q) = (f64::from(k) / 18.0 * 2.0 * PI).sin_cos();
                    let round = |x: f64, p: f64| x.signum() * x.abs().powf(p);
                    let x = cx + f.g(dx) + round(q, 0.80) * (f.g(w) + fat + grow);
                    let y = match flat {
                        // A slab for the sole.
                        Some([lo, hi]) => if s > 0.0 { hi } else { lo },
                        None => {
                            let (lo, hi) = (sole * 0.7, f.g(if low_cut { h.min(lookup(&LOW, t)[1]) } else { h }) + sole * 0.5);
                            let m = lo + (hi - lo) * 0.34;
                            m + if s > 0.0 { round(s, 0.86) * (hi - m) } else { round(s, 0.6) * (m - lo) }
                        }
                    };
                    v(x, y, f.g(z) + grow * if t > 0.95 { 1.0 } else if t < 0.05 { -1.0 } else { 0.0 })
                })
                .collect()
        };
        let ts: Vec<f64> = (0..=20).map(|i| f64::from(i) / 20.0).collect();
        let build = |grow: f64, flat: Option<[f64; 2]>, low_cut: bool| {
            let rings: Vec<Vec<Vec3>> = ts.iter().map(|t| section(*t, grow, flat, low_cut)).collect();
            let half = crate::mesh::tube(&rings, |u, j| [ts[j] as f32, u as f32], true, true);
            let mut m = half.clone();
            m.append(&half.mirrored());
            self.weigh_foot(&mut m);
            m
        };
        let loafers = o.shoes == Shoes::Loafers;
        // The foot itself, in sock or skin, fills the opening.
        let tall_boots = boots && o.boot_straps.is_some();
        let foot = if tall_boots { c } else if o.socks > 0.02 { o.sock_color } else { self.skin };
        out.push(Piece { name: "feet", mesh: build(-f.g(0.0012), None, false), image: Image::flat(foot), double_sided: false });
        let upper = build(0.0, None, loafers);
        let (dark, ink, white) = (shade_of(c), times(c, 0.45), [0.97; 3]);
        // `u` runs heel to toe, `w` round the section from the outer side over the top.
        let image = Image::paint(512, 256, |u, w| {
            let top = 1.0 - (w - 0.25).abs() * 4.0;
            let mut p = c;
            match o.shoes {
                Shoes::Loafers => {
                    // Apron seam and strap.
                    let apron = (u - 0.56).max(0.0) / 0.40;
                    let seam = top - mix(0.42, 0.62, apron);
                    if u > 0.52 && u < 0.965 {
                        p = mix3(p, ink, 0.9 * edge(seam.abs() - 0.02, 0.03));
                    }
                    if (0.545..0.625).contains(&u) && top > -0.05 {
                        p = mix3(times(c, 0.86), ink, edge(((u - 0.585).abs() - 0.034).abs() - 0.003, 0.005));
                        p = mix3(p, times(c, 0.3), edge(oval([u, top], [0.585, 1.0], [0.016, 0.32], 0.0), 0.02));
                    }
                }
                Shoes::Sneakers => {
                    if u > 0.80 { p = mix3(white, dark, 0.8 * edge((u - 0.805).abs() - 0.004, 0.004)); }
                    if u < 0.13 { p = mix3(white, dark, 0.5); }
                    // Tongue and laces.
                    if (0.42..0.78).contains(&u) && top > 0.62 {
                        p = mix3(times(c, 0.80), white, edge((((u - 0.42) * 14.0).fract() - 0.5).abs() - 0.22, 0.08));
                    }
                    // Two stripes on each side.
                    for k in [0.40, 0.48] {
                        let d = (u - k + 0.10 * (top - 0.2)).abs() - 0.014;
                        if top < 0.50 { p = mix3(p, white, edge(d, 0.008)); }
                    }
                }
                Shoes::Boots if tall_boots => {}
                Shoes::Boots => {
                    p = mix3(p, ink, 0.8 * edge((u - 0.74 - 0.05 * top).abs() - 0.004, 0.006));
                    if (0.42..0.72).contains(&u) && top > 0.60 {
                        p = mix3(times(c, 0.75), mix3(c, white, 0.35), edge((((u - 0.42) * 15.0).fract() - 0.5).abs() - 0.16, 0.08));
                    }
                }
            }
            p
        });
        out.push(Piece { name: "shoes", mesh: upper, image, double_sided: false });
        let slab = build(f.g(0.0022), Some([0.0, sole]), false);
        let sole_color = if sneakers { white } else if boots && o.boot_straps.is_some() { hex(0x7d5538) } else { times(c, 0.42) };
        out.push(Piece { name: "soles", mesh: slab, image: Image::flat(sole_color), double_sided: false });
        if loafers {
            return;
        }
        // The opening: a collar round the ankle, or the shaft of a boot.
        let tall = if boots { o.boot_straps } else { None };
        let high = if tall.is_some() { 0.280 } else if boots { 0.255 } else { 0.0 };
        // Knee-high boots rise to a point in front.
        let peak = |k: f64| if tall.is_some() { 0.030 * (1.0 - ((k * 18.0 - 54.0 + 180.0).rem_euclid(360.0) - 180.0).abs() / 62.0).max(0.0) } else { 0.0 };
        let mut m = Mesh::default();
        let shares: Vec<(f64, f64)> = if boots {
            vec![(0.030, 0.006), (0.055, 0.0050), (0.080, 0.0045), (0.120, 0.0050), (0.170, 0.0052), (0.215, 0.0056), (high - 0.018, 0.0060), (high - 0.016, 0.0090), (high, 0.0095), (high - 0.001, 0.0050), (high - 0.03, 0.0035)]
        } else {
            vec![(0.034, 0.0040), (0.046, 0.0046), (0.0485, 0.0036), (0.045, 0.0022)]
        };
        let mut low: Option<Vec<u32>> = None;
        for (s, grow) in &shares {
            // Tall boots are loose at the ankle.
            let slack = if tall.is_some() { 0.0040 * (-((*s - 0.066) / 0.016).powi(2)).exp() } else { 0.0 };
            let row: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let s = s + peak(k as f64) * ramp(high - 0.08, high - 0.02, *s);
                    let p = f.leg(f.y(s), k as f64, *grow + fat * 0.4 + slack);
                    // Each boot has its own half of the picture.
                    m.vert(p, [(0.5 * k as f64 / LIMB as f64) as f32, (s / 0.33) as f32])
                })
                .collect();
            if let Some(l) = low {
                m.stitch(&l, &row, true);
            }
            low = Some(row);
        }
        let mut m = m.both_sides();
        self.weigh(&mut m);
        let shaft = Image::paint(if tall_boots { 1024 } else { 128 }, if tall_boots { 1024 } else { 256 }, |u, w| {
            let s = w * 0.33;
            let front = (u.min(1.0 - u) * 2.0 - 0.15).abs();
            let mut p = c;
            if tall.is_some() {
                let k = u * 2.0 * LIMB as f64;
                let k = if u > 0.5 { 2.0 * LIMB as f64 - k } else { k };
                return mix3(p, hex(0xeee6da), edge((s - high + 0.030 - peak(k)).abs() - 0.0022, 0.0015) * edge(0.0004 - peak(k), 0.002));
            }
            if boots {
                if s > high - 0.017 { return times(c, 0.84); }
                if front < 0.05 {
                    p = mix3(times(c, 0.75), mix3(c, white, 0.35), edge(((s * 62.0).fract() - 0.5).abs() - 0.16, 0.08));
                }
            }
            p
        });
        out.push(Piece { name: "shoe_tops", mesh: m, image: shaft, double_sided: true });
        if let Some(c) = tall {
            // Two loops that cross in front and behind.
            let mut m = Mesh::default();
            for (way, off) in [(1.0, 0.0100), (-1.0, 0.0125)] {
                let rows: Vec<Vec<Vec3>> = (0..=3)
                    .map(|j| {
                        (0..=48)
                            .map(|i| {
                                let k = f64::from(i) / 48.0 * LIMB as f64;
                                let turn = (k * 18.0 - 54.0).to_radians();
                                let s = 0.184 + way * 0.080 * turn.sin() + mix(-0.019, 0.019, f64::from(j) / 3.0);
                                f.leg(f.y(s), k, off)
                            })
                            .collect()
                    })
                    .collect();
                let mut one = Mesh::grid(&rows, |_, _| [0.5, 0.5]);
                one.thicken(0.004);
                m.append(&one);
            }
            let mut m = m.both_sides();
            self.weigh(&mut m);
            out.push(Piece { name: "straps", mesh: m, image: Image::flat(c), double_sided: true });
        }
    }

    fn weigh_foot(&self, m: &mut Mesh) {
        let f = self.fig;
        let id = |n: String| self.bones.iter().position(|b| b.name == n).expect("bone") as u8;
        m.paint_skin(|p| {
            let side = if p.x < 0.0 { "right" } else { "left" };
            let toes = ramp(f.g(0.045), f.g(0.070), p.z);
            crate::body::pack(vec![(id(format!("{side}Foot")), 1.0 - toes), (id(format!("{side}Toes")), toes)])
        });
    }
}

/// A round cord along a path.
pub fn cord(path: &[Vec3], r: impl Fn(f64) -> f64) -> Mesh {
    let n = path.len();
    let rings: Vec<Vec<Vec3>> = (0..n)
        .map(|i| {
            let along = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalized();
            let side = along.cross(if along.z.abs() > 0.8 { Vec3::Y } else { Vec3::Z }).normalized();
            let up = along.cross(side);
            let k = r(i as f64 / (n - 1) as f64);
            (0..8).map(|q| {
                let (s, c) = (f64::from(q) / 8.0 * 2.0 * PI).sin_cos();
                path[i] + side * (c * k) + up * (s * k)
            }).collect()
        })
        .collect();
    crate::mesh::tube(&rings, |_, _| [0.5, 0.5], true, true)
}

/// Two loops and a knot, facing `+Z`; `r` is the length of a loop.
pub fn bow(at: Vec3, r: f64) -> Mesh {
    // Along the loop: half height and half thickness.
    const LOOP: [[f64; 3]; 7] = [[0.0, 0.13, 0.10], [0.15, 0.20, 0.13], [0.40, 0.42, 0.20], [0.65, 0.56, 0.22], [0.85, 0.56, 0.17], [0.96, 0.48, 0.10], [1.0, 0.40, 0.04]];
    let mut half = Mesh::default();
    let ring = |t: f64, k: f64| -> Vec<Vec3> {
        let [_, h, d] = lookup(&LOOP, t);
        (0..14)
            .map(|q| {
                let (s, c) = (-f64::from(q) / 14.0 * 2.0 * PI).sin_cos();
                // Loops lift and turn back a little at the ends.
                let lift = 0.16 * t * t;
                let bulge = 0.10 * (1.0 - s * s) * ramp(0.8, 1.0, t);
                at + v(r * (t * k + bulge), r * (h * s + lift), r * (d * c - 0.22 * t * t))
            })
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = (0..=12).map(|i| ring(f64::from(i) / 12.0, 1.0)).collect();
    half.append(&crate::mesh::tube(&rings, |u, j| [(0.5 + 0.5 * j as f64 / 12.0) as f32, (0.5 + 0.5 * (-u * 2.0 * PI).sin()) as f32], false, true));
    let mut m = half.clone();
    let mut other = half.mirrored();
    other.pos.iter_mut().for_each(|p| p.x += 2.0 * at.x);
    m.append(&other);
    let knot: Vec<Vec<Vec3>> = (0..=6)
        .map(|j| {
            let t = mix(-1.0, 1.0, f64::from(j) / 6.0);
            let k = (1.0 - 0.75 * t.powi(4)).max(0.05);
            (0..12)
                .map(|q| {
                    let (s, c) = (f64::from(q) / 12.0 * 2.0 * PI).sin_cos();
                    at + v(r * 0.17 * k * s, r * 0.21 * t, r * (0.05 + 0.18 * k * c))
                })
                .collect()
        })
        .collect();
    m.append(&crate::mesh::tube(&knot, |_, _| [0.05, 0.5], true, true));
    m
}
