//! Hair traced from a picture. A preset gives hair of the same kind; this gives the same hair: the
//! outline of every mass, the ink lines and the lights are drawn as outlines seen from the front
//! (or, for the back, through the head) and laid on a rounded volume. Points are in head heights:
//! `x` to the character's left, `y` up from the chin.

use crate::hair::{ball_normal, Hair, MID};
use crate::mesh::{ramp, v, Mesh};
use crate::paint::{edge, mix3, Image, Rgb};
use sculta_core::math::Vec3;
use std::cell::OnceCell;
use std::collections::HashMap;

type P2 = [f64; 2];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Front,
    Back,
    /// Stands on its own at a depth, such as a stray lock; painted like the front.
    Free,
}

/// One mass of hair: a closed outline and how it lies.
#[derive(Debug, Clone)]
pub struct Panel {
    pub side: Side,
    pub outline: Vec<P2>,
    /// Above the volume.
    pub lift: f64,
    /// How round it is, and where a free one stands (0 the middle of the head, positive in front).
    pub puff: f64,
    pub depth: f64,
    pub color: Option<Rgb>,
}

/// A filled shape painted on the hair: an ink line, a light, a shadow. Later ones cover earlier.
#[derive(Debug, Clone)]
pub struct Mark {
    pub side: Side,
    pub outline: Vec<P2>,
    pub color: Rgb,
}

#[derive(Debug, Clone)]
pub struct Traced {
    /// The volume without stray tips: height, and how far it reaches to both sides.
    pub mass: Vec<[f64; 3]>,
    pub panels: Vec<Panel>,
    pub marks: Vec<Mark>,
    /// Seen between the locks and from below.
    pub inside: Rgb,
    pub ink: Rgb,
    /// Width of the ink line round every mass.
    pub line: f64,
}

/// The picture shows this much of both sides.
const LOW: P2 = [-0.75, -0.25];
const SPAN: f64 = 1.55;
/// Longest edge of the mesh.
const STEP: f64 = 0.045;
const DEPTH: [f64; 2] = [0.480, 0.475];

fn cross(a: P2, b: P2, c: P2) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn area(p: &[P2]) -> f64 {
    (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() * 0.5
}

/// Distance to the outline, and whether the point is inside.
fn near(o: &[P2], p: P2) -> (f64, bool) {
    let (mut d, mut inside) = (f64::MAX, false);
    for i in 0..o.len() {
        let (a, b) = (o[i], o[(i + 1) % o.len()]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-18)).clamp(0.0, 1.0);
        d = d.min((p[0] - a[0] - dx * t).hypot(p[1] - a[1] - dy * t));
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < dx * (p[1] - a[1]) / dy + a[0] {
            inside = !inside;
        }
    }
    (d, inside)
}

/// Triangles of a simple polygon that runs counter-clockwise.
fn ears(p: &[P2]) -> Vec<[usize; 3]> {
    let mut left: Vec<usize> = (0..p.len()).collect();
    let mut out = Vec::new();
    while left.len() > 3 {
        let n = left.len();
        let at = |i: usize| left[i % n];
        // The ear with the best shape, so that no slivers run right across.
        let best = (0..n)
            .filter_map(|i| {
                let (a, b, c) = (at(i + n - 1), at(i), at(i + 1));
                let k = cross(p[a], p[b], p[c]);
                if k <= 0.0 {
                    return None;
                }
                let free = left.iter().all(|q| [a, b, c].contains(q) || cross(p[a], p[b], p[*q]) < 0.0 || cross(p[b], p[c], p[*q]) < 0.0 || cross(p[c], p[a], p[*q]) < 0.0);
                let long = (p[a][0] - p[c][0]).powi(2) + (p[a][1] - p[c][1]).powi(2);
                free.then_some((i, k / long.max(1e-12)))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1));
        // An outline that touches itself has points in a row: drop one.
        let i = best.map_or(0, |b| b.0);
        if best.is_some() {
            out.push([at(i + n - 1), at(i), at(i + 1)]);
        }
        left.remove(i);
    }
    out.push([left[0], left[1], left[2]]);
    out
}

