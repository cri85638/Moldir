//! Cloth that hangs, folds and gives way. Every garment is a net of points tied by threads: along its
//! edges, across its quads, and softly over each fold. In many small steps each point falls, is pulled
//! back by its threads (XPBD, one round to a step), and is kept out of what lies under it: the skin
//! as it stands in the pose, and the garments worn below. It stays within reach of where the bones
//! alone would carry it, so nothing slips off, and what is sewn on goes with the cloth it is sewn to.
//!
//! The method is that of Macklin and Müller, "XPBD" (2016) and "Small steps in physics simulation"
//! (2019); limits of reach are what games call motion constraints. The code is our own.

use crate::cache::{both, each};
use crate::light::by_rows;
use crate::mesh::{Mesh, Skin};
use crate::model::Model;
use crate::pose::{Pose, M3};
pub use crate::weft::Feel;
use crate::cage::{self, Hold};
use crate::weft::Weft;

pub mod live;
use sculta_core::math::Vec3;
use std::collections::HashMap;
use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct F(pub [f32; 3]);

impl Add for F { type Output = F; #[inline] fn add(self, o: F) -> F { F([self.0[0] + o.0[0], self.0[1] + o.0[1], self.0[2] + o.0[2]]) } }
impl Sub for F { type Output = F; #[inline] fn sub(self, o: F) -> F { F([self.0[0] - o.0[0], self.0[1] - o.0[1], self.0[2] - o.0[2]]) } }
impl Mul<f32> for F { type Output = F; #[inline] fn mul(self, k: f32) -> F { F([self.0[0] * k, self.0[1] * k, self.0[2] * k]) } }
impl AddAssign for F { #[inline] fn add_assign(&mut self, o: F) { *self = *self + o } }
impl SubAssign for F { #[inline] fn sub_assign(&mut self, o: F) { *self = *self - o } }

impl F {
    #[inline] pub fn dot(self, o: F) -> f32 { self.0[0] * o.0[0] + self.0[1] * o.0[1] + self.0[2] * o.0[2] }
    #[inline] pub fn cross(self, o: F) -> F { let (a, b) = (self.0, o.0); F([a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]) }
    #[inline] pub fn len(self) -> f32 { self.dot(self).sqrt() }
    #[inline] pub fn unit(self) -> F { let l = self.len(); if l > 1e-12 { self * (1.0 / l) } else { F([0.0; 3]) } }
    #[inline] pub fn to(self, o: F, t: f32) -> F { self + (o - self) * t }
    pub fn of(v: Vec3) -> F { F([v.x as f32, v.y as f32, v.z as f32]) }
    pub fn v(self) -> Vec3 { Vec3::new(f64::from(self.0[0]), f64::from(self.0[1]), f64::from(self.0[2])) }
}

/// The whole number below. Plain processors have no order for it, and this is asked millions of times.
#[inline]
pub fn floor(x: f32) -> i32 {
    let i = x as i32;
    i - i32::from(x < i as f32)
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What the wind and the floor do.
#[derive(Debug, Clone, Copy)]
pub struct World {
    pub wind: F,
    /// Height of the floor, in the measure of the bones.
    pub floor: f32,
}

/// Heights and widths of a figure at rest, by its joints.
#[derive(Debug, Clone, Copy)]
struct Marks {
    k: f32,
    hip: f32,
    thigh: f32,
    knee: f32,
    foot: f32,
    neck: f32,
    shoulder: f32,
    wrist: f32,
    /// How high the arms are, and how far back.
    arm: f32,
    back: f32,
}

impl Marks {
    fn new(m: &Model) -> Option<Self> {
        let at = |n: &str| m.bones.iter().find(|b| b.name == n).map(|b| F::of(b.at).0);
        let (hips, thigh, knee, foot, neck, arm, hand) = (at("hips")?, at("leftUpperLeg")?, at("leftLowerLeg")?, at("leftFoot")?, at("neck")?, at("leftUpperArm")?, at("leftHand")?);
        Some(Self { k: (thigh[1] - foot[1]) / 0.82, hip: hips[1], thigh: thigh[1], knee: knee[1], foot: foot[1], neck: neck[1], shoulder: arm[0], wrist: hand[0], arm: arm[1], back: arm[2] })
    }
}

/// Pieces that hang and fold by themselves, from the inside out.
const FREE: [&str; 17] = ["trousers", "skirt", "top", "flounce", "vest", "jacket", "coat", "coat_skirt", "apron", "cape", "tie", "scarf", "scarf_end", "belt_end", "ribbon", "sash_bow", "sleeves"];
/// Pieces that go with the bones alone and keep others out.
const STILL: [&str; 12] = ["life_vest", "swimsuit", "swim_top", "swim_bottom", "shirt", "socks", "undershorts", "shoes", "feet", "soles", "shoe_tops", "dickey"];
/// Pieces that are sewn to another one.
const SEWN: [&str; 23] = ["apron_bib", "hood", "lapel", "collar", "flaps", "flap", "flap_tab", "flap_strap", "buttons", "pocket", "cuffs", "border", "belt", "belt_knot", "belt_stud", "buckle", "clasp", "cape_yoke", "cords", "cord", "ruffles", "bow", "sash"];

/// Whether a piece of this name falls by itself.
pub fn falls(name: &str) -> bool {
    FREE.contains(&name)
}

/// How far a place of a piece may leave where the bones carry it, in metres.
fn reach(name: &str, p: F, a: &Marks) -> f32 {
    let [x, y, z] = p.0;
    let (x, k) = (x.abs(), a.k);
    let arm = ease(a.shoulder + 0.02 * k, a.shoulder + 0.14 * k, x);
    let trunk = |hem: f32| 0.004 + 0.012 * ease(a.neck - 0.12 * k, a.neck - 0.24 * k, y) + 0.018 * ease(a.hip + 0.24 * k, a.hip + 0.10 * k, y) + hem * ease(a.hip + 0.10 * k, a.hip - 0.06 * k, y);
    let upper = |hem: f32| (if x > a.shoulder + 0.015 * k && y > a.arm - 0.30 * k { (0.004 + 0.026 * arm) * ease(a.wrist - 0.012 * k, a.wrist - 0.060 * k, x) } else { trunk(hem) }) * ease(a.neck - 0.03 * k, a.neck - 0.10 * k, y);
    // Cloth is gathered under the arm: there it goes with the bones.
    let pit = ease(0.025 * k, 0.095 * k, ((x - a.shoulder + 0.01 * k).powi(2) + (y - a.arm + 0.055 * k).powi(2)).sqrt());
    k * match name {
        "top" | "coat" | "jacket" | "vest" if pit < 1.0 => 0.002 + (upper(0.066) - 0.002).max(0.0) * pit,
        "trousers" => 0.014 * ease(a.hip - 0.05 * k, a.hip - 0.17 * k, y) + 0.022 * ease(a.hip - 0.16 * k, a.knee + 0.06 * k, y) + 0.030 * ease(a.knee - 0.02 * k, a.foot + 0.02 * k, y) + 0.020 * (-((y - a.knee) / (0.090 * k)).powi(2)).exp(),
        "skirt" => 0.26 * ease(a.hip + 0.05 * k, a.hip - 0.30 * k, y),
        "top" | "coat" => upper(0.062),
        "jacket" | "vest" => upper(0.070),
        "coat_skirt" => 0.26 * ease(a.hip + 0.06 * k, a.hip - 0.34 * k, y),
        // Bags hang from the arm, down and back as it is held out.
        "sleeves" => 0.30 * ease(0.030 * k, 0.110 * k, 0.42 * (a.arm - y) + 0.91 * (a.back - z)),
        "apron" => 0.16 * ease(a.hip + 0.05 * k, a.hip - 0.25 * k, y),
        "cape" => 0.45 * ease(a.neck - 0.10 * k, a.hip + 0.05 * k, y),
        "tie" => 0.050 * ease(a.neck - 0.06 * k, a.neck - 0.26 * k, y),
        "scarf" | "scarf_end" => 0.050 * ease(a.neck - 0.06 * k, a.neck - 0.24 * k, y),
        "belt_end" | "ribbon" | "sash_bow" => 0.030,
        _ => 0.0,
    }
}

/// How far the hem of what hangs round the hips may rise, whatever blows or pushes: by a share of what
/// its cut covers beyond the shorts worn under it, or beyond the crotch, and never so far as to show them.
fn rise(name: &str, g: &Mesh, m: &Model, a: &Marks) -> f32 {
    if !matches!(name, "skirt" | "coat_skirt" | "apron") {
        return f32::MAX;
    }
    let low = |g: &Mesh| g.pos.iter().map(|p| p.y as f32).fold(f32::MAX, f32::min);
    let under = m.parts.iter().find(|p| p.name == "undershorts").map_or(a.thigh - 0.05 * a.k, |p| low(&p.mesh));
    0.002 + 0.30 * (under - low(g)).max(0.0)
}

/// Things that keep cloth out: the skin and what is worn under it, as faces with an outside.
#[derive(Default)]
struct Wall {
    rest: Vec<F>,
    skin: Vec<Skin>,
    tris: Vec<[u32; 3]>,
    /// Which limb a face belongs to: 0 trunk and head, 1 and 2 the arms, 3 and 4 the legs, 9 cloth.
    limb: Vec<u8>,
    now: Vec<F>,
    was: Vec<F>,
    nrm: Vec<F>,
}

/// A place next to a wall: the face and which kind it is.
#[derive(Clone, Copy)]
struct Hit(u32);

const NONE: u32 = u32::MAX;

/// The place of a triangle nearest to a point, as shares of its corners.
#[inline]
fn nearest(p: F, a: F, b: F, c: F) -> [f32; 3] {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 { return [1.0, 0.0, 0.0] }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 { return [0.0, 1.0, 0.0] }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { let v = d1 / (d1 - d3).max(1e-20); return [1.0 - v, v, 0.0] }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 { return [0.0, 0.0, 1.0] }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { let w = d2 / (d2 - d6).max(1e-20); return [1.0 - w, 0.0, w] }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 { let w = (d4 - d3) / ((d4 - d3) + (d5 - d6)).max(1e-20); return [0.0, 1.0 - w, w] }
    let s = 1.0 / (va + vb + vc).max(1e-30);
    let (v, w) = (vb * s, vc * s);
    [1.0 - v - w, v, w]
}

/// Faces sorted into boxes of space, to find those near a place.
struct Boxes {
    step: f32,
    mask: usize,
    from: Vec<u32>,
    ids: Vec<u32>,
    /// Middle and size of every face.
    round: Vec<(F, f32)>,
}

impl Boxes {
    fn new(pos: &[F], tris: &[[u32; 3]], step: f32) -> Self {
        let mask = (2 * tris.len()).next_power_of_two().max(1024) - 1;
        let mut from = vec![0_u32; mask + 2];
        let round: Vec<(F, f32)> = tris
            .iter()
            .map(|t| {
                let p = t.map(|i| pos[i as usize]);
                let mid = (p[0] + p[1] + p[2]) * (1.0 / 3.0);
                (mid, p.iter().map(|q| (*q - mid).len()).fold(0.0, f32::max))
            })
            .collect();
        // Which box each face lies in, one after the other: they are gone through twice.
        let mut all: Vec<(u32, u32)> = Vec::with_capacity(2 * tris.len());
        for (i, t) in tris.iter().enumerate() {
            let p = t.map(|i| pos[i as usize].0);
            let a = [0, 1, 2].map(|k| floor(p[0][k].min(p[1][k]).min(p[2][k]) / step));
            let b = [0, 1, 2].map(|k| floor(p[0][k].max(p[1][k]).max(p[2][k]) / step));
            for x in a[0]..=b[0] { for y in a[1]..=b[1] { for z in a[2]..=b[2] { all.push(((Self::key(x, y, z) & mask) as u32, i as u32)) } } }
        }
        for (k, _) in &all { from[*k as usize + 1] += 1 }
        for k in 0..=mask { from[k + 1] += from[k] }
        let mut ids = vec![0_u32; all.len()];
        let mut fill = from.clone();
        for (k, i) in all { let f = &mut fill[k as usize]; ids[*f as usize] = i; *f += 1 }
        Self { step, mask, from, ids, round }
    }

    #[inline]
    fn key(x: i32, y: i32, z: i32) -> usize {
        ((x.wrapping_mul(92_837_111)) ^ (y.wrapping_mul(689_287_499)) ^ (z.wrapping_mul(283_923_481))) as u32 as usize
    }

    /// Calls `f` for each face whose surroundings of `r` hold the place; some more than once.
    #[inline]
    fn near(&self, p: F, r: f32, mut f: impl FnMut(u32)) {
        self.around(p, r, |i, d2, wide| if d2 < (wide + r) * (wide + r) { f(i) });
    }

    /// Calls `f` for the faces in the boxes within `r` of a place, with how far off the middle of each
    /// is, squared, and how wide it is.
    #[inline]
    fn around(&self, p: F, r: f32, mut f: impl FnMut(u32, f32, f32)) {
        let lo = p.0.map(|c| floor((c - r) / self.step));
        let hi = p.0.map(|c| floor((c + r) / self.step));
        for x in lo[0]..=hi[0] { for y in lo[1]..=hi[1] { for z in lo[2]..=hi[2] {
            let k = Self::key(x, y, z) & self.mask;
            for i in &self.ids[self.from[k] as usize..self.from[k + 1] as usize] {
                let (mid, wide) = self.round[*i as usize];
                let d = p - mid;
                f(*i, d.dot(d), wide);
            }
        } } }
    }
}

impl Wall {
    fn add(&mut self, g: &Mesh, limb: impl Fn([u32; 3]) -> Option<u8>) {
        let base = self.rest.len() as u32;
        self.rest.extend(g.pos.iter().map(|p| F::of(*p)));
        self.skin.extend(&g.skin);
        for t in g.triangles() {
            if let Some(l) = limb(t) {
                self.tris.push(t.map(|i| i + base));
                self.limb.push(l);
            }
        }
    }

    /// Smooth ways out at every point, joined where points lie in one place.
    fn face(&mut self, same: &[u32]) {
        self.nrm.clear();
        self.nrm.resize(self.now.len(), F::default());
        for t in &self.tris {
            let p = t.map(|i| self.now[i as usize]);
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            for i in t { self.nrm[same[*i as usize] as usize] += n }
        }
        for i in 0..self.nrm.len() {
            let s = same[i] as usize;
            if s == i { self.nrm[i] = self.nrm[i].unit() }
        }
        for i in 0..self.nrm.len() { self.nrm[i] = self.nrm[same[i] as usize] }
    }
}

/// Points that lie in one place, by the first of them; `apart` keeps some asunder.
fn joined(pos: &[F], apart: impl Fn(usize) -> i32) -> Vec<u32> {
    let mut first: HashMap<[i32; 4], u32> = HashMap::with_capacity(pos.len());
    pos.iter().enumerate().map(|(i, p)| { let q = p.0.map(|c| (c * 2e4).round() as i32); *first.entry([q[0], q[1], q[2], apart(i)]).or_insert(i as u32) }).collect()
}

/// The place a mesh takes when bones turn.
fn carried(rest: &[F], skin: &[Skin], bones: &[[f32; 12]], out: &mut Vec<F>) {
    out.clear();
    out.extend(rest.iter().zip(skin).map(|(p, s)| {
        let [x, y, z] = p.0;
        let mut q = F::default();
        for (b, w) in s {
            if *w > 0.0 {
                let m = &bones[*b as usize];
                q += F([m[0] * x + m[1] * y + m[2] * z + m[3], m[4] * x + m[5] * y + m[6] * z + m[7], m[8] * x + m[9] * y + m[10] * z + m[11]]) * *w;
            }
        }
        q
    }));
}

/// Where the limbs are at rest.
#[derive(Clone, Copy)]
struct Limbs<'a> {
    /// Which one every bone belongs to.
    names: &'a [u8],
    /// Below this height two legs are two.
    crotch: f32,
    /// How far out arms begin, and how high they are.
    arm: (f32, f32),
}

/// One garment that moves.
struct Sheet {
    name: &'static str,
    /// Its number among the parts of the model.
    part: usize,
    /// For every point of its mesh the point of the net.
    of: Vec<u32>,
    mesh: Mesh,
    /// For each face of its mesh whether it looks away from the body.
    shell: Vec<bool>,
    rest: Vec<F>,
    skin: Vec<Skin>,
    /// The faces that look away from the body.
    outer: Vec<[u32; 3]>,
    /// Points of the lining, with the outer face that each goes with and the place on it.
    lining: Vec<(u32, u32, [f32; 3])>,
    room: Vec<f32>,
    /// How far it may rise over where the bones carry it, and the middle that it hangs round: a skirt does
    /// not blow in between the legs.
    rise: f32,
    mid: Option<[f32; 2]>,
    /// How far what hangs from the shoulders sinks, and how far out that goes: beyond it are sleeves.
    drop: [f32; 2],
    /// The two points beside each point of an edge, along that edge.
    rim: Vec<(u32, u32, u32)>,
    limb: Vec<u8>,
    /// How near it may come to skin of its own limb, to other skin, and to cloth.
    gap: Vec<[f32; 3]>,
    /// Which points are neighbours, and how far apart they lie at rest.
    threads: Vec<(u32, u32, f32)>,
    weft: Weft,
    /// Where a light net has laid it. Then only its small folds are its own.
    laid: Vec<F>,
    /// Whether it looked round in the last frame for what it may run into.
    look: bool,
    /// How tightly each point is held: 0 as it was cut, 1 as tight as anybody would wear it, below it slack.
    tight: Vec<f32>,
    /// Whether it is laid in pleats, and how far those stand out of a light net.
    pleats: bool,
    swell: f32,
    feel: Feel,
    /// Points that may touch each other: how near they are at rest, and how thick the cloth is.
    thick: f32,
    x: Vec<F>,
    v: Vec<F>,
    s: Vec<F>,
    was: Vec<F>,
    /// Which garment moves over it: that one asks it, not the other way.
    hits: Vec<[Hit; 3]>,
    pairs: Vec<(u32, u32)>,
}

/// Something sewn to garments: each point goes and turns with the cloth under it.
struct Rider {
    part: usize,
    frill: bool,
    /// How far each point stands off the cloth it is sewn to.
    high: Vec<f32>,
    /// The first point in the same place, and which of those are neighbours.
    same: Vec<u32>,
    near: Vec<(u32, u32)>,
    rest: Vec<F>,
    skin: Vec<Skin>,
    /// The garment and the face under each point, the place on it, and how much of its way it takes.
    on: Vec<(usize, u32, [f32; 3], f32)>,
}

pub struct Sim {
    wall: Wall,
    same: Vec<u32>,
    sheets: Vec<Sheet>,
    riders: Vec<Rider>,
    /// Which limb every bone belongs to, how high two legs are two, and where arms begin.
    legs: (Vec<u8>, f32, (f32, f32)),
    pub world: World,
    /// Small steps to a frame.
    pub steps: usize,
    pub calm: f32,
    /// Leaves what hangs as it is.
    hung: bool,
    bones: Vec<[f32; 12]>,
    /// The body sorted into boxes, and with which bones it was: most of the time it stands still.
    own: Option<(Vec<[f32; 12]>, Boxes)>,
}

/// What to make of the pieces of a model.
pub struct Plan<'a> {
    /// The whole skin at rest, also where clothes hide it: only to keep cloth out of it.
    pub skin: &'a Mesh,
    pub feel: &'a dyn Fn(&str) -> Feel,
}

fn limb_of(names: &[u8], s: &Skin) -> u8 {
    let mut sum = [0.0_f32; 5];
    for (b, w) in s { sum[usize::from(names[*b as usize])] += w }
    (0..5).max_by(|a, b| sum[*a].total_cmp(&sum[*b])).unwrap_or(0) as u8
}

impl Sim {
    pub fn new(m: &Model, plan: &Plan) -> Option<Self> {
        let marks = Marks::new(m)?;
        // Which limb every bone belongs to.
        let names: Vec<u8> = m
            .bones
            .iter()
            .map(|b| {
                let (left, n) = (b.name.starts_with("left"), &b.name);
                if ["UpperArm", "LowerArm", "Hand", "Thumb", "Index", "Middle", "Ring", "Little"].iter().any(|k| n.contains(k)) && !n.contains("Toe") { if left { 1 } else { 2 } } else if ["UpperLeg", "LowerLeg", "Foot", "Toe"].iter().any(|k| n.contains(k)) { if left { 3 } else { 4 } } else { 0 }
            })
            .collect();
        let mut wall = Wall::default();
        let whole = |g: &Mesh, t: [u32; 3]| { let mut s = [0_u8; 5]; for i in t { s[usize::from(limb_of(&names, &g.skin[i as usize]))] += 1 } (0..5).max_by_key(|k| s[*k]).unwrap_or(0) as u8 };
        wall.add(plan.skin, |t| Some(whole(plan.skin, t)));
        for p in m.parts.iter().filter(|p| p.name == "neck") { wall.add(&p.mesh, |_| Some(0)) }
        wall.now = wall.rest.clone();
        // Of clothes only the faces that look away from the skin keep others out.
        let bare = Boxes::new(&wall.rest, &wall.tris, 0.05);
        let skin_tris = wall.tris.clone();
        let skin_pos = wall.rest.clone();
        let outward = |a: F, b: F, c: F| {
            let mid = (a + b + c) * (1.0 / 3.0);
            let n = (b - a).cross(c - a);
            let (mut best, mut way) = (0.09_f32, F::default());
            bare.near(mid, 0.09, |t| {
                let q = skin_tris[t as usize].map(|i| skin_pos[i as usize]);
                let k = nearest(mid, q[0], q[1], q[2]);
                let at = q[0] * k[0] + q[1] * k[1] + q[2] * k[2];
                let d = (mid - at).len();
                if d < best { let out = (q[1] - q[0]).cross(q[2] - q[0]).unit(); (best, way) = (d, if (mid - at).dot(out) < 0.0 { out } else { (mid - at).unit() * 0.6 + out * 0.4 }) }
            });
            if way == F::default() { way = F([mid.0[0], 0.0, mid.0[2]]) }
            // How much it looks away from the skin, 1 straight out.
            n.unit().dot(way.unit())
        };
        // Of what is worn under a coat only a strip in its opening is left, which has nothing to hang from.
        let coat = m.parts.iter().any(|p| p.name == "coat");
        let strip = |n: &str| coat && matches!(n, "top" | "jacket" | "vest" | "tie");
        for p in m.parts.iter().filter(|p| STILL.contains(&p.name) || strip(p.name)) {
            let g = &p.mesh;
            wall.add(g, |t| { let q = t.map(|i| F::of(g.pos[i as usize])); (outward(q[0], q[1], q[2]) > 0.0).then_some(9) });
        }
        wall.now = wall.rest.clone();
        wall.was = wall.rest.clone();
        let same = joined(&wall.rest, |_| 0);
        wall.face(&same);

        let mut order: Vec<(usize, usize)> = m.parts.iter().enumerate().filter(|(_, p)| !strip(p.name)).filter_map(|(i, p)| Some((FREE.iter().position(|n| *n == p.name)?, i))).collect();
        order.sort_unstable();
        let mut sheets: Vec<Sheet> = Vec::new();
        for (_, part) in order {
            let p = &m.parts[part];
            if p.mesh.skin.len() != p.mesh.pos.len() || p.mesh.pos.is_empty() { continue }
            let drop = [match p.name { "vest" | "jacket" => 0.006, "top" | "coat" => 0.011, _ => f32::MAX } * marks.k, marks.shoulder + 0.015 * marks.k];
            let mut one = Sheet { rise: rise(p.name, &p.mesh, m, &marks), drop, ..Sheet::new(p.name, part, p.mesh.clone(), &marks, &names, (plan.feel)(p.name), &outward) };
            if let Some(half) = m.parts.iter().find(|h| p.name == "coat" && h.name == "coat_skirt") {
                // Its lower half is sewn on at the waist.
                let low = half.mesh.pos.iter().map(|p| p.y as f32).fold(f32::MIN, f32::max);
                for i in 0..one.rest.len() { one.room[i] *= ease(low + 0.010 * marks.k, low + 0.10 * marks.k, one.rest[i].0[1]) }
            }
            if p.name == "flounce" {
                // It is held along its upper edge, wherever that is.
                let bin = |p: &F| ((p.0[0].atan2(p.0[2]) / std::f32::consts::TAU + 0.5) * 48.0) as usize % 48;
                let mut high = [f32::MIN; 48];
                for q in &one.rest { let h = &mut high[bin(q)]; *h = h.max(q.0[1]) }
                for i in 0..one.rest.len() { one.room[i] = 0.055 * marks.k * ease(0.004 * marks.k, 0.050 * marks.k, high[bin(&one.rest[i])] - one.rest[i].0[1]) }
            }
            // Under a coat a skirt has little air.
            if coat && p.name == "skirt" { one.room.iter_mut().for_each(|r| *r *= 0.30) }
            if p.name == "coat_skirt" {
                let high = one.rest.iter().map(|p| p.0[1]).fold(f32::MIN, f32::max);
                for i in 0..one.rest.len() { one.room[i] *= ease(high - 0.012 * marks.k, high - 0.16 * marks.k, one.rest[i].0[1]) }
            }
            sheets.push(one);
        }
        // How things lie at rest is how near they may come: nothing is pushed out of its cut.
        for k in 0..sheets.len() {
            let (under, rest) = sheets.split_at_mut(k);
            let c = &mut rest[0];
            c.settle(&wall, under);
        }
        // What another garment covers stays where it is.
        for k in 0..sheets.len() {
            let (low, high) = sheets.split_at_mut(k);
            // Either may be the one that is tucked into the other.
            for l in low { l.covered(&high[0]); high[0].covered(l) }
        }
        sheets.iter_mut().for_each(Sheet::ease_room);
        if sheets.is_empty() { return None }
        let riders = Self::ride(m, &sheets);
        let legs = (names, marks.thigh - 0.05 * marks.k, (marks.shoulder + 0.02 * marks.k, marks.arm));
        Some(Self { wall, same, sheets, riders, legs, world: World { wind: F::default(), floor: 0.0 }, steps: 5, calm: 1.0, hung: false, bones: Vec::new(), own: None })
    }

