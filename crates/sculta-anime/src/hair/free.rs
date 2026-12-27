//! Hair made by hand, as in a hair editor: single locks drawn over the head, and groups of locks
//! that grow from a few measures. Both are locks like any other, on bones of their own. Lengths are
//! in head heights from the chin, on the head as it is before its measures bend it.

use crate::mesh::Far;
use super::{even_table, mix, rad, ramp, smooth, spline3, v, Fall, Hair, Lock, Zone, DROP, MID};
use crate::mesh::spline;
use crate::paint::Rgb;
use sculta_core::math::Vec3;
use std::rc::Rc;

/// What a lock looks like cut through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// Round outside, flat towards the head: the usual one.
    Leaf,
    Round,
    Diamond,
    Triangle,
    Square,
    /// A ribbon.
    Flat,
}

pub const SECTIONS: [(&str, Section); 6] = [("leaf", Section::Leaf), ("round", Section::Round), ("diamond", Section::Diamond), ("triangle", Section::Triangle), ("square", Section::Square), ("flat", Section::Flat)];

impl Section {
    /// Places around the edge, across the lock and outwards, as shares of half the width.
    pub(super) fn edge(self, lean: bool) -> &'static [[f64; 2]] {
        match (self, lean) {
            (Self::Leaf, false) => &[[1.0, 0.0], [0.72, 0.62], [0.26, 0.95], [-0.26, 0.95], [-0.72, 0.62], [-1.0, 0.0], [-0.45, -0.35], [0.45, -0.35]],
            (Self::Leaf, true) => &[[1.0, 0.0], [0.45, 0.85], [-0.45, 0.85], [-1.0, 0.0], [0.0, -0.35]],
            (Self::Round, false) => &[[1.0, 0.0], [0.707, 0.707], [0.0, 1.0], [-0.707, 0.707], [-1.0, 0.0], [-0.707, -0.707], [0.0, -1.0], [0.707, -0.707]],
            (Self::Round, true) => &[[1.0, 0.0], [0.309, 0.951], [-0.809, 0.588], [-0.809, -0.588], [0.309, -0.951]],
            (Self::Diamond, _) => &[[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]],
            (Self::Triangle, _) => &[[1.0, -0.45], [0.0, 1.0], [-1.0, -0.45]],
            (Self::Square, _) => &[[0.86, -0.86], [0.86, 0.86], [-0.86, 0.86], [-0.86, -0.86]],
            (Self::Flat, _) => &[[1.0, 0.0], [0.0, 0.16], [-1.0, 0.0], [0.0, -0.16]],
        }
    }
}

/// How a lock made by hand looks, whatever line it follows.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    /// Half the width where it is widest, and how thick it is against that.
    pub width: f64,
    pub thick: f64,
    pub section: Section,
    /// Degrees it turns about itself on its way down.
    pub twist: f64,
    /// Its width at the root and at the tip against the widest place, and where it starts to narrow.
    pub root: f64,
    pub end: f64,
    pub taper: f64,
    pub wave: f64,
    pub curls: f64,
    /// Rings along it against the usual number.
    pub fine: f64,
    /// 0 under others, 1 in the middle, 2 on top.
    pub layer: usize,
    /// Colours of its own.
    pub color: Option<Rgb>,
    pub tips: Option<Rgb>,
}

impl Default for Form {
    fn default() -> Self {
        Self { width: 0.05, thick: 0.34, section: Section::Leaf, twist: 0.0, root: 0.45, end: 0.0, taper: 0.45, wave: 0.0, curls: 0.0, fine: 1.0, layer: 2, color: None, tips: None }
    }
}

impl Form {
    /// Its width at the share `t` of its length, as `Hair::add` narrows any lock.
    fn at(&self, t: f64) -> f64 {
        let grow = mix(self.root, 1.0, smooth(t * 3.0));
        let tip = mix(1.0, self.end, ((t - self.taper) / (1.0 - self.taper).max(1e-6)).max(0.0).raised(1.45)).max(0.015);
        self.width * grow * tip
    }

    /// Half its width there where no point says otherwise.
    pub fn wide(&self, t: f64) -> f64 {
        self.at(t)
    }

    /// The colours it is painted with, where they are its own.
    pub fn colors(&self, hair: &Hair) -> Option<[Rgb; 2]> {
        if self.color.is_none() && self.tips.is_none() {
            return None;
        }
        let c = self.color.unwrap_or(hair.color);
        Some([c, self.tips.unwrap_or_else(|| self.color.map_or(hair.tips, |c| crate::paint::mix3(c, [1.0, 0.95, 0.92], 0.18)))])
    }
}

/// One lock drawn by hand, from its root to its tip.
#[derive(Debug, Clone, PartialEq)]
pub struct Tress {
    /// Place and half the width there, 0 where the form decides.
    pub points: Vec<[f64; 4]>,
    pub form: Form,
    /// The other side of the head has the same.
    pub mirror: bool,
    /// Where it grows, which decides how it moves; none takes it from its place.
    pub zone: Option<Zone>,
    /// It swings with the lock before it.
    pub follow: bool,
}