/// Halve every edge longer than `STEP`; neighbours agree because the rule looks at the edge only.
fn refine(pts: &mut Vec<P2>, mut tris: Vec<[usize; 3]>) -> Vec<[usize; 3]> {
    for _ in 0..8 {
        let mut mid: HashMap<(usize, usize), usize> = HashMap::new();
        let mut next = Vec::with_capacity(tris.len() * 2);
        for t in &tris {
            let mut m = [None; 3];
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if (pts[a][0] - pts[b][0]).hypot(pts[a][1] - pts[b][1]) > STEP {
                    m[k] = Some(*mid.entry((a.min(b), a.max(b))).or_insert_with(|| {
                        pts.push([0, 1].map(|i| 0.5 * (pts[a][i] + pts[b][i])));
                        pts.len() - 1
                    }));
                }
            }
            // Turn the triangle until its cut edges come first.
            let turn = match m {
                [None, None, None] => { next.push(*t); continue; }
                [Some(_), Some(_), _] | [Some(_), None, None] => 0,
                [None, Some(_), _] => 1,
                [_, None, Some(_)] => 2,
            };
            let ([a, b, c], [x, y, z]) = ([0, 1, 2].map(|i| t[(i + turn) % 3]), [0, 1, 2].map(|i| m[(i + turn) % 3]));
            match (x, y, z) {
                (Some(x), Some(y), Some(z)) => next.extend([[a, x, z], [x, b, y], [z, y, c], [x, y, z]]),
                (Some(x), Some(y), None) => next.extend([[x, b, y], [a, x, y], [a, y, c]]),
                (Some(x), _, _) => next.extend([[a, x, c], [x, b, c]]),
                _ => next.push(*t),
            }
        }
        let done = mid.is_empty();
        tris = next;
        if done {
            break;
        }
    }
    tris
}

impl Traced {
    pub fn new(h: &Hair) -> Self {
        let c = h.color;
        Self { mass: Vec::new(), panels: Vec::new(), marks: Vec::new(), inside: mix3(c, [0.25, 0.10, 0.08], 0.45), ink: mix3(c, [0.10, 0.07, 0.07], 0.86), line: 0.010 }
    }

    /// How far the volume stands out at a point: 0 at its sides, 1 in the middle.
    fn round(&self, x: f64, y: f64) -> f64 {
        let (k, up) = self.place(x, y);
        ((1.0 - k * k).max(0.0) * (1.0 - up * up)).sqrt()
    }

    /// Sideways place in the volume, 1 at its sides, and height above its widest line.
    fn place(&self, x: f64, y: f64) -> (f64, f64) {
        const PLAIN: [[f64; 3]; 8] = [[-0.2, -0.36, 0.36], [0.2, -0.43, 0.43], [0.5, -0.46, 0.46], [0.7, -0.44, 0.44], [0.85, -0.36, 0.36], [0.95, -0.25, 0.25], [1.02, -0.12, 0.12], [1.05, -0.01, 0.01]];
        let rows: &[[f64; 3]] = if self.mass.len() > 1 { &self.mass } else { &PLAIN };
        let i = rows.windows(2).position(|w| y <= w[1][0]).unwrap_or(rows.len() - 2);
        let (a, b) = (rows[i], rows[i + 1]);
        let t = ((y - a[0]) / (b[0] - a[0]).max(1e-9)).clamp(0.0, 1.0);
        let (l, r) = (a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t);
        let k = (2.0 * (x - 0.5 * (l + r)) / (r - l).max(1e-6)).abs();
        let top = rows[rows.len() - 1][0];
        // Over the widest line a dome, below it straight down.
        (k, ((y - MID.y) / (top - MID.y)).clamp(0.0, 1.0))
    }

    /// The volume at a height: its middle sideways and half its width.
    fn wide(&self, y: f64) -> (f64, f64) {
        let (mut lo, mut hi) = (0.0, 1.5);
        for _ in 0..30 {
            let m = 0.5 * (lo + hi);
            if self.place(m, y).0 < 1.0 { lo = m } else { hi = m }
        }
        let right = lo;
        (lo, hi) = (-1.5, 0.0);
        for _ in 0..30 {
            let m = 0.5 * (lo + hi);
            if self.place(m, y).0 < 1.0 { hi = m } else { lo = m }
        }
        (0.5 * (right + hi), 0.5 * (right - hi))
    }

