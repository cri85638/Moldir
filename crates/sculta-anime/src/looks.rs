//! Other faces for the two finished heads.
//!
//! All the heads our two come from share one mesh, so the same point of any of them is the same
//! point of a face: corner of the eye on corner of the eye, tip of the nose on tip of the nose. What
//! a head has of its own is how far each point lies from that of ours. `data/faces.bin` holds this
//! for seven more finished heads as smooth nets of moves, made by `handoff/tools/campos.py`; a look
//! is one of them, or a sum of several. Whatever sits on a head goes through the same moves as its
//! skin (see [`crate::bend`]), so every other measure works on every look.

use crate::head::{eye, Face, Head};
use crate::kin::{Reader, Shape};
use crate::mesh::{mix, ramp};
use sculta_core::math::Vec3;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;

/// The nets in the file: first those that move the woman's head, then those that move the man's.
/// What was measured on a head of the other sex is how far that one is from the plain one of its
/// own sex; it goes on top of `HerPlain` or `HisPlain`, or of any other look.
#[derive(Clone, Copy)]
enum Net {
    HerPlain,
    HerSharp,
    HerLively,
    HerDoll,
    HerLittle,
    HerKeen,
    HisPlain,
    HisSharp,
    HisLively,
    HisDoll,
    HisLittle,
    HisKeen,
}
use Net::*;

/// The heads whose own lashes and brows are in the file, in its order.
#[derive(Clone, Copy)]
enum Ink {
    Plain,
    Sharp,
    Lively,
    Doll,
    Little,
    Keen,
}

/// A look for a woman's head or for a man's: the nets it is made of, and the lashes and brows that
/// go with it, or those of our heads.
#[derive(Clone, Copy)]
struct Side {
    nets: &'static [(Net, f64)],
    lash: Option<Ink>,
    brow: Option<Ink>,
}

pub struct Look {
    pub name: &'static str,
    her: Side,
    his: Side,
    /// Taken from the head of a child: not for grown-ups.
    pub young: bool,
    /// How much of its nets makes the whole of it.
    much: f64,
    /// What else belongs to it: parts with their word and measures, said before anything asked for.
    pub with: &'static [Said],
}

/// A part of a character as a table has it: its name, word, measures and colour for the lips.
pub type Said = (&'static str, &'static str, &'static [(&'static str, f64)], Option<&'static str>);

const fn look(name: &'static str, her: Side, his: Side) -> Look {
    Look { name, her, his, young: false, much: 1.0, with: &[] }
}

/// A side with lashes and brows of one head.
const fn of(nets: &'static [(Net, f64)], ink: Ink) -> Side {
    Side { nets, lash: Some(ink), brow: Some(ink) }
}

/// One with those of our heads.
const fn ours(nets: &'static [(Net, f64)]) -> Side {
    Side { nets, lash: None, brow: None }
}

/// The looks taken from finished heads. The first is that of our two heads as they are. A single net at 1 is a finished head
/// point by point; the others are made of what sets such heads apart.
const HEADS: [Look; 12] = [
    look("soft", ours(&[]), ours(&[])),
    look("plain", of(&[(HerPlain, 1.0)], Ink::Plain), ours(&[(HisPlain, 1.0)])),
    look("sharp", of(&[(HerSharp, 1.0)], Ink::Sharp), ours(&[(HisPlain, 1.0), (HisSharp, 1.1)])),
    look("lively", of(&[(HerLively, 1.0)], Ink::Lively), ours(&[(HisPlain, 1.0), (HisLively, 1.0)])),
    look("doll", of(&[(HerDoll, 1.0)], Ink::Doll), ours(&[(HisPlain, 1.0), (HisDoll, 1.2)])),
    Look { young: true, ..look("little", of(&[(HerLittle, 1.0)], Ink::Little), ours(&[(HisPlain, 1.0), (HisLittle, 1.0)])) },
    look("keen", ours(&[(HerPlain, 1.0), (HerKeen, 1.4)]), of(&[(HisKeen, 1.0)], Ink::Keen)),
    look("mature", of(&[(HerPlain, 1.6), (HerLittle, -0.6)], Ink::Plain), ours(&[(HisKeen, 0.9), (HisLittle, -0.9)])),
    look("elegant", of(&[(HerSharp, 1.0), (HerPlain, 0.5), (HerDoll, -0.5)], Ink::Sharp), Side { nets: &[(HisKeen, 0.8), (HisSharp, 0.9), (HisDoll, -0.7)], lash: Some(Ink::Keen), brow: None }),
    look("feline", of(&[(HerLively, 0.8), (HerSharp, 0.7)], Ink::Lively), ours(&[(HisLively, 1.0), (HisSharp, 1.1)])),
    look("merry", of(&[(HerLively, 0.7), (HerDoll, 0.6)], Ink::Lively), ours(&[(HisPlain, 0.6), (HisLively, 0.5), (HisDoll, 0.8)])),
    look("gentle", of(&[(HerDoll, 0.8), (HerKeen, 1.2)], Ink::Doll), Side { nets: &[(HisDoll, 1.2), (HisKeen, 0.5)], lash: Some(Ink::Keen), brow: None }),
];