    fn ride(m: &Model, sheets: &[Sheet]) -> Vec<Rider> {
        let boxes: Vec<Boxes> = sheets.iter().map(|c| Boxes::new(&c.rest, &c.outer, 0.045)).collect();
        m.parts.iter().enumerate().filter(|(_, p)| SEWN.contains(&p.name)).filter_map(|(part, p)| Rider::new(part, p.name, &p.mesh, sheets, &boxes)).collect()
    }

    /// The same clothes lying the same way, with nets that have no thread longer than `edge` metres.
    pub fn finer(self, m: &Model, edge: f64) -> Self {
        let bones = self.bones.clone();
        let legs = Limbs { names: &self.legs.0, crotch: self.legs.1, arm: self.legs.2 };
        let sheets: Vec<Sheet> = self
            .sheets
            .iter()
            .map(|c| {
                let mut f = c.finer(edge, legs);
                carried(&f.rest, &f.skin, &bones, &mut f.s);
                f.was.clone_from(&f.s);
                if !f.hangs() { for (x, s) in f.x.iter_mut().zip(&f.s) { *x += *s } }
                f
            })
            .collect();
        let riders = Self::ride(m, &sheets);
        let mut wall = self.wall;
        wall.was.clone_from(&wall.now);
        Self { wall, sheets, riders, ..self }
    }

    /// The same clothes as light nets, with points about `edge` metres apart, and how the garments hang on
    /// them. They take only a moment, and the big folds are theirs.
    pub fn lighter(&self, edge: f32) -> (Self, Vec<Hold>) {
        let legs = Limbs { names: &self.legs.0, crotch: self.legs.1, arm: self.legs.2 };
        let (sheets, holds) = self.sheets.iter().map(|c| c.lighter(edge, legs)).unzip();
        let wall = Wall { rest: self.wall.rest.clone(), skin: self.wall.skin.clone(), tris: self.wall.tris.clone(), limb: self.wall.limb.clone(), now: self.wall.now.clone(), was: self.wall.was.clone(), nrm: self.wall.nrm.clone() };
        (Self { wall, same: self.same.clone(), sheets, riders: Vec::new(), legs: self.legs.clone(), world: World { ..self.world }, steps: 7, calm: 1.0, hung: false, bones: Vec::new(), own: None }, holds)
    }

    /// What is cut wider than it hangs stands like a bell for as long as it is perfectly round. So it
    /// starts gathered: straight down from the hips, with what is left over laid in waves.
    fn gather(&mut self) {
        for k in 0..self.sheets.len() {
            let (under, rest) = self.sheets.split_at_mut(k);
            if matches!(rest[0].name, "coat_skirt" | "cape") { rest[0].gather(under) }
        }
    }

    /// Lays the garments as their light nets lie, with the bones where they are.
    pub fn follow(&mut self, light: &Self, holds: &[Hold], bones: &[[f32; 12]]) {
        self.start(bones);
        for ((c, l), h) in self.sheets.iter_mut().zip(&light.sheets).zip(holds) {
            c.tight = h.shares(&l.pulled().0);
            c.held_by(l, h);
        }
        self.wall.face(&self.same);
    }

