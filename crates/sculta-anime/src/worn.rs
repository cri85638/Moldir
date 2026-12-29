//! What is worn beside the clothes: hats, bands, ears, horns and jewellery on the head, and gloves,
//! wings and tails on the body. Hats and bands press the hair under them down.

use crate::mesh::Far;
use crate::bend::Bend;
use crate::body::{Figure, HEAD_Z, NECK_Z};
use crate::character::Character;
use crate::cloth::{bow, cord, frilled, ruffle};
use crate::head::{self, Head};
use crate::mesh::{lookup, mix, ramp, spline, spline3, v, Mesh};
use crate::model::{Model, Toon};
use crate::paint::{edge, hash, hex, mix3, noise, times, tint, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

mod beach;
mod limbs;

pub(crate) use limbs::hit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thing {
    Cap,
    Witch,
    Beret,
    Beanie,
    Straw,
    TopHat,
    Crown,
    Santa,
    Band,
    Maid,
    Wreath,
    BigBow,
    Fox,
    Cat,
    Bunny,
    Bear,
    Demon,
    Oni,
    Ram,
    Dragon,
    Unicorn,
    Halo,
    Headphones,
    CatHeadphones,
    Flower,
    Hairpins,
    Drops,
    Hoops,
    Studs,
    Eyepatch,
    Choker,
    BellChoker,
    BowChoker,
    WideChoker,
    Pendant,
    Pearls,
    Gloves,
    Angel,
    Bat,
    Fairy,
    CatTail,
    FoxTail,
    DevilTail,
    DragonTail,
    Sun,
    Bucket,
    Panama,
    Visor,
    SwimCap,
    SwimHood,
    Bandana,
    Shades,
    RoundShades,
    HeartShades,
    CatShades,
    Goggles,
    Snorkel,
    Lei,
    Shells,
    Bracelets,
    Anklet,
    Tote,
    Towel,
    Bag,
}

/// Names of the things, and of the kinds there are of each, the usual one first.
pub const THINGS: [(&str, &[(&str, Thing)]); 23] = [
    ("hat", &[("cap", Thing::Cap), ("witch", Thing::Witch), ("beret", Thing::Beret), ("beanie", Thing::Beanie), ("straw", Thing::Straw), ("top", Thing::TopHat), ("crown", Thing::Crown), ("santa", Thing::Santa), ("sun", Thing::Sun), ("bucket", Thing::Bucket), ("panama", Thing::Panama), ("visor", Thing::Visor), ("swim_cap", Thing::SwimCap), ("swim_hood", Thing::SwimHood), ("bandana", Thing::Bandana)]),
    ("headband", &[("plain", Thing::Band), ("maid", Thing::Maid), ("flowers", Thing::Wreath), ("bow", Thing::BigBow)]),
    ("ears", &[("fox", Thing::Fox), ("cat", Thing::Cat), ("bunny", Thing::Bunny), ("bear", Thing::Bear)]),
    ("horns", &[("demon", Thing::Demon), ("oni", Thing::Oni), ("ram", Thing::Ram), ("dragon", Thing::Dragon), ("unicorn", Thing::Unicorn)]),
    ("halo", &[("plain", Thing::Halo)]),
    ("headphones", &[("plain", Thing::Headphones), ("cat", Thing::CatHeadphones)]),
    ("flower", &[("plain", Thing::Flower)]),
    ("hairpins", &[("plain", Thing::Hairpins)]),
    ("earrings", &[("drops", Thing::Drops), ("hoops", Thing::Hoops), ("studs", Thing::Studs)]),
    ("eyepatch", &[("plain", Thing::Eyepatch)]),
    ("choker", &[("plain", Thing::Choker), ("bell", Thing::BellChoker), ("bow", Thing::BowChoker), ("wide", Thing::WideChoker)]),
    ("necklace", &[("pendant", Thing::Pendant), ("pearls", Thing::Pearls), ("lei", Thing::Lei), ("shells", Thing::Shells)]),
    ("gloves", &[("plain", Thing::Gloves)]),
    ("wings", &[("angel", Thing::Angel), ("bat", Thing::Bat), ("fairy", Thing::Fairy)]),
    ("tail", &[("cat", Thing::CatTail), ("fox", Thing::FoxTail), ("devil", Thing::DevilTail), ("dragon", Thing::DragonTail)]),
    ("sunglasses", &[("classic", Thing::Shades), ("round", Thing::RoundShades), ("heart", Thing::HeartShades), ("cat", Thing::CatShades)]),
    ("goggles", &[("plain", Thing::Goggles)]),
    ("snorkel", &[("plain", Thing::Snorkel)]),
    ("bracelets", &[("plain", Thing::Bracelets)]),
    ("anklet", &[("plain", Thing::Anklet)]),
    ("beach_bag", &[("plain", Thing::Tote)]),
    ("towel", &[("plain", Thing::Towel)]),
    ("waist_bag", &[("plain", Thing::Bag)]),
];

/// Things worn on the head that are older than [`THINGS`].
pub const OLDER: [&str; 3] = ["glasses", "cat_ears", "hair_bow"];

/// Where something worn was moved to by hand: metres, degrees about X, Y and Z, its size, and the bone
/// it goes with instead of the usual one.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub shift: Vec3,
    pub turn: [f64; 3],
    pub size: f64,
    pub bone: Option<String>,
}