/// The face of somebody one could meet in the street: some of a finished head, and what goes with it.
const fn person(name: &'static str, of: usize, much: f64, with: &'static [Said]) -> Look {
    Look { name, much, with, ..HEADS[of] }
}

/// Every look: those of finished heads, then everyday people made of them.
pub const LOOKS: [Look; 22] = {
    let [a, b, c, d, e, f, g, h, i, j, k, l] = HEADS;
    [
        a, b, c, d, e, f, g, h, i, j, k, l,
        person("quiet", 1, 0.8, &[("head", "", &[("width", 1.02), ("jaw", 1.08)], None), ("eyes", "narrow", &[("width", 0.92), ("height", 0.95)], None), ("brows", "straight", &[], None), ("nose", "", &[("size", 1.3)], None), ("mouth", "", &[("width", 1.05)], None)]),
        person("kind", 11, 1.0, &[("head", "", &[("width", 1.02)], None), ("eyes", "gentle", &[("width", 0.92), ("height", 0.85)], None), ("brows", "soft", &[], None), ("nose", "", &[("size", 1.1)], None)]),
        person("strong", 6, 1.0, &[("head", "", &[("width", 1.04), ("jaw", 1.17), ("chin", 1.04)], None), ("eyes", "almond", &[("width", 0.94), ("height", 0.8), ("tilt", 2.0)], None), ("brows", "thick", &[], None), ("nose", "", &[("size", 1.45)], None), ("mouth", "", &[("width", 1.12)], None)]),
        person("broad", 10, 1.0, &[("head", "", &[("width", 1.05), ("cheeks", 1.07), ("jaw", 1.1), ("chin", 0.95), ("point", 0.1)], None), ("eyes", "smiling", &[("width", 0.92), ("height", 0.85)], None), ("brows", "bushy", &[], None), ("nose", "", &[("size", 1.5)], None), ("mouth", "", &[("width", 1.02)], None)]),
        person("serious", 2, 1.0, &[("head", "", &[("width", 0.94), ("cheeks", 0.93), ("chin", 1.14), ("point", 0.5)], None), ("eyes", "sleepy", &[("width", 0.95), ("height", 0.85)], None), ("brows", "flat", &[], None), ("nose", "", &[("size", 1.35)], None), ("mouth", "", &[("width", 0.95)], None)]),
        person("simple", 1, 0.8, &[("eyes", "almond", &[("width", 0.95), ("height", 0.85)], None), ("brows", "natural", &[], None), ("nose", "", &[("size", 1.15)], None), ("mouth", "", &[("width", 1.05)], None)]),
        person("sunny", 11, 1.0, &[("head", "", &[("width", 1.04), ("cheeks", 1.08)], None), ("eyes", "gentle", &[("width", 0.94), ("height", 0.88)], None), ("brows", "soft", &[], None), ("nose", "", &[("size", 1.1)], None)]),
        person("poised", 7, 1.0, &[("head", "", &[("jaw", 1.05)], None), ("eyes", "hooded", &[("width", 0.96), ("height", 0.88)], None), ("brows", "arched", &[], None), ("nose", "", &[("size", 1.3)], None), ("mouth", "", &[("width", 1.1), ("full", 0.9)], Some("#c8746a"))]),
        person("round", 3, 1.0, &[("head", "", &[("width", 1.07), ("cheeks", 1.1), ("jaw", 1.04), ("chin", 0.9), ("point", 0.0)], None), ("eyes", "round", &[("width", 0.88), ("height", 0.8)], None), ("brows", "round", &[], None), ("nose", "", &[("size", 1.25)], None), ("mouth", "", &[("width", 1.15)], None)]),
        person("fine", 2, 0.6, &[("head", "", &[("cheeks", 1.05)], None), ("eyes", "narrow", &[("width", 0.98), ("height", 0.95), ("tilt", 4.0)], None), ("brows", "straight", &[], None), ("nose", "", &[("size", 1.1)], None), ("mouth", "", &[("width", 0.92)], None)]),
    ]
};