/// A group of locks that a few measures grow over a stretch of the head.
#[derive(Debug, Clone, PartialEq)]
pub struct Comb {
    pub zone: Zone,
    /// Degrees round the head, 0 in front, 90 on the character's left.
    pub from: f64,
    pub to: f64,
    pub count: usize,
    /// How far from the crown the roots lie, 1 at the widest line of the head.
    pub start: f64,
    /// How far below the middle of the head the tips hang, and how unevenly.
    pub length: f64,
    pub uneven: f64,
    /// Degrees all tips drift to the character's left, and how far they part from the middle.
    pub sweep: f64,
    pub spread: f64,
    /// How far they stand off, how full they fall and whether the tips turn in or out.
    pub lift: f64,
    pub full: f64,
    pub curl: f64,
    pub seed: i64,
    pub mirror: bool,
    pub form: Form,
}

/// The measures a group starts from: the fringe, the sides, the back and the crown.
pub const COMBS: [&str; 4] = ["fringe", "side", "back", "crown"];

impl Comb {
    pub fn new(name: &str) -> Self {
        let form = Form { width: 0.075, ..Form::default() };
        let back = Self { zone: Zone::Back, from: 80.0, to: 280.0, count: 12, start: 0.06, length: 1.2, uneven: 0.3, sweep: 0.0, spread: 0.0, lift: 0.03, full: 0.5, curl: 0.5, seed: 1, mirror: false, form };
        match name {
            "fringe" => Self { zone: Zone::Fringe, from: -48.0, to: 48.0, count: 9, start: 0.10, length: 0.22, lift: 0.045, full: 0.15, curl: 0.3, form: Form { width: 0.055, ..back.form.clone() }, ..back },
            "side" => Self { zone: Zone::Side, from: 52.0, to: 78.0, count: 3, start: 0.08, length: 0.8, lift: 0.04, full: 0.2, curl: 0.4, mirror: true, form: Form { width: 0.045, ..back.form.clone() }, ..back },
            "crown" => Self { zone: Zone::Spike, from: 0.0, to: 360.0, count: 10, start: 0.04, length: 0.02, uneven: 0.5, lift: 0.05, full: 0.0, curl: -0.6, form: Form { width: 0.06, ..back.form.clone() }, ..back },
            _ => back,
        }
    }
}

/// How the hair of a zone moves, against the usual.
#[derive(Debug, Clone, PartialEq)]
pub struct Bounce {
    /// None for all of it.
    pub zone: Option<Zone>,
    /// How strongly it is pulled back to its shape, 1 as usual.
    pub stiff: Option<f64>,
    /// Share of its speed it loses, and pull downwards.
    pub drag: Option<f64>,
    pub gravity: Option<f64>,
    /// Furthest it turns at each joint, in degrees.
    pub limit: Option<f64>,
    /// Joints of each lock.
    pub bones: Option<usize>,
    /// Share of its length that does not move.
    pub fixed: Option<f64>,
    /// Room it keeps to the body, 1 as usual.
    pub room: Option<f64>,
}

pub const ZONES: [(&str, Option<Zone>); 8] = [("all", None), ("fringe", Some(Zone::Fringe)), ("sides", Some(Zone::Side)), ("back", Some(Zone::Back)), ("tails", Some(Zone::Tail)), ("spikes", Some(Zone::Spike)), ("strays", Some(Zone::Stray)), ("still", Some(Zone::Fixed))];

/// What a lock made by hand has beyond any other.
#[derive(Debug)]
pub(super) struct Made {
    pub section: Section,
    pub twist: f64,
    /// Which of the colours of [`Hair::palette`] it has, or none.
    pub dyed: Option<usize>,
}

/// The middle line of a lock that was made by hand.
#[derive(Debug, Clone)]
pub struct Line {
    /// Of a group instead of one of its own, and which one.
    pub group: bool,
    pub number: usize,
    /// It is the one on the other side.
    pub twin: bool,
    pub path: Vec<Vec3>,
    pub wide: Vec<f64>,
}

/// Points at even steps along a line of points with widths, `n` of them.
pub fn evened(points: &[[f64; 4]], n: usize) -> Vec<[f64; 4]> {
    let last = (points.len() - 1) as f64;
    let steps = 14 * (points.len() - 1);
    let fine: Vec<[f64; 4]> = (0..=steps).map(|k| spline(points, k as f64 / steps as f64 * last)).collect();
    let path: Vec<Vec3> = fine.iter().map(|p| v(p[0], p[1], p[2])).collect();
    let far = even_table(&path);
    (0..n)
        .map(|i| {
            let at = i as f64 / (n - 1).max(1) as f64;
            let k = far.windows(2).position(|w| at <= w[1]).unwrap_or(far.len() - 2);
            let t = ((at - far[k]) / (far[k + 1] - far[k]).max(1e-9)).clamp(0.0, 1.0);
            [0, 1, 2, 3].map(|j| mix(fine[k][j], fine[k + 1][j], t))
        })
        .collect()
}

/// As few points as keep the curve of a line within `off`, at least `least` of them.
fn few(rows: &[[f64; 4]], least: usize, off: f64) -> Vec<[f64; 4]> {
    let fine = evened(rows, 48);
    let mut out = Vec::new();
    for n in least.max(2)..=16.max(least) {
        out = evened(rows, n);
        if evened(&out, 48).iter().zip(&fine).all(|(a, b)| (place(a) - place(b)).len() < off) {
            break;
        }
    }
    out
}

