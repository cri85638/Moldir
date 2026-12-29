//! What is sewn onto clothes, each with a body of its own: ruffles, buttons, pockets, ribbons and a
//! sash with its bow.

use crate::mesh::Far;
use super::{bow, shade_of, Bottom, Cut, Piece, Tailor, Top};
use crate::body::{Form, LIMB};
use crate::mesh::{mix, ramp, smooth, v, Mesh};
use crate::paint::{edge, hash, mix3, noise, times, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ruffles,
    Buttons,
    Pockets,
    Ribbon,
    Sash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The end of skirt or top, and rows over all of a skirt.
    Hem,
    Tiers,
    Neck,
    Cuffs,
    Front,
    /// Two rows.
    Double,
    Chest,
    Waist,
    Hips,
    Back,
    Side,
    /// Without a bow.
    Plain,
}

/// Names of the places each kind goes to, the usual one first.
pub const PLACES: [(Kind, &[(&str, Place)]); 5] = [
    (Kind::Ruffles, &[("hem", Place::Hem), ("tiers", Place::Tiers), ("neck", Place::Neck), ("cuffs", Place::Cuffs), ("front", Place::Front)]),
    (Kind::Buttons, &[("front", Place::Front), ("double", Place::Double)]),
    (Kind::Pockets, &[("hips", Place::Hips), ("chest", Place::Chest)]),
    (Kind::Ribbon, &[("chest", Place::Chest), ("waist", Place::Waist), ("back", Place::Back), ("hem", Place::Hem)]),
    (Kind::Sash, &[("back", Place::Back), ("side", Place::Side), ("front", Place::Front), ("plain", Place::Plain)]),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trim {
    pub kind: Kind,
    pub at: Place,
    pub color: Rgb,
    pub size: f64,
}

impl Trim {
    /// Whether it is sewn on what is worn below the waist.
    pub fn below(&self, skirt: bool) -> bool {
        matches!((self.kind, self.at), (Kind::Ruffles, Place::Hem) | (Kind::Ribbon, Place::Hem) if skirt) || self.at == Place::Tiers
    }
}

/// A place on an edge: where it is, which way a ruffle falls from it, and the way off the cloth.
pub(super) type Seam = [Vec3; 3];

/// One line of a ruffle, gathered into folds. `wave` is the length of one of them along the edge.
struct Frill {
    wide: f64,
    wave: f64,
    deep: f64,
    /// Room under it at the seam.
    lift: f64,
    closed: bool,
}

impl Frill {
    fn mesh(&self, path: &[Seam]) -> Mesh {
        let far: Vec<f64> = path.windows(2).fold(vec![0.0], |mut a, w| { a.push(a[a.len() - 1] + (w[1][0] - w[0][0]).len()); a });
        let long = far[far.len() - 1];
        let waves = (long / self.wave).round().max(1.0);
        const STEPS: usize = 7;
        const ROWS: [f64; 5] = [0.0, 0.22, 0.50, 0.78, 1.0];
        let n = waves as usize * STEPS;
        let at = |d: f64| -> Seam {
            let i = far.windows(2).position(|w| d <= w[1]).unwrap_or(far.len() - 2);
            let f = ((d - far[i]) / (far[i + 1] - far[i]).max(1e-9)).clamp(0.0, 1.0);
            [path[i][0].lerp(path[i + 1][0], f), path[i][1].lerp(path[i + 1][1], f).normalized(), path[i][2].lerp(path[i + 1][2], f).normalized()]
        };
        let rows: Vec<Vec<Vec3>> = ROWS
            .iter()
            .map(|t| {
                (0..=n)
                    .map(|i| {
                        let d = long * i as f64 / n as f64;
                        let [p, down, out] = at(d);
                        let along = down.cross(out);
                        // No two folds are alike.
                        let fold = i as f64 / STEPS as f64;
                        let k = if self.closed && i == n { 0 } else { fold as i64 };
                        let own = 0.78 + 0.44 * hash(k * 17 + 5);
                        let (s, c) = (fold * 2.0 * PI).sin_cos();
                        let open = smooth(*t * 0.9 + 0.1) * own;
                        // The folds lie over a little to one side, which makes them full.
                        p + down * (self.wide * t * (1.0 - 0.05 * c * t)) + out * (self.lift + self.deep * (0.12 + open * (0.55 - 0.45 * c))) + along * (self.wave * 0.17 * s * open)
                    })
                    .collect()
            })
            .collect();
        let mut m = Mesh::grid(&rows, |j, i| [(i as f64 / STEPS as f64) as f32, (1.0 - ROWS[j]) as f32]);
        // Rows run down from the seam.
        m.quads.iter_mut().for_each(|q| q.reverse());
        m
    }
}

/// A ruffle for what is no cloth of a [`Tailor`]: along a line, `wide` and with folds `wave` long.
pub(crate) fn ruffle(path: &[[Vec3; 3]], wide: f64, wave: f64, deep: f64) -> Mesh {
    let mut m = Frill { wide, wave, deep, lift: 0.0, closed: false }.mesh(path);
    m.thicken(0.05 * wide);
    m
}

/// A ruffle: shade between the folds, gathers at the seam and a line at its edge.
pub(crate) fn frilled(c: Rgb) -> Image {
    // White cloth needs less of it.
    let bright = 0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    let (dark, light) = (mix3(shade_of(c), c, 0.45 * ramp(0.75, 0.95, bright)), mix3(c, [1.0; 3], 0.35));
    Image::paint(256, 128, move |u, w| {
        let deep = (u * 2.0 * PI).cos();
        let mut p = mix3(c, dark, 0.78 * ramp(0.35, 0.98, deep) * ramp(1.02, 0.55, w));
        p = mix3(p, dark, 0.85 * edge((noise(u * 9.0, 4) - 0.62) * -0.1, 0.03) * ramp(0.72, 0.98, w));
        p = mix3(p, light, 0.7 * edge((w - 0.055).abs() - 0.030, 0.02));
        mix3(p, times(dark, 0.80), 0.8 * edge((w - 0.115).abs() - 0.012, 0.015).max(edge(0.965 - w, 0.02)))
    })
}

impl Tailor<'_> {
    /// How far a sleeve stands off the arm, by how far down and in which direction.
    pub(super) fn sleeve_room(&self, c: &Cut, long: bool, t: f64, round: Vec3) -> f64 {
        let cuff = if long { ramp(c.sleeve - 0.047, c.sleeve - 0.040, t) } else { 0.0 };
        let flare = if long { 0.0 } else { 0.35 * c.sleeve_ease * (t / c.sleeve.max(0.05)).max(0.0) };
        let plain = mix(c.sleeve_ease * ramp(-0.12, 0.12, t) + flare + c.puff * ramp(0.35, 0.85, t) + 0.0015, 0.45 * c.sleeve_ease, cuff);
        let full = self.outfit.puff;
        if full <= 0.0 || c.sleeve < 0.12 {
            return plain;
        }
        // Gathered at the shoulder and into a band: full between them, more above than below. Long
        // ones are full over the wrist.
        let band = 0.050 / c.sleeve.max(0.25);
        let x = (t / c.sleeve).clamp(-0.2, 1.0);
        let body = if c.sleeve > 0.75 { ramp(0.10, 0.70, x) * ramp(1.0 - band, 1.0 - band - 0.10, x) } else { ramp(-0.16, 0.26, x) * ramp(1.0 - band, 1.0 - band - 0.24, x) };
        let turn = round.y.atan2(round.z);
        let gathers = 1.0 + 0.07 * (turn * 11.0 + 3.0 * (x * 4.0).sin()).sin() * body;
        let wide = self.fig.g(if c.sleeve > 0.75 { 0.030 } else { 0.041 }) * full;
        mix(plain, 0.0030, ramp(1.0 - band - 0.02, 1.0 - band, x)) + wide * body.raised(0.75) * (0.84 + 0.26 * round.y) * gathers
    }

    /// The outside of the skirt at an angle and a height.
    pub(super) fn skirt_face(&self) -> Option<Box<dyn Fn(f64, f64) -> Vec3 + '_>> {
        let (f, o) = (self.fig, self.outfit);
        if o.bottom != Bottom::Skirt || o.top == Top::Tabard || o.top == Top::Gown || o.top == Top::Tunic {
            return None;
        }
        if !o.smooth {
            let cover = self.pleated();
            return Some(Box::new(move |a, s| cover.at(a, f.y(s))));
        }
        Some(Box::new(self.smooth_face()))
    }

    /// Where something lies that is worn over the skirt: on its waves, not in them.
    pub(super) fn over_skirt(&self) -> Option<Box<dyn Fn(f64, f64) -> Vec3 + '_>> {
        let (f, o) = (self.fig, self.outfit);
        let face = self.skirt_face()?;
        if !o.smooth { return Some(face) }
        let (cover, deep, band) = (self.smooth_cover(), self.smooth_folds().1, self.band());
        Some(Box::new(move |a, s| {
            let down = ((0.600_f64.min(band - 0.010) - s) / (0.600 - o.hem).max(0.02)).clamp(0.0, 1.0).raised(0.75);
            cover.at(a, f.y(s)) + v(a.sin(), 0.0, a.cos()) * (cover.far(a, f.y(s)) * 0.9 * deep * down)
        }))
    }

    /// Everything sewn on. `neck` is the edge of the top at the neck, its left half from the front.
    pub(super) fn trims(&self, out: &mut Vec<Piece>) {
        let o = self.outfit;
        let below = |t: &Trim| t.below(matches!(o.bottom, Bottom::Skirt));
        if o.trims.is_empty() || o.top == Top::None && !o.trims.iter().any(below) {
            return;
        }
        let worn = matches!(o.top, Top::Tunic | Top::Gown | Top::Tabard);
        let c = self.cut();
        let form = if worn { self.fig.torso(0.012) } else { self.form(&c) };
        for t in o.trims.iter().filter(|t| o.top != Top::None || below(t)) {
            match t.kind {
                Kind::Ruffles => self.ruffles(out, t, &c, &form),
                Kind::Buttons => self.buttoned(out, t, &form),
                Kind::Pockets => self.pockets(out, t, &c, &form),
                Kind::Ribbon => self.ribbon(out, t, &form),
                Kind::Sash => self.sash(out, t, &form),
            }
        }
    }

    /// A ruffle along a line of the left half and, with `both`, the same on the right.
    pub(super) fn frill(&self, out: &mut Vec<Piece>, seam: &[Seam], wide: f64, c: Rgb, both: bool, skirt: bool) {
        let half = Frill { wide, wave: wide, deep: 0.28 * wide, lift: 0.0010, closed: false }.mesh(seam);
        let mut m = half.clone();
        if both {
            m.append(&half.mirrored());
        }
        m.smooth_normals();
        if skirt && self.outfit.bottom == Bottom::Skirt { self.bind_skirt(&mut m, self.band()) } else if skirt { self.weigh_skirt(&mut m, self.band()) } else { self.weigh(&mut m) }
        out.push(Piece { name: "ruffles", mesh: m, image: frilled(c), double_sided: true });
    }

    fn ruffles(&self, out: &mut Vec<Piece>, t: &Trim, c: &Cut, form: &Form) {
        let (f, o) = (self.fig, self.outfit);
        let wide = f.g(0.030) * t.size;
        let line = |closed: bool, lift: f64| Frill { wide, wave: f.g(0.030) * t.size.raised(0.6), deep: f.g(0.0085) * t.size.raised(0.7), lift, closed };
        let mut m = Mesh::default();
        let mut skirt = false;
        match t.at {
            Place::Hem | Place::Tiers => {
                let ring = |at: &dyn Fn(f64, f64) -> Vec3, s: f64| -> Vec<Seam> {
                    (0..=120)
                        .map(|i| {
                            let a = -2.0 * PI * f64::from(i) / 120.0;
                            let (p, over) = (at(a, s), at(a, s + 0.012));
                            let down = (p - over).normalized();
                            let flat = v(a.sin(), 0.0, a.cos());
                            [p, down, (flat - down * flat.dot(down)).normalized()]
                        })
                        .collect()
                };
                if let Some(at) = self.skirt_face() {
                    skirt = true;
                    let (band, tall) = (self.band(), f.y(self.band()) - f.y(o.hem));
                    // One under the hem, or as many as cover the skirt, the lowest first.
                    let rows = if t.at == Place::Tiers { ((tall / (0.92 * wide)).floor() as i32 - 1).clamp(1, 7) } else { 0 };
                    // A short skirt made of nothing else has them in two colours up to its band.
                    let mixed = t.at == Place::Tiers && o.rise > 0.0;
                    let rows = if mixed { (tall / (0.80 * wide)).round() as i32 - 1 } else { rows };
                    for k in 0..=rows {
                        let s = o.hem + 0.004 + (band - if mixed { 0.012 } else { 0.045 } - o.hem) * f64::from(k) / f64::from(if mixed { rows } else { rows + 1 }.max(1));
                        let one = line(true, 0.0012).mesh(&ring(&|a, s| at(a, s), s));
                        if mixed {
                            let mut one = one;
                            one.smooth_normals();
                            self.bind_skirt(&mut one, band);
                            out.push(Piece { name: "ruffles", mesh: one, image: frilled(if (rows - k) % 2 == 0 { o.bottom_color } else { t.color }), double_sided: true });
                            continue;
                        }
                        m.append(&one);
                    }
                } else if !matches!(o.top, Top::Tunic | Top::Gown | Top::Tabard) && !self.tucked() {
                    m.append(&line(true, 0.0010).mesh(&ring(&|a, s| form.at(a, f.y(s)), c.hem + 0.004)));
                }
            }
            Place::Neck => {
                let seam = self.bench.seams.borrow();
                if seam.len() > 3 {
                    let half = line(false, 0.0022).mesh(&seam);
                    m = half.clone();
                    m.append(&half.mirrored());
                }
            }
            Place::Cuffs => {
                if c.sleeve > 0.12 {
                    let long = c.sleeve > 0.75 && o.top != Top::Blazer;
                    let end = c.sleeve - 0.004;
                    let path: Vec<Seam> = (0..=2 * LIMB)
                        .map(|i| {
                            let k = i as f64 * 0.5;
                            let axis = f.shoulder();
                            let skin = f.arm(end, k, 0.0);
                            let round = v(0.0, skin.y - axis.y, skin.z - axis.z).normalized();
                            let p = f.arm(end, k, self.sleeve_room(c, long, end, round) + 0.0010);
                            [p, (Vec3::X + round * 0.42).normalized(), (round - Vec3::X * 0.42).normalized()]
                        })
                        .collect();
                    let half = Frill { wide: 0.85 * wide, ..line(true, 0.0) }.mesh(&path);
                    let mut half = half;
                    half.quads.iter_mut().for_each(|q| q.reverse());
                    m = half.clone();
                    m.append(&half.mirrored());
                }
            }
            _ => {
                // Down both sides of the front.
                let low = if self.tucked() || o.bottom == Bottom::Skirt { self.band() + 0.030 } else { 0.735 };
                let half: Vec<Seam> = (0..=24)
                    .map(|i| {
                        let y = f.y(mix(0.938, low, f64::from(i) / 24.0));
                        let a = form.angle(f.g(0.0055), y);
                        let p = form.off(a, y, 0.003);
                        let n = (form.off(a, y, 0.010) - p).normalized();
                        [p, (Vec3::X - n * n.x).normalized(), n]
                    })
                    .collect();
                let mut half = Frill { wide: 0.62 * wide, ..line(false, 0.0012) }.mesh(&half);
                half.quads.iter_mut().for_each(|q| q.reverse());
                m = half.clone();
                m.append(&half.mirrored());
            }
        }
        if m.pos.is_empty() {
            return;
        }
        m.smooth_normals();
        if skirt { self.bind_skirt(&mut m, self.band()) } else { self.weigh(&mut m) }
        out.push(Piece { name: "ruffles", mesh: m, image: frilled(t.color), double_sided: true });
    }

    /// A low dome with a raised rim, on `at` and facing `n`.
    pub(super) fn button(at: Vec3, n: Vec3, r: f64) -> Mesh {
        let x = Vec3::Y.cross(n).normalized();
        let up = n.cross(x).normalized();
        let rings: Vec<Vec<Vec3>> = [[1.0, -0.0040], [1.06, 0.0], [0.96, 0.0030], [0.74, 0.0032], [0.62, 0.0020], [0.02, 0.0024]]
            .iter()
            .map(|[k, h]| (0..16).map(|i| { let (s, c) = (f64::from(i) / 8.0 * PI).sin_cos(); at + x * (r * k * c) + up * (r * k * s) + n * *h }).collect())
            .collect();
        crate::mesh::tube(&rings, |u, j| [u as f32, j as f32 / 5.0], true, false)
    }

    fn buttoned(&self, out: &mut Vec<Piece>, t: &Trim, form: &Form) {
        let f = self.fig;
        let r = 0.0058 * f.shape.height * t.size;
        let low = if self.tucked() || self.outfit.bottom == Bottom::Skirt { self.band() + 0.035 } else { 0.690 };
        let high = if self.bench.seams.borrow().first().is_some_and(|s| f.share(s[0].y) < 0.92) { f.share(self.bench.seams.borrow()[0][0].y) - 0.018 } else { 0.925 };
        let many = ((high - low) / 0.040).round().max(2.0);
        let mut m = Mesh::default();
        for i in 0..=many as i32 {
            let y = f.y(mix(low, high, f64::from(i) / many));
            let wide = f.g(mix(0.020, 0.031, ramp(0.72, 0.90, f.share(y))));
            for x in if t.at == Place::Double { vec![wide, -wide] } else { vec![0.0] } {
                let a = form.angle(x, y);
                let (at, off) = (form.off(a, y, 0.0040), form.off(a, y, 0.014));
                m.append(&Self::button(at, (off - at).normalized(), r));
            }
        }
        self.weigh(&mut m);
        out.push(Piece { name: "buttons", mesh: m, image: Image::flat(t.color), double_sided: true });
    }

    /// Patches with a turned edge and a flap. On a skirt they lie on it, else on the front of the top.
    fn pockets(&self, out: &mut Vec<Piece>, t: &Trim, c: &Cut, form: &Form) {
        let f = self.fig;
        let chest = t.at == Place::Chest;
        let skirt = self.skirt_face().filter(|_| !chest && (self.tucked() || c.hem > 0.640));
        // Trousers alone have theirs already.
        if skirt.is_none() && !chest && c.hem > 0.672 {
            return;
        }
        let (mid, half) = if chest { ([0.034, 0.862], [0.0175, 0.0200]) } else if skirt.is_some() { ([0.052, self.band() - 0.098], [0.0260, 0.0310]) } else { ([0.046, c.hem + 0.048], [0.0250, 0.0270]) };
        let half = half.map(|h| h * t.size);
        let on = |x: f64, s: f64, off: f64| -> Vec3 {
            if let Some(at) = &skirt {
                let a = 0.62 + (x - mid[0]) / 0.115;
                let p = at(a, s);
                let (da, ds) = (at(a + 0.03, s) - at(a - 0.03, s), at(a, s + 0.006) - at(a, s - 0.006));
                return p + da.cross(ds).normalized() * off;
            }
            let y = f.y(s);
            form.off(form.angle(f.g(x), y), y, off)
        };
        let patch = |low: f64, high: f64, more: f64, off: &dyn Fn(f64, f64) -> f64| {
            let rows: Vec<Vec<Vec3>> = (0..=6)
                .map(|j| {
                    let t = f64::from(j) / 6.0;
                    (0..=8)
                        .map(|i| {
                            let x = f64::from(i) / 4.0 - 1.0;
                            // Lower corners are round.
                            let up = if low < mid[1] { 0.0035 * x.abs().powi(6) * (1.0 - t).powi(3) } else { 0.0 };
                            on(mid[0] + (half[0] + more) * x, mix(low, high, t) + up, off(x, t))
                        })
                        .collect()
                })
                .collect();
            let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 8.0, j as f32 / 6.0]);
            m.thicken(0.0022);
            m
        };
        let (low, high) = (mid[1] - half[1], mid[1] + half[1]);
        let mut m = patch(low, high, 0.0, &|x, t| 0.0030 + 0.0022 * (1.0 - x * x) * (PI * t).sin());
        let mut flap = patch(high - 0.0075, high + 0.0035, 0.0012, &|_, t| 0.0062 - 0.0020 * t);
        flap.uv.iter_mut().for_each(|u| u[1] = 1.0);
        m.append(&flap);
        let other = m.mirrored();
        m.append(&other);
        if skirt.is_some() { self.bind_skirt(&mut m, self.band()) } else { self.weigh(&mut m) }
        let (base, dark) = (t.color, shade_of(t.color));
        let image = Image::paint(128, 128, |u, w| mix3(base, dark, 0.9 * edge(((u - 0.5).abs() - 0.43).abs().min((w - 0.08).abs()) - 0.010, 0.02) * f64::from(u8::from(w < 0.9))));
        out.push(Piece { name: "pocket", mesh: m, image, double_sided: true });
    }

    /// A bow on `at` facing `n`, with two ends that hang from its knot along `falls`: where a place
    /// lies `t` of the way down on one side.
    pub(super) fn tied(at: Vec3, n: Vec3, r: f64, wide: f64, falls: &dyn Fn(f64, f64, f64) -> Vec3) -> Mesh {
        let x = Vec3::Y.cross(n).normalized();
        let up = n.cross(x);
        let mut m = bow(Vec3::ZERO, r).mapped(|p| at + x * p.x + up * p.y + n * p.z);
        for side in [1.0, -1.0] {
            const N: i32 = 12;
            let rows: Vec<Vec<Vec3>> = (0..=N)
                .map(|j| {
                    let t = 1.0 - f64::from(j) / f64::from(N);
                    (0..=4)
                        .map(|i| {
                            let k = f64::from(i) / 2.0 - 1.0;
                            // Cut off at a slant, wider towards the end.
                            let end = 0.10 * t.powi(6) * k * side;
                            falls(side, t + end, k * wide * mix(0.42, 1.0, ramp(0.0, 0.45, t)))
                        })
                        .collect()
                })
                .collect();
            let mut e = Mesh::grid(&rows, |j, i| [(0.02 + 0.025 * i as f64) as f32, j as f32 / N as f32]);
            e.thicken(0.0016);
            m.append(&e);
        }
        m
    }

    /// The colour of a bow with creases that fan out from its knot; its ends lie at the left.
    pub(super) fn tied_image(c: Rgb) -> Image {
        let dark = shade_of(c);
        Image::paint(256, 256, move |u, w| {
            if u < 0.13 {
                let x = (u - 0.02) / 0.10;
                return mix3(c, dark, 0.85 * edge((x - 0.62).abs() - 0.05, 0.12) * ramp(0.05, 0.4, w));
            }
            let x = (u - 0.5).abs() * 2.0;
            let crease = |k: f64| edge(((w - 0.5) - k * (x + 0.25)).abs() - 0.012 * (1.0 - x), 0.02);
            mix3(c, dark, 0.9 * crease(0.16).max(crease(-0.12)).max(crease(0.36)).max(crease(-0.34)) * (1.0 - ramp(0.45, 0.80, x)))
        })
    }

    fn ribbon(&self, out: &mut Vec<Piece>, t: &Trim, form: &Form) {
        let (f, o) = (self.fig, self.outfit);
        let size = f.g(if t.at == Place::Back { 0.066 } else if t.at == Place::Hem { 0.030 } else { 0.040 }) * t.size;
        let mut m = Mesh::default();
        let skirt = self.skirt_face();
        let low;
        let face = |a: f64, s: f64, off: f64| { let y = f.y(s); form.off(a, y, off) };
        let from = |p: Vec3, q: Vec3| (q - p).normalized();
        match t.at {
            Place::Hem => {
                let Some(at) = &skirt else { return };
                low = true;
                // Where a tier would be drawn up.
                let s = mix(o.hem, self.band(), 0.30);
                for a in [0.55, -0.55, 2.5, -2.5] {
                    let p = at(a, s);
                    let (da, ds) = (at(a + 0.03, s) - at(a - 0.03, s), at(a, s + 0.006) - at(a, s - 0.006));
                    let n = da.cross(ds).normalized();
                    let long = f.g(0.050) * t.size;
                    m.append(&Self::tied(p + n * 0.006, n, size, size * 0.24, &|side, t, k| { let a = a + (side * (0.10 + 0.55 * t) * size + k) / 0.24; at(a, s - long * t / f.shape.height) + n * 0.005 }));
                }
            }
            _ => {
                let (a, s) = match t.at { Place::Chest => (0.0, 0.892), Place::Back => (PI, self.band() + 0.012), _ => (0.0, self.band() + 0.012) };
                let p = face(a, s, 0.010);
                let n = from(face(a, s, 0.0), p);
                let long = f.g(if t.at == Place::Chest { 0.062 } else { 0.105 }) * t.size / f.shape.height;
                let over = |a: f64, s: f64| if let (Some(at), true) = (&skirt, s < self.band()) { let q = at(a, s); q + v(a.sin(), 0.0, a.cos()) * 0.007 } else { face(a, s, 0.007) };
                m.append(&Self::tied(p, n, size, size * 0.24, &|side, t, k| over(a + (side * (0.12 + 0.50 * t) * size + k) / f.g(0.115), s - 0.004 - long * t)));
                low = s - long < self.band() - 0.02;
            }
        }
        if low && skirt.is_some() { self.bind_skirt(&mut m, self.band()) } else { self.weigh(&mut m) }
        out.push(Piece { name: "ribbon", mesh: m, image: Self::tied_image(t.color), double_sided: true });
    }

    /// Cloth wound round the waist, tied behind, at the side or in front.
    pub(super) fn sash(&self, out: &mut Vec<Piece>, t: &Trim, form: &Form) {
        let f = self.fig;
        let band = self.band();
        let (low, high) = (band - 0.012 * t.size, band + 0.036 * t.size);
        let skirt = self.skirt_face();
        let wrap = (self.outfit.bottom == Bottom::Wrap).then(|| self.wrap_cover());
        let lies = |a: f64, s: f64, off: f64| -> Vec3 {
            let y = f.y(s);
            let p = form.at(a, y);
            // Over the band of a skirt as well, and over the wrap of a kimono.
            let q = skirt.as_ref().filter(|_| s < band).map(|at| at(a, s));
            let far = |p: Vec3| v(p.x, 0.0, p.z + f.g(0.025)).len();
            let mut p = q.filter(|q| far(*q) > far(p)).unwrap_or(p);
            if let Some(w) = &wrap {
                p = p.lerp(w.at(a, y) + v(a.sin(), 0.0, a.cos()) * 0.0085, ramp(band - 0.015, band - 0.040, s));
            }
            p + v(a.sin(), 0.0, a.cos()) * off
        };
        let rows: Vec<Vec<Vec3>> = (0..=6)
            .map(|j| {
                let t = f64::from(j) / 6.0;
                (0..=72).map(|i| lies(mix(-PI, PI, f64::from(i) / 72.0), mix(low, high, t), 0.0040 + 0.0030 * (PI * t).sin())).collect()
            })
            .collect();
        let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 72.0, j as f32 / 6.0]);
        m.thicken(0.0035);
        self.weigh(&mut m);
        let (c, dark) = (t.color, shade_of(t.color));
        let image = Image::paint(512, 64, |u, w| {
            // Drawn tight: long folds that run into each other.
            let fold = |at: f64, k: i64| edge((w - at - 0.07 * (noise(u * 9.0, k) - 0.5)).abs() - 0.012, 0.045);
            mix3(mix3(c, dark, 0.85 * fold(0.30, 3).max(fold(0.62, 7))), dark, 0.7 * edge(0.44 - (w - 0.5).abs(), 0.05))
        });
        out.push(Piece { name: "sash", mesh: m, image, double_sided: true });
        let a = match t.at { Place::Plain => return, Place::Front => 0.0, Place::Side => 0.95, _ => PI };
        let s = 0.5 * (low + high);
        // Clear of the wide sleeves that hang beside it.
        let p = lies(a, s, if wrap.is_some() { 0.034 } else { 0.012 });
        let n = v(a.sin(), 0.0, a.cos());
        // Between the wide sleeves of a kimono there is less room.
        let size = f.g(if wrap.is_some() { 0.056 } else if t.at == Place::Back { 0.082 } else { 0.050 }) * t.size;
        let hem = if skirt.is_some() { self.outfit.hem } else { 0.45 };
        let long = (0.55 * (band - hem)).clamp(0.05, 0.22);
        // Over rows of ruffles it lies further out.
        let more = if self.outfit.trims.iter().any(|t| t.at == Place::Tiers) { f.g(0.016) } else { 0.0 };
        let mut m = Self::tied(p, n, size, size * 0.27, &|side, t, k| lies(a + (side * (0.10 + 0.42 * t) * size + k) / f.g(0.125), s - 0.010 - long * t, 0.010 - 0.002 * t + more * ramp(0.0, 0.25, t)));
        if skirt.is_some() {
            self.bind_skirt(&mut m, band);
        } else if wrap.is_some() {
            self.weigh_skirt(&mut m, band);
        } else {
            self.weigh(&mut m);
        }
        out.push(Piece { name: "sash_bow", mesh: m, image: Self::tied_image(c), double_sided: true });
    }
}

/// The colour a trim takes that is given none: that of what it lies on, a step lighter or darker, so
/// that it shows.
pub fn beside(c: Rgb) -> Rgb {
    let bright = 0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    if bright > 0.55 { mix3(times(c, 0.82), [0.62, 0.52, 0.60], 0.10) } else { mix3(c, [1.0; 3], 0.30) }
}
