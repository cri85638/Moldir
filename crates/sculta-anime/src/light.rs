//! The light of a studio, for finished pictures. Every place seen is first written down with its
//! colour, the way it faces and how near it is; then light is worked out for it: a key light that
//! throws soft shadows, light from the sky and back from the floor, less of both in narrow places,
//! and two lamps behind that trace the edge. Skin lets some of it in: it comes out a little way off,
//! red furthest, so that shade has a warm edge, and thin places glow against a lamp.

use crate::mesh::{mix, ramp, smooth, v, Far, Mesh};
use crate::model::Model;
use crate::paint::{mix3, tint, Rgb};
use crate::photo::Photo;
use crate::stuff::{Slope, Stuff};
use crate::toon::{Shot, View};
use sculta_core::math::Vec3;

/// Samples per pixel along each side.
const FINE: usize = 3;
/// Steps along each side of the map of what the key light sees.
const MAP: usize = 1792;

/// What light there is, for one picture: ways are told as the viewer has them, right, up and back
/// towards the viewer.
#[derive(Debug, Clone, Copy)]
pub struct Mood {
    pub name: &'static str,
    /// Degrees the key light stands to the viewer's right and above.
    pub key: [f64; 2],
    pub color: Rgb,
    /// What shade is multiplied with, from above and from below.
    pub sky: Rgb,
    pub floor: Rgb,
    /// How wide the lamp is: the softness of shadows, 1 as usual.
    pub wide: f64,
    /// Lamps behind, to the right and to the left.
    pub rims: [Rgb; 2],
    pub behind: [Rgb; 2],
}

pub const MOODS: [Mood; 8] = [
    Mood { name: "studio", key: [34.0, 38.0], color: [1.0, 0.990, 0.980], sky: [0.985, 0.985, 1.02], floor: [1.03, 0.975, 0.955], wide: 1.0, rims: [[0.34, 0.33, 0.32], [0.26, 0.30, 0.38]], behind: [[0.945, 0.957, 0.980], [0.850, 0.880, 0.930]] },
    Mood { name: "soft", key: [22.0, 44.0], color: [1.01, 1.0, 1.0], sky: [1.03, 1.03, 1.06], floor: [1.06, 1.02, 1.01], wide: 2.6, rims: [[0.20, 0.20, 0.22], [0.20, 0.22, 0.26]], behind: [[0.975, 0.965, 0.970], [0.915, 0.900, 0.920]] },
    Mood { name: "sun", key: [48.0, 52.0], color: [1.06, 1.025, 0.955], sky: [0.93, 0.97, 1.08], floor: [1.05, 1.0, 0.94], wide: 0.35, rims: [[0.42, 0.38, 0.30], [0.20, 0.27, 0.40]], behind: [[0.560, 0.755, 0.945], [0.880, 0.940, 0.975]] },
    Mood { name: "sunset", key: [62.0, 16.0], color: [1.09, 0.945, 0.800], sky: [0.86, 0.80, 0.98], floor: [1.02, 0.84, 0.84], wide: 0.9, rims: [[0.66, 0.38, 0.20], [0.26, 0.20, 0.42]], behind: [[0.560, 0.450, 0.640], [0.985, 0.700, 0.520]] },
    Mood { name: "night", key: [-40.0, 42.0], color: [0.90, 0.875, 1.00], sky: [0.66, 0.60, 0.88], floor: [0.60, 0.52, 0.76], wide: 1.2, rims: [[0.28, 0.40, 0.72], [0.44, 0.30, 0.66]], behind: [[0.075, 0.090, 0.185], [0.170, 0.190, 0.330]] },
    Mood { name: "stage", key: [16.0, 46.0], color: [1.07, 1.03, 0.98], sky: [0.66, 0.62, 0.84], floor: [0.62, 0.56, 0.76], wide: 0.5, rims: [[0.70, 0.30, 0.62], [0.22, 0.52, 0.86]], behind: [[0.085, 0.070, 0.130], [0.200, 0.150, 0.270]] },
    Mood { name: "window", key: [-68.0, 24.0], color: [1.05, 1.015, 0.965], sky: [0.84, 0.85, 0.95], floor: [0.92, 0.86, 0.84], wide: 1.9, rims: [[0.12, 0.13, 0.17], [0.40, 0.37, 0.32]], behind: [[0.800, 0.770, 0.740], [0.640, 0.600, 0.580]] },
    Mood { name: "noir", key: [-58.0, 40.0], color: [1.05, 1.03, 1.0], sky: [0.46, 0.46, 0.56], floor: [0.40, 0.39, 0.46], wide: 0.6, rims: [[0.62, 0.62, 0.66], [0.10, 0.10, 0.12]], behind: [[0.330, 0.335, 0.360], [0.130, 0.130, 0.150]] },
];

/// The way a surface faces, in two whole numbers.
fn folded(n: Vec3) -> [i16; 2] {
    let s = 1.0 / (n.x.abs() + n.y.abs() + n.z.abs()).max(1e-12);
    let (x, y) = (n.x * s, n.y * s);
    let (x, y) = if n.z >= 0.0 { (x, y) } else { ((1.0 - y.abs()) * if x >= 0.0 { 1.0 } else { -1.0 }, (1.0 - x.abs()) * if y >= 0.0 { 1.0 } else { -1.0 }) };
    [x, y].map(|c| (c.clamp(-1.0, 1.0) * 32_767.0) as i16)
}

fn unfolded(p: [i16; 2]) -> Vec3 {
    let [x, y] = p.map(|c| f64::from(c) / 32_767.0);
    let z = 1.0 - x.abs() - y.abs();
    let t = (-z).max(0.0);
    v(x + if x >= 0.0 { -t } else { t }, y + if y >= 0.0 { -t } else { t }, z).normalized()
}

/// What one sample has seen.
#[derive(Clone, Copy)]
struct Seen {
    z: f32,
    n: [i16; 2],
    c: [u8; 3],
    /// Drawn with the pen, not a surface.
    ink: bool,
    /// How open the furrow is that it lies in.
    open: u8,
    part: u16,
}

const NOTHING: Seen = Seen { z: f32::MIN, n: [0, 0], c: [0; 3], ink: false, open: 255, part: u16::MAX };

/// What the samples of one pixel have seen of one part: light is worked out once for all of them.
#[derive(Clone, Copy)]
struct Cell {
    x: u32,
    z: f64,
    n: Vec3,
    c: Rgb,
    ink: bool,
    part: u16,
    /// The share of the pixel it covers.
    much: f64,
    /// How much of the key light arrives, red, green and blue; and how open the place is.
    lit: [f64; 3],
    open: f64,
    furrow: f64,
    /// What shines through from behind, and how much of the edge is free of what lies behind it.
    through: f64,
    edge: [f64; 2],
}