fn place(p: &[f64; 4]) -> Vec3 {
    v(p[0], p[1], p[2])
}

/// Length of a line of points.
pub fn long(points: &[[f64; 4]]) -> f64 {
    points.windows(2).map(|w| (place(&w[1]) - place(&w[0])).len()).sum()
}

/// A line as a hand draws it, turned into the few points that carry its curve.
pub fn fitted(stroke: &[Vec3]) -> Vec<[f64; 4]> {
    let mut line: Vec<[f64; 4]> = Vec::new();
    for p in stroke {
        if line.last().is_none_or(|l| (place(l) - *p).len() > 0.004) {
            line.push([p.x, p.y, p.z, 0.0]);
        }
    }
    if line.len() < 2 {
        return Vec::new();
    }
    // The tremble of the hand goes, the curve stays.
    for _ in 0..3 {
        line = smoothed(&line, 0.8);
    }
    few(&line, (long(&line) / 0.22).round().clamp(4.0, 10.0) as usize, 0.006)
}

/// The same lock with a calmer line; its ends stay.
pub fn smoothed(points: &[[f64; 4]], amount: f64) -> Vec<[f64; 4]> {
    let mut out = points.to_vec();
    for i in 1..points.len().saturating_sub(1) {
        for j in 0..4 {
            out[i][j] = mix(points[i][j], 0.5 * (points[i - 1][j] + points[i + 1][j]), 0.6 * amount.clamp(0.0, 1.0));
        }
    }
    out
}

/// The lock cut off at a share of its length, or going on the way its tip points.
pub fn longer(points: &[[f64; 4]], by: f64) -> Vec<[f64; 4]> {
    if by <= 1.0 {
        let fine = evened(points, 65);
        let n = ((64.0 * by).round() as usize).clamp(2, 64);
        return evened(&fine[..=n], points.len());
    }
    let last = points[points.len() - 1];
    let fine = evened(points, 33);
    let way = (place(&fine[32]) - place(&fine[28])).normalized();
    // Hair that goes on hangs down more and more.
    let end = place(&last) + (way * 0.75 - Vec3::Y * 0.25).normalized() * (long(points) * (by - 1.0));
    let mut out = points.to_vec();
    out.push([end.x, end.y, end.z, last[3]]);
    evened(&out, (points.len() + 1).min(24))
}

/// The lock on the other side of the head.
pub fn flipped(points: &[[f64; 4]]) -> Vec<[f64; 4]> {
    points.iter().map(|p| [-p[0], p[1], p[2], p[3]]).collect()
}

/// Moved, turned (degrees about X, Y and Z) and sized about a place.
pub fn placed(points: &[[f64; 4]], about: Vec3, shift: Vec3, turn: [f64; 3], size: f64) -> Vec<[f64; 4]> {
    let m = crate::pose::turn(turn);
    points
        .iter()
        .map(|p| {
            let q = about + crate::pose::apply(&m, (place(p) - about) * size) + shift;
            [q.x, q.y, q.z, p[3] * size]
        })
        .collect()
}

/// A lock drawn over: from where the stroke meets it, it takes the way of the stroke. A stroke that
/// comes back to it changes only the stretch between, one that starts at the tip makes it longer, and
/// one that leaves it takes the rest of it along.
pub fn retouched(points: &[[f64; 4]], stroke: &[Vec3], reach: f64) -> Vec<[f64; 4]> {
    let way: Vec<Vec3> = fitted(stroke).iter().map(place).collect();
    if way.len() < 2 || points.len() < 2 {
        return points.to_vec();
    }
    let n = 60;
    let line = evened(points, n);
    let near = |p: Vec3| line.iter().enumerate().map(|(i, q)| (i, (place(q) - p).len())).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0));
    let (mut from, first) = near(way[0]);
    let mut way = way;
    if first > reach {
        return points.to_vec();
    }
    let (mut to, last) = near(way[way.len() - 1]);
    if last <= reach && to < from {
        // Drawn from the tip to the root: the same change.
        way.reverse();
        (from, to) = (to, from);
    }
    let step = long(&line) / (n - 1) as f64;
    let run: f64 = way.windows(2).map(|w| (w[1] - w[0]).len()).sum();
    let off = way[0] - place(&line[from]);
    // The stroke starts on the lock, wherever in its width the hand set down.
    let drawn = |t: f64| spline3(&way, t * (way.len() - 1) as f64) - off * (1.0 - smooth(t * 1.5));
    let mut out: Vec<Vec3> = line[..from].iter().map(place).collect();
    out.extend((0..=24).map(|k| drawn(f64::from(k) / 24.0)));
    if last <= reach && to > from + 2 {
        let end = place(&line[to]) - out[out.len() - 1];
        let len = out.len();
        for (k, p) in out[len - 12..].iter_mut().enumerate() {
            *p += end * smooth(k as f64 / 11.0);
        }
        out.extend(line[(to + 1).min(n - 1)..].iter().map(place));
    } else {
        // What is left of it below hangs on where the stroke ends, turned the way the stroke goes.
        let rest = from + (run / step.max(1e-6)).round() as usize;
        if rest + 1 < n {
            let shift = out[out.len() - 1] - place(&line[rest]);
            out.extend(line[rest + 1..].iter().map(|p| place(p) + shift));
        }
    }
    let widths: Vec<f64> = evened(points, points.len()).iter().map(|p| p[3]).collect();
    let rows: Vec<[f64; 4]> = out.iter().map(|p| [p.x, p.y, p.z, 0.0]).collect();
    let calm = (0..4).fold(rows, |r, _| smoothed(&r, 0.8));
    let mut fresh = few(&calm, points.len().clamp(5, 8), 0.009);
    let most = fresh.len() - 1;
    for (i, p) in fresh.iter_mut().enumerate() {
        let t = i as f64 / most as f64 * (widths.len() - 1) as f64;
        let k = (t as usize).min(widths.len().saturating_sub(2));
        p[3] = mix(widths[k], widths[(k + 1).min(widths.len() - 1)], t - k as f64);
    }
    fresh
}

