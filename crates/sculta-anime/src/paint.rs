//! Painting textures the way an illustrator does: flat fills, soft gradients and tapered strokes.

use crate::mesh::Far;
use std::cell::RefCell;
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

/// Lightness, strength and hue of a colour as the eye sees them (OKLCh), the hue in degrees.
fn seen(c: Rgb) -> [f64; 3] {
    let [r, g, b] = c.map(|v| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).raised(2.4) });
    let l = (0.412_221_47 * r + 0.536_332_54 * g + 0.051_445_99 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_55 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_84 * g + 0.629_978_7 * b).cbrt();
    let (a, b) = (1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_04 * l + 0.782_771_77 * m - 0.808_675_77 * s);
    [0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_05 * s, a.far(b), b.atan2(a).to_degrees()]
}

/// The colour that is seen like this, less strong where a screen has none as strong.
fn shown([l, c, h]: [f64; 3]) -> Rgb {
    let of = |c: f64| {
        let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
        let [l, m, s] = [l + 0.396_337_78 * a + 0.215_803_76 * b, l - 0.105_561_35 * a - 0.063_854_17 * b, l - 0.089_484_18 * a - 1.291_485_5 * b].map(|v| v * v * v);
        [4.076_741_66 * l - 3.307_711_6 * m + 0.230_969_93 * s, -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s, -0.004_196_09 * l - 0.703_418_6 * m + 1.707_614_7 * s]
    };
    let mut c = c;
    while c > 0.004 && of(c).iter().any(|v| !(-0.002..=1.002).contains(v)) {
        c *= 0.94;
    }
    of(c).map(|v| { let v = v.clamp(0.0, 1.0); if v <= 0.003_130_8 { 12.92 * v } else { 1.055 * v.raised(1.0 / 2.4) - 0.055 } })
}

/// Degrees the hue turns on the shorter way to violet, `most` at the furthest.
fn to_violet(h: f64, most: f64) -> f64 {
    let way = (295.0 - h + 180.0).rem_euclid(360.0) - 180.0;
    way.signum() * way.abs().min(most)
}

/// The colour as it is in shadow, 0 as it was to 1 deep: darker, and a little nearer to violet, so
/// that yellow goes over amber, green over teal, and none turns grey.
pub fn deeper(c: Rgb, k: f64) -> Rgb {
    let [l, s, h] = seen(c);
    let out = shown([l * (1.0 - 0.40 * k), s * (1.0 - 0.12 * k), h + to_violet(h, 22.0 * k)]);
    // What has no colour of its own takes some of the sky.
    mix3(out, shown([l * (1.0 - 0.40 * k), 0.045, 290.0]), 0.75 * k * (1.0 - s / 0.05).max(0.0))
}

/// The colour where light falls on it, 0 as it was to 1 bright.
pub fn lighter(c: Rgb, k: f64) -> Rgb {
    let [l, s, h] = seen(c);
    shown([l + (0.99 - l) * 0.72 * k, s * (1.0 - 0.45 * k), h - to_violet(h, 7.0 * k)])
}

/// What a colour is multiplied by to stand in shadow, `k` as for [`deeper`].
pub fn in_shade(c: Rgb, k: f64) -> Rgb {
    let d = deeper(c, k);
    [0, 1, 2].map(|i| ((d[i] + 0.02) / (c[i] + 0.02)).clamp(0.30, 0.96))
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
    /// The cloth whose threads it shows.
    pub laid: Option<crate::weave::Laid>,
}

#[derive(Debug)]
struct Pixels {
    /// Rows from the top.
    px: Vec<[u8; 3]>,
    /// How solid each pixel is, or none when all are.
    alpha: Option<Vec<u8>>,
    png: OnceLock<Vec<u8>>,
    digest: OnceLock<u64>,
}

/// Pictures painted earlier, by what they were painted from.
static KEPT: std::sync::Mutex<Vec<(String, Vec<Image>)>> = std::sync::Mutex::new(Vec::new());