impl Default for Place {
    fn default() -> Self {
        Self { shift: Vec3::ZERO, turn: [0.0; 3], size: 1.0, bone: None }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Worn {
    pub what: Thing,
    /// None takes the usual colour, that of the hair for ears and most tails.
    pub color: Option<Rgb>,
    pub trim: Option<Rgb>,
    pub size: f64,
    /// Where gloves end on the arm: 0 shoulder, 1 wrist.
    pub height: f64,
    /// On the character's right instead of the left, for what sits on one side.
    pub right: bool,
    /// Pushed up from the eyes.
    pub up: bool,
}

impl Worn {
    /// Which of [`THINGS`] it is: only one of each is worn.
    pub fn slot(&self) -> usize {
        THINGS.iter().position(|t| t.1.iter().any(|k| k.1 == self.what)).expect("a thing")
    }

    /// Its two colours on somebody with this hair.
    pub fn colors(&self, hair: Rgb) -> [Rgb; 2] {
        let usual = match self.what {
            Thing::Cap => [0x3a4a78, 0xf4f1ea],
            Thing::Witch => [0x3a2f52, 0xb0762e],
            Thing::Beret => [0x9a2f3c, 0x5a1c26],
            Thing::Beanie => [0x5a7a8a, 0xf0ece4],
            Thing::Straw => [0xe6c886, 0xb8303c],
            Thing::TopHat => [0x2a2830, 0x8a2438],
            Thing::Crown => [0xf0c550, 0xc02a40],
            Thing::Santa => [0xc4283a, 0xfaf8f6],
            Thing::Band => [0xd8344a, 0xd8344a],
            Thing::Maid => [0xfbfaf8, 0xfbfaf8],
            Thing::Wreath => [0xf6b8c6, 0xfdf3dc],
            Thing::BigBow => [0xd8344a, 0xd8344a],
            Thing::Demon => [0x3a2a36, 0x8a4a50],
            Thing::Oni => [0xf0e2c8, 0xc8503c],
            Thing::Ram => [0xcdb490, 0x7a5f48],
            Thing::Dragon => [0x5a4a6a, 0xd8c8a0],
            Thing::Unicorn => [0xf8eed8, 0xe0b868],
            Thing::Halo => [0xffe07a, 0xffe07a],
            Thing::Headphones | Thing::CatHeadphones => [0x2c2f3a, 0x4fc6d8],
            Thing::Flower => [0xf48aa6, 0xffe08a],
            Thing::Hairpins => [0xf0c550, 0xd8344a],
            Thing::Drops | Thing::Hoops | Thing::Studs => [0xf0c550, 0x4a90d8],
            Thing::Eyepatch => [0xfafafa, 0xe8e8ee],
            Thing::Choker | Thing::BellChoker | Thing::BowChoker | Thing::WideChoker => [0x2a2630, 0xf0c550],
            Thing::Pendant => [0xf0c550, 0x4a90d8],
            Thing::Pearls => [0xf6efe6, 0xf0c550],
            Thing::Gloves => [0xfafafa, 0xe2e2ea],
            Thing::Angel => [0xfdfdff, 0xd8def0],
            Thing::Bat => [0x3a2a40, 0x7a3a58],
            Thing::Fairy => [0xa8e0f4, 0xf4c0e8],
            Thing::DevilTail => [0x3a2a36, 0x8a2a3c],
            Thing::DragonTail => [0x4f7a5c, 0xe6d6a0],
            Thing::Sun => [0xead6ae, 0xff7566],
            Thing::Bucket => [0x46a06f, 0xfbfcff],
            Thing::Panama => [0xf4ead2, 0x343849],
            Thing::Visor => [0xfbfcff, 0xff7566],
            Thing::SwimCap => [0x86c9ef, 0xfbfcff],
            Thing::SwimHood => [0x2f4178, 0xa997e0],
            Thing::Bandana => [0xdd3f4d, 0xfbfcff],
            Thing::Shades | Thing::CatShades => [0x23232c, 0x3a3550],
            Thing::RoundShades => [0xd9b45a, 0x3a3550],
            Thing::HeartShades => [0xc93a58, 0xe8506a],
            Thing::Goggles => [0x2f4178, 0x86c9ef],
            Thing::Snorkel => [0x23a8a2, 0xffca52],
            Thing::Lei => [0xff7f98, 0xffd45e],
            Thing::Shells => [0xff9fb8, 0x23a8a2],
            Thing::Bracelets => [0x23a8a2, 0xffca52],
            Thing::Anklet => [0x23a8a2, 0xfff4ea],
            Thing::Tote => [0xead6ae, 0x2f4178],
            Thing::Towel => [0xfbfcff, 0xff7566],
            Thing::Bag => [0xff7566, 0x2f4178],
            Thing::Fox | Thing::FoxTail | Thing::Cat | Thing::Bunny | Thing::Bear | Thing::CatTail => {
                let c = self.color.unwrap_or(hair);
                let light = matches!(self.what, Thing::Fox | Thing::FoxTail);
                return [c, self.trim.unwrap_or(if light { [0.985, 0.960, 0.925] } else { [0.96, 0.72, 0.70] })];
            }
        };
        [self.color.unwrap_or(hex(usual[0])), self.trim.unwrap_or(hex(usual[1]))]
    }
}

/// The ball that hair lies round, in head heights: its middle and half its size.
const MID: [f64; 3] = [0.0, 0.60, -0.335];
const HALF: [f64; 3] = [0.425, 0.475, 0.475];

fn mid() -> Vec3 {
    v(MID[0], MID[1], MID[2])
}

/// How far out a place lies, 1 on the ball.
fn far(p: Vec3) -> f64 {
    let d = p - mid();
    v(d.x / HALF[0], d.y / HALF[1], d.z / HALF[2]).len()
}

/// A place on the ball `k` times as large: `a` round from the front to the left, `up` over its middle.
fn ball(a: f64, up: f64, k: f64) -> Vec3 {
    let (s, c) = up.sin_cos();
    mid() + v(HALF[0] * k * c * a.sin(), HALF[1] * k * s, HALF[2] * k * c * a.cos())
}

/// Straight out from the ball.
fn away(p: Vec3) -> Vec3 {
    let d = p - mid();
    v(d.x / HALF[0].powi(2), d.y / HALF[1].powi(2), d.z / HALF[2].powi(2)).normalized()
}

/// The plane a hat sits in: its height over the middle of the ball, how it falls to the back, and to
/// one side.
#[derive(Clone, Copy)]
struct Seat {
    y: f64,
    slope: f64,
    tilt: f64,
}

impl Seat {
    fn above(&self, p: Vec3) -> f64 {
        p.y - self.y - self.slope * (p.z - MID[2]) - self.tilt * p.x
    }

    /// Height over the middle of the ball at which it meets the plane.
    fn rim(&self, a: f64, k: f64) -> f64 {
        let (mut lo, mut hi) = (-1.3, 0.5 * PI);
        for _ in 0..30 {
            let m = 0.5 * (lo + hi);
            if self.above(ball(a, m, k)) < 0.0 { lo = m } else { hi = m }
        }
        0.5 * (lo + hi)
    }
}

/// What a thing does to the hair under it: how far out it may lie in which place.
pub(crate) struct Press(Vec<(Thing, f64)>);

fn seat(what: Thing) -> Option<(Seat, f64)> {
    Some(match what {
        Thing::Cap => (Seat { y: 0.715, slope: 0.21, tilt: 0.0 }, 1.09),
        Thing::Witch => (Seat { y: 0.745, slope: 0.17, tilt: 0.0 }, 1.08),
        Thing::Beret => (Seat { y: 0.800, slope: 0.20, tilt: 0.10 }, 1.08),
        Thing::Beanie => (Seat { y: 0.690, slope: 0.17, tilt: 0.0 }, 1.10),
        Thing::Straw => (Seat { y: 0.745, slope: 0.15, tilt: 0.0 }, 1.08),
        Thing::TopHat => (Seat { y: 0.780, slope: 0.13, tilt: 0.0 }, 1.07),
        Thing::Santa => (Seat { y: 0.735, slope: 0.18, tilt: 0.0 }, 1.09),
        Thing::Sun => (Seat { y: 0.750, slope: 0.17, tilt: 0.0 }, 1.08),
        Thing::Panama => (Seat { y: 0.745, slope: 0.12, tilt: 0.0 }, 1.08),
        Thing::Bucket => (Seat { y: 0.720, slope: 0.15, tilt: 0.0 }, 1.09),
        Thing::Visor => (Seat { y: 0.735, slope: 0.24, tilt: 0.0 }, 1.08),
        Thing::SwimHood => (Seat { y: 0.545, slope: 0.36, tilt: 0.0 }, 1.0),
        Thing::SwimCap => (Seat { y: 0.545, slope: 0.36, tilt: 0.0 }, 1.0),
        Thing::Bandana => (Seat { y: 0.690, slope: 0.40, tilt: 0.0 }, 1.08),
        _ => return None,
    })
}

/// How far a headband lies in front of the middle, by the way over the head.
fn arc(t: f64, k: f64, front: f64) -> Vec3 {
    let z = front * t.cos().max(0.0);
    let c = (1.0 - (z / (HALF[2] * k)).powi(2)).sqrt();
    mid() + v(HALF[0] * k * c * t.sin(), HALF[1] * k * c * t.cos(), z)
}

impl Press {
    /// How many bones all of it brings.
    pub(crate) fn bones(all: &[Worn]) -> usize {
        all.iter().map(|e| match THINGS[e.slot()].0 { "wings" => 6, "tail" => 7, _ => 0 }).sum()
    }

    pub(crate) fn new(all: &[Worn]) -> Self {
        Self(all.iter().map(|e| (e.what, e.size)).collect())
    }

    /// Where a place in the hair goes. A `tail` that hangs beside the head only goes under hats.
    pub(crate) fn at(&self, p: Vec3, tail: bool) -> Vec3 {
        self.0.iter().filter(|w| !tail || seat(w.0).is_some()).fold(p, |p, (what, _)| {
            // Everything further out than most of the skull comes nearer, the order stays.
            let under = |p: Vec3, own: f64, most: f64| {
                let r = far(p);
                if own <= 0.0 || r < 0.86 {
                    return p;
                }
                let to = 0.86 + (most - 0.86) * (1.0 - (-(r - 0.86) / (most - 0.86)).exp());
                p.lerp(mid() + (p - mid()) * (to / r), own)
            };
            if *what == Thing::Visor {
                // Only a band: what is above it stays.
                let (s, k) = seat(*what).expect("a seat");
                let up = s.above(p);
                return under(p, ramp(-0.10, 0.0, up) * ramp(0.30, 0.14, up), k - 0.030);
            }
            if let Some((s, k)) = seat(*what) {
                return under(p, ramp(-0.10, 0.0, s.above(p)), k - 0.035);
            }
            match what {
                Thing::Band | Thing::Maid | Thing::BigBow | Thing::Headphones | Thing::CatHeadphones => {
                    let phones = matches!(what, Thing::Headphones | Thing::CatHeadphones);
                    let front = if phones { 0.02 } else { 0.13 };
                    let d = p - mid();
                    let t = (d.x / HALF[0]).atan2(d.y / HALF[1]);
                    let off = (d.z - front * t.cos().max(0.0)).abs();
                    let p = if t.abs() < 1.9 { under(p, ramp(0.085, 0.030, off), if phones { 1.13 } else { 1.10 }) } else { p };
                    if !phones {
                        return p;
                    }
                    // Beside the cups it lies flat.
                    let own = ramp(0.24, 0.17, (p.y - 0.42).far(p.z + 0.30));
                    let x = p.x.abs();
                    v(p.x.signum() * mix(x, x.min(0.385 + 0.2 * (x - 0.385).clamp(0.0, 0.1)), own), p.y, p.z)
                }
                _ => p,
            }
        })
    }
}

/// A round body along a line; `r` gives half its width and depth, seen with `up` as its depth.
fn round(path: &[Vec3], up: Vec3, n: usize, r: impl Fn(f64) -> [f64; 2]) -> Mesh {
    let last = path.len() - 1;
    let mut w = up;
    let rings: Vec<Vec<Vec3>> = (0..=last)
        .map(|i| {
            let along = (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalized();
            w = (w - along * w.dot(along)).normalized();
            let u = w.cross(along);
            let [a, b] = r(i as f64 / last as f64);
            (0..n).map(|k| { let (s, c) = (k as f64 / n as f64 * 2.0 * PI).sin_cos(); path[i] + u * (a * c) + w * (b * s) }).collect()
        })
        .collect();
    crate::mesh::tube(&rings, |u, j| [u as f32, (j as f64 / last as f64) as f32], true, true)
}

/// Places along a smooth line through a few.
fn line(pts: &[[f64; 3]], n: usize) -> Vec<Vec3> {
    let p: Vec<Vec3> = pts.iter().map(|p| v(p[0], p[1], p[2])).collect();
    (0..=n).map(|i| spline3(&p, i as f64 / n as f64 * (p.len() - 1) as f64)).collect()
}

fn sphere(at: Vec3, r: f64, bumps: f64) -> Mesh {
    let (nj, ni) = (10, 16);
    let rings: Vec<Vec<Vec3>> = (1..nj)
        .map(|j| {
            let (s, c) = (PI * f64::from(j) / f64::from(nj)).sin_cos();
            (0..ni)
                .map(|i| {
                    let (x, z) = (2.0 * PI * f64::from(i) / f64::from(ni)).sin_cos();
                    at + v(s * x, -c, s * z) * (r * (1.0 + bumps * (hash(i64::from(i * 31 + j * 7)) - 0.5)))
                })
                .collect()
        })
        .collect();
    crate::mesh::tube(&rings, |u, j| [u as f32, (j + 1) as f32 / nj as f32], true, true)
}

/// Rows round the head joined into a skin with a fan on the last one.
fn shell(rows: &[Vec<Vec3>], close: bool, uv: impl Fn(f64, f64) -> [f32; 2]) -> Mesh {
    let (nj, ni) = (rows.len() as f64 - 1.0, rows[0].len() as f64 - 1.0);
    let mut m = Mesh::grid(rows, |j, i| uv(i as f64 / ni, j as f64 / nj));
    if close {
        let from = (rows.len() - 1) * rows[0].len();
        let ring: Vec<u32> = (0..rows[0].len() - 1).map(|i| (from + i) as u32).collect();
        m.cap(&ring, uv(0.5, 1.0));
    }
    m
}

const ROUND: i32 = 48;

fn turns() -> impl Iterator<Item = f64> + Clone {
    (0..=ROUND).map(|i| (f64::from(i) / f64::from(ROUND) - 0.5) * 2.0 * PI)
}

fn same(u: f64, w: f64) -> [f32; 2] {
    [u as f32, w as f32]
}

type Bit = (&'static str, Mesh, Image);

/// The brim of a hat: from the edge `rim(a)` outwards by `wide`, raised by `lift(a, how far out)`.
fn brim(rim: &dyn Fn(f64) -> Vec3, wide: f64, lift: impl Fn(f64, f64) -> f64) -> Mesh {
    let rows: Vec<Vec<Vec3>> = (0..=6)
        .map(|j| {
            let t = 1.0 - f64::from(j) / 6.0;
            turns()
                .map(|a| {
                    let p = rim(a);
                    let d = v(p.x, 0.0, p.z - MID[2]).normalized();
                    // It goes on in its own plane.
                    let along = (rim(a + 0.05) - rim(a - 0.05)).normalized();
                    let up = along.cross(d);
                    let up = if up.y < 0.0 { up * -1.0 } else { up };
                    let d = (d - up * d.dot(up)).normalized();
                    p + d * (wide * t) + Vec3::Y * lift(a, t)
                })
                .collect()
        })
        .collect();
    let mut m = Mesh::grid(&rows, |j, i| [i as f32 / ROUND as f32, 1.0 - j as f32 / 6.0]);
    m.thicken(0.014);
    m
}

/// Rings along a bent line, each as wide as `r` says of the edge the hat begins with.
fn tower(rim: &dyn Fn(f64) -> Vec3, path: &[Vec3], r: &dyn Fn(f64) -> f64, from: f64, to: f64, n: usize, grow: f64) -> Vec<Vec<Vec3>> {
    let first = path[0];
    let last = (path.len() - 1) as f64;
    let base: Vec<Vec3> = turns().map(|a| rim(a) - first).collect();
    (0..=n)
        .map(|j| {
            let t = mix(from, to, j as f64 / n as f64);
            let c = spline3(path, t * last);
            let along = (spline3(path, (t * last + 0.05).min(last)) - spline3(path, (t * last - 0.05).max(0.0))).normalized();
            let along = Vec3::Y.lerp(along, ramp(0.0, 0.25, t)).normalized();
            // Turned from upright to the way of the line.
            let (axis, cos) = (Vec3::Y.cross(along), along.y.clamp(-1.0, 1.0));
            let turned = |p: Vec3| if axis.len() < 1e-9 { p } else { let k = axis.normalized(); let s = axis.len(); p * cos + k.cross(p) * s + k * (k.dot(p) * (1.0 - cos)) };
            base.iter().map(|b| c + turned(v(b.x, b.y * (1.0 - ramp(0.0, 0.3, t)), b.z) * r(t) * (1.0 + grow))).collect()
        })
        .collect()
}

fn hat(e: &Worn, colors: [Rgb; 2]) -> Vec<Bit> {
    let [c, trim] = colors;
    let (s, k) = seat(e.what).expect("a hat");
    let dark = |c: Rgb| tint(c, [0.80, 0.77, 0.88]);
    let rim = |a: f64| ball(a, s.rim(a, k), k);
    let dome = |a: f64, t: f64, k: f64| { let low = s.rim(a, k); ball(a, mix(low, 0.5 * PI, t), k) };
    let mut out: Vec<Bit> = Vec::new();
    match e.what {
        Thing::Cap => {
            let mut rows: Vec<Vec<Vec3>> = vec![turns().map(|a| dome(a, 0.03, k - 0.05)).collect()];
            rows.extend((0..=11).map(|j| { let t = f64::from(j) / 11.0 * 0.965; turns().map(|a| dome(a, t, k + 0.015 * (PI * t).sin())).collect() }));
            let mut m = shell(&rows, true, |u, w| same(u, (w * 12.0 - 1.0).max(0.0) / 11.0));
            m.append(&sphere(ball(0.0, 0.5 * PI, k + 0.01), 0.030, 0.0));
            let ink = times(c, 0.5);
            out.push(("hat", m, Image::paint(1024, 512, |u, w| {
                let mut p = c;
                // Six panels, a band inside the edge, and a star in front.
                let a = ((u - 0.5) * 6.0).rem_euclid(1.0) - 0.5;
                p = mix3(p, ink, 0.75 * edge((a.abs() - 0.5).abs() * 0.45 * (1.0 - w).max(0.15) - 0.0012, 0.004));
                p = mix3(p, dark(c), 0.8 * edge((w - 0.055).abs() - 0.003, 0.004));
                let q = [(u - 0.5) * 2.55, (w - 0.40) * 0.80];
                let (r, t) = (q[0].far(q[1]), q[0].atan2(q[1]));
                let star = (t.rem_euclid(PI * 0.4) / (PI * 0.4) - 0.5).abs() * 2.0;
                mix3(p, trim, edge(r - mix(0.042, 0.105, star.raised(1.5)), 0.006))
            })));
            let rows: Vec<Vec<Vec3>> = (0..=7)
                .map(|j| {
                    let t = 1.0 - f64::from(j) / 7.0;
                    (0..=28)
                        .map(|i| {
                            let x = f64::from(i) / 14.0 - 1.0;
                            let p = dome(x * 1.12, 0.03, k - 0.012);
                            let long = 0.37 * e.size * (1.0 - x.abs().raised(2.4)).max(0.0).raised(0.62);
                            p + v(0.10 * x * t, -0.17 * long * t - 0.055 * x * x * t * t, long * t)
                        })
                        .collect()
                })
                .collect();
            let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 28.0, 1.0 - j as f32 / 7.0]);
            m.thicken(0.016);
            out.push(("hat_brim", m, Image::paint(256, 128, |_, w| mix3(trim, dark(trim), 0.7 * edge(((w * 7.0).fract() - 0.5).abs() - 0.05, 0.08)))));
        }
        Thing::Witch | Thing::Santa => {
            let witch = e.what == Thing::Witch;
            let base = v(0.0, s.y, MID[2]);
            let up = e.size;
            let path: Vec<Vec3> = if witch {
                [[0.0, 0.0, 0.0], [0.0, 0.34, -0.02], [0.02, 0.66, -0.08], [0.09, 0.93, -0.20], [0.24, 1.05, -0.36]].iter().map(|p| base + v(p[0], p[1], p[2]) * up).collect()
            } else {
                [[0.0, 0.0, 0.0], [0.02, 0.32, -0.02], [0.16, 0.50, -0.06], [0.36, 0.44, -0.10], [0.52, 0.20, -0.10]].iter().map(|p| base + v(p[0], p[1], p[2]) * up).collect()
            };
            let width: &[[f64; 2]] = if witch { &[[0.0, 1.0], [0.25, 0.80], [0.5, 0.50], [0.75, 0.255], [1.0, 0.030]] } else { &[[0.0, 1.0], [0.25, 0.86], [0.5, 0.56], [0.75, 0.33], [1.0, 0.09]] };
            let r = |t: f64| lookup(width, t)[1] * (1.0 + 0.045 * (t * 26.0).sin() * ramp(0.28, 0.5, t));
            let m = shell(&tower(&rim, &path, &r, 0.0, 1.0, 26, 0.0), true, same);
            out.push(("hat", m, Image::paint(512, 512, |u, w| {
                let f = noise(u * 9.0 + 3.0 * w, 5) * 0.6 + noise(u * 23.0 + w * 5.0, 9) * 0.4;
                mix3(c, dark(c), 0.9 * ramp(0.62, 0.72, f) * ramp(0.10, 0.25, w))
            })));
            if witch {
                let m = brim(&|a| rim(a), 0.50 * e.size, |a, t| t * t * (0.050 * (2.0 * a + 0.5).cos() + 0.030 * (3.0 * a + 2.0).sin() - 0.075));
                out.push(("hat_brim", m, Image::paint(512, 128, |u, w| mix3(mix3(c, dark(c), 0.8 * edge((w - 0.93).abs() - 0.008, 0.01)), dark(c), 0.6 * ramp(0.60, 0.72, noise(u * 17.0, 21)) * ramp(0.2, 0.6, w)))));
                let rows = tower(&rim, &path, &r, 0.010, 0.155, 4, 0.022);
                out.push(("hat_band", shell(&rows, false, same), Image::flat(trim)));
                // The buckle in front.
                let mid = tower(&rim, &path, &r, 0.080, 0.081, 1, 0.045)[0][ROUND as usize / 2];
                let path: Vec<Vec3> = (0..=24)
                    .map(|i| {
                        let (sn, cs) = (2.0 * PI * f64::from(i) / 24.0).sin_cos();
                        let soft = |x: f64| x.signum() * x.abs().raised(0.45);
                        let (x, y) = (0.085 * soft(sn), 0.068 * soft(cs));
                        mid + v(x, y, -0.9 * x * x - 0.30 * y)
                    })
                    .collect();
                out.push(("hat_buckle", cord(&path, |_| 0.0125), Image::flat(hex(0xf0c550))));
            } else {
                let path: Vec<Vec3> = turns().map(|a| dome(a, 0.03, k + 0.02)).collect();
                let mut m = round(&path, Vec3::Y, 12, |t| [0.062 * (1.0 + 0.12 * (hash((t * 48.0) as i64 % 48) - 0.5)); 2]);
                m.append(&sphere(base + v(0.53, 0.13, -0.10) * up, 0.085, 0.10));
                out.push(("hat_band", m, Image::flat(trim)));
            }
        }
        Thing::Straw | Thing::TopHat => {
            let straw = e.what == Thing::Straw;
            let base = v(0.0, s.y, MID[2]);
            let tall = if straw { 0.43 } else { 0.36 + 0.26 * e.size };
            let path: Vec<Vec3> = [0.0, 0.25, 0.5, 0.75, 1.0].iter().map(|t| base + v(0.0, tall * t, -0.02 * t)).collect();
            let r = |t: f64| if straw { lookup(&[[0.0, 1.0], [0.55, 0.985], [0.80, 0.93], [0.93, 0.80], [1.0, 0.55]], t)[1] } else { mix(lookup(&[[0.0, 1.0], [0.4, 0.965], [0.7, 0.985], [1.0, 1.06]], t)[1], 0.86, ramp(0.975, 1.0, t)) };
            let mut rows = tower(&rim, &path, &r, 0.0, 0.97, 12, 0.0);
            rows.extend(tower(&rim, &path, &r, 0.985, 1.0, 2, 0.0));
            let weave = |u: f64, w: f64, rows: f64| {
                let ring = (w * rows).fract();
                let tick = ((u * 90.0 + 0.5 * (w * rows).floor()).fract() - 0.5).abs();
                mix3(mix3(c, times(c, 0.80), 0.8 * edge(0.42 - (ring - 0.5).abs(), 0.08)), times(c, 0.88), 0.7 * edge(tick - 0.10, 0.10))
            };
            out.push(("hat", shell(&rows, true, same), if straw { Image::paint(1024, 512, |u, w| weave(u, w, 13.0)) } else { Image::paint(256, 256, |u, _| mix3(c, dark(c), 0.6 * edge((u - 0.72).abs() - 0.05, 0.06))) }));
            let m = if straw { brim(&|a| rim(a), 0.42 * e.size, |a, t| t * t * (0.045 * (3.0 * a + 0.7).cos() - 0.045)) } else { brim(&|a| rim(a), 0.20 * e.size, |a, t| 0.10 * t * t * a.sin().powi(2)) };
            out.push(("hat_brim", m, if straw { Image::paint(1024, 256, |u, w| weave(u * 1.6, w, 8.0)) } else { Image::flat(c) }));
            let m = shell(&tower(&rim, &path, &r, 0.015, if straw { 0.30 } else { 0.22 }, 4, 0.020), false, same);
            out.push(("hat_band", m, Image::flat(trim)));
            if straw {
                // Its ends hang behind at the side.
                let at = tower(&rim, &path, &r, 0.15, 0.16, 1, 0.05)[0][ROUND as usize - 9];
                let mut m = bow(Vec3::ZERO, 0.13 * e.size);
                let z = v(at.x, 0.0, at.z - MID[2]).normalized();
                let x = Vec3::Y.cross(z);
                m = m.mapped(|p| at + x * p.x + Vec3::Y * p.y + z * p.z);
                out.push(("hat_bow", m, Image::flat(trim)));
            }
        }
        Thing::Beret => {
            const R: [[f64; 4]; 8] = [[0.0, 1.0, 0.0, 0.0], [0.12, 1.15, 0.010, 0.05], [0.28, 1.27, 0.065, 0.20], [0.45, 1.29, 0.145, 0.42], [0.62, 1.18, 0.225, 0.66], [0.80, 0.86, 0.295, 0.86], [0.93, 0.42, 0.330, 0.97], [1.0, 0.12, 0.340, 1.0]];
            let mut rows: Vec<Vec<Vec3>> = vec![turns().map(|a| dome(a, 0.05, k - 0.05)).collect()];
            rows.extend((0..=16).map(|j| {
                let [_, r, y, lean] = lookup(&R, f64::from(j) / 16.0);
                turns()
                    .map(|a| {
                        let p = rim(a);
                        let own = 1.0 + (r - 1.0) * mix(1.0, e.size, ramp(0.0, 0.3, r));
                        let sag = 0.020 * (3.0 * a + 1.0).sin() * ramp(0.0, 0.5, y / 0.340) * ramp(1.0, 0.5, y / 0.340);
                        // The crown lies level, however the edge sits.
                        v(p.x * own + 0.10 * lean, mix(p.y, p.y.max(s.y + 0.015), ramp(0.10, 0.28, y)) + y * e.size + sag - 0.045 * lean * ramp(-0.3, 0.5, p.x), MID[2] + (p.z - MID[2]) * own - 0.055 * lean)
                    })
                    .collect()
            }));
            let top = rows[rows.len() - 1].iter().fold(Vec3::ZERO, |a, p| a + *p) / rows[0].len() as f64;
            let mut m = shell(&rows, true, same);
            m.append(&round(&line(&[[0.0, -0.01, 0.0], [0.005, 0.03, 0.004], [0.016, 0.062, 0.006]], 5), Vec3::Z, 8, |t| [mix(0.016, 0.009, t); 2]).mapped(|p| p + top));
            out.push(("hat", m, Image::paint(256, 256, |u, w| mix3(c, dark(c), 0.8 * ramp(0.60, 0.72, noise(u * 7.0 + 2.0 * w, 5)) * ramp(0.05, 0.2, w)))));
            let path: Vec<Vec3> = turns().map(|a| dome(a, 0.02, k + 0.004)).collect();
            out.push(("hat_band", round(&path, Vec3::Y, 10, |_| [0.017; 2]), Image::flat(trim)));
        }
        Thing::Beanie => {
            let knit = |a: f64| 1.0 + 0.010 * (36.0 * a).cos();
            let around: Vec<f64> = (0..=144).map(|i| (f64::from(i) / 144.0 - 0.5) * 2.0 * PI).collect();
            let rows: Vec<Vec<Vec3>> = (0..=11).map(|j| { let t = f64::from(j) / 11.0 * 0.965; around.iter().map(|a| { let p = dome(*a, t, k + 0.05 * (PI * t).sin() * e.size); mid() + (p - mid()) * mix(knit(*a), 1.0, t) }).collect() }).collect();
            let ribs = |c: Rgb| Image::paint(1024, 128, move |u, w| mix3(c, dark(c), 0.85 * ramp(0.35, 0.95, -(u * 36.0 * 2.0 * PI).cos()) * ramp(1.0, 0.75, w)));
            let mut m = shell(&rows, true, same);
            if e.size > 0.75 {
                m.append(&Mesh::default());
            }
            out.push(("hat", m, ribs(c)));
            let cuff: Vec<Vec<Vec3>> = [(0.02, -0.02), (-0.02, 0.035), (0.03, 0.055), (0.16, 0.060), (0.215, 0.045), (0.225, -0.01)].iter().map(|(t, g)| around.iter().map(|a| { let p = dome(*a, *t, k + g); mid() + (p - mid()) * knit(*a) }).collect()).collect();
            out.push(("hat_brim", shell(&cuff, false, |u, w| same(u, 0.6 * w)), ribs(times(c, 0.90))));
            out.push(("hat_band", sphere(ball(0.0, 0.5 * PI, k + 0.05 * e.size) + v(0.0, 0.075, 0.0), 0.115 * e.size, 0.16), Image::flat(trim)));
        }
        _ => {}
    }
    out
}

impl Character {
    /// Hair as it lies in the end, in head heights.
    fn locks(&self, m: &Model, fig: &Figure) -> Vec<Vec3> {
        m.parts.iter().find(|p| p.name == "hair").map_or(Vec::new(), |p| p.mesh.pos.iter().map(|p| v(p.x / fig.head, (p.y - fig.chin) / fig.head, (p.z - fig.g(HEAD_Z)) / fig.head - NECK_Z)).collect())
    }

    /// Everything of [`Character::extras`] that is not gloves.
    pub(crate) fn worn(&self, m: &mut Model, fig: &Figure, line: f64) {
        if self.extras.iter().all(|e| e.what == Thing::Gloves) {
            return;
        }
        let locks = self.locks(m, fig);
        // How far out the hair reaches in a direction, without the odd lock that stands off.
        let out = |a: f64, up: f64| -> f64 {
            let d = (ball(a, up, 1.0) - mid()).normalized();
            let mut r: Vec<f64> = locks.iter().filter(|p| (**p - mid()).normalized().dot(d) > 0.985).map(|p| far(*p)).collect();
            r.sort_by(f64::total_cmp);
            if r.is_empty() { 0.92 } else { r[(r.len() - 1) * 9 / 10].clamp(0.90, 1.35) }
        };
        // The same all the way over the head, drawn even: how far out a band lies there.
        let over = |front: f64| -> Vec<f64> {
            let raw: Vec<f64> = (0..=24).map(|i| { let p = arc((f64::from(i) / 12.0 - 1.0) * 1.8, 1.0, front) - mid(); out(p.x.atan2(p.z * HALF[0] / HALF[2]), (p.y / HALF[1]).clamp(-1.0, 1.0).asin()) }).collect();
            (0..raw.len()).map(|i| { let near: Vec<f64> = (0..raw.len()).filter(|j| i.abs_diff(*j) <= 3).map(|j| raw[j]).collect(); near.iter().sum::<f64>() / near.len() as f64 * 0.5 + near.iter().copied().fold(0.0, f64::max) * 0.5 }).collect()
        };
        let at_band = |k: &[f64], t: f64| { let x = ((t / 1.8 + 1.0) * 12.0).clamp(0.0, 23.999); let i = x as usize; mix(k[i], k[i + 1], x - i as f64) };
        let bend = Bend::new(&self.face);
        let bone = |m: &Model, n: &str| m.bones.iter().position(|b| b.name == n).expect("humanoid bone");
        let head_bone = bone(m, "head") as u8;
        for e in &self.extras {
            let from = (m.parts.len(), m.bones.len());
            let [c, trim] = e.colors(self.hair.color);
            let side = if e.right { -1.0 } else { 1.0 };
            // What goes along with the hair when a head is changed, and what has its place already.
            let mut bits: Vec<Bit> = Vec::new();
            let mut placed: Vec<Bit> = Vec::new();
            match e.what {
                Thing::Cap | Thing::Witch | Thing::Beret | Thing::Beanie | Thing::Straw | Thing::TopHat | Thing::Santa => bits = hat(e, [c, trim]),
                Thing::Sun | Thing::Bucket | Thing::Panama | Thing::Visor | Thing::SwimCap | Thing::SwimHood | Thing::Bandana => bits = beach::hat(e, [c, trim]),
                Thing::Shades | Thing::RoundShades | Thing::HeartShades | Thing::CatShades | Thing::Goggles | Thing::Snorkel => placed = self.before_the_eyes(e, [c, trim], &bend, &out),
                Thing::Crown => {
                    // A small one sits to one side.
                    let small = e.size < 0.8;
                    let (a, up) = if small { (0.75 * side, 1.02) } else { (0.0, 0.5 * PI) };
                    let r = 0.285 * e.size;
                    let k = out(a, up);
                    let at = ball(a, up, k);
                    let n = away(at);
                    let at = at - n * (0.5 * k - ((0.5 * k).powi(2) - r * r).max(0.0).sqrt() + 0.012);
                    let x = if small { Vec3::Z.cross(n).normalized() * -1.0 } else { Vec3::X };
                    let x = (x - n * x.dot(n)).normalized();
                    let z = x.cross(n);
                    let place = |p: Vec3| at + x * p.x + n * p.y + z * p.z;
                    let many = 8.0;
                    let high = |a: f64| { let q = ((a / (2.0 * PI) * many).rem_euclid(1.0) - 0.5).abs() * 2.0; r * mix(0.42, 1.02, (1.0 - q).raised(1.3)) };
                    let around: Vec<f64> = (0..=96).map(|i| (f64::from(i) / 96.0 - 0.5) * 2.0 * PI).collect();
                    let rows: Vec<Vec<Vec3>> = [0.0, 0.12, 0.30, 0.65, 1.0].iter().map(|t| around.iter().map(|a| { let y = t * high(*a); let w = r * (1.0 + 0.16 * y / r + if *t < 0.2 { 0.035 } else { 0.0 }); place(v(w * a.sin(), y, w * a.cos())) }).collect()).collect();
                    let mut m = shell(&rows, false, same);
                    m.thicken(0.05 * r);
                    let mut gems = Mesh::default();
                    for i in 0..8 {
                        let a = (f64::from(i) + 0.5) / many * 2.0 * PI;
                        let w = r * (1.0 + 0.16 * 1.02);
                        m.append(&sphere(place(v(w * a.sin(), high(a) + 0.05 * r, w * a.cos())), 0.085 * r, 0.0));
                        gems.append(&sphere(place(v(1.06 * r * a.sin(), 0.30 * r, 1.06 * r * a.cos())), 0.105 * r, 0.0));
                    }
                    bits.push(("hat", m, Image::paint(64, 64, |_, w| mix3(c, times(c, 0.70), 0.8 * edge((w - 0.25).abs() - 0.02, 0.04)))));
                    bits.push(("hat_band", gems, Image::flat(trim)));
                }
                Thing::Band | Thing::Maid | Thing::BigBow => {
                    let maid = e.what == Thing::Maid;
                    let half = if maid { 0.036 } else { 0.036 * e.size };
                    let hair = over(0.13);
                    // Its ends go in under the hair behind the ears.
                    let k = |t: f64| at_band(&hair, t) + if maid { 0.022 } else { 0.030 } - 0.20 * ramp(1.40, 1.78, t.abs());
                    let rows: Vec<Vec<Vec3>> = [-1.0, -0.5, 0.5, 1.0].iter().map(|j| (0..=44).map(|i| { let t = (f64::from(i) / 22.0 - 1.0) * 1.78; arc(t, k(t) - 0.012 * j * j, 0.13) - Vec3::Z * (j * half * ramp(1.78, 1.45, t.abs()).max(0.35)) }).collect()).collect();
                    let mut m = shell(&rows, false, same);
                    m.thicken(0.018);
                    bits.push(("headband", m, Image::flat(c)));
                    if maid {
                        // The ruffle stands up from it and leans a little to the front.
                        let seam: Vec<[Vec3; 3]> = (0..=60).rev().map(|i| { let t = (f64::from(i) / 30.0 - 1.0) * 1.35; let p = arc(t, k(t) - 0.006, 0.13); let n = away(p); [p, (n + Vec3::Z * 0.45).normalized(), (Vec3::Z - n * n.z).normalized()] }).collect();
                        bits.push(("ruffled_band", ruffle(&seam, 0.135 * e.size, 0.115, 0.030), frilled(trim)));
                        // Ribbon ends behind the ears.
                    }
                    if e.what == Thing::BigBow {
                        let p = arc(0.42 * side, k(0.42) + 0.02, 0.13);
                        let y = away(p);
                        let z = (Vec3::Z - y * y.z).normalized();
                        let x = y.cross(z);
                        let y = (y + z * 0.15).normalized();
                        bits.push(("hat_bow", bow(Vec3::ZERO, 0.30 * e.size).mapped(|q| p + y * (0.09 * e.size) + x * q.x + y * q.y + z * q.z), Image::flat(trim)));
                    }
                }
                Thing::Wreath => {
                    let s = Seat { y: 0.905, slope: 0.20, tilt: 0.0 };
                    let mut petals = [Mesh::default(), Mesh::default(), Mesh::default()];
                    let mut hearts = Mesh::default();
                    let many = 15;
                    let mut ring = Vec::new();
                    for i in 0..many {
                        let a = 2.0 * PI * f64::from(i) / f64::from(many);
                        let up = s.rim(a, 1.10);
                        let p = ball(a, up, out(a, up).clamp(1.0, 1.2) + 0.01);
                        ring.push(p);
                        let r = e.size * mix(0.062, 0.086, hash(i64::from(i) * 13));
                        let (f, h) = flower(p, away(p), r, 5 + i % 2, hash(i64::from(i)) * 6.0);
                        petals[(i % 2) as usize].append(&f);
                        hearts.append(&h);
                    }
                    for i in 0..ring.len() {
                        let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
                        for (t, tilt) in [(0.36, 0.55), (0.64, -0.55)] {
                            let at = p.lerp(q, t);
                            petals[2].append(&leaf(at - away(at) * 0.012, away(at), (q - p).normalized(), 0.085 * e.size, tilt));
                        }
                    }
                    let [one, two, leaves] = petals;
                    bits.push(("headband", leaves, Image::flat(hex(0x6a9a5a))));
                    bits.push(("flower", one, petal(c)));
                    bits.push(("flower_two", two, petal(trim)));
                    bits.push(("flower_heart", hearts, Image::flat(hex(0xf6cf5a))));
                }
                Thing::Fox | Thing::Cat | Thing::Bunny | Thing::Bear => {
                    let (m, tips) = ears(e, out(0.9, 1.0) - 0.90);
                    let ink = times(c, 0.34);
                    bits.push(("ears", m, Image::paint(256, 256, |u, w| {
                        let x = (u + 0.5).fract() - 0.5;
                        let narrow = if e.what == Thing::Bunny { 0.150 } else { 0.155 * (1.0 - 0.55 * w) };
                        let p = mix3(c, ink, if tips { ramp(0.66, 0.74, w) } else { 0.0 });
                        mix3(p, trim, edge(x.abs() - narrow, 0.02) * ramp(0.95, 0.88, w) * if tips { ramp(0.86, 0.74, w) } else { 1.0 })
                    })));
                }
                Thing::Demon | Thing::Oni | Thing::Ram | Thing::Dragon | Thing::Unicorn => bits.push(("horns", horns(e), Image::paint(128, 512, |u, w| {
                    let mut p = mix3(c, trim, match e.what { Thing::Oni => ramp(0.45, 1.0, w), _ => ramp(0.55, 0.0, w) * 0.6 });
                    let ring = match e.what { Thing::Unicorn => (w * 9.0 + u).fract(), Thing::Ram => (w * 17.0).fract(), Thing::Demon => (w * 9.0).fract(), Thing::Dragon => (w * 11.0).fract(), _ => (w * 4.0).fract() };
                    let strong = if e.what == Thing::Oni { ramp(0.5, 0.1, w) } else { ramp(1.0, 0.8, w) };
                    p = mix3(p, times(p, 0.62), 0.8 * strong * edge((ring - 0.5).abs() - 0.07, 0.10));
                    p
                }))),
                Thing::Halo => {
                    let path: Vec<Vec3> = (0..=48).map(|i| { let (s, k) = (2.0 * PI * f64::from(i) / 48.0).sin_cos(); v(0.27 * e.size * s, 1.37 + 0.06 * (e.size - 1.0) + 0.045 * k, MID[2] + 0.27 * e.size * k) }).collect();
                    bits.push(("halo", round(&path, Vec3::Y, 12, |_| [0.021; 2]), Image::flat(c)));
                }
                Thing::Headphones | Thing::CatHeadphones => {
                    let hair = over(0.02);
                    let k = |t: f64| mix(at_band(&hair, t) + 0.050, 1.165, ramp(0.55, 1.35, t.abs()));
                    let mut m = round(&(0..=40).map(|i| { let t = (f64::from(i) / 20.0 - 1.0) * 1.72; arc(t, k(t), 0.02) }).collect::<Vec<_>>(), Vec3::Z, 12, |t| [0.020 + 0.008 * (PI * t).sin(), 0.034 + 0.014 * (PI * t).sin()]);
                    if e.what == Thing::CatHeadphones {
                        for x in [1.0, -1.0] {
                            let p = arc(0.62 * x, k(0.62) + 0.02, 0.02);
                            let n = away(p);
                            let path = [p - n * 0.02, p + n * 0.08, p + n * 0.17, p + n * 0.215];
                            m.append(&round(&path, Vec3::Z, 12, |t| [0.105 * (1.0 - t).max(0.05), 0.034 * (1.0 - 0.6 * t)]));
                        }
                    }
                    let mut lamps = Mesh::default();
                    let mut pads = Mesh::default();
                    for x in [1.0, -1.0] {
                        let disc = |from: f64, to: f64, r: &[f64]| {
                            let n = r.len() as f64 - 1.0;
                            let rings: Vec<Vec<Vec3>> = r.iter().enumerate().map(|(j, r)| (0..28).map(|i| { let (s, c) = (2.0 * PI * f64::from(i) / 28.0).sin_cos(); v(x * mix(from, to, j as f64 / n), 0.42 + r * 1.10 * c, -0.30 + r * s * x) }).collect()).collect();
                            crate::mesh::tube(&rings, |u, j| [u as f32, (j as f64 / n) as f32], true, true)
                        };
                        let big = 0.150 * e.size.clamp(0.7, 1.3);
                        pads.append(&disc(0.372, 0.440, &[0.80 * big, 1.02 * big, 1.06 * big, 0.98 * big]));
                        m.append(&disc(0.436, 0.520, &[0.90 * big, big, big, 0.94 * big, 0.80 * big]));
                        lamps.append(&disc(0.516, 0.532, &[0.62 * big, 0.62 * big, 0.55 * big]));
                    }
                    bits.push(("headphones", m, Image::flat(c)));
                    bits.push(("hat_brim", pads, Image::flat(times(c, 0.55))));
                    bits.push(("hat_band", lamps, Image::flat(trim)));
                }
                Thing::Flower => {
                    let (a, up) = (1.02 * side, 0.52);
                    let p = ball(a, up, out(a, up) + 0.005);
                    let n = (away(p) + Vec3::Z * 0.25).normalized();
                    let (f, h) = flower(p, n, 0.130 * e.size, 6, 0.3);
                    let along = Vec3::Y.cross(n).normalized();
                    let mut leaves = leaf(p - n * 0.02, n, along * side + Vec3::Y * -0.5, 0.17 * e.size, 0.0);
                    leaves.append(&leaf(p - n * 0.02, n, along * -side + Vec3::Y * -0.9, 0.15 * e.size, 0.0));
                    bits.push(("flower", f, petal(c)));
                    bits.push(("flower_heart", h, Image::flat(trim)));
                    bits.push(("headband", leaves, Image::flat(hex(0x6a9a5a))));
                }
                Thing::Hairpins => {
                    let (a, up) = (0.80 * side, 0.36);
                    let p = ball(a, up, out(a, up) + 0.015);
                    let n = away(p);
                    let x = Vec3::Y.cross(n).normalized();
                    let y = n.cross(x);
                    for (k, (name, color)) in [("hairpins", c), ("hat_band", trim)].into_iter().enumerate() {
                        let turn = if k == 0 { 0.55 } else { -0.55 };
                        let d = x * f64::cos(turn) + y * f64::sin(turn);
                        let path: Vec<Vec3> = (0..=8).map(|i| { let t = f64::from(i) / 4.0 - 1.0; p + d * (0.088 * e.size * t) + n * (0.012 * k as f64 + 0.010 - 0.020 * t * t) }).collect();
                        bits.push((name, round(&path, n, 8, |_| [0.0135, 0.0075]), Image::flat(color)));
                    }
                }
                Thing::Drops | Thing::Hoops | Thing::Studs => {
                    let h = Head { neck: fig.neck(), tuck: self.hair.over_ears(), ..Head::plain(&self.face) };
                    let at = h.lobe();
                    let mut m = sphere(at, 0.016 * e.size.max(0.8), 0.0);
                    let mut gem = Mesh::default();
                    match e.what {
                        Thing::Hoops => m.append(&cord(&(0..=28).map(|i| { let (s, k) = (2.0 * PI * f64::from(i) / 28.0).sin_cos(); at + v(0.0, -0.052 * e.size + 0.052 * e.size * k, 0.052 * e.size * s) }).collect::<Vec<_>>(), |_| 0.0062)),
                        Thing::Drops => {
                            m.append(&cord(&[at, at - Vec3::Y * (0.040 * e.size)], |_| 0.0035));
                            let path: Vec<Vec3> = (0..=8).map(|i| at - Vec3::Y * (e.size * mix(0.035, 0.125, f64::from(i) / 8.0))).collect();
                            gem = round(&path, Vec3::Z, 10, |t| [e.size * lookup(&[[0.0, 0.004], [0.35, 0.013], [0.68, 0.0235], [0.88, 0.019], [1.0, 0.004]], t)[1]; 2]);
                        }
                        _ => {}
                    }
                    let bent = |m: Mesh| m.mapped(|p| p + (bend.skin(at) - at));
                    let (m, gem) = (bent(m), bent(gem));
                    for (name, m, c) in [("earrings", m, c), ("hat_band", gem, trim)] {
                        if !m.pos.is_empty() {
                            let mut all = m.clone();
                            all.append(&m.mirrored());
                            placed.push((name, all, Image::flat(c)));
                        }
                    }
                }
                Thing::Eyepatch => placed = self.eyepatch(e, [c, trim], &bend),
                _ => self.on_body(m, fig, line, e, [c, trim]),
            }
            placed.extend(bits.into_iter().map(|(name, g, image)| (name, g.mapped(|p| bend.hair(p)), image)));
            for (name, mut g, image) in placed {
                g.pos.iter_mut().for_each(|p| *p = fig.head_at(*p));
                g.skin = vec![[(head_bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; g.pos.len()];
                self.sewn(m, name, g, image, line);
            }
            self.shift(m, THINGS[e.slot()].0, from);
        }
    }

    /// Puts what was added since `from` (pieces, bones) where it was moved to by hand.
    pub(crate) fn shift(&self, m: &mut Model, name: &str, from: (usize, usize)) {
        let Some((_, p)) = self.places.iter().find(|p| p.0 == name) else { return };
        let new = from.0..m.parts.len();
        let all = || m.parts[from.0..].iter().flat_map(|p| &p.mesh.pos);
        let end = |f: fn(f64, f64) -> f64, first: f64| all().fold([first; 3], |a, p| [f(a[0], p.x), f(a[1], p.y), f(a[2], p.z)]);
        let (low, high) = (end(f64::min, f64::MAX), end(f64::max, f64::MIN));
        if new.is_empty() || low[0] > high[0] {
            return;
        }
        // About its middle, or about its root where it swings on bones of its own.
        let mid = m.bones.get(from.1).map_or(v(0.5 * (low[0] + high[0]), 0.5 * (low[1] + high[1]), 0.5 * (low[2] + high[2])), |b| b.at);
        let turn = crate::pose::turn(p.turn);
        let put = |q: Vec3| mid + crate::pose::apply(&turn, (q - mid) * p.size) + p.shift;
        let to = p.bone.as_ref().and_then(|n| m.bones.iter().position(|b| b.name == *n));
        for k in new {
            let g = &mut m.parts[k].mesh;
            g.pos.iter_mut().for_each(|q| *q = put(*q));
            g.nrm.iter_mut().for_each(|n| *n = crate::pose::apply(&turn, *n));
            if let Some(to) = to {
                // What hung on the body hangs on the new bone; its own bones stay.
                for w in g.skin.iter_mut().flatten().filter(|w| (w.0 as usize) < from.1 && w.1 > 0.0) {
                    w.0 = to as u8;
                }
            }
        }
        for b in &mut m.bones[from.1..] {
            b.at = put(b.at);
            if let (Some(to), Some(up)) = (to, b.parent) {
                if up < from.1 {
                    b.parent = Some(to);
                }
            }
        }
    }

    /// Adds a finished piece with the look all of these share.
    fn sewn(&self, m: &mut Model, name: &'static str, g: Mesh, image: Image, line: f64) {
        let ink = times(image.average(), 0.38);
        self.add(m, name, g, Toon { name, image, shade: [0.76, 0.72, 0.84], line, ink, line_mask: None, double_sided: true });
    }

    /// A patch over one eye and the band that holds it, under the hair.
    fn eyepatch(&self, e: &Worn, [c, trim]: [Rgb; 2], bend: &Bend) -> Vec<Bit> {
        let h = Head::plain(&self.face);
        let side = if e.right { -1.0 } else { 1.0 };
        let [at, _] = head::eye(self.face.kin);
        let (wide, high) = (0.128 * e.size, 0.106 * e.size);
        let rows: Vec<Vec<Vec3>> = (0..=10)
            .map(|j| {
                (0..=14)
                    .map(|i| {
                        // A square with round corners.
                        let q = [f64::from(i) / 7.0 - 1.0, f64::from(j) / 5.0 - 1.0];
                        let k = q[0].abs().max(q[1].abs()) / (q[0].abs().raised(4.0) + q[1].abs().raised(4.0)).raised(0.25).max(1e-9);
                        let q = [q[0] * k, q[1] * k];
                        let (x, y) = (at[0] + wide * q[0] + 0.012 * q[1], at[1] + high * q[1] - 0.012 * q[0]);
                        let r = (q[0] * q[0] + q[1] * q[1]).min(1.0);
                        let p = h.on_face(x, y);
                        // It stands clear of the lashes and closes round its edge.
                        v(x * side, y, p.z.max(0.02) + 0.018 + 0.030 * (1.0 - r * r))
                    })
                    .collect()
            })
            .collect();
        let rows = if side < 0.0 { rows.into_iter().map(|mut r| { r.reverse(); r }).collect() } else { rows };
        let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 14.0, j as f32 / 10.0]);
        m.thicken(0.010);
        // Once round the head, over one ear and under the other.
        let band: Vec<Vec3> = (0..=64)
            .map(|i| {
                let a = 2.0 * PI * f64::from(i) / 64.0;
                let y = 0.50 + 0.13 * -(a - 0.4 * side).cos() * 0.6 + 0.16 * a.sin() * -side * 0.5;
                if a.cos() > 0.25 {
                    let p = h.on_face(0.36 * a.sin().clamp(-0.97, 0.97), y);
                    v(p.x, y, p.z + 0.010)
                } else {
                    let k = (1.0 - ((y - MID[1]) / HALF[1]).powi(2)).sqrt() * 0.915;
                    v(HALF[0] * k * a.sin(), y, MID[2] + HALF[2] * k * a.cos())
                }
            })
            .collect();
        let n = |p: Vec3| away(p);
        let strap: Vec<Vec<Vec3>> = [-1.0, 1.0].iter().map(|j| band.iter().map(|p| *p + Vec3::Y * (0.009 * j) + n(*p) * 0.006).collect()).collect();
        let mut strap = Mesh::grid(&strap, |j, i| [i as f32 / 64.0, j as f32]);
        strap.thicken(0.004);
        let worn = |m: Mesh| m.mapped(|p| bend.worn(p));
        vec![
            ("eyepatch", worn(m), Image::paint(128, 128, move |u, w| { let d = ((u - 0.5).abs().max((w - 0.5).abs()) - 0.42).abs(); mix3(c, times(trim, 0.86), 0.8 * edge(d - 0.008, 0.02)) })),
            ("eyepatch_band", worn(strap), Image::flat(trim)),
        ]
    }
}

/// A flower with its heart, `r` from the middle to the tips, facing `n`.
fn flower(at: Vec3, n: Vec3, r: f64, petals: i32, turn: f64) -> (Mesh, Mesh) {
    let x = if n.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(n) }.normalized();
    let y = n.cross(x);
    let mut m = Mesh::default();
    for k in 0..petals {
        let a = turn + 2.0 * PI * f64::from(k) / f64::from(petals);
        let (d, s) = (x * a.cos() + y * a.sin(), y * a.cos() - x * a.sin());
        let wide = PI / f64::from(petals) * 1.12;
        let rows: Vec<Vec<Vec3>> = (0..=4)
            .map(|j| {
                let t = f64::from(j) / 4.0;
                let half = r * wide * lookup(&[[0.0, 0.16], [0.35, 0.62], [0.70, 0.78], [0.90, 0.58], [1.0, 0.20]], t)[1];
                // Cupped, with the tips turned back, and every petal lies a little over the next.
                (0..=4).map(|i| { let q = f64::from(i) / 2.0 - 1.0; at + d * (r * mix(0.10, 1.0, t) - r * 0.06 * q * q * t) + s * (half * q) + n * (r * (0.30 * (t * 2.2).sin() + 0.08 * q * q + 0.05 * q)) }).collect()
            })
            .collect();
        // Rows run outwards: seen from in front the side lies to the left.
        let mut one = Mesh::grid(&rows, |j, i| [i as f32 / 4.0, j as f32 / 4.0]);
        one.quads.iter_mut().for_each(|q| q.reverse());
        one.thicken(0.05 * r);
        m.append(&one);
    }
    (m, sphere(at + n * (0.17 * r), 0.20 * r, 0.15))
}

fn petal(c: Rgb) -> Image {
    Image::paint(64, 64, move |u, w| mix3(mix3(c, tint(c, [0.86, 0.70, 0.78]), 0.75 * ramp(0.55, 0.05, w)), tint(c, [0.88, 0.76, 0.82]), 0.7 * edge((u - 0.5).abs() - 0.02, 0.05) * ramp(0.75, 0.55, w)))
}

fn leaf(at: Vec3, n: Vec3, d: Vec3, r: f64, turn: f64) -> Mesh {
    let d = (d - n * d.dot(n)).normalized();
    let s = n.cross(d);
    let (d, s) = (d * f64::cos(turn) + s * f64::sin(turn), s * f64::cos(turn) - d * f64::sin(turn));
    let rows: Vec<Vec<Vec3>> = (0..=5).map(|j| { let t = f64::from(j) / 5.0; let half = 0.30 * r * (PI * t.raised(0.8)).sin().max(0.03); (0..=2).map(|i| { let q = f64::from(i) - 1.0; at + d * (r * t) + s * (half * q) + n * (r * (0.05 + 0.10 * q * q - 0.16 * t * t)) }).collect() }).collect();
    let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 2.0, j as f32 / 5.0]);
    m.quads.iter_mut().for_each(|q| q.reverse());
    m.thicken(0.04 * r);
    m
}