/// Runs `f` for every row of `rows`, on as many processors as there are.
pub(crate) fn by_rows<T: Send>(rows: &mut [T], f: impl Fn(usize, &mut T) + Sync) {
    let many = if cfg!(target_arch = "wasm32") { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get().min(8)) };
    if many < 2 || rows.len() < 16 {
        rows.iter_mut().enumerate().for_each(|(i, r)| f(i, r));
        return;
    }
    // In turns, for some stretches of a picture are empty.
    let mut hands: Vec<Vec<(usize, &mut T)>> = (0..many).map(|_| Vec::new()).collect();
    for (i, r) in rows.iter_mut().enumerate() {
        hands[(i / 4) % many].push((i, r));
    }
    std::thread::scope(|s| {
        for h in hands {
            let f = &f;
            s.spawn(move || h.into_iter().for_each(|(i, r)| f(i, r)));
        }
    });
}

/// What the key light sees: how near to it the first thing is, for every place across its way.
struct Shadow {
    right: Vec3,
    up: Vec3,
    to: Vec3,
    low: [f64; 2],
    step: f64,
    w: usize,
    h: usize,
    /// Nearest of all, and nearest of what is not hair.
    all: Vec<f32>,
    bald: Vec<f32>,
}

impl Shadow {
    fn new(m: &Model, stuffs: &[Stuff], to: Vec3) -> Self {
        let right = if to.y.abs() > 0.98 { Vec3::X } else { Vec3::Y.cross(to).normalized() };
        let up = to.cross(right);
        let flat = |p: Vec3| [p.dot(right), p.dot(up)];
        let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in m.parts.iter().flat_map(|p| &p.mesh.pos) {
            let q = flat(*p);
            (0..2).for_each(|k| (low[k], high[k]) = (low[k].min(q[k]), high[k].max(q[k])));
        }
        let step = ((high[0] - low[0]).max(high[1] - low[1]) / (MAP - 8) as f64).max(1e-5);
        let low = low.map(|l| l - 3.0 * step);
        let (w, h) = (((high[0] - low[0]) / step) as usize + 5, ((high[1] - low[1]) / step) as usize + 5);
        let tris: Vec<([[f64; 3]; 3], bool)> = m
            .parts
            .iter()
            .filter(|p| !matches!(p.name, "eye_white" | "iris" | "eye_shine" | "lash" | "brow" | "lid_line" | "mouth" | "tan_lines") && m.toons[p.toon].image.holes() != Some(true))
            .flat_map(|p| {
                let hair = stuffs[p.toon].hair;
                p.mesh.triangles().map(move |t| {
                    (t.map(|i| { let p = p.mesh.pos[i as usize]; [(p.dot(right) - low[0]) / step, (p.dot(up) - low[1]) / step, p.dot(to)] }), hair)
                })
            })
            .collect();
        const BAND: usize = 64;
        let mut bands: Vec<[Vec<f32>; 2]> = (0..h.div_ceil(BAND)).map(|_| [vec![f32::MIN; w * BAND], vec![f32::MIN; w * BAND]]).collect();
        by_rows(&mut bands, |b, [all, bald]| {
            let (y0, y1) = (b * BAND, ((b + 1) * BAND).min(h));
            for (t, hair) in &tris {
                let (lo, hi) = (t.iter().map(|p| p[1]).fold(f64::MAX, f64::min), t.iter().map(|p| p[1]).fold(f64::MIN, f64::max));
                if hi < y0 as f64 || lo > y1 as f64 {
                    continue;
                }
                let area = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1]);
                if area.abs() < 1e-12 {
                    continue;
                }
                let (left, far) = (t.iter().map(|p| p[0]).fold(f64::MAX, f64::min), t.iter().map(|p| p[0]).fold(f64::MIN, f64::max));
                for y in (lo.floor().max(y0 as f64) as usize)..(hi.ceil().max(0.0) as usize).min(y1) {
                    for x in (left.floor().max(0.0) as usize)..(far.ceil().max(0.0) as usize).min(w) {
                        let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                        let e = |a: &[f64; 3], b: &[f64; 3]| ((b[0] - a[0]) * (py - a[1]) - (px - a[0]) * (b[1] - a[1])) / area;
                        let k = [e(&t[1], &t[2]), e(&t[2], &t[0]), e(&t[0], &t[1])];
                        if k.iter().any(|k| *k < 0.0) {
                            continue;
                        }
                        let z = (k[0] * t[0][2] + k[1] * t[1][2] + k[2] * t[2][2]) as f32;
                        let i = (y - y0) * w + x;
                        all[i] = all[i].max(z);
                        if !hair {
                            bald[i] = bald[i].max(z);
                        }
                    }
                }
            }
        });
        let join = |k: usize| bands.iter().flat_map(|b| b[k].iter().copied()).take(w * h).collect();
        Self { right, up, to, low, step, w, h, all: join(0), bald: join(1) }
    }

    fn at(&self, map: &[f32], x: f64, y: f64) -> f32 {
        if x < 0.0 || y < 0.0 || x >= self.w as f64 || y >= self.h as f64 { f32::MIN } else { map[y as usize * self.w + x as usize] }
    }

    /// How much of the lamp a place sees, 0 to 1, and how thick what lies between them is.
    fn on(&self, p: Vec3, n: Vec3, wide: f64, spin: f64, bald: bool) -> (f64, f64) {
        let map = if bald { &self.bald } else { &self.all };
        // Off the surface a little, more where light only grazes it.
        let facing = n.dot(self.to).clamp(0.0, 1.0);
        let q = p + n * (0.0022 + 0.0040 * (1.0 - facing));
        let (x, y, z) = ((q.dot(self.right) - self.low[0]) / self.step, (q.dot(self.up) - self.low[1]) / self.step, q.dot(self.to) + 0.0012);
        let (s, c) = (spin * std::f64::consts::TAU).sin_cos();
        let turn = |k: usize, r: f64| { let [a, b] = DISC[k]; (x + (a * c - b * s) * r, y + (a * s + b * c) * r) };
        // What stands before it, and how far off on average: the further, the softer the edge.
        let reach = 0.026 * wide / self.step;
        let (mut sum, mut many) = (0.0, 0.0);
        for k in 0..DISC.len() {
            let (a, b) = turn(k, reach);
            let d = f64::from(self.at(map, a, b)) - z;
            if d > 0.0 {
                (sum, many) = (sum + d, many + 1.0);
            }
        }
        let behind = { let o = p - n * 0.002; f64::from(self.at(map, (o.dot(self.right) - self.low[0]) / self.step, (o.dot(self.up) - self.low[1]) / self.step)) - p.dot(self.to) };
        if many == 0.0 {
            return (1.0, behind);
        }
        let r = ((sum / many) * 0.16 * wide + 0.0016).min(0.030 * wide.max(0.5)) / self.step;
        let free = (0..DISC.len()).filter(|k| { let (a, b) = turn(*k, r.max(1.1)); f64::from(self.at(map, a, b)) <= z + 0.0004 * r * self.step / 0.001 }).count();
        (free as f64 / DISC.len() as f64, behind)
    }
}

