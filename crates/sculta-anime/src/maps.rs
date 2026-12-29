//! Maps that go with the colours of a garment: how high every place of it stands (its bump and
//! displacement map), the way it leans because of that (its normal map), and how much light its
//! furrows keep out (its occlusion map). All of them come from one picture of heights, which is
//! painted by the same hand as the colours.

use crate::mesh::{ramp, Far, Mesh};
use crate::model::Model;
use crate::paint::Image;
use sculta_core::math::Vec3;

/// Metres between black and white in a picture of heights.
pub const DEEP: f64 = 0.0050;

/// Heights and what they keep dark, as a garment has them.
#[derive(Debug, Clone)]
pub struct Maps {
    /// Grey is the surface itself, white stands [`DEEP`] / 2 above it and black as much below.
    pub height: Image,
    /// Red is bright where nothing stands before the light, green where threads show.
    pub occlusion: Image,
    /// Whose threads they are, and how they run over the picture.
    pub laid: Option<crate::weave::Laid>,
}

/// Mean over a square of `r` to each side.
fn soft(z: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let far = 2 * r + 1;
    // Along the rows, then down all columns at once, row by row as they lie in memory.
    let mut old = z.to_vec();
    for (row, from) in old.chunks_exact_mut(w).zip(z.chunks_exact(w)) {
        let at = |k: i64| from[k.clamp(0, w as i64 - 1) as usize];
        let r = r as i64;
        let mut sum: f32 = (-r..=r).map(at).sum();
        for (k, c) in row.iter_mut().enumerate() {
            *c = sum / far as f32;
            sum += at(k as i64 + r + 1) - at(k as i64 - r);
        }
    }
    let line = |k: i64| { let k = k.clamp(0, h as i64 - 1) as usize; &old[k * w..(k + 1) * w] };
    let mut sums = vec![0.0_f32; w];
    for k in -(r as i64)..=r as i64 { for (s, v) in sums.iter_mut().zip(line(k)) { *s += v } }
    let mut now = vec![0.0; w * h];
    for (k, row) in now.chunks_exact_mut(w).enumerate() {
        let (next, last) = (line(k as i64 + r as i64 + 1), line(k as i64 - r as i64));
        for (((c, s), a), b) in row.iter_mut().zip(&mut sums).zip(next).zip(last) {
            *c = *s / far as f32;
            *s += a - b;
        }
    }
    now
}

impl Baked {
    /// The colours of the garment with the light and dark of its threads.
    pub fn dyed(&self, i: &Image) -> Option<Image> {
        let g = self.grain.as_ref().filter(|_| i.holes().is_none())?;
        // Between which two of its points each column and row lies, and how far on: it may be smaller.
        let between = |k: usize, of: usize, there: usize, round: bool| {
            let x = (k as f32 + 0.5) / of as f32 * there as f32 - 0.5;
            let at = |d: i64| { let j = x.floor() as i64 + d; if round { j.rem_euclid(there as i64) as usize } else { j.clamp(0, there as i64 - 1) as usize } };
            (at(0), at(1), x - x.floor())
        };
        let across: Vec<_> = (0..i.w).map(|x| between(x, i.w, g.w, true)).collect();
        let from = g.pixels();
        let mut px = Vec::with_capacity(i.w * i.h);
        for (y, row) in i.pixels().chunks_exact(i.w).enumerate() {
            let (a, b, down) = between(y, i.h, g.h, false);
            let (a, b) = (&from[a * g.w..(a + 1) * g.w], &from[b * g.w..(b + 1) * g.w]);
            px.extend(row.iter().zip(&across).map(|(c, (l, r, on))| {
                let of = |line: &[[u8; 4]]| { let (l, r) = (f32::from(line[*l][0]), f32::from(line[*r][0])); l + (r - l) * on };
                let k = of(a);
                let k = (k + (of(b) - k) * down) / 128.0;
                let of = |c: u8| (f32::from(c) * k + 0.5).min(255.0) as u8;
                [of(c[0]), of(c[1]), of(c[2]), 255]
            }));
        }
        Some(Image::from_rgba(i.w, i.h, px))
    }
}