/// The path of a lock as it lies on the body. One made by hand gives way little by little before it
/// comes to a shoulder instead of breaking there; those of a style have their own fall for that.
pub(super) fn lain(l: &Lock, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) -> Vec<Vec3> {
    let hard = |path: &[Vec3]| -> Vec<Vec3> { path.iter().map(|p| clear(*p, l.in_front(), l.made.is_some())).collect() };
    if l.made.is_none() {
        return hard(&l.path);
    }
    let mut path = l.path.clone();
    for reach in [0.18, 0.09, 0.05] {
        let push: Vec<Vec3> = hard(&path).iter().zip(&path).map(|(a, b)| *a - *b).collect();
        if push.iter().all(|p| p.len() < 5e-4) {
            break;
        }
        let mut far = 0.0;
        let at: Vec<f64> = path.iter().enumerate().map(|(i, p)| { if i > 0 { far += (*p - path[i - 1]).len() } far }).collect();
        // The most that is asked for near a point already counts there, evened out along the lock.
        let most: Vec<Vec3> = at.iter().map(|s| push.iter().zip(&at).filter(|(_, t)| (**t - s).abs() < reach).fold(Vec3::ZERO, |m, (d, _)| if d.len() > m.len() { *d } else { m })).collect();
        path = path
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let (sum, all) = most.iter().zip(&at).fold((Vec3::ZERO, 0.0), |(sum, all), (d, s)| { let w = (-((s - at[i]) / (0.7 * reach)).powi(2)).exp(); (sum + *d * w, all + w) });
                // The root stays in the hair.
                *p + sum * (smooth(ramp(0.05, 0.35, at[i])) / all)
            })
            .collect();
    }
    hard(&path)
}

impl Hair {
    /// The colours that locks made by hand have of their own.
    pub fn palette(&self) -> Vec<[Rgb; 2]> {
        let mut out: Vec<[Rgb; 2]> = Vec::new();
        for c in self.free.iter().map(|t| &t.form).chain(self.combs.iter().map(|c| &c.form)).filter_map(|f| f.colors(self)) {
            if !out.contains(&c) {
                out.push(c);
            }
        }
        out
    }

    fn made(&self, form: &Form, palette: &[[Rgb; 2]]) -> Option<Rc<Made>> {
        let dyed = form.colors(self).and_then(|c| palette.iter().position(|p| *p == c));
        Some(Rc::new(Made { section: form.section, twist: form.twist, dyed }))
    }

    /// A lock from a line with widths at its points.
    fn drawn_lock(&self, id: i64, rows: &[[f64; 4]], form: &Form, zone: Option<Zone>, made: Option<Rc<Made>>) -> Lock {
        let run = long(rows);
        let curly = form.curls.max(0.5 * form.wave.min(1.0)).min(1.0);
        let n = (run / mix(0.036, 0.024, curly) * form.fine).round().clamp(5.0, mix(48.0, 90.0, form.curls.min(1.0))) as usize;
        let line = evened(rows, n);
        let mut far = 0.0;
        let mut path: Vec<Vec3> = Vec::with_capacity(n);
        for k in 0..n {
            let p = place(&line[k]);
            if k > 0 {
                far += (p - place(&line[k - 1])).len();
            }
            // Waves and ringlets grow out of the line, as they do in every style.
            let out = v(p.x - MID.x, 0.0, p.z - MID.z).normalized();
            let side = v(out.z, 0.0, -out.x);
            let free = ramp(0.08, 0.50, far);
            let w = form.wave * 0.024 * free * (far * 11.0 + 0.9 * self.rnd(id)).sin();
            let (turn, coil) = (far * 30.0 + 6.3 * self.rnd(id + 1), form.curls * 0.026 * free);
            path.push(p + side * (w + coil * turn.sin()) + out * (0.6 * w + coil * (turn.cos() + 0.6 * free)));
        }
        let at = path[n * 2 / 3] - MID;
        let around = at.x.atan2(at.z).to_degrees().abs();
        let (root, tip) = (path[0], path[n - 1]);
        let zone = zone.unwrap_or(if tip.y > self.crown() - 0.02 {
            Zone::Stray
        } else if tip.y > MID.y + 0.12 {
            Zone::Spike
        } else if around < 50.0 {
            Zone::Fringe
        } else if around < 88.0 {
            Zone::Side
        } else {
            Zone::Back
        });
        // The ring of light lies at a height, however the lock gets there.
        let from = self.below_crown(root.y);
        let to = self.below_crown(tip.y).max(from + 0.25);
        let mut far = 0.0f64;
        let steps = path.iter().map(|p| { far = far.max((self.below_crown(p.y) - from) / (to - from)).min(1.0); far }).collect();
        let wide: Vec<f64> = line.iter().enumerate().map(|(k, p)| { let t = k as f64 / (n - 1) as f64; if p[3] > 0.0 { p[3] } else { form.at(t) } }.max(0.0008)).collect();
        let width = wide.iter().copied().fold(0.0, f64::max);
        Lock { path, steps, d: [from, to], width, thick: form.thick, root: 0.5, taper: 0.45, end: if wide[n - 1] > 0.25 * width { 0.5 } else { 0.0 }, id, layer: form.layer, zone, with: None, wide, made }
    }

