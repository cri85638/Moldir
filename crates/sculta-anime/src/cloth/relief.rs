//! What stands out of a garment and what lies deeper: threads, seams, ribs and creases of what is
//! tied. None of it is painted as light and shade. A garment is painted twice, once in its colours
//! and once in heights (see [`crate::paint::raised`]); light, or whoever opens the file, makes shade
//! of the second. The folds of the cloth itself are in neither: they come from the way it falls.

use super::Spot;
use crate::fabric::Fabric;
use std::collections::HashMap;
use std::sync::Arc;
use crate::mesh::{mix, ramp, Far, Mesh};
use crate::paint::{in_shade, mix3, raised, tint, Rgb};

/// The surface of a top: trunk and sleeves.
#[derive(Debug, Clone, Copy)]
pub struct Relief {
    pub fabric: Fabric,
    /// Metres that a share of the height of the figure is.
    pub metre: f64,
}

/// Where on its cloth a place of a top lies, in shares of the height of the figure: threads run down the
/// trunk and along the arm.
fn on_top(s: Spot) -> Option<[f64; 2]> {
    match s {
        Spot::Torso(a, y) => Some([a * 0.09, y]),
        Spot::Sleeve(t, _, k) => Some([k * 0.16, t * 0.30]),
        Spot::Lining => None,
    }
}

impl Relief {
    /// A colour with the threads of the cloth on it.
    pub(super) fn on(&self, p: Rgb, s: Spot) -> Rgb {
        if matches!(s, Spot::Lining) { return p }
        crate::weave::note(Laid { fabric: self.fabric, way: Way::Top(self.metre) });
        self.fabric.on(p)
    }
}

/// How flat cloth lies in its picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lay {
    /// All over it.
    Whole,
    /// Its outside in the upper half and its lining in the lower one, from the middle outwards.
    Halves,
    /// From the middle to either side: two legs, or the two halves of a pair of trousers.
    Mirrored,
    /// Round a sleeve that hangs, in the left half of the picture.
    Hung,
}

/// The surface of cloth that is laid out flat, `size` metres of it to a whole picture: legs, skirts,
/// aprons, capes and the lower half of coats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flat {
    pub fabric: Fabric,
    pub size: [f64; 2],
    pub lay: Lay,
}

impl Flat {
    pub(super) fn laid(self, lay: Lay) -> Self {
        Self { lay, ..self }
    }

    fn place(&self, u: f64, w: f64) -> [f64; 2] {
        let [u, w] = match self.lay {
            Lay::Whole => [u, w],
            Lay::Halves => [u, (w - 0.5).abs() * 2.0],
            Lay::Mirrored => [(u - 0.5).abs() * 2.0, w],
            Lay::Hung => [2.0 * u, 0.5 - 0.5 * (w * std::f64::consts::TAU).cos()],
        };
        [u * self.size[0], w * self.size[1]]
    }

    /// What a picture says that shows it.
    pub(super) fn told(&self) -> Laid { Laid { fabric: self.fabric, way: Way::Flat(*self) } }

