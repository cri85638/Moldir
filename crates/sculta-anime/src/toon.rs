//! Pictures of a model the way an anime viewer shows it: two flat tones with ink lines, shadows
//! where an illustrator puts them, a rim of light, and eyes that stay readable through the fringe.

use crate::mesh::{ramp, v};
use crate::model::{Kind, Model, Toon};
use crate::paint::{edge, mix3, tint, Rgb};
use sculta_core::math::Vec3;

/// Samples per pixel along each side.
const FINE: usize = 3;
/// Pixel rows drawn together.
const BAND: usize = 48;

/// Where the camera looks from and at: degrees around (0 front, 90 the character's left), degrees
/// up, the point in the middle, the height of the picture in metres there, and the angle the
/// camera sees in degrees (0 draws without perspective).
#[derive(Debug, Clone, Copy)]
pub struct Shot {
    pub around: f64,
    pub up: f64,
    pub at: Vec3,
    pub tall: f64,
    pub lens: f64,
}

struct Camera {
    right: Vec3,
    up: Vec3,
    back: Vec3,
    at: Vec3,
    /// Samples per metre at `at`, and how far away the camera stands.
    k: f64,
    far: f64,
    mid: [f64; 2],
}

impl Camera {
    fn new(s: &Shot, w: usize, h: usize) -> Self {
        let (sa, ca) = s.around.to_radians().sin_cos();
        let (se, ce) = s.up.to_radians().sin_cos();
        let back = v(sa * ce, se, ca * ce);
        let right = v(ca, 0.0, -sa);
        let far = if s.lens > 0.0 { 0.5 * s.tall / (0.5 * s.lens.to_radians()).tan() } else { 1e6 };
        Self { right, up: back.cross(right), back, at: s.at, k: h as f64 / s.tall, far, mid: [w as f64 / 2.0, h as f64 / 2.0] }
    }

    /// Place on the canvas (y down), and how near it is in metres.
    fn place(&self, p: Vec3) -> [f64; 3] {
        let d = p - self.at;
        let z = d.dot(self.back);
        let k = self.k * self.far / (self.far - z).max(0.05 * self.far);
        [self.mid[0] + d.dot(self.right) * k, self.mid[1] - d.dot(self.up) * k, z]
    }

    /// The point drawn at a place on the canvas.
    fn point(&self, x: f64, y: f64, z: f64) -> Vec3 {
        let k = self.k * self.far / (self.far - z).max(0.05 * self.far);
        self.at + self.right * ((x - self.mid[0]) / k) + self.up * ((self.mid[1] - y) / k) + self.back * z
    }

    fn turned(&self, n: Vec3) -> [f32; 3] {
        [n.dot(self.right) as f32, n.dot(self.up) as f32, n.dot(self.back) as f32]
    }
}

/// A vertex on the canvas: position, nearness, and what is blended across the triangle.
#[derive(Clone, Copy)]
struct Dot {
    p: [f64; 3],
    n: [f32; 3],
    uv: [f32; 2],
}

struct Tri {
    d: [Dot; 3],
    /// `2 k + 1` for the surface of toon `k`, `2 k + 2` for its ink line.
    id: u16,
}

/// What is seen at each sample of a few rows of the canvas.
struct Layer {
    w: usize,
    y0: usize,
    rows: usize,
    z: Vec<f32>,
    id: Vec<u16>,
    n: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
}

impl Layer {
    fn new(w: usize, y0: usize, rows: usize) -> Self {
        let n = w * rows;
        Self { w, y0, rows, z: vec![f32::MIN; n], id: vec![0; n], n: vec![[0.0; 3]; n], uv: vec![[0.0; 2]; n] }
    }