/// Places spread evenly over a disc.
const DISC: [[f64; 2]; 16] = [
    [0.1768, 0.0000], [-0.2258, 0.2068], [0.0346, -0.3938], [0.2844, 0.3712], [-0.5222, -0.0924], [0.4949, -0.3146], [-0.1655, 0.6155], [-0.3154, -0.6077],
    [0.6844, 0.2502], [-0.7110, 0.2940], [0.3440, -0.7337], [0.2536, 0.8088], [-0.7654, -0.4431], [0.8971, -0.1972], [-0.5477, 0.7787], [-0.1260, -0.9761],
];

/// A number from 0 to 1 that differs from pixel to pixel in a fine even way.
fn grain(x: usize, y: usize) -> f64 {
    (52.982_918_9 * (0.067_110_56 * x as f64 + 0.005_837_15 * y as f64).fract()).fract()
}

/// The threads on a face: whose they are, where on the cloth its corners lie, how the two ways of the cloth
/// run over it, and where they show.
struct Thread<'a> {
    tile: &'a crate::weave::Tile,
    grain: f64,
    at: [[f64; 2]; 3],
    slope: Slope,
    much: &'a crate::paint::Image,
}

/// The picture: colours with how solid each pixel is.
pub fn draw(m: &Model, photo: &Photo, s: &Shot, w: usize, h: usize) -> Vec<(Rgb, f64)> {
    let mood = photo.mood();
    let (fw, fh) = (w * FINE, h * FINE);
    let view = View::new(photo, s, fw, fh);
    let View { right, up, back, .. } = view;
    let stuffs: Vec<Stuff> = m.toons.iter().enumerate().map(|(i, t)| m.stuff(i, t)).collect();
    let from = |[side, high]: [f64; 2]| {
        let ((ss, cs), (sh, ch)) = (side.to_radians().sin_cos(), high.to_radians().sin_cos());
        (right * (ss * ch) + up * sh + back * (cs * ch)).normalized()
    };
    let light = from(photo.light.unwrap_or(mood.key));

    // First what every sample sees.
    let clear = |p: &&crate::model::Part| m.toons[p.toon].image.holes() == Some(true);
    let order: Vec<&crate::model::Part> = m.parts.iter().filter(|p| !clear(p)).chain(m.parts.iter().filter(clear)).collect();
    struct Ready<'a> {
        part: &'a crate::model::Part,
        mesh: std::borrow::Cow<'a, Mesh>,
        tris: Vec<[u32; 3]>,
        at: Vec<[f64; 3]>,
        hull: Vec<[f64; 3]>,
    }
    let ready: Vec<Ready> = order
        .iter()
        .map(|part| {
            let t = &m.toons[part.toon];
            // Seen from close by the relief of cloth has a body of its own.
            let mesh = match m.map(part.toon).filter(|_| photo.relief > 0.0) {
                Some(map) => raised(&part.mesh, &map.height, crate::maps::DEEP * photo.relief, &view, [fw as f64, fh as f64]),
                None => None,
            };
            let mesh = mesh.map_or(std::borrow::Cow::Borrowed(&part.mesh), std::borrow::Cow::Owned);
            let g = &*mesh;
            let at: Vec<[f64; 3]> = g.pos.iter().map(|p| view.place(*p)).collect();
            let hull = if t.line > 0.0 {
                let wide = t.line.max(0.42 * FINE as f64 / view.k);
                (0..g.pos.len())
                    .map(|i| {
                        let on = t.line_mask.as_ref().map_or(1.0, |m| m.sample(f64::from(g.uv[i][0]), f64::from(g.uv[i][1]))[1]);
                        let p = view.place(g.pos[i] + g.nrm[i] * (wide * on));
                        if on > 0.5 { p } else { [p[0], p[1], f64::from(f32::MIN)] }
                    })
                    .collect()
            } else {
                Vec::new()
            };
            Ready { part, tris: mesh.triangles().collect(), mesh, at, hull }
        })
        .collect();
    let mut rows: Vec<Vec<Cell>> = vec![Vec::new(); h];
    const TALL: usize = 24;
    let mut bands: Vec<Vec<Vec<Cell>>> = (0..h.div_ceil(TALL)).map(|_| Vec::new()).collect();
    by_rows(&mut bands, |b, out| {
        let (top, end) = (b * TALL * FINE, ((b + 1) * TALL * FINE).min(fh));
        let mut seen = vec![NOTHING; fw * (end - top)];
        // What a sample sees of an opaque piece is looked up when nothing more can come before it.
        let mut later = vec![(u32::MAX, [0.0_f32; 2]); fw * (end - top)];
        // Heights: a picture of their own for cloth, the marks painted on it for skin.
        let heights = |r: &Ready| {
            let (t, stuff) = (&m.toons[r.part.toon], &stuffs[r.part.toon]);
            match m.map(r.part.toon) {
                Some(k) if photo.relief > 0.0 => Some((&k.height, crate::maps::DEEP * photo.relief, Some(&k.occlusion))),
                None if stuff.bump > 0.0 && t.image.w >= 32 => Some((&t.image, stuff.bump * photo.skin.min(1.0), None)),
                _ => None,
            }
        };
        // How far apart two samples lie, in metres.
        let dot = 1.2 / view.k;
        // Which way a face looks by its normals: a needle of a face may have turned over in a fold.
        let faces = |g: &Mesh, ids: [usize; 3]| (g.nrm[ids[0]] + g.nrm[ids[1]] + g.nrm[ids[2]]).dot(back) / 3.0;
        let front = |p: &[[f64; 3]; 3]| (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]) < 0.0;
        // The look of a place on a face: its picture, and the way it faces with the relief on it.
        // Threads: which cloth it is, and how its two ways run over a face.
        let threads = |r: &Ready, ids: [usize; 3]| -> Option<Thread> {
            let map = m.map(r.part.toon).filter(|_| photo.relief > 0.0)?;
            let (laid, g) = (map.laid.as_ref()?, &*r.mesh);
            let at = ids.map(|i| laid.at(f64::from(g.uv[i][0]), f64::from(g.uv[i][1])));
            let at = [at[0]?, at[1]?, at[2]?];
            Some(Thread { tile: laid.fabric.tile()?, grain: laid.fabric.grain(), at, slope: Slope::new(ids.map(|i| g.pos[i]), at)?, much: &map.occlusion })
        };
        let look_up = |r: &Ready, ids: [usize; 3], k: [f64; 3], uv: [f64; 2], slope: &Option<Slope>, thread: &Option<Thread>| {
            let g = &*r.mesh;
            let p = ids.map(|i| r.at[i]);
            let turn = if front(&p) || faces(g, ids) > 0.10 { 1.0 } else { -1.0 };
            let mut way = (g.nrm[ids[0]] * k[0] + g.nrm[ids[1]] * k[1] + g.nrm[ids[2]] * k[2]).normalized() * turn;
            let mut open = 255;
            if let (Some(s), Some((i, deep, shut))) = (slope, heights(r)) {
                way = (way - s.at(i, deep, uv) * turn).normalized();
                if let Some(shut) = shut { open = (shut.sample(uv[0], uv[1])[0] * 255.0) as u8 }
            }
            let mut tone = 1.0;
            if let Some(t) = thread {
                let much = t.much.sample(uv[0], uv[1])[1];
                if much > 0.02 {
                    let at = [0, 1].map(|c| (0..3).map(|j| k[j] * t.at[j][c]).sum::<f64>());
                    way = (way - t.slope.lean(t.tile.slope(at, dot)) * (turn * much * photo.relief)).normalized();
                    tone = (t.grain * much * t.tile.tone(at, dot)).exp();
                }
            }
            (folded(way), open, tone)
        };
        let on = |g: &Mesh, ids: [usize; 3], k: [f64; 3]| [0, 1].map(|c| (0..3).map(|j| k[j] * f64::from(g.uv[ids[j]][c])).sum::<f64>());
        let byte = |c: Rgb| c.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
        let settle = |seen: &mut [Seen], later: &mut [(u32, [f32; 2])]| {
            let mut last: (u16, u32, Option<Slope>, Option<Thread>) = (u16::MAX, u32::MAX, None, None);
            for (s, l) in seen.iter_mut().zip(later).filter(|x| x.1.0 != u32::MAX) {
                let r = &ready[s.part as usize];
                let tri = r.tris[l.0 as usize];
                let ids = tri.map(|i| i as usize);
                if (last.0, last.1) != (s.part, l.0) {
                    last = (s.part, l.0, heights(r).and_then(|_| stuffs[r.part.toon].relief(&r.mesh, tri)), threads(r, ids));
                }
                let (a, b) = (f64::from(l.1[0]), f64::from(l.1[1]));
                let k = [a, b, 1.0 - a - b];
                let uv = on(&r.mesh, ids, k);
                let tone;
                (s.n, s.open, tone) = look_up(r, ids, k, uv, &last.2, &last.3);
                s.c = byte(m.toons[r.part.toon].image.sample(uv[0], uv[1]).map(|v| v * tone));
                l.0 = u32::MAX;
            }
        };
        let (low, high) = (top as f64, end as f64);
        for (n, r) in ready.iter().enumerate() {
            let (g, t, stuff) = (&*r.mesh, &m.toons[r.part.toon], &stuffs[r.part.toon]);
            let holes = t.image.holes().is_some();
            if holes {
                settle(&mut seen, &mut later);
            }
            for (number, tri) in r.tris.iter().enumerate() {
                let ids = tri.map(|i| i as usize);
                let p = ids.map(|i| r.at[i]);
                let out = |p: &[[f64; 3]; 3]| p.iter().all(|q| q[1] < low) || p.iter().all(|q| q[1] > high);
                if !out(&p) && (front(&p) || t.double_sided) {
                    if holes {
                        let slope = heights(r).and_then(|_| stuff.relief(g, *tri));
                        cover(&p, fw, [top, end], |i, k, z| {
                            if z <= seen[i].z {
                                return;
                            }
                            let uv = on(g, ids, k);
                            let solid = t.image.solid(uv[0], uv[1]);
                            if solid <= 0.02 {
                                return;
                            }
                            let mut c = byte(t.image.sample(uv[0], uv[1]));
                            if solid < 1.0 {
                                let old = seen[i].c.map(|v| f64::from(v) / 255.0);
                                c = byte(mix3(old, c.map(|v| f64::from(v) / 255.0), solid));
                                if solid <= 0.5 {
                                    seen[i].c = c;
                                    return;
                                }
                            }
                            let (way, open, _) = look_up(r, ids, k, uv, &slope, &None);
                            seen[i] = Seen { z, n: way, c, ink: false, open, part: n as u16 };
                        });
                    } else {
                        cover(&p, fw, [top, end], |i, k, z| {
                            if z > seen[i].z {
                                seen[i] = Seen { z, n: [0, 0], c: [0; 3], ink: false, open: 255, part: n as u16 };
                                later[i] = (number as u32, [k[0] as f32, k[1] as f32]);
                            }
                        });
                    }
                }
                // The pen goes round what turns away, not over what looks at the viewer.
                if r.hull.is_empty() {
                    continue;
                }
                let o = ids.map(|i| r.hull[i]);
                if !out(&o) && (o[1][0] - o[0][0]) * (o[2][1] - o[0][1]) - (o[2][0] - o[0][0]) * (o[1][1] - o[0][1]) > 0.0 && faces(g, ids) < 0.45 {
                    cover(&o, fw, [top, end], |i, k, z| {
                        if z <= seen[i].z {
                            return;
                        }
                        if holes {
                            let uv = on(g, ids, k);
                            if t.image.solid(uv[0], uv[1]) <= 0.5 {
                                return;
                            }
                        }
                        seen[i] = Seen { z, n: [0, 0], c: t.ink.map(|v| (v * 255.0 + 0.5) as u8), ink: true, open: 255, part: n as u16 };
                        later[i].0 = u32::MAX;
                    });
                }
            }
        }
        settle(&mut seen, &mut later);
        *out = (0..(end - top) / FINE)
            .map(|y| {
                let mut row: Vec<Cell> = Vec::new();
                for x in 0..w {
                    let first = row.len();
                    for j in 0..FINE {
                        for i in 0..FINE {
                            let s = seen[(y * FINE + j) * fw + x * FINE + i];
                            if s.part == u16::MAX {
                                continue;
                            }
                            let c = s.c.map(|v| f64::from(v) / 255.0);
                            let at = match (first..row.len()).find(|k| row[*k].part == s.part && row[*k].ink == s.ink) {
                                Some(k) => k,
                                None => {
                                    row.push(Cell { x: x as u32, z: 0.0, n: Vec3::ZERO, c: [0.0; 3], ink: s.ink, part: s.part, much: 0.0, lit: [1.0; 3], open: 1.0, furrow: 0.0, through: 0.0, edge: [0.0; 2] });
                                    row.len() - 1
                                }
                            };
                            let e = &mut row[at];
                            e.z += f64::from(s.z);
                            if !s.ink {
                                e.n += unfolded(s.n);
                            }
                            (0..3).for_each(|k| e.c[k] += c[k]);
                            e.furrow += f64::from(s.open) / 255.0;
                            e.much += 1.0;
                        }
                    }
                    for e in &mut row[first..] {
                        e.z /= e.much;
                        e.n = e.n.normalized();
                        e.c = e.c.map(|c| c / e.much);
                        e.furrow /= e.much;
                        e.much /= (FINE * FINE) as f64;
                    }
                }
                row
            })
            .collect();
    });
    for (b, band) in bands.into_iter().enumerate() {
        for (j, row) in band.into_iter().enumerate() {
            rows[b * TALL + j] = row;
        }
    }

    // How near the nearest thing is, pixel by pixel.
    let mut near = vec![f32::MIN; w * h];
    for (y, row) in rows.iter().enumerate() {
        for c in row.iter().filter(|c| c.much > 0.2) {
            let i = y * w + c.x as usize;
            near[i] = near[i].max(c.z as f32);
        }
    }
    let place = |x: f64, y: f64, z: f64| view.world((x + 0.5) * FINE as f64, (y + 0.5) * FINE as f64, z);

    // Then what light reaches it.
    let shadow = Shadow::new(m, &stuffs, light);
    let kind = |c: &Cell| &stuffs[ready[c.part as usize].part.toon];
    let k = view.k / FINE as f64;
    // Light on a face follows a rounder form than the face has, as painters lay it.
    let ball = m.parts.iter().find(|p| p.name == "face").map(|p| {
        let (a, b) = p.mesh.pos.iter().fold((Vec3::from_array([f64::MAX; 3]), Vec3::from_array([f64::MIN; 3])), |r, p| (r.0.min(*p), r.1.max(*p)));
        let head = m.bones.iter().find(|b| b.name == "head").map_or((a + b) * 0.5, |b| b.at);
        v(head.x, mix(a.y, b.y, 0.50), head.z)
    });
    by_rows(&mut rows, |y, row| {
        for c in row.iter_mut().filter(|c| !c.ink) {
            let s = kind(c);
            if s.flat {
                continue;
            }
            let p = place(f64::from(c.x), y as f64, c.z);
            if let Some(o) = ball.filter(|_| s.face) {
                c.n = c.n.lerp((p - o).normalized(), 0.62).normalized();
            }
            let spin = grain(c.x as usize, y);
            let to = c.n.dot(light);
            let (sees, thick) = shadow.on(p, c.n, mood.wide * photo.soft, spin, s.face);
            let edge = s.edge * photo.soft.max(0.3);
            let on = ramp(s.turn - edge, s.turn + edge, to) * mix(1.0, sees, photo.shadow.min(1.0));
            c.lit = [on; 3];
            if s.skin > 0.0 && to < 0.35 && thick > 0.0 {
                c.through = (-(thick / 0.011).powi(2)).exp() * ramp(0.35, -0.45, to);
            }
            // How open it is: what stands up around it takes light from the sky away.
            let reach = 0.055;
            let wide = (reach * k * view.nearer(c.z)).clamp(2.0, 90.0);
            let (mut lost, mut all) = (0.0, 0.0);
            for j in 0..DISC.len() {
                let (sn, cs) = (spin * std::f64::consts::TAU).sin_cos();
                let [a, b] = DISC[j];
                let (dx, dy) = ((a * cs - b * sn) * wide, (a * sn + b * cs) * wide);
                let (qx, qy) = (f64::from(c.x) + dx, y as f64 + dy);
                all += 1.0;
                if qx < 0.0 || qy < 0.0 || qx >= w as f64 || qy >= h as f64 {
                    continue;
                }
                let z = near[qy as usize * w + qx as usize];
                if z == f32::MIN {
                    continue;
                }
                let d = place(qx.floor(), qy.floor(), f64::from(z)) - p;
                let l = d.len();
                if l < 1e-5 {
                    continue;
                }
                lost += ((d.dot(c.n) / l) - 0.16).max(0.0) * ramp(1.9 * reach, 0.5 * reach, l);
            }
            c.open = (1.0 - 1.65 * lost / all).clamp(0.0, 1.0);
            // The edge of a thing before what lies far behind it catches the lamps at the back.
            let side = v(c.n.dot(right), c.n.dot(up), 0.0);
            let l = side.len();
            if l > 0.05 {
                let far = (0.0085 * k * view.nearer(c.z)).clamp(1.2, 14.0);
                let free = |r: f64| {
                    let (qx, qy) = (f64::from(c.x) + side.x / l * r, y as f64 - side.y / l * r);
                    if qx < 0.0 || qy < 0.0 || qx >= w as f64 || qy >= h as f64 { return 0.0; }
                    let z = near[qy as usize * w + qx as usize];
                    if z == f32::MIN { 1.0 } else { ramp(0.03, 0.10, c.z - f64::from(z)) }
                };
                let out = 0.5 * free(0.6 * far) + 0.5 * free(far);
                let round = (1.0 - c.n.dot(back).clamp(0.0, 1.0)).raised(2.2);
                let much = out * mix(0.35, 1.0, round);
                c.edge = [much * ramp(-0.15, 0.75, side.x / l * 0.9 + 0.35 * side.y / l), much * ramp(-0.15, 0.75, -side.x / l * 0.9 + 0.35 * side.y / l)];
            }
        }
    });

    // Fine grain of the soft shadows is evened out, over the same thing at the same depth.
    even(&mut rows, w, &|c: &Cell| !c.ink && !kind(c).flat);
    // Light that enters skin comes out beside it.
    if photo.skin > 0.0 {
        spread(&mut rows, w, k * photo.skin, &|c: &Cell| if c.ink { 0.0 } else { kind(c).skin });
    }

    // And last what it looks like.
    let wall = |x: usize, y: usize| photo.backdrop_at(mood, (x as f64 + 0.5) / w as f64, (y as f64 + 0.5) / h as f64);
    let ground = photo.floor.then(|| Ground::new(m, &view, light, h)).flatten();
    let mut out: Vec<Vec<(Rgb, f64)>> = vec![Vec::new(); h];
    by_rows(&mut out, |y, out| {
        *out = (0..w).map(|x| (if photo.clear() { [0.0; 3] } else { let c = wall(x, y); ground.as_ref().map_or(c, |g| g.on(c, x as f64, y as f64)) }, if photo.clear() { 0.0 } else { 1.0 })).collect();
        let row = &rows[y];
        let mut i = 0;
        while i < row.len() {
            let x = row[i].x;
            let (mut sum, mut much) = ([0.0; 3], 0.0);
            while i < row.len() && row[i].x == x {
                let c = &row[i];
                let col = if c.ink {
                    c.c
                } else {
                    let r = ready[c.part as usize].part;
                    let t = &m.toons[r.toon];
                    look(c, t, &m.light(r.toon), m.lights.get(r.toon).is_some(), kind(c), photo, mood, light, view.eye_at(place(f64::from(c.x), y as f64, c.z)), up)
                };
                (0..3).for_each(|k| sum[k] += col[k] * c.much);
                much += c.much;
                i += 1;
            }
            let o = &mut out[x as usize];
            *o = if photo.clear() { (sum.map(|s| s / much), much) } else { ([0, 1, 2].map(|k| sum[k] + o.0[k] * (1.0 - much)), 1.0) };
        }
    });
    let mut out: Vec<(Rgb, f64)> = out.into_iter().flatten().collect();
    if photo.bloom > 0.0 {
        let mut px: Vec<Rgb> = out.iter().map(|p| p.0).collect();
        photo.glow(&mut px, w, h);
        out.iter_mut().zip(px).for_each(|(o, c)| o.0 = c);
    }
    out
}