    /// The locks made by hand, one after the other.
    pub(super) fn by_hand(&self) -> Vec<Lock> {
        let palette = self.palette();
        let mut out: Vec<Lock> = Vec::new();
        let mut lead = [None; 2];
        for (i, t) in self.free.iter().enumerate() {
            let id = 5000 + 2 * i as i64;
            let made = self.made(&t.form, &palette);
            for (k, id) in [id, id + 1].into_iter().enumerate().take(1 + usize::from(t.mirror)) {
                let rows = if k == 0 { t.points.clone() } else { flipped(&t.points) };
                let mut l = self.drawn_lock(id, &rows, &t.form, t.zone, made.clone());
                if t.follow && lead[k].is_some() {
                    l.with = lead[k];
                } else {
                    lead[k] = Some(id);
                }
                out.push(l);
            }
        }
        for (i, c) in self.combs.iter().enumerate() {
            out.extend(self.group(9000 + 200 * i as i64, c, &palette));
        }
        out
    }

    /// The locks of a group.
    fn group(&self, first: i64, c: &Comb, palette: &[[Rgb; 2]]) -> Vec<Lock> {
        let made = self.made(&c.form, palette);
        let of = Self { seed: c.seed, wave: 0.0, curls: 0.0, ..self.clone() };
        let mut out = Vec::new();
        for i in 0..c.count as i64 {
            let id = first + 2 * i;
            let f = (i as f64 + 0.5) / c.count as f64;
            let r = |k: i64| of.rnd(id * 7 + k);
            let step = (c.to - c.from) / c.count as f64;
            let a = rad(mix(c.from, c.to, f) + 0.30 * c.uneven * step * r(1));
            let to = a + rad(c.sweep + c.spread * (2.0 * f - 1.0));
            let beat = super::BEAT[(i + c.seed.rem_euclid(8)).rem_euclid(8) as usize];
            let end = 1.0 + (c.length * mix(1.0, beat, c.uneven) * (1.0 + 0.05 * c.uneven * r(2))) / DROP;
            let end = end.max(c.start + 0.12);
            let fall = Fall { bell: 0.16 * c.full, tuck: c.curl.max(0.0), flick: -0.10 * c.curl.min(0.0), back: 0.0, bend: 0.02 * c.uneven * r(3), arch: 0.0 };
            let base = of.draped(id, [a, to], [c.start, end], c.lift + 0.006 * (i % 2) as f64, c.form.width, fall, 0.0);
            let rows: Vec<[f64; 4]> = base.path.iter().map(|p| [p.x, p.y, p.z, 0.0]).collect();
            let form = Form { width: c.form.width * (1.0 + 0.18 * c.uneven * r(4)), ..c.form.clone() };
            let mut l = self.drawn_lock(id, &rows, &form, Some(c.zone), made.clone());
            l.layer = if i % 3 == 1 { c.form.layer.saturating_sub(1) } else { c.form.layer };
            if c.mirror {
                let twin = Lock { path: l.path.iter().map(|p| v(-p.x, p.y, p.z)).collect(), id: id + 1, ..l.clone() };
                out.push(l);
                out.push(twin);
            } else {
                out.push(l);
            }
        }
        out
    }

    /// The volume one draws over: that of long smooth hair, whatever style is worn.
    fn over(&self) -> Self {
        Self { volume: self.volume, back: 1.4, ..Self::default() }
    }

    /// The place of the guide beside `p`, `lift` over the hair, and how far outside of it `p` lies.
    fn beside_guide(&self, p: Vec3, lift: f64) -> (Vec3, f64) {
        let (a, d) = self.on_shell(p);
        if p.y >= MID.y {
            let on = self.shell(a, d, lift);
            return (on, (p - MID).len() - (on - MID).len());
        }
        let on = self.shell(a, 1.0 + (MID.y - p.y) / DROP, lift);
        (on, (p.x - MID.x).far(p.z - MID.z) - (on.x - MID.x).far(on.z - MID.z))
    }

