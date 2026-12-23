//! Painting textures the way an illustrator does: flat fills, soft gradients and tapered strokes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

pub type Rgb = [f64; 3];

pub fn hex(c: u32) -> Rgb {
    [c >> 16 & 255, c >> 8 & 255, c & 255].map(|v| f64::from(v) / 255.0)
}

pub fn mix3(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0))
}

pub fn times(a: Rgb, k: f64) -> Rgb {
    a.map(|c| (c * k).clamp(0.0, 1.0))
}

pub fn tint(a: Rgb, b: Rgb) -> Rgb {
    [0, 1, 2].map(|i| (a[i] * b[i]).clamp(0.0, 1.0))
}

/// 1 inside, 0 outside, blended over `soft` around `d = 0` (negative is inside).
pub fn edge(d: f64, soft: f64) -> f64 {
    let t = (0.5 - d / soft).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Repeatable value in `0..1` for a whole number.
pub fn hash(i: i64) -> f64 {
    let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 12) as f64 / (1u64 << 52) as f64
}

/// Smooth one-dimensional noise in `0..1`.
pub fn noise(x: f64, seed: i64) -> f64 {
    let i = x.floor();
    let f = x - i;
    let at = |k: f64| hash((i + k) as i64 * 7919 + seed * 104_729);
    at(0.0) + (at(1.0) - at(0.0)) * f * f * (3.0 - 2.0 * f)
}

/// A finished picture. Copies share the pixels.
#[derive(Debug, Clone)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    data: Arc<Pixels>,
}

#[derive(Debug)]
struct Pixels {
    /// Rows from the top.
    px: Vec<[u8; 3]>,
    png: OnceLock<Vec<u8>>,
}

thread_local! {
    /// Pictures painted earlier, by what they were painted from, and the ones being recorded or
    /// handed out again right now.
    static KEPT: RefCell<HashMap<String, Vec<Image>>> = RefCell::new(HashMap::new());
    static TAPE: RefCell<Option<Tape>> = const { RefCell::new(None) };
}

struct Tape {
    images: Vec<Image>,
    /// Next picture to hand out, or none while recording.
    next: Option<usize>,
}

/// Run `f`, and when it ran before with the same `key` give it the same pictures instead of
/// painting them again. The key must hold everything the pictures depend on. Painting takes most
/// of the time a character needs, and most changes leave most pictures as they were.
pub fn painted_once<T>(key: &str, f: impl FnOnce() -> T) -> T {
    const MOST: usize = 24;
    let known = KEPT.with(|k| k.borrow().get(key).cloned());
    let next = known.as_ref().map(|_| 0);
    TAPE.with(|t| *t.borrow_mut() = Some(Tape { images: known.unwrap_or_default(), next }));
    let out = f();
    if let Some(Tape { images, next: None }) = TAPE.with(|t| t.borrow_mut().take()) {
        KEPT.with(|k| {
            let mut k = k.borrow_mut();
            if k.len() >= MOST {
                k.clear();
            }
            k.insert(key.to_string(), images);
        });
    }
    out
}

impl Image {
    fn new(w: usize, h: usize, px: Vec<[u8; 3]>) -> Self {
        Self { w, h, data: Arc::new(Pixels { px, png: OnceLock::new() }) }
    }

    /// Paint every pixel from its position, `u` to the right and `v` up, both `0..1`.
    pub fn paint(w: usize, h: usize, f: impl Fn(f64, f64) -> Rgb) -> Self {
        let again = TAPE.with(|t| {
            let mut t = t.borrow_mut();
            let t = t.as_mut()?;
            let i = t.next?;
            t.next = Some(i + 1);
            t.images.get(i).cloned()
        });
        if let Some(i) = again {
            return i;
        }
        let at = |i: usize| f(((i % w) as f64 + 0.5) / w as f64, 1.0 - ((i / w) as f64 + 0.5) / h as f64);
        let image = Self::new(w, h, (0..w * h).map(|i| bytes(at(i))).collect());
        TAPE.with(|t| {
            if let Some(t) = t.borrow_mut().as_mut() {
                t.images.push(image.clone());
            }
        });
        image
    }

