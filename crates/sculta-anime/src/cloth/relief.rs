//! Folds as they lie in cloth. They are not drawn as lines but modelled: every fold is a ridge with a
//! steep side and a flat one, laid from where the cloth is held to where it is free. Light from above
//! then finds the shade beside it, the bright back of it and the dark line at its foot, as on a
//! painted garment.

use super::Spot;
use crate::cache::made_once;
use crate::mesh::{mix, ramp, smooth, spline, Far};
use crate::paint::{hash, in_shade, lighter, mix3, tint, Rgb};
use std::sync::Arc;

/// Where light comes from: high, a little from one side, and from in front.
const LIGHT: [f64; 3] = [-0.34, 0.72, 0.60];

/// What kind of cloth it is: how wide its folds are, how high they stand, how many there are and how
/// crisp their edges look.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fabric {
    pub wide: f64,
    pub high: f64,
    pub many: f64,
    pub crisp: f64,
}

impl Fabric {
    /// Thin cotton, as of shirts.
    pub const COTTON: Self = Self { wide: 0.90, high: 1.0, many: 1.0, crisp: 0.75 };
    /// Soft and heavy, as of hooded tops.
    pub const FLEECE: Self = Self { wide: 1.45, high: 1.15, many: 0.75, crisp: 0.45 };
    /// Knitted.
    pub const KNIT: Self = Self { wide: 1.30, high: 0.95, many: 0.80, crisp: 0.40 };
    /// Firm, as of jackets.
    pub const WOOL: Self = Self { wide: 1.25, high: 0.85, many: 0.62, crisp: 0.70 };
    /// Trousers of a firm weave.
    pub const TWILL: Self = Self { wide: 1.05, high: 1.0, many: 1.0, crisp: 0.70 };
}

/// What the folds of a top depend on, in the measures of its picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drape {
    /// Tells garments apart, so that no fold is a stamp.
    pub cut: i64,
    pub fabric: Fabric,
    /// 0 drawn in at the waist, 1 hanging free.
    pub loose: f64,
    pub hem: f64,
    /// Whether the hem is gathered by a band, or goes into a waistband.
    pub band: bool,
    pub tucked: bool,
    /// How far the sleeves go, how full they are and whether a cuff gathers them.
    pub sleeve: f64,
    pub puff: f64,
    pub cuff: bool,
    /// The fullest place of the bust: angle, height and size, 0 for none.
    pub bust: [f64; 3],
}

/// A piece of cloth laid flat, with the height of every place of it.
struct Sheet {
    w: usize,
    h: usize,
    low: [f64; 2],
    high: [f64; 2],
    /// Whether it closes on itself from side to side, or from top to bottom.
    round: [bool; 2],
    z: Vec<f32>,
}

/// Shade, light and the line at the foot of a fold, for every place of a sheet.
#[derive(Debug, Clone)]
pub struct Tones {
    w: usize,
    h: usize,
    low: [f64; 2],
    high: [f64; 2],
    px: Vec<[u8; 3]>,
    /// The height itself, 0 to 1 of `tall`.
    z: Vec<u8>,
    tall: f64,
}

impl Sheet {
    fn new(w: usize, h: usize, low: [f64; 2], high: [f64; 2], round: [bool; 2]) -> Self {
        Self { w, h, low, high, round, z: vec![0.0; w * h] }
    }

