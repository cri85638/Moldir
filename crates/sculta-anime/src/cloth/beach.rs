//! What is sewn on suits: cords and the bows they are tied in, rings, buckles, buttons and zips,
//! flounces and fringe. All of it is laid on the skin of the body it is for.

use super::suit::{Fit, Suit};
use super::trims::Seam;
use super::{edge, hex, lookup, mix, mix3, ramp, smooth, times, v, weave, Image, Mesh, Piece, Rgb, Tailor, Weave, SAILOR};
use crate::body::Form;
use sculta_core::math::Vec3;
use std::f64::consts::PI;

const METAL: u32 = 0xd9b45a;

/// The skin to lay things on.
struct Ground<'a> {
    t: &'a Tailor<'a>,
    fit: &'a Fit<'a>,
    form: Form,
    tris: Vec<[Vec3; 3]>,
    /// Which of them reach into each of the bands of a hand's breadth or less, from below.
    bands: Vec<Vec<u32>>,
}

/// How high such a band is, in metres.
const BAND: f64 = 0.012;

impl<'a> Ground<'a> {
    /// The skin and what is worn on it so far.
    fn new(t: &'a Tailor<'a>, fit: &'a Fit<'a>, worn: &Mesh) -> Self {
        let net = t.net();
        let mut tris = Vec::new();
        for q in net.faces.iter().filter(|q| q.iter().all(|i| net.arm[*i as usize] < 0.10)) {
            let p = q.map(|i| net.pos[i as usize]);
            for f in [[p[0], p[1], p[2]], [p[0], p[2], p[3]]] {
                tris.extend([f, f.map(|p| v(-p.x, p.y, p.z))]);
            }
        }
        tris.extend(worn.triangles().map(|t| t.map(|i| worn.pos[i as usize])));
        let mut bands: Vec<Vec<u32>> = Vec::new();
        for (i, t) in tris.iter().enumerate() {
            let y = t.map(|p| (p.y / BAND).max(0.0) as usize);
            let high = y[0].max(y[1]).max(y[2]);
            if bands.len() <= high { bands.resize(high + 1, Vec::new()) }
            for b in y[0].min(y[1]).min(y[2])..=high { bands[b].push(i as u32) }
        }
        Self { t, fit, form: t.fig.torso(0.0), tris, bands }
    }

    /// Where the way out from a place inside leaves the body.
    fn hit(&self, o: Vec3, d: Vec3) -> Option<f64> {
        let all: Vec<u32>;
        let some = if d.y == 0.0 { self.bands.get((o.y / BAND).max(0.0) as usize).map_or(&[][..], |b| b) } else { all = (0..self.tris.len() as u32).collect(); &all };
        some.iter().map(|i| &self.tris[*i as usize]).filter_map(|[a, b, c]| {
            let (e, f) = (*b - *a, *c - *a);
            let h = d.cross(f);
            let k = e.dot(h);
            if k.abs() < 1e-12 { return None }
            let s = o - *a;
            let u = s.dot(h) / k;
            let q = s.cross(e);
            let w = d.dot(q) / k;
            (u >= -1e-6 && w >= -1e-6 && u + w <= 1.0 + 1e-6).then(|| f.dot(q) / k).filter(|t| *t > 0.0)
        }).reduce(f64::max)
    }

    /// A place round the trunk: the way from the front, the height, and how far off the skin.
    fn round(&self, a: f64, share: f64, off: f64) -> Vec3 {
        let y = self.t.fig.y(share);
        let (o, d) = (v(0.0, y, self.fit.mid(share, -1.0)), v(a.sin(), 0.0, a.cos()));
        let plain = self.form.at(a, y);
        let own = v(plain.x, 0.0, plain.z - o.z).len();
        let far = self.hit(o, d).unwrap_or(own).clamp(0.8 * own, 1.12 * own + 0.010 + 0.060 * ramp(2.0, 1.4, a.abs()));
        o + d * (far + off)
    }

    /// Straight in front of a place, or behind it. `x` is given by the width of the shoulders.
    fn facing(&self, x: f64, share: f64, off: f64, back: bool) -> Vec3 {
        let (x, y) = (x * self.t.fig.shoulder().x, self.t.fig.y(share));
        let o = v(x, y, self.fit.mid(share, -1.0));
        let d = if back { v(0.0, 0.0, -1.0) } else { v(0.0, 0.0, 1.0) };
        o + d * (self.hit(o, d).unwrap_or(0.03) + off)
    }

    /// Over a shoulder, from the front at 0 to the back at 1.
    fn across(&self, x: f64, t: f64, off: f64) -> Vec3 {
        let j = self.t.fig.shoulder();
        let o = v(x * j.x, self.t.fig.y(0.895), j.z);
        let (s, c) = (PI * t).sin_cos();
        let d = v(0.0, s, c);
        o + d * (self.hit(o, d).unwrap_or(0.04) + off)
    }

    /// Round the neck.
    fn neck(&self, a: f64, share: f64, off: f64) -> Vec3 { self.form.at(a, self.t.fig.y(share)) + v(a.sin(), 0.0, a.cos()) * off }
}

/// The same line with its corners drawn round.
fn eased(mut p: Vec<Vec3>, rounds: usize) -> Vec<Vec3> {
    for _ in 0..rounds {
        let old = p.clone();
        for i in 1..p.len() - 1 { p[i] = old[i] * 0.5 + (old[i - 1] + old[i + 1]) * 0.25 }
    }
    p
}

/// A round bar bent into a ring that faces `n`: as wide and as high as `r` says.
fn torus(at: Vec3, n: Vec3, r: [f64; 2], thick: f64, square: f64) -> Mesh {
    let x = Vec3::Y.cross(n).normalized();
    let up = n.cross(x).normalized();
    let place = |i: usize| {
        let (s, c) = (i as f64 / 28.0 * 2.0 * PI).sin_cos();
        let bend = |v: f64| v.signum() * v.abs().powf(square);
        at + x * (r[0] * bend(c)) + up * (r[1] * bend(s))
    };
    let rings: Vec<Vec<Vec3>> = (0..=28).map(|i| {
        let (p, out) = (place(i % 28), (place(i % 28) - at).normalized());
        (0..8).map(|k| { let (s, c) = (f64::from(k) / 8.0 * 2.0 * PI).sin_cos(); p + out * (thick * c) + n * (thick * s) }).collect()
    }).collect();
    crate::mesh::tube(&rings, |u, j| [u as f32, j as f32 / 28.0], false, false)
}