    fn fill(&mut self, t: &Tri) {
        let [a, b, c] = t.d.map(|d| d.p);
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if area.abs() < 1e-12 {
            return;
        }
        let span = |k: usize, low: usize, high: usize| {
            let lo = a[k].min(b[k]).min(c[k]);
            let hi = a[k].max(b[k]).max(c[k]);
            ((lo - 0.5).ceil().max(low as f64) as usize, ((hi + 0.5).floor().max(0.0) as usize).min(high))
        };
        let (x0, x1) = span(0, 0, self.w);
        let (y0, y1) = span(1, self.y0, self.y0 + self.rows);
        let inv = 1.0 / area;
        // Weight of a corner: linear across the canvas.
        let side = |p: [f64; 3], q: [f64; 3]| [-(q[1] - p[1]) * inv, (q[0] - p[0]) * inv, ((q[1] - p[1]) * p[0] - (q[0] - p[0]) * p[1]) * inv];
        let e = [side(b, c), side(c, a), side(a, b)];
        for y in y0..y1 {
            let py = y as f64 + 0.5;
            let row = (y - self.y0) * self.w;
            let start = e.map(|e| e[1] * py + e[2]);
            for x in x0..x1 {
                let px = x as f64 + 0.5;
                let w = [start[0] + e[0][0] * px, start[1] + e[1][0] * px, start[2] + e[2][0] * px];
                if w[0] < 0.0 || w[1] < 0.0 || w[2] < 0.0 {
                    continue;
                }
                let z = (w[0] * a[2] + w[1] * b[2] + w[2] * c[2]) as f32;
                let i = row + x;
                if z <= self.z[i] {
                    continue;
                }
                let w = w.map(|w| w as f32);
                self.z[i] = z;
                self.id[i] = t.id;
                self.n[i] = [0, 1, 2].map(|k| w[0] * t.d[0].n[k] + w[1] * t.d[1].n[k] + w[2] * t.d[2].n[k]);
                self.uv[i] = [0, 1].map(|k| w[0] * t.d[0].uv[k] + w[1] * t.d[1].uv[k] + w[2] * t.d[2].uv[k]);
            }
        }
    }
}

/// How far light reaches, seen from the light.
struct Shadow {
    right: Vec3,
    up: Vec3,
    dir: Vec3,
    at: Vec3,
    k: f64,
    z: Vec<f32>,
}

const MAP: usize = 1400;

impl Shadow {
    /// `size` metres around `at` are covered.
    fn cast<'a>(tris: impl Iterator<Item = [&'a Vec3; 3]>, dir: Vec3, at: Vec3, size: f64) -> Self {
        let right = Vec3::Y.cross(dir).normalized();
        let up = dir.cross(right);
        let mut s = Self { right, up, dir, at, k: MAP as f64 / size, z: vec![f32::MIN; MAP * MAP] };
        for t in tris {
            let p = t.map(|p| s.place(*p));
            let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
            if area.abs() < 1e-9 {
                continue;
            }
            let span = |k: usize| {
                let (lo, hi) = p.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p[k]), r.1.max(p[k])));
                (lo.floor().max(0.0) as usize, (hi.ceil().max(0.0) as usize).min(MAP))
            };
            let ((x0, x1), (y0, y1)) = (span(0), span(1));
            for y in y0..y1 {
                for x in x0..x1 {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let e = |a: &[f64; 3], b: &[f64; 3]| ((b[0] - a[0]) * (py - a[1]) - (px - a[0]) * (b[1] - a[1])) / area;
                    let w = [e(&p[1], &p[2]), e(&p[2], &p[0]), e(&p[0], &p[1])];
                    if w.iter().all(|w| *w >= 0.0) {
                        let z = (w[0] * p[0][2] + w[1] * p[1][2] + w[2] * p[2][2]) as f32;
                        let i = y * MAP + x;
                        s.z[i] = s.z[i].max(z);
                    }
                }
            }
        }
        s
    }

    fn place(&self, p: Vec3) -> [f64; 3] {
        let d = p - self.at;
        let half = MAP as f64 / 2.0;
        [half + d.dot(self.right) * self.k, half + d.dot(self.up) * self.k, d.dot(self.dir)]
    }

    /// 1 in the light, 0 behind something that is more than `room` metres nearer to the light.
    fn light(&self, p: Vec3, room: f64) -> f64 {
        let [x, y, z] = self.place(p);
        let (x, y) = (x - 0.5, y - 0.5);
        if x < 0.0 || y < 0.0 || x >= (MAP - 1) as f64 || y >= (MAP - 1) as f64 {
            return 1.0;
        }
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f64, y - j as f64);
        let open = |i: usize, j: usize| f64::from(u8::from(f64::from(self.z[j * MAP + i]) < z + room));
        let a = open(i, j) + (open(i + 1, j) - open(i, j)) * fx;
        let b = open(i, j + 1) + (open(i + 1, j + 1) - open(i, j + 1)) * fx;
        a + (b - a) * fy
    }
}

