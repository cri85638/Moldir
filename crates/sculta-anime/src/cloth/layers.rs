//! What is worn over a top: jackets, a cardigan, a waistcoat, a cape and an apron.

use crate::mesh::Far;
use super::trims::Seam;
use super::{FINE, hex, shade_of, spot, Bottom, Piece, Spot, Tailor, Top};
use crate::body::Form;
use crate::mesh::{mix, ramp, smooth, v, Mesh};
use crate::paint::{edge, mix3, times, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Over {
    /// Short, with ribbed ends and a zip.
    Bomber,
    /// The same with sleeves of the second colour and stripes in the ribs.
    Varsity,
    /// A collar, seams sewn in a light thread, pockets on the chest and metal buttons.
    Denim,
    Cardigan,
    /// A waistcoat, buttoned.
    Vest,
    /// A light shirt with an open collar, worn open, and buttoned.
    Camp,
    CampShut,
    /// A vest of foam that keeps its wearer afloat: thick, closed in front, with two straps round it.
    Life,
}

/// Heights on the body at which the foam of a life vest is sewn through, and those of its straps.
const BLOCKS: [f64; 4] = [0.846, 0.796, 0.746, 0.699];
const STRAPS: [f64; 2] = [0.772, 0.722];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    pub kind: Over,
    pub color: Rgb,
    pub trim: Rgb,
    pub fit: f64,
    /// Where it ends on the body, and its sleeves on the arm.
    pub hem: f64,
    pub sleeve: f64,
    /// What is printed on it.
    pub weave: super::Weave,
    pub ink: Option<Rgb>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cape {
    pub color: Rgb,
    /// Its inside, its edge and its clasp.
    pub trim: Rgb,
    pub hem: f64,
    pub flare: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Apron {
    pub color: Rgb,
    pub trim: Rgb,
    pub hem: f64,
}

/// Knitted ribs: light and dark side by side.
fn rib(p: Rgb, dark: Rgb, x: f64) -> Rgb {
    mix3(p, dark, 0.75 * ramp(0.25, 0.90, (x * 2.0 * PI).sin()))
}

impl Layer {
    /// How far each side stands open: angle from the middle by height.
    fn open(&self, s: f64) -> f64 {
        let low = self.hem;
        match self.kind {
            Over::Vest => Tailor::v_open(s, 0.812, 0.950, 34.0),
            Over::Life => if s > 0.868 { Tailor::v_open(s, 0.868, 0.952, 30.0) } else { 0.0 },
            Over::CampShut => if s > 0.860 { Tailor::v_open(s, 0.872, 0.952, 33.0) } else { 0.0 },
            Over::Cardigan => if s > 0.850 { 0.30 + 0.26 * ramp(0.850, 0.950, s) } else { mix(0.42, 0.30, ramp(low, 0.850, s)) },
            _ => if s > 0.900 { 0.36 + 0.08 * ramp(0.900, 0.950, s) } else { mix(0.46, 0.36, ramp(low, 0.900, s)) },
        }
    }
}

impl Tailor<'_> {
    /// Takes away what lies hidden under another piece and would push through it.
    fn hide(out: &mut [Piece], names: &[&str], seen: impl Fn(Vec3) -> bool) {
        for p in out.iter_mut().filter(|p| names.contains(&p.name)) {
            let g = &mut p.mesh;
            g.quads.retain(|q| q.iter().any(|i| seen(g.pos[*i as usize])));
        }
    }

    pub(super) fn layered(&self, out: &mut Vec<Piece>) {
        if let Some(k) = self.outfit.layer {
            self.over(out, &k);
        }
        if let Some(k) = self.outfit.apron {
            let first = out.len();
            self.apron(out, &k);
            // The broad belt of a kimono lies over it, and what is under that would only come through.
            if self.outfit.top == Top::Kimono {
                let (f, band) = (self.fig, self.band());
                Self::hide(&mut out[first..], &["apron", "apron_bib", "ruffles"], |p| { let s = f.share(p.y); s < band - 0.010 || s > band + 0.064 });
            }
            // Its straps go in under a cape.
            let f = self.fig;
            if self.outfit.cape.is_some() { Self::hide(&mut out[first..], &["apron_straps", "ruffles"], |p| p.z > f.g(0.012) || f.share(p.y) < self.band()) }
        }
        if let Some(k) = self.outfit.cape {
            self.cape(out, &k);
        }
    }

    fn over(&self, out: &mut Vec<Piece>, k: &Layer) {
        let (f, o) = (self.fig, self.outfit);
        let c = self.cut();
        let joint = f.shoulder();
        let ribbed = matches!(k.kind, Over::Bomber | Over::Varsity | Over::Cardigan);
        let life = k.kind == Over::Life;
        let vest = life || k.kind == Over::Vest;
        let camp = matches!(k.kind, Over::Camp | Over::CampShut);
        let ease = c.ease.max(0.006) + if life { 0.0160 } else if vest { 0.0050 } else { 0.0085 } * k.fit;
        let loose = match k.kind { Over::Vest => 0.35, Over::Cardigan => 0.70, _ => 0.80 };
        let low = k.hem;
        let open = |s: f64| k.open(s);
        // The front of a waistcoat ends in two points.
        let hem = move |a: f64| if vest && !life { low - 0.026 * (-((a.abs() - 0.22) / 0.20).powi(2)).exp() + 0.010 * ramp(0.10, 0.0, a.abs()) } else { low };
        let mut form = self.hung(ease, loose);
        if let Some(cover) = form.4.take() {
            // It lies over the top and over what is worn round the hips, and ribs hold its end.
            let under = self.beneath(&c);
            let cover = (*cover).clone().each(|a, y, r| {
                let s = f.share(y);
                let r = r + if ribbed { 0.0060 * k.fit * (-((s - low - 0.060) / 0.030).powi(2)).exp() - 0.0040 * ramp(low + 0.030, low + 0.018, s) } else { 0.0 };
                // Blocks of foam, drawn in where they are sewn.
                let r = if life { r - 0.0050 * BLOCKS.iter().map(|b| (-((s - b) / 0.0055).powi(2)).exp()).sum::<f64>() } else { r };
                r.max(mix(0.0, under(a, s) + if life { 0.0110 } else { 0.0062 }, ramp(0.915, 0.885, s)))
            });
            form = form.covered(cover.even(if life { 1 } else { 3 }, [f.y(low - 0.02), f.y(0.90)]));
        }
        *self.bench.jacket.borrow_mut() = Some((form.clone(), low, ease));
        let end = k.sleeve;
        let long = c.sleeve > 0.75 && o.top != Top::Blazer;
        let room = |t: f64, round: Vec3| {
            // A full sleeve is pressed flat under it.
            let inner = if t < c.sleeve { self.sleeve_room(&c, long, t, round).min(0.017) } else { 0.0 };
            let own = (0.0140 * ramp(-0.12, 0.12, t) + 0.0045 * ramp(0.35, 0.85, t)) * k.fit + 0.0015;
            let free = own.max(inner + 0.0055);
            if ribbed { mix(free, 0.0060, ramp(end - 0.075, end - 0.045, t)) } else if camp && end < 0.7 { free + 0.012 * ramp(0.05, end, t) * k.fit } else { free }
        };
        let mut m = self.lifted(hem(0.22).min(low), ease * if life { 1.20 } else { 0.80 }, if vest { 0.0 } else { end }, &form, &match k.kind { Over::Varsity => vec![0.015, end - 0.050], Over::Bomber | Over::Cardigan => vec![end - 0.050], _ => Vec::new() }, false, room);
        m.cut(|p| (p.share - hem(p.way)) * 1.5);
        if life { m.denser(|_| true) }
        if vest {
            m.cut(|p| self.armhole(p.skin.y) + if life { 0.004 } else { 0.016 } - p.arm);
        } else {
            m.cut(|p| end - p.arm);
        }
        m.cut(|p| self.neckline(p.at, 0.0540, 0.9400, 0.9530, 2.2));
        m.cut(|p| if open(p.share) <= 0.0 || p.skin.x > 0.62 * joint.x { 1.0 } else { p.way - open(p.share) });
        m.even_edge(6, |p| p.arm < 0.02 && p.share > 0.80);
        let brim: Vec<Vec3> = m.edge(|p| p.arm < 0.1 && self.neckline(p.at, 0.0540, 0.9400, 0.9530, 2.2).abs() < f.g(0.007)).iter().map(|i| m.points[*i as usize].at).collect();
        m.hem(if life { 0.0120 } else { 0.0042 }, |p| if p.arm > 0.05 { 0.024 } else { 0.012 });
        let (base, trim) = (k.color, k.trim);
        let (dark, ink) = (shade_of(base), times(base, 0.45));
        let sleeves = if k.kind == Over::Varsity { trim } else { base };
        let ribs = match k.kind { Over::Varsity => base, Over::Bomber => times(base, 0.82), _ => base };
        let folds = self.top_of(self.fabric(2));
        let down = m.down();
        let print = k.ink.unwrap_or(super::weave::ink_for(k.weave, base));
        let image = Image::paint(FINE, FINE, |u, w| {
            let s = spot(u, w);
            let mut p = base;
            if camp {
                if k.weave != super::Weave::Plain {
                    p = match s {
                        Spot::Torso(a, y) => super::weave::woven(k.weave, [a * f.g(0.120), super::weave::along(k.weave, down(a, y))], p, print),
                        Spot::Sleeve(t, q, _) => super::weave::woven(k.weave, [q * f.g(0.110) + 1.0, -crate::body::even(t) * f.arm_length()], p, print),
                        Spot::Lining => p,
                    };
                }
                p = match s {
                    Spot::Torso(a, y) => {
                        let to_edge = (a.abs() - open(y)) * 0.115;
                        let p = super::seam(p, y - low - 0.012, a * 0.09, true);
                        let p = super::seam(p, (a.abs() - PI * 0.53) * 0.09, y, false);
                        if y < 0.868 || k.kind == Over::Camp { super::seam(p, to_edge - 0.0150, y, true) } else { p }
                    }
                    Spot::Sleeve(t, q, _) => {
                        // A long one is turned up.
                        let p = super::seam(p, (end - 0.030 - t) * 0.3, q * 0.16, true);
                        let p = super::seam(p, (t - 0.035) * 0.3, q * 0.16, false);
                        if end > 0.7 { super::seam(p, (end - 0.105 - t) * 0.3, q * 0.16, false) } else { p }
                    }
                    Spot::Lining => p,
                };
                return folds.on(p, s);
            }
            let p = match s {
                Spot::Torso(a, y) => {
                    let to_edge = (a.abs() - open(y)) * 0.115;
                    let seam = |d: f64| edge(d.abs() - 0.0007, 0.0012);
                    p = mix3(p, dark, 0.55 * edge((a.abs() - PI * 0.53).abs() * 0.09 - 0.0006, 0.0015));
                    match k.kind {
                        Over::Bomber | Over::Varsity => {
                            if y < low + 0.030 {
                                p = rib(ribs, shade_of(ribs), a * 24.0);
                                if k.kind == Over::Varsity {
                                    for at in [0.011, 0.019] {
                                        p = mix3(p, trim, edge((y - low - at).abs() - 0.0017, 0.0010));
                                    }
                                }
                                p = mix3(p, times(ribs, 0.55), edge((y - low - 0.030).abs() - 0.0007, 0.0010));
                            }
                            if to_edge < 0.0065 {
                                // The teeth of the zip.
                                p = mix3(hex(0xc9ccd2), hex(0x6a6e78), f64::from(u8::from((y * 190.0).fract() < 0.45)));
                                p = mix3(p, ink, edge(-(to_edge - 0.0052), 0.0010));
                            }
                        }
                        Over::Denim => {
                            let thread = mix3(hex(0xd9a558), base, 0.15);
                            for d in [to_edge - 0.0170, to_edge - 0.0030, (y - 0.868) * 1.0, y - low - 0.0250, y - low - 0.0040] {
                                p = mix3(p, thread, 0.9 * edge(d.abs() - 0.0005, 0.0009) * f64::from(u8::from(((y + a * 0.1) * 260.0).fract() < 0.66)));
                            }
                            // Seams that run down from the pockets.
                            let x = a.abs() * 0.115;
                            for at in [0.048, 0.078] {
                                if y < 0.868 && y > low + 0.025 {
                                    p = mix3(p, ink, 0.8 * seam(x - mix(at + 0.004, at - 0.010, ramp(0.868, low, y))));
                                }
                            }
                            p = mix3(p, ink, 0.8 * seam(y - low - 0.0265));
                        }
                        Over::Cardigan => {
                            // Knitted: fine rows that show close by.
                            p = mix3(p, dark, 0.16 * ((y * 420.0).fract() * PI).sin());
                            if y < low + 0.026 {
                                p = rib(p, dark, a * 26.0);
                            }
                            if to_edge < 0.0130 {
                                p = mix3(rib(trim, shade_of(trim), y * 95.0), ink, 0.6 * edge((to_edge - 0.0125).abs() - 0.0005, 0.0010));
                            }
                        }
                        Over::Vest => {
                            p = mix3(p, ink, 0.6 * seam((a.abs() - 0.62) * 0.115) * ramp(0.90, 0.84, y));
                            p = mix3(p, ink, 0.8 * seam((a - 0.02) * 0.115) * f64::from(u8::from(y < 0.812)));
                            // Slits of pockets.
                            let q = [(a.abs() - 0.80) * 0.115, y - 0.722 + 0.05 * (a.abs() - 0.80)];
                            p = mix3(p, ink, 0.85 * edge((q[1].abs() - 0.0036).abs().max(q[0].abs() - 0.024) - 0.0006, 0.0011));
                        }
                        Over::Life => {
                            for b in BLOCKS { p = super::seam(p, (y - b) * 1.6, a * 0.12, true) }
                            for d in [to_edge - 0.0080, (y - low) * 1.6 - 0.0080] { p = super::seam(p, d, if d == to_edge - 0.0080 { y } else { a * 0.12 }, true) }
                            // Bands that shine in a light, and the zip.
                            p = mix3(p, hex(0xf6f8fb), edge((y - 0.893).abs() * 1.6 - 0.0085, 0.0010) * edge(((a.abs() - 0.78) * 0.115).abs() - 0.026, 0.0010));
                            if y < 0.868 { p = mix3(p, mix3(trim, [1.0; 3], 0.25 * f64::from(u8::from((y * 260.0).fract() < 0.5))), edge(a.abs() * 0.12 - 0.0042, 0.0008)) }
                        }
                        Over::Camp | Over::CampShut => {}
                    }
                    if !vest && k.kind != Over::Cardigan {
                        p = mix3(p, dark, 0.35 * seam((a.abs() - 2.4) * 0.115));
                    }
                    p
                }
                Spot::Sleeve(t, x, _) => {
                    let mut p = sleeves;
                    p = mix3(p, shade_of(sleeves), 0.8 * edge((t - 0.035).abs() * 0.3 - 0.0007, 0.0014));
                    if ribbed && t > end - 0.052 {
                        p = rib(ribs, shade_of(ribs), x * 11.0);
                        if k.kind == Over::Varsity {
                            for at in [0.018, 0.031] {
                                p = mix3(p, trim, edge((end - t - at).abs() * 0.3 - 0.0014, 0.0010));
                            }
                        }
                        p = mix3(p, times(ribs, 0.55), edge((t - end + 0.052).abs() * 0.3 - 0.0007, 0.0010));
                    } else if k.kind == Over::Denim {
                        let thread = mix3(hex(0xd9a558), base, 0.15);
                        p = mix3(p, thread, 0.9 * edge((end - 0.060 - t).abs() * 0.3 - 0.0005, 0.0009));
                    }
                    p
                }
                Spot::Lining => p,
            };
            folds.on(p, s)
        });
        let mesh = self.top_mesh(&m, false);
        *self.bench.worn.borrow_mut() = Some(crate::fit::Worn::new(&mesh));
        // Under it a top is seen only where it stands open, and beyond its sleeves.
        let arm = |p: Vec3| (p.x.abs() - joint.x) / f.arm_length();
        let seen = |p: Vec3| {
            let s = f.share(p.y);
            let t = arm(p);
            if t > 0.02 && s > 0.80 {
                return vest || t > end - 0.030;
            }
            if vest && s > 0.80 && p.x.abs() > 0.80 * joint.x {
                return true;
            }
            s < low + 0.004 || (p.z > f.g(-0.012) && form.angle(p.x, p.y).abs() < open(s) + 0.13) || self.neckline(p, 0.0540, 0.9400, 0.9530, 2.2) < f.g(0.004)
        };
        Self::hide(out, &["top", "shirt", "border", "pocket", "flaps", "buttons", "ribbon"], seen);
        Self::hide(out, &["ruffles"], |p| seen(p) || f.share(p.y) < self.band());
        if vest {
            Self::hide(out, &["tie"], |p| open(f.share(p.y)) > 0.04);
        }
        // The band of trousers would push through where the cloth over it moves.
        Self::hide(out, &["trousers"], |p| seen(p) || f.share(p.y) < low + 0.030);
        for p in out.iter_mut().filter(|p| p.name == "trousers") {
            Self::tuck(&mut p.mesh, &form, |p| if seen(p) && f.share(p.y) > low + 0.004 { 0.0 } else { ramp(low - 0.040, low - 0.018, f.share(p.y)) });
        }
        for p in out.iter_mut().filter(|p| p.name == "pocket") {
            Self::tuck(&mut p.mesh, &form, |p| ramp(-0.06, 0.03, form.angle(p.x, p.y).abs() - open(f.share(p.y))));
        }
        out.push(Piece { name: if life { "life_vest" } else if vest { "vest" } else { "jacket" }, mesh, image, double_sided: true });
        self.over_trims(out, k, &form, &open, &brim);
    }

    /// How far from the middle the clothes reach that lie under a layer, by angle and height.
    fn beneath(&self, c: &super::Cut) -> impl Fn(f64, f64) -> f64 + '_ {
        let (f, o) = (self.fig, self.outfit);
        let worn = matches!(o.top, Top::Tunic | Top::Gown | Top::Tabard | Top::None);
        let top = if worn { None } else { self.form(c).4 };
        let skirt = (matches!(o.bottom, Bottom::Skirt | Bottom::Sarong) && (!worn || o.top == Top::None)).then(|| if o.bottom == Bottom::Sarong { (self.sarong_cover(), 1.09) } else if o.smooth { (self.smooth_cover(), 1.0 + 1.4 * self.smooth_folds().1) } else { (self.pleated(), 1.0) });
        let mut seat = f.torso(0.0082);
        seat.0.iter_mut().for_each(|r| r[1] += 0.002);
        let seat = crate::drape::Cover::of(f, &seat);
        let (hem, band) = (c.hem, self.band());
        move |a: f64, s: f64| {
            let y = f.y(s);
            let mut far = if s > hem - 0.004 { top.as_ref().map_or(0.0, |t| t.far(a, y)) } else { 0.0 };
            if s < band + 0.004 {
                far = far.max(match (&skirt, o.bottom) {
                    (Some((c, more)), _) => c.far(a, y) * more,
                    (None, Bottom::Pants | Bottom::Shorts) => seat.far(a, y),
                    _ => 0.0,
                });
            }
            far
        }
    }

    /// Collar, pockets and buttons of a jacket.
    fn over_trims(&self, out: &mut Vec<Piece>, k: &Layer, form: &Form, open: &dyn Fn(f64) -> f64, brim: &[Vec3]) {
        let (f, o) = (self.fig, self.outfit);
        let (base, dark) = (k.color, shade_of(k.color));
        // A hood of its own leaves no room for a collar.
        if o.top != Top::Hoodie {
            match k.kind {
                Over::Bomber | Over::Varsity if brim.len() > 4 => {
                    // A band of ribs that stands up from the edge at the neck and leans in to it.
                    let long: Vec<f64> = brim.windows(2).fold(vec![0.0], |mut a, w| { a.push(a[a.len() - 1] + (w[1] - w[0]).len()); a });
                    let mut line: Vec<Vec3> = (0..=28).map(|i| { let d = long[long.len() - 1] * f64::from(i) / 28.0; let i = long.windows(2).position(|w| d <= w[1]).unwrap_or(long.len() - 2); brim[i].lerp(brim[i + 1], ((d - long[i]) / (long[i + 1] - long[i]).max(1e-9)).clamp(0.0, 1.0)) }).collect();
                    for _ in 0..3 {
                        for i in 1..line.len() - 1 {
                            line[i] = line[i] * 0.5 + (line[i - 1] + line[i + 1]) * 0.25;
                        }
                    }
                    let tall = f.g(0.030);
                    let rows: Vec<Vec<Vec3>> = (0..=6)
                        .map(|j| {
                            let t = f64::from(j) / 6.0;
                            line.iter().enumerate().map(|(i, q)| {
                                let d = v(q.x, 0.0, q.z - f.g(-0.022)).normalized();
                                // Lower where it ends in front.
                                let high = tall * mix(0.62, 1.0, ramp(0.0, 9.0, i as f64));
                                *q + Vec3::Y * (high * (1.30 * t - 0.30)) + d * (0.0068 + 0.0030 * (PI * t).sin() - 0.0135 * t)
                            }).collect()
                        })
                        .collect();
                    let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 28.0, j as f32 / 6.0]);
                    m.thicken(0.0030);
                    let mut m = m.both_sides();
                    self.weigh(&mut m);
                    self.steady(&mut m);
                    let ribs = if k.kind == Over::Varsity { base } else { times(base, 0.82) };
                    out.push(Piece { name: "collar", mesh: m, image: Image::paint(1024, 64, |u, w| {
                        let p = rib(ribs, shade_of(ribs), u * 34.0);
                        if k.kind == Over::Varsity { mix3(p, k.trim, edge((w - 0.62).abs() - 0.07, 0.03)) } else { p }
                    }), double_sided: true });
                }
                Over::Denim => {
                    let outer = [[28.0, 0.884], [40.0, 0.918], [62.0, 0.944], [92.0, 0.953], [135.0, 0.951], [180.0, 0.950]];
                    let inner = [[21.0, 0.944], [27.0, 0.952], [52.0, 0.970], [90.0, 0.977], [135.0, 0.980], [180.0, 0.981]];
                    let m = self.strip(form, &outer, &inner, 26, |i, j| 0.0060 + 0.0060 * (PI * j).sin() + 0.0035 * (1.0 - i) * (1.0 - j));
                    let thread = mix3(hex(0xd9a558), base, 0.15);
                    out.push(Piece { name: "collar", mesh: m, image: Image::paint(512, 64, |u, w| mix3(mix3(base, dark, 0.4 * edge((w - 0.5).abs() - 0.2, 0.4)), thread, 0.9 * edge((w - 0.13).abs() - 0.012, 0.02) * f64::from(u8::from((u * 60.0).fract() < 0.66)))), double_sided: true });
                }
                Over::Camp | Over::CampShut => {
                    // Lies flat, with a notch where it meets the front.
                    let (outer, inner) = if k.kind == Over::Camp {
                        ([[33.0, 0.868], [47.0, 0.897], [43.0, 0.908], [56.0, 0.918], [76.0, 0.941], [102.0, 0.948], [135.0, 0.947], [180.0, 0.946]], [[23.5, 0.872], [25.0, 0.898], [26.0, 0.918], [29.0, 0.936], [54.0, 0.960], [92.0, 0.968], [135.0, 0.971], [180.0, 0.972]])
                    } else {
                        ([[4.0, 0.866], [31.0, 0.892], [28.0, 0.903], [46.0, 0.914], [70.0, 0.940], [100.0, 0.948], [135.0, 0.947], [180.0, 0.946]], [[1.0, 0.872], [10.0, 0.892], [16.0, 0.910], [25.0, 0.932], [52.0, 0.959], [92.0, 0.968], [135.0, 0.971], [180.0, 0.972]])
                    };
                    let m = self.strip(form, &outer, &inner, 40, |_, j| 0.0052 + 0.0042 * (PI * j).sin() + 0.0022 * (1.0 - j));
                    let ink = k.ink.unwrap_or(super::weave::ink_for(k.weave, base));
                    out.push(Piece { name: "collar", mesh: m, image: Image::paint(1024, 128, |u, w| {
                        let p = if k.weave == super::Weave::Plain { base } else { super::weave::woven(k.weave, [u * 0.32, 0.4 + w * 0.045], base, ink) };
                        let p = mix3(p, dark, 0.7 * edge((w - 0.09).abs() - 0.012, 0.02));
                        mix3(p, times(base, 0.55), 0.55 * edge((u - 0.262).abs() - 0.003, 0.004) * f64::from(u8::from(w < 0.62)))
                    }), double_sided: true });
                }
                _ => {}
            }
        }
        // Patches on the chest or over the hips.
        let patch = |x: f64, y: f64, half: [f64; 2], off: f64, flap: bool| {
            let mut all = Mesh::default();
            for side in [1.0, -1.0] {
                let rows: Vec<Vec<[f64; 2]>> = (0..=5)
                    .map(|j| {
                        let t = f64::from(j) / 5.0;
                        let s = mix(y - half[1], y + half[1], t);
                        (0..=6).map(|i| { let q = f64::from(i) / 3.0 - 1.0; let s = if flap && j == 0 { s - 0.0040 * (1.0 - q.abs()) } else { s }; [form.angle(f.g(x * side + half[0] * q), f.y(s)), s] }).collect()
                    })
                    .collect();
                all.append(&self.drape(form, &rows, |_, j| off + if flap { 0.0022 * (1.0 - j) } else { 0.0020 * (PI * j).sin() }));
            }
            all
        };
        let sewn = |c: Rgb| Image::paint(96, 96, move |u, w| mix3(c, shade_of(c), 0.9 * edge(((u - 0.5).abs() - 0.42).abs().min((w - 0.09).abs()) - 0.012, 0.02)));
        match k.kind {
            Over::Denim => {
                out.push(Piece { name: "pocket", mesh: patch(0.060, 0.846, [0.0195, 0.0190], 0.0020, false), image: sewn(base), double_sided: true });
                out.push(Piece { name: "flaps", mesh: patch(0.060, 0.866, [0.0210, 0.0070], 0.0050, true), image: sewn(base), double_sided: true });
            }
            Over::Cardigan => out.push(Piece { name: "pocket", mesh: patch(0.066, k.hem + 0.060, [0.0230, 0.0260], 0.0022, false), image: sewn(base), double_sided: true }),
            Over::Camp | Over::CampShut if k.weave == super::Weave::Plain => {
                // One pocket, at the left.
                let mut m = patch(0.056, 0.838, [0.0195, 0.0205], 0.0018, false);
                m.quads.retain(|q| q.iter().all(|i| m.pos[*i as usize].x > 0.0));
                out.push(Piece { name: "pocket", mesh: m, image: sewn(base), double_sided: true });
            }
            _ => {}
        }
        if k.kind == Over::Life {
            // Two straps go all the way round, each with a buckle in front.
            let (mut straps, mut buckles) = (Mesh::default(), Mesh::default());
            for s in STRAPS {
                let rows: Vec<Vec<[f64; 2]>> = [-1.0, 0.0, 1.0].iter().map(|j| (0..=72).map(|i| [PI * (f64::from(i) / 36.0 - 1.0), s + 0.0072 * j]).collect()).collect();
                straps.append(&self.drape(form, &rows, |_, _| 0.0052));
                let rows: Vec<Vec<[f64; 2]>> = (0..=6).map(|j| (0..=8).map(|i| [0.135 * (f64::from(i) / 4.0 - 1.0), s + 0.0112 * (f64::from(j) / 3.0 - 1.0)]).collect()).collect();
                buckles.append(&self.drape(form, &rows, |i, j| 0.0050 + 0.0085 * ((1.0 - (2.0 * i - 1.0).abs().powi(6)) * (1.0 - (2.0 * j - 1.0).abs().powi(6))).max(0.0).sqrt()));
            }
            for m in [&mut straps, &mut buckles] { m.smooth_normals(); self.weigh(m) }
            let c = k.trim;
            out.push(Piece { name: "belt", mesh: straps, image: Image::paint(512, 32, move |u, w| super::seam(super::seam(c, (w - 0.12) * 0.022, u * 0.9, true), (0.88 - w) * 0.022, u * 0.9, true)), double_sided: true });
            out.push(Piece { name: "buckle", mesh: buckles, image: Image::paint(64, 64, |u, w| mix3(hex(0xf6f8fb), hex(0x9aa3b4), 0.9 * edge(((u - 0.5).abs() - 0.30).abs() - 0.02, 0.02) * edge((w - 0.5).abs() - 0.36, 0.02))), double_sided: true });
        }
        // Buttons run down one edge, or close a waistcoat.
        let (many, r, c) = match k.kind { Over::Denim => (5, 0.0046, hex(0xc8a468)), Over::Cardigan => (5, 0.0058, mix3(k.trim, [1.0; 3], 0.45)), Over::Vest => (4, 0.0050, k.trim), Over::Camp | Over::CampShut => (5, 0.0042, k.trim), _ => return };
        let mut m = Mesh::default();
        for i in 0..many {
            let t = f64::from(i) / f64::from(many - 1);
            let s = match k.kind { Over::Vest => mix(k.hem + 0.022, 0.800, t), Over::Cardigan => mix(k.hem + 0.020, 0.835, t), Over::Camp | Over::CampShut => mix(k.hem + 0.026, 0.856, t), _ => mix(k.hem + 0.014, 0.925, t) };
            let a = if matches!(k.kind, Over::Vest | Over::CampShut) { 0.02 } else { open(s) + 0.055 };
            let y = f.y(s);
            let (at, off) = (form.off(a, y, 0.0036), form.off(a, y, 0.0140));
            m.append(&Self::button(at, (off - at).normalized(), r * f.shape.height));
        }
        self.weigh(&mut m);
        out.push(Piece { name: "buttons", mesh: m, image: Image::flat(c), double_sided: true });
    }

    /// A yoke over the shoulders with a wide sheet that falls from it behind, and a clasp in front.
    fn cape(&self, out: &mut Vec<Piece>, k: &Cape) {
        let (f, o) = (self.fig, self.outfit);
        let thick = 0.0105 + self.cut().ease + if o.layer.is_some() { 0.0120 } else { 0.0 } + if o.coat.is_some() { 0.0200 } else { 0.0 } + if o.belt.is_some() || o.trims.iter().any(|t| t.kind == super::Kind::Sash) { 0.0060 } else { 0.0 };
        let (base, trim) = (k.color, k.trim);
        let form = self.hung(thick, 0.90);
        // Its edge runs from the throat over the front of the shoulders to the back.
        // Under the arms there is nothing of it.
        let low = |way: f64| mix(0.862, 0.912, ramp(1.10, 1.30, way) * ramp(1.88, 1.62, way));
        let open = |s: f64| 0.16 + 1.05 * ramp(0.948, 0.886, s).raised(1.35) + 0.75 * ramp(0.928, 0.952, s);
        let end = 0.115;
        let puff = if o.puff > 0.0 { 0.6 * f.g(0.041) * o.puff } else { 0.0 };
        let mut m = self.lifted(0.846, thick, end, &form, &[], false, |t, round| thick + 0.0060 + puff * ramp(-0.10, 0.10, t) * (0.7 + 0.3 * round.y));
        let joint = f.shoulder();
        m.cut(|p| (p.share - low(p.way)) * 1.5 + 0.5 * ramp(0.0, 0.05, p.arm));
        m.cut(|p| end - p.arm - 0.13 * ramp(-0.10, -0.75, (p.skin.y - joint.y) / f.g(0.030)) * ramp(0.0, 0.045, p.arm));
        m.cut(|p| self.neckline(p.at, 0.0620, 0.9400, 0.9500, 2.2));
        m.cut(|p| if p.skin.x > 0.45 * joint.x { 1.0 } else { p.way - open(p.share) });
        // From the clasp the edge runs over the front of the shoulder to the arm in one line.
        let end_at = f.share(joint.y);
        let edge_of = [[0.25, 0.9250], [0.60, 0.9180], [0.95, end_at + 0.002], [1.20, end_at - 0.006], [1.60, end_at - 0.016]];
        m.cut(|p| mix(0.05, f.share(p.skin.y) - super::lookup(&edge_of, p.skin.x / joint.x)[1], ramp(joint.z - f.g(0.016), joint.z + f.g(0.002), p.skin.z)));
        m.even_edge(10, |p| p.arm < 0.2);
        m.hem(0.0045, |_| 0.014);
        let folds = self.top_of(self.fabric(3));
        out.push(Piece {
            name: "cape_yoke",
            mesh: self.top_mesh(&m, false),
            image: Image::paint(FINE, FINE, |u, w| {
                let s = spot(u, w);
                folds.on(if let Spot::Torso(a, y) = s { mix3(base, trim, edge((a.abs() - open(y)) * 0.115 - 0.0080, 0.0015)) } else { base }, s)
            }),
            double_sided: true,
        });
        // The sheet: narrow behind the arms, wide at the hem.
        let hang = self.hang(&form, k.hem, [0.06, 0.13 * k.flare, 0.20 * k.flare], 0.0);
        // It falls over whatever skirt is there.
        let under: Vec<Vec3> = out.iter().filter(|p| matches!(p.name, "skirt" | "ruffles")).flat_map(|p| p.mesh.pos.iter().copied()).filter(|p| p.y < f.y(0.70)).collect();
        let mut hang = hang.cover;
        if !under.is_empty() { hang = hang.clears(under.into_iter(), 0.012).even(10, [f.y(0.03), f.y(0.80)]) }
        let top = 0.888;
        let wide = |s: f64| mix(1.16, 1.42, smooth((top - s) / (top - k.hem)));
        let (nj, ni) = (17, 50);
        let rows: Vec<Vec<Vec3>> = (0..=nj)
            .map(|j| {
                let s = mix(k.hem, top, f64::from(j) / f64::from(nj));
                let down = ((top - s) / (top - k.hem)).clamp(0.0, 1.0);
                (0..=ni)
                    .map(|i| {
                        let t = f64::from(i) / f64::from(ni) * 2.0 - 1.0;
                        let a = PI + t * wide(s);
                        let fold = (t * 5.5 * PI + 0.7 * (t * 7.0).sin()).cos();
                        let deep = f.g(0.004 + 0.018 * down.raised(0.8)) * k.flare;
                        let p = hang.at(a, f.y(s));
                        p + v(a.sin(), 0.0, a.cos()) * (mix(-0.0055, 0.004, ramp(0.0, 0.07, down)) + deep * (0.45 + 0.55 * fold) * ramp(0.0, 0.10, down)) - Vec3::Y * (f.g(0.006) * down * fold)
                    })
                    .collect()
            })
            .collect();
        let mut m = Mesh::grid(&rows, |j, i| [(i as f64 / f64::from(ni)) as f32, (0.5 + 0.5 * j as f64 / f64::from(nj)) as f32]);
        let n = m.uv.len();
        m.thicken(0.0045);
        // The side towards the back has the colour of the lining.
        m.uv[n..].iter_mut().for_each(|u| u[1] = 0.5 - (u[1] - 0.5) - 0.001);
        self.fall_behind(&mut m, top);
        let folds = self.flat_of(self.fabric(3), [0.45, (top - k.hem).max(0.1)]).laid(super::Lay::Halves);
        out.push(Piece {
            name: "cape",
            mesh: m,
            image: Image::paint(1024, 1024, |_, w| {
                let (inside, h) = (w < 0.5, (w - 0.5).abs() * 2.0);
                let p = folds.on(if inside { trim } else { base });
                if inside { p } else { mix3(p, trim, edge(h - 0.012, 0.004)) }
            }),
            double_sided: true,
        });
        // Two studs and a cord between them.
        let y = f.y(0.926);
        let mut m = Mesh::default();
        let a = open(0.926) + 0.10;
        let at = |a: f64, off: f64| form.off(a, y, off);
        for side in [1.0, -1.0] {
            let (p, q) = (at(side * a, 0.0050), at(side * a, 0.0150));
            m.append(&Self::button(p, (q - p).normalized(), 0.0085 * f.shape.height));
        }
        let line: Vec<Vec3> = (0..=12).map(|i| { let t = f64::from(i) / 6.0 - 1.0; at(t * a, 0.0075) - Vec3::Y * (f.g(0.012) * (1.0 - t * t)) }).collect();
        m.append(&super::cord(&line, |_| 0.0022));
        self.steady(&mut m);
        out.push(Piece { name: "clasp", mesh: m, image: Image::flat(mix3(trim, hex(0xe3b84a), 0.70)), double_sided: true });
    }

    /// Hangs on the back: from the chest down over the spine to the hips, and a leg that steps back
    /// takes a little of it along.
    fn fall_behind(&self, m: &mut Mesh, top: f64) {
        let f = self.fig;
        let id = |n: &str| self.bones.iter().position(|b| b.name == n).expect("bone") as u8;
        let ids = ["upperChest", "chest", "spine", "hips", "leftUpperLeg", "rightUpperLeg"].map(id);
        m.paint_skin(|p| {
            let s = f.share(p.y);
            // All of it hangs from the shoulders; lower down it lies on what is there.
            let own = ramp(top - 0.05, 0.62, s);
            let leg = 0.55 * ramp(0.58, 0.40, s);
            let l = ramp(-0.10, 0.10, p.x / f.girth);
            let rest = 1.0 - leg;
            crate::body::pack(vec![(ids[0], rest * (1.0 - own)), (ids[1], rest * own * 0.35 * (1.0 - own)), (ids[2], rest * own * 0.65 * (1.0 - own)), (ids[3], rest * own * own + 0.0001), (ids[4], leg * l), (ids[5], leg * (1.0 - l))])
        });
    }

    /// A bib and a wide panel over the skirt, held by straps and tied behind; its edge is a ruffle.
    fn apron(&self, out: &mut Vec<Piece>, k: &Apron) {
        let (f, o) = (self.fig, self.outfit);
        let c = self.cut();
        // It is tied last, over a jacket too.
        let jacket = self.bench.jacket.borrow().clone();
        let form = if let Some((j, ..)) = &jacket { j.clone() } else if matches!(o.top, Top::Tunic | Top::Gown | Top::Tabard | Top::None) { f.torso(0.0120) } else { self.form(&c) };
        let band = self.band();
        let skirt = self.over_skirt();
        let crossed = o.top == Top::Kimono;
        let own = !self.tucked() && !matches!(o.top, Top::Tunic | Top::Gown | Top::Tabard | Top::None | Top::Kimono);
        let over = jacket.as_ref().map(|j| j.1).or(own.then_some(c.hem)).filter(|low| *low < band - 0.01);
        let more = if o.trims.iter().any(|t| t.at == super::Place::Tiers) { f.g(0.017) } else { 0.0 };
        let legs = self.hang(&self.hung(0.0140, 0.45), k.hem, [0.06, 0.08, 0.05], 0.0);
        let on = |a: f64, s: f64, off: f64| -> Vec3 {
            let y = f.y(s);
            let round = v(a.sin(), 0.0, a.cos());
            if s >= band {
                return form.off(a, y, off + if crossed { 0.0095 * ramp(0.770, 0.800, s) - 0.003 * ramp(0.775, 0.765, s) } else { 0.0 });
            }
            let p = match &skirt { Some(at) => at(a, s.max(o.hem)) - Vec3::Y * (f.y(s.max(o.hem)) - y).max(0.0), None => legs.cover.at(a, y) };
            // From the hem of a jacket, or of a top that is worn over the band, it falls straight down.
            let p = match over {
                Some(low) => { let (q, far) = (form.at(a, y.max(f.y(low))), |p: Vec3| v(p.x, 0.0, p.z).len()); let q = v(q.x, p.y, q.z); if far(q) > far(p) { p.lerp(q, ramp(low - 0.16, low - 0.01, s)) } else { p } }
                None => p,
            };
            // The broad belt of a kimono holds it.
            let off = if crossed { off - 0.007 * ramp(band - 0.028, band - 0.010, s) } else { off };
            p + round * (off + more * ramp(band - 0.02, band - 0.06, s))
        };
        let hem = if o.bottom == Bottom::Skirt { k.hem.max(o.hem + 0.012) } else { k.hem };
        // The panel is round at its lower corners.
        let half = |s: f64| { let t = ((s - hem) / (0.30 * (band - hem))).clamp(0.0, 1.0); 0.98 * (1.0 - (1.0 - t).powi(2)).max(0.10).sqrt().max(0.42) };
        let grid = |low: f64, high: f64, wide: &dyn Fn(f64) -> f64, nj: i32, ni: i32, off: f64| {
            // Closer rows where the corners of the panel are round.
            let share = |j: i32| (f64::from(j) / f64::from(nj)).raised(if off > 0.0059 { 1.7 } else { 1.0 });
            let rows: Vec<Vec<Vec3>> = (0..=nj).map(|j| { let s = mix(low, high, share(j)); (0..=ni).map(|i| on((f64::from(i) / f64::from(ni) * 2.0 - 1.0) * wide(s), s, off)).collect() }).collect();
            let mut m = Mesh::grid(&rows, |j, i| [(i as f64 / f64::from(ni)) as f32, share(j as i32) as f32]);
            m.thicken(0.0020);
            m
        };
        let cloth = |size: [f64; 2]| { let folds = self.flat_of(self.fabric(3), size); Image::paint(1024, 1024, move |u, w| { let p = folds.on(k.color); let d = (0.5 - (u - 0.5).abs()).min(1.0 - w).min(w); super::seam(p, (d - 0.030) * size[0], if (u - 0.5).abs() > 0.4 { w * size[1] } else { u * size[0] }, true) }) };
        let mut m = grid(hem, band + 0.004, &half, 22, 28, 0.0060);
        if skirt.is_some() { self.bind_skirt(&mut m, band) } else { self.weigh_skirt(&mut m, band) }
        out.push(Piece { name: "apron", mesh: m, image: cloth([0.22, (band - hem).max(0.08)]), double_sided: true });
        let bib = |s: f64| form.angle(f.g(mix(0.050, 0.0545, ramp(band, 0.862, s))), f.y(s));
        let top = if f.whole() { 0.868 } else { 0.872 };
        let mut m = grid(band - 0.004, top, &bib, 8, 14, 0.0058);
        self.weigh(&mut m);
        out.push(Piece { name: "apron_bib", mesh: m, image: cloth([0.10, 0.15]), double_sided: true });
        // Buttons and pockets under it would come through.
        Self::hide(out, &["buttons", "pocket", "flaps", "collar"], |p| { let s = f.share(p.y); p.z < 0.0 || s > top - 0.004 || form.angle(p.x, p.y).abs() > if s > band { bib(s) } else { half(s) } - 0.03 });
        // The end of a crossed collar would stick out beside it.
        if crossed { Self::hide(out, &["collar"], |p| p.z < 0.0 || f.share(p.y) > top + 0.010) }
        // Straps over the shoulders to the back, with ruffles along them.
        let ease = jacket.as_ref().map_or(c.ease, |j| j.2);
        let net = self.lifted(0.80, ease + 0.0030, 0.02, &form, &[], true, |_, _| ease + 0.0060);
        let line = |x: f64| -> Vec<Seam> {
            // Along the shoulder, seen from above: up the front, over, and down the back.
            let from = f.g(x);
            let near = |goal: Vec3| net.points.iter().filter(|p| p.arm < 0.05).min_by(|a, b| (a.at - goal).len().total_cmp(&(b.at - goal).len())).map_or((goal, Vec3::Y), |p| (p.at, p.out));
            (0..=30)
                .map(|i| {
                    let t = f64::from(i) / 30.0;
                    let ang = mix(-0.15, PI + 0.15, t);
                    let up = f.y(0.905) + f.g(0.030) * ang.sin().max(-0.5);
                    let goal = if t < 0.30 { form.off(form.angle(from, f.y(mix(top - 0.004, 0.930, t / 0.30))), f.y(mix(top - 0.004, 0.930, t / 0.30)), 0.0040) } else if t > 0.62 { let s = mix(0.930, 0.790, (t - 0.62) / 0.38); let a = PI - form.angle(mix(from, 0.4 * from, (t - 0.62) / 0.38), f.y(s)); form.off(a, f.y(s), 0.0040) } else { v(from, up, mix(f.g(0.030), f.g(-0.070), (t - 0.30) / 0.32)) };
                    let (p, n) = if (0.24..0.70).contains(&t) { let (p, n) = near(goal); (v(from.max(p.x * 0.5 + from * 0.5), p.y + 0.0050, p.z), n) } else { (goal, v(0.0, 0.0, if t < 0.5 { 1.0 } else { -1.0 })) };
                    [p, Vec3::X, n.normalized()]
                })
                .collect()
        };
        let mut path = line(0.046);
        // Drawn even, or it would step from point to point.
        for _ in 0..6 {
            for i in 1..path.len() - 1 {
                path[i][0] = path[i][0] * 0.5 + (path[i - 1][0] + path[i + 1][0]) * 0.25;
                path[i][2] = (path[i][2] * 0.5 + (path[i - 1][2] + path[i + 1][2]) * 0.25).normalized();
            }
        }
        let strap: Vec<Vec<Vec3>> = [-1.0, 0.0, 1.0].iter().map(|k| path.iter().map(|[p, _, n]| *p + Vec3::X * (0.0095 * k) + *n * (0.0030 + 0.0010 * (1.0 - k * k))).collect()).collect();
        let mut m = Mesh::grid(&strap, |j, i| [i as f32 / 30.0, j as f32 / 2.0]);
        m.thicken(0.0018);
        let other = m.mirrored();
        m.append(&other);
        self.weigh(&mut m);
        out.push(Piece { name: "apron_straps", mesh: m, image: Image::flat(k.color), double_sided: true });
        let seam: Vec<Seam> = path.iter().map(|[p, _, n]| [*p + Vec3::X * 0.0080 + *n * 0.0030, (Vec3::X - *n * n.x + *n * 0.45).normalized(), *n]).collect();
        self.frill(out, &seam, f.g(0.030), k.trim, true, false);
        // Under a cape or a coat there is no room for its bow.
        if !crossed { self.sash(out, &super::Trim { kind: super::Kind::Sash, at: if o.cape.is_some() || o.coat.is_some() { super::Place::Plain } else { super::Place::Back }, color: k.color, size: 0.80 }, &form) }
        // The ruffle round the panel.
        let edge_of: Vec<Seam> = (0..=60)
            .map(|i| {
                // From the band down one side, along the hem to the middle.
                let t = f64::from(i) / 60.0;
                let (a, s) = if t < 0.60 { let s = mix(band - 0.004, hem, (t / 0.60).raised(0.8)); (half(s), s) } else { (mix(half(hem), 0.0, (t - 0.60) / 0.40), hem) };
                // It comes out from under the edge.
                let p = on(a * (1.0 - 0.045 * ramp(0.70, 0.55, t)), s + 0.003 * ramp(0.50, 0.64, t), 0.0048);
                let out = v(a.sin(), 0.0, a.cos());
                let side = v(a.cos(), 0.0, -a.sin());
                let turn = ramp(0.42, 0.64, t);
                [p, (side * (1.0 - turn) - Vec3::Y * (0.35 + turn)).normalized(), out]
            })
            .collect();
        self.frill(out, &edge_of, f.g(0.030), k.trim, true, true);
    }
}