    /// One frame of `dt` seconds later, with the bones where they are at its end: for each three rows
    /// that take a place at rest to where it is now.
    pub fn step(&mut self, bones: &[[f32; 12]], dt: f32) {
        self.bones = bones.to_vec();
        let own = self.own.take().filter(|o| o.0 == bones);
        let still = own.is_some();
        let own = if let Some((_, own)) = own { self.wall.was.clone_from(&self.wall.now); own } else {
            std::mem::swap(&mut self.wall.was, &mut self.wall.now);
            carried(&self.wall.rest, &self.wall.skin, bones, &mut self.wall.now);
            self.wall.face(&self.same);
            Boxes::new(&self.wall.now, &self.wall.tris, 0.032)
        };
        for k in 0..self.sheets.len() {
            let (under, rest) = self.sheets.split_at_mut(k);
            if self.hung && rest[0].hangs() { continue }
            let press = rest[0].step(&self.wall, &own, under, (!still).then_some(bones), dt, self.steps, self.calm, &self.world);
            // What lies on it presses it down, more the heavier it is.
            for (u, press) in under.iter_mut().zip(press) {
                let share = rest[0].feel.weight / (rest[0].feel.weight + u.feel.weight) / self.steps as f32;
                for (t, k, p) in press {
                    for (i, k) in u.outer[t as usize].into_iter().zip(k) {
                        let i = i as usize;
                        if u.room[i] > 0.0015 { u.x[i] -= p * (k * share) }
                    }
                }
            }
        }
        self.own = Some((bones.to_vec(), own));
    }

    /// Puts everything where the bones carry it, at rest.
    pub fn start(&mut self, bones: &[[f32; 12]]) {
        self.bones = bones.to_vec();
        self.own = None;
        carried(&self.wall.rest, &self.wall.skin, bones, &mut self.wall.now);
        self.wall.was.clone_from(&self.wall.now);
        for c in &mut self.sheets {
            carried(&c.rest, &c.skin, bones, &mut c.s);
            c.was.clone_from(&c.s);
            c.x.clone_from(&c.s);
            c.v.iter_mut().for_each(|v| *v = F::default());
            // Nothing folds that is perfectly even: a hair's breadth here and there decides where.
            let out = ways(&c.x, &c.outer);
            for i in 0..c.x.len() {
                if c.room[i] > 0.004 { let p = c.rest[i].0; let n = crate::paint::hash((p[0] * 71.0) as i64 * 7919 + (p[1] * 53.0) as i64 * 104_729 + (p[2] * 61.0) as i64 * 31) as f32; c.x[i] += out[i] * (0.0012 * n) }
            }
        }
    }

    /// The last look at it: unrest is ironed out, and what then lies in something is taken out again.
    pub fn finish(&mut self, rounds: usize) {
        let own = Boxes::new(&self.wall.now, &self.wall.tris, 0.032);
        for k in 0..self.sheets.len() {
            let (under, rest) = self.sheets.split_at_mut(k);
            let c = &mut rest[0];
            if c.name == "sleeves" { continue }
            c.iron(rounds);
            c.meet(&self.wall, &own);
            let below = c.over(under);
            let out = ways(&c.x, &c.outer);
            for _ in 0..2 {
                for i in 0..c.x.len() {
                    if c.room[i] > 0.0015 { c.x[i] = c.clear(i, c.x[i], c.x[i], [1.0, 1.0], &self.wall, &below, out[i], self.world.floor) }
                }
            }
            drop(below);
            c.spread();
            // A point of the cloth is outside of all of it; now no point of it may look through the cloth.
            for u in under.iter_mut().filter(|u| !u.pleats) { let nrm = ways(&u.x, &u.outer); rest[0].tuck(&u.rest, &mut u.x, &nrm) }
            // The other way round for a shirt that is tucked into a skirt or trousers.
            let within = rest[0].name == "top";
            for u in under.iter().filter(|u| within && matches!(u.name, "skirt" | "trousers") && !u.pleats) { let c = &mut rest[0]; let nrm = ways(&c.x, &c.outer); u.tuck(&c.rest, &mut c.x, &nrm) }
        }
    }

    /// Looks once more at what lies nearest to each point of what hangs, where it has come to by now.
    fn look_again(&mut self) {
        let Some((_, own)) = &self.own else { return };
        for c in self.sheets.iter_mut().filter(|c| c.hangs() && c.name != "sleeves") { c.meet(&self.wall, own) }
    }

    /// Lays the garments as their light nets lie, from one moment to the next.
    fn trail(&mut self, light: &Self, holds: &[Hold], bones: &[[f32; 12]]) {
        self.bones = bones.to_vec();
        self.own = None;
        for ((c, l), h) in self.sheets.iter_mut().zip(&light.sheets).zip(holds) {
            carried(&c.rest, &c.skin, bones, &mut c.s);
            c.x.clone_from(&c.s);
            c.held_by(l, h);
            if c.hangs() && c.name != "sleeves" { c.beside(l, h, &light.wall) }
        }
    }

    /// Where all corners of the pieces are now, the garments first and then what is sewn on them, with the
    /// number of each part. With `well` no lining looks out through a sharp fold, which takes a while to see to.
    fn placed(&self, well: bool) -> Vec<(usize, Vec<F>)> {
        let mut out: Vec<(usize, Vec<F>)> = Vec::new();
        for c in &self.sheets {
            let mut x = c.whole();
            if well { c.line(&mut x) }
            out.push((c.part, c.of.iter().map(|i| x[*i as usize]).collect()));
        }
        let turns: Vec<[Vec<F>; 2]> = self.sheets.iter().map(Sheet::sides).collect();
        for r in &self.riders {
            let mut s = Vec::new();
            carried(&r.rest, &r.skin, &self.bones, &mut s);
            let mut go: Vec<F> = s.iter().zip(&r.on).map(|(s, (h, t, k, much))| if *t == NONE { F::default() } else { (self.sheets[*h].bear(&turns[*h], *t, *k, *s) - *s) * *much }).collect();
            r.even(&mut go);
            for (((s, d), (h, t, k, much)), high) in s.iter_mut().zip(&go).zip(&r.on).zip(&r.high) {
                *s += *d;
                // Stiffer than the cloth, but on it, not in it.
                if *much > 0.9 && *high > 0.0 {
                    let (c, t) = (&self.sheets[*h], self.sheets[*h].outer[*t as usize].map(|i| i as usize));
                    let at = |x: &[F]| x[t[0]] * k[0] + x[t[1]] * k[1] + x[t[2]] * k[2];
                    let n = at(&turns[*h][1]).unit();
                    let less = high - (*s - at(&c.x)).dot(n);
                    if less > 0.0 { *s += n * less }
                }
            }
            if r.frill { self.lift(r, &turns, &mut s) }
            out.push((r.part, s));
        }
        out
    }

    /// The pieces as they lie now: the number of each part, and its mesh with places and normals.
    pub fn pieces(&self, m: &Model) -> Vec<(usize, Mesh)> {
        self.placed(true)
            .into_iter()
            .map(|(part, x)| {
                let old = self.sheets.iter().find(|c| c.part == part).map_or(&m.parts[part].mesh, |c| &c.mesh);
                let mut g = old.clone();
                g.pos = x.into_iter().map(F::v).collect();
                g.nrm = turned(old, &g.pos);
                (part, g)
            })
            .collect()
    }

    /// A frill lies on its garment and, where it hangs over an edge, on what is worn under that, not in them.
    fn lift(&self, r: &Rider, turns: &[[Vec<F>; 2]], all: &mut [F]) {
        let most = r.on.iter().map(|o| o.0).max().unwrap_or(0);
        for (k, c) in self.sheets[..=most].iter().enumerate() {
            let boxes = Boxes::new(&c.x, &c.outer, 0.045);
            let edges = c.edges();
            // Its own garment has waves of its own, and between two of its points they stand further out.
            for (p, o) in all.iter_mut().zip(&r.on).filter(|(_, o)| o.0 >= k) {
                let least = if o.0 == k { 0.0040 } else { 0.0020 };
                let x = *p;
                if let Some(e) = &edges {
                    if let Some((d, n)) = e.beyond(x).filter(|e| e.0 < least && e.0 > -0.03) { *p = x + n * (least - d) }
                    continue;
                }
                if let Some(t) = near_cloth(&boxes, &c.x, &c.outer, x, 0.016) {
                    let (_, n, d) = off(&c.x, &turns[k][1], c.outer[t as usize], x);
                    if d < least { *p = x + n * (least - d) }
                }
            }
        }
    }

    /// How every garment fits as it lies now.
    fn fits(&self) -> Vec<Fit> {
        let own = Boxes::new(&self.wall.now, &self.wall.tris, 0.045);
        self.sheets
            .iter()
            .map(|c| {
                let (tight, all) = c.pulled();
                let mut by: Vec<&(usize, [f32; 2], [f32; 2], f32)> = all.iter().collect();
                let whole: f32 = by.iter().map(|p| p.3).sum();
                let mut most = |k: usize| {
                    by.sort_by(|a, b| b.1[k].total_cmp(&a.1[k]));
                    let mut left = 0.05 * whole;
                    by.iter().find(|p| { left -= p.3; left <= 0.0 }).map_or((0.0, 0.0), |p| (p.1[k].max(0.0), p.2[k]))
                };
                let (a, b) = (most(0), most(1));
                let top = (0..tight.len()).filter(|i| c.room[*i] > 0.0015).max_by(|a, b| tight[*a].total_cmp(&tight[*b]));
                let mut far: Vec<f32> = (0..c.x.len())
                    .filter(|i| c.room[*i] > 0.0015)
                    .filter_map(|i| { let h = c.find(&self.wall, &own, i, c.x[i], 0.045, Hit(NONE))[0]; (h.0 != NONE).then(|| off(&self.wall.now, &self.wall.nrm, self.wall.tris[h.0 as usize], c.x[i]).2) })
                    .collect();
                far.sort_by(f32::total_cmp);
                Fit { name: c.name, part: c.part, drawn: [a.0, b.0], pull: a.1.max(b.1), at: top.map_or(0, |i| c.skin[i][0].0), tight: top.map_or(0.0, |i| tight[i]), off: far.get(far.len() / 2).copied().unwrap_or(0.045), map: Vec::new() }
            })
            .collect()
    }

    /// How deep points lie in the skin, in metres: for tests and measures. Also the longest a thread is
    /// drawn, as a share of its length.
    pub fn check(&self) -> Vec<(&'static str, usize, usize, f32, f32)> {
        let own = Boxes::new(&self.wall.now, &self.wall.tris, 0.032);
        self.sheets
            .iter()
            .map(|c| {
                let (mut deep, mut most) = (0, 0.0_f32);
                for (i, p) in c.x.iter().enumerate() {
                    let h = c.look(&self.wall, &own, i, *p);
                    if h.0 == NONE { continue }
                    let (_, _, d) = off(&self.wall.now, &self.wall.nrm, self.wall.tris[h.0 as usize], *p);
                    let d = d - c.gap[i][0].min(0.0);
                    if d < -0.003 { deep += 1; most = most.max(-d) }
                }
                // What one part in a thousand of it is drawn to; a sliver here or there says nothing.
                let mut far: Vec<(f32, f32)> = c.weft.drawn(&c.x).map(|(p, d)| (d[0].max(d[1]), p.size)).collect();
                far.sort_by(|a, b| b.0.total_cmp(&a.0));
                let mut left = 0.001 * far.iter().map(|f| f.1).sum::<f32>();
                let long = 1.0 + far.iter().find(|f| { left -= f.1; left <= 0.0 }).map_or(0.0, |f| f.0);
                (c.name, c.x.len(), deep, most, long)
            })
            .collect()
    }
}

/// A garment below another one: the ways out of it, which of its faces each point is over, the edges of
/// its pleats, and by what it is pressed.
type Below<'a> = (Vec<F>, Vec<u32>, &'a Sheet, Option<cage::Edges>, Press);

/// Where a garment is pressed by the one over it: the face, the place on it, and how far that one had to
/// be pushed out.
type Press = std::cell::RefCell<Vec<(u32, [f32; 3], F)>>;

/// Ties the threads of a garment. What hangs round the hips or down the back wants to lie flat, whatever
/// form it was drawn in.
fn knit(name: &str, rest: &[F], tris: &[[u32; 3]], rim: &[(u32, u32, u32)], room: &[f32], arm: (f32, f32), feel: Feel) -> (Feel, Weft, Vec<(u32, u32, f32)>) {
    // Cloth has more length than the body needs: where the two part it folds.
    let sleeve = |p: F| { let [x, y, _] = p.0; x.abs() > arm.0 && (y - arm.1).abs() < 0.22 };
    let hung = matches!(name, "skirt" | "coat_skirt" | "cape" | "apron" | "sleeves");
    let feel = Feel { mold: if hung { 0.0 } else { feel.mold }, ..feel };
    let mut keys: Vec<(u32, u32)> = tris.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).map(|(a, b)| (a.min(b), a.max(b))).collect();
    keys.sort_unstable();
    keys.dedup();
    let len = |k: &(u32, u32)| (rest[k.0 as usize] - rest[k.1 as usize]).len();
    // How far it is over the cloth to an edge: a hem is sewn, of two layers, and does not crumple.
    let mut hem = vec![1.0_f32; rest.len()];
    rim.iter().for_each(|r| hem[r.0 as usize] = 0.0);
    for _ in 0..if hung { 0 } else { 14 } {
        for k in &keys {
            let (a, b, l) = (k.0 as usize, k.1 as usize, len(k));
            (hem[a], hem[b]) = (hem[a].min(hem[b] + l), hem[b].min(hem[a] + l));
        }
    }
    let full = |t: [u32; 3], size: f32| {
        // Not within the breadth of a finger tip: no cloth folds as small as that.
        let far = t.iter().map(|i| hem[*i as usize]).sum::<f32>() / 3.0;
        let own = if hung { 0.0 } else { ease(0.003, 0.009, size) * ease(0.012, 0.050, far) };
        [1.0 + own * feel.full[1], 1.0 + own * feel.full[0]]
    };
    let along = |p: F| if sleeve(p) { F([p.0[0].signum(), 0.0, 0.0]) } else { F([0.0, 1.0, 0.0]) };
    let weft = Weft::new(rest, tris, &feel, |i| room[i] <= 0.0015, along, full);
    let threads = keys.into_iter().filter(|k| room[k.0 as usize] > 0.0015 || room[k.1 as usize] > 0.0015).map(|k| (k.0, k.1, (rest[k.0 as usize] - rest[k.1 as usize]).len())).collect();
    (feel, weft, threads)
}

/// The points along the edges of a garment, each with its two neighbours there.
fn rims(outer: &[[u32; 3]], many: usize) -> Vec<(u32, u32, u32)> {
    let mut sides: HashMap<(u32, u32), u32> = HashMap::new();
    for t in outer { for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] { *sides.entry((a.min(b), a.max(b))).or_insert(0) += 1 } }
    let mut open: Vec<(u32, u32)> = sides.into_iter().filter(|k| k.1 == 1).map(|k| k.0).collect();
    open.sort_unstable();
    let mut beside: Vec<Vec<u32>> = vec![Vec::new(); many];
    for k in open { beside[k.0 as usize].push(k.1); beside[k.1 as usize].push(k.0) }
    beside.iter().enumerate().filter(|(_, l)| l.len() == 2).map(|(i, l)| (i as u32, l[0], l[1])).collect()
}

/// The nearest place on a face, the way out there, and how far off the point is, below zero inside.
#[inline]
fn off(pos: &[F], nrm: &[F], t: [u32; 3], p: F) -> ([f32; 3], F, f32) {
    let q = t.map(|i| pos[i as usize]);
    let k = nearest(p, q[0], q[1], q[2]);
    let at = q[0] * k[0] + q[1] * k[1] + q[2] * k[2];
    let n = (nrm[t[0] as usize] * k[0] + nrm[t[1] as usize] * k[1] + nrm[t[2] as usize] * k[2]).unit();
    let d = p - at;
    let l = d.len();
    // Beside a face the way to it counts, on it the way it faces.
    (k, n, if d.dot(n) < 0.0 { -l } else { l })
}

/// Smooth ways out of a net.
fn ways(x: &[F], tris: &[[u32; 3]]) -> Vec<F> {
    let mut n = vec![F::default(); x.len()];
    for t in tris {
        let p = t.map(|i| x[i as usize]);
        let d = (p[1] - p[0]).cross(p[2] - p[0]);
        for i in t { n[*i as usize] += d }
    }
    n.iter_mut().for_each(|n| *n = n.unit());
    n
}

/// The normals of a mesh, turned as its faces have turned: edges that were sharp stay so.
fn turned(old: &Mesh, now: &[Vec3]) -> Vec<Vec3> {
    let sum = |pos: &[Vec3]| {
        let mut n = vec![Vec3::ZERO; pos.len()];
        for t in old.triangles() {
            let p = t.map(|i| pos[i as usize]);
            let d = (p[1] - p[0]).cross(p[2] - p[0]);
            t.iter().for_each(|i| n[*i as usize] += d);
        }
        n
    };
    // Points in one place whose normals agree share what they see.
    let (mut a, mut b) = (sum(&old.pos), sum(now));
    let mut twins: HashMap<[i64; 6], (Vec3, Vec3)> = HashMap::with_capacity(old.pos.len());
    let key = |i: usize| { let (p, n) = (old.pos[i], old.nrm[i]); [(p.x * 2e4).round() as i64, (p.y * 2e4).round() as i64, (p.z * 2e4).round() as i64, (n.x * 6.0).round() as i64, (n.y * 6.0).round() as i64, (n.z * 6.0).round() as i64] };
    for i in 0..a.len() { let e = twins.entry(key(i)).or_insert((Vec3::ZERO, Vec3::ZERO)); e.0 += a[i]; e.1 += b[i] }
    for i in 0..a.len() { (a[i], b[i]) = twins[&key(i)] }
    (0..a.len())
        .map(|i| {
            let (from, to, n) = (a[i].normalized(), b[i].normalized(), old.nrm[i]);
            if from == Vec3::ZERO || to == Vec3::ZERO { return n }
            // The shortest turn from the one to the other, applied to the normal.
            let (axis, c) = (from.cross(to), from.dot(to));
            if c < -0.999 { return n * -1.0 }
            (n * c + axis.cross(n) + axis * (axis.dot(n) / (1.0 + c))).normalized()
        })
        .collect()
}

impl Rider {
    /// A collar is stiffer than the cloth it is sewn to: it does not take every little fold of it.
    fn even(&self, go: &mut [F]) {
        for _ in 0..8 {
            let (mut sum, mut many) = (vec![F::default(); go.len()], vec![0.0_f32; go.len()]);
            for (a, b) in &self.near {
                let (a, b) = (*a as usize, *b as usize);
                sum[a] += go[b]; many[a] += 1.0; sum[b] += go[a]; many[b] += 1.0;
            }
            for i in 0..go.len() { if many[i] > 0.0 { go[i] = go[i].to(sum[i] * (1.0 / many[i]), 0.5) } }
        }
        for i in 0..go.len() { go[i] = go[self.same[i] as usize] }
    }

