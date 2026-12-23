//! The implicit surface behind [`super::sculpt`]: clay primitives and how they combine.

use crate::math::{Aabb, Vec3};
use smallvec::SmallVec;

/// Samples per stretch between two control points, only used to find where to start looking for
/// the closest point of a limb.
const LIMB_STEPS: usize = 4;
/// Range the longest side of a figure has to be in, in model units.
const SIZES: std::ops::RangeInclusive<f64> = 1e-9..=1e9;
/// Most control points one limb accepts.
pub const MAX_LIMB_POINTS: usize = 64;

/// Rotation stored as the images of the three local axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rot {
    x: Vec3,
    y: Vec3,
    z: Vec3,
}

impl Rot {
    pub const IDENTITY: Self = Self { x: Vec3::X, y: Vec3::Y, z: Vec3::Z };

    /// Rotation about X, then Y, then Z, in degrees (the order `rot=(rx,ry,rz)` uses).
    #[must_use]
    pub fn euler_deg(deg: Vec3) -> Self {
        let turn = |v: Vec3| {
            v.rotate_x(deg.x.to_radians()).rotate_y(deg.y.to_radians()).rotate_z(deg.z.to_radians())
        };
        Self { x: turn(Vec3::X), y: turn(Vec3::Y), z: turn(Vec3::Z) }
    }

    /// Local direction to world.
    #[must_use]
    pub fn apply(&self, v: Vec3) -> Vec3 {
        self.x * v.x + self.y * v.y + self.z * v.z
    }

    /// World direction to local.
    #[must_use]
    pub fn inverse(&self, v: Vec3) -> Vec3 {
        Vec3::new(self.x.dot(v), self.y.dot(v), self.z.dot(v))
    }

    /// `self` after `first`.
    #[must_use]
    pub fn after(&self, first: &Self) -> Self {
        Self { x: self.apply(first.x), y: self.apply(first.y), z: self.apply(first.z) }
    }

    /// The same turn seen in a mirror standing on the YZ plane.
    fn mirrored_x(&self) -> Self {
        let m = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
        // Conjugating by the reflection keeps this a proper rotation.
        Self { x: m(self.x) * -1.0, y: m(self.y), z: m(self.z) }
    }
}

/// The stretch of a limb between two control points, in the limb's flattened space.
#[derive(Debug, Clone)]
struct Span {
    /// Position as a cubic in `t`: `c0 + c1 t + c2 t^2 + c3 t^3`.
    c: [Vec3; 4],
    /// Radius as a cubic in `t`.
    r: [f64; 4],
    /// Share of the limb's length at both ends (`0` at the root).
    s: [f64; 2],
    /// Points and radii at even steps of `t`, kept because the search reads them constantly.
    samples: SmallVec<[(Vec3, f64); LIMB_STEPS + 1]>,
}

impl Span {
    fn at(&self, t: f64) -> Vec3 {
        ((self.c[3] * t + self.c[2]) * t + self.c[1]) * t + self.c[0]
    }

    fn slope(&self, t: f64) -> Vec3 {
        (self.c[3] * (3.0 * t) + self.c[2] * 2.0) * t + self.c[1]
    }

    fn radius(&self, t: f64) -> f64 {
        ((self.r[3] * t + self.r[2]) * t + self.r[1]) * t + self.r[0]
    }

    fn radius_slope(&self, t: f64) -> f64 {
        (self.r[3] * 3.0 * t + self.r[2] * 2.0) * t + self.r[1]
    }
}

/// Coefficients of the cubic with values `a`, `b` and end slopes `ma`, `mb` over `t` in `0..=1`.
fn hermite<T>(a: T, b: T, ma: T, mb: T) -> [T; 4]
where
    T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f64, Output = T>,
{
    let d = b - a;
    [a, ma, d * 3.0 - ma * 2.0 - mb, ma + mb - d * 2.0]
}

/// One solid volume with an (approximate) signed distance.
#[derive(Debug, Clone)]
pub struct Prim {
    shape: Shape,
    bounds: Aabb,
}

#[derive(Debug, Clone)]
enum Shape {
    Blob { center: Vec3, radii: Vec3, rot: Rot },
    Limb { ctrl: Vec<(Vec3, f64)>, curved: bool, flat: Vec3, rot: Rot, spans: Vec<Span>, len: f64 },
    Block { center: Vec3, half: Vec3, round: f64, rot: Rot },
}

/// Distance to a primitive plus what the mesher needs to know about the closest spot.
#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub d: f64,
    /// Local thickness (radius) that sets how fine the mesh must be, see [`grain`].
    pub size: f64,
    /// Smallest half thickness there.
    pub thin: f64,
    /// Position along a limb, `0` at the root and `1` at the tip (`0` for other shapes).
    pub s: f64,
    /// Length of the limb (infinite for other shapes, which have no far end).
    len: f64,
}

fn finite_positive(name: &str, what: &str, v: f64) -> Result<(), String> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(format!("{name}: {what} must be a positive number (got {v})"))
    }
}

fn finite_point(name: &str, p: Vec3) -> Result<(), String> {
    if p.is_finite() {
        Ok(())
    } else {
        Err(format!("{name}: position must be finite"))
    }
}

fn min_axis(v: Vec3) -> f64 {
    v.x.min(v.y).min(v.z)
}

/// Thickness that decides how fine the mesh must be: the middle one of the three half axes, or
/// less when the volume is a thin sheet. A sheet needs cells that fit between its faces, not the
/// ring of cells that keeps a finger round.
fn grain(v: Vec3) -> f64 {
    let lo = min_axis(v);
    let hi = v.x.max(v.y).max(v.z);
    let mid = v.x + v.y + v.z - lo - hi;
    mid.min(lo * 2.4)
}

impl Prim {
    /// Ellipsoid mass.
    ///
    /// # Errors
    /// Radii must be positive and every number finite.
    pub fn blob(center: Vec3, radii: Vec3, rot: Rot) -> Result<Self, String> {
        for r in radii.to_array() {
            finite_positive("blob", "radius", r)?;
        }
        finite_point("blob", center)?;
        Ok(Self::build(Shape::Blob { center, radii, rot }))
    }