impl<'a> Tailor<'a> {
    fn sewn(&self, out: &mut Vec<Piece>, name: &'static str, mut m: Mesh, image: Image) {
        m.smooth_normals();
        self.weigh(&mut m);
        out.push(Piece { name, mesh: m, image, double_sided: true });
    }

    fn rope(&self, out: &mut Vec<Piece>, path: &[Vec3], r: f64, c: Rgb) {
        self.sewn(out, "cords", super::cord(path, |_| r), Image::flat(c));
    }

    /// A band along a line that lies flat on what is below: `out_of` is the way off it, `wide` half of
    /// how wide it is along its length.
    fn tape(path: &[Vec3], out_of: impl Fn(usize) -> Vec3, wide: impl Fn(f64) -> f64, thick: f64) -> Mesh {
        let n = path.len();
        let rows: Vec<Vec<Vec3>> = (0..=4).map(|k| (0..n).map(|i| {
            let along = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalized();
            let up = out_of(i);
            let side = along.cross(up).normalized();
            let k = f64::from(k) / 2.0 - 1.0;
            path[i] + side * (k * wide(i as f64 / (n - 1) as f64)) + up * (0.0004 * (1.0 - k * k))
        }).collect()).collect();
        let mut m = Mesh::grid(&rows, |j, i| [(i as f64 / (n - 1) as f64) as f32, j as f32 / 4.0]);
        // Its face looks away from what it lies on.
        let q = m.quads[0].map(|i| m.pos[i as usize]);
        if (q[1] - q[0]).cross(q[2] - q[0]).dot(out_of(0)) < 0.0 { m.quads.iter_mut().for_each(|q| q.reverse()) }
        m.thicken(thick);
        m
    }

    /// Straps over both shoulders, from the edge in front to the one behind. They are drawn tight: they lie
    /// on what stands out and go straight across what does not.
    fn shoulder_straps(&self, out: &mut Vec<Piece>, g: &Ground, x: f64, ends: [f64; 2], half: f64, c: Rgb) {
        const N: usize = 44;
        let f = self.fig;
        let joint = f.shoulder();
        let o = v(x * joint.x, f.y(0.885), joint.z);
        let off = 0.0016;
        let ends = [g.facing(x, ends[0], off + 0.0012, false), g.facing(x, ends[1], off + 0.0012, true)];
        let turn = ends.map(|p| { let t = (p.y - o.y).atan2(p.z - o.z); if t < -0.5 * PI { t + 2.0 * PI } else { t } });
        let way: Vec<f64> = (0..=N).map(|i| mix(turn[0], turn[1], i as f64 / N as f64)).collect();
        let place = |a: f64, r: f64| o + v(0.0, a.sin(), a.cos()) * r;
        let own: Vec<f64> = way.iter().map(|a| g.hit(o, v(0.0, a.sin(), a.cos())).unwrap_or(0.04) + off).collect();
        let mut r = own.clone();
        (r[0], r[N]) = ((ends[0] - o).len(), (ends[1] - o).len());
        let step = (way[1] - way[0]).cos();
        for _ in 0..500 { for i in 1..N { r[i] = (2.0 * r[i - 1] * r[i + 1] * step / (r[i - 1] + r[i + 1])).max(own[i]) } }
        let path = eased(way.iter().zip(&r).map(|(a, r)| place(*a, *r)).collect(), 2);
        // Its face looks out of the shoulder, square to its way.
        let up: Vec<Vec3> = (0..=N).map(|i| { let along = (path[(i + 1).min(N)] - path[i.max(1) - 1]).normalized(); let n = Vec3::X.cross(along).normalized(); let n = if n.dot(path[i] - o) < 0.0 { n * -1.0 } else { n }; (n + v(0.30 * ramp(0.0, 0.10, path[i].y - o.y), 0.0, 0.0)).normalized() }).collect();
        let one = Self::tape(&path, |i| up[i], |_| half, 0.0012);
        let mut m = one.clone();
        m.append(&one.mirrored());
        m.smooth_normals();
        let long: f64 = path.windows(2).map(|w| (w[1] - w[0]).len()).sum();
        self.sewn(out, "straps", m, Image::paint(512, 32, move |u, w| super::seam(super::seam(c, (w - 0.14) * 2.0 * half, u * long, true), (0.86 - w) * 2.0 * half, u * long, true)));
    }

    /// A bow on the trunk with ends that hang down over it.
    fn bow_on(&self, out: &mut Vec<Piece>, g: &Ground, [a, share]: [f64; 2], [r, wide, long]: [f64; 3], off: f64, c: Rgb) {
        let f = self.fig;
        let at = g.round(a, share, off + 0.10 * r);
        let n = v(a.sin(), 0.0, a.cos());
        let girth = v(at.x, 0.0, at.z - g.fit.mid(share, -1.0)).len();
        let falls = |side: f64, t: f64, k: f64| {
            let s = share - (0.06 * r + long * t) / (f.y(1.0) - f.y(0.0));
            let a = a + (side * (0.12 + 0.55 * t) * r + k) / girth;
            let (low, high) = (g.round(a, s, off + 0.002), at);
            // Straight down from the knot where the body goes back below it.
            let far = |p: Vec3| (p - v(0.0, p.y, g.fit.mid(s, -1.0))).dot(n);
            low + n * (0.6 * (far(high) - 0.10 * r - far(low))).max(0.0)
        };
        let mut m = Self::tied(at, n, r, wide, &falls);
        m.smooth_normals();
        self.weigh(&mut m);
        out.push(Piece { name: "ribbon", mesh: m, image: Self::tied_image(c), double_sided: true });
    }