/// What stands behind a figure.
#[derive(Debug, Clone, Copy)]
pub struct Stage {
    pub top: Rgb,
    pub low: Rgb,
    /// Colour of a large drawn disc, for finished pictures.
    pub disc: Option<Rgb>,
    /// Soft shadow on the floor: middle, half width and half height in picture heights.
    pub floor: Option<[f64; 4]>,
}

impl Stage {
    pub const PLAIN: Self = Self { top: [0.955, 0.962, 0.980], low: [0.868, 0.890, 0.932], disc: None, floor: None };

    /// Light paper in the character's own colours.
    fn mood(m: &Model) -> Self {
        let pale = |c: Rgb, k: f64| mix3(c, [1.0; 3], k);
        Self { top: pale(m.mood[0], 0.86), low: pale(m.mood[1], 0.66), disc: Some(pale(m.mood[1], 0.45)), floor: None }
    }

    /// `x` and `y` in picture heights from the upper left; `wide` is the width.
    fn at(&self, x: f64, y: f64, wide: f64) -> Rgb {
        let mut c = mix3(self.top, self.low, ramp(0.0, 1.0, y));
        if let Some(disc) = self.disc {
            let d = (x - 0.5 * wide).hypot(y - 0.44);
            let r = 0.40 * wide.min(1.0);
            c = mix3(c, disc, 0.55 * edge(d - r, 0.004));
            c = mix3(c, disc, 0.60 * edge((d - r * 1.075).abs() - 0.0016, 0.0024));
            // A field of dots fading out to one side.
            let (u, w) = ((x + y) / 0.030, (x - y) / 0.030);
            let dot = (u.fract() - 0.5).hypot(w.rem_euclid(1.0) - 0.5);
            c = mix3(c, [1.0; 3], 0.55 * edge(dot - 0.30 * ramp(0.75 * wide, 1.25 * wide, x + 0.5 * y), 0.16));
        }
        if let Some([cx, cy, rx, ry]) = self.floor {
            let d = ((x - cx) / rx).hypot((y - cy) / ry);
            c = mix3(c, tint(c, [0.70, 0.70, 0.82]), 0.75 * (1.0 - ramp(0.45, 1.0, d)));
        }
        c
    }
}

/// Everything the rows of a picture are drawn from.
struct Sheet<'a> {
    m: &'a Model,
    cam: Camera,
    stage: &'a Stage,
    w: usize,
    h: usize,
    tris: Vec<Tri>,
    /// Shadows of everything, of what hangs over the face, and of all but the hair.
    all: Shadow,
    face: Shadow,
    bare: Shadow,
    /// Width of the rim of light in samples.
    rim: f64,
}

/// Directions towards the light in the picture: right, up, towards the viewer.
const KEY: [f64; 3] = [0.50, 0.58, 0.82];
const CAST: [f64; 3] = [0.30, 0.86, 0.80];
const FRINGE: [f64; 3] = [0.16, 0.52, 1.0];

fn unit(d: [f64; 3]) -> [f64; 3] {
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-9);
    d.map(|c| c / l)
}