impl Maps {
    /// From a picture that was painted while [`crate::paint::raising`].
    pub fn of(clay: &Image) -> Self {
        let (w, h) = (clay.w, clay.h);
        // Patches of another cloth stand only a thread's breadth above it, however light they are.
        let z: Vec<f32> = clay
            .pixels()
            .iter()
            .map(|p| {
                let d = f32::from(p[0]) / 255.0 - 0.5;
                if d > 0.14 { 0.14 + 0.12 * (d - 0.14) } else if d < -0.24 { -0.24 + 0.15 * (d + 0.24) } else { d }
            })
            .collect();
        let grey = |v: f32| { let b = (v.clamp(0.0, 1.0) * 255.0).round() as u8; [b, b, b, 255] };
        let height = Image::from_rgba(w, h, z.iter().map(|z| grey(0.5 + z)).collect());
        // Where the cloth around lies higher light comes from fewer sides.
        let (near, far) = (soft(&z, w, h, 2), soft(&z, w, h, 6));
        let occlusion = Image::from_rgba(
            w,
            h,
            z.iter()
                .zip(near.iter().zip(&far))
                .zip(clay.pixels())
                .map(|((z, (a, b)), p)| {
                    let mark = (f64::from(p[2]) - f64::from(p[0])) / (255.0 * crate::fabric::MARK);
                    [grey(1.0 - 3.2 * (a - z).max(0.0) - 2.2 * (b - z).max(0.0))[0], (mark.clamp(0.0, 1.0) * 255.0).round() as u8, 0, 255]
                })
                .collect(),
        );
        Self { height, occlusion, laid: clay.laid.clone() }
    }
}

/// The maps of a garment as a file holds them.
#[derive(Debug, Clone)]
pub struct Baked {
    /// Red to the right of the picture, green up, blue out of it.
    pub normal: Image,
    /// Bump and displacement: grey is the surface itself.
    pub height: Image,
    /// Metres between its black and its white.
    pub deep: f64,
    pub occlusion: Image,
    /// What its colours are multiplied by for the light and dark of its threads: grey is as painted, white
    /// twice as light.
    pub grain: Option<Image>,
}

/// Which faces have a place of their own in the picture. The narrow ones between a garment and its lining
/// reach from one half of it to the other, and one that closes a ring from its end back to its beginning.
pub fn placed(g: &Mesh) -> impl Fn(&[u32; 3]) -> bool + '_ {
    let reach = |t: &[u32; 3]| {
        let (mut wide, mut long) = (0.0_f64, 1e-6_f64);
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (a as usize, b as usize);
            wide = wide.max(f64::from((g.uv[a][0] - g.uv[b][0]).hypot(g.uv[a][1] - g.uv[b][1])));
            long = long.max((g.pos[a] - g.pos[b]).len());
        }
        wide / long
    };
    let mut usual: Vec<f64> = g.triangles().map(|t| reach(&t)).collect();
    usual.sort_by(f64::total_cmp);
    let most = 8.0 * usual.get(usual.len() / 2).copied().unwrap_or(0.0);
    move |t| reach(t) <= most
}

