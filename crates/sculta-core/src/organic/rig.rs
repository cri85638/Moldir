//! Small vocabulary shared by the ready-made figures: short constructors for clay, and joints.
//!
//! Laying out a figure is hundreds of calls that run once, so these stay out of line: inlined,
//! they would only make the binary bigger.

use super::field::{Clay, Prim, Role, Rot};
use crate::math::Vec3;

/// A ready-made figure before it is sculpted.
#[derive(Debug, Clone)]
pub struct Figure {
    pub clay: Vec<Clay>,
    /// Named places on the figure (`head`, `hand_l`...), for close-ups and for adding things.
    pub anchors: Vec<(&'static str, Vec3)>,
}

impl Figure {
    /// Turn, then move, the whole figure.
    #[must_use]
    pub fn placed(mut self, rot: &Rot, at: Vec3) -> Self {
        let upright = *rot == Rot::IDENTITY;
        self.clay = self
            .clay
            .into_iter()
            .map(|c| {
                let mut c = c.map_prims(|p| p.placed(rot, Vec3::ZERO, at));
                // Once turned or moved sideways the figure no longer straddles the mirror plane.
                c.one_sided |= !upright || at.x != 0.0;
                c
            })
            .collect();
        for (_, p) in &mut self.anchors {
            *p = rot.apply(*p) + at;
        }
        self
    }

    /// Drop or lift the figure until its lowest point rests on `z = 0`.
    pub(super) fn grounded(self) -> Self {
        let low = self
            .clay
            .iter()
            .filter(|c| c.role == Role::Add)
            .flat_map(|c| &c.prims)
            .map(|p| p.bounds().min.z)
            .fold(f64::INFINITY, f64::min);
        self.placed(&Rot::IDENTITY, Vec3::Z * -low)
    }
}

pub(super) fn v(p: [f64; 3]) -> Vec3 {
    Vec3::from_array(p)
}

/// Collects clay and remembers the first bad measure, so figures read as lists of shapes.
#[derive(Default)]
pub(super) struct Sketch {
    clay: Vec<Clay>,
    error: Option<String>,
}

impl Sketch {
    #[inline(never)]
    pub fn add(&mut self, clay: Shape) {
        match clay.0 {
            Ok(c) => self.clay.push(c),
            Err(e) => {
                self.error.get_or_insert(e);
            }
        }
    }

    pub fn len(&self) -> usize {
        self.clay.len()
    }

    /// Everything added since `from` is a left limb followed by its right twin, piece by piece.
    /// Make each left and right piece one pair, so the two sides do not melt into each other.
    pub fn pair_up(&mut self, from: usize) {
        if self.error.is_some() {
            return;
        }
        let half = (self.clay.len() - from) / 2;
        let right = self.clay.split_off(from + half);
        for (l, r) in self.clay[from..].iter_mut().zip(right) {
            l.prims.extend(r.prims);
        }
    }

    pub fn finish(self) -> Result<Vec<Clay>, String> {
        self.error.map_or(Ok(self.clay), Err)
    }
}

/// A piece of clay under construction.
pub(super) struct Shape(Result<Clay, String>);

pub(super) fn blob(at: Vec3, radii: [f64; 3]) -> Shape {
    turned_blob(at, radii, [0.0; 3])
}

#[inline(never)]
pub(super) fn turned_blob(at: Vec3, radii: [f64; 3], deg: [f64; 3]) -> Shape {
    Shape(Prim::blob(at, v(radii), Rot::euler_deg(v(deg))).map(Clay::new))
}

pub(super) fn limb(pts: &[(Vec3, f64)]) -> Shape {
    flat_limb(pts, [1.0; 3], &Rot::IDENTITY)
}

/// Limb with its cross-section scaled along the axes of `rot`.
#[inline(never)]
pub(super) fn flat_limb(pts: &[(Vec3, f64)], flat: [f64; 3], rot: &Rot) -> Shape {
    Shape(Prim::limb(pts, true, v(flat), *rot).map(Clay::new))
}

#[inline(never)]
pub(super) fn block(at: Vec3, size: [f64; 3], round: f64) -> Shape {
    Shape(Prim::block(at, v(size), round, Rot::IDENTITY).map(Clay::new))
}

impl Shape {
    fn with(self, f: impl FnOnce(&mut Clay)) -> Self {
        Self(self.0.map(|mut c| {
            f(&mut c);
            c
        }))
    }