impl Sheet<'_> {
    fn toon(&self, id: u16) -> &Toon {
        &self.m.toons[usize::from((id - 1) / 2)]
    }

    /// Colour of a surface at a sample of the canvas.
    fn surface(&self, l: &Layer, i: usize, x: usize, y: usize) -> Rgb {
        let t = self.toon(l.id[i]);
        let c = t.image.sample(f64::from(l.uv[i][0]), f64::from(l.uv[i][1]));
        if t.glow >= 1.0 {
            return c;
        }
        let n = unit(l.n[i].map(f64::from));
        let at = |room: f64, s: &Shadow| {
            let p = self.cam.point(x as f64 + 0.5, y as f64 + 0.5, f64::from(l.z[i]));
            ramp(0.30, 0.70, s.light(p, room))
        };
        let key = unit(KEY);
        let turn = n[0] * key[0] + n[1] * key[1] + n[2] * key[2];
        let (lit, warm) = match t.kind {
            Kind::Eye => return mix3(tint(c, [0.84, 0.82, 0.92]), c, at(0.004, &self.face)),
            Kind::Drawn => return mix3(tint(c, [0.90, 0.82, 0.84]), c, at(0.004, &self.face)),
            Kind::Face => (ramp(-0.02, 0.05, turn - 0.10).min(at(0.004, &self.face)), 1.0),
            Kind::Skin => (ramp(-0.05, 0.05, turn - 0.16).min(at(0.012, &self.all)), 1.0),
            Kind::Hair => (ramp(-0.04, 0.05, turn - 0.06).min(at(0.010, &self.bare)), 0.0),
            Kind::Cloth => (ramp(-0.04, 0.05, turn - 0.14).min(at(0.016, &self.all)), 0.0),
        };
        let mut out = mix3(tint(c, t.shade), c, lit);
        if warm > 0.0 {
            // Light bleeding through skin where the shadow begins.
            let near = (1.0 - ((turn - 0.10) / 0.16).abs()).max(0.0) * lit;
            out = mix3(out, tint(c, [1.0, 0.86, 0.80]), 0.55 * near);
        }
        if let Some(s) = &t.shine {
            let g = s.sample(0.5 + 0.495 * n[0], 0.5 + 0.495 * n[1]);
            out = [0, 1, 2].map(|k| (out[k] + g[k] * (0.45 + 0.55 * lit)).min(1.0));
        }
        if t.glow > 0.0 {
            out = mix3(out, c, t.glow);
        }
        // A band of even width along edges that face the light.
        let flat = n[0].hypot(n[1]);
        let side = (n[0] * 0.80 + n[1] * 0.60) / flat.max(1e-6);
        if flat > 0.35 && side > 0.0 {
            let strong = match t.kind { Kind::Hair => 0.50, Kind::Skin | Kind::Face => 0.42, _ => 0.34 };
            if self.open_beside(l, i, x, y, [n[0] / flat, -n[1] / flat]) {
                let light = mix3(c.map(|k| (k * 1.30 + 0.10).min(1.0)), [1.0; 3], 0.35);
                out = mix3(out, light, strong * ramp(0.0, 0.45, side) * (0.55 + 0.45 * lit));
            }
        }
        out
    }

    /// Whether there is nothing close behind the edge a little further along `d`.
    fn open_beside(&self, l: &Layer, i: usize, x: usize, y: usize, d: [f64; 2]) -> bool {
        let mut far = self.rim;
        for _ in 0..3 {
            let (px, py) = (x as f64 + d[0] * far, y as f64 + d[1] * far - l.y0 as f64);
            if px < 0.0 || py < 0.0 || px >= l.w as f64 || py >= l.rows as f64 {
                return false;
            }
            let j = py as usize * l.w + px as usize;
            // Step over the ink line.
            if l.id[j] != 0 && l.id[j] % 2 == 0 {
                far += 1.5;
                continue;
            }
            return l.id[j] == 0 || l.z[j] < l.z[i] - 0.045;
        }
        false
    }

    /// Pixels of the rows from `y0` to `y1`.
    fn rows(&self, y0: usize, y1: usize) -> Vec<Rgb> {
        let w = self.w * FINE;
        let pad = self.rim.ceil() as usize + 6;
        let from = (y0 * FINE).saturating_sub(pad);
        let rows = (y1 * FINE + pad).min(self.h * FINE) - from;
        let mut main = Layer::new(w, from, rows);
        // Eyes behind hair, and what one can see through.
        let mut eyes: Option<Layer> = None;
        let mut veil: Option<Layer> = None;
        let (low, high) = (from as f64, (from + rows) as f64);
        for t in &self.tris {
            let (a, b) = t.d.iter().fold((f64::MAX, f64::MIN), |r, d| (r.0.min(d.p[1]), r.1.max(d.p[1])));
            if b < low || a > high {
                continue;
            }
            let toon = self.toon(t.id);
            if toon.alpha < 1.0 {
                veil.get_or_insert_with(|| Layer::new(w, from, rows)).fill(t);
                continue;
            }
            main.fill(t);
            if t.id % 2 == 1 && matches!(toon.kind, Kind::Eye | Kind::Face) {
                eyes.get_or_insert_with(|| Layer::new(w, from, rows)).fill(t);
            }
        }
        let mut out = Vec::with_capacity((y1 - y0) * self.w);
        let (tall, wide) = (self.h as f64, self.w as f64 / self.h as f64);
        for py in y0..y1 {
            for px in 0..self.w {
                let first = (py * FINE - from) * w + px * FINE;
                let one = main.id[first];
                let same = (0..FINE * FINE).all(|s| main.id[first + s / FINE * w + s % FINE] == one);
                let behind = self.stage.at((px as f64 + 0.5) / tall, (py as f64 + 0.5) / tall, wide);
                if same && one == 0 && veil.is_none() {
                    out.push(behind);
                    continue;
                }
                let mut sum = [0.0; 3];
                let mut n = 0.0;
                for s in 0..FINE * FINE {
                    // Inside one surface every other sample is enough.
                    if same && s % 2 == 1 {
                        continue;
                    }
                    let (x, y) = (px * FINE + s % FINE, py * FINE + s / FINE);
                    let i = (y - from) * w + x;
                    let id = main.id[i];
                    let mut c = match id {
                        0 => behind,
                        id if id % 2 == 0 => self.toon(id).ink,
                        _ => self.surface(&main, i, x, y),
                    };
                    if let Some(e) = &eyes {
                        if id != 0 && e.id[i] != 0 && self.toon(id).kind == Kind::Hair {
                            let t = self.toon(e.id[i]);
                            if t.kind == Kind::Eye && main.z[i] - e.z[i] < 0.10 {
                                c = mix3(c, self.surface(e, i, x, y), if t.name == "eye_white" { 0.20 } else { 0.38 });
                            }
                        }
                    }
                    if let Some(g) = &veil {
                        if g.id[i] != 0 && g.z[i] > main.z[i] {
                            let t = self.toon(g.id[i]);
                            let over = if g.id[i] % 2 == 0 { t.ink } else { self.surface(g, i, x, y) };
                            c = mix3(c, over, if g.id[i] % 2 == 0 { 0.8 } else { t.alpha });
                        }
                    }
                    (0..3).for_each(|k| sum[k] += c[k]);
                    n += 1.0;
                }
                out.push(sum.map(|c| c / n));
            }
        }
        out
    }
}