/// A mesh cut into pieces of a few samples each, every point of them as high as the picture of heights
/// says: its displacement map. None where that would move nothing by as much as a sample.
fn raised(g: &Mesh, high: &crate::paint::Image, deep: f64, view: &View, [w, h]: [f64; 2]) -> Option<Mesh> {
    // Most of a picture of heights lies within a quarter of what it could hold.
    if 0.20 * deep * view.k < 1.0 {
        return None;
    }
    let mut out = Mesh { skin: Vec::new(), quads: Vec::new(), ..g.clone() };
    // Hardly inwards: cloth is thin, and its lining or what is worn under it would look through.
    let lift = |uv: [f64; 2]| ((high.sample(uv[0], uv[1])[0] - 0.5) * deep).max(-0.0006);
    // Where two parts of the picture meet nothing moves, or the cloth would gape there.
    let key = |i: usize| { let p = g.pos[i]; [p.x, p.y, p.z].map(|c| (c * 1e5).round() as i64) };
    let mut first: std::collections::HashMap<[i64; 3], (usize, bool)> = std::collections::HashMap::with_capacity(g.pos.len());
    for i in 0..g.pos.len() {
        let e = first.entry(key(i)).or_insert((i, true));
        e.1 &= g.uv[e.0] == g.uv[i] && g.nrm[e.0].dot(g.nrm[i]) > 0.9;
    }
    let own: Vec<f64> = (0..g.pos.len()).map(|i| f64::from(u8::from(first[&key(i)].1))).collect();
    for i in 0..out.pos.len() {
        out.pos[i] += g.nrm[i] * (lift(g.uv[i].map(f64::from)) * own[i]);
    }
    for t in g.triangles() {
        let p = t.map(|i| view.place(g.pos[i as usize]));
        // What is not in the picture is left as it is.
        let off = |k: usize, most: f64| p.iter().all(|q| q[k] < -8.0) || p.iter().all(|q| q[k] > most + 8.0);
        // How finely an edge is cut depends on it alone, and each cut is half of the last: so two faces
        // meet in the same points along it, and nothing shows through between them.
        let cut = [0, 1, 2].map(|q| {
            let (a, b) = (p[(q + 1) % 3], p[(q + 2) % 3]);
            match (a[0] - b[0]).far(a[1] - b[1]) / 5.0 { l if l < 1.5 => 1, l if l < 3.0 => 2, l if l < 6.0 => 4, _ => 8_usize }
        });
        let n = if off(0, w) || off(1, h) { 1 } else { cut[0].max(cut[1]).max(cut[2]) };
        if n == 1 {
            out.tri(t[0], t[1], t[2]);
            continue;
        }
        let steps = n;
        let places = |i: usize| g.pos[i].to_array().map(|c| (c * 1e7).round() as i64);
        let mut rows: Vec<Vec<u32>> = Vec::with_capacity(n + 1);
        for j in 0..=n {
            rows.push(
                (0..=n - j)
                    .map(|i| {
                        let k = [(n - i - j) as f64 / n as f64, i as f64 / n as f64, j as f64 / n as f64];
                        if let Some(c) = k.iter().position(|k| *k == 1.0) {
                            return t[c];
                        }
                        let sum = |f: &dyn Fn(usize) -> Vec3| f(t[0] as usize) * k[0] + f(t[1] as usize) * k[1] + f(t[2] as usize) * k[2];
                        let uv = [0, 1].map(|c| (0..3).map(|q| k[q] * f64::from(g.uv[t[q] as usize][c])).sum::<f64>());
                        let n = sum(&|i| g.nrm[i]).normalized();
                        out.nrm.push(n);
                        // On an edge that is cut less finely a point lies between two of its own.
                        if let Some(q) = (0..3).find(|q| k[*q] == 0.0 && cut[*q] < steps) {
                            let (a, b, m) = (t[(q + 1) % 3] as usize, t[(q + 2) % 3] as usize, cut[q] as f64);
                            // From the same end for both faces.
                            let (a, b, s) = if places(a) < places(b) { (a, b, k[(q + 2) % 3]) } else { (b, a, k[(q + 1) % 3]) };
                            let at = |s: f64| {
                                let uv = [0, 1].map(|c| mix(f64::from(g.uv[a][c]), f64::from(g.uv[b][c]), s));
                                g.pos[a].lerp(g.pos[b], s) + g.nrm[a].lerp(g.nrm[b], s).normalized() * (lift(uv) * mix(own[a], own[b], s))
                            };
                            let low = (s * m).floor().min(m - 1.0);
                            return out.vert(at(low / m).lerp(at((low + 1.0) / m), s * m - low), uv.map(|c| c as f32));
                        }
                        let free = (0..3).map(|q| k[q] * own[t[q] as usize]).sum::<f64>();
                        out.vert(sum(&|i| g.pos[i]) + n * (lift(uv) * free), uv.map(|c| c as f32))
                    })
                    .collect(),
            );
        }
        for j in 0..n {
            for i in 0..n - j {
                out.tri(rows[j][i], rows[j][i + 1], rows[j + 1][i]);
                if i + 1 < n - j { out.tri(rows[j][i + 1], rows[j + 1][i + 1], rows[j + 1][i]) }
            }
        }
    }
    Some(out)
}