    /// Sews each piece of a mesh that hangs together to the garment it lies on.
    fn new(part: usize, name: &str, g: &Mesh, sheets: &[Sheet], boxes: &[Boxes]) -> Option<Self> {
        if g.pos.is_empty() || g.skin.len() != g.pos.len() { return None }
        const FAR: f32 = 0.045;
        let pos: Vec<F> = g.pos.iter().map(|p| F::of(*p)).collect();
        let find = |h: usize, p: F| {
            let c = &sheets[h];
            let (mut best, mut out) = (FAR, None);
            boxes[h].near(p, FAR, |t| {
                let q = c.outer[t as usize].map(|i| c.rest[i as usize]);
                let k = nearest(p, q[0], q[1], q[2]);
                let d = (p - (q[0] * k[0] + q[1] * k[1] + q[2] * k[2])).len();
                if d < best { (best, out) = (d, Some((t, k))) }
            });
            out.map(|o| (best, o))
        };
        // Every part that hangs together is sewn to the garment most of it lies on.
        let mut of: Vec<u32> = joined(&pos, |_| 0);
        fn root(of: &mut [u32], mut i: usize) -> usize { while of[i] as usize != i { of[i] = of[of[i] as usize]; i = of[i] as usize } i }
        for t in g.triangles() { let a = root(&mut of, t[0] as usize); for j in [t[1], t[2]] { let b = root(&mut of, j as usize); of[b] = a as u32 } }
        let whole: Vec<usize> = (0..pos.len()).map(|i| root(&mut of, i)).collect();
        let host_of = |pts: &[F]| {
            let step = (pts.len() / 60).max(1);
            let all = pts.len().div_ceil(step);
            (0..sheets.len())
                .filter_map(|h| {
                    let mut seen: Vec<f32> = pts.iter().step_by(step).filter_map(|p| find(h, *p).map(|o| o.0)).collect();
                    seen.sort_by(f32::total_cmp);
                    // Where a frill is sewn on it touches; the rest of it stands off.
                    let far = if name == "ruffles" { seen.get(seen.len() / 5).copied()? } else { (seen.iter().sum::<f32>() + FAR * (all - seen.len()) as f32) / all as f32 };
                    (2 * seen.len() > all).then_some((h, far))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|h| h.0)
        };
        let first = host_of(&pos);
        let mut parts: HashMap<usize, Vec<F>> = HashMap::new();
        for (p, w) in pos.iter().zip(&whole) { parts.entry(*w).or_default().push(*p) }
        // Small things go as a whole: by the face under their middle.
        type Seat = (Option<usize>, Option<(u32, [f32; 3])>);
        let seats: HashMap<usize, Seat> = parts
            .into_iter()
            .map(|(w, pts)| {
                let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |a, p| (F([0, 1, 2].map(|k| a.0.0[k].min(p.0[k]))), F([0, 1, 2].map(|k| a.1.0[k].max(p.0[k])))));
                let mid = pts.iter().fold(F::default(), |a, p| a + *p) * (1.0 / pts.len() as f32);
                let small = (hi - lo).len() < 0.045;
                let host = if small { first.or_else(|| host_of(&pts)) } else { host_of(&pts).or(first) };
                (w, (host, if small { host.and_then(|h| find(h, mid)).map(|o| o.1) } else { None }))
            })
            .collect();
        if seats.values().all(|s| s.0.is_none()) { return None }
        let mut on: Vec<(usize, u32, [f32; 3], f32)> = pos
            .iter()
            .zip(&whole)
            .map(|(p, w)| match seats[w] {
                (Some(h), Some((t, k))) => (h, t, k, 1.0),
                (Some(h), None) => find(h, *p).map_or((h, NONE, [0.0; 3], 0.0), |(d, (t, k))| (h, t, k, ease(FAR, 0.6 * FAR, d))),
                _ => (0, NONE, [0.0; 3], 0.0),
            })
            .collect();
        // What stands out over an edge goes with the place it is sewn on by.
        if name == "ruffles" {
            let held: Vec<(usize, F, (usize, u32, [f32; 3], f32))> = (0..pos.len()).filter(|i| on[*i].3 >= 1.0).map(|i| (whole[i], pos[i], on[i])).collect();
            for i in (0..pos.len()).filter(|i| on[*i].3 < 1.0).collect::<Vec<_>>() {
                let near = held.iter().filter(|h| h.0 == whole[i]).min_by(|a, b| (a.1 - pos[i]).len().total_cmp(&(b.1 - pos[i]).len()));
                if let Some(h) = near.filter(|h| (h.1 - pos[i]).len() < 0.09) { on[i] = h.2 }
            }
        }
        let nrm: Vec<Vec<F>> = sheets.iter().map(|c| ways(&c.rest, &c.outer)).collect();
        let high = pos
            .iter()
            .zip(&on)
            .map(|(p, (h, t, k, _))| {
                if *t == NONE { return 0.0 }
                let (c, t) = (&sheets[*h], sheets[*h].outer[*t as usize].map(|i| i as usize));
                let at = |x: &[F]| x[t[0]] * k[0] + x[t[1]] * k[1] + x[t[2]] * k[2];
                let d = (*p - at(&c.rest)).dot(at(&nrm[*h]).unit());
                if d < 0.012 { d } else { 0.0 }
            })
            .collect();
        // Neighbours of each point, those in one place taken as one.
        let same = joined(&pos, |_| 0);
        let mut near: Vec<(u32, u32)> = g.triangles().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).map(|(a, b)| (same[a as usize], same[b as usize])).filter(|(a, b)| a != b).map(|(a, b)| (a.min(b), a.max(b))).collect();
        near.sort_unstable();
        near.dedup();
        Some(Self { high, same, near, frill: name == "ruffles", part, rest: pos, skin: g.skin.clone(), on })
    }
}

impl Sheet {
    fn new(name: &'static str, part: usize, mesh: Mesh, marks: &Marks, names: &[u8], feel: Feel, outward: &(dyn Fn(F, F, F) -> f32 + Sync)) -> Self {
        let tris: Vec<[u32; 3]> = mesh.triangles().collect();
        let mut shell = vec![false; tris.len()];
        // The strip along a hem, as wide as cloth is thick, looks down and is none of its outside; pleats stand
        // on edge and are.
        let least = if matches!(name, "top" | "jacket" | "vest" | "coat" | "trousers" | "sleeves") { 0.34 } else { 0.0 };
        let mut parts: Vec<&mut [bool]> = shell.chunks_mut(128).collect();
        by_rows(&mut parts, |c, part| {
            for (j, o) in part.iter_mut().enumerate() {
                let p = tris[c * 128 + j].map(|i| F::of(mesh.pos[i as usize]));
                *o = outward(p[0], p[1], p[2]) > least;
            }
        });
        // A sheet with two sides has its outside first and its lining after it, whichever way its folds look.
        let half = mesh.pos.len() / 2;
        if matches!(name, "cape" | "apron") && mesh.pos.len() == 2 * half && (0..half).all(|i| (mesh.pos[i] - mesh.pos[i + half]).len() < 0.008) {
            for (o, t) in shell.iter_mut().zip(&tris) { *o = t.iter().all(|i| (*i as usize) < half) }
        }
        let room = mesh.pos.iter().map(|p| reach(name, F::of(*p), marks)).collect();
        let gap = vec![[0.0035, 0.0030, 0.0022]; mesh.pos.len()];
        let gone = vec![F::default(); mesh.pos.len()];
        let mut one = Self::sewn(name, part, mesh, shell, room, gap, gone, Limbs { names, crotch: marks.thigh - 0.05 * marks.k, arm: (marks.shoulder + 0.02 * marks.k, marks.arm) }, feel);
        one.pleats = name == "skirt" && one.on_edge();
        one
    }

    /// Whether many of its faces stand on edge, as they do in pleats.
    fn on_edge(&self) -> bool {
        let mid = self.rest.iter().fold(F::default(), |a, p| a + *p) * (1.0 / self.rest.len().max(1) as f32);
        let (mut some, mut all) = (0, 0);
        for t in self.mesh.triangles() {
            let p = t.map(|i| self.rest[self.of[i as usize] as usize]);
            let r = p[0] - mid;
            all += 1;
            some += usize::from((p[1] - p[0]).cross(p[2] - p[0]).unit().dot(F([r.0[0], 0.0, r.0[2]]).unit()) < 0.2);
        }
        some * 8 > all
    }

    /// The same garment with a finer net, lying as this one does.
    fn finer(&self, edge: f64, legs: Limbs) -> Self {
        let round = if self.hangs() { 0.0 } else { 0.75 };
        let fine = finer(&self.mesh, edge, round);
        let x = self.whole();
        // What the old points know, by the corners of the mesh; new ones stand between two of them.
        let mut room: Vec<f32> = self.of.iter().map(|i| self.room[*i as usize]).collect();
        let mut gap: Vec<[f32; 3]> = self.of.iter().map(|i| self.gap[*i as usize]).collect();
        // What hangs is drawn finer as it lies now, round between its points; the rest goes by its bones.
        let bent = if self.hangs() { if self.pleats { 0.0 } else { 0.125 } } else { 0.0 };
        let nrm = ways(&x, &self.outer);
        let mut way: Vec<F> = self.of.iter().map(|i| nrm[*i as usize]).collect();
        let mut gone: Vec<F> = self.of.iter().map(|i| if self.hangs() { x[*i as usize] } else { x[*i as usize] - self.s[*i as usize] }).collect();
        let mut tight: Vec<f32> = if self.tight.is_empty() { Vec::new() } else { self.of.iter().map(|i| self.tight[*i as usize]).collect() };
        for (a, b) in fine.between {
            if !tight.is_empty() { tight.push(0.5 * (tight[a as usize] + tight[b as usize])) }
            let (a, b) = (a as usize, b as usize);
            room.push(0.5 * (room[a] + room[b]));
            gap.push([0, 1, 2].map(|k| gap[a][k].min(gap[b][k])));
            let (d, m, n) = (gone[b] - gone[a], way[a], way[b]);
            // Not over an edge.
            let bent = if m.dot(n) > 0.6 { bent } else { 0.0 };
            gone.push((gone[a] + gone[b]) * 0.5 - m * (bent * d.dot(m)) + n * (bent * d.dot(n)));
            way.push((m + n).unit());
        }
        let shell = fine.from.iter().map(|t| self.shell[*t as usize]).collect();
        let mut new = Self { rise: self.rise, drop: self.drop, pleats: self.pleats, ..Self::sewn(self.name, self.part, fine.mesh, shell, room, gap, gone, legs, self.feel) };
        if !tight.is_empty() {
            new.tight = vec![0.0; new.rest.len()];
            for (i, t) in new.of.iter().zip(tight) { new.tight[*i as usize] = t }
        }
        new
    }