    /// Where a ray meets the guide, `lift` over the hair. One that misses it stays on its outline at first,
    /// and further out goes on in the air, as far away as `last`.
    pub fn guided(&self, from: Vec3, way: Vec3, lift: f64, last: Option<Vec3>) -> Vec3 {
        let (g, way) = (self.over(), way.normalized());
        let flat = way.x.far(way.z);
        let d = from - MID;
        // Beside the upright line through the head, or beside its middle for who looks down on it.
        let mid = if flat > 0.5 { -(d.x * way.x + d.z * way.z) / (flat * flat) } else { -d.dot(way) };
        let (start, end) = ((mid - 1.7 / flat.max(0.7)).max(0.0), mid + 0.25);
        let off = |t: f64| g.beside_guide(from + way * t, lift);
        let mut near = (f64::MAX, start);
        let mut before = start;
        for k in 0..=56 {
            let t = mix(start, end, f64::from(k) / 56.0);
            let far = off(t).1;
            if far <= 0.0 {
                let (mut out, mut inside) = (before, t);
                for _ in 0..14 {
                    let half = 0.5 * (out + inside);
                    if off(half).1 > 0.0 { out = half } else { inside = half }
                }
                return from + way * out;
            }
            if far < near.0 {
                near = (far, t);
            }
            before = t;
        }
        let (on, gap) = off(near.1);
        let air = from + way * last.map_or(near.1, |l| (l - from).dot(way));
        on.lerp(air, smooth(gap / 0.10))
    }

    /// A stroke over the guide as the points of a lock whose root goes in under its neighbours.
    pub fn stroked(&self, stroke: &[Vec3], lift: f64) -> Vec<[f64; 4]> {
        let g = self.over();
        let mut points = fitted(stroke);
        let all = long(&points);
        let mut far = 0.0;
        for i in 0..points.len() {
            if i > 0 {
                far += (place(&points[i]) - place(&points[i - 1])).len();
            }
            let (on, off) = g.beside_guide(place(&points[i]), lift);
            let own = (1.0 - smooth(far / all.max(1e-6) * 5.0)) * ramp(0.12, 0.03, off.abs());
            if own > 0.0 {
                let low = g.beside_guide(on, -0.020).0 - on;
                let p = place(&points[i]) + low * own;
                points[i] = [p.x, p.y, p.z, points[i][3]];
            }
        }
        points
    }

    /// How far over the guide a lock lies on the whole.
    pub fn height(&self, points: &[[f64; 4]]) -> f64 {
        let g = self.over();
        points.iter().map(|p| g.beside_guide(place(p), 0.0).1).sum::<f64>() / points.len().max(1) as f64
    }