    /// Lays one fold along a smooth line through places with half its width at each. `lean` from -1
    /// to 1 makes one side steep: above zero the one on the left on the way from first to last.
    fn fold(&mut self, pts: &[[f64; 3]], high: f64, lean: f64) {
        let n = 5 * (pts.len() - 1);
        let line: Vec<[f64; 3]> = (0..=n).map(|i| { let p = spline(pts, i as f64 / 5.0); [p[0], p[1], p[2].max(1e-5)] }).collect();
        let step = [(self.high[0] - self.low[0]) / self.w as f64, (self.high[1] - self.low[1]) / self.h as f64];
        let far = 1.9 * line.iter().map(|p| p[2]).fold(0.0, f64::max);
        // The folds laid first lead: none runs across several of them, as threads of a net do.
        let there = |p: &[f64; 3]| {
            let at = |k: usize, n: usize| { let i = ((p[k] - self.low[k]) / step[k]) as i64; if self.round[k] { i.rem_euclid(n as i64) as usize } else { i.clamp(0, n as i64 - 1) as usize } };
            f64::from(self.z[at(1, self.h) * self.w + at(0, self.w)])
        };
        if line.iter().skip(2).step_by(2).filter(|p| there(p) > 0.30 * high).count() > line.len() / 7 {
            return;
        }
        let range = |k: usize, n: usize| {
            let (a, b) = line.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[k]), b.max(p[k])));
            let to = |v: f64| ((v - self.low[k]) / step[k] - 0.5).floor() as i64;
            let (a, b) = (to(a - far), to(b + far) + 1);
            if self.round[k] { (a, b) } else { (a.max(0), b.min(n as i64 - 1)) }
        };
        let (x, y) = (range(0, self.w), range(1, self.h));
        for j in y.0..=y.1 {
            for i in x.0..=x.1 {
                let p = [self.low[0] + (i as f64 + 0.5) * step[0], self.low[1] + (j as f64 + 0.5) * step[1]];
                let (mut best, mut at) = (f64::MAX, (0.0, 0.0, 0.0));
                for (k, s) in line.windows(2).enumerate() {
                    let d = [s[1][0] - s[0][0], s[1][1] - s[0][1]];
                    let q = [p[0] - s[0][0], p[1] - s[0][1]];
                    let t = ((q[0] * d[0] + q[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-12)).clamp(0.0, 1.0);
                    let r = [q[0] - d[0] * t, q[1] - d[1] * t];
                    let far = r[0] * r[0] + r[1] * r[1];
                    if far < best {
                        best = far;
                        at = (d[0] * q[1] - d[1] * q[0], mix(s[0][2], s[1][2], t), (k as f64 + t) / n as f64);
                    }
                }
                let (side, wide, t) = at;
                let u = best.sqrt() / (wide * if side > 0.0 { 1.0 - 0.58 * lean } else { 1.0 + 0.58 * lean });
                if u < 1.0 {
                    let z = high * (1.0 - u * u).powi(2) * ramp(0.0, 0.14, t) * ramp(1.0, 0.72, t);
                    let k = j.rem_euclid(self.h as i64) as usize * self.w + i.rem_euclid(self.w as i64) as usize;
                    // Where two meet the higher one leads.
                    let old = f64::from(self.z[k]);
                    self.z[k] = (old.max(z) + 0.30 * old.min(z)) as f32;
                }
            }
        }
    }

    /// The mean of the places around, `r` to each side.
    fn soft(&self, r: usize) -> Vec<f32> {
        let mut now = self.z.clone();
        for k in 0..2 {
            let (n, all, step, line) = if k == 0 { (self.w, self.h, 1, self.w) } else { (self.h, self.w, self.w, 1) };
            let mut next = vec![0.0_f32; now.len()];
            for l in 0..all {
                let at = |i: i64| now[l * line + step * if self.round[k] { i.rem_euclid(n as i64) as usize } else { i.clamp(0, n as i64 - 1) as usize }];
                let r = r as i64;
                let mut sum: f32 = (-r..=r).map(at).sum();
                for i in 0..n as i64 {
                    next[l * line + step * i as usize] = sum / (2 * r + 1) as f32;
                    sum += at(i + r + 1) - at(i - r);
                }
            }
            now = next;
        }
        now
    }

    /// What light makes of it.
    fn lit(&self, crisp: f64) -> Tones {
        let step = [(self.high[0] - self.low[0]) / self.w as f64, (self.high[1] - self.low[1]) / self.h as f64];
        let (mean, wide) = (self.soft(4), self.soft(5));
        // The shade a fold throws reaches this far down beside it.
        let falls = [(-0.0030 / step[0]).round() as i64, (0.0088 / step[1]).round() as i64];
        let at = |i: i64, j: i64| {
            let i = if self.round[0] { i.rem_euclid(self.w as i64) } else { i.clamp(0, self.w as i64 - 1) };
            let j = if self.round[1] { j.rem_euclid(self.h as i64) } else { j.clamp(0, self.h as i64 - 1) };
            f64::from(self.z[j as usize * self.w + i as usize])
        };
        let mut px = Vec::with_capacity(self.z.len());
        for j in 0..self.h as i64 {
            for i in 0..self.w as i64 {
                let (x, y) = ((at(i + 1, j) - at(i - 1, j)) / (2.0 * step[0]), (at(i, j + 1) - at(i, j - 1)) / (2.0 * step[1]));
                let s = ((LIGHT[2] - x * LIGHT[0] - y * LIGHT[1]) / (1.0 + x * x + y * y).sqrt() - LIGHT[2]) / 0.42;
                let (dark, light) = ((-s).max(0.0), s.max(0.0));
                // Half of it is laid on softly, half as one flat tone with an edge.
                let tone = |v: f64, from: f64, soft: f64| mix(smooth(v / 0.95), smooth((v - from) / soft + 0.5), crisp);
                let k = (j * self.w as i64 + i) as usize;
                let foot = ((f64::from(mean[k]) - f64::from(self.z[k])) / 0.00042 - 0.35).clamp(0.0, 1.0);
                let above = {
                    let i = if self.round[0] { (i + falls[0]).rem_euclid(self.w as i64) } else { (i + falls[0]).clamp(0, self.w as i64 - 1) };
                    let j = if self.round[1] { (j + falls[1]).rem_euclid(self.h as i64) } else { (j + falls[1]).clamp(0, self.h as i64 - 1) };
                    f64::from(wide[j as usize * self.w + i as usize])
                };
                // Hard against the fold, gone a little way off.
                let thrown = smooth((above - f64::from(self.z[k])) / 0.0026);
                let shade = tone(dark, 0.34, 0.26);
                px.push([(0.62 * shade + 0.62 * thrown).min(1.0), 0.72 * tone(light, 0.46, 0.70) * (1.0 - 0.7 * thrown), foot].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8));
            }
        }
        // For the form of the cloth only the large ones count, and softly.
        let form = self.soft(7);
        let tall = form.iter().copied().fold(1e-6, f32::max);
        Tones { w: self.w, h: self.h, low: self.low, high: self.high, px, z: form.iter().map(|z| (z / tall * 255.0) as u8).collect(), tall: f64::from(tall) }
    }
}

