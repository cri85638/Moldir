//! Painting on a finished character by hand: layers over the picture of a piece, with a brush, an
//! eraser, a bucket, a blur and stickers. Strokes are kept as lines in the picture (`u` to the right,
//! `v` up, 0 to 1) and laid on the surface they lie on, so they cross seams, keep one width on the
//! cloth and stay with it when the body under it changes.

use crate::mesh::Far;
use crate::mesh::{smooth, Mesh, Uv};
use crate::paint::{Image, Rgb};
use crate::stickers::{self, Shape};
use sculta_core::math::Vec3;
use sculta_core::picture::Picture;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::hash::Hasher;
use std::sync::Arc;

pub type Px = [u8; 4];
/// The pixels of a finished layer or picture, shared by all that look at them.
pub type Pixels = Arc<[Px]>;

/// How a layer meets what lies under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blend {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Add,
    Subtract,
    Darken,
    Lighten,
    Soft,
    Hard,
    Dodge,
    Burn,
    Hue,
    Saturation,
    Color,
    Light,
    /// What is painted is cut out of the piece.
    Cut,
}

pub const BLENDS: [(&str, Blend); 17] = [
    ("normal", Blend::Normal),
    ("multiply", Blend::Multiply),
    ("screen", Blend::Screen),
    ("overlay", Blend::Overlay),
    ("add", Blend::Add),
    ("subtract", Blend::Subtract),
    ("darken", Blend::Darken),
    ("lighten", Blend::Lighten),
    ("soft", Blend::Soft),
    ("hard", Blend::Hard),
    ("dodge", Blend::Dodge),
    ("burn", Blend::Burn),
    ("hue", Blend::Hue),
    ("saturation", Blend::Saturation),
    ("color", Blend::Color),
    ("light", Blend::Light),
    ("cut", Blend::Cut),
];

/// Hue from 0 to 6, saturation and lightness of a colour.
pub fn hsl(c: Rgb) -> Rgb {
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let (l, d) = (0.5 * (hi + lo), hi - lo);
    if d < 1e-9 {
        return [0.0, 0.0, l];
    }
    let h = if hi == c[0] { ((c[1] - c[2]) / d).rem_euclid(6.0) } else if hi == c[1] { (c[2] - c[0]) / d + 2.0 } else { (c[0] - c[1]) / d + 4.0 };
    [h, d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-9), l]
}

pub fn from_hsl([h, s, l]: Rgb) -> Rgb {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let m = l - 0.5 * c;
    let k = match h.rem_euclid(6.0) as u8 { 0 => [c, x, 0.0], 1 => [x, c, 0.0], 2 => [0.0, c, x], 3 => [0.0, x, c], 4 => [x, 0.0, c], _ => [c, 0.0, x] };
    k.map(|v| (v + m).clamp(0.0, 1.0))
}

/// Colour `s` over colour `b`.
pub fn blended(mode: Blend, b: Rgb, s: Rgb) -> Rgb {
    let each = |f: fn(f64, f64) -> f64| [0, 1, 2].map(|i| f(b[i], s[i]).clamp(0.0, 1.0));
    let hard = |b: f64, s: f64| if s <= 0.5 { 2.0 * b * s } else { 1.0 - 2.0 * (1.0 - b) * (1.0 - s) };
    match mode {
        Blend::Normal | Blend::Cut => s,
        Blend::Multiply => each(|b, s| b * s),
        Blend::Screen => each(|b, s| b + s - b * s),
        Blend::Overlay => [0, 1, 2].map(|i| hard(s[i], b[i])),
        Blend::Hard => [0, 1, 2].map(|i| hard(b[i], s[i])),
        Blend::Add => each(|b, s| b + s),
        Blend::Subtract => each(|b, s| b - s),
        Blend::Darken => each(f64::min),
        Blend::Lighten => each(f64::max),
        Blend::Soft => each(|b, s| (1.0 - 2.0 * s) * b * b + 2.0 * s * b),
        Blend::Dodge => each(|b, s| if b <= 0.0 { 0.0 } else { b / (1.0 - s).max(1e-6) }),
        Blend::Burn => each(|b, s| if b >= 1.0 { 1.0 } else { 1.0 - (1.0 - b) / s.max(1e-6) }),
        Blend::Hue | Blend::Saturation | Blend::Color | Blend::Light => {
            let (b, s) = (hsl(b), hsl(s));
            from_hsl(match mode { Blend::Hue => [s[0], b[1], b[2]], Blend::Saturation => [b[0], s[1], b[2]], Blend::Color => [s[0], s[1], b[2]], _ => [b[0], b[1], s[2]] })
        }
    }
}

/// What a stroke does where it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tip {
    Paint,
    Erase,
    Blur,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    pub tip: Tip,
    /// Places in the picture and how hard the pen was pressed there, 0 to 1.
    pub points: Vec<[f64; 3]>,
    /// The same as places in space, in metres on the figure at rest, in place of `points`.
    pub near: Vec<Vec3>,
    /// How wide it is: metres on the surface, or a share of the width of the picture when `flat`.
    pub size: f64,
    pub color: Rgb,
    /// 0 a hard edge, 1 soft from the middle on.
    pub soft: f64,
    pub opacity: f64,
    /// Drawn on the flat picture instead of on the surface.
    pub flat: bool,
    /// The other side gets the same.
    pub mirror: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bucket {
    /// Where it is poured out, or none for all of the piece.
    pub at: Option<[f64; 2]>,
    pub near: Option<Vec3>,
    pub color: Rgb,
    /// How far a colour may be from the one there to be filled as well, 0 to 1.
    pub reach: f64,
    pub opacity: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sticker {
    pub shape: Shape,
    pub at: [f64; 2],
    /// The same as a place in space, in metres on the figure at rest, in place of `at`.
    pub near: Option<Vec3>,
    /// Its width: metres, or a share of the width of the picture when `flat`.
    pub size: f64,
    /// Degrees it is turned to the left as one looks at it.
    pub turn: f64,
    pub color: Option<Rgb>,
    pub second: Option<Rgb>,
    pub opacity: f64,
    pub flip: bool,
    pub flat: bool,
    pub mirror: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Stroke(Stroke),
    Bucket(Bucket),
    Sticker(Sticker),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    /// The piece it lies on.
    pub on: String,
    pub name: String,
    pub blend: Blend,
    pub opacity: f64,
    /// Only what is painted already takes colour.
    pub locked: bool,
    pub hidden: bool,
    pub ops: Vec<Op>,
}

/// A piece spread out in its picture.
#[derive(Debug, Clone)]
pub struct Sheet {
    pub w: usize,
    pub h: usize,
    pos: Vec<Vec3>,
    uv: Vec<[f64; 2]>,
    tris: Vec<[u32; 3]>,
    /// The way each triangle faces.
    face: Vec<Vec3>,
    /// Numbers of the triangles near a place in the picture.
    cells: Vec<Vec<u32>>,
    /// Pixels whose middle lies on the piece. Those beside it are painted as well, or its edge would
    /// show the picture under the paint, but none is painted for a triangle it does not belong to.
    own: Vec<bool>,
}

/// How far beside an edge still counts as on it.
const ON: f64 = 1e-9;

/// Cells of the index on each side.
const CELLS: usize = 48;

/// A place on a piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub at: Vec3,
    pub face: Vec3,
    pub uv: [f64; 2],
}