    /// A band over each side of the head, where the front and the back meet.
    fn side_bands(&self) -> Mesh {
        let mut m = Mesh::default();
        let (rows, across) = (22, 12);
        for side in [1.0, -1.0] {
            let pts: Vec<Vec<Vec3>> = (0..=rows)
                .map(|j| {
                    let t = f64::from(j) / f64::from(rows);
                    let y = 0.31 + 0.53 * t;
                    let (mid, half) = self.wide(y);
                    let up = self.place(mid, y).1;
                    let deep = DEPTH[0] * (1.0 - up * up).sqrt();
                    (0..=across)
                        .map(|i| {
                            let u = f64::from(i) / f64::from(across) * 2.0 - 1.0;
                            let (s, c) = (-u * side * 0.34).sin_cos();
                            // Its edges sink into the hair on both sides of it.
                            let off = 0.0110 - 0.022 * u.powi(4) - 0.022 * (2.0 * t - 1.0).powi(8);
                            v(mid + side * (half + off) * c, y, MID.z + (deep + off) * s)
                        })
                        .collect()
                })
                .collect();
            m.append(&Mesh::grid(&pts, |_, _| [0.002, 0.950]));
        }
        m.nrm = m.pos.iter().map(|p| ball_normal(*p).normalized()).collect();
        m
    }