impl Tones {
    /// The same with soft masses of shade under it, `soft` for a place of the sheet.
    fn under(mut self, soft: impl Fn(f64, f64) -> f64) -> Self {
        let step = [(self.high[0] - self.low[0]) / self.w as f64, (self.high[1] - self.low[1]) / self.h as f64];
        for (i, p) in self.px.iter_mut().enumerate() {
            let at = [self.low[0] + ((i % self.w) as f64 + 0.5) * step[0], self.low[1] + ((i / self.w) as f64 + 0.5) * step[1]];
            let soft = soft(at[0], at[1]).min(1.0);
            let [dark, light, line] = p.map(|v| f64::from(v) / 255.0);
            *p = [dark + 0.80 * soft * (1.0 - 0.6 * light), light * (1.0 - 0.5 * soft), line * (0.7 + 0.5 * soft)].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
        self
    }

    /// Less of everything where `much` says so.
    fn calm(&mut self, much: impl Fn(f64, f64) -> f64) {
        let step = [(self.high[0] - self.low[0]) / self.w as f64, (self.high[1] - self.low[1]) / self.h as f64];
        for (i, p) in self.px.iter_mut().enumerate() {
            let k = much(self.low[0] + ((i % self.w) as f64 + 0.5) * step[0], self.low[1] + ((i / self.w) as f64 + 0.5) * step[1]);
            *p = p.map(|v| (f64::from(v) * k).round() as u8);
        }
    }

    fn place(&self, x: f64, y: f64) -> (usize, usize, f64, f64) {
        let of = |v: f64, k: usize, n: usize| {
            let t = ((v - self.low[k]) / (self.high[k] - self.low[k]) * n as f64 - 0.5).clamp(0.0, n as f64 - 1.001);
            (t as usize, t.fract())
        };
        let ((i, fx), (j, fy)) = (of(x, 0, self.w), of(y, 1, self.h));
        (i, j, fx, fy)
    }

    /// Shade, light and line at a place.
    fn at(&self, x: f64, y: f64) -> [f64; 3] {
        let (i, j, fx, fy) = self.place(x, y);
        let p = |i: usize, j: usize| self.px[j * self.w + i];
        let (a, b, c, d) = (p(i, j), p(i + 1, j), p(i, j + 1), p(i + 1, j + 1));
        [0, 1, 2].map(|k| mix(mix(f64::from(a[k]), f64::from(b[k]), fx), mix(f64::from(c[k]), f64::from(d[k]), fx), fy) / 255.0)
    }

    /// How high the cloth stands there, in the measure of the sheet.
    fn rise(&self, x: f64, y: f64) -> f64 {
        let (i, j, fx, fy) = self.place(x, y);
        let p = |i: usize, j: usize| f64::from(self.z[j * self.w + i]);
        mix(mix(p(i, j), p(i + 1, j), fx), mix(p(i, j + 1), p(i + 1, j + 1), fx), fy) / 255.0 * self.tall
    }
}

/// Numbers that stay the same for a garment.
struct Lot(i64);

impl Lot {
    fn next(&mut self) -> f64 {
        self.0 += 1;
        hash(self.0)
    }

    fn of(&mut self, low: f64, high: f64) -> f64 {
        mix(low, high, self.next())
    }
}

/// The folds of one garment, ready to shade its picture and to move its cloth.
#[derive(Clone)]
pub struct Relief {
    torso: Arc<Tones>,
    sleeve: Arc<Tones>,
    how: Drape,
    tone: Shades,
}

/// What shade and light do to a colour.
#[derive(Debug, Clone, Copy)]
pub struct Shades {
    dark: Rgb,
    deep: Rgb,
    lift: Rgb,
}

impl Shades {
    /// For cloth of this colour: light cloth takes a thinner shade than dark cloth.
    pub fn of(c: Rgb) -> Self {
        let bright = (0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2]).clamp(0.0, 1.0);
        let k = mix(0.72, 0.40, ramp(0.45, 0.95, bright));
        // White and grey cloth takes its shade from the sky.
        let plain = 0.85 * ramp(0.14, 0.02, c.iter().copied().fold(0.0, f64::max) - c.iter().copied().fold(1.0, f64::min));
        let cool = |k: f64| mix3(in_shade(c, k), mix3([1.0; 3], [0.50, 0.47, 0.76], k), plain);
        Self { dark: cool(k), deep: cool((1.55 * k).min(1.0)), lift: lighter(c, mix(0.34, 0.60, ramp(0.6, 0.1, bright))) }
    }

    /// What cloth of this colour is multiplied by where the light of a viewer does not reach it.
    pub fn shade(&self) -> Rgb {
        mix3([1.0; 3], self.dark, 0.92)
    }

    /// A colour under so much shade, light and line.
    pub fn on(&self, p: Rgb, [dark, light, line]: [f64; 3]) -> Rgb {
        let p = tint(p, mix3([1.0; 3], self.dark, dark));
        let p = mix3(p, mix3(self.lift, p, 0.35), 0.62 * light);
        tint(p, mix3([1.0; 3], self.deep, 0.75 * line))
    }
}

/// Around the arm the picture is so long, in the measure of the sheets; along it an arm is `ARM`.
const GIRTH: f64 = 0.16;
const ARM: f64 = 0.30;