impl Sheet {
    pub fn new(m: &Mesh, w: usize, h: usize) -> Self {
        let uv: Vec<[f64; 2]> = m.uv.iter().map(|u| u.map(f64::from)).collect();
        let tris: Vec<[u32; 3]> = m.triangles().collect();
        let face = tris.iter().map(|t| {
            let p = t.map(|i| m.pos[i as usize]);
            let flat = (p[1] - p[0]).cross(p[2] - p[0]);
            // A sliver may face anywhere: it goes with the surface it lies in.
            let soft = t.iter().filter_map(|i| m.nrm.get(*i as usize)).fold(Vec3::ZERO, |a, n| a + *n);
            if soft.len() > 0.5 && (flat.len() < 1e-10 || flat.dot(soft) <= 0.0) { soft.normalized() } else { flat.normalized() }
        }).collect();
        let mut cells = vec![Vec::new(); CELLS * CELLS];
        for (n, t) in tris.iter().enumerate() {
            let q = t.map(|i| uv[i as usize]);
            let end = |k: usize, f: fn(f64, f64) -> f64| (q.iter().map(|c| c[k]).reduce(f).unwrap_or(0.0) * CELLS as f64).clamp(0.0, CELLS as f64 - 1.0) as usize;
            for y in end(1, f64::min)..=end(1, f64::max) {
                for x in end(0, f64::min)..=end(0, f64::max) {
                    cells[y * CELLS + x].push(n as u32);
                }
            }
        }
        let mut own = vec![false; w * h];
        let mut out = Self { w, h, pos: m.pos.clone(), uv, tris, face, cells, own: Vec::new() };
        for n in 0..out.tris.len() {
            out.pixels(n, 0.0, |i, k| own[i] |= k.iter().all(|k| *k >= -ON));
        }
        out.own = own;
        out
    }

    /// Calls `f` with the pixels in the frame round a triangle and `more` beside it, and the shares of
    /// its corners there. Gives the pixels of its picture, or none if it has no room there.
    fn pixels(&self, n: usize, more: f64, mut f: impl FnMut(usize, [f64; 3])) -> Option<([[f64; 2]; 3], f64)> {
        let (w, h) = (self.w as f64, self.h as f64);
        let q = self.tris[n].map(|i| { let u = self.uv[i as usize]; [u[0] * w - 0.5, (1.0 - u[1]) * h - 0.5] });
        let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
        if area.abs() < 1e-9 {
            return None;
        }
        let end = |k: usize, f: fn(f64, f64) -> f64| q.iter().map(|c| c[k]).reduce(f).unwrap_or(0.0);
        for y in (end(1, f64::min) - more).ceil().max(0.0) as usize..=(end(1, f64::max) + more).floor().clamp(0.0, h - 1.0) as usize {
            for x in (end(0, f64::min) - more).ceil().max(0.0) as usize..=(end(0, f64::max) + more).floor().clamp(0.0, w - 1.0) as usize {
                let s = [x as f64, y as f64];
                let k = [0, 1, 2].map(|i| { let (a, b) = (q[(i + 1) % 3], q[(i + 2) % 3]); ((a[0] - s[0]) * (b[1] - s[1]) - (a[1] - s[1]) * (b[0] - s[0])) / area });
                f(y * self.w + x, k);
            }
        }
        Some((q, area))
    }

    /// Shares of the corners of a triangle at a place in the picture.
    fn shares(&self, n: usize, uv: [f64; 2]) -> Option<[f64; 3]> {
        let q = self.tris[n].map(|i| self.uv[i as usize]);
        let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
        if area.abs() < 1e-14 {
            return None;
        }
        let e = |a: usize, b: usize| ((q[a][0] - uv[0]) * (q[b][1] - uv[1]) - (q[a][1] - uv[1]) * (q[b][0] - uv[0])) / area;
        Some([e(1, 2), e(2, 0), e(0, 1)])
    }

    fn at(&self, n: usize, k: [f64; 3]) -> Vec3 {
        let p = self.tris[n].map(|i| self.pos[i as usize]);
        p[0] * k[0] + p[1] * k[1] + p[2] * k[2]
    }

    /// The place on the surface for one in the picture. Where several surfaces share it, the one
    /// nearest to `last`, or else the outermost.
    pub fn spot(&self, uv: [f64; 2], last: Option<&Spot>) -> Option<Spot> {
        let cell = uv.map(|c| (c * CELLS as f64).clamp(0.0, CELLS as f64 - 1.0) as usize);
        let mut best: Option<(f64, Spot)> = None;
        // A place just beside the edge of a piece still belongs to it.
        for slack in [1e-9, 0.35] {
            for n in &self.cells[cell[1] * CELLS + cell[0]] {
                let n = *n as usize;
                let Some(k) = self.shares(n, uv).filter(|k| k.iter().all(|k| *k >= -slack)) else { continue };
                let k = k.map(|k| k.clamp(0.0, 1.0));
                let sum: f64 = k.iter().sum();
                let (at, face) = (self.at(n, k.map(|k| k / sum)), self.face[n]);
                let far = match last {
                    Some(l) => (at - l.at).len() + 0.02 * (1.0 - face.dot(l.face)),
                    None => -face.dot(Vec3::new(at.x, 0.0, at.z).normalized()) - 0.5 * at.x.far(at.z),
                };
                if best.as_ref().is_none_or(|b| far < b.0) {
                    best = Some((far, Spot { at, face, uv }));
                }
            }
            if best.is_some() {
                break;
            }
        }
        best.map(|b| b.1)
    }

    /// Places on the way from one to the other, where the picture has one: a straight line would cut
    /// through a sleeve instead of going round it.
    fn between(&self, a: &Spot, b: &Spot) -> Vec<Spot> {
        let d = [b.uv[0] - a.uv[0], b.uv[1] - a.uv[1]];
        let n = ((d[0] * self.w as f64).far(d[1] * self.h as f64) / 14.0).ceil().min(80.0) as usize;
        let mut out: Vec<Spot> = Vec::new();
        for k in 1..n {
            let t = k as f64 / n as f64;
            let Some(s) = self.spot([a.uv[0] + d[0] * t, a.uv[1] + d[1] * t], Some(out.last().unwrap_or(a))) else { return Vec::new() };
            out.push(s);
        }
        // From one part of the picture to another it is a jump, and the straight way is right.
        let long: f64 = std::iter::once(a).chain(&out).zip(out.iter().chain([b])).map(|(a, b)| (b.at - a.at).len()).sum();
        if long < 2.5 * (b.at - a.at).len() + 0.004 { out } else { Vec::new() }
    }

    /// The way all of the piece faces round a place: a sticker lies over pleats and folds, not in the
    /// wall of one of them.
    fn facing(&self, s: &Spot, r: f64) -> Vec3 {
        let mut all = s.face * 1e-9;
        for (n, t) in self.tris.iter().enumerate() {
            let p = t.map(|i| self.pos[i as usize]);
            let far = ((p[0] + p[1] + p[2]) / 3.0 - s.at).len();
            // Not the lining, nor what lies behind.
            if far < r && self.face[n].dot(s.face) > -0.35 {
                all += self.face[n] * ((p[1] - p[0]).cross(p[2] - p[0]).len() * (1.0 - far / r));
            }
        }
        all.normalized()
    }

    /// The place of the piece one means by a point beside it, and the way there: straight ahead, so
    /// that a point in front of the figure keeps its height and its side, or else the nearest.
    fn meant(&self, p: Vec3) -> Option<(Vec3, Spot)> {
        let s = self.nearest(p)?;
        let d = s.at - p;
        if d.len() > 0.004 {
            let most = d.x.abs().max(d.y.abs()).max(d.z.abs());
            let way = if d.z.abs() == most { Vec3::Z * d.z.signum() } else if d.x.abs() == most { Vec3::X * d.x.signum() } else { Vec3::Y * d.y.signum() };
            if let Some((_, hit)) = self.pick(p, way).filter(|h| h.0 < 2.0 * d.len() + 0.05) {
                return Some((way, hit));
            }
        }
        Some((if d.len() > 0.004 { d.normalized() } else { -s.face }, s))
    }

    /// The place of the piece nearest to one in space.
    fn nearest(&self, p: Vec3) -> Option<Spot> {
        let mut best: Option<(f64, usize, [f64; 3])> = None;
        for n in 0..self.tris.len() {
            let k = closest(p, self.tris[n].map(|i| self.pos[i as usize]));
            let far = (self.at(n, k) - p).len();
            if best.is_none_or(|b| far < b.0) {
                best = Some((far, n, k));
            }
        }
        best.map(|(_, n, k)| {
            let q = self.tris[n].map(|i| self.uv[i as usize]);
            Spot { at: self.at(n, k), face: self.face[n], uv: [0, 1].map(|c| (0..3).map(|i| q[i][c] * k[i]).sum()) }
        })
    }