    fn panel(&self, p: &Panel, clear: &dyn Fn(Vec3, bool) -> Vec3) -> Mesh {
        let mut o = p.outline.clone();
        if area(&o) < 0.0 {
            o.reverse();
        }
        let mut pts = o.clone();
        let tris = refine(&mut pts, ears(&o));
        let back = p.side == Side::Back;
        let way = if back { -1.0 } else { 1.0 };
        let uv = |q: P2| {
            let u = ((q[0] - LOW[0]) / SPAN).clamp(0.0, 1.0);
            [(0.5 * u + if back { 0.5 } else { 0.0 }) as f32, ((q[1] - LOW[1]) / SPAN).clamp(0.0, 1.0) as f32]
        };
        // A free lock is as thick as it is wide: it ends in a point from every side.
        let slim = |y: f64| {
            let (mut l, mut r) = (f64::MAX, f64::MIN);
            for i in 0..o.len() {
                let (a, b) = (o[i], o[(i + 1) % o.len()]);
                if (a[1] - y) * (b[1] - y) <= 0.0 {
                    let x = if (a[1] - b[1]).abs() < 1e-9 { a[0] } else { a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) };
                    (l, r) = (l.min(x), r.max(x));
                }
            }
            ((r - l).max(0.0) / 0.045).clamp(0.08, 1.0)
        };
        let mut m = Mesh::default();
        let mut normals = Vec::new();
        for outer in [true, false] {
            for q in &pts {
                let (d, _) = near(&o, *q);
                let rim = d < 1e-7;
                let bulge = p.puff * if p.side == Side::Free { slim(q[1]) } else { 1.0 } * if p.side == Side::Free { 0.75 + 0.25 * (d / 0.05).min(1.0).sqrt() } else { (d / 0.05).min(1.0).sqrt() };
                let face = if outer { way } else { -way };
                // Front and back meet at the sides of the head: no line there, the surface goes on.
                let (k, up) = self.place(q[0], q[1]);
                let seam = p.side != Side::Free && ((0.90..1.02).contains(&k) || up > 0.93);
                let z = if p.side == Side::Free {
                    MID.z + p.depth + face * bulge
                } else if rim && seam && q[1] > 0.30 {
                    MID.z
                } else {
                    let f = self.round(q[0], q[1]);
                    // The lower back follows the neck.
                    let deep = if back { DEPTH[1] * (0.62 + 0.38 * ramp(0.0, 0.42, q[1])) } else { DEPTH[0] };
                    // Beyond the volume lie the stray tips: front and back stand a little apart there.
                    let stray = 0.012 * ((k - 1.0) / 0.05).clamp(0.0, 1.0);
                    MID.z + way * (stray + deep * f + p.lift * f + if outer { bulge * f.max(0.25) } else { -0.004 * f * (d / 0.02).min(1.0) })
                };
                let at = v(q[0], q[1], z);
                let at = if q[1] < -0.05 { clear(at, !back) } else { at };
                let plain = if p.side == Side::Free { v(0.0, 0.25, 1.0) } else { ball_normal(at) }.normalized();
                let mut n = if outer { plain } else { plain * -1.0 };
                if p.side == Side::Free && !outer {
                    n = v(0.0, 0.25, -1.0).normalized();
                }
                if rim && !seam {
                    // On the rim both faces look away from the outline, which carries the ink line.
                    let mut flat = Vec3::ZERO;
                    for i in 0..o.len() {
                        let (a, b) = (o[i], o[(i + 1) % o.len()]);
                        if near(&[a, b], *q).0 < 1e-7 {
                            flat += v(b[1] - a[1], a[0] - b[0], 0.0).normalized();
                        }
                    }
                    n = (flat.normalized() + if p.side == Side::Free { Vec3::ZERO } else { v(0.0, 0.0, -0.22 * way) }).normalized();
                }
                normals.push(n);
                m.vert(at, if outer || p.side == Side::Free { uv(*q) } else { [0.002, 0.998] });
            }
        }
        let n = pts.len() as u32;
        for t in tris {
            let [a, b, c] = t.map(|i| i as u32);
            let (a, b) = if back { (b, a) } else { (a, b) };
            m.tri(a, b, c);
            m.tri(b + n, a + n, c + n);
        }
        if p.side == Side::Free {
            // Walls round the rim give a thin lock its thickness.
            let mut used: HashMap<(u32, u32), ()> = HashMap::new();
            let faces: Vec<[u32; 4]> = m.quads.iter().copied().filter(|q| q[0] < n).collect();
            let sides = |q: &[u32; 4]| [(q[0], q[1]), (q[1], q[2]), (q[2], q[0])];
            faces.iter().flat_map(sides).for_each(|e| { used.insert(e, ()); });
            for (a, b) in faces.iter().flat_map(sides) {
                if !used.contains_key(&(b, a)) {
                    m.quad(b, a, a + n, b + n);
                }
            }
        }
        m.nrm = normals;
        m
    }

    pub fn build(&self, clear: &dyn Fn(Vec3, bool) -> Vec3) -> Mesh {
        let mut m = Mesh::default();
        for p in &self.panels {
            m.append(&self.panel(p, clear));
        }
        if [Side::Front, Side::Back].iter().all(|s| self.panels.iter().any(|p| p.side == *s)) {
            m.append(&self.side_bands());
        }
        m
    }

    pub fn paint(&self, base: Rgb) -> Image {
        const N: usize = 1024;
        let px: OnceCell<Vec<Rgb>> = OnceCell::new();
        let draw = || {
            let mut px = vec![base; 2 * N * N];
            let k = N as f64 / SPAN;
            let front: Vec<&Panel> = self.panels.iter().filter(|p| p.side == Side::Front).collect();
            let mut fill = |side: Side, o: &[P2], c: Rgb, grow: f64| {
                let shift = if side == Side::Back { N } else { 0 };
                let span = |i: usize| {
                    let (lo, hi) = o.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p[i]), a.1.max(p[i])));
                    let at = |x: f64| ((x - LOW[i]) * k).clamp(0.0, N as f64 - 1.0) as usize;
                    at(lo - grow - 2.0 / k)..=at(hi + grow + 2.0 / k)
                };
                for y in span(1) {
                    for x in span(0) {
                        let at = [LOW[0] + (x as f64 + 0.5) / k, LOW[1] + (y as f64 + 0.5) / k];
                        // A free lock shares the picture with the front, which lies over it.
                        if side == Side::Free && front.iter().any(|p| { let (d, inside) = near(&p.outline, at); inside && d > 0.004 }) {
                            continue;
                        }
                        let (d, inside) = near(o, at);
                        let t = edge(if inside { -d } else { d } - grow, 1.4 / k);
                        let p = &mut px[y * 2 * N + x + shift];
                        *p = mix3(*p, c, t);
                    }
                }
            };
            for p in &self.panels {
                if let Some(c) = p.color {
                    fill(p.side, &p.outline, c, 0.012);
                }
            }
            for m in &self.marks {
                fill(m.side, &m.outline, m.color, 0.0);
            }
            px
        };
        Image::paint(2 * N, N, |u, w| {
            if u < 0.01 && w > 0.98 {
                return self.inside;
            }
            if u < 0.01 && (0.93..0.97).contains(&w) {
                return base;
            }
            let (x, y) = ((u * 2.0 * N as f64) as usize, (w * N as f64) as usize);
            px.get_or_init(draw)[y.min(N - 1) * 2 * N + x.min(2 * N - 1)]
        })
    }
}