/// Top-row-first RGB pixels of one shot.
pub fn draw(m: &Model, s: &Shot, stage: &Stage, w: usize, h: usize) -> Vec<Rgb> {
    let cam = Camera::new(s, w * FINE, h * FINE);
    let world = |d: [f64; 3]| (cam.right * d[0] + cam.up * d[1] + cam.back * d[2]).normalized();
    let mut tris = Vec::new();
    for part in &m.parts {
        let (g, t) = (&part.mesh, &m.toons[part.toon]);
        let id = 2 * part.toon as u16 + 1;
        let dots: Vec<Dot> = (0..g.pos.len()).map(|i| Dot { p: cam.place(g.pos[i]), n: cam.turned(g.nrm[i]), uv: g.uv[i] }).collect();
        let hull: Vec<Dot> = if t.line > 0.0 {
            // Never thinner than a visible pen. Lines inside a mass of hair or cloth stay behind
            // the next lock unless it stands clear of it.
            let wide = t.line.max(0.40 * FINE as f64 / cam.k);
            let sink = match t.kind { Kind::Hair => 0.0075, Kind::Cloth => 0.0030, _ => 0.0010 };
            (0..g.pos.len())
                .map(|i| {
                    let on = t.line_mask.as_ref().map_or(1.0, |m| m.sample(f64::from(g.uv[i][0]), f64::from(g.uv[i][1]))[1]);
                    let mut p = cam.place(g.pos[i] + g.nrm[i] * (wide * on));
                    p[2] = if on > 0.5 { p[2] - sink } else { f64::from(f32::MIN) };
                    Dot { p, ..dots[i] }
                })
                .collect()
        } else {
            Vec::new()
        };
        // The canvas has y down, so faces towards the viewer turn the other way.
        let front = |d: &[Dot; 3]| (d[1].p[0] - d[0].p[0]) * (d[2].p[1] - d[0].p[1]) - (d[2].p[0] - d[0].p[0]) * (d[1].p[1] - d[0].p[1]) < 0.0;
        for tri in g.triangles() {
            let mut d = tri.map(|i| dots[i as usize]);
            let ahead = front(&d);
            if ahead || t.double_sided {
                if !ahead {
                    d.iter_mut().for_each(|d| d.n = d.n.map(|c| -c));
                }
                tris.push(Tri { d, id });
            }
            if !hull.is_empty() {
                let d = tri.map(|i| hull[i as usize]);
                if !front(&d) {
                    tris.push(Tri { d, id: id + 1 });
                }
            }
        }
    }
    let size = 1.25 * s.tall * (w as f64 / h as f64).max(1.0) * (1.0 + 0.02 * s.lens);
    let cast = |dir: [f64; 3], which: &dyn Fn(&Toon) -> bool| {
        let parts = m.parts.iter().filter(|p| {
            let t = &m.toons[p.toon];
            t.alpha >= 1.0 && t.glow < 1.0 && !matches!(t.kind, Kind::Eye | Kind::Drawn) && which(t)
        });
        Shadow::cast(parts.flat_map(|p| p.mesh.triangles().map(|t| t.map(|i| &p.mesh.pos[i as usize]))), world(dir), s.at, size)
    };
    let sheet = Sheet {
        m,
        stage,
        w,
        h,
        tris,
        all: cast(CAST, &|_| true),
        face: cast(FRINGE, &|t| t.over_face),
        bare: cast(CAST, &|t| t.kind != Kind::Hair),
        // About a hundredth of a head, the same in every picture.
        rim: (0.0021 * cam.k).clamp(1.5, 14.0),
        cam,
    };
    let bands: Vec<(usize, usize)> = (0..h).step_by(BAND).map(|y| (y, (y + BAND).min(h))).collect();
    drawn(&sheet, &bands).concat()
}