    /// A line in space thrown on the piece step by step, each from where it is: so it lies over pleats
    /// as one that is drawn from there.
    fn along(&self, line: &[Vec3]) -> Vec<[f64; 3]> {
        const STEP: f64 = 0.006;
        let ends: Vec<(Vec3, Vec3)> = line.iter().filter_map(|p| self.meant(*p).map(|(way, _)| (*p, way))).collect();
        let mut out = Vec::new();
        for (k, (p, way)) in ends.iter().enumerate() {
            let (q, to) = ends.get(k + 1).unwrap_or(&ends[k]);
            let n = ((*q - *p).len() / STEP).ceil().clamp(1.0, 400.0) as usize;
            for i in 0..n {
                let t = i as f64 / n as f64;
                let from = p.lerp(*q, t);
                let spot = self.pick(from, way.lerp(*to, t).normalized()).map(|s| s.1).or_else(|| self.nearest(from));
                out.extend(spot.map(|s| [s.uv[0].clamp(0.0, 1.0), s.uv[1].clamp(0.0, 1.0), 0.0]));
            }
        }
        out
    }

    /// A place in space that was named becomes one in the picture: only here it is known where a piece
    /// lies in it.
    fn placed(&self, op: &Op) -> Option<Op> {
        match op {
            Op::Sticker(s) => s.near.and_then(|p| self.meant(p)).map(|(_, t)| Op::Sticker(Sticker { at: t.uv, near: None, ..s.clone() })),
            Op::Bucket(b) => b.near.and_then(|p| self.meant(p)).map(|(_, t)| Op::Bucket(Bucket { at: Some(t.uv), near: None, ..b.clone() })),
            Op::Stroke(s) if !s.near.is_empty() => Some(Op::Stroke(Stroke { points: self.along(&s.near), near: Vec::new(), ..s.clone() })),
            Op::Stroke(_) => None,
        }
    }

    /// What a ray meets first.
    pub fn pick(&self, from: Vec3, way: Vec3) -> Option<(f64, Spot)> {
        let mut best: Option<(f64, usize, [f64; 3])> = None;
        for (n, t) in self.tris.iter().enumerate() {
            let p = t.map(|i| self.pos[i as usize]);
            let (a, b) = (p[1] - p[0], p[2] - p[0]);
            let q = way.cross(b);
            let d = a.dot(q);
            if d.abs() < 1e-15 {
                continue;
            }
            let s = from - p[0];
            let u = s.dot(q) / d;
            let r = s.cross(a);
            let v = way.dot(r) / d;
            let far = b.dot(r) / d;
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 1e-6 && best.is_none_or(|b| far < b.0) {
                best = Some((far, n, [1.0 - u - v, u, v]));
            }
        }
        best.map(|(far, n, k)| {
            let q = self.tris[n].map(|i| self.uv[i as usize]);
            let uv = [0, 1].map(|c| (0..3).map(|i| q[i][c] * k[i]).sum());
            // Either side of a sheet can be painted: it faces who looks at it.
            let face = if self.face[n].dot(way) > 0.0 { -self.face[n] } else { self.face[n] };
            (far, Spot { at: self.at(n, k), face, uv })
        })
    }

    /// Calls `f` with every pixel of the triangles that `near` lets through, and its place on the
    /// surface. `near` gets the middle of a triangle, its reach and the way it faces.
    fn each(&self, near: impl Fn(Vec3, f64, Vec3) -> bool, mut f: impl FnMut(usize, Vec3, f64)) {
        let (w, h) = (self.w as f64, self.h as f64);
        for (n, t) in self.tris.iter().enumerate() {
            let p = t.map(|i| self.pos[i as usize]);
            let mid = (p[0] + p[1] + p[2]) / 3.0;
            let reach = p.iter().map(|p| (*p - mid).len()).fold(0.0, f64::max);
            if !near(mid, reach, self.face[n]) {
                continue;
            }
            let q = t.map(|i| { let u = self.uv[i as usize]; [u[0] * w - 0.5, (1.0 - u[1]) * h - 0.5] });
            let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
            // Metres to a pixel here.
            let grain = ((p[1] - p[0]).cross(p[2] - p[0]).len() / area.abs().max(1e-9)).sqrt();
            let slack = [0, 1, 2].map(|i| { let (a, b) = (q[(i + 1) % 3], q[(i + 2) % 3]); -1.5 * (a[0] - b[0]).far(a[1] - b[1]) / area.abs().max(1e-9) });
            self.pixels(n, 1.5, |i, k| {
                let beside = k.iter().any(|k| *k < -ON);
                if beside && (self.own[i] || !k.iter().zip(slack).all(|(k, s)| *k >= s)) {
                    return;
                }
                // What lies beside the piece is painted like its edge.
                let k = k.map(|k| k.max(0.0));
                let sum: f64 = k.iter().sum();
                f(i, (p[0] * k[0] + p[1] * k[1] + p[2] * k[2]) / sum, grain);
            });
        }
    }
}

/// Shares of the corners of a triangle in its place closest to `p`.
pub(crate) fn closest(p: Vec3, [a, b, c]: [Vec3; 3]) -> [f64; 3] {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return [1.0, 0.0, 0.0];
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return [0.0, 1.0, 0.0];
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = d1 / (d1 - d3);
        return [1.0 - t, t, 0.0];
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return [0.0, 0.0, 1.0];
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = d2 / (d2 - d6);
        return [1.0 - t, 0.0, t];
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 >= d3 && d5 >= d6 {
        let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return [0.0, 1.0 - t, t];
    }
    let all = va + vb + vc;
    if all.abs() < 1e-300 { [1.0, 0.0, 0.0] } else { [va / all, vb / all, vc / all] }
}

/// Left, top, right and bottom of nothing.
pub const NOWHERE: [usize; 4] = [usize::MAX, usize::MAX, 0, 0];