    /// Tapered tube through `(point, radius)` controls. `curved` smooths the path; `flat` widens
    /// or thins the cross-section along the (rotated) axes, e.g. `(1.4, 0.8, 1)` for a chest.
    ///
    /// # Errors
    /// Needs 2..=64 finite, distinct points with positive radii and positive `flat` factors.
    pub fn limb(ctrl: &[(Vec3, f64)], curved: bool, flat: Vec3, rot: Rot) -> Result<Self, String> {
        if !(2..=MAX_LIMB_POINTS).contains(&ctrl.len()) {
            return Err(format!(
                "limb: needs 2 to {MAX_LIMB_POINTS} (x,y,z,r) points (got {})",
                ctrl.len()
            ));
        }
        for &(p, r) in ctrl {
            finite_point("limb", p)?;
            finite_positive("limb", "radius", r)?;
        }
        for f in flat.to_array() {
            finite_positive("limb", "flat factor", f)?;
        }
        if ctrl.iter().all(|(p, _)| (*p - ctrl[0].0).len_sq() < 1e-24) {
            return Err("limb: all points are in the same place (use blob for a ball)".into());
        }
        Ok(Self::build(Shape::Limb { ctrl: ctrl.to_vec(), curved, flat, rot, spans: Vec::new(), len: 0.0 }))
    }

    /// Box with rounded edges.
    ///
    /// # Errors
    /// Sizes must be positive and `round` between 0 and half the smallest side.
    pub fn block(center: Vec3, size: Vec3, round: f64, rot: Rot) -> Result<Self, String> {
        for s in size.to_array() {
            finite_positive("block", "size", s)?;
        }
        finite_point("block", center)?;
        if !round.is_finite() || round < 0.0 {
            return Err(format!("block: round must be 0 or more (got {round})"));
        }
        let half = size * 0.5;
        let round = round.min(min_axis(half));
        Ok(Self::build(Shape::Block { center, half, round, rot }))
    }

    fn build(mut shape: Shape) -> Self {
        let mut bounds = Aabb::empty();
        let mut cover = |c: Vec3, e: Vec3| {
            bounds.min = bounds.min.min(c - e);
            bounds.max = bounds.max.max(c + e);
        };
        // Half extents of a rotated box: each world axis sums the three local contributions.
        let spread = |rot: &Rot, h: Vec3| {
            let part = |a: Vec3, s: f64| Vec3::new(a.x.abs() * s, a.y.abs() * s, a.z.abs() * s);
            part(rot.x, h.x) + part(rot.y, h.y) + part(rot.z, h.z)
        };
        match &mut shape {
            Shape::Blob { center, radii, rot } => cover(*center, spread(rot, *radii)),
            Shape::Block { center, half, rot, .. } => cover(*center, spread(rot, *half)),
            Shape::Limb { ctrl, curved, flat, rot, spans, len } => {
                *len = ctrl.windows(2).map(|w| (w[1].0 - w[0].0).len()).sum();
                let q: Vec<Vec3> = ctrl
                    .iter()
                    .map(|c| {
                        let l = rot.inverse(c.0);
                        Vec3::new(l.x / flat.x, l.y / flat.y, l.z / flat.z)
                    })
                    .collect();
                *spans = limb_spans(&q, ctrl, *curved);
                for span in spans.iter() {
                    for i in 0..=8 {
                        let t = f64::from(i) / 8.0;
                        let p = span.at(t);
                        let world = rot.apply(Vec3::new(p.x * flat.x, p.y * flat.y, p.z * flat.z));
                        cover(world, spread(rot, *flat * span.radius(t)));
                    }
                }
            }
        }
        Self { shape, bounds }
    }

    #[must_use]
    pub fn bounds(&self) -> Aabb {
        self.bounds
    }

    /// The same volume turned by `rot` about `pivot`, then moved by `shift`.
    #[must_use]
    pub fn placed(&self, rot: &Rot, pivot: Vec3, shift: Vec3) -> Self {
        let mv = |p: Vec3| rot.apply(p - pivot) + pivot + shift;
        Self::build(match &self.shape {
            Shape::Blob { center, radii, rot: r } => {
                Shape::Blob { center: mv(*center), radii: *radii, rot: rot.after(r) }
            }
            Shape::Block { center, half, round, rot: r } => {
                Shape::Block { center: mv(*center), half: *half, round: *round, rot: rot.after(r) }
            }
            Shape::Limb { ctrl, curved, flat, rot: r, .. } => Shape::Limb {
                ctrl: ctrl.iter().map(|&(p, rad)| (mv(p), rad)).collect(),
                curved: *curved,
                flat: *flat,
                rot: rot.after(r),
                spans: Vec::new(), len: 0.0,
            },
        })
    }

    /// Uniformly scaled about the world origin.
    #[must_use]
    pub fn scaled(&self, k: f64) -> Self {
        Self::build(match &self.shape {
            Shape::Blob { center, radii, rot } => {
                Shape::Blob { center: *center * k, radii: *radii * k, rot: *rot }
            }
            Shape::Block { center, half, round, rot } => {
                Shape::Block { center: *center * k, half: *half * k, round: round * k, rot: *rot }
            }
            Shape::Limb { ctrl, curved, flat, rot, .. } => Shape::Limb {
                ctrl: ctrl.iter().map(|&(p, r)| (p * k, r * k)).collect(),
                curved: *curved,
                flat: *flat,
                rot: *rot,
                spans: Vec::new(), len: 0.0,
            },
        })
    }

    #[must_use]
    pub fn mirrored_x(&self) -> Self {
        let m = |p: Vec3| Vec3::new(-p.x, p.y, p.z);
        Self::build(match &self.shape {
            Shape::Blob { center, radii, rot } => {
                Shape::Blob { center: m(*center), radii: *radii, rot: rot.mirrored_x() }
            }
            Shape::Block { center, half, round, rot } => {
                Shape::Block { center: m(*center), half: *half, round: *round, rot: rot.mirrored_x() }
            }
            Shape::Limb { ctrl, curved, flat, rot, .. } => Shape::Limb {
                ctrl: ctrl.iter().map(|&(p, r)| (m(p), r)).collect(),
                curved: *curved,
                flat: *flat,
                rot: rot.mirrored_x(),
                spans: Vec::new(), len: 0.0,
            },
        })
    }