#[cfg(target_arch = "wasm32")]
fn drawn(sheet: &Sheet, bands: &[(usize, usize)]) -> Vec<Vec<Rgb>> {
    bands.iter().map(|b| sheet.rows(b.0, b.1)).collect()
}

/// Bands do not depend on each other, so every core takes the next one.
#[cfg(not(target_arch = "wasm32"))]
fn drawn(sheet: &Sheet, bands: &[(usize, usize)]) -> Vec<Vec<Rgb>> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;
    let next = AtomicUsize::new(0);
    let done: Vec<Mutex<Vec<Rgb>>> = bands.iter().map(|_| Mutex::new(Vec::new())).collect();
    let cores = std::thread::available_parallelism().map_or(1, usize::from).min(8);
    std::thread::scope(|s| {
        for _ in 0..cores {
            s.spawn(|| {
                while let Some((i, b)) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|i| bands.get(i).map(|b| (i, b))) {
                    let rows = sheet.rows(b.0, b.1);
                    if let Ok(mut d) = done[i].lock() {
                        *d = rows;
                    }
                }
            });
        }
    });
    done.into_iter().map(|d| d.into_inner().unwrap_or_default()).collect()
}

/// Height of the face mesh in metres, and where its chin is.
fn head_size(m: &Model) -> (f64, f64) {
    m.parts.iter().find(|p| p.name == "face").map_or((0.25, 1.3), |p| {
        let (a, b) = p.mesh.pos.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.y), r.1.max(p.y)));
        (b - a, a)
    })
}