fn torso(d: &Drape) -> Tones {
    let mut m = Sheet::new(1024, 720, [-0.2828, super::Y0], [0.2828, super::Y1], [true, false]);
    let (w, h, many) = (d.fabric.wide, 0.0046 * d.fabric.high, d.fabric.many);
    let top = |lot: &mut Lot| lot.of(0.75, 1.20);
    for side in [1.0, -1.0] {
        let mut lot = Lot(d.cut * 977 + if side > 0.0 { 0 } else { 5000 });
        let s = |x: f64| side * x;
        // Out of the arm hole, in front and behind: a fan that the pull of the sleeve lays.
        for (k, (turn, long)) in [(8.0, 0.070), (30.0, 0.112), (55.0, 0.118), (78.0, 0.086)].into_iter().enumerate() {
            if lot.next() > 0.45 + 0.55 * many {
                continue;
            }
            let a = f64::to_radians(turn + lot.of(-7.0, 7.0));
            let (long, thick) = (long * top(&mut lot), w * lot.of(0.0062, 0.0105));
            let from = [0.133 - 0.004 * k as f64, 0.878 - 0.007 * k as f64];
            let at = |t: f64, sag: f64| [s(from[0] - a.cos() * long * t), from[1] - a.sin() * long * t - sag * t * t];
            let (p, q, r) = (at(0.30, 0.004), at(0.65, 0.007), at(1.0, 0.010));
            m.fold(&[[s(from[0]), from[1], 0.0022], [p[0], p[1], thick], [q[0], q[1], 0.75 * thick], [r[0], r[1], 0.0012]], h * lot.of(0.75, 1.15), 0.85 * side);
        }
        for (turn, long) in [(26.0, 0.098), (55.0, 0.130), (80.0, 0.085)] {
            if lot.next() > 0.40 + 0.55 * many {
                continue;
            }
            let a = f64::to_radians(turn + lot.of(-7.0, 7.0));
            let (long, thick) = (long * top(&mut lot), w * lot.of(0.0065, 0.0112));
            let from = [0.152 + lot.of(0.0, 0.006), 0.880 - lot.of(0.0, 0.010)];
            let at = |t: f64| [s(from[0] + a.cos() * long * t), from[1] - a.sin() * long * t - 0.006 * t * t];
            let (p, q, r) = (at(0.32), at(0.66), at(1.0));
            m.fold(&[[s(from[0]), from[1], 0.0022], [p[0], p[1], thick], [q[0], q[1], 0.75 * thick], [r[0], r[1], 0.0012]], h * lot.of(0.7, 1.05), -0.85 * side);
        }
        // From the fullest place of the bust it falls, and is drawn to the side.
        let [turn, apex, size] = d.bust;
        if size > 0.05 {
            let x = turn * 0.09;
            let big = size.min(1.4);
            for (dx, dy, long, much) in [(0.010, -0.022, 0.125, 0.42), (0.036, -0.010, 0.150, 0.70), (-0.026, -0.030, 0.090, 0.30)] {
                let thick = w * lot.of(0.0095, 0.0145);
                let (x0, y0) = (x + dx, apex + dy * (0.8 + 0.3 * big));
                let long = long * lot.of(0.8, 1.15) * mix(0.75, 1.1, d.loose);
                let out = lot.of(-0.004, 0.010) + 0.4 * dx;
                m.fold(&[[s(x0), y0, 0.0018], [s(x0 + 0.35 * out), y0 - 0.35 * long, thick], [s(x0 + 0.8 * out), y0 - 0.70 * long, 0.8 * thick], [s(x0 + out), y0 - long, 0.0012]], h * much * big * lot.of(0.7, 1.0), 0.75 * side);
            }
            // Between the arm and the tip it is taut.
            for (dy, much) in [(0.016, 0.75), (-0.006, 0.60)] {
                let thick = w * lot.of(0.0045, 0.0065);
                m.fold(&[[s(0.128), apex + dy + 0.018, 0.0018], [s(0.112), apex + dy + 0.010, thick], [s(x + 0.024), apex + dy + 0.002, 0.7 * thick], [s(x + 0.008), apex + dy, 0.0010]], h * much * big, 0.85 * side);
            }
        }
        // Pressed together at the waist: short ones that lean to and fro, in front and behind.
        let low = d.hem.max(0.655) + if d.band { 0.040 } else { 0.022 };
        let count = (mix(4.4, 3.0, d.loose) * many).round() as i32 + 1;
        for back in [false, true] {
            for i in 0..count {
                let y = mix(low, 0.800, (f64::from(i) + lot.of(0.2, 0.8)) / f64::from(count));
                let lean = if i % 2 == 0 { 1.0 } else { -1.0 } * lot.of(0.007, 0.020);
                let (from, long, thick) = (lot.of(0.140, 0.148), lot.of(0.055, 0.118) * mix(1.0, 0.8, d.loose), w * lot.of(0.0048, 0.0090));
                let x = |t: f64| s(if back { from + long * t } else { from - long * t });
                m.fold(&[[x(0.0), y, 0.0020], [x(0.30), y + 0.3 * lean, thick], [x(0.66), y + 0.7 * lean - 0.002, 0.7 * thick], [x(1.0), y + lean, 0.0010]], h * lot.of(0.60, 1.05) * mix(1.0, 0.75, d.loose), if back { -0.85 } else { 0.85 } * side);
            }
        }
        // What hangs free falls in long soft ones.
        if d.loose > 0.3 && !d.tucked {
            for (x, much) in [(0.034, 0.55), (0.078, 0.75), (0.118, 0.60), (0.176, 0.65), (0.226, 0.70), (0.262, 0.45)] {
                if lot.next() > 0.35 + 0.5 * many {
                    continue;
                }
                let (x, thick) = (x + lot.of(-0.010, 0.010), w * lot.of(0.0105, 0.0165));
                let (from, to) = (mix(low, 0.830, lot.of(0.60, 1.0)), low - if d.band { 0.004 } else { 0.022 });
                let drift = lot.of(-0.010, 0.010);
                m.fold(&[[s(x), from, 0.0020], [s(x + 0.4 * drift), mix(from, to, 0.45), thick], [s(x + drift), mix(from, to, 0.85), 0.9 * thick], [s(x + 1.1 * drift), to, 0.004]], h * much * d.loose, 0.6 * if lot.next() > 0.5 { 1.0 } else { -1.0 });
            }
        }
        // From the shoulder blades to the middle of the back.
        for (x0, y0, x1, y1, much) in [(0.196, 0.872, 0.256, 0.806, 0.75), (0.214, 0.842, 0.268, 0.772, 0.60)] {
            let thick = w * lot.of(0.0060, 0.0095);
            m.fold(&[[s(x0), y0, 0.002], [s(mix(x0, x1, 0.35)), mix(y0, y1, 0.28), thick], [s(mix(x0, x1, 0.72)), mix(y0, y1, 0.68), 0.75 * thick], [s(x1), y1, 0.0012]], h * much * lot.of(0.7, 1.1), -0.8 * side);
        }
        // Gathered above a band, or where it goes into the waistband.
        if d.band || d.tucked {
            let y0 = if d.band { d.hem + 0.029 } else { d.hem + 0.032 };
            let mut x = lot.of(0.004, 0.012);
            while x < 0.280 {
                let (long, thick) = (lot.of(0.010, 0.036), w * lot.of(0.0020, 0.0036));
                let drift = lot.of(-0.005, 0.005);
                m.fold(&[[s(x), y0, 0.8 * thick], [s(x + 0.4 * drift), y0 + 0.45 * long, thick], [s(x + drift), y0 + long, 0.0008]], 0.42 * h * lot.of(0.5, 1.1), 0.7 * if lot.next() > 0.5 { 1.0 } else { -1.0 });
                x += lot.of(0.009, 0.021);
            }
        }
    }
    m.lit(d.fabric.crisp)
}