/// Lays numbers that the corners of a mesh have over its picture; `none` where it does not reach.
pub fn laid(g: &Mesh, z: &[f32], w: usize, h: usize, none: f32) -> Vec<f32> {
    let (mut out, mut set) = (vec![none; w * h], vec![false; w * h]);
    let placed = placed(g);
    for t in g.triangles().filter(|t| placed(t)) {
        let q = t.map(|i| { let u = g.uv[i as usize]; [f64::from(u[0]) * w as f64 - 0.5, (1.0 - f64::from(u[1])) * h as f64 - 0.5] });
        let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
        if area.abs() < 1e-9 {
            continue;
        }
        let end = |k: usize, f: fn(f64, f64) -> f64| q.iter().map(|c| c[k]).reduce(f).unwrap_or(0.0);
        for y in (end(1, f64::min) - 1.0).ceil() as i64..=(end(1, f64::max) + 1.0).floor() as i64 {
            for x in (end(0, f64::min) - 1.0).ceil() as i64..=(end(0, f64::max) + 1.0).floor() as i64 {
                if y < 0 || y >= h as i64 { continue }
                let p = [x as f64, y as f64];
                let k = [0, 1, 2].map(|i| { let (a, b) = (q[(i + 1) % 3], q[(i + 2) % 3]); ((a[0] - p[0]) * (b[1] - p[1]) - (a[1] - p[1]) * (b[0] - p[0])) / area });
                if k.iter().any(|k| *k < -0.35) { continue }
                let i = y as usize * w + x.rem_euclid(w as i64) as usize;
                let inside = k.iter().all(|k| *k >= 0.0);
                if inside || !set[i] { (out[i], set[i]) = ((0..3).map(|c| k[c] as f32 * z[t[c] as usize]).sum(), true) }
            }
        }
    }
    // What no face covers takes after its neighbours.
    let mut bare: Vec<usize> = (0..w * h).filter(|i| !set[*i]).collect();
    for _ in 0..6 {
        let from = |i: usize| { let (x, y) = (i % w, i / w); [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)].into_iter().filter(|(a, b)| *a < w && *b < h).map(|(a, b)| b * w + a).find(|j| set[*j]) };
        let found: Vec<(usize, f32)> = bare.iter().filter_map(|i| from(*i).map(|j| (*i, out[j]))).collect();
        for (i, z) in &found { (out[*i], set[*i]) = (*z, true) }
        bare.retain(|i| !set[*i]);
    }
    out
}

/// How open every corner of every piece is, 0 to 1: how far off the next thing stands before it.
pub fn open(m: &Model) -> Vec<Vec<f32>> {
    const STEP: f64 = 0.008;
    let [lo, hi] = m.bounds();
    let lo = lo - Vec3::new(4.0, 4.0, 4.0) * STEP;
    let n = [hi.x - lo.x, hi.y - lo.y, hi.z - lo.z].map(|l| (l / STEP) as usize + 6);
    let at = |i: usize, j: usize, k: usize| (k * n[1] + j) * n[0] + i;
    let mut far = vec![60.0_f32; n[0] * n[1] * n[2]];
    for p in m.parts.iter().filter(|p| !p.name.starts_with("hair")) {
        for t in p.mesh.triangles() {
            let q = t.map(|i| (p.mesh.pos[i as usize] - lo) / STEP);
            let many = ((q[1] - q[0]).len().max((q[2] - q[0]).len()).max((q[2] - q[1]).len()) * 1.4).ceil().max(1.0) as usize;
            for a in 0..=many {
                for b in 0..=many - a {
                    let (a, b) = (a as f64 / many as f64, b as f64 / many as f64);
                    let c = q[0] + (q[1] - q[0]) * a + (q[2] - q[0]) * b;
                    far[at(c.x as usize, c.y as usize, c.z as usize)] = 0.0;
                }
            }
        }
    }
    // How many boxes off the nearest full one is, there and back.
    let (one, two, three) = (1.0_f32, 1.414, 1.732);
    let mut ways: Vec<([i64; 3], f32)> = Vec::new();
    for (k, j, i) in (-1..=0).flat_map(|k| (-1..=1).flat_map(move |j| (-1..=1).map(move |i| (k, j, i)))) {
        if (k, j, i) < (0, 0, 0) { ways.push(([i, j, k], [one, one, two, three][(i * i + j * j + k * k) as usize])) }
    }
    for back in [false, true] {
        let s = if back { -1 } else { 1 };
        let go: Vec<(isize, f32)> = ways.iter().map(|(d, l)| ((s * ((d[2] * n[1] as i64 + d[1]) * n[0] as i64 + d[0])) as isize, *l)).collect();
        for c in 0..far.len() {
            let c = if back { far.len() - 1 - c } else { c };
            if far[c] == 0.0 { continue }
            let (i, j, k) = (c % n[0], c / n[0] % n[1], c / n[0] / n[1]);
            // Nearly all of them lie away from the sides of the box.
            if i > 0 && j > 0 && k > 0 && i + 1 < n[0] && j + 1 < n[1] && k + 1 < n[2] {
                far[c] = go.iter().fold(far[c], |z, (d, l)| z.min(far[c.wrapping_add_signed(*d)] + l));
                continue;
            }
            let p = [(c % n[0]) as i64, (c / n[0] % n[1]) as i64, (c / n[0] / n[1]) as i64];
            for (d, l) in &ways {
                let q = [0, 1, 2].map(|a| p[a] + s * d[a]);
                if (0..3).all(|a| q[a] >= 0 && q[a] < n[a] as i64) { far[c] = far[c].min(far[at(q[0] as usize, q[1] as usize, q[2] as usize)] + l) }
            }
        }
    }
    let dist = |p: Vec3| {
        let q = (p - lo) / STEP - Vec3::new(0.5, 0.5, 0.5);
        let c = [q.x, q.y, q.z].map(|v| v.max(0.0));
        let i = [0, 1, 2].map(|a| (c[a] as usize).min(n[a] - 2));
        let f = [0, 1, 2].map(|a| (c[a] - i[a] as f64).min(1.0) as f32);
        let g = |a: usize, b: usize, c: usize| far[at(i[0] + a, i[1] + b, i[2] + c)];
        let x = |b: usize, c: usize| g(0, b, c) * (1.0 - f[0]) + g(1, b, c) * f[0];
        let y = |c: usize| x(0, c) * (1.0 - f[1]) + x(1, c) * f[1];
        f64::from(y(0) * (1.0 - f[2]) + y(1) * f[2]) * STEP
    };
    m.parts
        .iter()
        .map(|p| {
            p.mesh
                .pos
                .iter()
                .zip(&p.mesh.nrm)
                .map(|(q, n)| {
                    let shut: f64 = [(0.022, 0.26), (0.045, 0.32), (0.080, 0.42)].iter().map(|(d, k)| k * ((d - STEP - dist(*q + *n * *d)) / d).clamp(0.0, 1.0)).sum();
                    (1.0 - 0.60 * ramp(0.05, 0.75, shut)) as f32
                })
                .collect()
        })
        .collect()
}