    /// A cord from the top of a cup up round the neck, tied there.
    fn round_the_neck(&self, out: &mut Vec<Piece>, g: &Ground, [x, share]: [f64; 2], r: f64, c: Rgb, bow: bool) {
        let half = |side: f64| -> Vec<Vec3> {
            let mut p: Vec<Vec3> = (0..=16).map(|i| { let t = f64::from(i) / 16.0; g.facing(side * mix(x, 0.40, smooth(t)), mix(share, 0.956, t), r + 0.0012 + 0.0016 * (PI * t).sin(), false) }).collect();
            p.extend((0..=10).map(|i| { let t = f64::from(i) / 10.0; g.neck(side * mix(1.15, PI, t), mix(0.968, 0.984, smooth(t * 1.4)), r + 0.0030) }));
            p
        };
        let mut p = half(1.0);
        p.extend(half(-1.0).into_iter().rev().skip(1));
        let p = eased(p, 3);
        let nape = p[p.len() / 2];
        self.rope(out, &p, r, c);
        if bow {
            let long = 0.085;
            let falls = |side: f64, t: f64, k: f64| {
                let y = nape.y - 0.004 - long * t;
                let x = side * (0.004 + 0.018 * t) + k;
                let skin = g.facing(x / self.fig.shoulder().x, self.fig.share(y).min(0.950), 0.0030, true);
                v(x, y, skin.z.min(nape.z - 0.002))
            };
            let mut m = Self::tied(nape + v(0.0, 0.0, -0.004), v(0.0, 0.0, -1.0), 0.022, 1.6 * r, &falls);
            m.smooth_normals();
            self.weigh(&mut m);
            out.push(Piece { name: "ribbon", mesh: m, image: Self::tied_image(c), double_sided: true });
        }
    }

    /// A short skirt of cloth that hangs from a line round the trunk, wider than the line is long.
    fn flounce(&self, out: &mut Vec<Piece>, g: &Ground, top: &dyn Fn(f64) -> f64, deep: f64, s: &Suit, colors: [Rgb; 2], off: f64) {
        const AROUND: usize = 132;
        const ROWS: usize = 7;
        let f = self.fig;
        let waves = 13.0;
        let columns: Vec<Vec<Vec3>> = (0..AROUND).map(|i| {
            let a = -PI + 2.0 * PI * i as f64 / AROUND as f64;
            let high = top(a);
            let d = v(a.sin(), 0.0, a.cos());
            let start = g.round(a, high, off);
            let far = |p: Vec3, share: f64| v(p.x, 0.0, p.z - g.fit.mid(share, -1.0)).len();
            let first = far(start, high);
            // No two waves are alike.
            let turn = waves * a + 0.8 * (2.0 * a + 0.6).sin() + 0.6 * (3.0 * a + 2.1).sin();
            (0..=ROWS).map(|j| {
                let t = j as f64 / ROWS as f64;
                let y = f.y(high) - deep * t;
                let share = f.share(y);
                // An edge that lies between two rows holds out both.
                let row = deep / ROWS as f64;
                let body = [-1.0, -0.5, 0.0, 0.5, 1.0].iter().map(|k| { let s = f.share(y + k * row); far(g.round(a, s, off), s) }).fold(0.0, f64::max);
                let r = (first + 0.20 * deep * t).max(body) + deep * 0.36 * t.powf(0.8) * (0.5 + 0.5 * turn.cos());
                v(0.0, y, g.fit.mid(share, -1.0)) + d * r
            }).collect()
        }).collect();
        let rows: Vec<Vec<Vec3>> = (0..=ROWS).rev().map(|j| (0..=AROUND).map(|i| columns[i % AROUND][j]).collect()).collect();
        let round = columns.iter().zip(columns.iter().cycle().skip(1)).map(|(a, b)| (a[ROWS] - b[ROWS]).len()).sum::<f64>();
        let mut m = Mesh::grid(&rows, |j, i| [(i as f64 / AROUND as f64) as f32, (j as f64 / ROWS as f64) as f32]);
        m.thicken(0.0014);
        m.smooth_normals();
        self.weigh(&mut m);
        let ink = s.ink.unwrap_or(weave::ink_for(s.weave, colors[0]));
        let cloth = super::relief::Flat { fabric: s.fabric, size: [round, deep], lay: super::relief::Lay::Whole };
        let image = Image::paint(2048, 256, |u, w| {
            let p = if s.weave == Weave::Plain || colors[0] != s.color { colors[0] } else { weave::woven(s.weave, [u * round, w * deep], colors[0], ink) };
            let p = if colors[0] == colors[1] { p } else { mix3(p, colors[1], edge(w * deep - 0.0042, 0.0008)) };
            super::seam(cloth.on(p), w * deep - 0.0050, u * round, true)
        });
        out.push(Piece { name: "flounce", mesh: m, image, double_sided: true });
    }

    /// Strands that hang from a line round the trunk.
    fn fringe(&self, out: &mut Vec<Piece>, g: &Ground, top: &dyn Fn(f64) -> f64, deep: f64, c: Rgb, off: f64) {
        const MANY: i32 = 92;
        let f = self.fig;
        let mut m = Mesh::default();
        for i in 0..MANY {
            let a = -PI + 2.0 * PI * f64::from(i) / f64::from(MANY);
            let high = top(a);
            let d = v(a.sin(), 0.0, a.cos());
            let along = v(a.cos(), 0.0, -a.sin());
            let first = (g.round(a, high, off) - v(0.0, f.y(high), g.fit.mid(high, -1.0))).dot(d);
            let long = deep * (0.90 + 0.20 * crate::paint::hash(i64::from(i) * 13 + 3));
            let lean = 0.10 * (crate::paint::hash(i64::from(i) * 7 + 1) - 0.5);
            let rows: Vec<Vec<Vec3>> = (0..=5).rev().map(|j| {
                let t = f64::from(j) / 5.0;
                let y = f.y(high) - long * t;
                let share = f.share(y);
                let body = (g.round(a, share, off) - v(0.0, y, g.fit.mid(share, -1.0))).dot(d);
                let p = v(0.0, y, g.fit.mid(share, -1.0)) + d * (first + 0.05 * long * t).max(body) + along * (lean * long * t);
                [-1.0, 1.0].map(|k| p + along * (k * 0.0022)).to_vec()
            }).collect();
            let mut one = Mesh::grid(&rows, |j, i| [i as f32, j as f32 / 5.0]);
            one.thicken(0.0016);
            m.append(&one);
        }
        let dark = times(c, 0.80);
        self.sewn(out, "fringe", m, Image::paint(16, 64, |u, _| mix3(c, dark, edge(0.25 - (u - 0.5).abs(), 0.2))));
    }