    /// Whether the volume is its own mirror image, so `sym` need not copy it.
    fn sits_on_mirror_plane(&self) -> bool {
        let tol = 1e-9 * self.bounds.size().len().max(1e-9);
        let on_plane = |p: Vec3| p.x.abs() <= tol;
        let straight = |r: &Rot| r.x.y.abs() < 1e-9 && r.x.z.abs() < 1e-9;
        match &self.shape {
            Shape::Blob { center, rot, .. } | Shape::Block { center, rot, .. } => {
                on_plane(*center) && straight(rot)
            }
            Shape::Limb { ctrl, rot, .. } => {
                ctrl.iter().all(|(p, _)| on_plane(*p)) && straight(rot)
            }
        }
    }

    #[must_use]
    pub fn hit(&self, p: Vec3) -> Hit {
        match &self.shape {
            Shape::Blob { center, radii, rot } => {
                let l = rot.inverse(p - *center);
                let n = Vec3::new(l.x / radii.x, l.y / radii.y, l.z / radii.z);
                let g = Vec3::new(n.x / radii.x, n.y / radii.y, n.z / radii.z);
                let (k0, k1) = (n.len(), g.len());
                let smallest = min_axis(*radii);
                // Near the centre the first-order formula divides by zero; the true value there
                // is minus the smallest radius.
                let d = if k0 < 1e-6 { -smallest } else { (k0 * (k0 - 1.0) / k1).max(-smallest) };
                Hit { d, size: grain(*radii), thin: smallest, s: 0.0, len: f64::INFINITY }
            }
            Shape::Block { center, half, round, rot } => {
                let l = rot.inverse(p - *center);
                let q = Vec3::new(l.x.abs(), l.y.abs(), l.z.abs()) - *half + Vec3::splat(*round);
                let d = q.max(Vec3::ZERO).len() + q.x.max(q.y).max(q.z).min(0.0) - round;
                Hit { d, size: grain(*half), thin: min_axis(*half), s: 0.0, len: f64::INFINITY }
            }
            Shape::Limb { flat, rot, spans, len, .. } => {
                let l = rot.inverse(p);
                let q = Vec3::new(l.x / flat.x, l.y / flat.y, l.z / flat.z);
                let (span, t) = closest_on_limb(spans, q);
                let off = q - span.at(t);
                let rad = span.radius(t);
                let narrow = min_axis(*flat);
                let gap = off.len();
                let d = if gap < 1e-12 {
                    -rad * narrow
                } else {
                    let n = off / gap;
                    (gap - rad) / Vec3::new(n.x / flat.x, n.y / flat.y, n.z / flat.z).len()
                };
                Hit { d, size: rad * grain(*flat), thin: rad * narrow, s: span.s[0] + (span.s[1] - span.s[0]) * t, len: *len }
            }
        }
    }
}