/// The smallest area that holds both.
pub fn joined(a: [usize; 4], b: [usize; 4]) -> [usize; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// Which pixels a stroke covers and how much, 0 to 1, and the rows and columns that changed.
#[derive(Debug, Clone)]
pub struct Cover {
    pub on: Vec<f32>,
    /// Left, top, right and bottom, the last two not included.
    pub area: [usize; 4],
}

impl Cover {
    pub fn new(sheet: &Sheet) -> Self {
        Self { on: vec![0.0; sheet.w * sheet.h], area: NOWHERE }
    }

    fn put(&mut self, w: usize, i: usize, k: f64) {
        if k > 0.0 && self.on[i] < k as f32 {
            self.on[i] = k as f32;
            let (x, y) = (i % w, i / w);
            let a = &mut self.area;
            *a = [a[0].min(x), a[1].min(y), a[2].max(x + 1), a[3].max(y + 1)];
        }
    }

    /// Adds the stretch of a stroke from its point `from` on.
    pub fn stroke(&mut self, sheet: &Sheet, s: &Stroke, from: usize) {
        let press = |p: &[f64; 3]| 0.5 * s.size * if p[2] > 0.0 { 0.25 + 0.75 * p[2].min(1.0) } else { 1.0 };
        let w = sheet.w;
        for flip in [false, true].into_iter().take(1 + usize::from(s.mirror)) {
            if s.flat {
                let (fw, fh) = (sheet.w as f64, sheet.h as f64);
                let line: Vec<[f64; 3]> = s.points[from.min(s.points.len() - 1)..].iter().map(|p| [if flip { 1.0 - p[0] } else { p[0] } * fw - 0.5, (1.0 - p[1]) * fh - 0.5, press(p) * fw]).collect();
                let ends = if line.len() < 2 { vec![[line[0], line[0]]] } else { line.windows(2).map(|w| [w[0], w[1]]).collect() };
                for [a, b] in ends {
                    let r = a[2].max(b[2]) + 1.0;
                    for y in (a[1].min(b[1]) - r).max(0.0) as usize..(a[1].max(b[1]) + r + 1.0).clamp(0.0, fh) as usize {
                        for x in (a[0].min(b[0]) - r).max(0.0) as usize..(a[0].max(b[0]) + r + 1.0).clamp(0.0, fw) as usize {
                            let (d, t) = beside([x as f64, y as f64, 0.0], [a[0], a[1], 0.0], [b[0], b[1], 0.0]);
                            self.put(w, y * w + x, edge(d, a[2] + (b[2] - a[2]) * t, s.soft, 1.0));
                        }
                    }
                }
                continue;
            }
            let mut last: Option<Spot> = None;
            let mut line: Vec<(Spot, f64)> = Vec::new();
            // The way there tells which of several surfaces is meant.
            let m = |v: Vec3| if flip { Vec3::new(-v.x, v.y, v.z) } else { v };
            let put = |s: Spot, r: f64, line: &mut Vec<(Spot, f64)>| line.push((Spot { at: m(s.at), face: m(s.face), uv: s.uv }, r));
            for (i, p) in s.points.iter().enumerate() {
                let Some(spot) = sheet.spot([p[0], p[1]], last.as_ref()) else { continue };
                if let Some(old) = last.filter(|_| i > from) {
                    let r = line.last().map_or(press(p), |l| l.1);
                    let way = sheet.between(&old, &spot);
                    let n = way.len() as f64 + 1.0;
                    way.into_iter().enumerate().for_each(|(k, s)| put(s, r + (press(p) - r) * (k as f64 + 1.0) / n, &mut line));
                }
                last = Some(spot);
                if i >= from {
                    put(spot, press(p), &mut line);
                }
            }
            if line.is_empty() {
                continue;
            }
            let ends: Vec<[&(Spot, f64); 2]> = if line.len() < 2 { vec![[&line[0], &line[0]]] } else { line.windows(2).map(|w| [&w[0], &w[1]]).collect() };
            let close = |mid: Vec3, reach: f64, face: Vec3, e: &[&(Spot, f64); 2]| {
                let r = e[0].1.max(e[1].1);
                beside(mid.to_array(), e[0].0.at.to_array(), e[1].0.at.to_array()).0 < 1.3 * r + reach + 0.002 && face.dot(e[0].0.face) > -0.2
            };
            // Only the stretches near a triangle are asked for its pixels.
            let near: RefCell<Vec<usize>> = RefCell::new(Vec::new());
            sheet.each(
                |mid, reach, face| {
                    let mut n = near.borrow_mut();
                    n.clear();
                    n.extend((0..ends.len()).filter(|i| close(mid, reach, face, &ends[*i])));
                    !n.is_empty()
                },
                |i, p, grain| {
                    let k = near.borrow().iter().map(|n| {
                        let [a, b] = ends[*n];
                        let (d, t) = beside(p.to_array(), a.0.at.to_array(), b.0.at.to_array());
                        edge(d, a.1 + (b.1 - a.1) * t, s.soft, grain)
                    }).fold(0.0, f64::max);
                    self.put(w, i, k);
                },
            );
        }
    }
}

/// How far a place lies from the line between two others, and how far along it is beside it.
fn beside(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> (f64, f64) {
    let (p, a, b) = (Vec3::from_array(p), Vec3::from_array(a), Vec3::from_array(b));
    let d = b - a;
    let t = ((p - a).dot(d) / d.dot(d).max(1e-18)).clamp(0.0, 1.0);
    ((a + d * t - p).len(), t)
}

/// How much of a round tip of radius `r` lies at the distance `d`; its edge is never sharper than a pixel.
fn edge(d: f64, r: f64, soft: f64, pixel: f64) -> f64 {
    let wide = (soft * r).max(pixel);
    smooth((r + 0.5 * pixel - d) / wide)
}

fn over(low: Px, c: Rgb, a: f64) -> Px {
    let under = f64::from(low[3]) / 255.0;
    let all = a + under * (1.0 - a);
    if all <= 1e-6 {
        return [0; 4];
    }
    let mix = [0, 1, 2].map(|i| ((c[i] * 255.0 * a + f64::from(low[i]) * under * (1.0 - a)) / all).round().clamp(0.0, 255.0) as u8);
    [mix[0], mix[1], mix[2], (all * 255.0).round() as u8]
}

/// Lays colour on a pixel of a layer; a locked one keeps its opacity.
fn lay(px: &mut Px, c: Rgb, a: f64, locked: bool) {
    if a <= 0.0 || (locked && px[3] == 0) {
        return;
    }
    let to = over(*px, c, a);
    *px = if locked { let k = |i: usize| (f64::from(px[i]) + (c[i] * 255.0 - f64::from(px[i])) * a).round().clamp(0.0, 255.0) as u8; [k(0), k(1), k(2), px[3]] } else { to };
}

fn unit(p: Px) -> Rgb {
    [p[0], p[1], p[2]].map(|c| f64::from(c) / 255.0)
}

/// Puts a finished stroke on a layer, in the part of the picture it covers. `seen` is all that shows up to
/// this layer, for the blur.
pub fn stroked(px: &mut [Px], sheet: &Sheet, s: &Stroke, cover: &Cover, locked: bool, seen: &dyn Fn() -> Vec<Px>) {
    let [x0, y0, x1, y1] = cover.area;
    let soft = (s.tip == Tip::Blur && x1 > x0).then(|| blurred(&seen(), sheet, cover.area, s));
    for y in y0..y1.max(y0) {
        for x in x0..x1.max(x0) {
            let i = y * sheet.w + x;
            let a = f64::from(cover.on[i]) * s.opacity;
            if a <= 0.0 {
                continue;
            }
            match s.tip {
                Tip::Paint => lay(&mut px[i], s.color, a, locked),
                Tip::Erase => if !locked { px[i][3] = (f64::from(px[i][3]) * (1.0 - a)).round() as u8 },
                Tip::Blur => if let Some(b) = &soft { let c = b[(y - y0) * (x1 - x0) + x - x0]; lay(&mut px[i], unit(c), a * f64::from(c[3]) / 255.0, locked) },
            }
        }
    }
}

/// What lies in an area with the colours of its neighbourhood, as far as a quarter of the brush.
fn blurred(px: &[Px], sheet: &Sheet, [x0, y0, x1, y1]: [usize; 4], s: &Stroke) -> Vec<Px> {
    // A brush on the surface is measured by the size of a pixel there.
    let across = if s.flat {
        s.size * sheet.w as f64
    } else {
        let mid = s.points.get(s.points.len() / 2).and_then(|p| { let q = [p[0], p[1]]; Some((sheet.spot(q, None)?, sheet.spot([q[0] + 2.0 / sheet.w as f64, q[1]], None)?)) });
        mid.map_or(16.0, |(a, b)| 2.0 * s.size / (a.at - b.at).len().max(1e-5))
    };
    let r = (0.25 * across).round().clamp(1.0, 40.0) as usize;
    let (left, top) = (x0.saturating_sub(2 * r), y0.saturating_sub(2 * r));
    let (w, h) = ((x1 + 2 * r).min(sheet.w) - left, (y1 + 2 * r).min(sheet.h) - top);
    let mut now: Vec<[f32; 4]> = (0..w * h).map(|i| { let p = px[(top + i / w) * sheet.w + left + i % w]; let a = f32::from(p[3]) / 255.0; [f32::from(p[0]) * a, f32::from(p[1]) * a, f32::from(p[2]) * a, a] }).collect();
    for _ in 0..2 {
        for (many, step, lines, jump) in [(w, 1, h, w), (h, w, w, 1)] {
            let old = now.clone();
            for l in 0..lines {
                let at = |k: usize| old[l * jump + k.min(many - 1) * step];
                let mut sum = [0.0f32; 4];
                (0..=2 * r).for_each(|k| { let p = at(k.saturating_sub(r)); (0..4).for_each(|c| sum[c] += p[c]) });
                for k in 0..many {
                    now[l * jump + k * step] = sum.map(|c| c / (2 * r + 1) as f32);
                    let (go, come) = (at(k.saturating_sub(r)), at(k + r + 1));
                    (0..4).for_each(|c| sum[c] += come[c] - go[c]);
                }
            }
        }
    }
    (0..(y1 - y0) * (x1 - x0))
        .map(|i| {
            let p = now[(y0 - top + i / (x1 - x0)) * w + x0 - left + i % (x1 - x0)];
            let k = |c: usize| (p[c] / p[3].max(1e-4)).round().clamp(0.0, 255.0) as u8;
            [k(0), k(1), k(2), (p[3] * 255.0).round().clamp(0.0, 255.0) as u8]
        })
        .collect()
}

impl Bucket {
    fn pour(&self, px: &mut [Px], sheet: &Sheet, locked: bool, seen: &dyn Fn() -> Vec<Px>) {
        let Some(at) = self.at else {
            px.iter_mut().for_each(|p| lay(p, self.color, self.opacity, locked));
            return;
        };
        let (w, h) = (sheet.w, sheet.h);
        let look = seen();
        let from = ((1.0 - at[1]).clamp(0.0, 0.999_999) * h as f64) as usize * w + (at[0].clamp(0.0, 0.999_999) * w as f64) as usize;
        let like = look[from];
        let near = |p: Px| (0..4).all(|k| f64::from(p[k].abs_diff(like[k])) <= self.reach * 255.0 + 0.5);
        let mut on = vec![false; w * h];
        let mut todo = vec![from];
        on[from] = true;
        while let Some(i) = todo.pop() {
            let (x, y) = (i % w, i / w);
            for n in [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < h).then(|| i + w)].into_iter().flatten() {
                if !on[n] && near(look[n]) {
                    on[n] = true;
                    todo.push(n);
                }
            }
        }
        // One pixel over the edge, or a thin line of the old colour would stay.
        for i in 0..w * h {
            let beside = !on[i] && ((i % w > 0 && on[i - 1]) || (i % w + 1 < w && on[i + 1]) || (i >= w && on[i - w]) || (i + w < w * h && on[i + w]));
            if on[i] || beside {
                lay(&mut px[i], self.color, self.opacity * if beside { 0.6 } else { 1.0 }, locked);
            }
        }
    }
}

impl Sticker {
    /// Lays it on the surface like a real one: straight on along the way the cloth faces.
    pub fn stick(&self, px: &mut [Px], sheet: &Sheet, locked: bool) -> [usize; 4] {
        let (s, c) = self.turn.to_radians().sin_cos();
        let mut area = NOWHERE;
        // Pixels on the edge between two triangles are met twice, and laid once.
        let mut done = vec![false; px.len()];
        let mut put = |i: usize, x: f64, y: f64, grain: f64, flip: bool| {
            let (x, y) = (x * c + y * s, y * c - x * s);
            let x = if self.flip != flip { -x } else { x };
            let half = 0.5 * self.size;
            if let Some((color, a)) = stickers::at(&self.shape, [x / half, y / half], grain / half, self.color, self.second) {
                if done[i] || a <= 0.0 {
                    return;
                }
                done[i] = true;
                lay(&mut px[i], color, a * self.opacity, locked);
                area = joined(area, [i % sheet.w, i / sheet.w, i % sheet.w + 1, i / sheet.w + 1]);
            }
        };
        for flip in [false, true].into_iter().take(1 + usize::from(self.mirror)) {
            if self.flat {
                let (w, h) = (sheet.w as f64, sheet.h as f64);
                let at = [if flip { 1.0 - self.at[0] } else { self.at[0] } * w, (1.0 - self.at[1]) * h];
                let r = 0.75 * self.size * w + 1.0;
                for y in (at[1] - r).max(0.0) as usize..(at[1] + r).clamp(0.0, h) as usize {
                    for x in (at[0] - r).max(0.0) as usize..(at[0] + r).clamp(0.0, w) as usize {
                        put(y * sheet.w + x, (x as f64 + 0.5 - at[0]) / w, (at[1] - y as f64 - 0.5) / w, 1.0 / w, flip);
                    }
                }
                continue;
            }
            let Some(mut spot) = sheet.spot(self.at, None) else { continue };
            spot.face = sheet.facing(&spot, 0.5 * self.size);
            if flip {
                (spot.at.x, spot.face.x) = (-spot.at.x, -spot.face.x);
            }
            let up = if spot.face.y.abs() > 0.95 { Vec3::Z } else { Vec3::Y };
            let right = up.cross(spot.face).normalized();
            let up = spot.face.cross(right);
            let r = 0.75 * self.size;
            sheet.each(
                |mid, reach, face| (mid - spot.at).len() < r + reach && face.dot(spot.face) > 0.0,
                |i, p, grain| { let d = p - spot.at; put(i, d.dot(right), d.dot(up), grain, flip) },
            );
        }
        area
    }
}

/// A number for what something is made of.
pub fn digest(x: &dyn std::fmt::Debug) -> u64 {
    struct Into(std::collections::hash_map::DefaultHasher);
    impl std::fmt::Write for Into {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            self.0.write(s.as_bytes());
            Ok(())
        }
    }
    let mut h = Into(std::collections::hash_map::DefaultHasher::new());
    let _ = write!(h, "{x:?}");
    h.0.finish()
}