    /// Two ends of a cord that hang from a waistband in front.
    fn drawstring(&self, out: &mut Vec<Piece>, g: &Ground, share: f64, c: Rgb, off: f64) {
        for side in [1.0, -1.0] {
            let long = if side > 0.0 { 0.062 } else { 0.052 };
            let p: Vec<Vec3> = (0..=9).map(|i| { let t = f64::from(i) / 9.0; g.facing(side * (0.030 + 0.075 * smooth(t)), share - long * t / 1.45, off + 0.0018 + 0.003 * (PI * t).sin(), false) }).collect();
            self.rope(out, &eased(p, 2), 0.0018, c);
        }
    }

    fn zip(&self, out: &mut Vec<Piece>, g: &Ground, from: f64, to: f64, off: f64) {
        let high = |s: f64| if s > 0.955 { g.neck(0.0, s, 0.0) + v(0.0, 0.0, off + 0.0055) } else { g.facing(0.0, s, off, false) };
        let p: Vec<Vec3> = eased((0..=30).map(|i| high(mix(from, to, f64::from(i) / 30.0))).collect(), 4);
        let n = |_: usize| v(0.0, 0.0, 1.0);
        let (a, b) = (hex(0xe9edf4), hex(0x9aa3b5));
        self.sewn(out, "cords", Self::tape(&p, n, |_| 0.0036, 0.0012), Image::paint(512, 16, |u, w| if (w - 0.5).abs() < 0.22 { mix3(a, b, edge(((u * 130.0).fract() - 0.5).abs() - 0.22, 0.1)) } else { a }));
        let at = p[2] + v(0.0, 0.0, 0.0028);
        let pull: Vec<Vec3> = (0..=3).map(|i| at + v(0.0, -0.0045 * f64::from(i), 0.0)).collect();
        self.sewn(out, "buckle", Self::tape(&pull, n, |_| 0.0030, 0.0016), Image::flat(hex(METAL)));
    }

    /// The cord in the waistband of shorts or trousers for the beach.
    pub(super) fn laced(&self, out: &mut Vec<Piece>, band: f64) {
        let fit = self.fit("");
        let g = Ground::new(self, &fit, &out.iter().rfind(|p| p.name == "trousers").expect("trousers").mesh);
        let white = hex(0xfbfcff);
        if self.outfit.finish != super::Finish::Board { return self.drawstring(out, &g, band - 0.012, white, 0.0006) }
        // Laced crosswise, and tied.
        for side in [1.0, -1.0] {
            for row in 0..2 {
                let y = band - 0.006 - 0.0075 * f64::from(row);
                let p: Vec<Vec3> = (0..=5).map(|i| { let t = f64::from(i) / 5.0; g.facing(side * mix(-0.055, 0.055, t), mix(y, y - 0.0065, t), 0.0022 + if side > 0.0 { 0.0014 } else { 0.0 }, false) }).collect();
                self.rope(out, &p, 0.0014, white);
            }
        }
        self.drawstring(out, &g, band - 0.022, white, 0.0010);
    }

    pub(super) fn sarong_cover(&self) -> crate::drape::Cover {
        let open = 0.06 + 0.10 * self.outfit.flare;
        self.fig.skirt_cover(self.band(), 0.0060, [0.7 * open, open, 0.6 * open])
    }

    /// A cloth wound once and a half round the hips, held by a knot at the left. Its edge falls from there.
    pub(super) fn sarong(&self, out: &mut Vec<Piece>) {
        let (f, o) = (self.fig, self.outfit);
        let band = self.band();
        let tall = band - o.hem;
        let cover = self.sarong_cover();
        const KNOT: f64 = 0.98;
        let (nj, ni) = (((tall / 0.022).ceil() as usize).clamp(8, 26), 110);
        let all = 2.0 * PI + 0.95;
        let rows: Vec<Vec<Vec3>> = (0..=nj).map(|j| {
            let down = 1.0 - j as f64 / nj as f64;
            (0..=ni).map(|i| {
                // From the edge that lies on top, over the front and round the back to under it again.
                let t = i as f64 / ni as f64;
                let a = KNOT - t * all;
                // The corner on top is drawn up to the knot, and what falls from there spreads.
                let drawn = ramp(0.20, 0.0, t);
                let hem = o.hem + tall * (0.26 * drawn.powi(2) + 0.030 * (2.0 * a).cos());
                let s = mix(band - 0.004 * (a - KNOT).cos().min(0.0).abs(), hem, down);
                let under = smooth((t - 0.86) / 0.08);
                let fan = 0.0060 * down * ramp(0.62, 0.10, t) * (t * 62.0 / (0.35 + down)).cos() + 0.0045 * down * (a * 6.0 + 0.8).cos();
                let r = cover.far(a, f.y(s));
                let edge_out = 0.016 * down.powi(2) * ramp(0.07, 0.0, t);
                cover.at(a, f.y(s)) + v(a.sin(), 0.0, a.cos()) * (0.0040 * (1.0 - under) + fan * (r / 0.15) + edge_out)
            }).collect()
        }).collect();
        let mut m = Mesh::grid(&rows, |j, i| [(1.0 - i as f64 / ni as f64) as f32, (j as f64 / nj as f64) as f32]);
        let q = m.quads[(nj / 2) * ni + ni / 3].map(|i| m.pos[i as usize]);
        let mid = (q[0] + q[2]) * 0.5;
        if (q[1] - q[0]).cross(q[3] - q[0]).dot(v(mid.x, 0.0, mid.z)) < 0.0 { m.quads.iter_mut().for_each(|q| q.reverse()) }
        m.thicken(0.0014);
        m.smooth_normals();
        self.weigh_skirt(&mut m, band);
        let c = o.bottom_color;
        let weave = o.pattern.weave();
        let ink = o.ink[1].unwrap_or(weave::ink_for(weave, c));
        let round = all * cover.far(0.5 * PI, f.y(mix(o.hem, band, 0.4)));
        let high = tall * (f.y(1.0) - f.y(0.0));
        let cloth = super::relief::Flat { fabric: self.fabric(1), size: [round, high], lay: super::relief::Lay::Whole };
        let rim = o.bottom_trim;
        let image = Image::paint(2048, 1024, |u, w| {
            let p = if weave == Weave::Plain { c } else { weave::woven(weave, [u * round, w * high], c, ink) };
            let d = (w * high).min((1.0 - u) * round);
            let p = if rim == c { p } else { mix3(p, rim, edge(d - 0.0060, 0.0009)) };
            super::seam(cloth.on(p), d - 0.0070, u * round + w * high, true)
        });
        out.push(Piece { name: "skirt", mesh: m, image: image.clone(), double_sided: true });
        // A top that hangs over it hides the knot.
        if o.top != super::Top::None && !self.tucked() || o.layer.is_some() { return }
        // The knot, and the two ends that hang from it.
        let place = |a: f64, s: f64, off: f64| cover.at(a, f.y(s)) + v(a.sin(), 0.0, a.cos()) * off;
        let at = place(KNOT, band - 0.006, 0.013);
        let n = v(KNOT.sin(), 0.0, KNOT.cos());
        let long = (0.42 * high).clamp(0.05, 0.15);
        let falls = |side: f64, t: f64, k: f64| place(KNOT + (side * (0.003 + 0.026 * t) + 1.8 * k) / 0.16, band - 0.008 - long * t / (f.y(1.0) - f.y(0.0)), 0.0085 + 0.004 * t);
        let mut knot = Self::tied(at, n, 0.017, 0.0105, &falls);
        knot.smooth_normals();
        self.weigh_skirt(&mut knot, band);
        out.push(Piece { name: "ribbon", mesh: knot, image: Self::tied_image(if weave == Weave::Plain { c } else { mix3(c, ink, 0.12) }), double_sided: true });
    }