/// Every sample a triangle covers: its number, the shares of the corners and how near it is.
fn cover(t: &[[f64; 3]; 3], w: usize, [top, end]: [usize; 2], mut f: impl FnMut(usize, [f64; 3], f32)) {
    let (lo, hi) = (t[0][1].min(t[1][1]).min(t[2][1]), t[0][1].max(t[1][1]).max(t[2][1]));
    if hi < top as f64 || lo > end as f64 {
        return;
    }
    let area = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1]);
    if area.abs() < 1e-12 {
        return;
    }
    let (left, far) = (t[0][0].min(t[1][0]).min(t[2][0]), t[0][0].max(t[1][0]).max(t[2][0]));
    for y in (lo.floor().max(top as f64) as usize)..(hi.ceil().max(0.0) as usize).min(end) {
        for x in (left.floor().max(0.0) as usize)..(far.ceil().max(0.0) as usize).min(w) {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let e = |a: &[f64; 3], b: &[f64; 3]| ((b[0] - a[0]) * (py - a[1]) - (px - a[0]) * (b[1] - a[1])) / area;
            let k = [e(&t[1], &t[2]), e(&t[2], &t[0]), e(&t[0], &t[1])];
            if k.iter().any(|k| *k < 0.0) {
                continue;
            }
            f((y - top) * w + x, k, (k[0] * t[0][2] + k[1] * t[1][2] + k[2] * t[2][2]) as f32);
        }
    }
}