fn sleeve(d: &Drape) -> Tones {
    let mut m = Sheet::new(768, 384, [-0.012, 0.0], [1.1 * ARM, GIRTH], [false, true]);
    let mut lot = Lot(d.cut * 1511 + 77);
    let (w, h, many) = (d.fabric.wide, 0.0044 * d.fabric.high, d.fabric.many);
    // `t` along the arm, `k` around it: 0.1 is below, 0.35 behind, 0.6 on top, 0.85 in front.
    let mut lay = |pts: &[[f64; 3]], high: f64, lean: f64| {
        // It ends where the sleeve does.
        if pts[0][0] < d.sleeve - 0.01 {
            m.fold(&pts.iter().map(|p| [p[0].min(d.sleeve) * ARM, p[1] * GIRTH, p[2]]).collect::<Vec<_>>(), high, lean);
        }
    };
    // Out of the arm hole below, up over the front and the back.
    for (to, t1, much) in [(-0.22, 0.15, 1.0), (-0.30, 0.28, 0.9), (-0.12, 0.38, 0.75), (0.40, 0.17, 1.0), (0.50, 0.30, 0.9)] {
        if lot.next() > 0.45 + 0.55 * many {
            continue;
        }
        let (k0, thick) = (0.10 + lot.of(-0.03, 0.03), w * lot.of(0.0062, 0.0108));
        let (to, t1) = (to + lot.of(-0.03, 0.03), t1 + lot.of(-0.02, 0.02));
        lay(&[[0.030, k0, 0.0022], [mix(0.03, t1, 0.42), mix(k0, to, 0.30), thick], [mix(0.03, t1, 0.78), mix(k0, to, 0.66), 0.8 * thick], [t1, to, 0.0012]], h * much * lot.of(0.8, 1.15), if to > 0.1 { -0.8 } else { 0.8 });
    }
    // Where the arm bends: short ones that lean to and fro round the inside, and wide ones behind.
    let count = (5.0 * many).round() as i32 + 1;
    for i in 0..count {
        let t = mix(0.375, 0.625, (f64::from(i) + lot.of(0.25, 0.75)) / f64::from(count));
        let lean = if i % 2 == 0 { 1.0 } else { -1.0 } * lot.of(0.022, 0.052);
        let (k, half, thick) = (0.90 + lot.of(-0.05, 0.05), lot.of(0.19, 0.31), w * lot.of(0.0046, 0.0086));
        lay(&[[t - lean, k - half, 0.0012], [t - 0.4 * lean, k - 0.45 * half, thick], [t + 0.4 * lean, k + 0.35 * half, thick], [t + lean, k + half, 0.0012]], h * lot.of(0.75, 1.15), if i % 2 == 0 { 0.85 } else { -0.85 });
    }
    for (t, k) in [(0.44, 0.34), (0.555, 0.42)] {
        let (thick, lean) = (w * lot.of(0.0055, 0.0085), lot.of(-0.03, 0.03));
        lay(&[[t, k - 0.17, 0.0012], [t + 0.5 * lean, k - 0.05, thick], [t + lean, k + 0.10, 0.8 * thick], [t + 1.6 * lean, k + 0.20, 0.0012]], h * lot.of(0.5, 0.85), 0.7);
    }
    // Winding along the upper and the lower arm.
    for (t, long, k) in [(0.26, 0.13, 0.52), (0.33, 0.11, 0.98), (0.62, 0.15, 0.02), (0.68, 0.14, 0.50), (0.75, 0.12, 0.80)] {
        if lot.next() > 0.45 + 0.5 * many {
            continue;
        }
        let (thick, turn) = (w * lot.of(0.0050, 0.0082), lot.of(0.14, 0.26) * if lot.next() > 0.5 { 1.0 } else { -1.0 });
        lay(&[[t, k, 0.0012], [t + 0.35 * long, k + 0.30 * turn, thick], [t + 0.70 * long, k + 0.68 * turn, 0.8 * thick], [t + long, k + turn, 0.0012]], h * lot.of(0.55, 0.95), 0.75);
    }
    // Held by a cuff the cloth sinks down on it in rings; without one a few long ones end there.
    let full = (d.puff / 0.007).clamp(0.4, 1.6);
    if d.cuff {
        let count = (6.0 * many).round() as i32;
        for i in 0..count {
            let t = d.sleeve - 0.058 - 0.135 * (f64::from(i) / f64::from(count)).raised(1.25) - lot.of(0.0, 0.012);
            let (k, half, thick) = (lot.next(), lot.of(0.18, 0.40), w * lot.of(0.0046, 0.0082));
            let bow = lot.of(0.014, 0.046) * if lot.next() > 0.35 { 1.0 } else { -1.0 };
            lay(&[[t - bow, k - half, 0.0012], [t, k - 0.4 * half, thick], [t, k + 0.4 * half, thick], [t - bow, k + half, 0.0012]], 0.72 * h * full * lot.of(0.55, 1.0), 0.85);
        }
        let mut k = 0.0;
        while k < 1.0 {
            let (long, thick) = (lot.of(0.025, 0.075), w * lot.of(0.0018, 0.0030));
            lay(&[[d.sleeve - 0.049, k, 0.9 * thick], [d.sleeve - 0.049 - 0.5 * long, k + lot.of(-0.015, 0.015), thick], [d.sleeve - 0.049 - long, k + lot.of(-0.02, 0.02), 0.0008]], 0.5 * h * full.min(1.1) * lot.of(0.6, 1.1), 0.6);
            k += lot.of(0.045, 0.10);
        }
    } else {
        for k in [0.02, 0.24, 0.47, 0.74] {
            let (k, thick, long) = (k + lot.of(-0.05, 0.05), w * lot.of(0.0050, 0.0085), lot.of(0.10, 0.20));
            lay(&[[d.sleeve - long, k + lot.of(-0.05, 0.05), 0.0012], [d.sleeve - 0.45 * long, k, thick], [d.sleeve, k + lot.of(-0.03, 0.03), 0.7 * thick]], h * lot.of(0.45, 0.80), 0.7 * if lot.next() > 0.5 { 1.0 } else { -1.0 });
        }
    }
    m.lit(d.fabric.crisp)
}