    /// Everything sewn on one suit.
    pub(super) fn sew_on(&self, s: &Suit, out: &mut Vec<Piece>) {
        let first = out.len();
        self.sew(s, out);
        if !super::SWIM_TOPS.contains(&s.cut) || out.len() == first { return }
        // What is sewn on goes with what is below it, whatever the arms do: each place takes the bones of the
        // nearest places of the suit and the skin.
        let net = self.net();
        let mut below: Vec<(Vec3, crate::mesh::Skin)> = out[first - 1].mesh.pos.iter().copied().zip(out[first - 1].mesh.skin.iter().copied()).collect();
        for (p, k) in net.pos.iter().zip(&net.skin).filter(|(p, _)| f64::abs(p.y - self.fig.y(0.88)) < 0.20 && p.x < 1.4 * self.fig.shoulder().x) {
            let mut other = *k;
            other.iter_mut().for_each(|e| e.0 = self.pair(e.0));
            below.extend([(*p, *k), (v(-p.x, p.y, p.z), other)]);
        }
        const CELL: f64 = 0.02;
        let cell = |p: Vec3| [p.x, p.y, p.z].map(|x| (x / CELL).floor() as i32);
        let mut cells: std::collections::HashMap<[i32; 3], Vec<u32>> = std::collections::HashMap::new();
        for (i, (p, _)) in below.iter().enumerate() { cells.entry(cell(*p)).or_default().push(i as u32) }
        for piece in out[first..].iter_mut().filter(|p| matches!(p.name, "straps" | "cords" | "flounce" | "ruffles" | "buckle" | "buttons")) {
            for (p, skin) in piece.mesh.pos.iter().zip(&mut piece.mesh.skin) {
                let c = cell(*p);
                let mut near: Vec<(f64, u32)> = Vec::new();
                for r in 1..=4 {
                    near.clear();
                    for x in -r..=r { for y in -r..=r { for z in -r..=r {
                        if let Some(all) = cells.get(&[c[0] + x, c[1] + y, c[2] + z]) { near.extend(all.iter().map(|i| ((below[*i as usize].0 - *p).len(), *i))) }
                    } } }
                    if near.len() >= 4 { break }
                }
                near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                near.truncate(4);
                if near.is_empty() { continue }
                let mut sum: Vec<(u8, f64)> = Vec::new();
                for (d, i) in &near {
                    for (b, w) in below[*i as usize].1 {
                        let w = f64::from(w) / (d * d + 1e-6);
                        match sum.iter_mut().find(|e| e.0 == b) { Some(e) => e.1 += w, None => sum.push((b, w)) }
                    }
                }
                *skin = crate::body::pack(sum);
            }
        }
    }