/// A number for the form of a mesh and its place in the picture.
pub fn of_mesh(m: &Mesh) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    m.pos.iter().flat_map(|p| p.to_array()).for_each(|c| h.write_i64((c * 1e5).round() as i64));
    m.uv.iter().flatten().for_each(|c| h.write_u32(c.to_bits()));
    m.quads.iter().flatten().for_each(|i| h.write_u32(*i));
    h.finish()
}

thread_local! {
    /// Layers as they were painted, by what is on them: a new stroke does not paint the old ones again.
    static PAINTED: RefCell<Vec<(u64, Pixels)>> = const { RefCell::new(Vec::new()) };
}
const MOST_PAINTED: usize = 6;

fn painted(key: u64) -> Option<Pixels> {
    PAINTED.with(|p| {
        let mut p = p.borrow_mut();
        let i = p.iter().position(|e| e.0 == key)?;
        let e = p.remove(i);
        p.push(e);
        p.last().map(|e| Arc::clone(&e.1))
    })
}

fn keep(key: u64, px: &Pixels) {
    PAINTED.with(|p| {
        let mut p = p.borrow_mut();
        if !p.iter().any(|e| e.0 == key) {
            if p.len() >= MOST_PAINTED {
                p.remove(0);
            }
            p.push((key, Arc::clone(px)));
        }
    });
}

/// The picture of a piece with what it is painted on.
#[derive(Debug, Clone)]
pub struct Canvas {
    pub sheet: Arc<Sheet>,
    pub base: Pixels,
    /// What tells this canvas from others.
    pub key: u64,
}

impl Canvas {
    pub fn new(m: &Mesh, base: &Image) -> Self {
        let (w, h, px) = roomy(base);
        let sheet = Sheet::new(m, w, h);
        let key = digest(&(w, h, of_mesh(m), base.digest()));
        Self { sheet: Arc::new(sheet), base: px.into(), key }
    }