    /// A picture from finished pixels, top row first.
    pub fn from_pixels(w: usize, h: usize, px: &[Rgb]) -> Self {
        Self::new(w, h, px.iter().map(|c| bytes(*c)).collect())
    }

    pub fn flat(c: Rgb) -> Self {
        Self::new(4, 4, vec![bytes(c); 16])
    }

    /// Colour at `(u, v)`, repeating outside `0..1`.
    pub fn sample(&self, u: f64, v: f64) -> Rgb {
        let x = u.rem_euclid(1.0) * self.w as f64 - 0.5;
        let y = (1.0 - v).rem_euclid(1.0) * self.h as f64 - 0.5;
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let at = |dx: i64, dy: i64| {
            let i = (x.floor() as i64 + dx).rem_euclid(self.w as i64) as usize;
            let j = (y.floor() as i64 + dy).clamp(0, self.h as i64 - 1) as usize;
            self.data.px[j * self.w + i].map(|c| f64::from(c) / 255.0)
        };
        mix3(mix3(at(0, 0), at(1, 0), fx), mix3(at(0, 1), at(1, 1), fx), fy)
    }

    pub fn average(&self) -> Rgb {
        let n = self.data.px.len() as f64 * 255.0;
        let sum = self.data.px.iter().fold([0.0; 3], |a, c| [a[0] + f64::from(c[0]), a[1] + f64::from(c[1]), a[2] + f64::from(c[2])]);
        sum.map(|c| c / n)
    }

    pub fn png(&self) -> &[u8] {
        self.data.png.get_or_init(|| sculta_core::render::png_from_rgb(self.w, self.h, self.data.px.concat()))
    }
}

fn bytes(c: Rgb) -> [u8; 3] {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Distance from `p` to a tapered stroke through `(x, y, half width)` points; negative inside.
pub fn stroke(p: [f64; 2], pts: &[[f64; 3]]) -> f64 {
    pts.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
            (p[0] - a[0] - dx * t).hypot(p[1] - a[1] - dy * t) - (a[2] + (b[2] - a[2]) * t)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Distance-like value of a turned ellipse: negative inside, in units of its smaller radius.
pub fn oval(p: [f64; 2], c: [f64; 2], r: [f64; 2], deg: f64) -> f64 {
    let (s, k) = deg.to_radians().sin_cos();
    let (x, y) = (p[0] - c[0], p[1] - c[1]);
    let (x, y) = (x * k + y * s, y * k - x * s);
    ((x / r[0]).hypot(y / r[1]) - 1.0) * r[0].min(r[1])
}

/// A stroke drawn as one smooth curve through its points, ready to be asked for every pixel.
pub struct Curve {
    pts: Vec<[f64; 3]>,
    low: [f64; 2],
    high: [f64; 2],
}

impl Curve {
    pub fn new(pts: &[[f64; 3]]) -> Self {
        let n = 4 * (pts.len() - 1);
        let pts: Vec<[f64; 3]> = (0..=n).map(|i| { let p = crate::mesh::spline(pts, i as f64 / 4.0); [p[0], p[1], p[2].max(0.0)] }).collect();
        let end = |k: usize, f: fn(f64, f64) -> f64, s: f64| pts.iter().map(|p| p[k] + s * (p[2] + 0.004)).reduce(f).unwrap_or(0.0);
        let (low, high) = ([end(0, f64::min, -1.0), end(1, f64::min, -1.0)], [end(0, f64::max, 1.0), end(1, f64::max, 1.0)]);
        Self { pts, low, high }
    }

    /// 1 on the stroke, 0 beside it.
    pub fn at(&self, p: [f64; 2], soft: f64) -> f64 {
        if p[0] < self.low[0] || p[0] > self.high[0] || p[1] < self.low[1] || p[1] > self.high[1] { 0.0 } else { edge(stroke(p, &self.pts), soft) }
    }
}