    fn sew(&self, s: &Suit, out: &mut Vec<Piece>) {
        let f = self.fig;
        let fit = self.fit(s.cut);
        let g = Ground::new(self, &fit, &out.last().expect("the suit").mesh);
        let (joint, low) = (f.shoulder(), fit.low());
        let metre = f.y(1.0) - f.y(0.0);
        let hip = |a: f64, [front, side, back]: [f64; 3]| low + if a.abs() < 0.5 * PI { mix(front, side, smooth(a.abs() / (0.5 * PI))) } else { mix(side, back, smooth(a.abs() / (0.5 * PI) - 1.0)) };
        const WAIST: [f64; 3] = [0.084, 0.094, 0.098];
        // Off what is worn already.
        let on = 0.0006;
        // Straps that are not of one piece with it.
        match s.cut {
            "flounce" | "two_tier" | "fringe_top" => self.shoulder_straps(out, &g, 0.62, [0.866, 0.827], 0.0036, s.trim),
            "cup" => self.shoulder_straps(out, &g, 0.66, [0.862, 0.826], 0.0058, s.trim),
            "buttons" => self.shoulder_straps(out, &g, 0.66, [0.862, 0.826], 0.0066, s.trim),
            "tie" => self.shoulder_straps(out, &g, 0.66, [0.862, 0.826], 0.0050, s.trim),
            "gathered" => self.shoulder_straps(out, &g, 0.66, [0.862, 0.826], 0.0040, s.trim),
            _ => {}
        }
        match s.cut {
            "triangle" | "string" | "crochet" => {
                let r = match s.cut { "string" => 0.00115, "crochet" => 0.0015, _ => 0.0018 };
                self.round_the_neck(out, &g, if s.cut == "string" { [0.505, 0.879] } else { [0.515, 0.883] }, r, s.trim, true);
                // Through the hem of both cups and round the back.
                let start = (0.90_f64).asin();
                for side in [1.0, -1.0] {
                    let p: Vec<Vec3> = (0..=24).map(|i| { let a = mix(start, PI, f64::from(i) / 24.0); g.round(side * a, 0.7985 + 0.006 * smooth((a - start) / (PI - start)), r + 0.0010) }).collect();
                    self.rope(out, &eased(p, 2), r, s.trim);
                }
                let p: Vec<Vec3> = (0..=8).map(|i| g.facing(mix(-0.14, 0.14, f64::from(i) / 8.0), 0.7985, r + 0.0016, false)).collect();
                self.rope(out, &p, r, s.trim);
                self.bow_on(out, &g, [PI, 0.8045], [0.024, 1.5 * r, 0.075], 0.0020, s.trim);
                if s.cut == "string" {
                    for side in [1.0, -1.0] {
                        let at = g.facing(side * 0.505, 0.8785, 0.0040, false);
                        self.sewn(out, "buckle", Self::button(at, v(0.0, 0.35, 0.94).normalized(), 0.0042), Image::flat(hex(METAL)));
                    }
                }
            }
            "wrap" | "halter" | "tied_dress" => {
                // Both fronts go on as a band round the neck.
                let mut p: Vec<Vec3> = Vec::new();
                let half = |side: f64| -> Vec<Vec3> {
                    let mut p: Vec<Vec3> = (0..=4).map(|i| { let t = f64::from(i) / 4.0; g.facing(side * mix(0.460, 0.42, t), mix(0.936, 0.957, t), on, false) }).collect();
                    p.extend((0..=12).map(|i| { let t = f64::from(i) / 12.0; g.neck(side * mix(1.10, PI, t), mix(0.970, 0.986, smooth(t * 1.3)), 0.0040) }));
                    p
                };
                p.extend(half(1.0));
                p.extend(half(-1.0).into_iter().rev().skip(1));
                let p = eased(p, 3);
                let mid = g.fit.mid(0.95, -1.0);
                let n = p.len();
                let ways: Vec<Vec3> = p.iter().enumerate().map(|(i, p)| { let t = (i as f64 / (n - 1) as f64 - 0.5).abs() * 2.0; v(p.x, 0.0, p.z - mid).normalized().lerp(v(0.0, 0.55, 0.83), ramp(0.62, 0.95, t)).normalized() }).collect();
                let m = Self::tape(&p, |i| ways[i], |t| mix(0.0065, 0.0145, ramp(0.55, 1.0, (t - 0.5).abs() * 2.0)), 0.0020);
                let ink = s.ink.unwrap_or(weave::ink_for(s.weave, s.color));
                self.sewn(out, "straps", m, Image::paint(1024, 64, |u, w| if s.weave == Weave::Plain { s.color } else { weave::woven(s.weave, [w * 0.026, u * 0.42], s.color, ink) }));
                if s.cut == "wrap" { self.bow_on(out, &g, [PI, 0.806], [0.034, 0.0085, 0.110], on, s.trim) }
            }
            "bandeau" => {
                // Drawn together by a loop in the middle.
                let rows: Vec<Vec<Vec3>> = (0..=8).map(|j| { let s = mix(0.7915, 0.8620, f64::from(j) / 8.0); (0..=6).map(|i| { let x = f64::from(i) / 3.0 - 1.0; g.facing(0.085 * x, s, on + 0.0050 * (1.0 - x * x) + 0.0015, false) }).collect() }).collect();
                let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 6.0, j as f32 / 8.0]);
                m.thicken(0.0020);
                self.sewn(out, "straps", m, Image::paint(64, 64, |u, w| mix3(s.trim, times(s.trim, 0.80), 0.7 * edge(((u + 0.35 * w) * 5.0).fract() - 0.18, 0.12))));
            }
            "cup" => self.bow_on(out, &g, [0.0, 0.816], [0.0135, 0.0032, 0.026], 0.012, s.trim),
            "tie" => self.bow_on(out, &g, [0.0, 0.812], [0.052, 0.0125, 0.070], 0.014, s.trim),
            "big_bow" => self.bow_on(out, &g, [0.0, 0.828], [0.088, 0.0200, 0.090], 0.020, s.trim),
            "gathered" => self.bow_on(out, &g, [0.0, 0.822], [0.018, 0.0030, 0.062], 0.012, s.trim),
            "ring" => {
                let at = g.facing(0.0, 0.832, 0.0, false);
                let at = v(0.0, at.y, g.facing(0.105, 0.832, on + 0.0010, false).z);
                self.sewn(out, "buckle", torus(at, v(0.0, 0.0, 1.0), [0.0150, 0.0150], 0.0024, 1.0), Image::flat(s.trim));
                self.round_the_neck(out, &g, [0.56, 0.868], 0.0026, s.color, true);
            }
            "flounce" => self.flounce(out, &g, &|a| if a.abs() < 0.5 * PI { mix(0.877, 0.853, smooth(a.abs() / (0.5 * PI))) } else { mix(0.853, 0.837, smooth(a.abs() / (0.5 * PI) - 1.0)) }, 0.080, s, [s.color, s.trim], 0.0042),
            "two_tier" => {
                self.flounce(out, &g, &|a| mix(0.832, 0.818, ramp(0.6, 2.2, a.abs())), 0.068, s, [s.trim, s.trim], 0.0040);
                self.flounce(out, &g, &|a| if a.abs() < 0.5 * PI { mix(0.877, 0.853, smooth(a.abs() / (0.5 * PI))) } else { mix(0.853, 0.839, smooth(a.abs() / (0.5 * PI) - 1.0)) }, 0.060, s, [s.color, s.color], 0.0058);
            }
            "off_shoulder" => {
                self.flounce(out, &g, &|a| if a.abs() < 0.5 * PI { mix(0.878, 0.856, smooth(a.abs() / (0.5 * PI)).powi(2)) } else { mix(0.856, 0.872, smooth(a.abs() / (0.5 * PI) - 1.0)) }, 0.086, s, [s.color, s.trim], 0.0046);
                // Over the arms it goes on as a sleeve of its own.
                let path = |t: f64, grow: f64| -> Vec<Seam> {
                    (0..=2 * crate::body::LIMB).map(|i| {
                        let k = i as f64 * 0.5;
                        let p = f.arm(t, k, grow);
                        let round = v(0.0, p.y - joint.y, p.z - joint.z).normalized();
                        [p, Vec3::X, round]
                    }).collect()
                };
                self.arm_frill(out, &path(0.045, 0.0030), 0.075, s);
            }
            "peplum" => self.flounce(out, &g, &|_| 0.7985, 0.070, s, [s.trim, s.trim], 0.0024),
            "fringe_top" => self.fringe(out, &g, &|_| 0.7980, 0.085, s.trim, on),
            "fringe_bottom" => self.fringe(out, &g, &|a| hip(a, WAIST) - 0.010, 0.078, s.trim, on + 0.001),
            "frill" => self.flounce(out, &g, &|a| hip(a, WAIST) - 0.002, 0.060, s, [s.color, s.trim], 0.0026),
            "frill_straps" => {
                let path: Vec<Seam> = (0..=30).map(|i| {
                    let t = f64::from(i) / 30.0;
                    let x = 0.755;
                    let p = if t < 0.2 { g.facing(x, mix(0.866, 0.905, t / 0.2), on, false) } else if t > 0.8 { g.facing(x, mix(0.905, 0.870, (t - 0.8) / 0.2), on, true) } else { g.across(x, mix(0.06, 0.94, (t - 0.2) / 0.6), on) };
                    let n = (p - v(0.6 * x * joint.x, f.y(0.885), joint.z)).normalized();
                    [p, (Vec3::X - n * n.x).normalized(), n]
                }).collect();
                let at = eased(path.iter().map(|s| s[0]).collect(), 3);
                let path: Vec<Seam> = path.iter().zip(at).map(|(s, p)| [p, s[1], s[2]]).collect();
                self.frill(out, &path, 0.030, s.trim, true, false);
            }
            "one_frill" => {
                // Along the edge that runs over the chest, and along the one behind.
                for back in [false, true] {
                    let line = |x: f64| lookup(&[[-1.20, 0.846], [-1.00, 0.852], [-0.60, 0.864], [-0.10, 0.878], [0.28, 0.901], [0.46, 0.944], [0.52, 0.975]], x)[1] - if back { 0.010 } else { 0.0 };
                    let (n, wide) = (96, 0.048);
                    let rows: Vec<Vec<Vec3>> = (0..=6).rev().map(|j| {
                        let t = f64::from(j) / 6.0;
                        (0..=n).map(|i| {
                            let along = f64::from(i) / f64::from(n);
                            let x = mix(-1.0, 0.455, along);
                            let wide = wide * mix(1.0, 0.16, smooth(ramp(0.72, 1.0, along)));
                            let (dx, dy) = (0.02 * joint.x, (line(x + 0.01) - line(x - 0.01)) * metre);
                            let l = dx.hypot(dy);
                            let turn = 9.5 * 2.0 * PI * (along + 0.02 * (along * 19.0).sin());
                            // Down across the edge, laid on what is below, with folds that open towards the end.
                            let (px, py) = (x + dy / l * wide * t / joint.x, line(x) - 0.002 - dx / l * wide * t / metre);
                            g.facing(px, py, 0.0052 + wide * t.powf(0.8) * 0.26 * (0.5 + 0.5 * turn.cos()) * ramp(0.0, 0.05, along) * ramp(1.0, 0.95, along), back)
                        }).collect()
                    }).collect();
                    let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 96.0, j as f32 / 6.0]);
                    if back { m.quads.iter_mut().for_each(|q| q.reverse()) }
                    m.thicken(0.0014);
                    let c = s.trim;
                    self.sewn(out, "flounce", m, Image::paint(512, 64, |_, w| mix3(c, times(c, 0.86), edge((w - 0.10).abs() - 0.012, 0.02))));
                }
            }
            "buttons" => for share in [0.8145, 0.8035] { self.sewn(out, "buttons", Self::button(g.facing(0.0, share, on + 0.0075, false), v(0.0, 0.0, 1.0), 0.0052), Image::flat(s.trim)) },
            "high" => for (x, over) in [(0.24, 0.138), (-0.24, 0.138), (0.24, 0.108), (-0.24, 0.108)] {
                let at = g.facing(x, low + over, on + 0.0010, false);
                self.sewn(out, "buttons", Self::button(at, v(0.5 * x, 0.0, 1.0).normalized(), 0.0066), Image::flat(s.trim));
            },
            "zip" | "long_sleeve" => self.zip(out, &g, 0.980, if s.cut == "zip" { 0.794 } else { 0.800 }, on + 0.0030),
            "long_wetsuit" | "short_wetsuit" => self.zip(out, &g, 0.978, 0.745, 0.0070),
            "sailor_top" => {
                let form = f.torso(on + 0.0010);
                let inner = [[0.0, 0.852], [14.0, 0.868], [30.0, 0.897], [50.0, 0.946], [78.0, 0.962], [105.0, 0.965], [122.0, 0.965], [138.0, 0.963], [152.0, 0.956], [166.0, 0.946], [180.0, 0.940]];
                let mut collar = self.strip(&form, &SAILOR, &inner, 34, |i, j| 0.0030 + 0.003 * (PI * j).sin() + 0.0040 * (PI * i).sin().powi(2) * (1.0 - 0.6 * j));
                collar.smooth_normals();
                if let Some(top) = out.iter().find(|p| p.name == "swim_top") { crate::garment::ride(&mut collar, &top.mesh) }
                out.push(Piece { name: "collar", mesh: collar, image: Image::paint(64, 256, |_, w| [0.13, 0.22].iter().fold(s.trim, |p, k| mix3(p, [1.0; 3], edge((w - k).abs() - 0.016, 0.012)))), double_sided: true });
                self.bow_on(out, &g, [0.0, 0.840], [0.036, 0.0095, 0.052], 0.014, hex(0xdd3f4d));
            }
            "side_tie" | "string_bottom" => {
                let string = s.cut == "string_bottom";
                let hips = self.hips(&self.net())[1];
                let top = if string { [0.068, 0.080, 0.086] } else { [0.080, 0.090, 0.094] };
                let tall = if string { 0.0130 } else { 0.0230 };
                // The way round to a place that far from the middle, in front or behind.
                let way = |x: f64, share: f64, back: bool| {
                    let (mut a, mut b) = (0.0, 0.5 * PI);
                    for _ in 0..24 { let m = 0.5 * (a + b); if g.round(if back { PI - m } else { m }, share, 0.0).x < x * hips { a = m } else { b = m } }
                    if back { PI - 0.5 * (a + b) } else { 0.5 * (a + b) }
                };
                for side in [1.0, -1.0] {
                    let s0 = low + top[1] - 0.004 - 0.5 * tall / metre;
                    let mid = 0.5 * PI;
                    for (x, back) in [(if string { 0.64 } else { 0.80 }, false), (if string { 0.82 } else { 0.91 }, true)] {
                        let edge_of = low + if back { top[2] * 0.985 } else { top[0] * 1.03 } - 0.004;
                        let from = way(x, edge_of, back);
                        for k in if string { vec![-0.9, 0.9] } else { vec![0.0] } {
                            let p: Vec<Vec3> = (0..=12).map(|i| {
                                let t = f64::from(i) / 12.0;
                                let wide = (1.0 - smooth(t)) * tall / metre;
                                g.round(side * mix(from, mid, t), mix(edge_of, s0 + 0.002, smooth(t)) - 0.5 * tall / metre * (1.0 - t) + 0.5 * k * wide, if string { 0.0024 } else { 0.0034 })
                            }).collect();
                            let p = eased(p, 1);
                            if string { self.rope(out, &p, 0.0013, s.trim) } else {
                                let ways: Vec<Vec3> = p.iter().map(|q| v(q.x, 0.0, q.z - g.fit.mid(s0, -1.0)).normalized()).collect();
                                self.sewn(out, "straps", Self::tape(&p, |i| ways[i], |t| mix(0.5 * tall, 0.0045, smooth(t)), 0.0018), Image::flat(s.color));
                            }
                        }
                    }
                    self.bow_on(out, &g, [side * mid, s0 + 0.002], if string { [0.023, 0.0022, 0.080] } else { [0.032, 0.0060, 0.085] }, 0.0045, s.trim);
                }
            }
            "rings" => {
                let hips = self.hips(&self.net())[1];
                for side in [1.0, -1.0] {
                    let (mut a, mut b) = (0.0, 0.5 * PI);
                    let share = low + 0.074;
                    for _ in 0..24 { let m = 0.5 * (a + b); if g.round(m, share, 0.0).x < 0.80 * hips { a = m } else { b = m } }
                    let at = g.round(side * a, share, 0.0030);
                    let n = v(side * a.sin(), 0.0, a.cos());
                    self.sewn(out, "buckle", torus(at, n, [0.0185, 0.0185], 0.0025, 1.0), Image::flat(s.trim));
                }
            }
            "belted" => {
                let rows: Vec<Vec<Vec3>> = (0..=4).map(|k| (0..=96).map(|i| { let a = -PI + 2.0 * PI * f64::from(i) / 96.0; g.round(a, hip(a, WAIST) - 0.0085 + (f64::from(k) / 4.0 - 0.5) * 0.024 / metre, 0.0022) }).collect()).collect();
                let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 96.0, j as f32 / 4.0]);
                m.thicken(0.0022);
                let c = s.trim;
                self.sewn(out, "belt", m, Image::paint(512, 32, |_, w| mix3(c, times(c, 0.72), edge((w - 0.10).abs().min((w - 0.90).abs()) - 0.02, 0.02))));
                self.sewn(out, "buckle", torus(g.round(0.0, low + 0.0755, 0.0052), v(0.0, 0.0, 1.0), [0.0190, 0.0155], 0.0022, 0.45), Image::flat(hex(METAL)));
            }
            "bow_bottom" => self.bow_on(out, &g, [0.0, low + 0.074], [0.034, 0.0085, 0.044], on + 0.002, s.trim),
            "drawstring" => self.drawstring(out, &g, low + 0.088, hex(0xfbfcff), on),
            "brief" | "boxer" => self.drawstring(out, &g, low + 0.074, hex(0xfbfcff), on),
            "jammer" => self.drawstring(out, &g, low + 0.090, hex(0xfbfcff), on),
            "runner" => self.drawstring(out, &g, low + 0.092, hex(0xfbfcff), on),
            _ => {}
        }
    }

    /// A gathered sleeve end over each arm.
    fn arm_frill(&self, out: &mut Vec<Piece>, path: &[Seam], wide: f64, s: &Suit) {
        let long: f64 = path.windows(2).map(|w| (w[1][0] - w[0][0]).len()).sum();
        let n = path.len() - 1;
        let rows: Vec<Vec<Vec3>> = (0..=5).rev().map(|j| {
            let t = f64::from(j) / 5.0;
            (0..=n).map(|i| {
                let [p, down, up] = path[i % n];
                let turn = 7.0 * 2.0 * PI * i as f64 / n as f64;
                p + down * (wide * t) + up * (0.0010 + wide * t.powf(0.8) * (0.10 + 0.13 * (0.5 + 0.5 * turn.cos())))
            }).collect()
        }).collect();
        let mut half = Mesh::grid(&rows, |j, i| [(i as f64 / n as f64) as f32, j as f32 / 5.0]);
        half.thicken(0.0014);
        let mut m = half.clone();
        m.append(&half.mirrored());
        let ink = s.ink.unwrap_or(weave::ink_for(s.weave, s.color));
        self.sewn(out, "flounce", m, Image::paint(1024, 256, |u, w| {
            let p = if s.weave == Weave::Plain { s.color } else { weave::woven(s.weave, [u * long * 1.3, w * wide], s.color, ink) };
            mix3(p, s.trim, edge(w * wide - 0.0042, 0.0008))
        }));
    }
}
