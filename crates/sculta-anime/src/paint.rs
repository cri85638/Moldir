//! Painting textures the way an illustrator does: flat fills, soft gradients and tapered strokes.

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

#[derive(Debug, Clone)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Rgb>,
}

impl Image {
    /// Paint every pixel from its position, `u` to the right and `v` up, both `0..1`.
    pub fn paint(w: usize, h: usize, f: impl Fn(f64, f64) -> Rgb) -> Self {
        let px = (0..w * h)
            .map(|i| f(((i % w) as f64 + 0.5) / w as f64, 1.0 - ((i / w) as f64 + 0.5) / h as f64))
            .collect();
        Self { w, h, px }
    }

    pub fn flat(c: Rgb) -> Self {
        Self { w: 4, h: 4, px: vec![c; 16] }
    }

    /// Colour at `(u, v)`, repeating outside `0..1`.
    pub fn sample(&self, u: f64, v: f64) -> Rgb {
        let x = u.rem_euclid(1.0) * self.w as f64 - 0.5;
        let y = (1.0 - v).rem_euclid(1.0) * self.h as f64 - 0.5;
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let at = |dx: i64, dy: i64| {
            let i = (x.floor() as i64 + dx).rem_euclid(self.w as i64) as usize;
            let j = (y.floor() as i64 + dy).clamp(0, self.h as i64 - 1) as usize;
            self.px[j * self.w + i]
        };
        mix3(mix3(at(0, 0), at(1, 0), fx), mix3(at(0, 1), at(1, 1), fx), fy)
    }

    pub fn png(&self) -> Vec<u8> {
        let rgb = self.px.iter().flat_map(|c| c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)).collect();
        sculta_core::render::png_from_rgb(self.w, self.h, rgb)
    }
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