    /// Under what a layer is kept with the first `n` things that were done on it.
    fn layer_key<'a>(&self, l: &'a Layer, under: &[&Layer]) -> impl Fn(usize) -> u64 + 'a {
        // Only the blur and the bucket look at what lies below.
        let looks = l.ops.iter().any(|o| matches!(o, Op::Bucket(b) if b.at.is_some()) || matches!(o, Op::Stroke(s) if s.tip == Tip::Blur));
        let ground = if looks { digest(&under.iter().filter(|l| !l.hidden).collect::<Vec<_>>()) } else { 0 };
        let own = self.key;
        move |n: usize| digest(&(own, ground, l.locked, looks.then_some((l.blend, l.opacity.to_bits())), &l.ops[..n]))
    }

    /// Notes the pixels of a layer that were painted step by step.
    pub fn remember(&self, l: &Layer, under: &[&Layer], px: Pixels) {
        keep(self.layer_key(l, under)(l.ops.len()), &px);
    }

    /// The pixels of one layer. `under` are the layers below it, which the bucket and the blur look at.
    pub fn layer(&self, l: &Layer, under: &[&Layer]) -> Pixels {
        let key = self.layer_key(l, under);
        // Up to a few strokes back it may be known.
        let mut from = 0;
        let mut px: Pixels = vec![[0; 4]; self.base.len()].into();
        for n in (l.ops.len().saturating_sub(3)..=l.ops.len()).rev() {
            if let Some(known) = painted(key(n)) {
                (from, px) = (n, known);
                break;
            }
        }
        if from == l.ops.len() {
            return px;
        }
        let low = std::cell::OnceCell::new();
        let mut now = px.to_vec();
        for op in &l.ops[from..] {
            let before = now.clone();
            let seen = || {
                let mut out: Vec<Px> = low.get_or_init(|| self.composed(under)).clone();
                laid(&mut out, &before, l, None);
                out
            };
            self.done(&mut now, op, l.locked, &seen);
        }
        let px: Pixels = now.into();
        keep(key(l.ops.len()), &px);
        px
    }

    /// One step more on a layer.
    pub fn done(&self, px: &mut [Px], op: &Op, locked: bool, seen: &dyn Fn() -> Vec<Px>) {
        match self.sheet.placed(op).as_ref().unwrap_or(op) {
            Op::Stroke(s) => {
                let mut c = Cover::new(&self.sheet);
                c.stroke(&self.sheet, s, 0);
                stroked(px, &self.sheet, s, &c, locked, seen);
            }
            Op::Bucket(b) => b.pour(px, &self.sheet, locked, seen),
            Op::Sticker(s) => { s.stick(px, &self.sheet, locked); }
        }
    }

    /// All layers over the picture, the lowest first.
    pub fn composed(&self, layers: &[&Layer]) -> Vec<Px> {
        let mut out = self.base.to_vec();
        for (i, l) in layers.iter().enumerate().filter(|(_, l)| !l.hidden && l.opacity > 0.0) {
            laid(&mut out, &self.layer(l, &layers[..i]), l, None);
        }
        out
    }

    pub fn image(&self, layers: &[&Layer]) -> Image {
        Image::from_rgba(self.sheet.w, self.sheet.h, self.composed(layers))
    }
}

/// Lays the pixels of a layer over what is there, all of them or those in an area of a picture `w` wide.
pub fn laid(low: &mut [Px], px: &[Px], l: &Layer, area: Option<([usize; 4], usize)>) {
    let one = |low: &mut Px, p: Px| {
        let a = f64::from(p[3]) / 255.0 * l.opacity;
        if a <= 0.0 {
            return;
        }
        if l.blend == Blend::Cut {
            low[3] = (f64::from(low[3]) * (1.0 - a)).round() as u8;
            return;
        }
        let b = unit(*low);
        let c = blended(l.blend, b, unit(p));
        let k = |i: usize| ((b[i] + (c[i] - b[i]) * a) * 255.0).round().clamp(0.0, 255.0) as u8;
        *low = [k(0), k(1), k(2), low[3]];
    };
    match area {
        None => low.iter_mut().zip(px).for_each(|(a, b)| one(a, *b)),
        Some(([x0, y0, x1, y1], w)) => (y0..y1).flat_map(|y| (x0..x1).map(move |x| y * w + x)).for_each(|i| one(&mut low[i], px[i])),
    }
}

/// The pixels of a picture, enlarged where there would be no room to paint.
fn roomy(i: &Image) -> (usize, usize, Vec<Px>) {
    let long = i.w.max(i.h);
    if long >= 1024 {
        return (i.w, i.h, i.pixels());
    }
    let k = if long < 16 { 512.0 / long as f64 } else { (1024.0 / long as f64).min(8.0) };
    let (w, h) = ((i.w as f64 * k).round() as usize, (i.h as f64 * k).round() as usize);
    let px = (0..w * h).map(|n| i.at(((n % w) as f64 + 0.5) / w as f64, 1.0 - ((n / w) as f64 + 0.5) / h as f64)).collect();
    (w, h, px)
}

/// The numbers of the pieces of a mesh that hang together, vertex by vertex.
fn clumps(m: &Mesh) -> (Vec<u32>, usize) {
    let mut top: Vec<u32> = (0..m.pos.len() as u32).collect();
    fn root(top: &mut [u32], mut i: u32) -> u32 {
        while top[i as usize] != i {
            top[i as usize] = top[top[i as usize] as usize];
            i = top[i as usize];
        }
        i
    }
    for q in &m.quads {
        for k in 1..4 {
            let (a, b) = (root(&mut top, q[0]), root(&mut top, q[k]));
            top[a.max(b) as usize] = a.min(b);
        }
    }
    let mut number = HashMap::new();
    let of: Vec<u32> = (0..m.pos.len() as u32).map(|i| { let r = root(&mut top, i); let n = number.len() as u32; *number.entry(r).or_insert(n) }).collect();
    (of, number.len())
}

/// Whether places of a piece share a place in its picture, or have none: then it cannot be painted as it is.
pub fn crowded(m: &Mesh) -> bool {
    const N: usize = 96;
    let (of, many) = clumps(m);
    let (mut all, mut each) = (vec![false; N * N], 0usize);
    let mut own: Vec<Vec<usize>> = vec![Vec::new(); many];
    let mut area = 0.0;
    for t in m.triangles() {
        let q = t.map(|i| m.uv[i as usize].map(f64::from));
        let a = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
        area += a.abs();
        if q.iter().any(|c| c.iter().any(|c| !(-0.01..=1.01).contains(c))) {
            return true;
        }
        let end = |k: usize, f: fn(f64, f64) -> f64| (q.iter().map(|c| c[k]).reduce(f).unwrap_or(0.0) * N as f64).clamp(0.0, N as f64);
        for y in end(1, f64::min).round() as usize..end(1, f64::max).round() as usize {
            for x in end(0, f64::min).round() as usize..end(0, f64::max).round() as usize {
                own[of[t[0] as usize] as usize].push(y * N + x);
            }
        }
    }
    for mut o in own {
        o.sort_unstable();
        o.dedup();
        each += o.len();
        o.iter().for_each(|i| all[*i] = true);
    }
    let covered = all.iter().filter(|a| **a).count();
    area < 0.01 || each as f64 > 1.35 * covered.max(1) as f64
}

/// Where every patch of a piece lies in the picture now, and where it lay before it was [`spread`], by
/// `from`, the old vertex of each new one: left, low, right, high.
pub fn patches(old: &Mesh, new: &Mesh, from: &[u32]) -> Vec<[[f64; 4]; 2]> {
    let (of, many) = clumps(new);
    let mut ends = vec![[[f64::MAX, f64::MAX, f64::MIN, f64::MIN]; 2]; many];
    for (i, k) in of.iter().enumerate() {
        for (e, u) in ends[*k as usize].iter_mut().zip([new.uv[i], old.uv[from[i] as usize]]) {
            let u = u.map(f64::from);
            *e = [e[0].min(u[0]), e[1].min(u[1]), e[2].max(u[0]), e[3].max(u[1])];
        }
    }
    ends
}

