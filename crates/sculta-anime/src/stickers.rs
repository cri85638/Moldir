//! What can be stuck on a piece: drawn shapes, and pictures brought along.

use crate::mesh::Far;
use crate::paint::{hex, oval, stroke, Rgb};
use sculta_core::picture::Picture;
use std::f64::consts::PI;
use std::sync::Arc;

#[derive(Clone)]
pub enum Shape {
    /// One of [`SHAPES`].
    Drawn(usize),
    Glued(Arc<Picture>, u64),
}

impl std::fmt::Debug for Shape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Drawn(n) => write!(f, "{}", SHAPES[*n].0),
            Self::Glued(p, key) => write!(f, "picture {} x {} {key:x}", p.w, p.h),
        }
    }
}

impl PartialEq for Shape {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Self::Drawn(a), Self::Drawn(b)) => a == b,
            (Self::Glued(_, a), Self::Glued(_, b)) => a == b,
            _ => false,
        }
    }
}

impl Shape {
    /// The picture in a PNG file.
    pub fn glued(bytes: &[u8]) -> Result<Self, String> {
        let key = crate::canvas::digest(&bytes);
        let pic = crate::cache::made_once(format!("glued {key:x} {}", bytes.len()), || sculta_core::picture::read_png(bytes).map(Arc::new))?;
        Ok(Self::Glued(pic, key))
    }
}

type P = [f64; 2];
/// How far a place is from the edge of the shape and of what is drawn on it in the second colour,
/// negative inside, in halves of the width.
type Draw = fn(P) -> [f64; 2];

const NONE: f64 = 9.0;

/// Distance to the edge of a polygon, negative inside.
fn poly(p: P, pts: &[P]) -> f64 {
    let (mut d, mut inside) = (f64::MAX, false);
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        let (ex, ey, wx, wy) = (b[0] - a[0], b[1] - a[1], p[0] - a[0], p[1] - a[1]);
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-12)).clamp(0.0, 1.0);
        d = d.min((wx - ex * t).far(wy - ey * t));
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < ex * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    if inside { -d } else { d }
}

fn disc(p: P, c: P, r: f64) -> f64 {
    (p[0] - c[0]).far(p[1] - c[1]) - r
}

/// A star of `n` points, the inner corners at `k` of the outer ones.
fn star(p: P, n: usize, r: f64, k: f64) -> f64 {
    let pts: Vec<P> = (0..2 * n).map(|i| { let (s, c) = (PI * i as f64 / n as f64).sin_cos(); let r = if i % 2 == 0 { r } else { r * k }; [r * s, r * c] }).collect();
    poly(p, &pts)
}

fn heart(p: P, r: f64) -> f64 {
    let (x, y) = (p[0].abs() / r, p[1] / r + 0.62);
    let d = if x + y > 1.0 { (x - 0.25).far(y - 0.75) - 0.125f64.sqrt() } else { let m = 0.5 * (x + y).max(0.0); x.far(y - 1.0).min((x - m).far(y - m)) * (x - y).signum() };
    // It fills the square better a little larger.
    d * r / 1.0
}

fn mirror(p: P) -> P {
    [p[0].abs(), p[1]]
}

/// Petals round a middle.
fn petals(p: P, n: f64, r: f64, wide: f64) -> f64 {
    let a = p[0].atan2(p[1]);
    let step = 2.0 * PI / n;
    let a = (a + 0.5 * step).rem_euclid(step) - 0.5 * step;
    let l = p[0].far(p[1]);
    oval([l * a.sin(), l * a.cos()], [0.0, 0.55 * r], [wide * r, 0.45 * r], 0.0)
}

fn turned(p: P, deg: f64) -> P {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c + p[1] * s, p[1] * c - p[0] * s]
}