fn shot(m: &Model, name: &str, aspect: f64) -> Option<Shot> {
    let [lo, hi] = m.bounds();
    let head = m.bones.iter().find(|b| b.name == "head").map_or(hi, |b| b.at);
    // The head bone sits a tenth of a head above the chin.
    let (size, _) = head_size(m);
    let mid = v(0.5 * (lo.x + hi.x), 0.5 * (lo.y + hi.y), 0.5 * (lo.z + hi.z));
    let all = |around: f64| {
        let (s, c) = around.to_radians().sin_cos();
        let wide = (hi.x - lo.x) * c.abs() + (hi.z - lo.z) * s.abs();
        Shot { around, up: 0.0, at: mid, tall: ((hi.y - lo.y) * 1.06).max(wide * 1.06 / aspect), lens: 0.0 }
    };
    let near = |around: f64, up: f64, y: f64, tall: f64| Shot { around, up, at: v(head.x, head.y + y * size, head.z + 0.1 * size), tall: tall * size, lens: 17.0 };
    Some(match name {
        "front" => all(0.0),
        "three_quarter" => Shot { up: 3.0, lens: 14.0, ..all(35.0) },
        "left_side" => all(90.0),
        "right_side" => all(-90.0),
        "back" => all(180.0),
        "top" => Shot { up: 90.0, tall: (hi.x - lo.x).max(hi.z - lo.z) * 1.1, ..all(0.0) },
        "face" => near(0.0, 0.0, 0.36, 1.50),
        "face_side" => near(33.0, 2.0, 0.36, 1.50),
        "portrait" => near(20.0, 1.0, 0.02, 2.55 / aspect.clamp(0.7, 1.0)),
        "hero" => {
            let s = all(20.0);
            Shot { up: 4.0, lens: 18.0, tall: s.tall * 1.07, ..s }
        }
        _ => return None,
    })
}

/// The view a name stands for, among those Sculta's previews use.
fn view_name(view: &str) -> &'static str {
    match view {
        "quad" | "all" => "sheet",
        "front" | "f" => "front",
        "back" | "b" => "back",
        // The viewer's right is the character's left.
        "right" | "r" => "left_side",
        "left" | "l" => "right_side",
        "top" | "t" => "top",
        "hero" => "hero",
        "portrait" => "portrait",
        "face" => "face",
        _ => "three_quarter",
    }
}

/// Shadow under the feet, where the view sees the floor from the side.
fn floor(m: &Model, s: &Shot, w: usize, h: usize) -> Option<[f64; 4]> {
    let cam = Camera::new(s, w, h);
    let low = m.bounds()[0].y;
    let on: Vec<[f64; 3]> = m.parts.iter().flat_map(|p| &p.mesh.pos).filter(|p| p.y < low + 0.04).map(|p| cam.place(*p)).collect();
    let (a, b) = on.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p[0]), r.1.max(p[0])));
    let y = on.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
    let tall = h as f64;
    (b > a).then(|| [0.5 * (a + b) / tall, (y - 0.004 * tall) / tall, (0.62 * (b - a) / tall).max(0.03), 0.014 + 0.05 * s.up.to_radians().sin()])
}