/// A soft spot: 1 in its middle, gone at `r`.
fn spot(p: [f64; 2], at: [f64; 2], r: [f64; 2]) -> f64 {
    let q = ((p[0] - at[0]) / r[0]).powi(2) + ((p[1] - at[1]) / r[1]).powi(2);
    if q < 1.0 { (1.0 - q).powi(2) } else { 0.0 }
}

/// Where the cloth turns away or something lies over it, in soft masses.
fn hollow(d: &Drape, s: Spot) -> f64 {
    match s {
        Spot::Torso(a, y) => {
            let x = a.abs() * 0.09;
            let q = [x, y];
            // Under the arms, down the sides, under the collar and at the hem.
            let mut k = 0.75 * spot(q, [0.140, 0.868], [0.034, 0.052]) + 0.34 * spot(q, [0.142, 0.780], [0.036, 0.130]) + 0.26 * ramp(0.915, 0.965, y) * ramp(0.120, 0.080, x);
            k += 0.22 * ramp(d.hem + 0.040, d.hem + 0.004, y);
            let [turn, apex, size] = d.bust;
            if size > 0.05 {
                // Under the bust, deepest close to it, and between both sides.
                let big = size.min(1.6);
                let q = [x - turn * 0.09, y - (apex - 0.021 * (0.8 + 0.2 * big))];
                let round = q[1] - 0.010 * (q[0] / 0.030).powi(2);
                let wide = (1.0 - (q[0] / 0.050).powi(2)).max(0.0);
                k += 0.85 * big.min(1.15) * wide * if round > 0.0 { ramp(0.0050, 0.0, round) } else { ramp(-0.034, 0.0, round).raised(1.4) };
                k += 0.22 * big * spot([x, y], [0.0, apex - 0.004], [0.016, 0.040]);
            }
            k
        }
        Spot::Sleeve(t, _, k) => 0.42 * (0.5 + 0.5 * ((k - 0.11) * std::f64::consts::TAU).cos()).powi(2) + 0.45 * ramp(0.085, 0.030, t) * (0.5 + 0.5 * ((k - 0.10) * std::f64::consts::TAU).cos()) + 0.25 * ramp(d.sleeve - 0.075, d.sleeve - 0.044, t) * f64::from(u8::from(d.cuff)),
        Spot::Lining => 0.0,
    }
}

impl Relief {
    pub fn new(how: Drape, color: Rgb) -> Self {
        let key = format!("{how:?}");
        // Folds and soft masses are one before any colour comes to them.
        let whole = |m: Tones, at: &dyn Fn(f64, f64) -> Spot| Arc::new(m.under(|x, y| hollow(&how, at(x, y))));
        let trunk = made_once(format!("folds {key}"), || {
            let mut m = Arc::unwrap_or_clone(whole(torso(&how), &|x, y| Spot::Torso(x / 0.09, y)));
            // Over the shoulder trunk and sleeve meet, and neither may bring a shade the other lacks.
            m.calm(|x, y| 1.0 - ramp(0.100, 0.120, x.abs()) * ramp(0.196, 0.172, x.abs()) * ramp(0.878, 0.900, y));
            Arc::new(m)
        });
        let arms = made_once(format!("folds of sleeves {key}"), || {
            let mut m = Arc::unwrap_or_clone(whole(sleeve(&how), &|x, y| Spot::Sleeve(x / ARM, 0.0, y / GIRTH)));
            // The same on this side of the shoulder; in the armpit both are dark.
            m.calm(|x, y| 1.0 - ramp(0.080, 0.037, x / ARM) * ramp(0.04, 0.12, ((y / GIRTH - 0.10 + 0.5).rem_euclid(1.0) - 0.5).abs()));
            Arc::new(m)
        });
        Self { torso: trunk, sleeve: arms, how, tone: Shades::of(color) }
    }

    fn tones(&self, s: Spot) -> [f64; 3] {
        match s {
            Spot::Torso(a, y) => self.torso.at(a * 0.09, y),
            Spot::Sleeve(t, _, k) => self.sleeve.at(t * ARM, k.rem_euclid(1.0) * GIRTH),
            Spot::Lining => [0.0; 3],
        }
    }

    /// How the threads of the cloth catch the light, around nothing: rows of stitches in what is
    /// knitted, a fine slant in what is woven firmly.
    fn grain(&self, s: Spot) -> f64 {
        let [x, y] = match s {
            Spot::Torso(a, y) => [a * 0.09, y],
            Spot::Sleeve(t, _, k) => [k * GIRTH, t * ARM],
            Spot::Lining => return 0.0,
        };
        if self.how.fabric == Fabric::KNIT {
            // Two legs of a stitch lean against each other.
            let (u, v) = (x / 0.0036, y / 0.0026);
            let side = (u.fract().abs() - 0.5).abs();
            let leg = ((v + 1.3 * side) * std::f64::consts::TAU).sin();
            return 0.050 * leg - 0.075 * (1.0 - (side * 5.0).min(1.0));
        }
        if self.how.fabric == Fabric::WOOL {
            return 0.022 * (((x + 0.8 * y) / 0.0016) * std::f64::consts::TAU).sin();
        }
        0.0
    }