/// As much of a look as a face can take.
pub const MOST: f64 = 1.2;

/// Where the nets begin and end, and how far apart their knots lie. Sideways only the left half is
/// kept.
const LOW: [f64; 3] = [0.0, -0.20, -0.86];
const HIGH: [f64; 3] = [0.44, 1.06, 0.20];
const STEP: f64 = 0.08;

struct File {
    knots: [usize; 3],
    nets: Vec<Vec<[f64; 3]>>,
    /// How much wider and higher the iris is that goes with each net.
    iris: Vec<[f64; 2]>,
    /// Lashes and brows of each [`Ink`].
    drawn: Vec<[Shape; 2]>,
}

fn file() -> &'static File {
    static FILE: OnceLock<File> = OnceLock::new();
    FILE.get_or_init(|| {
        let mut r = Reader(include_bytes!("../data/faces.bin"));
        let knots = [(); 3].map(|()| r.u16());
        let nets = (0..r.u16()).map(|_| r.rows(knots.iter().product())).collect();
        let iris = r.nums();
        let drawn = (0..=Ink::Keen as usize).map(|_| [r.shape(), r.shape()]).collect();
        File { knots, nets, iris, drawn }
    })
}

/// How far every place of a head moves for a look.
pub struct Field {
    knots: [usize; 3],
    at: Vec<[f64; 3]>,
    /// What to make of a way from the middle of the left iris before the moves, for the iris to
    /// come out of them upright and round, in the size that goes with the look.
    iris: [[f64; 2]; 2],
    /// How much wider and higher the eyes get.
    pub eyes: [f64; 2],
    front: Rc<Front>,
}

/// Depth of the plain face around the left eye.
pub(crate) struct Front(Vec<f64>);

/// Where that depth is known: from, to and how many places, sideways and upwards.
const AROUND: [(f64, f64, usize); 2] = [(0.02, 0.36, 18), (0.24, 0.56, 17)];

impl Front {
    /// That of a head `kin` of the way from a woman to a man.
    pub(crate) fn of(kin: f64) -> Rc<Self> {
        thread_local!(static MADE: RefCell<Vec<(u64, Rc<Front>)>> = const { RefCell::new(Vec::new()) });
        MADE.with(|m| {
            let mut m = m.borrow_mut();
            if let Some((_, f)) = m.iter().find(|k| k.0 == kin.to_bits()) {
                return Rc::clone(f);
            }
            let plain = Face { kin, ..Face::default() };
            let head = Head::plain(&plain);
            let [wide, high] = AROUND.map(|(from, to, n)| (0..n).map(move |i| from + (to - from) * i as f64 / (n - 1) as f64));
            let new = Rc::new(Self(high.flat_map(|y| wide.clone().map(move |x| (x, y))).map(|(x, y)| head.on_face(x, y).z).collect()));
            if m.len() >= 12 {
                m.remove(0);
            }
            m.push((kin.to_bits(), Rc::clone(&new)));
            new
        })
    }

    /// Around the eyes everything goes with the skin before or behind it, whatever its depth: lids
    /// with their walls, lashes and the ball. Elsewhere a place goes by its own.
    pub(crate) fn depth(&self, x: f64, y: f64, z: f64) -> f64 {
        let near = [x, y].iter().zip(AROUND).map(|(c, (from, to, _))| ramp(0.0, 0.04, (c - from).min(to - c))).fold(1.0, f64::min);
        if near == 0.0 {
            return z;
        }
        let [(i, f), (j, g)] = [(x, AROUND[0]), (y, AROUND[1])].map(|(c, (from, to, n))| { let u = (c - from) / (to - from) * (n - 1) as f64; let i = (u as usize).min(n - 2); (i, u - i as f64) });
        let row = |j: usize| { let k = j * AROUND[0].2 + i; mix(self.0[k], self.0[k + 1], f) };
        let skin = mix(row(j), row(j + 1), g);
        mix(z, skin, near * ramp(skin - 0.18, skin - 0.10, z))
    }
}