/// One number for every pixel, taken from the cell that covers most of it.
fn sheet<T: Copy>(rows: &[Vec<Cell>], w: usize, none: T, of: impl Fn(&Cell) -> Option<T>) -> Vec<T> {
    let mut out = vec![none; w * rows.len()];
    let mut most = vec![0.0_f32; w * rows.len()];
    for (y, row) in rows.iter().enumerate() {
        for c in row {
            let i = y * w + c.x as usize;
            if c.much as f32 > most[i] {
                if let Some(v) = of(c) {
                    (out[i], most[i]) = (v, c.much as f32);
                }
            }
        }
    }
    out
}

/// Takes the grain out of shadows and of the shade in narrow places.
fn even(rows: &mut [Vec<Cell>], w: usize, on: &(dyn Fn(&Cell) -> bool + Sync)) {
    let h = rows.len();
    let px = sheet(rows, w, [f32::MIN, 0.0, 0.0, 0.0, 0.0, 0.0], |c| on(c).then_some([c.z as f32, c.lit[0] as f32, c.open as f32, c.n.x as f32, c.n.y as f32, c.n.z as f32]));
    by_rows(rows, |y, row| {
        for c in row.iter_mut().filter(|c| on(c)) {
            let (mut sum, mut lit, mut open) = (0.0, 0.0, 0.0);
            for j in y.saturating_sub(2)..(y + 3).min(h) {
                for i in (c.x as usize).saturating_sub(2)..(c.x as usize + 3).min(w) {
                    let q = &px[j * w + i];
                    if q[0] == f32::MIN || (f64::from(q[0]) - c.z).abs() > 0.008 {
                        continue;
                    }
                    let same = (f64::from(q[3]) * c.n.x + f64::from(q[4]) * c.n.y + f64::from(q[5]) * c.n.z).max(0.0).powi(6);
                    sum += same;
                    lit += same * f64::from(q[1]);
                    open += same * f64::from(q[2]);
                }
            }
            if sum > 0.5 {
                c.lit = [lit / sum; 3];
                c.open = open / sum;
            }
        }
    });
}