thread_local! {
    /// The pictures being recorded or handed out again right now.
    static TAPE: RefCell<Option<Tape>> = const { RefCell::new(None) };
    /// Whether the largest pictures are painted at half their size for now.
    static DRAFT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Whether pictures show heights instead of colours.
    static RAISED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Paints heights instead of colours while `f` runs: what is light stands out, what is dark lies deep.
/// The same hand draws both, so that every seam lies in the same place in either.
pub fn raising<T>(f: impl FnOnce() -> T) -> T {
    let old = RAISED.replace(true);
    let out = f();
    RAISED.set(old);
    out
}

pub fn raised() -> bool {
    RAISED.get()
}

/// Paints the largest pictures at half their size while `f` runs, when `draft` says so: enough to
/// see what a control does while a hand still moves it.
pub fn drafting<T>(draft: bool, f: impl FnOnce() -> T) -> T {
    let old = DRAFT.replace(draft);
    let out = f();
    DRAFT.set(old);
    out
}

/// Whether they are drafts now; what keeps a finished garment has to know.
pub fn draft() -> bool {
    DRAFT.get()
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
    let key = &format!("{key}{}{}", if DRAFT.get() { " draft" } else { "" }, if raised() { " raised" } else { "" });
    // A phone has no room for more: about forty large pictures.
    const MOST: usize = 120_000_000;
    let known = {
        let mut k = crate::cache::held(&KEPT);
        k.iter().position(|e| e.0 == *key).map(|i| {
            // The latest used is the last to go.
            let e = k.remove(i);
            let known = e.1.clone();
            k.push(e);
            known
        })
    };
    let next = known.as_ref().map(|_| 0);
    TAPE.with(|t| *t.borrow_mut() = Some(Tape { images: known.unwrap_or_default(), next }));
    let out = f();
    if let Some(Tape { images, next: None }) = TAPE.with(|t| t.borrow_mut().take()) {
        let mut k = crate::cache::held(&KEPT);
        k.retain(|e| e.0 != *key);
        k.push((key.to_string(), images));
        let size = |e: &(String, Vec<Image>)| e.1.iter().map(|i| 3 * i.w * i.h).sum::<usize>();
        let mut all: usize = k.iter().map(size).sum();
        while (all > MOST || k.len() > 200) && k.len() > 1 {
            all -= size(&k.remove(0));
        }
    }
    out
}

/// Drops the pictures whose key begins like this.
pub fn forget(start: &str) {
    crate::cache::held(&KEPT).retain(|e| !e.0.starts_with(start));
}

impl Image {
    fn new(w: usize, h: usize, px: Vec<[u8; 3]>) -> Self {
        Self { w, h, laid: None, data: Arc::new(Pixels { px, alpha: None, png: OnceLock::new(), digest: OnceLock::new() }) }
    }

    /// Paint every pixel from its position, `u` to the right and `v` up, both `0..1`.
    pub fn paint(w: usize, h: usize, f: impl Fn(f64, f64) -> Rgb) -> Self {
        let (w, h) = if (DRAFT.get() || raised()) && w * h > 2_000_000 { (w / 2, h / 2) } else { (w, h) };
        let at = |i: usize| f(((i % w) as f64 + 0.5) / w as f64, 1.0 - ((i / w) as f64 + 0.5) / h as f64);
        Self::kept(|| {
            crate::weave::noted();
            let i = Self::new(w, h, (0..w * h).map(|i| bytes(at(i))).collect());
            Self { laid: crate::weave::noted(), ..i }
        })
    }

    /// This picture painted over: `f` gets the place as for [`Image::paint`] and the colour there.
    pub fn over(&self, f: impl Fn(f64, f64, Rgb) -> Rgb) -> Self {
        let (w, h) = (self.w, self.h);
        let at = |i: usize| {
            let c = self.data.px[i];
            let to = f(((i % w) as f64 + 0.5) / w as f64, 1.0 - ((i / w) as f64 + 0.5) / h as f64, c.map(|v| f64::from(v) / 255.0));
            bytes(to)
        };
        Self::kept(|| Self::new(w, h, (0..w * h).map(at).collect()))
    }

    /// Paint surfaces that lie in the picture: `f` gets the number of a triangle, where in it the
    /// pixel lies, as shares of its corners, and the place in the picture as for [`Image::paint`].
    /// What no triangle covers takes the colour of its neighbours, so no edge shows a gap.
    pub fn cover(w: usize, h: usize, ground: Rgb, tris: &[[[f32; 2]; 3]], f: impl Fn(usize, [f64; 3], [f64; 2]) -> Rgb) -> Self {
        Self::kept(|| {
            // In which round a pixel got its colour: 1 from a triangle, later ones from beside it.
            let (mut px, mut round) = (vec![bytes(ground); w * h], vec![0_u8; w * h]);
            for (n, t) in tris.iter().enumerate() {
                let p = t.map(|c| [f64::from(c[0]) * w as f64 - 0.5, (1.0 - f64::from(c[1])) * h as f64 - 0.5]);
                let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
                if area.abs() < 1e-9 {
                    continue;
                }
                let end = |k: usize, f: fn(f64, f64) -> f64| p.iter().map(|c| c[k]).reduce(f).unwrap_or(0.0);
                let (x0, x1) = ((end(0, f64::min) - 1.0).ceil().max(0.0) as usize, (end(0, f64::max) + 1.0).floor().min(w as f64 - 1.0) as usize);
                let (y0, y1) = ((end(1, f64::min) - 1.0).ceil().max(0.0) as usize, (end(1, f64::max) + 1.0).floor().min(h as f64 - 1.0) as usize);
                // How far a pixel may lie beside an edge, three quarters of its width.
                let slack = [0, 1, 2].map(|i| { let (a, b) = (p[(i + 1) % 3], p[(i + 2) % 3]); -0.75 * (a[0] - b[0]).far(a[1] - b[1]) / area.abs() });
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let q = [x as f64, y as f64];
                        let k = [0, 1, 2].map(|i| { let (a, b) = (p[(i + 1) % 3], p[(i + 2) % 3]); ((a[0] - q[0]) * (b[1] - q[1]) - (a[1] - q[1]) * (b[0] - q[0])) / area });
                        let inside = k.iter().all(|k| *k >= 0.0);
                        if inside || (k.iter().zip(slack).all(|(k, s)| *k >= s) && round[y * w + x] == 0) {
                            let k = k.map(|k| k.max(0.0));
                            let all: f64 = k.iter().sum();
                            px[y * w + x] = bytes(f(n, k.map(|k| k / all), [(q[0] + 0.5) / w as f64, 1.0 - (q[1] + 0.5) / h as f64]));
                            round[y * w + x] = 1;
                        }
                    }
                }
            }
            for now in 1..=4 {
                for y in 0..h {
                    for x in 0..w {
                        if round[y * w + x] == 0 {
                            let around = [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)];
                            if let Some((a, b)) = around.into_iter().find(|(a, b)| *a < w && *b < h && (1..=now).contains(&round[b * w + a])) {
                                px[y * w + x] = px[b * w + a];
                                round[y * w + x] = now + 1;
                            }
                        }
                    }
                }
            }
            Self::new(w, h, px)
        })
    }

    /// The picture painted before in its place, or the one that `f` paints now.
    fn kept(f: impl FnOnce() -> Self) -> Self {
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
        let image = f();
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
        self.data.png.get_or_init(|| {
            let d = &self.data;
            match &d.alpha {
                // A picture without colours needs a third of the room.
                None if d.px.iter().all(|p| p[0] == p[1] && p[1] == p[2]) => crate::png::encode(self.w, self.h, 1, &d.px.iter().map(|p| p[0]).collect::<Vec<_>>()),
                None => crate::png::encode(self.w, self.h, 3, d.px.as_flattened()),
                Some(_) => crate::png::encode(self.w, self.h, 4, self.pixels().as_flattened()),
            }
        })
    }

    /// A picture that may have holes, rows from the top.
    pub fn from_rgba(w: usize, h: usize, px: Vec<[u8; 4]>) -> Self {
        let alpha = px.iter().any(|p| p[3] < 255).then(|| px.iter().map(|p| p[3]).collect());
        Self { w, h, laid: None, data: Arc::new(Pixels { px: px.into_iter().map(|p| [p[0], p[1], p[2]]).collect(), alpha, png: OnceLock::new(), digest: OnceLock::new() }) }
    }

    pub fn pixels(&self) -> Vec<[u8; 4]> {
        let d = &self.data;
        d.px.iter().enumerate().map(|(i, c)| [c[0], c[1], c[2], d.alpha.as_ref().map_or(255, |a| a[i])]).collect()
    }

    /// Whether some of it is not solid, and whether any of that lets a little through instead of all.
    pub fn holes(&self) -> Option<bool> {
        self.data.alpha.as_ref().map(|a| {
            let (all, half) = a.iter().fold((0usize, 0usize), |n, a| (n.0 + usize::from(*a < 255), n.1 + usize::from((40..216).contains(a))));
            half * 4 > all
        })
    }

    /// Colour and solidity at `(u, v)`, as [`Image::sample`] takes them.
    pub fn at(&self, u: f64, v: f64) -> [u8; 4] {
        let c = bytes(self.sample(u, v));
        [c[0], c[1], c[2], (self.solid(u, v) * 255.0).round() as u8]
    }

    /// How solid it is at `(u, v)`.
    pub fn solid(&self, u: f64, v: f64) -> f64 {
        let Some(a) = &self.data.alpha else { return 1.0 };
        let x = (u.rem_euclid(1.0) * self.w as f64) as usize;
        let y = ((1.0 - v).rem_euclid(1.0) * self.h as f64) as usize;
        f64::from(a[y.min(self.h - 1) * self.w + x.min(self.w - 1)]) / 255.0
    }

    /// Whether both are one and the same picture.
    pub fn is(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.data, &o.data)
    }

    /// A number for what is on it.
    pub fn digest(&self) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        *self.data.digest.get_or_init(|| {
            let mut h = DefaultHasher::new();
            (self.w, self.h).hash(&mut h);
            h.write(self.data.px.as_flattened());
            if let Some(a) = &self.data.alpha {
                h.write(a);
            }
            h.finish()
        })
    }

    /// This picture with some of its pixels painted anew, by their numbers from the top left corner;
    /// `f` as for [`Image::paint`].
    pub fn anew(&self, which: &[u32], f: impl Fn(f64, f64) -> Rgb) -> Self {
        let (w, h) = (self.w, self.h);
        let mut px = self.data.px.clone();
        for i in which {
            let i = *i as usize;
            px[i] = bytes(f(((i % w) as f64 + 0.5) / w as f64, 1.0 - ((i / w) as f64 + 0.5) / h as f64));
        }
        Self::new(w, h, px)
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
            (p[0] - a[0] - dx * t).far(p[1] - a[1] - dy * t) - (a[2] + (b[2] - a[2]) * t)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Distance-like value of a turned ellipse: negative inside, in units of its smaller radius.
pub fn oval(p: [f64; 2], c: [f64; 2], r: [f64; 2], deg: f64) -> f64 {
    let (s, k) = deg.to_radians().sin_cos();
    let (x, y) = (p[0] - c[0], p[1] - c[1]);
    let (x, y) = (x * k + y * s, y * k - x * s);
    ((x / r[0]).far(y / r[1]) - 1.0) * r[0].min(r[1])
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

    /// A shade without an edge along the stroke: strongest in the middle where the stroke is widest,
    /// gone at `wide` from it and at its thin ends.
    pub fn haze(&self, p: [f64; 2], wide: f64) -> f64 {
        if (0..2).any(|k| p[k] < self.low[k] - wide || p[k] > self.high[k] + wide) {
            return 0.0;
        }
        let most = self.pts.iter().map(|q| q[2]).fold(1e-9, f64::max);
        self.pts
            .windows(2)
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
                let far = ((p[0] - a[0] - dx * t).far(p[1] - a[1] - dy * t) / wide).min(1.0);
                (crate::mesh::mix(a[2], b[2], t) / most).sqrt() * (1.0 - far * far).powi(2)
            })
            .fold(0.0, f64::max)
    }

    /// How far a place lies from the stroke, below zero on it.
    pub fn dist(&self, p: [f64; 2]) -> f64 {
        stroke(p, &self.pts)
    }

    /// 1 on the stroke, 0 beside it.
    pub fn at(&self, p: [f64; 2], soft: f64) -> f64 {
        if p[0] < self.low[0] || p[0] > self.high[0] || p[1] < self.low[1] || p[1] > self.high[1] { 0.0 } else { edge(stroke(p, &self.pts), soft) }
    }
}