/// Name, how it is drawn, and its usual colours.
pub const SHAPES: [(&str, Draw, u32, u32); 34] = [
    ("star", |p| [star(p, 5, 0.98, 0.45), NONE], 0xf5c542, 0xffffff),
    ("sparkle", |p| [star(p, 4, 0.98, 0.28), NONE], 0xfff3b0, 0xffffff),
    ("heart", |p| [heart([p[0] * 0.645, p[1] * 0.645], 1.0) / 0.645, NONE], 0xe8455f, 0xffffff),
    ("broken_heart", |p| { let q = [p[0] * 0.645, p[1] * 0.645]; [heart(q, 1.0) / 0.645, stroke(q, &[[0.02, 0.60, 0.05], [-0.14, 0.30, 0.05], [0.12, 0.06, 0.05], [-0.10, -0.20, 0.04], [0.02, -0.62, 0.02]])] }, 0xc83a50, 0x2a1a24),
    ("flower", |p| [petals(p, 5.0, 0.98, 0.33), disc(p, [0.0; 2], 0.24)], 0xf59ab5, 0xffe08a),
    ("daisy", |p| [petals(p, 9.0, 0.98, 0.19), disc(p, [0.0; 2], 0.28)], 0xffffff, 0xf5c542),
    ("sakura", |p| { let q = petals(p, 5.0, 0.98, 0.31); let a = (p[0].atan2(p[1]) + PI / 5.0).rem_euclid(0.4 * PI) - PI / 5.0; let l = p[0].far(p[1]); [q.max(-(poly([l * a.sin(), l * a.cos()], &[[0.0, 0.80], [0.12, 1.1], [-0.12, 1.1]]))), petals(p, 5.0, 0.42, 0.10)] }, 0xffc4d6, 0xe2718f),
    ("circle", |p| [disc(p, [0.0; 2], 0.98), NONE], 0xe8455f, 0xffffff),
    ("ring", |p| [(p[0].far(p[1]) - 0.80).abs() - 0.18, NONE], 0xe8455f, 0xffffff),
    ("square", |p| [p[0].abs().max(p[1].abs()) - 0.90, NONE], 0x4a7bd0, 0xffffff),
    ("diamond", |p| [(p[0].abs() / 0.72 + p[1].abs()) * 0.6 - 0.58, NONE], 0x4fc6d8, 0xffffff),
    ("triangle", |p| [poly(p, &[[0.0, 0.90], [0.95, -0.72], [-0.95, -0.72]]), NONE], 0x58b368, 0xffffff),
    ("cross", |p| { let q = [p[0].abs(), p[1].abs()]; [(q[0].max(q[1]) - 0.95).max(q[0].min(q[1]) - 0.30), NONE] }, 0xe03a4a, 0xffffff),
    ("moon", |p| [disc(p, [0.05, 0.0], 0.93).max(-disc(p, [0.45, 0.18], 0.80)), NONE], 0xf5d565, 0xffffff),
    ("sun", |p| [star(p, 12, 0.98, 0.72), disc(p, [0.0; 2], 0.56)], 0xf5a742, 0xffd76a),
    ("cloud", |p| [disc(p, [-0.48, -0.12], 0.42).min(disc(p, [0.02, 0.16], 0.52)).min(disc(p, [0.52, -0.10], 0.42)).min((p[0].abs() - 0.55).max((p[1] + 0.34).abs() - 0.20)), NONE], 0xffffff, 0xd8e6f8),
    ("bolt", |p| [poly(p, &[[0.18, 0.98], [-0.62, -0.10], [-0.06, -0.10], [-0.24, -0.98], [0.62, 0.22], [0.06, 0.22]]), NONE], 0xf5c542, 0xffffff),
    ("drop", |p| [disc(p, [0.0, -0.36], 0.60).min(poly(p, &[[0.0, 0.98], [0.52, -0.06], [-0.52, -0.06]])), oval(p, [-0.24, -0.42], [0.09, 0.20], -18.0)], 0x5aa9e6, 0xe8f6ff),
    ("leaf", |p| { let q = turned([0.8 * p[0], 0.8 * p[1]], -35.0); [disc(q, [-0.62, 0.0], 1.12).max(disc(q, [0.62, 0.0], 1.12)), stroke(q, &[[0.0, -0.86, 0.035], [0.0, 0.66, 0.012]])] }, 0x5aa85a, 0x2f6b3a),
    ("snow", |p| { let a = p[0].atan2(p[1]); let step = PI / 3.0; let a = ((a + 0.5 * step).rem_euclid(step) - 0.5 * step).abs(); let l = p[0].far(p[1]); let q = [l * a.sin(), l * a.cos()]; [stroke(q, &[[0.0, 0.0, 0.055], [0.0, 0.95, 0.055]]).min(stroke(q, &[[0.0, 0.42, 0.045], [0.24, 0.66, 0.045]])).min(stroke(q, &[[0.0, 0.66, 0.04], [0.17, 0.83, 0.04]])), NONE] }, 0xdff2ff, 0xffffff),
    ("note", |p| [oval(p, [-0.34, -0.66], [0.32, 0.23], 20.0).min(oval(p, [0.56, -0.48], [0.32, 0.23], 20.0)).min(stroke(p, &[[-0.06, -0.60, 0.05], [-0.06, 0.72, 0.05]])).min(stroke(p, &[[0.84, -0.42, 0.05], [0.84, 0.90, 0.05]])).min(poly(p, &[[-0.11, 0.42], [0.89, 0.62], [0.89, 0.95], [-0.11, 0.77]])), NONE], 0x2a2630, 0xffffff),
    ("paw", |p| { let q = mirror(p); [oval(p, [0.0, -0.36], [0.52, 0.44], 0.0).min(oval(q, [0.26, 0.56], [0.19, 0.27], -8.0)).min(oval(q, [0.70, 0.18], [0.18, 0.26], -26.0)), NONE] }, 0x4a3a44, 0xf5a0b5),
    ("cat", |p| { let q = mirror(p); [oval(p, [0.0, -0.18], [0.86, 0.70], 0.0).min(poly(q, &[[0.20, 0.36], [0.70, 0.95], [0.84, 0.05]])), oval(q, [0.34, -0.12], [0.09, 0.15], 0.0).min(poly(p, &[[-0.08, -0.34], [0.08, -0.34], [0.0, -0.44]])).min(stroke(q, &[[0.48, -0.36, 0.02], [0.96, -0.28, 0.012]])).min(stroke(q, &[[0.48, -0.46, 0.02], [0.94, -0.52, 0.012]]))] }, 0x2a2630, 0xffffff),
    ("bunny", |p| { let q = mirror(p); [oval(p, [0.0, -0.42], [0.62, 0.52], 0.0).min(oval(q, [0.30, 0.42], [0.18, 0.56], 10.0)), oval(q, [0.22, -0.36], [0.07, 0.10], 0.0).min(oval(p, [0.0, -0.54], [0.06, 0.04], 0.0)).min(oval(q, [0.31, 0.44], [0.07, 0.36], 10.0))] }, 0xffffff, 0xf08aa6),
    ("skull", |p| { let q = mirror(p); [oval(p, [0.0, 0.18], [0.82, 0.72], 0.0).min((p[0].abs() - 0.42).max((p[1] + 0.62).abs() - 0.30)), oval(q, [0.34, 0.08], [0.21, 0.23], 0.0).min(poly(p, &[[0.0, -0.10], [0.10, -0.32], [-0.10, -0.32]])).min(stroke(q, &[[0.14, -0.62, 0.025], [0.14, -0.92, 0.025]]))] }, 0xf4f1ea, 0x2a2630),
    ("bow", |p| { let q = mirror(p); [poly(q, &[[0.0, 0.14], [0.70, 0.56], [0.96, 0.40], [0.96, -0.40], [0.70, -0.56], [0.0, -0.14]]) - 0.02, oval(p, [0.0, 0.0], [0.19, 0.24], 0.0)] }, 0xe8455f, 0xb82a44),
    ("crown", |p| [poly(p, &[[-0.90, -0.60], [-0.95, 0.52], [-0.46, 0.02], [0.0, 0.74], [0.46, 0.02], [0.95, 0.52], [0.90, -0.60]]), disc(mirror(p), [0.52, -0.34], 0.10).min(disc(p, [0.0, -0.34], 0.13))], 0xf5c542, 0xd8344a),
    ("cherry", |p| [disc(p, [-0.46, -0.52], 0.42).min(disc(p, [0.44, -0.62], 0.36)), stroke(p, &[[-0.40, -0.16, 0.035], [-0.10, 0.44, 0.035], [0.34, 0.88, 0.04]]).min(stroke(p, &[[0.42, -0.28, 0.035], [0.42, 0.30, 0.035], [0.34, 0.88, 0.04]]))], 0xd8263f, 0x3f8a4a),
    ("butterfly", |p| { let q = mirror(p); [oval(q, [0.48, 0.34], [0.46, 0.34], 34.0).min(oval(q, [0.36, -0.38], [0.32, 0.27], -40.0)), oval(p, [0.0, 0.0], [0.07, 0.56], 0.0).min(stroke(q, &[[0.02, 0.48, 0.02], [0.24, 0.90, 0.02]]))] }, 0x6a8ae8, 0x2a2630),
    ("fish", |p| [oval(p, [0.14, 0.0], [0.72, 0.44], 0.0).min(poly(p, &[[-0.44, 0.0], [-0.96, 0.46], [-0.96, -0.46]])), disc(p, [0.52, 0.10], 0.08)], 0x4fb0d8, 0x1a2a40),
    ("smile", |p| { let q = mirror(p); [disc(p, [0.0; 2], 0.96), oval(q, [0.32, 0.26], [0.10, 0.17], 0.0).min(stroke(q, &[[0.0, -0.46, 0.055], [0.30, -0.38, 0.055], [0.52, -0.14, 0.045]]))] }, 0xf8d548, 0x3a2a20),
    ("bandage", |p| { let q = turned(p, 35.0); [stroke(q, &[[-0.66, 0.0, 0.28], [0.66, 0.0, 0.28]]), (q[0].abs() - 0.26).max(q[1].abs() - 0.24)] }, 0xe8b98a, 0xf6d9b8),
    ("scratch", |p| { let q = turned(p, -20.0); [[-0.40, 0.0, 0.40].iter().map(|x| stroke(q, &[[*x, 0.92, 0.01], [x + 0.03, 0.0, 0.07], [*x, -0.92, 0.01]])).fold(NONE, f64::min), NONE] }, 0xa83a44, 0xffffff),
    ("stripes", |p| [((p[1] * 2.5 + 0.25).rem_euclid(1.0) - 0.5).abs() / 2.5 - 0.1, NONE].map(|d: f64| d.max(p[0].abs().max(p[1].abs()) - 0.98)), 0xe8455f, 0xffffff),
];