/// Light on skin spreads under it, red furthest. `k` is pixels to the metre.
fn spread(rows: &mut [Vec<Cell>], w: usize, k: f64, skin: &(dyn Fn(&Cell) -> f64 + Sync)) {
    let h = rows.len();
    let mut now: Vec<[f32; 4]> = sheet(rows, w, [0.0, 0.0, 0.0, f32::MIN], |c| (skin(c) > 0.0).then(|| [c.lit[0] as f32, c.lit[1] as f32, c.lit[2] as f32, c.z as f32]));
    if now.iter().all(|p| p[3] == f32::MIN) {
        return;
    }
    // Metres that red, green and blue go, a good deal more than in life, as painters show it.
    const FAR: [f64; 3] = [0.0125, 0.0050, 0.0028];
    const TAPS: i64 = 9;
    let most = FAR[0] * k * 2.2;
    if most < 0.7 {
        return;
    }
    for pass in 0..2 {
        let old = now.clone();
        let mut lines: Vec<&mut [[f32; 4]]> = now.chunks_mut(w).collect();
        by_rows(&mut lines, |y, line| {
            for x in 0..w {
                let me = old[y * w + x];
                if me[3] == f32::MIN {
                    continue;
                }
                let (mut sum, mut all) = ([0.0; 3], [0.0; 3]);
                for t in -TAPS..=TAPS {
                    let far = most * t as f64 / TAPS as f64;
                    let (i, j) = if pass == 0 { (x as f64 + far, y as f64) } else { (x as f64, y as f64 + far) };
                    let (i, j) = ((i + 0.5).floor() as i64, (j + 0.5).floor() as i64);
                    if i < 0 || j < 0 || i >= w as i64 || j >= h as i64 {
                        continue;
                    }
                    let q = old[j as usize * w + i as usize];
                    if q[3] == f32::MIN {
                        continue;
                    }
                    // Not from one finger to the next behind it.
                    let deep = (f64::from(q[3] - me[3]) / 0.014).powi(2);
                    for c in 0..3 {
                        let g = (-(far / (FAR[c] * k).max(0.35)).powi(2) - deep).exp();
                        sum[c] += g * f64::from(q[c]);
                        all[c] += g;
                    }
                }
                (0..3).for_each(|c| line[x][c] = (sum[c] / all[c]) as f32);
            }
        });
    }
    by_rows(rows, |y, row| {
        for c in row.iter_mut() {
            let much = skin(c);
            if much > 0.0 {
                let q = now[y * w + c.x as usize];
                if q[3] != f32::MIN && (f64::from(q[3]) - c.z).abs() < 0.02 {
                    (0..3).for_each(|i| c.lit[i] = mix(c.lit[i], f64::from(q[i]), much));
                }
            }
        }
    });
}

