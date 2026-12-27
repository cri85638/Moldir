//! What the head takes from two finished anime heads, a woman's and a man's: how far its plain
//! surface moves to lie on theirs, the lids, lashes and brows, the ear, and the soft colour of the
//! skin. The file is made by `handoff/tools/bakehead.py`; see `data/README.md` for where the heads
//! come from and their licence.

use crate::mesh::mix;
use crate::paint::{mix3, Rgb};
use sculta_core::math::Vec3;
use std::sync::OnceLock;

/// Columns and rows of the surface: the columns of the head from front to back, and half loops.
pub const COLS: usize = 23;
pub const ROWS: usize = 39;

/// A small picture, bilinear between its points. The first row is the bottom one, or the top one
/// for the ear.
pub struct Pic {
    w: usize,
    h: usize,
    px: Vec<Rgb>,
}

impl Pic {
    /// Colour at `u`, `t`, both 0 to 1.
    pub fn at(&self, u: f64, t: f64) -> Rgb {
        let (x, y) = ((u * self.w as f64 - 0.5).clamp(0.0, self.w as f64 - 1.001), (t * self.h as f64 - 0.5).clamp(0.0, self.h as f64 - 1.001));
        let (i, j) = (x as usize, y as usize);
        let p = |i: usize, j: usize| self.px[j * self.w + i];
        let line = |j: usize| { let (a, b, f) = (p(i, j), p(i + 1, j), x - i as f64); [0, 1, 2].map(|k| mix(a[k], b[k], f)) };
        let (a, b, f) = (line(j), line(j + 1), y - j as f64);
        [0, 1, 2].map(|k| mix(a[k], b[k], f))
    }
}

/// A flat shape: its points and its triangles.
pub struct Shape {
    pub at: Vec<[f64; 2]>,
    pub tris: Vec<[u32; 3]>,
}

impl Shape {
    /// Mean height of its points.
    pub fn middle(&self) -> f64 {
        self.at.iter().map(|p| p[1]).sum::<f64>() / self.at.len() as f64
    }
}

pub struct Kin {
    fit: Vec<Vec3>,
    /// Middle and half size of the opening of the left eye, and its lids from the inner to the
    /// outer corner in halves of that size.
    pub eye: [[f64; 2]; 2],
    pub upper: Vec<[f64; 2]>,
    pub lower: Vec<[f64; 2]>,
    pub lash: Shape,
    pub brow: Shape,
    /// The left ear, its place in its picture (negative behind) and the picture.
    pub ear: Vec<Vec3>,
    pub ear_tris: Vec<[u32; 3]>,
    pub ear_uv: Vec<[f64; 2]>,
    pub ear_pic: Pic,
    /// Colour of the skin over that of the cheek: sideways from the middle to 0.5, upwards 0 to 1.
    pub skin: Pic,
}

pub(crate) struct Reader(pub(crate) &'static [u8]);

impl Reader {
    fn take(&mut self, n: usize) -> &'static [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }

    pub(crate) fn u16(&mut self) -> usize {
        let b = self.take(2);
        usize::from(u16::from_le_bytes([b[0], b[1]]))
    }

    pub(crate) fn nums<const N: usize>(&mut self) -> Vec<[f64; N]> {
        let (n, wide) = (self.u16(), self.u16());
        assert_eq!(wide, N, "wrong row in a file of heads");
        self.rows(n)
    }

    /// So many rows of numbers.
    pub(crate) fn rows<const N: usize>(&mut self, n: usize) -> Vec<[f64; N]> {
        (0..n).map(|_| [(); N].map(|()| { let b = self.take(2); f64::from(i16::from_le_bytes([b[0], b[1]])) / 20_000.0 })).collect()
    }

    fn tris(&mut self) -> Vec<[u32; 3]> {
        let (n, _) = (self.u16(), self.u16());
        (0..n / 3).map(|_| [(); 3].map(|()| self.u16() as u32)).collect()
    }

    /// A drawn shape: its points, then its triangles.
    pub(crate) fn shape(&mut self) -> Shape {
        Shape { at: self.nums(), tris: self.tris() }
    }

    fn pic(&mut self) -> Pic {
        let (w, h) = (self.u16(), self.u16());
        Pic { w, h, px: self.take(3 * w * h).chunks_exact(3).map(|c| [c[0], c[1], c[2]].map(|c| f64::from(c) / 200.0)).collect() }
    }

    fn kin(&mut self) -> Kin {
        let points = |l: Vec<[f64; 3]>| l.into_iter().map(Vec3::from_array).collect::<Vec<_>>();
        let twice = |l: Vec<[f64; 2]>| l.into_iter().map(|p| p.map(|c| 2.0 * c)).collect::<Vec<_>>();
        let fit = points(self.nums());
        let eye = self.nums::<2>();
        Kin {
            fit,
            eye: [eye[0], eye[1]],
            upper: twice(self.nums()),
            lower: twice(self.nums()),
            lash: self.shape(),
            brow: self.shape(),
            ear: points(self.nums()),
            ear_tris: self.tris(),
            ear_uv: self.nums(),
            ear_pic: self.pic(),
            skin: self.pic(),
        }
    }
}

/// The woman's head and the man's.
pub fn kin() -> &'static [Kin; 2] {
    static BOTH: OnceLock<[Kin; 2]> = OnceLock::new();
    BOTH.get_or_init(|| {
        let mut r = Reader(include_bytes!("../data/heads.bin"));
        [r.kin(), r.kin()]
    })
}

/// Which of the two a face is nearer to, for what cannot be mixed.
pub fn near(k: f64) -> &'static Kin {
    &kin()[usize::from(k > 0.5)]
}

/// Something of both, `k` of the way from the woman's to the man's.
pub fn blend<const N: usize>(k: f64, f: impl Fn(&Kin) -> [f64; N]) -> [f64; N] {
    let [a, b] = [f(&kin()[0]), f(&kin()[1])];
    std::array::from_fn(|i| mix(a[i], b[i], k))
}

/// How high the brows lie, in head heights.
pub fn level(k: f64) -> f64 {
    blend(k, |k| [k.brow.middle()])[0]
}

/// How far the plain surface moves at column `col` (0 front to 22 back) of loop `r`.
pub fn fit(k: f64, col: f64, r: f64) -> Vec3 {
    let (x, y) = (col.clamp(0.0, COLS as f64 - 1.0), (2.0 * r).clamp(0.0, ROWS as f64 - 1.0));
    let (i, j) = ((x as usize).min(COLS - 2), (y as usize).min(ROWS - 2));
    let (f, g) = (x - i as f64, y - j as f64);
    let row = |j: isize| {
        let j = j.clamp(0, ROWS as isize - 1) as usize;
        let p = |c: usize, i: usize| kin()[c].fit[j * COLS + i];
        let of = |i: usize| p(0, i).lerp(p(1, i), k);
        of(i).lerp(of(i + 1), f)
    };
    let j = j as isize;
    let (a, b, c, d) = (row(j - 1), row(j), row(j + 1), row(j + 2));
    b + ((c - a) + ((a * 2.0 - b * 5.0 + c * 4.0 - d) + ((b - c) * 3.0 + d - a) * g) * g) * (0.5 * g)
}

/// The skin of both, mixed.
pub fn skin(k: f64, x: f64, y: f64) -> Rgb {
    // The top of the pictures is worn.
    let [a, b] = [0, 1].map(|i| kin()[i].skin.at(2.0 * x, y.min(0.90)));
    mix3(a, b, k)
}


