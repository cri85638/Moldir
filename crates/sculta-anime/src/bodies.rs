//! The skin of two finished anime bodies, a woman's and a man's, as character artists model them:
//! the left half, all quads that follow the forms, with the pull of every bone. [`crate::body`]
//! fits them to a figure. The file is made by `handoff/tools/bodiesbin.py`; see `data/README.md`
//! for where the bodies come from and their licence.

use sculta_core::math::Vec3;
use std::sync::OnceLock;

/// One point of the skin. Lengths are shares of the height from the sole to the foot of the neck.
pub struct Point {
    pub at: Vec3,
    /// How far the bust carries the skin away from the ribs here, and how much of the bust it is:
    /// 1 on it, 0 beside it.
    pub bust: Vec3,
    pub on_bust: f64,
    /// Bones as places in [`Body::bones`] with their share of the pull.
    pub pull: [(u8, f32); 4],
    /// Colour of the skin here against that of the upper chest: warmer in folds and where bones are
    /// near, light on nails.
    pub tone: [f32; 3],
}

/// Which piece a face belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Body,
    Foot,
    Hand,
    Toenail,
    Nail,
}

impl Piece {
    pub fn foot(self) -> bool {
        matches!(self, Self::Foot | Self::Toenail)
    }

    pub fn hand(self) -> bool {
        matches!(self, Self::Hand | Self::Nail)
    }

    pub fn nail(self) -> bool {
        matches!(self, Self::Toenail | Self::Nail)
    }
}

pub struct Body {
    /// Shoulder, elbow and wrist.
    pub arm: [Vec3; 3],
    pub points: Vec<Point>,
    pub quads: Vec<([u32; 4], Piece)>,
    /// Edge at the foot of the neck, from the front to the back.
    pub rim: Vec<u32>,
}

pub struct Bodies {
    pub bones: Vec<String>,
    /// The woman's and the man's.
    pub two: [Body; 2],
}

struct Reader(&'static [u8]);

impl Reader {
    fn take(&mut self, n: usize) -> &'static [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }

    fn byte(&mut self) -> u8 {
        self.take(1)[0]
    }

    fn count(&mut self) -> u16 {
        let b = self.take(2);
        u16::from_le_bytes([b[0], b[1]])
    }

    fn number(&mut self) -> f64 {
        let b = self.take(2);
        f64::from(i16::from_le_bytes([b[0], b[1]])) / 25000.0
    }

    fn point(&mut self) -> Vec3 {
        let (x, y, z) = (self.number(), self.number(), self.number());
        Vec3::new(x, y, z)
    }

    fn body(&mut self) -> Body {
        let arm = [self.point(), self.point(), self.point()];
        let (points, quads, rim) = (self.count(), self.count(), self.byte());
        let rim = (0..rim).map(|_| u32::from(self.count())).collect();
        let points = (0..points)
            .map(|_| {
                let (at, bust, on_bust) = (self.point(), self.point(), self.number());
                let pull = [(); 4].map(|()| (self.byte(), f32::from(self.byte()) / 255.0));
                let tone = [(); 3].map(|()| f32::from(self.byte()) / 200.0);
                Point { at, bust, on_bust, pull, tone }
            })
            .collect();
        let quads = (0..quads)
            .map(|_| {
                let q = [(); 4].map(|()| u32::from(self.count()));
                (q, match self.byte() { 1 => Piece::Foot, 2 => Piece::Hand, 3 => Piece::Toenail, 4 => Piece::Nail, _ => Piece::Body })
            })
            .collect();
        Body { arm, points, quads, rim }
    }
}

pub fn bodies() -> &'static Bodies {
    static ALL: OnceLock<Bodies> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut r = Reader(include_bytes!("../data/bodies.bin"));
        let bones = (0..r.byte()).map(|_| { let n = r.byte(); String::from_utf8_lossy(r.take(n as usize)).into_owned() }).collect();
        Bodies { bones, two: [r.body(), r.body()] }
    })
}