/// The maps of every garment for a file: seams, the folds that the cloth falls into when the figure stands
/// at ease, and its `threads`, unless whoever shows it draws those by itself.
pub fn baked(m: &Model, folds: &[(usize, Mesh, Vec<f32>)], threads: bool) -> Vec<Option<Baked>> {
    let open = open(m);
    let mut out: Vec<Option<Baked>> = vec![None; m.toons.len()];
    let parts: Vec<usize> = (0..m.parts.len()).filter(|k| m.map(m.parts[*k].toon).is_some()).collect();
    let done = crate::cache::each(&parts, |k| {
        let part = &m.parts[*k];
        m.map(part.toon).map(|map| one(part, map, folds.iter().find(|f| f.0 == *k), &open[*k], threads))
    });
    for (k, b) in parts.into_iter().zip(done) { out[m.parts[k].toon] = b }
    out
}

/// The maps of one garment, with its folds, if it has any, and how open each of its corners is.
fn one(part: &crate::model::Part, map: &Maps, fold: Option<&(usize, Mesh, Vec<f32>)>, open: &[f32], threads: bool) -> Baked {
    let (w, h) = (map.height.w, map.height.h);
    let mut z: Vec<f32> = map.height.pixels().iter().map(|p| (f32::from(p[0]) / 255.0 - 0.5) * DEEP as f32).collect();
    if let Some((_, g, high)) = fold {
        // A net of threads a finger's breadth apart would show in it, so it is evened out.
        let wide = (w / 170).max(1);
        let fold = soft(&soft(&laid(g, high, w, h, 0.0), w, h, wide), w, h, wide);
        z.iter_mut().zip(fold).for_each(|(z, f)| *z += f);
    }
    let size = spread(&part.mesh);
    let mut grain = None;
    if let Some((l, t)) = map.laid.as_ref().filter(|_| threads).and_then(|l| l.fabric.tile().map(|t| (l, t))) {
        // As fine as a dot of the picture tells it.
        let wide = (size[0] / w as f64).max(size[1] / h as f64).clamp(1e-5, 0.01);
        let mut tone = vec![[128_u8; 3]; w * h];
        for (i, (z, m)) in z.iter_mut().zip(map.occlusion.pixels()).enumerate().filter(|(_, (_, m))| m[1] > 8) {
            let (u, v) = (((i % w) as f64 + 0.5) / w as f64, 1.0 - ((i / w) as f64 + 0.5) / h as f64);
            if let Some(at) = l.at(u, v) {
                let much = f64::from(m[1]) / 255.0;
                *z += (t.high(at, wide) * much) as f32;
                // In a few steps, or files would be full of what no one can see.
                let k = ((much * l.fabric.grain() * t.tone(at, wide)).exp_m1() * 32.0).round() * 4.0;
                tone[i] = [(128.0 + k).clamp(0.0, 255.0) as u8; 3];
            }
        }
        grain = Some(Image::from_rgba(w, h, tone.into_iter().map(|t| [t[0], t[1], t[2], 255]).collect()));
    }
    let deep = 2.0 * z.iter().fold(0.0005_f32, |a, z| a.max(z.abs()));
    let grey = |v: f32| { let b = (v.clamp(0.0, 1.0) * 255.0).round() as u8; [b, b, b, 255] };
    let height = Image::from_rgba(w, h, z.iter().map(|z| grey(0.5 + z / deep)).collect());
    let step = [size[0] / w as f64, size[1] / h as f64].map(|s| 2.0 * s.max(1e-6));
    let line = |j: usize| &z[j * w..(j + 1) * w];
    let byte = |v: f64| ((0.5 + 0.5 * v) * 255.0).round().clamp(0.0, 255.0) as u8;
    let mut normal = Vec::with_capacity(w * h);
    for j in 0..h {
        // Rows run down, the picture up; to the sides it goes round.
        let (above, own, below) = (line(j.saturating_sub(1)), line(j), line((j + 1).min(h - 1)));
        for i in 0..w {
            let (l, r) = (own[if i == 0 { w - 1 } else { i - 1 }], own[if i + 1 == w { 0 } else { i + 1 }]);
            let (x, y) = ((f64::from(r) - f64::from(l)) / step[0], (f64::from(above[i]) - f64::from(below[i])) / step[1]);
            let l = (1.0 + x * x + y * y).sqrt();
            normal.push([byte(-x / l), byte(-y / l), byte(1.0 / l), 255]);
        }
    }
    // Furrows of threads, valleys of folds, and what stands before the cloth.
    let (near, wide) = (soft(&z, w, h, (w / 340).max(1)), soft(&z, w, h, (w / 60).max(2)));
    let round = soft(&laid(&part.mesh, open, w, h, 1.0), w, h, (w / 128).max(1));
    // A viewer with two tones shows a dark valley as a stain, so folds hardly darken: their slopes draw them.
    let valley = |i: usize| { let d = 160.0 * (wide[i] - z[i]).max(0.0); 0.20 * d / (0.35 + d) };
    let occlusion = (0..w * h).map(|i| grey((1.0 - 620.0 * (near[i] - z[i]).max(0.0) - valley(i)).max(0.25) * round[i])).collect();
    Baked { normal: Image::from_rgba(w, h, normal), height, deep: f64::from(deep), occlusion: Image::from_rgba(w, h, occlusion), grain }
}

/// How many metres of a mesh a whole picture covers, to the right and up: the mean over its faces.
pub fn spread(g: &Mesh) -> [f64; 2] {
    let (mut sum, mut all) = ([0.0; 2], 0.0);
    for t in g.triangles() {
        let p = t.map(|i| g.pos[i as usize]);
        let q = t.map(|i| g.uv[i as usize].map(f64::from));
        let (a, b) = (p[1] - p[0], p[2] - p[0]);
        let n = a.cross(b);
        let area = n.dot(n);
        if area < 1e-18 {
            continue;
        }
        let (x, y) = (b.cross(n) / area, n.cross(a) / area);
        let grow = |k: usize| (x * (q[1][k] - q[0][k]) + y * (q[2][k] - q[0][k])).len();
        let (u, v) = (grow(0), grow(1));
        if u < 1e-6 || v < 1e-6 {
            continue;
        }
        let much = area.sqrt();
        sum[0] += much * u.ln();
        sum[1] += much * v.ln();
        all += much;
    }
    if all == 0.0 { [1.0; 2] } else { sum.map(|s: f64| (-s / all).exp().far(0.0)) }
}