    /// A net from a mesh, with what is known of each corner of it.
    #[expect(clippy::too_many_arguments, reason = "all that a point can meet")]
    fn sewn(name: &'static str, part: usize, mesh: Mesh, shell: Vec<bool>, rooms: Vec<f32>, gaps: Vec<[f32; 3]>, gone: Vec<F>, Limbs { names, crotch, arm }: Limbs, feel: Feel) -> Self {
        let all: Vec<F> = mesh.pos.iter().map(|p| F::of(*p)).collect();
        // Two legs that touch at rest stay two.
        let leg = |i: usize| if name == "trousers" { let l = limb_of(names, &mesh.skin[i]); if l >= 3 && all[i].0[1] < crotch { i32::from(l) } else { 0 } } else { 0 };
        let mut first = joined(&all, leg);
        // Slivers, whose points lie a hair apart, would come undone: they are one point.
        fn root(of: &mut [u32], mut i: usize) -> usize { while of[i] as usize != i { of[i] = of[of[i] as usize]; i = of[i] as usize } i }
        for t in mesh.triangles() {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (a, b) = (a as usize, b as usize);
                if (all[a] - all[b]).len() < 0.0013 && leg(a) == leg(b) {
                    let (p, q) = (root(&mut first, a), root(&mut first, b));
                    first[p.max(q)] = p.min(q) as u32;
                }
            }
        }
        for i in 0..first.len() { first[i] = root(&mut first, i) as u32 }
        let mut id = vec![NONE; all.len()];
        let (mut rest, mut skin, mut room, mut gap, mut x) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for i in 0..all.len() {
            if first[i] as usize == i {
                id[i] = rest.len() as u32;
                rest.push(all[i]);
                skin.push(mesh.skin[i]);
                room.push(rooms[i]);
                gap.push(gaps[i]);
                x.push(gone[i]);
            }
        }
        let of: Vec<u32> = first.iter().map(|f| id[*f as usize]).collect();
        let sides: Vec<([u32; 3], bool)> = mesh.triangles().map(|t| t.map(|i| of[i as usize])).zip(shell.iter().copied()).filter(|(t, _)| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).collect();
        let tris: Vec<[u32; 3]> = sides.iter().map(|t| t.0).collect();
        let outer: Vec<[u32; 3]> = sides.iter().filter(|t| t.1).map(|t| t.0).collect();
        // What is turned in at a hem goes with the cloth before it instead of moving by itself.
        let mut shows = vec![false; rest.len()];
        outer.iter().flatten().for_each(|i| shows[*i as usize] = true);
        let boxes = Boxes::new(&rest, &outer, 0.03);
        let mut lining = Vec::new();
        // That of a bag hangs on the same sheet as its outside.
        for i in (0..rest.len()).filter(|i| !shows[*i] && name != "sleeves") {
            let (mut best, mut on) = (0.012_f32, None);
            boxes.near(rest[i], best, |t| {
                let q = outer[t as usize].map(|j| rest[j as usize]);
                let k = nearest(rest[i], q[0], q[1], q[2]);
                let d = (rest[i] - (q[0] * k[0] + q[1] * k[1] + q[2] * k[2])).len();
                if d < best { (best, on) = (d, Some((i as u32, t, k))) }
            });
            if let Some(on) = on { lining.push(on); room[i] = 0.0 }
        }
        let inside: Vec<bool> = { let mut l = vec![false; rest.len()]; lining.iter().for_each(|x| l[x.0 as usize] = true); l };
        let shown: Vec<[u32; 3]> = tris.iter().filter(|t| !t.iter().any(|i| inside[*i as usize])).copied().collect();
        let rim = rims(&outer, rest.len());
        let (feel, weft, threads) = knit(name, &rest, &shown, &rim, &room, arm, feel);
        let limb = skin.iter().map(|s| limb_of(names, s)).collect();
        let n = rest.len();
        let mut mean: Vec<f32> = threads.iter().map(|t| t.2).collect();
        mean.sort_by(f32::total_cmp);
        let thick = (0.55 * mean.get(mean.len() / 4).copied().unwrap_or(0.006)).clamp(0.0025, 0.0060);
        Self { name, part, of, mesh, shell, x, v: vec![F::default(); n], s: rest.clone(), was: rest.clone(), rest, skin, outer, lining, room, rise: f32::MAX, mid: None, drop: [f32::MAX, 0.0], rim, limb, gap, threads, weft, laid: Vec::new(), look: false, tight: Vec::new(), pleats: false, swell: 0.0, feel, thick, hits: vec![[Hit(NONE); 3]; n], pairs: Vec::new() }
    }

    /// What hangs and was pushed off something in one point stands off all round it, as cloth over an edge does.
    fn spread(&mut self) {
        if !self.hangs() || self.pleats || self.laid.len() != self.x.len() { return }
        let mut push: Vec<F> = self.x.iter().zip(&self.laid).map(|(x, l)| *x - *l).collect();
        if push.iter().all(|p| p.len() < 5e-4) { return }
        for _ in 0..7 {
            let (mut sum, mut many) = (vec![F::default(); push.len()], vec![0.0_f32; push.len()]);
            for (a, b, _) in &self.threads { let (a, b) = (*a as usize, *b as usize); sum[a] += push[b]; many[a] += 1.0; sum[b] += push[a]; many[b] += 1.0 }
            for (i, p) in push.iter_mut().enumerate() { let mean = sum[i] * (0.97 / many[i].max(1.0)); if self.room[i] > 0.0015 && mean.len() > p.len() { *p = mean } }
        }
        for ((x, l), p) in self.x.iter_mut().zip(&self.laid).zip(push) { *x = *l + p }
    }

    /// A place on the line of the arms, from which sleeves hang: where they are bound most tightly.
    fn axis(&self) -> F {
        let least = self.room.iter().copied().fold(f32::MAX, f32::min);
        let held: Vec<F> = self.rest.iter().zip(&self.room).filter(|(_, r)| **r <= least + 1e-4).map(|(p, _)| *p).collect();
        held.iter().fold(F::default(), |a, p| a + *p) * (1.0 / held.len().max(1) as f32)
    }

    /// Lays it straight down from where it is widest at the top, in as many waves as such a cloth makes.
    fn gather(&mut self, under: &[Self]) {
        use std::f32::consts::TAU;
        const ROUND: usize = 48;
        let n = self.x.len();
        if n < 40 { return }
        let mid = self.x.iter().fold(F::default(), |a, p| a + *p) * (1.0 / n as f32);
        let (lo, hi) = self.x.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.0[1]), a.1.max(p.0[1])));
        let rows = (((hi - lo) / 0.03).ceil() as usize).clamp(3, 40);
        let tall = (hi - lo) / rows as f32;
        let polar: Vec<[f32; 3]> = self.x.iter().map(|p| { let d = *p - mid; [d.0[0].atan2(d.0[2]).rem_euclid(TAU), hi - p.0[1], d.0[0].hypot(d.0[2])] }).collect();
        // How far out it is cut, by the way round and the way down.
        let (mut cut, mut many) = (vec![[0.0_f32; ROUND]; rows + 1], vec![[0.0_f32; ROUND]; rows + 1]);
        for [a, y, r] in &polar {
            let (u, v) = (a / TAU * ROUND as f32, y / tall);
            for (i, k) in [(u as usize % ROUND, 1.0 - u.fract()), ((u as usize + 1) % ROUND, u.fract())] {
                for (j, l) in [((v as usize).min(rows), 1.0 - v.fract()), ((v as usize + 1).min(rows), v.fract())] { cut[j][i] += r * k * l; many[j][i] += k * l }
            }
        }
        let there = |j: usize, i: usize| many[j][i] > 0.02;
        for j in 0..=rows { for i in 0..ROUND { if there(j, i) { cut[j][i] /= many[j][i] } } }
        // How stiff it is for its weight says how long its waves are and how much it stands off.
        let f = self.feel;
        let long = (f.bend * 1e-6 / (f.weight * 9.81)).cbrt();
        let slope = (3.2 * long).clamp(0.05, 0.20);
        // It cannot hang where another skirt does.
        let mut full = vec![[0.0_f32; ROUND]; rows + 1];
        for p in under.iter().filter(|c| c.hangs() && c.name != "sleeves").flat_map(|c| &c.x) {
            let d = *p - mid;
            let (i, j) = ((d.0[0].atan2(d.0[2]).rem_euclid(TAU) / TAU * ROUND as f32).round() as usize, ((hi - p.0[1]) / tall).round());
            if j < 0.0 || j > rows as f32 { continue }
            for j in (j as usize).saturating_sub(1)..=(j as usize + 1).min(rows) { for i in [i + ROUND - 1, i, i + 1] { let f = &mut full[j][i % ROUND]; *f = f.max(d.0[0].hypot(d.0[2]) + 0.012) } }
        }
        let mut hang = cut.clone();
        for j in 1..=rows { for i in 0..ROUND { if there(j, i) && there(j - 1, i) { hang[j][i] = cut[j][i].min((hang[j - 1][i] + slope * tall).max(full[j][i])) } } }
        let round = |r: &[f32; ROUND], j: usize| (0..ROUND).filter(|i| there(j, *i) && there(j, (i + 1) % ROUND)).map(|i| { let (a, b) = (r[i], r[(i + 1) % ROUND]); (b - a).hypot(0.5 * (a + b) * TAU / ROUND as f32) }).sum::<f32>();
        let around = round(&hang[rows.saturating_sub(1)], rows - 1).max(0.2);
        let waves = (around / (7.0 * long)).round().clamp(4.0, 14.0);
        // Its hem keeps its length.
        let mut deep: Vec<f32> = (0..=rows).map(|j| { let h = round(&hang[j], j).max(1e-3); let over = (round(&cut[j], j) / h - 1.0).max(0.0); let r = h / TAU; 2.0 * over.sqrt() * r / waves }).collect();
        // Waves do not come from nowhere: they begin above and grow.
        for j in 1..=rows { deep[j] = deep[j].max(deep[j - 1]) }
        let at = |g: &dyn Fn(usize, usize) -> f32, u: f32, v: f32| {
            let (i, j) = (u as usize % ROUND, (v as usize).min(rows - 1));
            let (p, q) = (u.fract(), (v - j as f32).clamp(0.0, 1.0));
            let row = |j: usize| { let (a, b) = (g(j, i), g(j, (i + 1) % ROUND)); a + (b - a) * p };
            let (a, b) = (row(j), row(j + 1));
            a + (b - a) * q
        };
        for i in 0..n {
            let [a, y, r] = polar[i];
            if r < 1e-4 { continue }
            let (u, v) = (a / TAU * ROUND as f32, y / tall);
            let off = at(&|j, i| hang[j][i] - cut[j][i], u, v);
            // No two waves are alike.
            let b = a + (0.9 / waves) * ((2.0 * a + 0.7).sin() + 0.8 * (3.0 * a + 2.0).sin());
            let wave = (waves * b).sin() * (1.0 + 0.30 * (2.0 * a + 1.3).sin()) + 0.7;
            let go = (off + at(&|j, _| deep[j], u, v) * wave).max(at(&|j, i| full[j][i], u, v).min(r) - r);
            let d = self.x[i] - mid;
            self.x[i] += F([d.0[0], 0.0, d.0[2]]) * (go / r * ease(0.0015, 0.010, self.room[i]));
        }
    }

    /// A light net in its place.
    fn lighter(&self, edge: f32, Limbs { arm, .. }: Limbs) -> (Self, Hold) {
        // A skirt gets a net of its own, with threads that run straight down; it goes round all its pleats,
        // which stand on edge.
        let pleats = self.pleats;
        // Bags are small and bend sharply under the arm.
        let edge = if self.name == "sleeves" { 0.65 * edge } else { edge };
        let net = match self.name { "skirt" => cage::round(&self.rest, &self.outer, edge, pleats), "sleeves" => cage::bags(&self.rest, &self.outer, edge, self.axis()), _ => None };
        let net = net.unwrap_or_else(|| cage::lighter(&self.rest, &self.outer, edge, |i| u8::from(self.name == "trousers") * self.limb[i]));
        let mut hold = Hold::new(&net, &self.rest, edge);
        // A bag that hangs closes: what is cut round the arm lies nearly flat further down.
        if self.name == "sleeves" {
            let arm = self.axis();
            hold.flatten(|i| { let d = self.rest[i] - arm; 1.0 - 0.50 * ease(0.040, 0.130, d.0[1].hypot(d.0[2])) });
        }
        let swell = if pleats || self.name == "sleeves" { hold.out() } else { 0.0 };
        let of = |i: u32| i as usize;
        let room: Vec<f32> = net.like.iter().map(|i| self.room[of(*i)]).collect();
        let gap = net.like.iter().map(|i| self.gap[of(*i)]).collect();
        let skin: Vec<Skin> = net.like.iter().map(|i| self.skin[of(*i)]).collect();
        let limb = net.like.iter().map(|i| self.limb[of(*i)]).collect();
        // Wide meshes of threads that do not give would not fold either: a hundredth part more is not seen.
        let feel = Feel { weft: self.feel.weft.min(500.0), warp: self.feel.warp.min(500.0), ..self.feel };
        let n = net.at.len();
        let rim = rims(&net.tris, n);
        let (feel, weft, threads) = knit(self.name, &net.at, &net.tris, &rim, &room, arm, feel);
        let light = Self {
            name: self.name, part: self.part, of: Vec::new(), mesh: Mesh::default(), shell: Vec::new(), x: vec![F::default(); n], v: vec![F::default(); n], s: net.at.clone(), was: net.at.clone(), rest: net.at,
            skin, outer: net.tris, lining: Vec::new(), room, rise: self.rise, mid: None, drop: self.drop, rim, limb, gap, threads, weft, laid: Vec::new(), look: false, tight: Vec::new(), pleats, swell, feel, thick: 0.45 * edge, hits: vec![[Hit(NONE); 3]; n], pairs: Vec::new(),
        };
        (light, hold)
    }

    /// Lies as its light net does.
    fn held_by(&mut self, l: &Sheet, h: &Hold) {
        let (room, x, whole) = (&self.room, &mut self.x, self.name == "sleeves");
        h.place(&l.x, |i, p| {
            // The light net of a bag is held by the arm as the bag is.
            if whole { x[i] = p; return }
            // Where it is tight it goes with the body: a light net does not know so fine a form.
            let (d, much) = (p - x[i], ease(0.0015, 0.014, room[i]));
            let l = d.len();
            if much > 0.0 { x[i] += d * (much * (room[i] / l.max(1e-9)).min(1.0)) }
        });
    }

    /// The light net keeps out of legs, but folds between its points reach further in than it does. They are kept
    /// out by the skin that was found nearest to the net there, as if it went on flat.
    fn beside(&mut self, l: &Sheet, h: &Hold, w: &Wall) {
        for i in 0..self.x.len() {
            if self.room[i] <= 0.0015 { continue }
            // What is worn under it, and then the skin.
            for kind in [2, 0] {
                // Of all that the net has found round here, what lies nearest.
                let near = h.shares_of(i).filter_map(|j| { let Hit(t) = l.hits[j][kind]; (t != NONE).then(|| { let t = w.tris[t as usize]; let (k, n, d) = off(&w.now, &w.nrm, t, self.x[i]); (d.abs(), t, k, n) }) }).min_by(|a, b| a.0.total_cmp(&b.0));
                let Some((_, t, k, n)) = near else { continue };
                let q = t.map(|j| w.now[j as usize]);
                // A little more than the net keeps, for faces lie lower than their corners.
                let least = self.gap[i][kind] + if self.gap[i][kind] > 0.0029 { 0.0020 } else if kind == 2 { 0.0022 } else { 0.0 };
                let push = least - (self.x[i] - (q[0] * k[0] + q[1] * k[1] + q[2] * k[2])).dot(n);
                if push > 0.0 && push < 0.05 { self.x[i] += n * push }
            }
        }
    }

    /// Draws points in that look out through its faces though they lie under them: nobody sees them there.
    fn tuck(&self, rest: &[F], x: &mut [F], nrm: &[F]) {
        let boxes = Boxes::new(&self.x, &self.outer, 0.030);
        let (own, cut) = (ways(&self.x, &self.outer), ways(&self.rest, &self.outer));
        let mut rim = vec![false; self.x.len()];
        self.rim.iter().for_each(|r| rim[r.0 as usize] = true);
        // Thick cloth over other clothes: more may have come through, and it has to lie deeper.
        let coat = self.name.starts_with("coat") || self.name == "cape";
        let (far, deep) = if coat { (0.016_f32, 0.0035) } else { (0.008_f32, 0.0010) };
        for i in 0..x.len() {
            let (mut best, mut on) = (far, None);
            boxes.near(x[i], best, |t| {
                let q = self.outer[t as usize].map(|j| self.x[j as usize]);
                let k = nearest(x[i], q[0], q[1], q[2]);
                let d = (x[i] - (q[0] * k[0] + q[1] * k[1] + q[2] * k[2])).len();
                if d < best { (best, on) = (d, Some((t, k))) }
            });
            let Some((t, k)) = on else { continue };
            let ids = self.outer[t as usize].map(|j| j as usize);
            // Beside an edge it comes out from under it, and what is tucked in lies below.
            if (0..3).all(|j| k[j] < 1e-3 || rim[ids[j]]) { continue }
            let n = (own[ids[0]] * k[0] + own[ids[1]] * k[1] + own[ids[2]] * k[2]).unit();
            if n.dot(nrm[i]) < 0.35 { continue }
            let at = self.x[ids[0]] * k[0] + self.x[ids[1]] * k[1] + self.x[ids[2]] * k[2];
            let out = (x[i] - at).dot(n) + deep;
            if out <= 0.0 { continue }
            // What is cut to lie over it, as a waistband over a shirt, stays there.
            let was = self.rest[ids[0]] * k[0] + self.rest[ids[1]] * k[1] + self.rest[ids[2]] * k[2];
            let up = cut[ids[0]] * k[0] + cut[ids[1]] * k[1] + cut[ids[2]] * k[2];
            if coat || (rest[i] - was).dot(up) < 0.0 { x[i] -= n * out }
        }
    }

    /// How tightly each of its points is held, and the pull of the cloth across and along in every patch, in
    /// newtons to a metre, with how much longer it is drawn and its size.
    fn pulled(&self) -> (Vec<f32>, Vec<(usize, [f32; 2], [f32; 2], f32)>) {
        let (mut sum, mut many) = (vec![0.0_f32; self.x.len()], vec![0.0_f32; self.x.len()]);
        let mut all = Vec::with_capacity(self.weft.patches.len());
        for (p, d) in self.weft.drawn(&self.x) {
            let pull = [d[0].max(0.0) * self.feel.weft, d[1].max(0.0) * self.feel.warp];
            // So many newtons to a metre press on a chest as hard as anybody bears.
            let t = pull[0].max(pull[1]) / 160.0;
            let t = if t > 0.02 { t } else { 4.0 * d[0].max(d[1]).max(-0.25) };
            for i in p.at { sum[i as usize] += t * p.size; many[i as usize] += p.size }
            all.push((p.at[0] as usize, d, pull, p.size));
        }
        for (s, m) in sum.iter_mut().zip(&many) { if *m > 0.0 { *s /= m } }
        // One patch of a coarse net says little by itself.
        for _ in 0..2 {
            let (mut a, mut n) = (sum.clone(), vec![1.0_f32; sum.len()]);
            for (i, j, _) in &self.threads { let (i, j) = (*i as usize, *j as usize); a[i] += sum[j]; n[i] += 1.0; a[j] += sum[i]; n[j] += 1.0 }
            for i in 0..sum.len() { sum[i] = a[i] / n[i] }
        }
        (sum, all)
    }

    /// Whether it hangs free: all of its folds are broad ones, and a light net finds them.
    fn hangs(&self) -> bool {
        matches!(self.name, "skirt" | "coat_skirt" | "cape" | "apron" | "sleeves")
    }

    /// The edges of its pleats, if it has any; a light net has none.
    fn edges(&self) -> Option<cage::Edges> {
        (self.pleats && !self.mesh.pos.is_empty()).then(|| {
            let mid = self.x.iter().fold(F::default(), |a, p| a + *p) * (1.0 / self.x.len().max(1) as f32);
            cage::Edges::new(&self.x, [mid.0[0], mid.0[2]])
        })
    }

    /// The ways out of it, as the bones carry it and as it lies.
    fn sides(&self) -> [Vec<F>; 2] {
        [ways(&self.s, &self.outer), ways(&self.x, &self.outer)]
    }

    /// Where something goes that the bones carry to `p`, and that lies on one of its outer faces: along with
    /// that place, and turned as the cloth has turned there.
    fn bear(&self, [was, is]: &[Vec<F>; 2], t: u32, k: [f32; 3], p: F) -> F {
        let t = self.outer[t as usize].map(|i| i as usize);
        let at = |x: &[F]| x[t[0]] * k[0] + x[t[1]] * k[1] + x[t[2]] * k[2];
        let (m, n) = (at(was).unit(), at(is).unit());
        let d = p - at(&self.s);
        let c = m.dot(n);
        // Turned right over there is no shortest way round.
        if c < -0.6 { return at(&self.x) + d }
        let w = m.cross(n);
        let e = w.cross(d);
        at(&self.x) + d + e + w.cross(e) * (1.0 / (1.0 + c))
    }

    /// Where all of its points are, the lining as well.
    fn whole(&self) -> Vec<F> {
        let mut x = self.x.clone();
        let turns = self.sides();
        for (i, t, k) in &self.lining { x[*i as usize] = self.bear(&turns, *t, *k, self.s[*i as usize]) }
        x
    }

    /// Brings what looks out of its lining back behind it.
    fn line(&self, x: &mut [F]) {
        if self.lining.is_empty() { return }
        let (boxes, nrm) = (Boxes::new(&self.x, &self.outer, 0.030), ways(&self.x, &self.outer));
        let mut rim = vec![false; self.x.len()];
        self.rim.iter().for_each(|r| rim[r.0 as usize] = true);
        for (i, own, _) in &self.lining {
            let p = x[*i as usize];
            let Some(t) = near_cloth(&boxes, &self.x, &self.outer, p, 0.012) else { continue };
            let face = self.outer[t as usize];
            let (k, n, d) = off(&self.x, &nrm, face, p);
            // Not where it is turned in at an edge, nor what lies in a fold beside another one.
            if d < -0.0008 || (0..3).all(|j| k[j] < 1e-3 || rim[face[j] as usize]) || n.dot(nrm[self.outer[*own as usize][0] as usize]) < 0.3 { continue }
            x[*i as usize] = p - n * (d + 0.0012);
        }
    }

    /// The face of the skin of its own limb that is nearest to a point.
    fn look(&self, w: &Wall, boxes: &Boxes, i: usize, p: F) -> Hit {
        self.find(w, boxes, i, p, 0.030, Hit(NONE))[0]
    }

    fn find(&self, w: &Wall, boxes: &Boxes, i: usize, p: F, far: f32, last: Hit) -> [Hit; 3] {
        // Of what is not its own limb only what is close by counts, and from within only what is near:
        // behind that lies another side of the body.
        let ask = far > 0.031;
        let within = if ask { [far; 3] } else { [0.030, 0.014, 0.012] };
        let mut best = if ask { [(far, NONE); 3] } else { [(far, NONE), (0.016, NONE), (0.016, NONE)] };
        // A skirt lies on trunk and legs alike.
        let own = self.limb[i];
        let wide = matches!(self.name, "skirt" | "coat_skirt" | "apron" | "cape" | "sash_bow");
        let gauge = |t: u32| {
            let c = w.tris[t as usize];
            let q = c.map(|i| w.now[i as usize]);
            let k = nearest(p, q[0], q[1], q[2]);
            let d = p - (q[0] * k[0] + q[1] * k[1] + q[2] * k[2]);
            let n = w.nrm[c[0] as usize] * k[0] + w.nrm[c[1] as usize] * k[1] + w.nrm[c[2] as usize] * k[2];
            (d.len(), d.dot(n) < 0.0)
        };
        // Most often it is the one of the last time.
        let mut r = best[0].0;
        if !ask {
            let Hit(t) = last;
            if t != NONE {
                let (l, inside) = gauge(t);
                if l < best[0].0 && !(inside && l > within[0]) { best[0] = (l + 1e-6, t); r = r.min(l + 1e-6).max(0.016) }
            }
        }
        boxes.around(p, r, |t, d2, size| {
            let l = w.limb[t as usize];
            let kind = if l == 9 { 2 } else if l == own || (wide && !matches!(l, 1 | 2)) { 0 } else { 1 };
            let reach = size + best[kind].0;
            if d2 >= reach * reach || best[kind].1 == t { return }
            let (l, inside) = gauge(t);
            if l < best[kind].0 && !(inside && l > within[kind]) { best[kind] = (l, t) }
        });
        best.map(|b| Hit(b.1))
    }

    /// Takes how near it lies to everything at rest as its measure.
    fn settle(&mut self, w: &Wall, under: &[Sheet]) {
        let boxes = Boxes::new(&w.now, &w.tris, 0.045);
        for i in 0..self.rest.len() {
            let h = self.find(w, &boxes, i, self.rest[i], 0.045, Hit(NONE));
            for k in 0..3 {
                if h[k].0 != NONE {
                    let d = off(&w.now, &w.nrm, w.tris[h[k].0 as usize], self.rest[i]).2;
                    self.gap[i][k] = self.gap[i][k].min(d - 0.0004);
                }
            }
        }
        for u in under {
            let boxes = Boxes::new(&u.rest, &u.outer, 0.045);
            let nrm = ways(&u.rest, &u.outer);
            for i in 0..self.rest.len() {
                if let Some(t) = near_cloth(&boxes, &u.rest, &u.outer, self.rest[i], 0.045) {
                    let d = off(&u.rest, &nrm, u.outer[t as usize], self.rest[i]).2;
                    self.gap[i][2] = self.gap[i][2].min(d - 0.0003);
                }
            }
        }
    }

    /// What lies under another garment, or is tucked into it, is held by it.
    fn covered(&mut self, over: &Sheet) {
        let boxes = Boxes::new(&over.rest, &over.outer, 0.045);
        let nrm = ways(&over.rest, &over.outer);
        // Points along its edge: each side of a face that no other face shares.
        let mut sides: HashMap<(u32, u32), u8> = HashMap::new();
        for t in &over.outer { for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] { *sides.entry((a.min(b), a.max(b))).or_insert(0) += 1 } }
        let mut rim = vec![false; over.rest.len()];
        for (k, n) in sides { if n == 1 { rim[k.0 as usize] = true; rim[k.1 as usize] = true } }
        for i in 0..self.rest.len() {
            if let Some(t) = near_cloth(&boxes, &over.rest, &over.outer, self.rest[i], 0.030) {
                let (k, _, d) = off(&over.rest, &nrm, over.outer[t as usize], self.rest[i]);
                // Not beside its edge, where it comes out from under it.
                if d < -0.0004 && (0..3).any(|j| k[j] > 1e-4 && !rim[over.outer[t as usize][j] as usize]) { self.room[i] = 0.0 }
            }
        }
    }

    /// From tight to free it goes little by little.
    fn ease_room(&mut self) {
        for _ in 0..8 {
            let (mut sum, mut many) = (self.room.clone(), vec![1.0_f32; self.rest.len()]);
            for (a, b, _) in &self.threads {
                let (a, b) = (*a as usize, *b as usize);
                sum[a] += self.room[b]; many[a] += 1.0; sum[b] += self.room[a]; many[b] += 1.0;
            }
            for i in 0..self.rest.len() { if self.room[i] > 0.0015 { self.room[i] = (sum[i] / many[i]).max(0.0016) } }
        }
    }

    #[expect(clippy::too_many_arguments, reason = "all that a point can meet")]
    /// `bones` where they have moved.
    fn step(&mut self, w: &Wall, boxes: &Boxes, under: &[Sheet], bones: Option<&[[f32; 12]]>, dt: f32, steps: usize, calm: f32, world: &World) -> Vec<Vec<(u32, [f32; 3], F)>> {
        if let Some(bones) = bones {
            std::mem::swap(&mut self.was, &mut self.s);
            carried(&self.rest, &self.skin, bones, &mut self.s);
        } else { self.was.clone_from(&self.s) }
        if matches!(self.name, "skirt" | "coat_skirt") {
            let sum = self.s.iter().fold(F::default(), |a, p| a + *p) * (1.0 / self.s.len().max(1) as f32);
            self.mid = Some([sum.0[0], sum.0[2]]);
        }
        let n = self.x.len();
        // Small folds do not get far between two looks.
        self.look = !self.look || self.laid.is_empty();
        if self.look { self.meet(w, boxes) }
        let ((below, out), pairs) = both(|| (self.over(under), ways(&self.x, &self.outer)), || self.touching());
        self.pairs = pairs;

        let h = dt / steps as f32;
        let f = self.feel;
        let drag = (-(f.air * calm) * h).exp();
        let fall = F([0.0, -9.81 * h * h, 0.0]) + world.wind * (h * h * 0.2 / f.weight.max(0.04));
        let most = 0.012_f32;
        let laid = self.laid.len() == n;
        let fall = if laid { F::default() } else { fall };
        let back = 1.0 - (-h * if laid { 3.0 } else { 0.5 * f.mold }).exp();
        if laid && self.hangs() {
            // Both sides of a bag lie as the sheet in their middle does, and only that is kept out of others.
            let alone = self.name == "sleeves";
            for i in 0..n { self.x[i] = if alone { self.laid[i] } else if self.room[i] > 0.0015 { self.clear(i, self.laid[i], self.laid[i], [1.0, 1.0], w, &below, out[i], world.floor) } else { self.s[i] } }
            return Vec::new();
        }
        let mut old = self.x.clone();
        for it in 0..steps {
            let (u0, u1) = (it as f32 / steps as f32, (it + 1) as f32 / steps as f32);
            for i in 0..n {
                old[i] = self.x[i];
                let to = self.was[i].to(self.s[i], u1);
                if self.room[i] <= 0.0015 { self.x[i] = to; continue }
                let mut go = self.v[i] * (h * drag) + fall;
                let l = go.len();
                if l > most { go = go * (most / l) }
                // Of its own accord it goes back to its cut, but slowly.
                let home = if laid { self.laid[i] } else { to };
                self.x[i] = self.x[i] + go + (home - self.x[i]) * back;
            }
            self.weft.pull(&mut self.x, &f, h);
            for (a, b) in &self.pairs {
                let (a, b) = (*a as usize, *b as usize);
                let d = self.x[b] - self.x[a];
                let l2 = d.dot(d);
                if l2 < self.thick * self.thick && l2 > 1e-12 {
                    let l = l2.sqrt();
                    let q = d * (0.5 * (self.thick - l) / l);
                    self.x[a] -= q;
                    self.x[b] += q;
                    // Cloth on cloth does not slide freely.
                    let (va, vb) = (self.x[a] - old[a], self.x[b] - old[b]);
                    let mean = (va + vb) * 0.5;
                    self.x[a] += (mean - va) * 0.12;
                    self.x[b] += (mean - vb) * 0.12;
                }
            }
            for i in 0..n {
                if self.room[i] > 0.0015 { self.x[i] = self.clear(i, self.x[i], old[i], [u0, u1], w, &below, out[i], world.floor) }
            }
            for i in 0..n { self.v[i] = (self.x[i] - old[i]) * (1.0 / h) }
        }
        below.into_iter().map(|b| b.4.into_inner()).collect()
    }

    /// Finds what each point may run into during this frame.
    fn meet(&mut self, w: &Wall, boxes: &Boxes) {
        let mut hits = std::mem::take(&mut self.hits);
        let me = &*self;
        let mut parts: Vec<&mut [[Hit; 3]]> = hits.chunks_mut(256).collect();
        by_rows(&mut parts, |c, part| {
            for (j, h) in part.iter_mut().enumerate() {
                let i = c * 256 + j;
                *h = if me.room[i] > 0.0015 { me.find(w, boxes, i, me.x[i], 0.030, h[0]) } else { [Hit(NONE); 3] };
            }
        });
        self.hits = hits;
    }

    /// The garments below it where they lie by now, and which of their faces each point is over.
    fn over<'a>(&self, under: &'a [Sheet]) -> Vec<Below<'a>> {
        let found = each(under, |u| (ways(&u.x, &u.outer), Boxes::new(&u.x, &u.outer, 0.045)));
        under
            .iter()
            .zip(found)
            .map(|(u, (nrm, boxes))| {
                let mut at = vec![NONE; self.x.len()];
                let mut parts: Vec<&mut [u32]> = at.chunks_mut(256).collect();
                by_rows(&mut parts, |c, part| {
                    for (j, h) in part.iter_mut().enumerate() {
                        let i = c * 256 + j;
                        if self.room[i] > 0.0015 { if let Some(t) = near_cloth(&boxes, &u.x, &u.outer, self.x[i], 0.018) { *h = t } }
                    }
                });
                (nrm, at, u, u.edges(), Press::default())
            })
            .collect()
    }

    /// Where a point may be: within its reach, and out of all that it could run into.
    #[expect(clippy::too_many_arguments, reason = "all that a point can meet")]
    fn clear(&self, i: usize, mut x: F, old: F, [u0, u1]: [f32; 2], w: &Wall, below: &[Below], out: F, floor: f32) -> F {
        let to = self.was[i].to(self.s[i], u1);
        let d = x - to;
        let (l, room) = (d.len(), self.room[i]);
        if l > room { x = to + d * (room / l) }
        if x.0[1] > to.0[1] + self.rise { x.0[1] = to.0[1] + self.rise }
        if x.0[1] < to.0[1] - self.drop[0] && self.rest[i].0[0].abs() < self.drop[1] { x.0[1] = to.0[1] - self.drop[0] }
        if let Some(mid) = self.mid {
            let r = [to.0[0] - mid[0], to.0[2] - mid[1]];
            let l = r[0].hypot(r[1]).max(1e-6);
            let deep = -((x.0[0] - to.0[0]) * r[0] + (x.0[2] - to.0[2]) * r[1]) / l - 0.35 * l;
            if deep > 0.0 { x.0[0] += r[0] / l * deep; x.0[2] += r[1] / l * deep }
        }
        // Skin of others, then cloth, then its own limb: the last has the last word.
        for kind in [1, 2, 0] {
            if kind == 2 {
                for (nrm, at, u, edges, press) in below {
                    if let Some(e) = edges {
                        if let Some((d, n)) = e.beyond(x) {
                            let push = 0.0018 - d;
                            if push > 0.0 && push < 0.04 { x = rub(x + n * push, old, n, F::default(), push, 0.5) }
                        }
                        continue;
                    }
                    if at[i] == NONE { continue }
                    let t = u.outer[at[i] as usize];
                    let (k, n, _) = off(&u.x, nrm, t, x);
                    // Past an edge of it only what is missing outwards counts, not the way back to the edge.
                    let d = (x - (u.x[t[0] as usize] * k[0] + u.x[t[1] as usize] * k[1] + u.x[t[2] as usize] * k[2])).dot(n);
                    let push = self.gap[i][2].min(0.0022) + u.swell - d;
                    if push > 0.0 && push < 0.03 {
                        x = rub(x + n * push, old, n, F::default(), push, 0.5);
                        if self.mesh.pos.is_empty() { press.borrow_mut().push((at[i], k, n * push)) }
                    }
                }
            }
            let Hit(t) = self.hits[i][kind];
            if t == NONE { continue }
            let limb = w.limb[t as usize];
            let t = w.tris[t as usize];
            let q = t.map(|j| w.was[j as usize].to(w.now[j as usize], u1));
            let k = nearest(x, q[0], q[1], q[2]);
            let at = q[0] * k[0] + q[1] * k[1] + q[2] * k[2];
            let n = (w.nrm[t[0] as usize] * k[0] + w.nrm[t[1] as usize] * k[1] + w.nrm[t[2] as usize] * k[2]).unit();
            let push = self.gap[i][kind] - (x - at).dot(n);
            if push <= 0.0 { continue }
            if kind == 1 && matches!(limb, 1 | 2) {
                // A hand on the cloth presses it in, as far as there is air under it. It neither drags it
                // along nor comes to lie beneath it.
                let way = -n.dot(out);
                if push < 0.03 { x -= out * if way > 0.0 { (push / way.max(0.5)).min(0.012) } else { (0.5 * push).min(0.004) } }
                continue;
            }
            if push < 0.05 && (x - at).len() < 0.05 {
                let ran = { let q0 = t.map(|j| w.was[j as usize].to(w.now[j as usize], u0)); at - (q0[0] * k[0] + q0[1] * k[1] + q0[2] * k[2]) };
                x = rub(x + n * push, old, n, ran, push, 0.45);
            }
        }
        if x.0[1] < floor + 0.003 { x = rub(F([x.0[0], floor + 0.003, x.0[2]]), old, F([0.0, 1.0, 0.0]), F::default(), 0.002, 0.6) }
        x
    }

    /// Takes the small unrest out of it: how far each point has gone is evened out with its neighbours.
    fn iron(&mut self, rounds: usize) {
        let n = self.x.len();
        let mut d: Vec<F> = (0..n).map(|i| self.x[i] - self.s[i]).collect();
        for _ in 0..rounds {
            let (mut sum, mut many) = (vec![F::default(); n], vec![0.0_f32; n]);
            for (a, b, l) in &self.threads {
                let (i, j, k) = (*a as usize, *b as usize, 1.0 / l.max(0.002));
                sum[i] += d[j] * k; many[i] += k; sum[j] += d[i] * k; many[j] += k;
            }
            for i in 0..n { if self.room[i] > 0.0015 && many[i] > 0.0 { d[i] = d[i].to(sum[i] * (1.0 / many[i]), 0.5) } }
        }
        // A hem runs in longer waves than the cloth above it.
        for _ in 0..5 * rounds {
            let old: Vec<F> = self.rim.iter().map(|r| (d[r.1 as usize] + d[r.2 as usize]) * 0.5).collect();
            for (r, m) in self.rim.iter().zip(old) { if self.room[r.0 as usize] > 0.0015 { d[r.0 as usize] = d[r.0 as usize].to(m, 0.5) } }
        }
        for i in 0..n { self.x[i] = self.s[i] + d[i] }
    }

    /// Points of the cloth that have come near each other though they lay apart.
    fn touching(&self) -> Vec<(u32, u32)> {
        let mut pairs = Vec::new();
        let r = self.thick * 1.8;
        let free: Vec<u32> = (0..self.x.len() as u32).filter(|i| self.room[*i as usize] > 0.006).collect();
        let mask = (2 * free.len()).next_power_of_two().max(256) - 1;
        let cell = |p: F| p.0.map(|c| floor(c / r));
        let mut from = vec![0_u32; mask + 2];
        for i in &free { let c = cell(self.x[*i as usize]); from[(Boxes::key(c[0], c[1], c[2]) & mask) + 1] += 1 }
        for k in 0..=mask { from[k + 1] += from[k] }
        let mut ids = vec![0_u32; free.len()];
        let mut fill = from.clone();
        for i in &free { let c = cell(self.x[*i as usize]); let k = Boxes::key(c[0], c[1], c[2]) & mask; ids[fill[k] as usize] = *i; fill[k] += 1 }
        for i in &free {
            let p = self.x[*i as usize];
            let c = cell(p);
            for x in -1..=1 { for y in -1..=1 { for z in -1..=1 {
                let k = Boxes::key(c[0] + x, c[1] + y, c[2] + z) & mask;
                for j in &ids[from[k] as usize..from[k + 1] as usize] {
                    if j <= i { continue }
                    let d = self.x[*j as usize] - p;
                    if d.dot(d) < r * r {
                        let d = self.rest[*j as usize] - self.rest[*i as usize];
                        if d.dot(d) > (1.7 * self.thick).powi(2) { pairs.push((*i, *j)) }
                    }
                }
            } } }
        }
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }
}