impl Field {
    /// The moves of a look, `much` of the way, for something `kin` of the way from a woman to a man;
    /// nothing for our heads as they are.
    pub fn of(look: usize, much: f64, kin: f64) -> Option<Rc<Self>> {
        type Kept = Vec<((usize, u64, u64), Rc<Field>)>;
        thread_local!(static MADE: RefCell<Kept> = const { RefCell::new(Vec::new()) });
        if look == 0 || much == 0.0 {
            return None;
        }
        let key = (look, much.to_bits(), kin.to_bits());
        MADE.with(|m| {
            let mut m = m.borrow_mut();
            if let Some((_, f)) = m.iter().find(|k| k.0 == key) {
                return Some(Rc::clone(f));
            }
            let new = Rc::new(Self::sum(look, much, kin));
            if m.len() >= 12 {
                m.remove(0);
            }
            m.push((key, Rc::clone(&new)));
            Some(new)
        })
    }

    fn sum(look: usize, much: f64, kin: f64) -> Self {
        let f = file();
        let mut new = Self { knots: f.knots, at: vec![[0.0; 3]; f.knots.iter().product()], iris: [[1.0, 0.0], [0.0, 1.0]], eyes: [1.0; 2], front: Front::of(kin) };
        let mut size = [0.0; 2];
        for (share, side) in [(1.0 - kin, &LOOKS[look].her), (kin, &LOOKS[look].his)] {
            for (n, k) in side.nets.iter().map(|(n, k)| (*n as usize, k * share * (much * LOOKS[look].much))) {
                for (a, b) in new.at.iter_mut().zip(&f.nets[n]) {
                    (0..3).for_each(|c| a[c] += k * b[c]);
                }
                (0..2).for_each(|c| size[c] += k * f.iris[n][c].ln());
            }
        }
        // Back out of what the moves do around the middle of the iris.
        const FAR: f64 = 0.045;
        let ([[x, y], [half, _]], plain) = (eye(kin), Face { kin, ..Face::default() });
        let head = Head::plain(&plain);
        let to = |dx: f64, dy: f64| { let p = head.on_face(x - 0.18 * half + dx, y + dy); p + new.at(p) };
        let across = (to(FAR, 0.0) - to(-FAR, 0.0)) / (2.0 * FAR);
        let up = (to(0.0, FAR) - to(0.0, -FAR)) / (2.0 * FAR);
        new.eyes = [across.x, up.y];
        let d = across.x * up.y - up.x * across.y;
        let [w, h] = size.map(f64::exp);
        new.iris = [[w * up.y / d, -h * up.x / d], [-w * across.y / d, h * across.x / d]];
        new
    }

    /// Where a place goes, as a way from where it is.
    pub fn at(&self, p: Vec3) -> Vec3 {
        let x = p.x.abs();
        let q = [x, p.y, self.front.depth(x, p.y, p.z)];
        let mut first = [0; 3];
        let mut share = [[0.0; 4]; 3];
        for c in 0..3 {
            let u = (q[c].clamp(LOW[c], HIGH[c]) - LOW[c]) / STEP;
            let i = (u as usize).min(self.knots[c] - if c == 0 { 3 } else { 4 });
            let (t, r) = (u - i as f64, 1.0 - (u - i as f64));
            first[c] = i;
            share[c] = [r * r * r, 3.0 * t * t * t - 6.0 * t * t + 4.0, 3.0 * r * r * r - 6.0 * r * r + 4.0, t * t * t].map(|w| w / 6.0);
        }
        let mut d = Vec3::ZERO;
        for (a, wa) in share[0].iter().enumerate() {
            // The knot beyond the middle is the mirror of the one before it.
            let (i, turn) = if first[0] + a == 0 { (1, -1.0) } else { (first[0] + a - 1, 1.0) };
            for (b, wb) in share[1].iter().enumerate() {
                let row = (i * self.knots[1] + first[1] + b) * self.knots[2] + first[2];
                for (k, wc) in self.at[row..row + 4].iter().zip(&share[2]) {
                    d += Vec3::new(turn * k[0], k[1], k[2]) * (wa * wb * wc);
                }
            }
        }
        if p.x < 0.0 { Vec3::new(-d.x, d.y, d.z) } else { d }
    }
}

