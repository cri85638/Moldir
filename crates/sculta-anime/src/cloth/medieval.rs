//! Clothes of the Middle Ages as storybooks draw them: tunic and gown over linen, belts, hose, bands
//! of embroidery. They are cut from the net of the body like all tops, and their skirts fall from the
//! belt in soft folds.

use super::{folds, shade_of, spot, Piece, Spot, Tailor, Top, SKIRT};
use crate::body::{Figure, Form, LIMB};
use crate::garment::Cloth;
use crate::mesh::{lookup, mix, ramp, v, Mesh, Skin};
use crate::paint::{edge, hash, hex, mix3, oval, stroke, times, tint, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// Linen that shows at neck and wrists.
const LINEN: Rgb = [0.957, 0.922, 0.855];

/// Neckline of a gown: how wide to each side, how far down in front and behind, and how square.
const LOW: [f64; 4] = [0.0660, 0.8985, 0.9300, 2.6];
/// That of a tunic.
const HIGH: [f64; 4] = [0.0590, 0.9430, 0.9450, 2.2];

/// How a skirt falls from a belt.
struct Fall {
    /// From the belt to the hem, as positions on the body.
    top: f64,
    hem: f64,
    /// Times as wide as a school skirt.
    wide: f64,
    /// How many folds and how deep they are at the hem, in shares of the girth.
    folds: f64,
    deep: f64,
}

impl Fall {
    /// The folds round the body: 1 on a ridge, 0 in a valley. No two are the same.
    fn wave(&self, a: f64) -> f64 {
        let at = self.folds * a + 0.9 * (3.0 * a + 1.0).sin() + 0.6 * (5.0 * a + 2.3).sin();
        (0.5 + 0.5 * at.cos()).powf(0.75) * (0.78 + 0.22 * (2.0 * a + 0.7).sin())
    }

    /// How far down a place is, 0 at the belt to 1 at the hem.
    fn down(&self, s: f64) -> f64 {
        ((self.top - s) / (self.top - self.hem)).clamp(0.0, 1.0)
    }
}

/// A band of embroidery: two strands wound round each other between two cords. `x` runs along it in
/// widths of the band, `y` across, 0 to 1.
fn braid(x: f64, y: f64, ground: Rgb, thread: Rgb) -> Rgb {
    let ink = times(ground, 0.55);
    let mut p = ground;
    let wind = 0.27 * (PI * x).sin();
    for (s, over) in [(1.0, (PI * x).cos() > 0.0), (-1.0, (PI * x).cos() <= 0.0)] {
        // The strand that lies on top is drawn last.
        if over {
            continue;
        }
        p = strand(p, y - 0.5 - s * wind, ink, thread);
    }
    for (s, over) in [(1.0, (PI * x).cos() > 0.0), (-1.0, (PI * x).cos() <= 0.0)] {
        if over {
            p = strand(p, y - 0.5 - s * wind, ink, thread);
        }
    }
    // A bead in every eye.
    let eye = (x - 0.5).rem_euclid(1.0) - 0.5;
    p = mix3(p, thread, edge(eye.hypot(y - 0.5) - 0.075, 0.05));
    for c in [0.075, 0.925] {
        p = mix3(p, thread, edge((y - c).abs() - 0.045, 0.03));
    }
    mix3(p, ink, 0.8 * edge(0.5 - (y - 0.5).abs(), 0.03))
}

fn strand(p: Rgb, far: f64, ink: Rgb, thread: Rgb) -> Rgb {
    let p = mix3(p, ink, 0.9 * edge(far.abs() - 0.085, 0.04));
    mix3(p, thread, edge(far.abs() - 0.055, 0.04))
}

impl Tailor<'_> {
    /// Where the belt sits: at the waist, a little lower on men.
    fn waist(&self) -> f64 {
        mix(0.744, 0.712, self.fig.male)
    }

    pub(super) fn medieval(&self, out: &mut Vec<Piece>) {
        match self.outfit.top {
            Top::Tunic => self.tunic(out),
            Top::Gown => self.gown(out),
            _ => {}
        }
    }

    /// Whether the skin shows in the neck of a gown or a tunic.
    pub(super) fn in_neck(&self, p: Vec3) -> bool {
        let [wide, front, back, square] = if self.outfit.top == Top::Gown { LOW } else { HIGH };
        self.neckline(p, wide, front, back, square) < self.fig.g(0.0035)
    }

    /// The torso of a garment drawn in by a belt: `ease` room above it, almost none under it.
    fn belted(&self, ease: f64, loose: f64) -> Form {
        let f = self.fig;
        let mut form = f.torso(ease);
        let b = &mut form.1;
        let full = (b.out / f.g(0.0235) - 1.0).clamp(0.0, 1.0) * (1.0 - f.male);
        b.span = mix(mix(0.35, 0.75, loose) / (1.0 + 0.4 * full), 0.80, f.male);
        b.down *= mix(1.1, 1.8, loose);
        b.round += 0.5 * full;
        let chest = lookup(&form.0, f.y(0.862));
        let waist = self.waist();
        for r in &mut form.0 {
            let share = f.share(r[0]);
            if share < 0.862 {
                let k = loose * ramp(waist - 0.01, waist + 0.05, share);
                r[1] = mix(r[1], r[1].max(chest[1] * 0.95), k);
                r[2] = mix(r[2], r[2].max(chest[2] * 0.90), k);
                r[3] = mix(r[3], r[3].min(chest[3] * 0.95), k);
            }
        }
        form
    }

    /// Draws a torso in under the belt, with a little cloth hanging over it.
    fn girded(&self, m: &mut Cloth, over: f64) {
        let f = self.fig;
        let (waist, body) = (self.waist(), f.torso(0.0058));
        let ways: Vec<Vec3> = m.points.iter().map(|p| {
            let in_ = (-((p.share - waist) / 0.020).powi(2)).exp();
            let hang = over * (-((p.share - waist - 0.040) / 0.022).powi(2)).exp();
            let on = body.at(p.way, f.y(p.share));
            let away = v(p.at.x, 0.0, p.at.z - f.g(-0.012)).normalized();
            p.at.lerp(on, in_) + away * hang
        }).collect();
        for (p, at) in m.points.iter_mut().zip(ways).filter(|(p, _)| p.arm < 0.0 && p.share < 0.83) {
            p.at = if p.skin.x == 0.0 { v(0.0, at.y, at.z) } else { at };
        }
    }

    /// How far a place lies outside a round neckline that is `wide` to each side and goes down to
    /// `front` and `back` on the body, in metres; below zero in the opening.
    fn neckline(&self, p: Vec3, wide: f64, front: f64, back: f64, square: f64) -> f64 {
        let f = self.fig;
        let top = f.y(0.968);
        let low = f.y(mix(back, front, ramp(f.g(-0.050), f.g(-0.020), p.z)));
        let (x, y) = (p.x.abs() / f.g(wide), ((top - p.y) / (top - low)).max(0.0));
        ((x.powf(square) + y.powf(square)).powf(1.0 / square) - 1.0) * f.g(wide)
    }

    /// A band of embroidery sewn round a neckline, `far` metres from its edge.
    fn border(&self, out: &mut Vec<Piece>, cloth: &Cloth, far: impl Fn(Vec3) -> f64, ground: Rgb) {
        let f = self.fig;
        let wide = f.g(0.0125);
        let mut m = cloth.clone();
        m.cut(|p| if p.arm > 0.6 { -1.0 } else { wide - far(p.at) });
        m.raise(0.0013);
        let far = |p: &crate::garment::Point| (far(p.at) / wide).clamp(0.0, 1.0);
        let mesh = self.both(m.mesh(|_, _| 0, |_, p| [(0.5 + p.at.x.max(0.0).atan2(p.at.z - f.g(-0.026)) / (2.0 * PI)) as f32, far(p) as f32]));
        let o = self.outfit;
        out.push(Piece { name: "border", mesh, image: Image::paint(1024, 64, |u, w| braid((u - 0.5) * 40.0, w, ground, o.trim)), double_sided: true });
    }

    /// The linen under it, only where it shows.
    fn linen(&self, out: &mut Vec<Piece>, neck: impl Fn(Vec3) -> f64, arm: f64, slim: bool) {
        let form = self.belted(0.0030, 0.0);
        let mut m = self.lifted(0.840, 0.0010, 0.985, &form, &[], true, |t, _| if slim { 0.0030 } else { 0.0042 + 0.004 * ramp(0.86, 0.94, t) * ramp(1.0, 0.95, t) });
        m.cut(|p| (p.share - 0.840) * 1.5);
        m.cut(|p| 0.985 - p.arm);
        m.cut(|p| neck(p.at));
        m.slice(|p| if p.arm < 0.02 { neck(p.at) - self.fig.g(0.0120) } else { 1.0 });
        m.faces.retain(|q| q.iter().all(|i| { let p = &m.points[*i as usize]; (p.arm < 0.02 && neck(p.at) < self.fig.g(0.0125)) || p.arm > arm }));
        m.hem(0.0022, |_| 0.010);
        let mesh = self.top_mesh(&m, false);
        let dark = tint(LINEN, [0.86, 0.82, 0.82]);
        let image = Image::paint(512, 512, |u, w| {
            let s = spot(u, w);
            let mut p = LINEN;
            match s {
                Spot::Torso(a, y) => {
                    // Gathered along the neck.
                    let ray = ((a * 17.0 + 0.6 * (a * 5.0).sin()).cos() * 0.5 + 0.5).powi(3);
                    p = mix3(p, dark, 0.75 * ray * ramp(0.86, 0.90, y));
                }
                Spot::Sleeve(t, k) => {
                    let ring = ((t * 120.0 + 2.0 * (k * 9.0).sin()).cos() * 0.5 + 0.5).powi(4);
                    p = mix3(p, dark, 0.35 * ring * ramp(0.86, 0.93, t));
                }
                Spot::Lining => {}
            }
            p
        });
        out.push(Piece { name: "shirt", mesh, image, double_sided: true });
    }

    fn tunic(&self, out: &mut Vec<Piece>) {
        let (f, o) = (self.fig, self.outfit);
        let (base, waist) = (o.top_color, self.waist());
        let (dark, ground) = (shade_of(base), times(base, 0.52));
        // A slit at the throat, held together above.
        let open = |y: f64| if y > 0.893 { 0.17 * ramp(0.893, 0.925, y) } else { 0.0 };
        self.linen(out, |p| self.neckline(p, 0.050, 0.950, 0.950, 2.2), 0.90, false);
        let form = self.belted(0.0100 * o.fit, 0.55);
        let end = o.sleeve;
        let mut m = self.lifted(waist, 0.0070 * o.fit, end, &form, &[], false, |t, _| (0.0095 * ramp(-0.12, 0.12, t) + 0.0060 * ramp(0.10, 0.55, t) * ramp(1.05, 0.75, t)) * o.fit + 0.0015);
        self.girded(&mut m, 0.0060);
        m.cut(|p| (p.share - waist - 0.001) * 1.5);
        m.cut(|p| end - p.arm);
        m.cut(|p| self.neckline(p.at, HIGH[0], HIGH[1], HIGH[2], HIGH[3]));
        m.cut(|p| (p.way - open(p.share)).max(if p.share < 0.893 { 1.0 } else { -1.0 }));
        self.border(out, &m, |p| self.neckline(p, HIGH[0], HIGH[1], HIGH[2], HIGH[3]), ground);
        m.hem(0.0032, |p| if p.arm > 0.05 { 0.030 } else { 0.012 });
        let mesh = self.top_mesh(&m, false);
        let image = Image::paint(1024, 1024, |u, w| {
            let s = spot(u, w);
            let mut p = mix3(base, dark, 0.95 * folds(s, 11));
            match s {
                Spot::Torso(a, y) => {
                    p = self.gathers(p, dark, a, y, waist);
                    // Embroidery round the neck and down the slit.
                    let q = form.at(a, f.y(y));
                    let far = self.neckline(q, HIGH[0], HIGH[1], HIGH[2], HIGH[3]) / f.g(0.0125);
                    let slit = (a.abs() - open(y)) * 0.075 / 0.0125;
                    let foot = (y - 0.874) / 0.0125;
                    if y > 0.86 && far >= 0.0 && slit < 1.0 && foot > 0.0 {
                        p = braid(y * 84.0, slit.max(0.0), ground, o.trim);
                    }
                    if y > 0.86 && far > 1.0 && slit < 1.0 {
                        p = mix3(p, times(ground, 0.55), edge((y - 0.874).abs() - 0.0010, 0.001));
                    }
                }
                Spot::Sleeve(t, k) => {
                    p = mix3(p, dark, 0.7 * edge((t - 0.035).abs() * 0.3 - 0.0007, 0.0014));
                    let y = (end - t) / 0.062;
                    if (0.0..1.0).contains(&y) {
                        p = braid(k * 8.0, y, ground, o.trim);
                    }
                }
                Spot::Lining => {}
            }
            p
        });
        out.push(Piece { name: "top", mesh, image, double_sided: true });
        let fall = Fall { top: waist + 0.006, hem: if o.top_hem > 0.0 { o.top_hem } else { mix(0.430, 0.415, f.male) }, wide: 0.90 * o.fit.clamp(0.85, 1.3), folds: 15.0, deep: 0.0110 };
        self.falls(out, &fall, base, ground);
        self.belt(out, &fall, waist, hex(0x5c3a26), hex(0xd9b45b), true);
    }

    fn gown(&self, out: &mut Vec<Piece>) {
        let (f, o) = (self.fig, self.outfit);
        let (base, waist) = (o.top_color, self.waist());
        let (dark, ground) = (shade_of(base), times(base, 0.52));
        let line = LOW;
        self.linen(out, |p| self.neckline(p, line[0] - 0.0045, line[1] + 0.0100, line[2] + 0.0060, line[3]), 0.40, true);
        let form = self.belted(0.0042 * o.fit, 0.05);
        // Close down to the elbow, from there wide open and longest behind.
        let end = (o.sleeve * 0.80).clamp(0.30, 0.86);
        let bell = f.g(0.046);
        let mut m = self.lifted(waist, 0.0030 * o.fit, end + 0.16, &form, &[], false, |t, _| 0.0052 * o.fit * ramp(-0.12, 0.12, t) + 0.0012 + bell * ramp(0.42, end + 0.10, t).powf(1.4));
        self.girded(&mut m, 0.0);
        m.cut(|p| (p.share - waist - 0.001) * 1.5);
        let joint = f.shoulder();
        m.cut(|p| {
            let round = v(0.0, p.skin.y - joint.y, p.skin.z - joint.z).normalized();
            end + 0.07 * (0.5 - 0.5 * (0.35 * round.y + 0.94 * round.z)) * 2.0 - p.arm
        });
        m.cut(|p| self.neckline(p.at, line[0], line[1], line[2], line[3]));
        self.border(out, &m, |p| self.neckline(p, line[0], line[1], line[2], line[3]), ground);
        m.hem(0.0032, |p| if p.arm > 0.3 { 0.004 } else { 0.012 });
        m.line(0.0034, |p| p.arm > 0.47);
        let mesh = self.top_mesh(&m, true);
        let image = Image::paint(1024, 1024, |u, w| {
            let s = spot(u, w);
            let mut p = base;
            match s {
                Spot::Torso(a, y) => {
                    p = self.gathers(mix3(p, dark, 0.6 * folds(s, 23)), dark, a, y, waist);
                    let q = form.at(a, f.y(y));
                    let far = self.neckline(q, line[0], line[1], line[2], line[3]) / f.g(0.0125);
                    // Laced down the front over linen.
                    let x = a * 0.075;
                    let half = mix(0.0055, 0.0165, ramp(waist + 0.02, 0.890, y));
                    if y > waist && y < 0.912 && far > 0.9 {
                        if x.abs() < half {
                            p = mix3(LINEN, tint(LINEN, [0.84, 0.80, 0.82]), edge((x.abs() - half).abs() - 0.0022, 0.0035));
                        }
                        p = mix3(p, times(ground, 0.7), 0.9 * edge((x.abs() - half - 0.0008).abs() - 0.0009, 0.001));
                        let step = 0.0150;
                        let k = ((y - waist) / step).fract();
                        let cross = (x.abs() / half - (2.0 * k - 1.0).abs()).abs() * half;
                        if x.abs() < half + 0.0030 {
                            p = mix3(p, times(o.trim, 0.55), edge(cross - 0.0019, 0.0010));
                            p = mix3(p, o.trim, edge(cross - 0.0012, 0.0010));
                        }
                        let hole = oval([x.abs(), k * step], [half + 0.0036, 0.5 * step], [0.0019, 0.0019], 0.0).min(oval([x.abs(), k * step], [half + 0.0036, -0.5 * step], [0.0019, 0.0019], 0.0));
                        p = mix3(p, o.trim, edge(hole, 0.001));
                    }
                }
                Spot::Sleeve(t, k) => {
                    p = mix3(p, dark, 0.7 * edge((t - 0.035).abs() * 0.3 - 0.0007, 0.0014));
                    // A band above the elbow, folds that open below it.
                    let y = (t - 0.385) / 0.045;
                    let ray = ((k * 26.0 + 1.3 * (k * 7.0).sin()).cos() * 0.5 + 0.5).powi(3);
                    p = mix3(p, dark, 0.8 * ray * ramp(0.46, 0.66, t));
                    if (0.0..1.0).contains(&y) {
                        p = braid(k * 9.0, y, ground, o.trim);
                    }
                }
                Spot::Lining => p = mix3(o.trim, LINEN, 0.35),
            }
            p
        });
        out.push(Piece { name: "top", mesh, image, double_sided: true });
        let fall = Fall { top: waist + 0.006, hem: if o.top_hem > 0.0 { o.top_hem } else { 0.040 }, wide: 1.08 * o.fit.clamp(0.85, 1.3), folds: 17.0, deep: 0.0170 };
        self.falls(out, &fall, base, ground);
        self.belt(out, &fall, waist, ground, o.trim, false);
    }

    /// Small folds above a belt that draws the cloth in.
    fn gathers(&self, p: Rgb, dark: Rgb, a: f64, y: f64, waist: f64) -> Rgb {
        let up = (y - waist) / 0.060;
        if !(0.0..1.0).contains(&up) {
            return p;
        }
        let ray = ((a * 11.0 + 1.1 * (a * 4.0 + 0.5).sin()).cos() * 0.5 + 0.5).powi(4);
        let long = 0.45 + 0.55 * hash((a * 11.0 / (2.0 * PI)).round() as i64 + 71);
        mix3(p, dark, 0.85 * ray * (1.0 - up / long).max(0.0))
    }

    /// Where a skirt hangs: a point of it by its way round the body from the front, its position on
    /// the body, and how far inside the cloth it lies.
    fn hangs<'a>(&'a self, fall: &'a Fall) -> impl Fn(f64, f64, f64) -> Vec3 + 'a {
        let f = self.fig;
        let (body, tight) = (f.torso(0.0100), f.torso(0.0060));
        let seat = body.2;
        let more = (f.shape.glutes.min(Figure::fullest(&f.shape)) - 1.0).max(0.0);
        move |a: f64, s: f64, less: f64| {
            let k = fall.down(s);
            let y = f.y(s);
            let [_, w, zf, zb] = lookup(&SKIRT, s);
            let wide = mix(1.0, 1.08, f.male) * f.shape.hips * mix(1.0, fall.wide, ramp(0.0, 0.5, k)) * (1.0 + 0.065 * more);
            let (sn, cs) = a.sin_cos();
            let mid = 0.5 * (zf + zb);
            let p = v(f.g(w * wide) * sn, y, f.g(mid + (if cs > 0.0 { zf - mid } else { mid - zb }) * cs * mix(1.0, wide, 0.9)));
            // Over the hips it lies on whoever wears it.
            let q = body.at(a, y.max(f.y(0.575)));
            let far = (q.x.hypot(q.z) / p.x.hypot(p.z).max(1e-6)).max(1.0);
            let far = mix(1.0, far, ramp(0.520, 0.620, s));
            let mut p = v(p.x * far, y, p.z * far);
            p.z -= seat.at(p.x, y.max(seat.y)) * mix(0.55, 1.0, ramp(fall.hem.max(0.35), 0.60, s)) * ramp(0.05, 0.55, -cs);
            let on = tight.at(a, f.y(fall.top));
            let start = v(on.x, y, on.z);
            let mut p = start.lerp(p, ramp(0.012, 0.085, fall.top - s));
            let away = v(p.x, 0.0, p.z - f.g(-0.012)).normalized();
            let deep = f.g(0.0012 + fall.deep * k.powf(0.9)) * ramp(0.02, 0.13, k);
            p += away * (deep * (fall.wave(a) - 0.35) * 2.0 + 0.0018 - less);
            // The hem hangs lower where a fold comes forward.
            p.y -= f.g(0.004) * k * k * (fall.wave(a) - 0.5);
            p
        }
    }

    /// The skirt of a garment, from its belt down.
    fn falls(&self, out: &mut Vec<Piece>, fall: &Fall, c: Rgb, ground: Rgb) {
        let (f, o) = (self.fig, self.outfit);
        const ROUND: usize = 112;
        let rows = ((fall.top - fall.hem) / 0.030).ceil() as usize;
        let hangs = self.hangs(fall);
        let point = |a: f64, s: f64, less: f64| hangs(a, s, less);
        let mut m = Mesh::default();
        let share = |j: usize| mix(fall.hem, fall.top, j as f64 / rows as f64);
        let row = |m: &mut Mesh, s: f64, less: f64, high: f64| {
            m.row((0..=ROUND).map(|i| {
                let t = i as f64 / ROUND as f64;
                (point((t - 0.5) * 2.0 * PI, s, less), [t as f32, high as f32])
            }).collect::<Vec<_>>())
        };
        // The lining first: a hand's breadth up inside.
        let mut last = row(&mut m, fall.hem + 0.030, 0.0045, 0.012);
        let edge_row = row(&mut m, fall.hem, 0.0032, 0.004);
        // It faces inwards.
        for i in 0..ROUND {
            m.quad(edge_row[i], last[i], last[i + 1], edge_row[i + 1]);
        }
        last = row(&mut m, fall.hem, 0.0, 0.0);
        for i in 0..ROUND {
            m.quad(edge_row[i], edge_row[i + 1], last[i + 1], last[i]);
        }
        for j in 1..=rows {
            let next = row(&mut m, share(j), 0.0, j as f64 / rows as f64);
            m.stitch(&last, &next, false);
            last = next;
        }
        self.weigh_skirt(&mut m, fall.top);
        let dark = shade_of(c);
        let tall = (f.y(fall.top) - f.y(fall.hem)) / f.girth;
        let band = 0.0175;
        let image = Image::paint(1024, 512, |u, w| {
            let a = (u - 0.5) * 2.0 * PI;
            let k = 1.0 - w;
            let wave = fall.wave(a);
            // Valleys lie in shade: narrow and sharp near the belt, broad at the hem.
            let deep = ramp(mix(0.14, 0.34, k), 0.0, wave);
            let mut p = mix3(c, dark, deep * ramp(0.02, 0.20, k));
            let line = ramp(0.075, 0.0, wave) * ramp(0.0, 0.10, k) * ramp(1.02, 0.55, k);
            p = mix3(p, times(c, 0.50), 0.75 * line);
            // Embroidery along the hem.
            let y = (w * tall - 0.0060) / band;
            if (0.0..1.0).contains(&y) {
                p = mix3(braid(u * 78.0, y, ground, o.trim), shade_of(ground), 0.35 * deep);
            }
            p
        });
        out.push(Piece { name: "skirt", mesh: m, image, double_sided: true });
    }

    /// A long skirt goes with the thighs, below the knee also with the shins.
    fn weigh_skirt(&self, m: &mut Mesh, band: f64) {
        let f = self.fig;
        let id = |n: &str| self.bones.iter().position(|b| b.name == n).expect("bone") as u8;
        let (hips, spine) = (id("hips"), id("spine"));
        let legs = ["leftUpperLeg", "rightUpperLeg", "leftLowerLeg", "rightLowerLeg"].map(id);
        m.paint_skin(|p| -> Skin {
            let s = f.share(p.y);
            let over = ramp(0.0, 0.045, p.x.abs() / f.girth);
            // The lower, the more it is pushed by the legs themselves.
            let leg = mix(mix(0.78, 0.86, over), 1.0, ramp(0.56, 0.40, s)) * (1.0 - ramp(0.535, 0.655, s));
            let half = mix(0.075, 0.052, ramp(0.55, 0.30, s));
            let l = ramp(-half, half, p.x / f.girth);
            let shin = ramp(0.420, 0.290, s);
            let up = 0.5 * ramp(band - 0.065, band + 0.005, s);
            crate::body::pack(vec![(hips, (1.0 - leg) * (1.0 - up)), (spine, (1.0 - leg) * up), (legs[0], leg * l * (1.0 - shin)), (legs[1], leg * (1.0 - l) * (1.0 - shin)), (legs[2], leg * l * shin), (legs[3], leg * (1.0 - l) * shin)])
        });
    }

    /// A belt round the waist with a buckle and a long end hanging down, or a woven girdle that dips
    /// in front.
    fn belt(&self, out: &mut Vec<Piece>, fall: &Fall, waist: f64, c: Rgb, metal: Rgb, leather: bool) {
        let f = self.fig;
        const ROUND: usize = 56;
        let body = f.torso(0.0098);
        let half = if leather { 0.0125 } else { 0.0095 };
        let dip = |a: f64| if leather { 0.0 } else { 0.020 * (-(a / 0.55).powi(2)).exp() };
        let at = |a: f64, h: f64, off: f64| {
            let s = waist - dip(a) + h * half;
            body.off(a, f.y(s), off)
        };
        // Its section: from inside below over the outside to inside above.
        const SECTION: [[f64; 2]; 6] = [[-0.92, 0.0], [-1.0, 0.0038], [-0.55, 0.0050], [0.55, 0.0050], [1.0, 0.0038], [0.92, 0.0]];
        let mut m = Mesh::default();
        let mut last: Option<Vec<u32>> = None;
        for (j, [h, off]) in SECTION.iter().enumerate() {
            let next = m.row((0..=ROUND).map(|i| { let t = i as f64 / ROUND as f64; (at((t - 0.5) * 2.0 * PI, *h, *off), [t as f32, j as f32 / 5.0]) }).collect::<Vec<_>>());
            if let Some(l) = last {
                m.stitch(&l, &next, false);
            }
            last = Some(next);
        }
        self.weigh(&mut m);
        let ink = times(c, 0.55);
        let image = Image::paint(1024, 64, |u, w| {
            if leather {
                let p = mix3(c, times(c, 1.18), ramp(0.35, 0.65, w));
                let stitch = edge(((w - 0.5).abs() - 0.27).abs() - 0.018, 0.02) * edge(((u * 150.0).fract() - 0.5).abs() - 0.30, 0.1);
                mix3(p, mix3(c, metal, 0.65), 0.8 * stitch)
            } else {
                mix3(braid(u * 46.0, (w - 0.18) / 0.64, c, metal), ink, 0.0)
            }
        });
        out.push(Piece { name: "belt", mesh: m, image, double_sided: false });
        // What hangs in front: down over the skirt, a little to her left.
        let side = if leather { 0.30 } else { 0.0 };
        let (long, wide) = if leather { (0.135, 0.0085) } else { (0.190, 0.0068) };
        let start = waist - dip(side) - 0.2 * half;
        let hangs = self.hangs(fall);
        let lie = |x: f64, t: f64| {
            let s = start - long * t;
            let a = side + 0.10 * t;
            // On top of the folds, whichever comes forward there.
            let over = (-4..=4).map(|k| hangs(a + 0.022 * f64::from(k), s, 0.0)).fold(f64::MIN, |z, p| z.max(p.z));
            let p = body.at(a, f.y(s.max(0.60)));
            let on = hangs(a, s, 0.0);
            v(mix(p.x, on.x, ramp(0.0, 0.3, t)) + x, f.y(s), over.max(body.at(a, f.y(s.max(0.60))).z) + 0.0045 + 0.0035 * ramp(0.15, 0.0, t))
        };
        let rows: Vec<Vec<Vec3>> = (0..=10)
            .map(|j| {
                let t = 1.0 - f64::from(j) / 10.0;
                let tip = if t > 0.93 { 0.55 } else { 1.0 };
                (0..=4).map(|i| { let k = mix(-1.0, 1.0, f64::from(i) / 4.0); lie(f.g(wide) * k * tip, t) + Vec3::Z * (0.0015 * (1.0 - k * k)) }).collect()
            })
            .collect();
        let mut end = Mesh::grid(&rows, |j, i| [(i as f64 / 4.0) as f32, (j as f64 / 10.0) as f32]);
        end.thicken(0.0024);
        self.weigh_skirt(&mut end, waist);
        let image = Image::paint(64, 512, |u, w| {
            let mut p = if leather { c } else { braid(w * 13.0, u, c, metal) };
            if leather {
                p = mix3(p, mix3(c, metal, 0.65), 0.8 * edge(((u - 0.5).abs() - 0.32).abs() - 0.02, 0.03) * edge(((w * 26.0).fract() - 0.5).abs() - 0.30, 0.1));
            }
            // A metal tip.
            if w < 0.085 { mix3(metal, times(metal, 0.6), edge((w - 0.078).abs() - 0.006, 0.006)) } else { p }
        });
        out.push(Piece { name: "belt_end", mesh: end, image, double_sided: true });
        // The buckle, or a clasp.
        let mid = at(side * 0.55, 0.0, 0.0080);
        let mut b = Mesh::default();
        let (rx, ry) = if leather { (f.g(0.0135), f.g(0.0165)) } else { (f.g(0.0125), f.g(0.0125)) };
        let turn = (body.at(side * 0.55 + 0.05, f.y(waist)) - body.at(side * 0.55 - 0.05, f.y(waist))).normalized();
        let ring: Vec<Vec3> = (0..=20).map(|i| { let a = f64::from(i) / 20.0 * 2.0 * PI; let (s, k) = a.sin_cos(); let q = |x: f64, e: f64| x.signum() * x.abs().powf(e); mid + turn * (rx * q(k, 0.75)) + Vec3::Y * (ry * q(s, 0.75)) }).collect();
        b.append(&super::cord(&ring, |_| 0.0030));
        if leather {
            b.append(&super::cord(&[mid - turn * rx, mid + turn * (rx * 0.2), mid + turn * (rx * 1.15)], |_| 0.0022));
        } else {
            b.append(&super::cord(&[mid - turn * (rx * 0.5), mid, mid + turn * (rx * 0.5)], |t| 0.0085 * (PI * t).sin().max(0.35)));
        }
        self.weigh(&mut b);
        out.push(Piece { name: "buckle", mesh: b, image: Image::flat(metal), double_sided: false });
    }

    /// Legs of soft wool, close as a stocking, from the waist to the ankle.
    pub(super) fn hose(&self, out: &mut Vec<Piece>) {
        let o = self.outfit;
        // Under a skirt it ends below the belt.
        let band = if matches!(o.top, Top::Tunic | Top::Gown) { 0.645 } else { self.band() };
        let mut m = Cloth::new(&self.net(), |p| p.share < band + 0.045 && p.arm < 0.0);
        m.shape(|p| p.skin + p.out * (0.0034 + 0.0012 * ramp(0.56, 0.62, p.share)));
        m.iron(2, |p| ramp(0.10, 0.16, p.share));
        m.cut(|p| (band - p.share) * 1.5);
        m.hem(0.0020, |_| 0.012);
        let mesh = self.both(m.mesh(
            |p, _| u8::from(p.iter().map(|p| p.share).sum::<f64>() / p.len() as f64 > 0.585),
            |kind, p| {
                let round = if kind == 1 { p.way / PI } else { let a = (p.leg + PI).rem_euclid(2.0 * PI) - PI; a.abs() / PI };
                [(0.5 + 0.5 * round) as f32, (p.share / 0.80) as f32]
            },
        ));
        let c = o.bottom_color;
        let (dark, ink) = (shade_of(c), times(c, 0.55));
        let image = Image::paint(512, 1024, |u, w| {
            let (k, s) = ((u - 0.5).abs() * 2.0, w * 0.80);
            let q = [k * 0.10, s];
            let fold = |pts: &[[f64; 3]]| edge(stroke(q, pts), 0.0022);
            let mut p = c;
            // Wrinkles behind the knee and at the ankle, a seam up the back.
            for d in [
                fold(&[[0.100, 0.372, 0.0014], [0.074, 0.366, 0.0016], [0.056, 0.371, 0.0002]]),
                fold(&[[0.100, 0.352, 0.0012], [0.080, 0.347, 0.0014], [0.062, 0.350, 0.0002]]),
                fold(&[[0.000, 0.104, 0.0010], [0.026, 0.098, 0.0016], [0.050, 0.103, 0.0002]]),
                fold(&[[0.100, 0.092, 0.0010], [0.074, 0.087, 0.0014], [0.048, 0.092, 0.0002]]),
                fold(&[[0.000, 0.084, 0.0010], [0.030, 0.079, 0.0014], [0.054, 0.083, 0.0002]]),
            ] {
                p = mix3(p, dark, 0.95 * d);
            }
            p = mix3(p, dark, 0.8 * edge((0.1 - q[0]).abs() - 0.0006, 0.0012) * ramp(0.54, 0.50, s));
            if s > band - 0.016 { mix3(times(c, 0.90), ink, edge((s - band + 0.016).abs() - 0.0008, 0.0012)) } else { p }
        });
        out.push(Piece { name: "trousers", mesh, image, double_sided: true });
        // Down into the shoes.
        let f = self.fig;
        let mut foot = Mesh::default();
        let mut low: Option<Vec<u32>> = None;
        for s in [0.028, 0.045, 0.062, 0.080, 0.100, 0.122] {
            let row: Vec<u32> = (0..LIMB)
                .map(|k| {
                    let mut p = f.stocking(f.y(s), k as f64, 0.0026);
                    p.x = p.x.max(f.g(0.001));
                    foot.vert(p, [0.5, 0.5])
                })
                .collect();
            if let Some(l) = low {
                foot.stitch(&l, &row, true);
            }
            low = Some(row);
        }
        let mut foot = foot.both_sides();
        self.weigh(&mut foot);
        out.push(Piece { name: "socks", mesh: foot, image: Image::flat(c), double_sided: true });
    }
}