    /// A colour of the cloth, where its threads show.
    pub(super) fn on(&self, p: Rgb) -> Rgb {
        crate::weave::note(self.told());
        self.fabric.on(p)
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Way {
    Top(f64),
    Flat(Flat),
    /// Laid out anew in patches: each with its corners now (left, low, right, high) and its corners before.
    Moved(Arc<Vec<[[f64; 4]; 2]>>, Box<Way>),
    /// Told place by place, on a picture of `SMALL` dots to a side.
    Told(Arc<Vec<[f32; 2]>>),
}

/// Dots to a side of a picture of places.
const SMALL: usize = 512;

/// Which cloth a picture shows, and where on it each of its places lies.
#[derive(Debug, Clone, PartialEq)]
pub struct Laid {
    pub fabric: Fabric,
    way: Way,
}

impl Laid {
    /// The place on the cloth, across and along, in metres.
    pub fn at(&self, u: f64, w: f64) -> Option<[f64; 2]> {
        self.way.at(u, w)
    }

    /// The same cloth cut to the garment: as it would lie if every part of it were spread out flat, with no
    /// thread longer than another, so that a weave is as large on a shoulder as on the back.
    pub fn cut_to(&self, g: &Mesh) -> Self {
        // One place in the picture is one place on the cloth, however many corners lie there.
        let mut of: HashMap<[i32; 2], u32> = HashMap::with_capacity(g.uv.len());
        let mut at: Vec<[f64; 2]> = Vec::new();
        let id: Vec<u32> = g
            .uv
            .iter()
            .map(|u| {
                let next = of.len() as u32;
                *of.entry(u.map(|v| (v * 16384.0).round() as i32)).or_insert_with(|| { at.push(self.way.at(f64::from(u[0]), f64::from(u[1])).unwrap_or([f64::NAN; 2])); next })
            })
            .collect();
        struct Face { n: [usize; 3], flat: [[f64; 2]; 3], much: f64 }
        let mut faces: Vec<Face> = Vec::new();
        let (mut long, mut all) = ([0.0; 2], 0.0);
        let placed = crate::maps::placed(g);
        for t in g.triangles().filter(|t| placed(t)) {
            let n = t.map(|i| id[i as usize] as usize);
            let q = n.map(|i| at[i]);
            if q.iter().flatten().any(|v| v.is_nan()) { continue }
            let p = t.map(|i| g.pos[i as usize]);
            let (a, b) = (p[1] - p[0], p[2] - p[0]);
            let (l, turn) = (a.len(), (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]));
            let area = a.cross(b).len();
            if l < 1e-7 || area < 1e-9 || turn.abs() < 1e-12 { continue }
            let (x, y) = (a.dot(b) / l, area / l * turn.signum());
            // Metres of cloth for a step across and along.
            let grow = |k: usize| { let (d1, d2) = (q[1][k] - q[0][k], q[2][k] - q[0][k]); let gx = d1 / l; let gy = (d2 - gx * x) / y; gx.far(gy) };
            for k in 0..2 { long[k] += area * grow(k).max(1e-6).ln() }
            all += area;
            faces.push(Face { n, flat: [[0.0, 0.0], [l, 0.0], [x, y]], much: area.sqrt() });
        }
        if all == 0.0 { return self.clone() }
        let size = long.map(|v| (-v / all).exp());
        for p in &mut at { *p = [p[0] * size[0], p[1] * size[1]] }
        let mut old = at.clone();
        for round in 0..90 {
            let mut sum = vec![[0.0_f64; 3]; at.len()];
            for f in &faces {
                let q = f.n.map(|i| at[i]);
                let mid = |p: &[[f64; 2]; 3]| [0, 1].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0);
                let (c, d) = (mid(&q), mid(&f.flat));
                // The turn that lays it best where its corners are now.
                let (mut re, mut im) = (0.0, 0.0);
                for (q, x) in q.iter().zip(&f.flat) {
                    let (a, b) = ([q[0] - c[0], q[1] - c[1]], [x[0] - d[0], x[1] - d[1]]);
                    re += a[0] * b[0] + a[1] * b[1];
                    im += a[1] * b[0] - a[0] * b[1];
                }
                let l = re.far(im).max(1e-18);
                let (re, im) = (re / l, im / l);
                for (i, x) in f.n.iter().zip(&f.flat) {
                    let b = [x[0] - d[0], x[1] - d[1]];
                    let s = &mut sum[*i];
                    s[0] += f.much * (c[0] + re * b[0] - im * b[1]);
                    s[1] += f.much * (c[1] + im * b[0] + re * b[1]);
                    s[2] += f.much;
                }
            }
            // With a swing, or it would take many more rounds.
            let swing = if round < 80 { 0.82 } else { 0.0 };
            for ((p, s), o) in at.iter_mut().zip(&sum).zip(&mut old).filter(|x| x.0.1[2] > 0.0) {
                let go = [s[0] / s[2], s[1] / s[2]];
                let new = [go[0] + swing * (p[0] - o[0]), go[1] + swing * (p[1] - o[1])];
                (*o, *p) = (*p, new);
            }
        }
        let part = |k: usize| crate::maps::laid(g, &id.iter().map(|i| at[*i as usize][k] as f32).collect::<Vec<_>>(), SMALL, SMALL, f32::NAN);
        let (x, y) = (part(0), part(1));
        Self { fabric: self.fabric, way: Way::Told(Arc::new(x.into_iter().zip(y).map(|(x, y)| [x, y]).collect())) }
    }