    /// A colour with the folds of the cloth on it.
    pub(super) fn on(&self, p: Rgb, s: Spot) -> Rgb {
        let grain = self.grain(s);
        let p = if grain == 0.0 { p } else { p.map(|v| (v * (1.0 + grain)).clamp(0.0, 1.0)) };
        self.tone.on(p, self.tones(s))
    }

    /// How far the cloth stands out there, in shares of the height of the figure.
    pub(super) fn rise(&self, s: Spot) -> f64 {
        match s {
            Spot::Torso(a, y) => self.torso.rise(a * 0.09, y),
            Spot::Sleeve(t, _, k) => self.sleeve.rise(t * ARM, k.rem_euclid(1.0) * GIRTH),
            Spot::Lining => 0.0,
        }
    }
}

/// The folds of trousers. Both legs share them: around a leg from the inside at the front (0) over the
/// outside (0.4) and the back (0.65), and up by the height share.
pub struct Legs {
    tones: Arc<Tones>,
    tone: Shades,
}

/// Around a leg the sheet is so long.
const LEG: f64 = 0.30;

fn trousers(fabric: Fabric, hem: f64, cut: i64) -> Tones {
    let mut m = Sheet::new(1024, 1024, [0.0, 0.0], [LEG, 0.80], [true, false]);
    let mut lot = Lot(cut * 733 + 11);
    // Short legs have less to fold.
    let short = hem > 0.2;
    let (w, h) = (fabric.wide * if short { 1.2 } else { 1.0 }, 0.0042 * fabric.high * if short { 0.62 } else { 1.0 });
    let mut lay = |pts: &[[f64; 3]], high: f64, lean: f64| {
        if pts.iter().all(|p| p[1] > hem + 0.012) {
            m.fold(pts, high, lean);
        }
    };
    // Drawn from between the legs to the hips, in front and behind.
    for (x, y, much) in [(0.088, 0.604, 0.50), (0.102, 0.572, 0.62), (0.090, 0.530, 0.66), (0.056, 0.484, 0.62)] {
        let thick = w * lot.of(0.0058, 0.0096);
        let from = [0.004, 0.556 - lot.of(0.0, 0.012)];
        let at = |t: f64, sag: f64| [mix(from[0], x, t), mix(from[1], y, t) - sag];
        let (p, q) = (at(0.36, 0.004), at(0.72, 0.003));
        lay(&[[from[0], from[1], 0.0020], [p[0], p[1], thick], [q[0], q[1], 0.75 * thick], [x, y, 0.0010]], 0.85 * h * much * lot.of(0.8, 1.1), 0.7);
    }
    for (x, y, much) in [(0.160, 0.594, 0.45), (0.152, 0.548, 0.65), (0.166, 0.508, 0.75)] {
        let thick = w * lot.of(0.0060, 0.0100);
        let from = [0.236, 0.552 - lot.of(0.0, 0.014)];
        let at = |t: f64, sag: f64| [mix(from[0], x, t), mix(from[1], y, t) - sag];
        let (p, q) = (at(0.34, 0.007), at(0.72, 0.006));
        lay(&[[from[0], from[1], 0.0020], [p[0], p[1], thick], [q[0], q[1], 0.75 * thick], [x, y, 0.0010]], h * much * lot.of(0.8, 1.1), -0.8);
    }
    // Long ones down the thigh and the calf.
    for (x0, y0, x1, y1, much) in [(0.020, 0.500, 0.070, 0.405, 0.55), (0.108, 0.500, 0.070, 0.410, 0.55), (0.150, 0.486, 0.205, 0.405, 0.60), (0.100, 0.300, 0.050, 0.170, 0.60), (0.150, 0.310, 0.200, 0.190, 0.65), (0.270, 0.300, 0.225, 0.170, 0.55)] {
        let (thick, drift) = (w * lot.of(0.0075, 0.0120), lot.of(-0.008, 0.008));
        lay(&[[x0, y0, 0.0012], [mix(x0, x1, 0.35) + drift, mix(y0, y1, 0.35), thick], [mix(x0, x1, 0.72) + drift, mix(y0, y1, 0.72), 0.8 * thick], [x1, y1, 0.0012]], h * much * lot.of(0.8, 1.1), 0.7 * if lot.next() > 0.5 { 1.0 } else { -1.0 });
    }
    // To and fro over the knee, and pressed together behind it.
    for (i, (x, y, half)) in [(0.048, 0.374, 0.044), (0.052, 0.352, 0.052), (0.046, 0.330, 0.042), (0.196, 0.392, 0.046), (0.200, 0.372, 0.056), (0.194, 0.351, 0.058), (0.202, 0.331, 0.046), (0.120, 0.360, 0.034)].into_iter().enumerate() {
        let lean = if i % 2 == 0 { 1.0 } else { -1.0 } * lot.of(0.008, 0.022);
        let (thick, much) = (w * lot.of(0.0050, 0.0092), [0.45, 0.70, 0.40, 0.55, 0.85, 0.60, 0.45, 0.50][i]);
        lay(&[[x - half, y - lean, 0.0010], [x - 0.4 * half, y - 0.4 * lean - 0.002, thick], [x + 0.4 * half, y + 0.4 * lean - 0.002, 0.9 * thick], [x + half, y + lean, 0.0010]], h * much * lot.of(0.75, 1.1), if i % 2 == 0 { 0.85 } else { -0.85 });
    }
    // The end lies on the shoe in rings.
    for i in 0..7 {
        let y = hem + 0.024 + 0.0115 * f64::from(i) + lot.of(0.0, 0.006);
        let (x, half, thick) = (lot.next() * LEG, lot.of(0.036, 0.082), w * lot.of(0.0042, 0.0070));
        let bow = lot.of(0.004, 0.012);
        lay(&[[x - half, y + bow, 0.0010], [x - 0.4 * half, y, thick], [x + 0.4 * half, y, thick], [x + half, y + bow, 0.0010]], h * mix(0.95, 0.45, f64::from(i) / 6.0) * if hem > 0.2 { 0.45 } else { 1.0 }, -0.85);
    }
    m.lit(fabric.crisp)
}