/// Stretch and position on it whose ball reaches closest to `q`.
fn closest_on_limb(spans: &[Span], q: Vec3) -> (&Span, f64) {
    let (mut best, mut at) = (f64::INFINITY, (0usize, 0.0f64));
    for (i, span) in spans.iter().enumerate() {
        let steps = (span.samples.len() - 1) as f64;
        for (k, w) in span.samples.windows(2).enumerate() {
            let ((a, ra), (b, rb)) = (w[0], w[1]);
            let (ab, aq) = (b - a, q - a);
            let len2 = ab.len_sq();
            let u = if len2 > 0.0 { (aq.dot(ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
            let d = (aq - ab * u).len() - (ra + (rb - ra) * u);
            if d < best {
                (best, at) = (d, (i, (k as f64 + u) / steps));
            }
        }
    }
    // Slide along the real curve until the distance stops changing, so the surface has no trace
    // of the straight pieces above.
    let (mut i, mut t) = at;
    for _ in 0..3 {
        let span = &spans[i];
        let off = q - span.at(t);
        let len = off.len();
        let dir = span.slope(t);
        let speed2 = dir.len_sq();
        if len < 1e-12 || speed2 < 1e-24 {
            break;
        }
        // d/dt (|q - c| - r) and a safe estimate of its slope.
        let rise = -off.dot(dir) / len - span.radius_slope(t);
        let step = (-rise * len / speed2).clamp(-0.25, 0.25);
        t += step;
        if t < 0.0 {
            if i > 0 {
                i -= 1;
                t = 1.0;
            } else {
                t = 0.0;
            }
        } else if t > 1.0 {
            if i + 1 < spans.len() {
                i += 1;
                t = 0.0;
            } else {
                t = 1.0;
            }
        }
        if step.abs() < 1e-5 {
            break;
        }
    }
    (&spans[i], t)
}

/// Cubic stretches through the controls: a Catmull-Rom path whose radius never overshoots.
fn limb_spans(q: &[Vec3], ctrl: &[(Vec3, f64)], curved: bool) -> Vec<Span> {
    let n = q.len();
    let len: Vec<f64> = q.windows(2).map(|w| (w[1] - w[0]).len().max(1e-12)).collect();
    let total: f64 = len.iter().sum();
    let curved = curved && n > 2;
    // Slopes per unit of length at every control, weighted so uneven spacing does not overshoot.
    let path_slope = |i: usize| -> Vec3 {
        let d = |k: usize| (q[k + 1] - q[k]) / len[k];
        if i == 0 {
            d(0)
        } else if i == n - 1 {
            d(n - 2)
        } else {
            (d(i - 1) * len[i] + d(i) * len[i - 1]) / (len[i - 1] + len[i])
        }
    };
    let radius_slope = |i: usize| -> f64 {
        let d = |k: usize| (ctrl[k + 1].1 - ctrl[k].1) / len[k];
        if i == 0 {
            d(0)
        } else if i == n - 1 {
            d(n - 2)
        } else {
            let (a, b) = (d(i - 1), d(i));
            // Harmonic mean: flat at a bulge or a waist, never past either neighbour.
            if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
        }
    };
    let mut run = 0.0;
    (0..n - 1)
        .map(|i| {
            let (h, start) = (len[i], run / total);
            run += h;
            let line = q[i + 1] - q[i];
            let dr = ctrl[i + 1].1 - ctrl[i].1;
            let (c, r) = if curved {
                (
                    hermite(q[i], q[i + 1], path_slope(i) * h, path_slope(i + 1) * h),
                    hermite(ctrl[i].1, ctrl[i + 1].1, radius_slope(i) * h, radius_slope(i + 1) * h),
                )
            } else {
                ([q[i], line, Vec3::ZERO, Vec3::ZERO], [ctrl[i].1, dr, 0.0, 0.0])
            };
            let mut span = Span { c, r, s: [start, run / total], samples: SmallVec::new() };
            let steps = if curved { LIMB_STEPS } else { 1 };
            for k in 0..=steps {
                let t = k as f64 / steps as f64;
                span.samples.push((span.at(t), span.radius(t)));
            }
            span
        })
        .collect()
}

pub(crate) fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Quadratic smooth minimum; only values closer than `k` affect each other.
#[inline]
fn smin(a: f64, b: f64, k: f64) -> f64 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// What a piece of clay does to the figure built by the pieces before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Joins the figure.
    Add,
    /// Is removed from the figure.
    Carve,
    /// Leaves the volume alone (unless `grow` is set) and colours what it touches.
    Paint,
}

/// One piece of a figure.
#[derive(Debug, Clone)]
pub struct Clay {
    /// The volume, and its mirror twin when the piece comes in a left/right pair.
    pub prims: SmallVec<[Prim; 2]>,
    pub role: Role,
    /// Softness of the joint, as a distance. `None` takes the figure's default.
    pub blend: Option<f64>,
    /// Softness at the far end of a limb (`None`: a quarter of `blend`), so fingers and arms
    /// melt into what they grow from and not into what they pass by.
    pub blend_tip: Option<f64>,
    pub color: Option<[f32; 3]>,
    /// Width of the colour transition at the edge of a painted area, or towards the volumes this
    /// one joins. `None` is crisp but lets a softer neighbour blend in; `Some(0.0)` never blends.
    pub soft: Option<f64>,
    /// How far a painted area is raised (clothes) or sunk (negative).
    pub grow: f64,
    /// Restricts painting to clay carrying one of these tags (empty: all of it).
    pub only: Vec<String>,
    /// Name given to the faces this piece produces.
    pub tag: Option<String>,
    /// The piece already belongs to one side (a posed arm), so `paired_x` leaves it alone.
    pub one_sided: bool,
}

impl Clay {
    #[must_use]
    pub fn new(prim: Prim) -> Self {
        Self {
            prims: SmallVec::from_iter([prim]),
            role: Role::Add,
            blend: None,
            blend_tip: None,
            color: None,
            soft: None,
            grow: 0.0,
            only: Vec::new(),
            tag: None,
            one_sided: false,
        }
    }

    /// The same piece with a twin on the other side of the YZ plane; pieces centred on the plane
    /// are returned unchanged.
    #[must_use]
    pub fn paired_x(mut self) -> Self {
        if self.prims.len() == 1 && !self.one_sided && !self.prims[0].sits_on_mirror_plane() {
            let twin = self.prims[0].mirrored_x();
            self.prims.push(twin);
        }
        self
    }

    /// Apply `f` to every volume of the piece.
    #[must_use]
    pub fn map_prims(mut self, f: impl Fn(&Prim) -> Prim) -> Self {
        for p in &mut self.prims {
            *p = f(p);
        }
        self
    }

    /// Everything about the piece scaled about the origin.
    #[must_use]
    pub fn scaled(self, k: f64) -> Self {
        let mut c = self.map_prims(|p| p.scaled(k));
        c.blend = c.blend.map(|b| b * k);
        c.blend_tip = c.blend_tip.map(|b| b * k);
        c.soft = c.soft.map(|s| s * k);
        c.grow *= k;
        c
    }
}

struct Piece {
    clay: Clay,
    blend: f64,
    blend_tip: f64,
    /// Width of the edge of a painted area. A raised one needs some, or its wall has no slope.
    edge: f64,
    color: [f32; 3],
    /// Index into [`Field::tags`].
    tag: u16,
    only: SmallVec<[u16; 2]>,
    bounds: Aabb,
}

/// How one piece meets a point.
#[derive(Clone, Copy)]
struct Touch {
    d: f64,
    size: f64,
    thin: f64,
    /// Softness of the joint at the closest spot.
    k: f64,
    /// How fast `k` can change per unit of distance.
    dk: f64,
}

/// A whole figure as one implicit surface (negative inside).
pub struct Field {
    pieces: Vec<Piece>,
    tags: Vec<String>,
    bounds: Aabb,
    blend_max: f64,
    /// Sum of every outward `grow`, which moves the surface past the clay.
    grow_max: f64,
    needs_share: bool,
}

/// Colour and name of a spot on the surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finish {
    pub color: [f32; 3],
    /// Index into [`Field::tags`].
    pub tag: u16,
}

impl Field {
    /// Fuse `clay` in order. `blend` is the default joint softness and `color` the default colour.
    ///
    /// # Errors
    /// At least one piece must add volume, and every softness must be finite and not negative.
    pub fn new(clay: &[Clay], blend: f64, color: [f32; 3]) -> Result<Self, String> {
        if !clay.iter().any(|c| c.role == Role::Add) {
            return Err("sculpt: needs at least one blob, limb or block that adds volume".into());
        }
        let mut bounds = Aabb::empty();
        for p in clay.iter().filter(|c| c.role == Role::Add).flat_map(|c| &c.prims) {
            bounds.min = bounds.min.min(p.bounds.min);
            bounds.max = bounds.max.max(p.bounds.max);
        }
        let span = bounds.size();
        let longest = span.x.max(span.y).max(span.z);
        if !SIZES.contains(&longest) || !bounds.min.is_finite() || !bounds.max.is_finite() {
            return Err(format!(
                "sculpt: the size of the figure ({longest:.3e}) must be between {:e} and {:e}",
                SIZES.start(),
                SIZES.end()
            ));
        }
        let mut tags = vec!["skin".to_string()];
        let mut intern = |name: &str| {
            let i = tags.iter().position(|t| t == name).unwrap_or_else(|| {
                tags.push(name.to_string());
                tags.len() - 1
            });
            u16::try_from(i).map_err(|_| "sculpt: too many different tags".to_string())
        };
        let mut pieces = Vec::with_capacity(clay.len());
        let (mut blend_max, mut grow_max) = (0.0f64, 0.0f64);
        for c in clay {
            let k = c.blend.unwrap_or(blend);
            let k_tip = c.blend_tip.unwrap_or(k * 0.25);
            for (what, v) in [("k", k), ("k_tip", k_tip), ("soft", c.soft.unwrap_or(0.0))] {
                if !v.is_finite() || v < 0.0 {
                    return Err(format!("sculpt: {what} must be 0 or more (got {v})"));
                }
            }
            if !c.grow.is_finite() || c.grow.abs() > longest {
                return Err(format!("sculpt: grow ({}) must be smaller than the figure", c.grow));
            }
            // Softer than the whole figure makes no difference, only a wider search.
            let (k, k_tip) = (k.min(longest), k_tip.min(longest));
            let mut b = Aabb::empty();
            for p in &c.prims {
                b.min = b.min.min(p.bounds.min);
                b.max = b.max.max(p.bounds.max);
            }
            if c.role == Role::Paint {
                grow_max += c.grow.max(0.0);
            } else {
                blend_max = blend_max.max(k).max(k_tip);
            }
            pieces.push(Piece {
                blend: k,
                blend_tip: k_tip,
                edge: c.soft.unwrap_or(0.0).max(c.grow.abs() * 1.2),
                color: c.color.unwrap_or(color),
                tag: c.tag.as_deref().map_or(Ok(0), &mut intern)?,
                only: c.only.iter().map(|t| intern(t)).collect::<Result<_, _>>()?,
                bounds: b,
                clay: c.clone(),
            });
        }
        let needs_share = pieces
            .iter()
            .any(|p| p.clay.role == Role::Paint && p.clay.grow != 0.0 && !p.only.is_empty());
        let pad = Vec3::splat(grow_max + blend_max * 0.25);
        bounds.min = bounds.min - pad;
        bounds.max += pad;
        Ok(Self { pieces, tags, bounds, blend_max, grow_max, needs_share })
    }

    #[must_use]
    pub fn bounds(&self) -> Aabb {
        self.bounds
    }

    /// How many added volumes measure less than `size` from corner to corner.
    pub(crate) fn smaller_than(&self, size: f64) -> usize {
        self.pieces
            .iter()
            .filter(|p| p.clay.role == Role::Add)
            .flat_map(|p| &p.clay.prims)
            .filter(|p| p.bounds.size().len() < size)
            .count()
    }

    #[must_use]
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    #[must_use]
    pub fn all(&self) -> Vec<u32> {
        (0..self.pieces.len() as u32).collect()
    }

    fn touch(piece: &Piece, p: Vec3) -> Touch {
        // The softness falls from root to middle, at most three times its drop per limb length.
        let fall = (piece.blend_tip - piece.blend).abs() * 3.0;
        let read = |prim: &Prim| {
            let h = prim.hit(p);
            let k = piece.blend + (piece.blend_tip - piece.blend) * smoothstep(h.s * 2.0);
            Touch { d: h.d, size: h.size, thin: h.thin, k, dk: fall / h.len }
        };
        let a = read(&piece.clay.prims[0]);
        let Some(twin) = piece.clay.prims.get(1) else { return a };
        let b = read(twin);
        let d = smin(a.d, b.d, 0.25 * a.k.min(b.k));
        Touch { d, ..if b.d < a.d { b } else { a } }
    }

    /// How much of a painted area covers a spot at distance `d` from its edge.
    fn cover(d: f64, soft: f64) -> f64 {
        if soft <= 0.0 {
            return if d < 0.0 { 1.0 } else { 0.0 };
        }
        smoothstep(0.5 - d / soft)
    }

    /// Signed distance-like value at `p`, looking only at the pieces listed in `active`.
    #[must_use]
    pub fn eval(&self, p: Vec3, active: &[u32]) -> f64 {
        self.fold(active, |piece, f| {
            // A piece further away than its joint can reach leaves the value alone.
            let idle = piece.clay.role == Role::Add
                && f < f64::INFINITY
                && box_distance(&piece.bounds, p) >= f + self.blend_max;
            (!idle).then(|| Self::touch(piece, p))
        })
    }

    /// Fuse pieces in order. `probe` measures one, given the value so far, or skips it.
    fn fold(&self, active: &[u32], mut probe: impl FnMut(&Piece, f64) -> Option<Touch>) -> f64 {
        let mut f = f64::INFINITY;
        let mut near: SmallVec<[(f64, u16); 24]> = SmallVec::new();
        for &i in active {
            let piece = &self.pieces[i as usize];
            if piece.clay.role == Role::Paint && piece.clay.grow == 0.0 {
                continue;
            }
            let Some(t) = probe(piece, f) else { continue };
            match piece.clay.role {
                Role::Add => {
                    f = if f == f64::INFINITY { t.d } else { smin(f, t.d, t.k) };
                    if self.needs_share {
                        near.push((t.d, piece.tag));
                    }
                }
                Role::Carve => f = -smin(-f, t.d, t.k),
                Role::Paint => {
                    let mut w = Self::cover(t.d, piece.edge);
                    if w > 0.0 && !piece.only.is_empty() {
                        w *= share(&near, &piece.only, self.blend_max * 0.25);
                    }
                    f -= piece.clay.grow * w;
                }
            }
        }
        f
    }

    /// Measure a cell with centre `c` and half diagonal `radius` once, for everything the octree
    /// asks: whether the surface can reach the cell, the pieces of `from` that matter anywhere
    /// inside (left in `out`), and the cell size the surface needs there. That size is a `share`
    /// of the thinnest clay, or `edge` where colours change or something is carved.
    pub(crate) fn survey(
        &self,
        c: Vec3,
        radius: f64,
        from: &[u32],
        share: f64,
        edge: f64,
        out: &mut Vec<u32>,
    ) -> (bool, f64) {
        let mut seen: SmallVec<[Touch; 64]> = SmallVec::with_capacity(from.len());
        for &i in from {
            seen.push(Self::touch(&self.pieces[i as usize], c));
        }
        let solid = |i: u32| {
            let clay = &self.pieces[i as usize].clay;
            clay.role != Role::Paint || clay.grow != 0.0
        };
        let mut next = from.iter().zip(&seen).filter(|(i, _)| solid(**i)).map(|(_, t)| *t);
        let f = self.fold(from, |_, _| next.next());
        // A piece matters while it is within a joint's softness of the surface. Only joints that
        // can be at work in this cell count, with slack because distances are estimates.
        let slack = 3.0 * radius;
        let mut soft = 0.0f64;
        for (&i, t) in from.iter().zip(&seen) {
            let role = self.pieces[i as usize].clay.role;
            let k = t.k + t.dk * slack;
            let gap = if role == Role::Carve { t.d + f.min(0.0) } else { t.d - f };
            if role != Role::Paint && gap < slack + k {
                soft = soft.max(k);
            }
        }
        let reach = slack + 1.25 * soft + self.grow_max;
        let close = radius * 1.5;
        let mut need = f64::INFINITY;
        let mut first: Option<(f64, [f32; 3])> = None;
        let mut second: Option<(f64, [f32; 3])> = None;
        out.clear();
        let (mut any_volume, mut steep) = (false, false);
        for (&i, t) in from.iter().zip(&seen) {
            let piece = &self.pieces[i as usize];
            let touches = t.d.abs() < close;
            let keep = match piece.clay.role {
                Role::Add => {
                    if t.d < close {
                        need = need.min(t.size * share);
                    }
                    let here = (t.d, piece.color);
                    if first.is_none_or(|f| here.0 < f.0) {
                        second = first;
                        first = Some(here);
                    } else if second.is_none_or(|s| here.0 < s.0) {
                        second = Some(here);
                    }
                    t.d < f + reach
                }
                Role::Carve => {
                    if touches {
                        // What a hollow leaves standing can be thinner than the hollow itself.
                        need = need.min((t.thin * share).max(edge * 0.5));
                    }
                    t.d < reach + (-f).max(0.0)
                }
                Role::Paint => {
                    if touches {
                        need = need.min(edge.min(t.size * share));
                    }
                    t.d < reach + piece.edge
                }
            };
            if keep {
                any_volume |= piece.clay.role == Role::Add;
                let band = piece.edge * 0.5 + radius * 1.5;
                steep |= piece.clay.role == Role::Paint && piece.clay.grow != 0.0 && t.d.abs() < band;
                out.push(i);
            }
        }
        // Dropping every volume would leave nothing to measure against.
        if !any_volume {
            out.clear();
            out.extend_from_slice(from);
        }
        if let (Some(a), Some(b)) = (first, second) {
            if a.1 != b.1 && (a.0 - b.0).abs() < radius * 2.0 {
                need = need.min(edge);
            }
        }
        // The value changes at most about as fast as the distance, but the edge of a raised or
        // sunk area adds a slope of its own.
        let near = f.abs() <= radius * if steep { 2.75 } else { 1.5 };
        (near, need)
    }

    /// Colour and tag at a point on the surface, where the mesh has vertices `cell` apart. Near a
    /// border the colour is the average over the cell, so edges come out clean, not stepped.
    #[must_use]
    pub fn finish(&self, p: Vec3, cell: f64, active: &[u32]) -> Finish {
        let (here, border) = self.finish_at(p, active);
        if border > cell {
            return here;
        }
        let mut sum = here.color.map(|c| 2.0 * f64::from(c));
        for i in 0..8 {
            let side = |bit: i32| if i >> bit & 1 == 0 { -0.45 * cell } else { 0.45 * cell };
            let near = self.finish_at(p + Vec3::new(side(0), side(1), side(2)), active).0;
            for (s, c) in sum.iter_mut().zip(near.color) {
                *s += f64::from(c);
            }
        }
        Finish { color: sum.map(|s| (s / 10.0) as f32), tag: here.tag }
    }

    /// Colour and tag at exactly `p`, and roughly how far away the colour changes.
    fn finish_at(&self, p: Vec3, active: &[u32]) -> (Finish, f64) {
        // Follow the figure as it is built: a volume owns the spot while it is the outermost one
        // left there, so what shows through a carved opening belongs to the volume behind it.
        let mut f = f64::INFINITY;
        let mut owner = None;
        let mut near: SmallVec<[(f64, u32); 24]> = SmallVec::new();
        for &i in active {
            let piece = &self.pieces[i as usize];
            match piece.clay.role {
                Role::Add => {
                    let d = Self::touch(piece, p).d;
                    if d < f {
                        (f, owner) = (d, Some(i));
                    }
                    near.push((d, i));
                }
                Role::Carve => {
                    let cut = -Self::touch(piece, p).d;
                    if cut > f {
                        f = cut;
                        // Volumes cut away here no longer compete for the spot.
                        near.iter_mut().for_each(|n| n.0 = n.0.max(cut));
                    }
                }
                Role::Paint => {}
            }
        }
        let Some(owner) = owner else {
            return (Finish { color: [0.8; 3], tag: 0 }, f64::INFINITY);
        };
        let mine = &self.pieces[owner as usize];
        let mut border = f64::INFINITY;
        let mut sum = mine.color.map(f64::from);
        let mut total = 1.0;
        for &(d, i) in near.iter().filter(|n| n.1 != owner) {
            let piece = &self.pieces[i as usize];
            if piece.color == mine.color {
                continue;
            }
            // Two surfaces that cross drift apart by up to twice the distance travelled.
            border = border.min((d - f) * 0.5);
            let soft = match (piece.clay.soft, mine.clay.soft) {
                (Some(a), Some(b)) => a.min(b),
                (a, b) => a.or(b).unwrap_or(0.0),
            };
            if soft > 0.0 {
                let w = smoothstep(1.0 - (d - f) / soft);
                for (s, c) in sum.iter_mut().zip(piece.color) {
                    *s += w * f64::from(c);
                }
                total += w;
            }
        }
        let mut color = sum.map(|s| s / total);
        let mut tag = mine.tag;
        for &i in active {
            let piece = &self.pieces[i as usize];
            if piece.clay.role != Role::Paint || !(piece.only.is_empty() || piece.only.contains(&mine.tag)) {
                continue;
            }
            let d = Self::touch(piece, p).d;
            border = border.min(d.abs());
            let w = Self::cover(d, piece.clay.soft.unwrap_or(0.0));
            if w > 0.0 && piece.clay.color.is_some() {
                for (c, target) in color.iter_mut().zip(piece.color) {
                    *c += (f64::from(target) - *c) * w;
                }
            }
            if w > 0.5 && piece.clay.tag.is_some() {
                tag = piece.tag;
            }
        }
        (Finish { color: color.map(|c| c as f32), tag }, border)
    }
}

/// Part of the clay around a spot that carries one of `tags`, by closeness.
fn share(near: &[(f64, u16)], tags: &[u16], soft: f64) -> f64 {
    let best = near.iter().map(|n| n.0).fold(f64::INFINITY, f64::min);
    let soft = soft.max(1e-9);
    let (mut mine, mut total) = (0.0, 0.0);
    for &(d, t) in near {
        let w = (1.0 - (d - best) / soft).max(0.0);
        total += w;
        if tags.contains(&t) {
            mine += w;
        }
    }
    mine / total.max(1e-12)
}

fn box_distance(b: &Aabb, p: Vec3) -> f64 {
    (b.min - p).max(p - b.max).max(Vec3::ZERO).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ball(x: f64, y: f64, z: f64, r: f64) -> Clay {
        Clay::new(Prim::blob(Vec3::new(x, y, z), Vec3::splat(r), Rot::IDENTITY).unwrap())
    }

    fn eval(clay: &[Clay], blend: f64, p: Vec3) -> f64 {
        let f = Field::new(clay, blend, [1.0; 3]).unwrap();
        f.eval(p, &f.all())
    }

    #[test]
    fn blob_distance_is_exact_for_a_ball_and_zero_on_an_ellipsoid() {
        let b = Prim::blob(Vec3::X, Vec3::splat(2.0), Rot::IDENTITY).unwrap();
        assert!((b.hit(Vec3::new(6.0, 0.0, 0.0)).d - 3.0).abs() < 1e-12);
        assert!((b.hit(Vec3::X).d + 2.0).abs() < 1e-9);
        let turn = Rot::euler_deg(Vec3::new(0.0, 0.0, 90.0));
        let e = Prim::blob(Vec3::ZERO, Vec3::new(3.0, 1.0, 0.5), turn).unwrap();
        for p in [Vec3::new(0.0, 3.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.5)] {
            assert!(e.hit(p).d.abs() < 1e-9, "{p:?}");
        }
        assert!((e.bounds().max.y - 3.0).abs() < 1e-9 && (e.bounds().max.x - 1.0).abs() < 1e-9);
    }

    #[test]
    fn limb_tapers_and_flattens() {
        let l = Prim::limb(
            &[(Vec3::ZERO, 0.4), (Vec3::new(0.0, 0.0, 2.0), 0.2)],
            false,
            Vec3::new(2.0, 1.0, 1.0),
            Rot::IDENTITY,
        )
        .unwrap();
        // Half way the radius is 0.3: twice as wide in x, unchanged in y. The balls along a taper
        // bulge a touch past the nominal radius.
        assert!(l.hit(Vec3::new(0.6, 0.0, 1.0)).d.abs() < 0.005);
        assert!(l.hit(Vec3::new(0.0, 0.3, 1.0)).d.abs() < 0.005);
        let h = l.hit(Vec3::new(0.0, 0.1, 1.5));
        assert!((h.s - 0.75).abs() < 0.01 && (h.size - 0.25).abs() < 0.005);
    }

    #[test]
    fn curved_limb_passes_through_its_points() {
        let pts = [Vec3::ZERO, Vec3::new(1.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 3.0)];
        let ctrl: Vec<_> = pts.iter().map(|&p| (p, 0.1)).collect();
        let l = Prim::limb(&ctrl, true, Vec3::splat(1.0), Rot::IDENTITY).unwrap();
        for p in pts {
            assert!((l.hit(p).d + 0.1).abs() < 1e-9, "{p:?}");
        }
    }

    #[test]
    fn the_side_of_a_curved_limb_has_no_ridges() {
        let ctrl = [(Vec3::ZERO, 0.2), (Vec3::new(0.5, 0.0, 1.0), 0.12), (Vec3::new(0.2, 0.0, 2.0), 0.1)];
        let l = Prim::limb(&ctrl, true, Vec3::splat(1.0), Rot::IDENTITY).unwrap();
        // The slope of the distance along a line beside the limb changes only a little per step.
        let d = |i: i32| l.hit(Vec3::new(0.45, 0.3, 0.2 + 0.01 * f64::from(i))).d;
        for i in 1..160 {
            let bend = d(i + 1) - 2.0 * d(i) + d(i - 1);
            assert!(bend.abs() < 4e-4, "{i}: {bend}");
        }
    }

    #[test]
    fn mirrored_pair_is_exactly_symmetric() {
        let limb = Prim::limb(
            &[(Vec3::new(0.1, 0.0, 1.0), 0.1), (Vec3::new(0.5, -0.2, 0.7), 0.06), (Vec3::new(0.6, 0.1, 0.2), 0.04)],
            true,
            Vec3::new(1.3, 0.7, 1.0),
            Rot::euler_deg(Vec3::new(10.0, 20.0, 30.0)),
        )
        .unwrap();
        let clay = [ball(0.0, 0.0, 1.0, 0.3), Clay::new(limb).paired_x()];
        assert_eq!(clay[0].clone().paired_x().prims.len(), 1, "a centred ball needs no twin");
        for i in 0..200 {
            let t = f64::from(i);
            let p = Vec3::new((t * 0.37).sin() * 0.7, (t * 0.71).cos() * 0.4, (t * 0.13).sin().abs());
            let q = Vec3::new(-p.x, p.y, p.z);
            let (a, b) = (eval(&clay, 0.1, p), eval(&clay, 0.1, q));
            assert!((a - b).abs() < 1e-12, "{a} vs {b}");
        }
    }

    #[test]
    fn carving_removes_and_paint_can_raise() {
        let mut hole = ball(1.0, 0.0, 0.0, 0.5);
        hole.role = Role::Carve;
        hole.blend = Some(0.0);
        let p = Vec3::new(0.9, 0.0, 0.0);
        assert!(eval(&[ball(0.0, 0.0, 0.0, 1.0)], 0.0, p) < 0.0);
        assert!(eval(&[ball(0.0, 0.0, 0.0, 1.0), hole], 0.0, p) > 0.0);

        let mut cloth = ball(0.0, 0.0, 1.0, 0.8);
        cloth.role = Role::Paint;
        cloth.grow = 0.05;
        let clay = [ball(0.0, 0.0, 0.0, 1.0), cloth];
        assert!((eval(&clay, 0.0, Vec3::new(0.0, 0.0, 1.05))).abs() < 1e-9);
        assert!((eval(&clay, 0.0, Vec3::new(0.0, 0.0, -1.0))).abs() < 1e-9);
    }

    #[test]
    fn limb_melts_at_the_root_and_not_along_its_length() {
        let trunk = Clay::new(
            Prim::limb(&[(Vec3::ZERO, 0.2), (Vec3::Z * 2.0, 0.2)], false, Vec3::splat(1.0), Rot::IDENTITY).unwrap(),
        );
        let arm = Clay::new(
            Prim::limb(&[(Vec3::new(0.2, 0.0, 1.8), 0.05), (Vec3::new(0.3, 0.0, 0.8), 0.05)], false, Vec3::splat(1.0), Rot::IDENTITY)
                .unwrap(),
        );
        // Middle of the gap between the hanging arm's lower half and the trunk.
        assert!(eval(&[trunk, arm], 0.1, Vec3::new(0.2175, 0.0, 0.9)) > 0.0);
    }

    #[test]
    fn pruned_pieces_never_change_the_value() {
        let clay: Vec<Clay> = (0..40)
            .map(|i| {
                let t = f64::from(i);
                if i % 3 == 1 {
                    let a = Vec3::new((t * 1.3).sin(), (t * 0.7).cos(), (t * 1.9).sin());
                    let b = a + Vec3::new((t * 2.9).cos(), (t * 1.1).sin(), 0.4) * 0.6;
                    let l = Prim::limb(&[(a, 0.09), (b, 0.03)], false, Vec3::splat(1.0), Rot::IDENTITY);
                    return Clay::new(l.unwrap());
                }
                let mut c = ball((t * 1.7).sin(), (t * 2.3).cos(), (t * 0.9).sin(), 0.08 + 0.05 * (t * 3.1).sin().abs());
                if i % 7 == 6 {
                    c.role = Role::Carve;
                }
                if i % 11 == 9 {
                    c.role = Role::Paint;
                    c.grow = 0.2 * (t * 5.3).sin();
                }
                c
            })
            .collect();
        let f = Field::new(&clay, 0.12, [1.0; 3]).unwrap();
        let all = f.all();
        let mut few = Vec::new();
        let mut dropped = 0;
        for i in 0..4000 {
            let t = f64::from(i);
            let c = Vec3::new((t * 0.31).sin() * 1.2, (t * 0.47).cos() * 1.2, (t * 0.83).sin() * 1.2);
            f.survey(c, 0.05, &all, 0.3, 0.01, &mut few);
            dropped += all.len() - few.len();
            let p = c + Vec3::new(0.03, -0.02, 0.02);
            assert_eq!(f.eval(p, &all), f.eval(p, &few));
        }
        assert!(dropped > 0);
    }

    #[test]
    fn paint_colours_only_its_tag() {
        let mut body = ball(0.0, 0.0, 0.0, 1.0);
        body.tag = Some("body".into());
        let mut hand = ball(1.2, 0.0, 0.0, 0.4);
        hand.tag = Some("hand".into());
        let mut dye = ball(0.8, 0.0, 0.0, 1.0);
        dye.role = Role::Paint;
        dye.color = Some([1.0, 0.0, 0.0]);
        dye.only = vec!["body".into()];
        let f = Field::new(&[body, hand, dye], 0.0, [0.5; 3]).unwrap();
        let on_body = f.finish(Vec3::new(0.5, 0.86, 0.0), 0.0, &f.all());
        let on_hand = f.finish(Vec3::new(1.6, 0.0, 0.0), 0.0, &f.all());
        assert_eq!(on_body.color, [1.0, 0.0, 0.0]);
        assert_eq!(on_hand.color, [0.5; 3]);
        assert_eq!(f.tags()[on_hand.tag as usize], "hand");
    }

    #[test]
    fn what_shows_through_an_opening_keeps_its_own_colour() {
        // An eyeball behind a carved lid.
        let mut opening = ball(0.0, -1.1, 0.0, 0.5);
        opening.role = Role::Carve;
        let mut eye = ball(0.0, 0.0, 0.0, 1.0);
        eye.color = Some([1.0; 3]);
        let f = Field::new(&[ball(0.0, 0.0, 0.0, 1.1), opening, eye], 0.0, [0.5; 3]).unwrap();
        assert_eq!(f.finish(Vec3::new(0.0, -1.0, 0.0), 0.0, &f.all()).color, [1.0; 3]);
        assert_eq!(f.finish(Vec3::new(0.0, 1.1, 0.0), 0.0, &f.all()).color, [0.5; 3]);
    }

    #[test]
    fn bad_measures_are_refused() {
        assert!(Prim::blob(Vec3::ZERO, Vec3::new(1.0, 0.0, 1.0), Rot::IDENTITY).is_err());
        assert!(Prim::blob(Vec3::new(f64::NAN, 0.0, 0.0), Vec3::splat(1.0), Rot::IDENTITY).is_err());
        assert!(Prim::limb(&[(Vec3::ZERO, 1.0)], true, Vec3::splat(1.0), Rot::IDENTITY).is_err());
        assert!(Prim::limb(&[(Vec3::ZERO, 1.0), (Vec3::ZERO, 1.0)], true, Vec3::splat(1.0), Rot::IDENTITY).is_err());
        let mut cut = ball(0.0, 0.0, 0.0, 1.0);
        cut.role = Role::Carve;
        assert!(Field::new(&[cut], 0.1, [1.0; 3]).is_err());
        assert!(Field::new(&[], 0.1, [1.0; 3]).is_err());
    }
}