/// The same piece with a place of its own in the picture for every part of it, and the number of
/// the old vertex for each new one.
pub fn spread(m: &Mesh, image: &Image) -> (Mesh, Image, Vec<u32>) {
    let (of, many) = clumps(m);
    let flat = m.triangles().map(|t| { let q = t.map(|i| m.uv[i as usize].map(f64::from)); ((q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1])).abs() }).sum::<f64>() < 0.01;
    // Without places of its own, a piece is laid out by the way its faces look.
    let (m, of, many, from) = if flat { boxed(m) } else { (m.clone(), of, many, (0..m.pos.len() as u32).collect()) };
    let mut ends = vec![[f64::MAX, f64::MAX, f64::MIN, f64::MIN]; many];
    for (u, k) in m.uv.iter().zip(&of) {
        let (e, u) = (&mut ends[*k as usize], u.map(f64::from));
        *e = [e[0].min(u[0]), e[1].min(u[1]), e[2].max(u[0]), e[3].max(u[1])];
    }
    // Pixels for a step of one in the old picture; laid out on the box, for a metre.
    let dense = if flat { [1600.0; 2] } else { [image.w.max(128) as f64, image.h.max(128) as f64] };
    const GAP: f64 = 6.0;
    let layout = |k: f64| {
        let wide = 2048.0;
        let (mut x, mut y, mut row) = (GAP, GAP, 0.0f64);
        let at: Vec<[f64; 2]> = ends
            .iter()
            .map(|e| {
                let (w, h) = (((e[2] - e[0]) * dense[0] * k).max(4.0), ((e[3] - e[1]) * dense[1] * k).max(4.0));
                if x + w + GAP > wide {
                    (x, y, row) = (GAP, y + row + 2.0 * GAP, 0.0);
                }
                let at = [x, y];
                (x, row) = (x + w + 2.0 * GAP, row.max(h));
                at
            })
            .collect();
        (at, y + row + GAP)
    };
    let mut k = 2.0;
    let (at, tall) = loop {
        let (at, tall) = layout(k);
        if tall <= 2048.0 && ends.iter().all(|e| (e[2] - e[0]) * dense[0] * k + 2.0 * GAP < 2048.0) || k < 0.02 {
            break (at, tall);
        }
        k *= 0.92;
    };
    let (w, h) = (2048usize, (tall.max(64.0) as usize).next_power_of_two().min(2048));
    let mut px: Vec<Px> = vec![image.at(0.5, 0.5); w * h];
    for (e, a) in ends.iter().zip(&at) {
        let size = [(e[2] - e[0]) * dense[0] * k, (e[3] - e[1]) * dense[1] * k];
        for y in (a[1] - GAP).max(0.0) as usize..((a[1] + size[1].max(4.0) + GAP) as usize).min(h) {
            for x in (a[0] - GAP).max(0.0) as usize..((a[0] + size[0].max(4.0) + GAP) as usize).min(w) {
                let u = e[0] + (x as f64 + 0.5 - a[0]) / (dense[0] * k);
                let v = e[3] - (y as f64 + 0.5 - a[1]) / (dense[1] * k);
                px[y * w + x] = if flat { image.at(0.5, 0.5) } else { image.at(u, v.clamp(0.0, 1.0)) };
            }
        }
    }
    let mut out = m;
    for (u, c) in out.uv.iter_mut().zip(&of) {
        let (e, a) = (ends[*c as usize], at[*c as usize]);
        let x = a[0] + (f64::from(u[0]) - e[0]) * dense[0] * k;
        let y = a[1] + (e[3] - f64::from(u[1])) * dense[1] * k;
        *u = [(x / w as f64) as f32, (1.0 - y / h as f64) as f32];
    }
    (out, Image::from_rgba(w, h, px), from)
}

/// A mesh cut where its faces turn to another of six sides, each part laid flat in metres.
fn boxed(m: &Mesh) -> (Mesh, Vec<u32>, usize, Vec<u32>) {
    let side = |q: &[u32; 4]| {
        let p = q.map(|i| m.pos[i as usize]);
        let n = (p[2] - p[0]).cross(if q[2] == q[3] { p[1] - p[0] } else { p[3] - p[1] }) * if q[2] == q[3] { -1.0 } else { 1.0 };
        let a = n.to_array();
        let k = (0..3).max_by(|i, j| a[*i].abs().total_cmp(&a[*j].abs())).unwrap_or(0);
        2 * k + usize::from(a[k] < 0.0)
    };
    let mut out = Mesh::default();
    let (mut known, mut from): (HashMap<(u32, usize), u32>, Vec<u32>) = (HashMap::new(), Vec::new());
    for q in &m.quads {
        let s = side(q);
        let new = q.map(|i| {
            *known.entry((i, s)).or_insert_with(|| {
                let (p, back) = (m.pos[i as usize], if s % 2 == 1 { -1.0 } else { 1.0 });
                let uv: Uv = match s / 2 { 0 => [(-p.z * back) as f32, p.y as f32], 1 => [p.x as f32, (-p.z * back) as f32], _ => [(p.x * back) as f32, p.y as f32] };
                out.pos.push(p);
                out.uv.push(uv);
                if let Some(n) = m.nrm.get(i as usize) { out.nrm.push(*n) }
                if let Some(s) = m.skin.get(i as usize) { out.skin.push(*s) }
                from.push(i);
                (out.pos.len() - 1) as u32
            })
        });
        out.quads.push(new);
    }
    let (of, many) = clumps(&out);
    (out, of, many, from)
}