/// Takes back part of the way a point has slid along what it touches, which itself went by `ran`.
#[inline]
fn rub(x: F, old: F, n: F, ran: F, push: f32, much: f32) -> F {
    let d = x - old - ran;
    let side = d - n * d.dot(n);
    let l = side.len();
    if l < 1e-9 { x } else { x - side * (much * (push + 0.0004) / l).min(1.0) }
}

/// The outer face of a garment that is nearest to a place, if it is near enough on one side or the other.
fn near_cloth(boxes: &Boxes, pos: &[F], tris: &[[u32; 3]], p: F, far: f32) -> Option<u32> {
    let (mut best, mut out) = (far, None);
    boxes.around(p, far, |t, d2, wide| {
        // A hair more, for what is as near as the best so far is no better.
        let reach = wide + best + 1e-6;
        if d2 > reach * reach { return }
        let q = tris[t as usize].map(|i| pos[i as usize]);
        let k = nearest(p, q[0], q[1], q[2]);
        let l = (p - (q[0] * k[0] + q[1] * k[1] + q[2] * k[2])).len();
        if l < best { (best, out) = (l, Some(t)) }
    });
    out
}

/// A mesh with no edge longer than `most`. Points in one place stay in one place, and with `round`
/// new ones lie on the curve that the old ones stand on.
struct Fine {
    mesh: Mesh,
    /// The two points each new one stands between, in the order they were made.
    between: Vec<(u32, u32)>,
    /// The face of the old mesh that each face is a piece of.
    from: Vec<u32>,
}