pub fn named(name: &str) -> Option<usize> {
    SHAPES.iter().position(|s| s.0 == name)
}

/// Colour and opacity of a sticker at a place, -1 to 1 from side to side; `grain` is the size of a pixel.
pub fn at(shape: &Shape, p: P, grain: f64, color: Option<Rgb>, second: Option<Rgb>) -> Option<(Rgb, f64)> {
    match shape {
        Shape::Drawn(n) => {
            if p[0].abs() > 1.3 || p[1].abs() > 1.3 {
                return None;
            }
            let (_, draw, a, b) = SHAPES[*n];
            let [d, e] = draw(p);
            let on = |d: f64| (0.5 - d / grain.max(1e-6)).clamp(0.0, 1.0);
            let (first, over) = (on(d), on(e));
            let all = first + over * (1.0 - first);
            if all <= 0.0 {
                return None;
            }
            let (a, b) = (color.unwrap_or(hex(a)), second.unwrap_or(hex(b)));
            Some((crate::paint::mix3(a, b, over / all), all))
        }
        Shape::Glued(pic, _) => {
            // As wide as asked for, as high as it is.
            let tall = pic.h as f64 / pic.w as f64;
            let (u, v) = (0.5 + 0.5 * p[0], 0.5 - 0.5 * p[1] / tall);
            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                return None;
            }
            // The middle of as many of its pixels as one of the piece covers.
            let many = (0.5 * grain * pic.w as f64).ceil().clamp(1.0, 6.0) as usize;
            let (mut sum, mut clear) = ([0.0; 3], 0.0);
            for j in 0..many {
                for i in 0..many {
                    let off = |k: usize| ((k as f64 + 0.5) / many as f64 - 0.5) * grain * 0.5;
                    let x = (((u + off(i)) * pic.w as f64).max(0.0) as usize).min(pic.w - 1);
                    let y = (((v + off(j) / tall) * pic.h as f64).max(0.0) as usize).min(pic.h - 1);
                    let c = pic.px[y * pic.w + x];
                    let a = f64::from(c[3]) / 255.0;
                    (0..3).for_each(|k| sum[k] += f64::from(c[k]) / 255.0 * a);
                    clear += a;
                }
            }
            if clear <= 1e-6 {
                return None;
            }
            let c = sum.map(|s| s / clear);
            Some((color.map_or(c, |t| crate::paint::tint(c, t)), clear / (many * many) as f64))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_fills_its_square_and_no_more() {
        const N: usize = 60;
        for (n, s) in SHAPES.iter().enumerate() {
            let mut on = 0;
            let mut ends = [0.0f64; 2];
            for i in 0..4 * N * N {
                let p = [(i % (2 * N)) as f64 / N as f64 * 1.4 - 1.4, (i / (2 * N)) as f64 / N as f64 * 1.4 - 1.4];
                if at(&Shape::Drawn(n), p, 0.02, None, None).is_some_and(|c| c.1 > 0.5) {
                    on += 1;
                    ends = [ends[0].max(p[0].abs()), ends[1].max(p[1].abs())];
                }
            }
            let share = f64::from(on) / (4 * N * N) as f64 * 1.96;
            assert!((0.05..1.0).contains(&share), "{}: covers {share}", s.0);
            assert!(ends[0].max(ends[1]) > 0.75 && ends[0].max(ends[1]) < 1.12, "{}: {ends:?}", s.0);
        }
    }

    #[test]
    fn a_picture_keeps_its_shape_and_its_holes() {
        let pic = Arc::new(Picture { w: 4, h: 2, px: vec![[255, 0, 0, 255], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 255, 255], [255, 0, 0, 255], [0, 0, 0, 0], [0, 0, 0, 0], [0, 255, 0, 255]] });
        let s = Shape::Glued(pic, 1);
        assert_eq!(at(&s, [-0.9, 0.2], 0.01, None, None).map(|c| c.0), Some([1.0, 0.0, 0.0]));
        assert_eq!(at(&s, [0.9, -0.2], 0.01, None, None).map(|c| c.0), Some([0.0, 1.0, 0.0]));
        assert!(at(&s, [0.0, 0.0], 0.01, None, None).is_none() && at(&s, [0.9, 0.7], 0.01, None, None).is_none());
    }
}
