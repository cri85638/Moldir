//! Real cloth, scanned: how high its threads stand and how light or dark each is beside its neighbours.
//! The scans are from Poly Haven (polyhaven.com, public domain, CC0); `handoff/tools/telas/hornea.py`
//! made `data/cloth.bin` of them: a piece of each that repeats without a seam, heights in millimetres,
//! as cosines of 8 by 8 squares behind a coder of single bits that learns (the one of LZMA).

pub use crate::cloth::relief::Laid;
use std::sync::OnceLock;

/// How many squares of eight a picture of heights has to a side.
const SIDE: usize = 512;
const MANY: usize = 17;

/// A picture that repeats, and the same ever smaller.
struct Levels(Vec<(usize, Vec<f32>)>);

/// A piece of cloth, `side` metres wide.
pub struct Tile {
    pub side: f64,
    high: Levels,
    tone: Levels,
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
    range: u32,
    code: u32,
}

impl Reader<'_> {
    fn next(&mut self) -> u32 {
        self.at += 1;
        u32::from(self.data.get(self.at - 1).copied().unwrap_or(0))
    }

    fn bit(&mut self, p: &mut u16) -> bool {
        let mid = (self.range >> 11) * u32::from(*p);
        let one = self.code >= mid;
        if one {
            (self.code, self.range) = (self.code - mid, self.range - mid);
            *p -= *p >> 5;
        } else {
            self.range = mid;
            *p += (2048 - *p) >> 5;
        }
        if self.range < 1 << 24 { self.range <<= 8; self.code = (self.code << 8) | self.next() }
        one
    }

    fn raw(&mut self) -> bool {
        self.range >>= 1;
        let one = self.code >= self.range;
        if one { self.code -= self.range }
        if self.range < 1 << 24 { self.range <<= 8; self.code = (self.code << 8) | self.next() }
        one
    }
}

/// The order in which the cosines of a square are told, from broad to fine.
fn order() -> [usize; 64] {
    let mut o: Vec<usize> = (0..64).collect();
    o.sort_by_key(|i| { let (y, x) = (i / 8, i % 8); (y + x, if (y + x) % 2 == 1 { y } else { x }) });
    o.try_into().expect("64 places")
}

/// A picture of `n` by `n` from its bytes, whose finest step is `step`.
fn picture(data: &[u8], n: usize, step: f32) -> Vec<f32> {
    let mut r = Reader { data, at: 1, range: u32::MAX, code: 0 };
    for _ in 0..4 { r.code = (r.code << 8) | r.next() }
    let order = order();
    let mut cos = [[0.0_f32; 8]; 8];
    for (i, row) in cos.iter_mut().enumerate() {
        for (j, c) in row.iter_mut().enumerate() {
            *c = ((if i == 0 { 0.125_f64 } else { 0.25 }).sqrt() * ((2 * j + 1) as f64 * i as f64 * std::f64::consts::PI / 16.0).cos()) as f32;
        }
    }
    let m = n / 8;
    let mut ends = [1024_u16; 32];
    let mut some = [[1024_u16; 3]; 64];
    let mut size = [[1024_u16; 16]; 8];
    let mut above = vec![[0_u8; 64]; m];
    let mut out = vec![0.0; n * n];
    for y in 0..m {
        let mut left = [0_u8; 64];
        for x in 0..m {
            let mut k = 1;
            for _ in 0..5 { k = 2 * k + usize::from(r.bit(&mut ends[k])) }
            let end = (4 * (k - 32)).min(64);
            let (mut own, mut c) = ([0_u8; 64], [0.0_f32; 64]);
            for i in 0..end {
                if !r.bit(&mut some[i][(left[i] + above[x][i]).min(2) as usize]) { continue }
                let mut a = 1_u32;
                while a < 15 && r.bit(&mut size[(i / 6).min(7)][a as usize]) { a += 1 }
                if a == 15 {
                    let mut bits = 0;
                    while bits < 20 && r.raw() { bits += 1 }
                    let mut e = 1_u32;
                    for _ in 0..bits { e = 2 * e + u32::from(r.raw()) }
                    a += e - 1;
                }
                let v = a as f32 * step * (1.0 + 0.16 * (order[i] / 8 + order[i] % 8) as f32);
                c[order[i]] = if r.raw() { -v } else { v };
                own[i] = a.min(2) as u8;
            }
            (left, above[x]) = (own, own);
            // Rows, then columns.
            let mut half = [[0.0_f32; 8]; 8];
            for i in 0..8 {
                for q in 0..8 {
                    let v = c[8 * i + q];
                    if v != 0.0 { for (h, k) in half[i].iter_mut().zip(&cos[q]) { *h += v * k } }
                }
            }
            for (i, row) in half.iter().enumerate() {
                for j in 0..8 {
                    let to = &mut out[(8 * y + j) * n + 8 * x..][..8];
                    for (t, h) in to.iter_mut().zip(row) { *t += cos[i][j] * h }
                }
            }
        }
    }
    out
}

impl Levels {
    fn new(n: usize, v: Vec<f32>) -> Self {
        let mut all = vec![(n, v)];
        while all[all.len() - 1].0 > 4 {
            let (n, v) = &all[all.len() - 1];
            let half = n / 2;
            let next = (0..half * half).map(|i| { let (x, y) = (2 * (i % half), 2 * (i / half)); 0.25 * (v[y * n + x] + v[y * n + x + 1] + v[(y + 1) * n + x] + v[(y + 1) * n + x + 1]) }).collect();
            all.push((half, next));
        }
        Self(all)
    }