/// Splits the edges of a mesh that are longer than `most`.
fn finer(g: &Mesh, most: f64, round: f64) -> Fine {
    let mut between = Vec::new();
    let mut from: Vec<u32> = (0..g.triangles().count() as u32).collect();
    let mut out = g.clone();
    if out.nrm.is_empty() { out.smooth_normals() }
    for _ in 0..4 {
        let pos: Vec<F> = out.pos.iter().map(|p| F::of(*p)).collect();
        let same = joined(&pos, |_| 0);
        let mut way = vec![Vec3::ZERO; out.pos.len()];
        for t in out.triangles() {
            let p = t.map(|i| out.pos[i as usize]);
            let d = (p[1] - p[0]).cross(p[2] - p[0]);
            t.iter().for_each(|i| way[same[*i as usize] as usize] += d);
        }
        way.iter_mut().for_each(|w| *w = w.normalized());
        let tris: Vec<[u32; 3]> = out.triangles().collect();
        let mut mid: HashMap<(u32, u32), u32> = HashMap::new();
        let mut next = Mesh { quads: Vec::new(), ..out.clone() };
        let mut split = |a: u32, b: u32, next: &mut Mesh| -> Option<u32> {
            let (p, q) = (out.pos[a as usize], out.pos[b as usize]);
            if (p - q).len() <= most { return None }
            Some(*mid.entry((a.min(b), a.max(b))).or_insert_with(|| {
                let (a, b) = (a.min(b) as usize, a.max(b) as usize);
                // The same for all points that lie there, in the same order.
                let (sa, sb) = (same[a].min(same[b]) as usize, same[a].max(same[b]) as usize);
                let m = (out.pos[sa] + out.pos[sb]) * 0.5;
                let (na, nb) = (way[sa], way[sb]);
                let curve = if na.dot(nb) > 0.3 { let on = |o: Vec3, n: Vec3| m - n * (m - o).dot(n); (on(out.pos[sa], na) + on(out.pos[sb], nb)) * 0.5 - m } else { Vec3::ZERO };
                between.push((a as u32, b as u32));
                next.pos.push(m + curve * round);
                next.nrm.push((out.nrm[a] + out.nrm[b]).normalized());
                next.uv.push([0, 1].map(|k| 0.5 * (out.uv[a][k] + out.uv[b][k])));
                let mut w: Vec<(u8, f64)> = Vec::new();
                for (id, s) in out.skin[sa].iter().chain(&out.skin[sb]) {
                    if *s > 0.0 { match w.iter_mut().find(|e| e.0 == *id) { Some(e) => e.1 += 0.5 * f64::from(*s), None => w.push((*id, 0.5 * f64::from(*s))) } }
                }
                next.skin.push(crate::body::pack(w));
                next.pos.len() as u32 - 1
            }))
        };
        let mut any = false;
        let mut whence = Vec::with_capacity(2 * from.len());
        for (n, t) in tris.into_iter().enumerate() {
            let m = [split(t[0], t[1], &mut next), split(t[1], t[2], &mut next), split(t[2], t[0], &mut next)];
            any |= m.iter().any(Option::is_some);
            match m {
                [None, None, None] => next.tri(t[0], t[1], t[2]),
                [Some(a), Some(b), Some(c)] => { next.tri(t[0], a, c); next.tri(a, t[1], b); next.tri(c, b, t[2]); next.tri(a, b, c) }
                _ => {
                    // Turn it so that the first edge is split and the last is not.
                    let k = (0..3).find(|k| m[*k].is_some() && m[(k + 2) % 3].is_none()).unwrap_or(0);
                    let (p, m) = ([t[k], t[(k + 1) % 3], t[(k + 2) % 3]], [m[k], m[(k + 1) % 3]]);
                    let a = m[0].unwrap_or(p[0]);
                    match m[1] {
                        None => { next.tri(p[0], a, p[2]); next.tri(a, p[1], p[2]) }
                        Some(b) => { next.tri(a, p[1], b); next.tri(p[0], a, b); next.tri(p[0], b, p[2]) }
                    }
                }
            }
            whence.resize(next.quads.len(), from[n]);
        }
        (out, from) = (next, whence);
        if !any { break }
    }
    Fine { mesh: out, between, from }
}