    /// Same softness all over.
    pub fn k(self, k: f64) -> Self {
        self.ks(k, k)
    }

    /// Softness at the root and at the tip of a limb.
    #[inline(never)]
    pub fn ks(self, root: f64, tip: f64) -> Self {
        self.with(|c| {
            c.blend = Some(root);
            c.blend_tip = Some(tip);
        })
    }

    #[inline(never)]
    pub fn color(self, rgb: [f32; 3]) -> Self {
        self.with(|c| c.color = Some(rgb))
    }

    #[inline(never)]
    pub fn soft(self, soft: f64) -> Self {
        self.with(|c| c.soft = Some(soft))
    }

    #[inline(never)]
    pub fn tag(self, tag: &str) -> Self {
        self.with(|c| c.tag = Some(tag.to_string()))
    }

    #[inline(never)]
    pub fn carve(self) -> Self {
        self.with(|c| c.role = Role::Carve)
    }

    /// Colour what the shape covers.
    #[inline(never)]
    pub fn dye(self, rgb: [f32; 3]) -> Self {
        self.with(|c| {
            c.role = Role::Paint;
            c.color = Some(rgb);
        })
    }

    /// Raise (or sink) the painted area.
    #[inline(never)]
    pub fn grow(self, h: f64) -> Self {
        self.with(|c| c.grow = h)
    }

    /// Limit paint to clay with these tags.
    #[inline(never)]
    pub fn on(self, tags: &[&str]) -> Self {
        self.with(|c| c.only = tags.iter().map(|t| (*t).to_string()).collect())
    }

    #[inline(never)]
    pub fn paired(self) -> Self {
        Self(self.0.map(Clay::paired_x))
    }

    #[inline(never)]
    pub fn one_sided(self) -> Self {
        self.with(|c| c.one_sided = true)
    }

    /// Turn about `pivot`, then shift: how a head or a hand follows its joint.
    #[inline(never)]
    pub fn moved(self, rot: &Rot, pivot: Vec3, shift: Vec3) -> Self {
        Self(self.0.map(|c| c.map_prims(|p| p.placed(rot, pivot, shift))))
    }
}

/// Turn about one axis, in degrees.
#[inline(never)]
pub(super) fn turn(x: f64, y: f64, z: f64) -> Rot {
    Rot::euler_deg(Vec3::new(x, y, z))
}

/// Reject a proportion outside the range the figure still holds together in.
pub(super) fn within(what: &str, value: f64, lo: f64, hi: f64) -> Result<f64, String> {
    if value.is_finite() && (lo..=hi).contains(&value) {
        Ok(value)
    } else {
        Err(format!("{what} must be between {lo} and {hi} (got {value})"))
    }
}

/// An animal's eye: a glossy ball in a dark rim, with pupil and a glint. `look` points out of the
/// head on the left side; `slit` makes the pupil a cat's.
#[inline(never)]
pub(super) fn eye(sk: &mut Sketch, at: Vec3, r: f64, look: Vec3, iris: [f32; 3], slit: bool) {
    let look = look.normalized();
    // Seated in the head, not stuck on it.
    let at = at - look * (r * 0.34);
    sk.add(blob(at - look * (r * 0.34), [r * 1.12; 3]).k(r * 0.25).color([0.07, 0.05, 0.05]).soft(0.0).tag("eyes").paired());
    sk.add(blob(at, [r; 3]).k(0.0).color(iris).soft(0.0).tag("eyes").paired());
    let front = at + look * r;
    let pupil = if slit { [r * 0.20, r * 0.5, r * 0.62] } else { [r * 0.50; 3] };
    sk.add(turned_blob(front, pupil, [0.0, 0.0, 30.0]).dye([0.02, 0.02, 0.02]).on(&["eyes"]).paired());
    let glint = front + Vec3::new(0.12, 0.0, 0.40) * r;
    sk.add(blob(glint, [r * 0.24; 3]).dye([0.96, 0.96, 0.96]).on(&["eyes"]).paired());
}