    /// The value at a place in shares of the piece, of the picture whose dots are `wide` of it across.
    fn at(&self, x: f64, y: f64, wide: f64) -> f64 {
        let level = (wide * self.0[0].0 as f64).max(1.0).log2().min(self.0.len() as f64 - 1.001);
        let (l, f) = (level as usize, level.fract() as f32);
        let one = |(n, v): &(usize, Vec<f32>)| {
            let (px, py) = ((x - x.floor()) * *n as f64 - 0.5, (y - y.floor()) * *n as f64 - 0.5);
            let (i, j) = (px.floor(), py.floor());
            let (a, b) = ((px - i) as f32, (py - j) as f32);
            // Sides are powers of two: this is what is left over, below nothing too.
            let c = |x: f64, y: f64| v[(y as i32 as usize & (n - 1)) * n + (x as i32 as usize & (n - 1))];
            (c(i, j) * (1.0 - a) + c(i + 1.0, j) * a) * (1.0 - b) + (c(i, j + 1.0) * (1.0 - a) + c(i + 1.0, j + 1.0) * a) * b
        };
        let low = one(&self.0[l]);
        f64::from(if f < 0.02 { low } else { low * (1.0 - f) + one(&self.0[l + 1]) * f })
    }
}

impl Tile {
    /// How high the cloth stands there, in metres, as seen by an eye that tells `wide` metres apart.
    pub fn high(&self, [x, y]: [f64; 2], wide: f64) -> f64 {
        0.001 * self.high.at(x / self.side, 1.0 - y / self.side, wide / self.side)
    }

    /// How it rises there, across and along.
    pub fn slope(&self, [x, y]: [f64; 2], wide: f64) -> [f64; 2] {
        let d = wide.max(self.side / SIDE as f64);
        [(self.high([x + 0.5 * d, y], wide) - self.high([x - 0.5 * d, y], wide)) / d, (self.high([x, y + 0.5 * d], wide) - self.high([x, y - 0.5 * d], wide)) / d]
    }

    /// How light its thread is there beside the cloth around it: nothing as light, above it lighter; colours
    /// are multiplied by the power of e that this is.
    pub fn tone(&self, [x, y]: [f64; 2], wide: f64) -> f64 {
        self.tone.at(x / self.side, 1.0 - y / self.side, wide / self.side)
    }
}

impl Tile {
    /// The piece as a picture for whoever draws it: how it rises to the right in red and upwards in green, both
    /// around the middle, and in blue how light its threads are, half as they are dyed. Also how steep the
    /// brightest red is. `grain` is how much of its light and dark shows.
    pub fn picture(&self, grain: f64) -> (crate::paint::Image, f64) {
        let dot = self.side / SIDE as f64;
        let at = |i: usize| [((i % SIDE) as f64 + 0.5) * dot, (SIDE as f64 - (i / SIDE) as f64 - 0.5) * dot];
        let all: Vec<[f64; 2]> = (0..SIDE * SIDE).map(|i| self.slope(at(i), dot)).collect();
        let mut far: Vec<f64> = all.iter().step_by(7).flat_map(|s| s.map(f64::abs)).collect();
        far.sort_by(f64::total_cmp);
        let steep = (1.3 * far[far.len() * 99 / 100]).max(1e-3);
        let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let px = all.iter().enumerate().map(|(i, s)| [byte(0.5 + 0.5 * s[0] / steep), byte(0.5 + 0.5 * s[1] / steep), byte(0.5 * (grain * self.tone(at(i), dot)).exp()), 255]).collect();
        (crate::paint::Image::from_rgba(SIDE, SIDE, px), steep)
    }
}

/// The scan of that name; it is unpacked when it is first asked for.
pub fn tile(name: &str) -> Option<&'static Tile> {
    static DATA: &[u8] = include_bytes!("../data/cloth.bin");
    static KEPT: [OnceLock<Option<Tile>>; MANY] = [const { OnceLock::new() }; MANY];
    const ONE: usize = 30;
    let row = |i: usize| &DATA[8 + ONE * i..][..ONE];
    let word = |r: &[u8], k: usize| u32::from_le_bytes([r[k], r[k + 1], r[k + 2], r[k + 3]]);
    let i = (0..MANY).find(|i| row(*i)[..10].split(|b| *b == 0).next() == Some(name.as_bytes()))?;
    KEPT[i]
        .get_or_init(|| {
            let r = row(i);
            let from = 8 + ONE * MANY + (0..i).map(|j| (word(row(j), 22) + word(row(j), 26)) as usize).sum::<usize>();
            let (a, b) = (word(r, 22) as usize, word(r, 26) as usize);
            let real = |k: usize| f32::from_bits(word(r, k));
            let data = DATA.get(from..from + a + b)?;
            Some(Tile {
                side: 0.001 * f64::from(real(10)),
                high: Levels::new(SIDE, picture(&data[..a], SIDE, real(14))),
                tone: Levels::new(SIDE / 2, picture(&data[a..], SIDE / 2, real(18))),
            })
        })
        .as_ref()
}

thread_local! {
    static SEEN: std::cell::RefCell<Option<Laid>> = const { std::cell::RefCell::new(None) };
}

/// The cloth that is being painted, for the picture to keep.
pub fn note(l: Laid) {
    SEEN.with_borrow_mut(|s| if s.is_none() { *s = Some(l) });
}

/// The cloth that has been painted since this was last asked.
pub fn noted() -> Option<Laid> {
    SEEN.take()
}