/// A picture for a sticker, shared by all that use it.
pub type Glued = Arc<Picture>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::v;

    /// Half a tube on each side of its picture: a seam in front and one behind.
    fn tube() -> Mesh {
        let mut m = Mesh::default();
        for side in 0..2 {
            let rows: Vec<Vec<Vec3>> = (0..=8).map(|j| (0..=16).map(|i| { let a = std::f64::consts::PI * (f64::from(i) / 16.0 + f64::from(side)); v(0.1 * a.sin(), 0.05 * f64::from(j), 0.1 * a.cos()) }).collect()).collect();
            // The second half lies upside down in the picture.
            let g = Mesh::grid(&rows, |j, i| { let (x, y) = (i as f32 / 16.0, j as f32 / 8.0); if side == 0 { [0.05 + 0.4 * x, 0.05 + 0.9 * y] } else { [0.95 - 0.4 * x, 0.95 - 0.9 * y] } });
            m.append(&g);
        }
        m
    }

    fn stroke(points: Vec<[f64; 3]>, size: f64) -> Stroke {
        Stroke { tip: Tip::Paint, points, near: Vec::new(), size, color: [1.0, 0.0, 0.0], soft: 0.0, opacity: 1.0, flat: false, mirror: false }
    }

    fn layer(ops: Vec<Op>) -> Layer {
        Layer { on: "top".into(), name: String::new(), blend: Blend::Normal, opacity: 1.0, locked: false, hidden: false, ops }
    }

    #[test]
    fn colours_meet_as_in_any_editor() {
        let of = |m, b: f64, s: f64| blended(m, [b; 3], [s; 3])[0];
        for (m, want) in [(Blend::Normal, 0.8), (Blend::Multiply, 0.32), (Blend::Screen, 0.88), (Blend::Overlay, 0.64), (Blend::Hard, 0.76), (Blend::Add, 1.0), (Blend::Subtract, 0.0), (Blend::Darken, 0.4), (Blend::Lighten, 0.8), (Blend::Dodge, 1.0), (Blend::Burn, 0.25)] {
            assert!((of(m, 0.4, 0.8) - want).abs() < 1e-9, "{m:?}: {}", of(m, 0.4, 0.8));
        }
        for c in [[0.2, 0.5, 0.9], [0.9, 0.1, 0.4], [0.3, 0.3, 0.3], [0.0, 1.0, 0.2]] {
            assert!(from_hsl(hsl(c)).iter().zip(c).all(|(a, b)| (a - b).abs() < 1e-9));
        }
        let hue = blended(Blend::Color, [0.5; 3], [1.0, 0.0, 0.0]);
        assert!(hue[0] > 0.9 && hue[1] < 0.1);
    }

    #[test]
    fn a_stroke_goes_over_a_seam_without_a_gap() {
        let m = tube();
        let sheet = Sheet::new(&m, 256, 256);
        // From one half to the other across the seam behind, at half height.
        let line: Vec<[f64; 3]> = [[0.35, 0.5, 0.0], [0.44, 0.5, 0.0], [0.94, 0.5, 0.0], [0.85, 0.5, 0.0]].to_vec();
        let mut c = Cover::new(&sheet);
        c.stroke(&sheet, &stroke(line, 0.03), 0);
        // Every place of the tube within reach of the line round it is covered, nothing further off.
        let (mut seen, mut both) = (0, [0, 0]);
        for (i, on) in c.on.iter().enumerate() {
            let uv = [(i % 256) as f64 / 256.0 + 1.0 / 512.0, 1.0 - (i / 256) as f64 / 256.0 - 1.0 / 512.0];
            let Some(s) = sheet.spot(uv, None).filter(|_| (0.06..0.44).contains(&uv[0]) || (0.56..0.94).contains(&uv[0])) else { continue };
            let behind = (s.at.x.atan2(-s.at.z)).abs();
            let up = (s.at.y - 0.2).abs();
            if behind < 0.55 && up < 0.012 {
                assert!(*on > 0.9, "a gap at {uv:?}, {behind} from the seam: {}", *on);
                both[usize::from(uv[0] > 0.5)] += 1;
            }
            if up > 0.018 || behind > 1.1 {
                assert!(*on < 0.1, "too wide at {uv:?}");
            }
            seen += 1;
        }
        assert!(seen > 10_000 && both.iter().all(|n| *n > 100), "{seen} {both:?}");
        // Going on with a stroke gives what the whole stroke gives.
        let s = stroke(vec![[0.2, 0.3, 0.5], [0.3, 0.6, 1.0], [0.4, 0.4, 0.2]], 0.04);
        let (mut a, mut b) = (Cover::new(&sheet), Cover::new(&sheet));
        a.stroke(&sheet, &s, 0);
        b.stroke(&sheet, &Stroke { points: s.points[..2].to_vec(), ..s.clone() }, 0);
        b.stroke(&sheet, &s, 1);
        assert_eq!((a.on, a.area), (b.on, b.area));
    }

    #[test]
    fn a_half_clear_sticker_is_laid_once_everywhere() {
        let sheet = Sheet::new(&tube(), 256, 256);
        let half = Sticker { shape: stickers::Shape::Drawn(stickers::SHAPES.iter().position(|s| s.0 == "square").expect("square")), at: [0.25, 0.5], near: None, size: 0.08, turn: 20.0, color: Some([0.0, 0.0, 1.0]), second: None, opacity: 0.4, flip: false, mirror: false, flat: false };
        let mut px = vec![Px::default(); 256 * 256];
        half.stick(&mut px, &sheet, false);
        let all: Vec<f64> = px.iter().map(|p| f64::from(p[3]) / 255.0).filter(|a| *a > 0.0).collect();
        assert!(all.len() > 500, "only {} pixels", all.len());
        assert!(all.iter().all(|a| *a < 0.41), "an edge between two triangles is laid twice: {}", all.iter().copied().fold(0.0, f64::max));
    }

    #[test]
    fn layers_cover_uncover_and_keep_to_what_is_painted() {
        let m = tube();
        let c = Canvas::new(&m, &Image::flat([0.0, 0.0, 1.0]));
        assert_eq!((c.sheet.w, c.sheet.h), (512, 512));
        let at = |px: &[Px], uv: [f64; 2]| px[((1.0 - uv[1]) * 512.0) as usize * 512 + (uv[0] * 512.0) as usize];
        let line = stroke(vec![[0.10, 0.5, 0.0], [0.40, 0.5, 0.0]], 0.08);
        let rub = Stroke { tip: Tip::Erase, ..stroke(vec![[0.25, 0.5, 0.0]], 0.04) };
        let green = Bucket { at: None, near: None, color: [0.0, 1.0, 0.0], reach: 0.1, opacity: 1.0 };
        let painted = c.composed(&[&layer(vec![Op::Stroke(line.clone()), Op::Stroke(rub)])]);
        assert_eq!(at(&painted, [0.15, 0.5]), [255, 0, 0, 255]);
        assert_eq!(at(&painted, [0.25, 0.5]), [0, 0, 255, 255], "rubbed out down to the cloth");
        assert_eq!(at(&painted, [0.15, 0.9]), [0, 0, 255, 255]);
        // On a locked layer the bucket colours only what is painted.
        let mut l = layer(vec![Op::Stroke(line.clone())]);
        let red = c.layer(&l, &[]);
        l.ops.push(Op::Bucket(green.clone()));
        let locked = c.composed(&[&Layer { locked: true, ops: vec![Op::Stroke(line.clone()), Op::Bucket(green.clone())], ..l.clone() }]);
        assert!(red.iter().any(|p| p[3] > 0) && at(&c.composed(&[&l]), [0.15, 0.9]) == [0, 255, 0, 255]);
        assert_eq!(at(&locked, [0.15, 0.9]), [0, 0, 255, 255], "nothing was painted there");
        // Poured beside a line it stops at it.
        let two = layer(vec![Op::Stroke(Stroke { flat: true, size: 0.05, ..stroke(vec![[0.0, 0.5, 0.0], [1.0, 0.5, 0.0]], 0.0) }), Op::Bucket(Bucket { at: Some([0.3, 0.8]), ..green })]);
        let px = c.composed(&[&two]);
        assert_eq!((at(&px, [0.9, 0.9]), at(&px, [0.3, 0.2])), ([0, 255, 0, 255], [0, 0, 255, 255]));
        // Cut out, half hidden and hidden.
        let hole = c.composed(&[&Layer { blend: Blend::Cut, ..layer(vec![Op::Stroke(line.clone())]) }]);
        assert_eq!((at(&hole, [0.2, 0.5])[3], at(&hole, [0.2, 0.9])[3]), (0, 255));
        assert_eq!(at(&c.composed(&[&Layer { opacity: 0.5, ..layer(vec![Op::Stroke(line.clone())]) }]), [0.2, 0.5]), [128, 0, 128, 255]);
        assert_eq!(c.composed(&[&Layer { hidden: true, ..layer(vec![Op::Stroke(line)]) }]), c.base.to_vec());
    }

    #[test]
    fn a_blur_softens_an_edge() {
        let m = tube();
        let c = Canvas::new(&m, &Image::flat([1.0; 3]));
        let hard = Stroke { flat: true, size: 0.2, ..stroke(vec![[0.1, 0.5, 0.0], [0.4, 0.5, 0.0]], 0.0) };
        let soft = Stroke { tip: Tip::Blur, flat: true, size: 0.2, ..stroke(vec![[0.1, 0.6, 0.0], [0.4, 0.6, 0.0]], 0.0) };
        let steps = |px: &[Px]| (0..511).map(|y| i32::from(px[y * 512 + 128][1]).abs_diff(i32::from(px[(y + 1) * 512 + 128][1]))).filter(|d| *d > 60).count();
        assert!(steps(&c.composed(&[&layer(vec![Op::Stroke(hard.clone())])])) == 2);
        assert!(steps(&c.composed(&[&layer(vec![Op::Stroke(hard), Op::Stroke(soft)])])) == 1, "only the edge that was blurred");
    }

    #[test]
    fn pieces_that_share_their_picture_are_spread_out() {
        // Two sheets in the same place of the picture, and one without a place at all.
        let one = Mesh::grid(&[vec![v(0.0, 0.0, 0.0), v(0.1, 0.0, 0.0)], vec![v(0.0, 0.1, 0.0), v(0.1, 0.1, 0.0)]], |j, i| [i as f32, j as f32]);
        let mut two = one.clone();
        two.append(&one.clone().mapped(|p| p + Vec3::X));
        assert!(!crowded(&one) && crowded(&two));
        let picture = Image::paint(64, 64, |u, v| [u, v, 0.0]);
        let (m, image, from) = spread(&two, &picture);
        assert!(!crowded(&m) && from == (0..8).collect::<Vec<_>>());
        for (i, u) in [(0usize, [0.0, 0.0]), (3, [1.0, 1.0]), (6, [0.0, 1.0])] {
            // The picture came along: a little inside each corner it has the colour of that corner.
            let (a, b) = (m.uv[i], m.uv[if i < 4 { 3 - i } else { 11 - i }]);
            let c = image.sample(f64::from(a[0] + (b[0] - a[0]) * 0.02), f64::from(a[1] + (b[1] - a[1]) * 0.02));
            assert!((c[0] - u[0]).abs() < 0.06 && (c[1] - u[1]).abs() < 0.06, "corner {i}: {c:?}");
        }
        let bare = two.clone().mapped(|p| p);
        let bare = Mesh { uv: vec![[0.5, 0.5]; bare.pos.len()], ..bare };
        assert!(crowded(&bare) && !crowded(&spread(&bare, &Image::flat([0.5; 3])).0));
    }
}