impl Legs {
    pub fn new(fabric: Fabric, hem: f64, cut: i64, color: Rgb) -> Self {
        let hem = (hem * 200.0).round() / 200.0;
        let soft = |x: f64, s: f64| {
            let k = x / LEG;
            let turn = |at: f64| (0.5 + 0.5 * ((k - at) * std::f64::consts::TAU).cos()).powi(3);
            // Between the legs, down the outside and at the end.
            let leg = ramp(0.575, 0.535, s);
            leg * (0.50 * turn(0.92) + 0.22 * turn(0.40)) + 0.55 * spot([k.min(1.0 - k) * LEG, s], [0.0, 0.545], [0.030, 0.034]) + 0.25 * ramp(hem + 0.034, hem + 0.004, s)
        };
        Self { tones: made_once(format!("folds of trousers {fabric:?} {hem} {cut}"), || Arc::new(trousers(fabric, hem, cut).under(soft))), tone: Shades::of(color) }
    }

    /// A colour with the folds on it, `k` around the leg and `s` high.
    pub fn on(&self, p: Rgb, k: f64, s: f64) -> Rgb {
        self.tone.on(p, self.tones.at(k * LEG, s))
    }
}

/// A sheet that hangs from its upper edge: skirts, aprons, capes and the lower half of coats. Places
/// on it are shares, `u` along the edge and `w` up.
pub struct Hanging {
    tones: Arc<Tones>,
    tone: Shades,
    size: [f64; 2],
}

fn hanging(size: [f64; 2], fabric: Fabric, cut: i64, round: bool) -> Tones {
    let [wide, tall] = size;
    let mut m = Sheet::new(1024, 512, [0.0, 0.0], size, [round, false]);
    let mut lot = Lot(cut * 389 + 5);
    let (w, h) = (fabric.wide, 0.0046 * fabric.high);
    let side = |lot: &mut Lot| if lot.next() > 0.5 { 0.75 } else { -0.75 };
    // Long ones from the upper edge, wider on the way down.
    let mut x = lot.of(0.004, 0.030);
    while x < wide {
        let (long, thick, drift) = (tall * lot.of(0.45, 1.05), w * lot.of(0.0075, 0.0150), lot.of(-0.020, 0.020));
        let y = |t: f64| tall - long * t;
        let lean = side(&mut lot);
        m.fold(&[[x, y(0.0), 0.0022], [x + 0.2 * drift, y(0.30), 0.55 * thick], [x + 0.6 * drift, y(0.70), thick], [x + drift, y(1.0), if long > tall { thick } else { 0.0014 }]], h * lot.of(0.55, 1.0), lean);
        x += lot.of(0.030, 0.062) / fabric.many;
    }
    // Others open from the hem up.
    let mut x = lot.of(0.010, 0.040);
    while x < wide {
        let (long, thick, drift) = (tall * lot.of(0.25, 0.60), w * lot.of(0.0080, 0.0165), lot.of(-0.015, 0.015));
        let lean = side(&mut lot);
        m.fold(&[[x, -0.010, thick], [x + 0.3 * drift, 0.35 * long, 0.9 * thick], [x + 0.7 * drift, 0.75 * long, 0.5 * thick], [x + drift, long, 0.0012]], h * lot.of(0.50, 0.90), lean);
        x += lot.of(0.045, 0.085) / fabric.many;
    }
    // Small ones where it is held.
    let mut x = 0.0;
    while x < wide {
        let (long, thick) = (lot.of(0.012, 0.045).min(0.4 * tall), w * lot.of(0.0022, 0.0040));
        let lean = side(&mut lot);
        m.fold(&[[x, tall + 0.002, thick], [x + lot.of(-0.003, 0.003), tall - 0.5 * long, thick], [x + lot.of(-0.005, 0.005), tall - long, 0.0008]], 0.45 * h * lot.of(0.5, 1.1), lean);
        x += lot.of(0.010, 0.026);
    }
    m.lit(fabric.crisp)
}

impl Hanging {
    /// `size` in shares of the height of the figure; `round` for one that closes on itself.
    pub fn new(size: [f64; 2], fabric: Fabric, cut: i64, round: bool, color: Rgb) -> Self {
        let size = size.map(|v| (v * 50.0).round().max(2.0) / 50.0);
        Self { tones: made_once(format!("folds of a sheet {size:?} {fabric:?} {cut} {round}"), || Arc::new(hanging(size, fabric, cut, round))), tone: Shades::of(color), size }
    }

    /// A colour with the folds on it; `wave` tells how far forward the cloth itself comes there, -1 in
    /// a valley to 1 on a crest, and `lee` how much it turns away from the light.
    pub fn on(&self, p: Rgb, u: f64, w: f64, [wave, lee]: [f64; 2]) -> Rgb {
        let [dark, light, line] = self.tones.at(u * self.size[0], w * self.size[1]);
        let valley = (0.62 * ramp(0.05, -0.85, wave) + 0.38 * ramp(-0.42, -0.60, wave) + 0.30 * lee.max(0.0) * ramp(0.9, 0.2, wave)).min(1.0);
        let crest = 0.55 * ramp(0.35, 0.95, wave) * (1.0 - 0.7 * dark);
        let top = 0.45 * ramp(0.90, 1.0, w);
        self.tone.on(p, [(0.80 * dark + valley + top).min(1.1), (0.75 * light + crest).min(1.0) * (1.0 - valley), 0.8 * line])
    }
}