    /// The same cloth in a picture whose patches have been laid out anew.
    pub fn moved(&self, patches: Vec<[[f64; 4]; 2]>) -> Self {
        Self { fabric: self.fabric, way: Way::Moved(Arc::new(patches), Box::new(self.way.clone())) }
    }
}

impl Way {
    fn at(&self, u: f64, w: f64) -> Option<[f64; 2]> {
        match self {
            Way::Top(metre) => on_top(super::spot(u, w)).map(|p| p.map(|v| v * metre)),
            Way::Flat(f) => Some(f.place(u, w)),
            Way::Told(all) => {
                let (x, y) = (u.clamp(0.0, 1.0) * SMALL as f64 - 0.5, (1.0 - w.clamp(0.0, 1.0)) * SMALL as f64 - 0.5);
                let (i, j) = (x.floor().clamp(0.0, SMALL as f64 - 2.0), y.floor().clamp(0.0, SMALL as f64 - 2.0));
                let (a, b) = ((x - i).clamp(0.0, 1.0), (y - j).clamp(0.0, 1.0));
                let c = |di: usize, dj: usize, k: usize| f64::from(all[(j as usize + dj) * SMALL + i as usize + di][k]);
                let p = [0, 1].map(|k| (c(0, 0, k) * (1.0 - a) + c(1, 0, k) * a) * (1.0 - b) + (c(0, 1, k) * (1.0 - a) + c(1, 1, k) * a) * b);
                p[0].is_finite().then_some(p)
            }
            Way::Moved(patches, old) => {
                let beside = |n: &[f64; 4]| (n[0] - u).max(u - n[2]).max(n[1] - w).max(w - n[3]);
                let [n, o] = patches.iter().min_by(|a, b| beside(&a[0]).total_cmp(&beside(&b[0])))?;
                let t = |a: f64, b: f64, v: f64| if b - a > 1e-9 { (v - a) / (b - a) } else { 0.0 };
                old.at(o[0] + (o[2] - o[0]) * t(n[0], n[2], u), o[1] + (o[3] - o[1]) * t(n[1], n[3], w))
            }
        }
    }
}

/// What becomes of a colour in shade, and where something is modelled on it.
#[derive(Debug, Clone, Copy)]
pub struct Shades {
    dark: Rgb,
}

impl Shades {
    /// For cloth of this colour: light cloth takes a thinner shade than dark cloth.
    pub fn of(c: Rgb) -> Self {
        let bright = (0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2]).clamp(0.0, 1.0);
        let k = mix(0.72, 0.40, ramp(0.45, 0.95, bright));
        // White and grey cloth takes its shade from the sky.
        let plain = 0.85 * ramp(0.14, 0.02, c.iter().copied().fold(0.0, f64::max) - c.iter().copied().fold(1.0, f64::min));
        Self { dark: mix3(in_shade(c, k), mix3([1.0; 3], [0.50, 0.47, 0.76], k), plain) }
    }

    /// What cloth of this colour is multiplied by where the light of a viewer does not reach it.
    pub fn shade(&self) -> Rgb {
        mix3([1.0; 3], self.dark, 0.92)
    }

    /// Creases of what is tied, wound or knitted in ribs: how deep and how high. They are heights, and
    /// colours stay as they are.
    pub fn on(&self, p: Rgb, [deep, high]: [f64; 2]) -> Rgb {
        if raised() { p.map(|v| (v - 0.17 * deep + 0.08 * high).clamp(0.0, 1.0)) } else { p }
    }
}

/// A line that lies deeper than the cloth beside it: what is left of it in the colours is faint.
pub fn furrow(c: Rgb) -> Rgb {
    if raised() { c.map(|v| (v - 0.16).max(0.0)) } else { tint(c, [0.90, 0.885, 0.92]) }
}