/// A PNG of one view, or a sheet with the whole figure from three sides and two close-ups.
///
/// `view` takes the names Sculta's previews use, and `hero`, `portrait` and `face` for finished
/// pictures. A close-up is `front@x,y,z,size` with the point in scene coordinates (Z up, facing
/// `-Y`).
///
/// `single` adds close-ups of the face to the sheet.
pub fn png(m: &Model, view: &str, size: usize, single: bool) -> Option<Vec<u8>> {
    let (w, h, px) = picture(m, view, size, single)?;
    Some(crate::paint::Image::from_pixels(w, h, &px).png().to_vec())
}

/// Width, height and pixels of a view, see [`png`].
pub fn picture(m: &Model, view: &str, size: usize, single: bool) -> Option<(usize, usize, Vec<Rgb>)> {
    let (view, spot) = sculta_core::render::parse_view(view).ok()?;
    let view = view_name(&view);
    if let Some([x, y, z, tall]) = spot {
        let base = shot(m, if view == "sheet" { "front" } else { view }, 1.0)?;
        return Some((size, size, draw(m, &Shot { at: v(x, z, -y), tall, lens: 0.0, ..base }, &Stage::PLAIN, size, size)));
    }
    let [lo, hi] = m.bounds();
    if view != "sheet" {
        // A picture as wide as the scene asks for, within reason.
        let shape = ((hi.x - lo.x).max(hi.z - lo.z) / (hi.y - lo.y).max(1e-6)).clamp(0.62, 1.8);
        let w = match view {
            "top" | "face" => size,
            "portrait" => size * 4 / 5,
            "hero" => (size as f64 * shape.clamp(0.72, 1.6)) as usize,
            _ => (size as f64 * shape) as usize,
        };
        let s = shot(m, view, w as f64 / size as f64)?;
        let mut stage = if matches!(view, "hero" | "portrait") { Stage::mood(m) } else { Stage::PLAIN };
        if !matches!(view, "top" | "face" | "portrait") {
            stage.floor = floor(m, &s, w, size);
        }
        return Some((w, size, draw(m, &s, &stage, w, size)));
    }
    let (h, tall) = (size, size / 2);
    let shape = 1.06 * (hi.x - lo.x).hypot(hi.z - lo.z) / (hi.y - lo.y).max(1e-6);
    let body = (size as f64 * shape.clamp(0.4375, if single { 0.75 } else { 1.0 })) as usize;
    let mut cells: Vec<(usize, usize, usize, usize, &str)> = vec![
        (0, 0, body, h, "front"),
        (body, 0, body, h, "three_quarter"),
        (2 * body, 0, body, h, "back"),
        (3 * body, 0, tall, tall, "face"),
        (3 * body, tall, tall, h - tall, "face_side"),
    ];
    if !single {
        cells.truncate(3);
    }
    let w = 3 * body + if single { tall } else { 0 };
    let mut shots: Vec<Shot> = cells.iter().map(|c| shot(m, c.4, c.2 as f64 / c.3 as f64)).collect::<Option<_>>()?;
    // The whole figures share one scale.
    let most = shots[..3].iter().map(|s| s.tall).fold(0.0, f64::max);
    shots[..3].iter_mut().for_each(|s| s.tall = most);
    let mut px = vec![[0.0; 3]; w * h];
    for (k, ((x, y, cw, ch, _), s)) in cells.iter().zip(&shots).enumerate() {
        let stage = Stage { floor: if k < 3 { floor(m, s, *cw, *ch) } else { None }, ..Stage::PLAIN };
        for (j, row) in draw(m, s, &stage, *cw, *ch).chunks(*cw).enumerate() {
            let at = (y + j) * w + x;
            px[at..at + cw].copy_from_slice(row);
        }
    }
    Some((w, h, px))
}