    /// The lock further out from the head by `by`; its root stays.
    pub fn lifted(&self, points: &[[f64; 4]], by: f64) -> Vec<[f64; 4]> {
        let n = (points.len() - 1) as f64;
        points
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let q = place(p);
                let out = if q.y >= MID.y { (q - MID).normalized() } else { v(q.x - MID.x, 0.0, q.z - MID.z).normalized() };
                let q = q + out * (by * smooth(i as f64 / n * 3.0));
                [q.x, q.y, q.z, p[3]]
            })
            .collect()
    }

    /// The guide as a net, from the crown down to `low`.
    pub fn guide_net(&self, lift: f64, low: f64) -> crate::mesh::Mesh {
        let g = self.over();
        let most = 1.0 + (MID.y - low).max(0.0) / DROP;
        let rows: Vec<Vec<Vec3>> = (0..=20).map(|j| (0..=36).map(|i| g.shell(rad(f64::from(i) * 10.0 - 180.0), most * (f64::from(j) + 0.02) / 20.02, lift)).collect()).collect();
        crate::mesh::Mesh::grid(&rows, |j, i| [i as f32 / 36.0, j as f32 / 20.0])
    }

    /// The form of one lock made by hand as the finished hair has it, both of them where it has a twin,
    /// and their middle lines.
    pub fn formed(&self, t: &Tress, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) -> (crate::mesh::Mesh, Vec<Vec<Vec3>>) {
        let one = Self { free: vec![t.clone()], combs: Vec::new(), detail: 1.0, ..self.clone() };
        let mut parts = super::HairParts::default();
        let locks = one.by_hand();
        locks.iter().for_each(|l| one.add(&mut parts, l, None, clear));
        let mut out = parts.hair;
        parts.dyed.iter().for_each(|d| out.append(&d.0));
        (out, locks.iter().map(|l| lain(l, clear)).collect())
    }

    /// The middle lines of everything made by hand.
    pub fn lines(&self, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) -> Vec<Line> {
        self.by_hand()
            .into_iter()
            .map(|l| Line {
                group: l.id >= 9000,
                number: if l.id >= 9000 { (l.id - 9000) / 200 } else { (l.id - 5000) / 2 } as usize,
                twin: l.id % 2 == 1,
                path: lain(&l, clear),
                wide: l.wide.clone(),
            })
            .collect()
    }

    /// Any lock as one drawn by hand: as few points as keep its curve.
    fn as_drawn(&self, l: &Lock) -> Tress {
        let n = l.path.len();
        let share = |i: usize| l.steps.get(i).copied().unwrap_or(i as f64 / (n - 1) as f64);
        let wide = |i: usize| {
            l.wide.get(i).copied().unwrap_or_else(|| {
                let t = share(i);
                let grow = if l.root > 0.0 { mix(l.root, 1.0, smooth(t * 3.0)) } else { (mix(l.d[0], l.d[1], t).min(1.0) * std::f64::consts::FRAC_PI_2).sin().max(0.12) * mix(0.30, 1.0, smooth((t + 0.02) * 6.0)) };
                l.width * grow * mix(1.0, l.end, ((t - l.taper) / (1.0 - l.taper)).max(0.0).raised(1.45)).max(0.015)
            })
        };
        let rows: Vec<[f64; 4]> = l.path.iter().enumerate().map(|(i, p)| [p.x, p.y, p.z, wide(i).max(0.0008)]).collect();
        let mut points = few(&rows, 4, 0.005);
        let round = |x: f64| (x * 1e4).round() / 1e4;
        points.iter_mut().for_each(|p| *p = p.map(round));
        let made = l.made.as_deref();
        let own = made.and_then(|m| m.dyed).and_then(|k| self.palette().get(k).copied());
        Tress {
            points,
            form: Form { width: round(l.width), thick: round(l.thick), section: made.map_or(Section::Leaf, |m| m.section), twist: made.map_or(0.0, |m| m.twist), layer: l.layer, color: own.map(|c| c[0]), tips: own.map(|c| c[1]), ..Form::default() },
            mirror: false,
            zone: Some(l.zone),
            follow: l.with.is_some(),
        }
    }

    /// The loose locks of the style and of all groups as locks drawn by hand, to change one by one.
    pub fn loosened(&self, head: &crate::head::Head, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) -> Vec<Tress> {
        self.locks(head).iter().map(|l| self.as_drawn(&Lock { path: lain(l, clear), ..l.clone() })).collect()
    }

    /// The locks of one group in the same way.
    pub fn untangled(&self, c: &Comb, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) -> Vec<Tress> {
        let palette = self.palette();
        self.group(9000, c, &palette).iter().map(|l| self.as_drawn(&Lock { path: lain(l, clear), ..l.clone() })).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::head::{Face, Head};

    fn line() -> Vec<[f64; 4]> {
        vec![[0.10, 1.05, -0.10, 0.02], [0.30, 0.90, 0.05, 0.05], [0.42, 0.62, 0.05, 0.05], [0.44, 0.35, 0.02, 0.04], [0.40, 0.10, 0.00, 0.004]]
    }

    fn near(p: Vec3, line: &[Vec3]) -> f64 {
        line.windows(2).map(|w| { let d = w[1] - w[0]; let t = ((p - w[0]).dot(d) / d.dot(d).max(1e-12)).clamp(0.0, 1.0); (w[0] + d * t - p).len() }).fold(f64::MAX, f64::min)
    }

    fn hair(free: Vec<Tress>) -> Hair {
        Hair { own: false, free, ..Hair::default() }
    }

    fn tress(form: Form) -> Tress {
        Tress { points: line(), form, mirror: false, zone: None, follow: false }
    }

    #[test]
    fn a_lock_goes_through_the_points_it_was_drawn_with() {
        let locks = hair(vec![Tress { mirror: true, ..tress(Form::default()) }]).by_hand();
        assert_eq!(locks.len(), 2);
        for p in line() {
            assert!(near(place(&p), &locks[0].path) < 0.01, "{p:?} is missed");
        }
        assert!(locks[0].path.iter().zip(&locks[1].path).all(|(a, b)| (v(-a.x, a.y, a.z) - *b).len() < 1e-12), "the twin mirrors it");
        // As wide as asked for along the way.
        assert!((locks[0].wide[locks[0].wide.len() / 2] - 0.05).abs() < 0.006);
    }

    #[test]
    fn every_section_closes_facing_outwards() {
        for (name, section) in SECTIONS {
            for twist in [0.0, 300.0] {
                let h = hair(vec![tress(Form { section, twist, ..Form::default() })]);
                let mut parts = super::super::HairParts::default();
                for l in h.by_hand() {
                    h.add(&mut parts, &l, None, &|p, _, _| p);
                }
                let g = &parts.hair;
                let volume: f64 = g.triangles().map(|t| t.map(|i| g.pos[i as usize] - MID)).map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum();
                assert!(volume > 1e-6 && g.pos.iter().all(|p| p.len().is_finite()), "{name} twisted {twist}: {volume}");
            }
        }
    }

    #[test]
    fn a_style_can_be_taken_apart_into_locks() {
        let face = Face::default();
        let head = Head::plain(&face);
        for back in [0.66, 2.0] {
            let h = Hair { back, wave: 0.3, ..Hair::default() };
            let before = h.locks(&head);
            let loose = h.loosened(&head, &|p, _, _| p);
            assert_eq!(loose.len(), before.len());
            let after = Hair { own: false, wave: 0.0, free: loose, ..h }.by_hand();
            let (mut sum, mut n) = (0.0, 0.0);
            for (a, b) in before.iter().zip(&after) {
                assert_eq!((a.zone, a.layer, a.with.is_some()), (b.zone, b.layer, b.with.is_some()));
                for p in &a.path {
                    let d = near(*p, &b.path);
                    assert!(d < 0.03, "a point moved {d}");
                    (sum, n) = (sum + d, n + 1.0);
                }
            }
            assert!(sum / n < 0.004, "moved {} on the whole", sum / n);
        }
    }

    /// Where a shoulder stands in the way a lock bends before it comes there, and stays outside of it.
    #[test]
    fn a_lock_gives_way_little_by_little() {
        let line: Vec<[f64; 4]> = (0..12).map(|i| [0.42, 0.9 - 0.13 * f64::from(i), 0.0, 0.04]).collect();
        let hair = Hair { free: vec![Tress { points: line, ..tress(Form::default()) }], ..Hair::default() };
        // A shelf that comes forward below the chin.
        let shelf = |p: Vec3, _: bool, _: bool| if p.y < -0.05 { v(p.x, p.y, p.z.max(0.16)) } else { p };
        let l = &hair.by_hand()[0];
        let bend = |path: &[Vec3]| path.windows(3).map(|w| (w[1] - w[0]).normalized().dot((w[2] - w[1]).normalized()).clamp(-1.0, 1.0).acos().to_degrees()).fold(0.0, f64::max);
        let (hard, soft): (Vec<Vec3>, _) = (l.path.iter().map(|p| shelf(*p, true, true)).collect(), lain(l, &shelf));
        assert!(bend(&hard) > 60.0 && bend(&soft) < 30.0, "{} degrees, {} without", bend(&soft), bend(&hard));
        assert!(soft.iter().all(|p| (shelf(*p, true, true) - *p).len() < 1e-9), "it lies in the shoulder");
        assert!((soft[0] - l.path[0]).len() < 1e-9, "the root has moved");
        // One of a style, or one that meets nothing, stays as it is.
        assert_eq!(lain(&Lock { made: None, ..l.clone() }, &shelf), hard);
        assert_eq!(lain(l, &|p, _, _| p), l.path);
    }

    #[test]
    fn a_group_has_as_many_locks_as_asked_for() {
        let h = Hair::default();
        for name in COMBS {
            let c = Comb { count: 7, ..Comb::new(name) };
            let locks = h.group(9000, &c, &[]);
            assert_eq!(locks.len(), if c.mirror { 14 } else { 7 }, "{name}");
            assert_eq!(h.untangled(&c, &|p, _, _| p).len(), locks.len());
            assert!(locks.iter().all(|l| l.zone == c.zone && l.path.iter().all(|p| (*p - MID).len() > 0.34)), "{name} grows into the head");
        }
        let far = |c: &Comb| h.group(9000, c, &[])[3].path.last().map_or(0.0, |p| p.y);
        let back = Comb { uneven: 0.0, ..Comb::new("back") };
        assert!((far(&Comb { length: 1.0, ..back.clone() }) - far(&Comb { length: 1.5, ..back }) - 0.5).abs() < 0.02, "length counts in head heights");
    }

    #[test]
    fn a_stroke_changes_the_lock_where_it_goes() {
        let at = |t: f64| { let p = evened(&line(), 101)[(t * 100.0) as usize]; place(&p) };
        let old: Vec<Vec3> = evened(&line(), 50).iter().map(place).collect();
        // Out and back between two places of it: only the stretch between moves.
        let bow: Vec<Vec3> = (0..=20).map(|k| { let t = f64::from(k) / 20.0; at(0.4).lerp(at(0.7), t) + Vec3::X * (0.10 * (std::f64::consts::PI * t).sin()) }).collect();
        let new: Vec<Vec3> = evened(&retouched(&line(), &bow, 0.05), 80).iter().map(place).collect();
        assert!(near(at(0.55) + Vec3::X * 0.10, &new) < 0.03, "it follows the stroke");
        assert!(near(at(0.05), &new) < 0.01 && near(at(0.98), &new) < 0.02, "its ends stay");
        // From the tip onwards: longer.
        let on: Vec<Vec3> = (0..=10).map(|k| at(1.0) - Vec3::Y * (0.03 * f64::from(k))).collect();
        assert!(long(&retouched(&line(), &on, 0.05)) > long(&line()) + 0.25);
        // Away from it, or without a way: nothing.
        assert_eq!(retouched(&line(), &[v(-1.0, 0.0, 0.0), v(-1.0, 1.0, 0.0)], 0.05), line());
        assert_eq!(retouched(&line(), &[at(0.5)], 0.05), line());
        assert!(old.len() == 50 && fitted(&[Vec3::ZERO; 9]).is_empty());
    }

    #[test]
    fn smoothing_keeps_the_ends_and_calms_the_line() {
        let zigzag: Vec<[f64; 4]> = (0..9).map(|i| [if i % 2 == 0 { 0.0 } else { 0.1 }, 1.0 - 0.1 * f64::from(i), 0.0, 0.03]).collect();
        let calm = smoothed(&zigzag, 1.0);
        assert_eq!((calm[0], calm[8]), (zigzag[0], zigzag[8]));
        assert!(long(&calm) < 0.75 * long(&zigzag));
        let turned = placed(&line(), Vec3::ZERO, v(0.0, 0.1, 0.0), [0.0, 180.0, 0.0], 1.0);
        assert!((turned[0][0] + line()[0][0]).abs() < 1e-9 && (turned[0][1] - line()[0][1] - 0.1).abs() < 1e-9);
    }
}