/// The bones of a stance as three rows each, from a place at rest to where it is.
pub(crate) fn rows(m: &Model, spin: &[M3], at: &[Vec3]) -> Vec<[f32; 12]> {
    m.bones
        .iter()
        .enumerate()
        .map(|(b, bone)| {
            let (s, p) = (&spin[b], bone.at.to_array());
            let t = at[b].to_array();
            let mut o = [0.0_f32; 12];
            for r in 0..3 {
                for c in 0..3 { o[4 * r + c] = s[r][c] as f32 }
                o[4 * r + 3] = (t[r] - (s[r][0] * p[0] + s[r][1] * p[1] + s[r][2] * p[2])) as f32;
            }
            o
        })
        .collect()
}

/// How a figure is dressed for a picture: how long its clothes fall, how fine their nets are, and the wind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drape {
    pub on: bool,
    /// Whether it takes its time however small the picture is, or never; none to go by the size.
    pub fine_always: Option<bool>,
    /// How many folds, against the usual, and how heavy the cloth is.
    pub folds: f64,
    pub weight: f64,
    /// Longest thread in metres.
    pub edge: f64,
    /// Seconds it takes to come into the pose, and to come to rest in it.
    pub time: [f64; 2],
    pub wind: [f64; 3],
    /// Seconds the fine nets have to find their folds.
    pub fine: f64,
    /// How often unrest is ironed out at the end.
    pub iron: usize,
}

impl Default for Drape {
    fn default() -> Self {
        Self { on: true, fine_always: None, folds: 1.0, weight: 1.0, edge: 0.0150, time: [0.5, 1.2], wind: [0.0; 3], fine: 0.30, iron: 1 }
    }
}

/// Lets the clothes of a figure fall as it goes from rest into its pose, and lays them on `shown`.
/// Tells what [`Sim::check`] says of them.
pub fn drape(rest: &Model, skin: &Mesh, pose: &Pose, shown: &mut Model, how: &Drape, feel: &dyn Fn(&str) -> Feel) -> Vec<(&'static str, usize, usize, f32, f32)> {
    laid(rest, skin, pose, shown, how, feel).map_or_else(Vec::new, |s| s.0.check())
}

/// The same, and tells how everything fits.
pub fn fitted(rest: &Model, skin: &Mesh, pose: &Pose, shown: &mut Model, how: &Drape, feel: &dyn Fn(&str) -> Feel) -> Vec<Fit> {
    laid(rest, skin, pose, shown, how, feel).map_or_else(Vec::new, |s| s.1)
}

fn laid(rest: &Model, skin: &Mesh, pose: &Pose, shown: &mut Model, how: &Drape, feel: &dyn Fn(&str) -> Feel) -> Option<(Sim, Vec<Fit>)> {
    let (_, end) = rest.stance(pose);
    // The floor is where the figure stands in the end.
    let low = end.first().copied().unwrap_or(Vec3::ZERO).y - shown.bones.first().map_or(0.0, |b| b.at.y);
    let (sim, mut fits) = fallen(rest, skin, pose, low, how, feel)?;
    for (part, mut g) in sim.pieces(rest) {
        g.pos.iter_mut().for_each(|p| p.y -= low);
        shown.parts[part].mesh = g;
    }
    // The skin that is shown under them may still come through somewhere, though what they fell on does not.
    if let Some(b) = shown.parts.iter_mut().find(|p| p.name == "body") {
        let down = F([0.0, low as f32, 0.0]);
        let at_rest: Vec<F> = rest.parts.iter().find(|p| p.name == "body").map_or_else(Vec::new, |p| p.mesh.pos.iter().map(|p| F::of(*p)).collect());
        let mut x: Vec<F> = b.mesh.pos.iter().map(|p| F::of(*p) + down).collect();
        let nrm: Vec<F> = b.mesh.nrm.iter().map(|n| F::of(*n)).collect();
        if nrm.len() == x.len() && at_rest.len() == x.len() {
            for c in &sim.sheets { c.tuck(&at_rest, &mut x, &nrm) }
            for (p, x) in b.mesh.pos.iter_mut().zip(x) { let q = (x - down).v(); if (q - *p).len() > 1e-5 { *p = q } }
        }
    }
    for (f, c) in fits.iter_mut().zip(&sim.sheets) { f.map = c.of.iter().map(|i| c.tight.get(*i as usize).copied().unwrap_or(0.0)).collect() }
    Some((sim, fits))
}

/// How a garment fits in a pose.
#[derive(Debug, Clone)]
pub struct Fit {
    pub name: &'static str,
    pub part: usize,
    /// How much longer it is drawn than it was cut, where it is drawn most (one part in twenty of it), across
    /// and along, and the pull there in newtons to a metre.
    pub drawn: [f32; 2],
    pub pull: f32,
    /// The bone under the place that is held most tightly, and how tightly: 1 is as much as anybody bears.
    pub at: u8,
    pub tight: f32,
    /// How far it lies off the skin, in metres: half of it is nearer.
    pub off: f32,
    /// How tightly every point of its mesh is held: below 0 it is slack.
    pub map: Vec<f32>,
}

/// How far apart the points of light nets lie, in metres.
const LIGHT: f32 = 0.026;

fn fallen(rest: &Model, skin: &Mesh, pose: &Pose, low: f64, how: &Drape, feel: &dyn Fn(&str) -> Feel) -> Option<(Sim, Vec<Fit>)> {
    if !how.on { return None }
    // First with the nets as they are cut, which is quick, then once more with fine ones.
    let mut sim = Sim::new(rest, &Plan { skin, feel })?;
    let at = |t: f64| {
        let part: Pose = pose.iter().map(|(n, r)| (n.clone(), r.map(|a| a * t))).collect();
        let (spin, at) = rest.stance(&part);
        rows(rest, &spin, &at)
    };
    const FPS: f64 = 60.0;
    let go = (how.time[0] * FPS).round().max(1.0) as usize;
    let stay = (how.time[1] * FPS).round() as usize;
    let world = World { wind: F(how.wind.map(|w| w as f32)), floor: low as f32 };
    // Light nets first: they fall for as long as it takes, and the big folds are theirs.
    let (mut light, holds) = sim.lighter(LIGHT);
    light.world = World { floor: low as f32 - 1.0, ..world };
    light.start(&at(0.0));
    light.gather();
    for f in 1..=go + stay {
        let t = (f as f64 / go as f64).min(1.0);
        if f + 6 > go { light.world = world }
        light.calm = if f > go + stay / 2 { 2.0 } else { 1.0 };
        light.step(&at(t * t * (3.0 - 2.0 * t)), (1.0 / FPS) as f32);
    }
    let fits = light.fits();
    let bones = at(1.0);
    sim.world = world;
    sim.follow(&light, &holds, &bones);
    if how.edge > 0.0 {
        sim = sim.finer(rest, how.edge);
        sim.sheets.iter_mut().for_each(|c| c.laid.clone_from(&c.x));
        // What hangs only has to be kept out of what is under it, once that lies still.
        let frames = (how.fine * FPS) as usize;
        for f in 0..frames {
            sim.hung = f + 2 < frames;
            sim.step(&bones, (1.0 / FPS) as f32);
        }
    }
    sim.finish(how.iron);
    Some((sim, fits))
}

/// The folds that lie in the clothes of a figure when it stands at ease: for each garment its number, a
/// fine net of its outer side at rest, and how high every corner of it stands over the mean of what is
/// around it, in metres.
pub fn folds(rest: &Model, skin: &Mesh, how: &Drape, feel: &dyn Fn(&str) -> Feel) -> Vec<(usize, Mesh, Vec<f32>)> {
    let pose = crate::pose::named("relaxed").unwrap_or_default();
    let (_, end) = rest.stance(&pose);
    let low = end.first().map_or(0.0, |b| b.y) - rest.bones.first().map_or(0.0, |b| b.at.y);
    let Some((sim, _)) = fallen(rest, skin, &pose, low, &Drape { wind: [0.0; 3], iron: 1, edge: if how.edge > 0.0 { how.edge.max(0.018) } else { 0.0 }, ..*how }, feel) else { return Vec::new() };
    sim.sheets
        .iter()
        .map(|c| {
            let way = ways(&c.rest, &c.outer);
            let n = c.rest.len();
            // Back to where it is at rest: the bones that carried it, the other way round.
            let mut z: Vec<f32> = (0..n)
                .map(|i| {
                    let d = (c.x[i] - c.s[i]).0;
                    let mut o = F::default();
                    for (b, w) in c.skin[i] {
                        if w > 0.0 { let m = &sim.bones[b as usize]; o += F([0, 1, 2].map(|k| m[k] * d[0] + m[4 + k] * d[1] + m[8 + k] * d[2])) * w }
                    }
                    o.dot(way[i])
                })
                .collect();
            let mut mean = z.clone();
            for _ in 0..11 {
                let (mut sum, mut many) = (mean.clone(), vec![1.0_f32; n]);
                for (a, b, _) in &c.threads { let (a, b) = (*a as usize, *b as usize); sum[a] += mean[b]; many[a] += 1.0; sum[b] += mean[a]; many[b] += 1.0 }
                mean = sum.iter().zip(many).map(|(s, m)| s / m).collect();
            }
            for (z, m) in z.iter_mut().zip(&mean) { *z = (*z - m).clamp(-0.005, 0.005) }
            let mut g = Mesh { quads: Vec::new(), ..c.mesh.clone() };
            for (t, shell) in c.mesh.triangles().zip(&c.shell) { if *shell { g.tri(t[0], t[1], t[2]) } }
            let z = c.of.iter().map(|i| z[*i as usize]).collect();
            (c.part, g, z)
        })
        .collect()
}

/// How near a belt has to be to hold cloth down, and how far off cloth is free of it.
const HELD: [f32; 2] = [0.010, 0.024];

/// Lays the clothes of a model at rest in their folds, as far as their nets are fine enough for them, for
/// viewers that know nothing of heights. Their normals stay as they are: maps lean them.
pub fn laid_in_folds(m: &mut Model, folds: &[(usize, Mesh, Vec<f32>)]) {
    // Each part of what is sewn on that hangs together, by the first of its points.
    let whole = |g: &Mesh| -> (Vec<F>, Vec<usize>) {
        fn root(of: &mut [u32], mut i: usize) -> usize { while of[i] as usize != i { of[i] = of[of[i] as usize]; i = of[i] as usize } i }
        let pos: Vec<F> = g.pos.iter().map(|p| F::of(*p)).collect();
        let mut of = joined(&pos, |_| 0);
        for t in g.triangles() { let a = root(&mut of, t[0] as usize); for j in [t[1], t[2]] { let b = root(&mut of, j as usize); of[b] = a as u32 } }
        let all = (0..pos.len()).map(|i| root(&mut of, i)).collect();
        (pos, all)
    };
    // A belt or a sash that goes all round stays where it is, and holds down the folds under it.
    let cell = |p: F| p.0.map(|c| floor(c / HELD[1]));
    let mut held: HashMap<[i32; 3], Vec<F>> = HashMap::new();
    let mut sewn: Vec<(usize, Vec<F>, Vec<usize>)> = m.parts.iter().enumerate().filter(|(_, p)| SEWN.contains(&p.name)).map(|(k, p)| { let (pos, of) = whole(&p.mesh); (k, pos, of) }).collect();
    for (_, pos, of) in &mut sewn {
        let mut span: HashMap<usize, [F; 2]> = HashMap::new();
        for (p, r) in pos.iter().zip(of.iter()) { let s = span.entry(*r).or_insert([*p; 2]); for c in 0..3 { s[0].0[c] = s[0].0[c].min(p.0[c]); s[1].0[c] = s[1].0[c].max(p.0[c]) } }
        for (p, r) in pos.iter().zip(of.iter_mut()) {
            let [a, b] = span[r];
            if b.0[0] - a.0[0] > 0.15 && b.0[2] - a.0[2] > 0.12 { held.entry(cell(*p)).or_default().push(*p); *r = usize::MAX }
        }
    }
    let free = |p: F| {
        let c = cell(p);
        let mut near = f32::MAX;
        for i in 0..27 { if let Some(l) = held.get(&[c[0] + i % 3 - 1, c[1] + i / 3 % 3 - 1, c[2] + i / 9 - 1]) { for q in l { near = near.min((*q - p).len()) } } }
        ease(HELD[0], HELD[1], near)
    };
    let mut hosts: Vec<(Vec<F>, Vec<F>)> = Vec::new();
    for (k, _, high) in folds {
        // What hangs swings on bones of its own, and pleats stay as they were pressed.
        if matches!(m.parts[*k].name, "skirt" | "coat_skirt" | "cape" | "apron") { continue }
        let g = &mut m.parts[*k].mesh;
        let old: Vec<F> = g.pos.iter().map(|p| F::of(*p)).collect();
        // Little inwards, or skin would look through.
        let go: Vec<F> = high.iter().zip(&g.nrm).zip(&old).map(|((z, n), p)| { let z = z.clamp(-0.0012, 0.0045); F::of(*n) * if z > 0.0 && !held.is_empty() { z * free(*p) } else { z } }).collect();
        for (p, d) in g.pos.iter_mut().zip(&go) { *p = (F::of(*p) + *d).v() }
        hosts.push((old, go));
    }
    // What is sewn on goes with the cloth under it, each part that hangs together as a whole.
    for (k, pos, of) in sewn {
        let p = &mut m.parts[k];
        let mut most: HashMap<usize, F> = HashMap::new();
        for i in 0..pos.len() {
            let r = of[i];
            if r == usize::MAX { continue }
            let near = hosts.iter().flat_map(|(x, d)| x.iter().zip(d)).map(|(x, d)| (*x - pos[i], *d)).filter(|(x, _)| x.dot(*x) < 0.012 * 0.012).min_by(|a, b| a.0.dot(a.0).total_cmp(&b.0.dot(b.0)));
            let e = most.entry(r).or_default();
            if let Some((_, d)) = near.filter(|(_, d)| d.len() > e.len()) { *e = d }
        }
        for i in 0..pos.len() { let d = most.get(&of[i]).copied().unwrap_or_default(); if d.len() > 1e-6 { p.mesh.pos[i] = (pos[i] + d).v() } }
    }
}