/// Ears of an animal on the crown, hollow in front, and whether their tips are dark. `lift` is how far
/// the hair stands off there.
fn ears(e: &Worn, lift: f64) -> (Mesh, bool) {
    // Foot of the left one, how far its tip leans, length, half width, depth.
    let (foot, lean, long, wide, deep, form): ([f64; 3], [f64; 2], f64, f64, f64, &[[f64; 2]]) = match e.what {
        Thing::Fox => ([0.225, 0.845, -0.27], [0.105, -0.02], 0.46, 0.150, 0.085, &[[0.0, 1.0], [0.3, 0.86], [0.6, 0.58], [0.85, 0.26], [1.0, 0.02]]),
        Thing::Bunny => ([0.125, 0.905, -0.30], [0.120, -0.13], 0.80, 0.092, 0.060, &[[0.0, 0.62], [0.2, 0.80], [0.5, 1.0], [0.78, 0.88], [0.92, 0.55], [1.0, 0.05]]),
        Thing::Bear => ([0.255, 0.865, -0.29], [0.075, 0.0], 0.24, 0.135, 0.080, &[[0.0, 0.92], [0.3, 1.0], [0.6, 0.86], [0.85, 0.54], [1.0, 0.06]]),
        _ => ([0.215, 0.860, -0.28], [0.050, 0.015], 0.29, 0.125, 0.075, &[[0.0, 1.0], [0.3, 0.80], [0.6, 0.50], [0.85, 0.20], [1.0, 0.015]]),
    };
    let foot = v(foot[0], foot[1] + 0.40 * lift, foot[2]);
    let (long, wide, deep) = (long * e.size, wide * e.size, deep * e.size);
    let n = if e.what == Thing::Bunny { 18 } else { 11 };
    let rings: Vec<Vec<Vec3>> = (0..=n)
        .map(|j| {
            let t = f64::from(j) / f64::from(n);
            let r = spline(form, t * (form.len() - 1) as f64)[1];
            let r = lookup(form, t)[1] * 0.5 + r * 0.5;
            let c = foot + v(lean[0] * t, long * t, lean[1] * t * t) * 1.0;
            (0..18)
                .map(|k| {
                    let (sn, cs) = (f64::from(k) / 18.0 * 2.0 * PI).sin_cos();
                    let z = if cs > 0.0 { 0.27 * deep * cs - 0.42 * deep * r * (1.0 - sn * sn) } else { deep * cs * r };
                    c + v(wide * r * sn, -0.34 * wide * r * sn * (1.0 - t), z)
                })
                .collect()
        })
        .collect();
    let one = crate::mesh::tube(&rings, |u, j| [u as f32, (j as f64 / f64::from(n)) as f32], true, true);
    let mut m = one.clone();
    m.append(&one.mirrored());
    (m, e.what == Thing::Fox)
}