/// Number of a look in [`LOOKS`].
pub fn named(name: &str) -> Option<usize> {
    LOOKS.iter().position(|l| l.name == name)
}

fn side(look: usize, kin: f64) -> &'static Side {
    static ALL: [Look; LOOKS.len()] = LOOKS;
    if kin > 0.5 { &ALL[look].his } else { &ALL[look].her }
}

/// The lashes a look has on a head nearer to a woman's or to a man's, if they are not those of our
/// heads.
pub fn lashes(look: usize, kin: f64) -> Option<&'static Shape> {
    side(look, kin).lash.map(|i| &file().drawn[i as usize][0])
}

/// Its brows, the same way.
pub fn brows(look: usize, kin: f64) -> Option<&'static Shape> {
    side(look, kin).brow.map(|i| &file().drawn[i as usize][1])
}

/// A way from the middle of the left iris as it has to be before a look moves it.
pub fn iris(look: usize, much: f64, kin: f64, [x, y]: [f64; 2]) -> [f64; 2] {
    Field::of(look, much, kin).map_or([x, y], |f| f.iris.map(|r| r[0] * x + r[1] * y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bend::Bend;
    use crate::mesh::v;

    /// Neighbouring places keep their order in every look, for every head and as strong as it goes:
    /// nothing folds and nothing is torn wide.
    #[test]
    fn no_look_folds_the_skin() {
        for (look, l) in LOOKS.iter().enumerate().skip(1) {
            for kin in [0.0, 0.82, 1.0] {
                let plain = Face { kin, ..Face::default() };
                let head = Head::plain(&plain);
                let field = Field::of(look, MOST, kin).expect("moves");
                for i in 0..=22 {
                    for j in 0..=40 {
                        let p = head.on_face(0.0125 * f64::from(i), 0.01 + 0.0225 * f64::from(j));
                        for d in [Vec3::X, Vec3::Y] {
                            let k = 1.0 + ((field.at(p + d * 1e-4) - field.at(p)) * 1e4).dot(d);
                            assert!((0.28..2.1).contains(&k), "{} of {kin}: a stretch of {k:.2} at {p:?}", l.name);
                        }
                    }
                }
            }
        }
    }

    /// The chin stays the chin and the crown the crown, whatever the look: a head keeps its height
    /// and its place on the neck.
    #[test]
    fn a_look_keeps_the_size_of_the_head() {
        for (look, l) in LOOKS.iter().enumerate().skip(1) {
            for kin in [0.0, 1.0] {
                let f = Face { kin, look, ..Face::default() };
                let b = Bend::new(&f);
                let chin = Head::plain(&f).edge(0.0);
                for p in [chin, v(0.0, 1.0, -0.313)] {
                    assert!((b.skin(p) - p).y.abs() < 0.016, "{} of {kin}: {p:?} goes to {:?}", l.name, b.skin(p));
                }
                let ring = v(0.10, -0.066, -0.39);
                assert_eq!(b.skin(ring), ring, "{}: the neck", l.name);
            }
        }
    }

    /// Both halves of a face stay alike.
    #[test]
    fn looks_are_even() {
        for look in 1..LOOKS.len() {
            let f = Field::of(look, 1.0, 0.3).expect("moves");
            for i in 0..500 {
                let r = |n: u32| f64::from((i * 7919 + n * 104_729) % 10_007) / 10_007.0;
                let p = v(0.45 * r(1), 1.3 * r(2) - 0.2, r(3) - 0.85);
                let (a, b) = (f.at(p), f.at(v(-p.x, p.y, p.z)));
                assert!((a.x + b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs() < 1e-12);
                assert!(f.at(v(0.0, p.y, p.z)).x.abs() < 1e-12, "the middle stays in the middle");
            }
        }
    }
}