/// The colour of a place under all the light there is.
#[expect(clippy::too_many_arguments, reason = "all that light depends on")]
fn look(c: &Cell, t: &crate::model::Toon, l: &crate::finish::Light, own: bool, s: &Stuff, photo: &Photo, mood: &Mood, light: Vec3, eye: Vec3, up: Vec3) -> Rgb {
    let base = c.c;
    if s.flat {
        // Eyes and what is drawn on a face keep their colours, only the hour colours them.
        let k = 0.35 * photo.strength + 0.65 * photo.fill;
        let hour = mix3(mood.sky, mood.color, 0.72);
        return [0, 1, 2].map(|i| (base[i] * k.min(1.0 + 0.5 * (k - 1.0)) * mix(1.0, hour[i], s.hour) * photo.light_color[i] + l.glow[i]).min(1.0));
    }
    let facing = c.n.dot(eye).clamp(0.0, 1.0);
    let aside = (light - eye * (0.86 * light.dot(eye)) + up * 0.25).normalized();
    let shade = if own || t.shade != [1.0; 3] { t.shade } else { s.shade };
    // Shade: the colour of the thing under the sky, or over the floor.
    let high = 0.5 + 0.5 * c.n.dot(up);
    let around = mix3(mood.floor, mood.sky, high);
    let deep = shade.map(|v| v.max(0.02).raised(s.deep));
    let narrow = (1.0 - (1.0 - c.open) * photo.occlusion) * (1.0 - (1.0 - c.furrow) * photo.occlusion.min(1.0));
    // Narrow places are not grey: skin turns red there, cloth takes its own shade once more.
    let hollow = [0, 1, 2].map(|i| mix(s.hollow[i] * deep[i], 1.0, narrow.clamp(0.0, 1.0)));
    // Even in full light the form shows: what leans towards the lamp is brighter than what leans away.
    let form = mix(1.0 - s.form, 1.0 + 0.55 * s.form, smooth(0.5 + 0.72 * c.n.dot(aside)));
    let mut out = [0, 1, 2].map(|i| {
        let on = c.lit[i];
        let sun = photo.light_color[i] * mood.color[i] * photo.strength;
        let dim = deep[i] * around[i] * photo.fill * mix(1.0, photo.light_color[i], 0.35);
        base[i] * mix(dim, sun, on) * hollow[i] * form
    });
    let on = (c.lit[0] + c.lit[1] + c.lit[2]) / 3.0;
    // Through thin skin a lamp behind it glows.
    if c.through > 0.0 {
        let much = 0.55 * c.through * photo.skin.min(1.5) * photo.strength;
        out = [0, 1, 2].map(|i| out[i] + base[i] * [0.62, 0.20, 0.13][i] * much * mood.color[i]);
    }
    // What lies on top of it: the shine of the lamp, and of the sky along the edge.
    let half = (light + eye).normalized();
    let to = c.n.dot(half).clamp(0.0, 1.0);
    let shine = s.shine * photo.shine;
    if shine > 0.0 {
        let spot = to.raised(s.tight) * shine * on * photo.strength;
        let broad = 0.20 * to.raised(0.30 * s.tight) * shine * on * photo.strength;
        let tone = mix3([1.0; 3], base, s.metal);
        out = [0, 1, 2].map(|i| out[i] + (spot + broad) * tone[i] * mood.color[i] * photo.light_color[i] * (1.0 - 0.6 * out[i]));
    }
    if s.sheen > 0.0 {
        // Short threads that stand up catch light where one looks along them.
        let much = s.sheen * photo.shine * (1.0 - facing).raised(2.4) * mix(0.45, 1.0, on) * narrow;
        out = [0, 1, 2].map(|i| out[i] + (0.35 + 0.65 * base[i]) * much * around[i] * (1.0 - 0.5 * out[i]));
    }
    // The lamps at the back.
    for (k, much) in c.edge.into_iter().enumerate() {
        let much = much * photo.rim * s.rim * narrow;
        if much > 0.0 {
            out = [0, 1, 2].map(|i| out[i] + mood.rims[k][i] * much * (0.30 + 0.70 * base[i]) * (1.0 - 0.45 * out[i]));
        }
    }
    let rim = (1.0 - facing).raised(l.narrow);
    [0, 1, 2].map(|i| (out[i] + l.rim[i] * rim + l.glow[i]).clamp(0.0, 1.0))
}

/// The floor under a figure that is seen whole: the shadow it stands in.
struct Ground {
    /// Pixel rows and columns: where the floor begins, and how the shadow lies on it.
    foot: f64,
    k: f64,
    mid: f64,
    /// Places where it touches the floor, across and to the viewer, and how wide each is.
    marks: Vec<[f64; 3]>,
    lean: [f64; 2],
}

impl Ground {
    fn new(m: &Model, view: &View, light: Vec3, h: usize) -> Option<Self> {
        if view.back.y.abs() > 0.5 {
            return None;
        }
        let k = view.k / FINE as f64;
        let low = m.parts.iter().flat_map(|p| &p.mesh.pos).fold(f64::MAX, |a, p| a.min(p.y));
        let on = view.place(v(view.at.x, low, view.at.z));
        let foot = on[1] / FINE as f64;
        // Only where the feet are in the picture.
        if foot > h as f64 || foot < 0.5 * h as f64 {
            return None;
        }
        let mut marks: Vec<[f64; 3]> = Vec::new();
        for p in m.parts.iter().flat_map(|p| &p.mesh.pos).filter(|p| p.y < low + 0.035) {
            let q = [(*p - view.at).dot(view.right), (*p - view.at).dot(view.back)];
            match marks.iter_mut().find(|e| (e[0] / e[2] - q[0]).far(e[1] / e[2] - q[1]) < 0.045) {
                Some(e) => { e[0] += q[0]; e[1] += q[1]; e[2] += 1.0 }
                None => marks.push([q[0], q[1], 1.0]),
            }
        }
        let marks = marks.into_iter().map(|e| [e[0] / e[2], e[1] / e[2], (e[2] / 40.0).min(1.0)]).collect();
        let down = light.y.max(0.3);
        Some(Self { foot, k, mid: on[0] / FINE as f64, marks, lean: [-light.dot(view.right) / down, -light.dot(view.back) / down] })
    }

    fn on(&self, c: Rgb, x: f64, y: f64) -> Rgb {
        // The floor is shown as from a little above, whatever the height of the lens.
        const TILT: f64 = 0.16;
        let (across, near) = ((x - self.mid) / self.k, (y - self.foot) / self.k / TILT);
        if near < -1.6 || near > 1.4 {
            return c;
        }
        let (mut near_by, mut long): (f64, f64) = (0.0, 0.0);
        let l = self.lean[0].far(self.lean[1]).max(1e-6);
        let (ux, uy) = (self.lean[0] / l, self.lean[1] / l);
        for [a, b, much] in &self.marks {
            let (dx, dy) = (across - a, near - b);
            // Close under a sole it is dark, and a little lighter where the leg keeps the sky off.
            let r2 = dx * dx + dy * dy;
            near_by = near_by.max(much * (-r2 / 0.0022).exp()).max(0.55 * much * (-r2 / 0.016).exp());
            // The long shadow of what stands on it, wider and fainter as it goes.
            let (along, beside) = (dx * ux + dy * uy, dx * uy - dy * ux);
            let r = 0.050 + 0.16 * along.max(0.0);
            long = long.max(much * (-(beside * beside) / (r * r)).exp() * ramp(-0.06, 0.02, along) * ramp(1.15, 0.0, along));
        }
        let k = 0.62 * near_by.max(0.0) + 0.42 * long * (1.0 - 0.7 * near_by);
        mix3(c, tint(c, [0.40, 0.38, 0.52]), k)
    }
}