fn horns(e: &Worn) -> Mesh {
    let k = e.size;
    let grown = |p: &[[f64; 3]]| -> Vec<Vec3> { let l = line(p, 22); let a = l[0]; l.iter().map(|p| a + (*p - a) * k).collect() };
    let one = match e.what {
        Thing::Oni => round(&grown(&[[0.150, 0.830, -0.03], [0.172, 0.960, 0.055], [0.190, 1.080, 0.095], [0.198, 1.200, 0.090]]), Vec3::Z, 14, |t| [k * mix(0.050, 0.004, t.raised(1.1)); 2]),
        Thing::Ram => {
            let path: Vec<Vec3> = (0..=52)
                .map(|i| {
                    let t = f64::from(i) / 52.0;
                    let a = mix(1.35, 1.35 + 2.0 * PI * 1.30, t);
                    let r = mix(0.205, 0.080, t.raised(0.9)) * k;
                    v(0.300 + 0.300 * k * t.raised(0.8), 0.700 + r * a.sin(), -0.300 + r * a.cos())
                })
                .collect();
            round(&path, Vec3::X, 14, |t| { let r = k * mix(0.082, 0.010, t.raised(1.2)) * (1.0 + 0.06 * (t * 17.0 * 2.0 * PI).cos()); [r, r * 0.86] })
        }
        Thing::Dragon => {
            let path = grown(&[[0.190, 0.860, -0.13], [0.290, 1.020, -0.24], [0.355, 1.120, -0.46], [0.375, 1.170, -0.70], [0.350, 1.270, -0.90]]);
            let from = path[10];
            let mut m = round(&path, Vec3::Y, 14, |t| [k * mix(0.056, 0.004, t.raised(1.1)); 2]);
            let branch: Vec<Vec3> = line(&[[0.0, 0.0, 0.0], [0.05, 0.09, -0.05], [0.07, 0.20, -0.13]], 10).iter().map(|p| from + *p * k).collect();
            m.append(&round(&branch, Vec3::Z, 12, |t| [k * mix(0.030, 0.003, t); 2]));
            m
        }
        Thing::Unicorn => return round(&grown(&[[0.0, 0.800, 0.02], [0.0, 0.960, 0.150], [0.0, 1.110, 0.270], [0.0, 1.260, 0.385]]), Vec3::Y, 18, |t| { let r = k * mix(0.047, 0.003, t); [r, r] }),
        _ => round(&grown(&[[0.235, 0.850, -0.14], [0.390, 0.980, -0.12], [0.490, 1.150, -0.13], [0.480, 1.330, -0.16], [0.400, 1.470, -0.15]]), Vec3::Z, 14, |t| [k * mix(0.066, 0.004, t.raised(1.05)); 2]),
    };
    let mut m = one.clone();
    m.append(&one.mirrored());
    m
}
