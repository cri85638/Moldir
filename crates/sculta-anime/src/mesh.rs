//! Quad meshes with texture coordinates and bone weights, and the few ways characters are built
//! from them: grids, tubes and flat ribbons.

use sculta_core::math::Vec3;
use std::collections::HashMap;

pub type Uv = [f32; 2];
/// Up to four `(bone, weight)` pairs.
pub type Skin = [(u8, f32); 4];

pub fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `t` rescaled so `a` becomes 0 and `b` becomes 1, eased at both ends.
pub fn ramp(a: f64, b: f64, t: f64) -> f64 {
    smooth((t - a) / (b - a))
}

/// Catmull-Rom through rows of numbers; `t` runs from 0 to `rows.len() - 1`.
pub fn spline<const N: usize>(rows: &[[f64; N]], t: f64) -> [f64; N] {
    let last = rows.len() - 1;
    let t = t.clamp(0.0, last as f64);
    let i = (t.floor() as usize).min(last.saturating_sub(1));
    let f = t - i as f64;
    let at = |k: isize| rows[(i as isize + k).clamp(0, last as isize) as usize];
    let (p0, p1, p2, p3) = (at(-1), at(0), at(1), at(2));
    let mut out = [0.0; N];
    for k in 0..N {
        let (a, b, c, d) = (p0[k], p1[k], p2[k], p3[k]);
        out[k] = b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a)));
    }
    out
}

pub fn spline3(pts: &[Vec3], t: f64) -> Vec3 {
    let rows: Vec<[f64; 3]> = pts.iter().map(|p| p.to_array()).collect();
    Vec3::from_array(spline(&rows, t))
}

/// Two things a browser has no quick way to: there they are told to the twelfth digit instead of the last.
pub(crate) trait Far {
    /// The distance `(self, y)` lies from nothing.
    fn far(self, y: f64) -> f64;
    /// The power `y` of it.
    fn raised(self, y: f64) -> f64;
}

impl Far for f64 {
    #[inline]
    fn far(self, y: f64) -> f64 {
        if cfg!(target_arch = "wasm32") { (self * self + y * y).sqrt() } else { self.hypot(y) }
    }

    #[inline]
    fn raised(self, y: f64) -> f64 {
        if cfg!(target_arch = "wasm32") { near_power(self, y) } else { self.powf(y) }
    }
}

/// A power as `exp(y ln x)` with short series, or the exact one where those do not hold.
fn near_power(x: f64, y: f64) -> f64 {
    if x == 0.0 && y > 0.0 {
        return 0.0;
    }
    if !(1e-300..1e300).contains(&x) || !y.is_finite() {
        return x.powf(y);
    }
    // x = m 2^e with m between 0.7 and 1.41.
    let bits = x.to_bits();
    let mut e = (bits >> 52) as i64 - 1023;
    let mut m = f64::from_bits(bits & 0x000F_FFFF_FFFF_FFFF | 1023 << 52);
    if m > std::f64::consts::SQRT_2 {
        m *= 0.5;
        e += 1;
    }
    let s = (m - 1.0) / (m + 1.0);
    let q = s * s;
    let ln = 2.0 * s * (1.0 + q * (1.0 / 3.0 + q * (1.0 / 5.0 + q * (1.0 / 7.0 + q * (1.0 / 9.0 + q * (1.0 / 11.0 + q * (1.0 / 13.0 + q / 15.0))))))) + e as f64 * std::f64::consts::LN_2;
    let z = y * ln;
    if z.abs() > 700.0 {
        return x.powf(y);
    }
    let k = (z * std::f64::consts::LOG2_E + 0.5).floor();
    let r = z - k * std::f64::consts::LN_2;
    let exp = 1.0 + r * (1.0 + r / 2.0 * (1.0 + r / 3.0 * (1.0 + r / 4.0 * (1.0 + r / 5.0 * (1.0 + r / 6.0 * (1.0 + r / 7.0 * (1.0 + r / 8.0 * (1.0 + r / 9.0 * (1.0 + r / 10.0 * (1.0 + r / 11.0 * (1.0 + r / 12.0)))))))))));
    exp * f64::from_bits(((k as i64 + 1023) as u64) << 52)
}

/// Value of a table of `[key, value...]` rows at `key`, splined, clamped at both ends.
pub fn lookup<const N: usize>(rows: &[[f64; N]], key: f64) -> [f64; N] {
    let last = rows.len() - 1;
    let i = rows.windows(2).position(|w| key <= w[1][0]).unwrap_or(last - 1);
    let f = ((key - rows[i][0]) / (rows[i + 1][0] - rows[i][0])).clamp(0.0, 1.0);
    spline(rows, i as f64 + f)
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub pos: Vec<Vec3>,
    pub nrm: Vec<Vec3>,
    pub uv: Vec<Uv>,
    pub skin: Vec<Skin>,
    /// Quads; a triangle repeats its last corner. Counter-clockwise from outside.
    pub quads: Vec<[u32; 4]>,
}

impl Mesh {
    pub fn vert(&mut self, p: Vec3, uv: Uv) -> u32 {
        self.pos.push(p);
        self.uv.push(uv);
        (self.pos.len() - 1) as u32
    }

    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.quads.push([a, b, c, d]);
    }

    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.quads.push([a, b, c, c]);
    }

    /// Rows of points joined into quads. Rows run upwards and points to the viewer's right when
    /// the outside faces the viewer.
    pub fn grid(rows: &[Vec<Vec3>], uv: impl Fn(usize, usize) -> Uv) -> Self {
        let mut m = Self::default();
        let n = rows[0].len();
        for (j, row) in rows.iter().enumerate() {
            for (i, p) in row.iter().enumerate() {
                m.vert(*p, uv(j, i));
            }
        }
        for j in 0..rows.len() - 1 {
            for i in 0..n - 1 {
                let a = (j * n + i) as u32;
                let n = n as u32;
                m.quad(a, a + 1, a + n + 1, a + n);
            }
        }
        m
    }

    /// Quads between two rows of vertices, the lower row first, outside facing the viewer when
    /// the rows run to the right.
    pub fn stitch(&mut self, low: &[u32], high: &[u32], closed: bool) {
        let n = low.len();
        for i in 0..if closed { n } else { n - 1 } {
            let k = (i + 1) % n;
            self.quad(low[i], low[k], high[k], high[i]);
        }
    }

    pub fn row(&mut self, pts: impl IntoIterator<Item = (Vec3, Uv)>) -> Vec<u32> {
        pts.into_iter().map(|(p, uv)| self.vert(p, uv)).collect()
    }

    /// Fan that closes a ring, facing like `stitch(ring, ..)` does.
    pub fn cap(&mut self, ring: &[u32], uv: Uv) {
        let mid = ring.iter().fold(Vec3::ZERO, |a, i| a + self.pos[*i as usize]) / ring.len() as f64;
        let c = self.vert(mid, uv);
        for i in 0..ring.len() {
            self.tri(ring[i], ring[(i + 1) % ring.len()], c);
        }
    }

    /// Both halves of a piece modelled on the left only; the picture is mirrored too.
    #[must_use]
    pub fn both_sides(mut self) -> Self {
        let mut other = self.mirrored();
        other.uv.iter_mut().for_each(|u| u[0] = 1.0 - u[0]);
        self.append(&other);
        self
    }

    /// Give a sheet a back `t` metres behind it and walls along its edges. Without them a piece of
    /// cloth has no silhouette, and so no ink line.
    pub fn thicken(&mut self, t: f64) {
        self.smooth_normals();
        let n = self.pos.len() as u32;
        let faces = self.quads.clone();
        for i in 0..n as usize {
            self.pos.push(self.pos[i] - self.nrm[i] * t);
            self.uv.push(self.uv[i]);
            if !self.skin.is_empty() {
                self.skin.push(self.skin[i]);
            }
        }
        let key = |p: Vec3| [p.x, p.y, p.z].map(|c| (c * 2e5).round() as i64);
        let mut used: HashMap<([i64; 3], [i64; 3]), u32> = HashMap::new();
        let sides = |q: &[u32; 4]| {
            let k = if q[2] == q[3] { 3 } else { 4 };
            let q = *q;
            (0..k).map(move |i| (q[i], q[(i + 1) % k]))
        };
        for (a, b) in faces.iter().flat_map(sides) {
            *used.entry((key(self.pos[a as usize]), key(self.pos[b as usize]))).or_insert(0) += 1;
        }
        for q in &faces {
            for (a, b) in sides(q) {
                if !used.contains_key(&(key(self.pos[b as usize]), key(self.pos[a as usize]))) {
                    self.quad(b, a, a + n, b + n);
                }
            }
            let r = q.map(|i| i + n);
            self.quads.push(if q[2] == q[3] { [r[1], r[0], r[2], r[2]] } else { [r[3], r[2], r[1], r[0]] });
        }
        self.nrm.clear();
    }

    /// Leaves out the vertices no face uses.
    /// Where a ring closes on itself the picture goes on beyond its end instead of running all the way
    /// back: `turn` is how much of the picture one round takes.
    pub fn close_rings(&mut self, turn: f32) {
        let mut twin: HashMap<u32, u32> = HashMap::new();
        for q in 0..self.quads.len() {
            let high = self.quads[q].iter().map(|i| self.uv[*i as usize][0]).fold(f32::MIN, f32::max);
            for c in 0..4 {
                let i = self.quads[q][c];
                if high - self.uv[i as usize][0] <= 0.5 * turn { continue }
                let n = *twin.entry(i).or_insert_with(|| {
                    let k = i as usize;
                    self.pos.push(self.pos[k]);
                    self.uv.push([self.uv[k][0] + turn, self.uv[k][1]]);
                    if k < self.nrm.len() { self.nrm.push(self.nrm[k]) }
                    if k < self.skin.len() { self.skin.push(self.skin[k]) }
                    self.pos.len() as u32 - 1
                });
                self.quads[q][c] = n;
            }
        }
    }

    pub fn compact(&mut self) {
        let mut to = vec![u32::MAX; self.pos.len()];
        let mut from = Vec::new();
        for i in self.quads.iter_mut().flatten() {
            let old = *i as usize;
            if to[old] == u32::MAX {
                to[old] = from.len() as u32;
                from.push(old);
            }
            *i = to[old];
        }
        fn pick<T: Copy>(of: &mut Vec<T>, from: &[usize]) {
            if !of.is_empty() {
                *of = from.iter().map(|i| of[*i]).collect();
            }
        }
        pick(&mut self.pos, &from);
        pick(&mut self.nrm, &from);
        pick(&mut self.uv, &from);
        pick(&mut self.skin, &from);
    }

    pub fn append(&mut self, o: &Self) {
        let base = self.pos.len() as u32;
        self.pos.extend(&o.pos);
        self.nrm.extend(&o.nrm);
        self.uv.extend(&o.uv);
        self.skin.extend(&o.skin);
        self.quads.extend(o.quads.iter().map(|q| q.map(|i| i + base)));
    }

    #[must_use]
    pub fn mapped(mut self, f: impl Fn(Vec3) -> Vec3) -> Self {
        self.pos.iter_mut().for_each(|p| *p = f(*p));
        self
    }

    /// The other half of a left/right pair: mirrored across `x = 0` with faces kept outward and
    /// split along the same diagonal.
    #[must_use]
    pub fn mirrored(&self) -> Self {
        let flip = |p: &Vec3| v(-p.x, p.y, p.z);
        Self {
            pos: self.pos.iter().map(flip).collect(),
            nrm: self.nrm.iter().map(flip).collect(),
            uv: self.uv.clone(),
            skin: self.skin.clone(),
            quads: self.quads.iter().map(|q| if q[2] == q[3] { [q[1], q[0], q[2], q[2]] } else { [q[0], q[3], q[2], q[1]] }).collect(),
        }
    }

    /// Smooth normals. Vertices in the same place share one, so texture seams do not show.
    pub fn smooth_normals(&mut self) {
        let key = |p: Vec3| [p.x, p.y, p.z].map(|c| (c * 2e5).round() as i64);
        let mut sum: HashMap<[i64; 3], Vec3> = HashMap::new();
        for q in &self.quads {
            let p = q.map(|i| self.pos[i as usize]);
            // Diagonals give the area-weighted normal of a quad, flat or not.
            let n = if q[2] == q[3] { (p[1] - p[0]).cross(p[2] - p[0]) } else { (p[2] - p[0]).cross(p[3] - p[1]) };
            for corner in &p[..if q[2] == q[3] { 3 } else { 4 }] {
                *sum.entry(key(*corner)).or_insert(Vec3::ZERO) += n;
            }
        }
        // Where two sides of a sheet lie on each other they cancel out.
        self.nrm = self.pos.iter().map(|p| sum.get(&key(*p)).map(|n| n.normalized()).filter(|n| n.len() > 0.5).unwrap_or(Vec3::Y)).collect();
    }

    /// Move every vertex `rounds` times towards the middle of its neighbours, as far as `soft` says
    /// for its place (0 stays, 1 goes half way), and its bone weights with it.
    pub fn relax(&mut self, rounds: usize, soft: impl Fn(Vec3) -> f64) {
        let key = |p: Vec3| [p.x, p.y, p.z].map(|c| (c * 2e5).round() as i64);
        // Vertices in the same place move as one.
        let mut ids: HashMap<[i64; 3], usize> = HashMap::new();
        let mut first = Vec::new();
        let of: Vec<usize> = self.pos.iter().enumerate().map(|(i, p)| *ids.entry(key(*p)).or_insert_with(|| { first.push(i); first.len() - 1 })).collect();
        let k: Vec<f64> = first.iter().map(|i| soft(self.pos[*i])).collect();
        let mut near: Vec<Vec<usize>> = vec![Vec::new(); first.len()];
        for q in &self.quads {
            for e in 0..4 {
                let (a, b) = (of[q[e] as usize], of[q[(e + 1) % 4] as usize]);
                if a != b && k[a] > 0.0 && !near[a].contains(&b) {
                    near[a].push(b);
                }
                if a != b && k[b] > 0.0 && !near[b].contains(&a) {
                    near[b].push(a);
                }
            }
        }
        let mut pos: Vec<Vec3> = first.iter().map(|i| self.pos[*i]).collect();
        let mut skin: Vec<Vec<(u8, f64)>> = first.iter().map(|i| self.skin.get(*i).map_or(Vec::new(), |s| s.iter().map(|e| (e.0, f64::from(e.1))).collect())).collect();
        for _ in 0..rounds {
            let (old, was) = (pos.clone(), skin.clone());
            for i in (0..pos.len()).filter(|i| k[*i] > 0.0 && !near[*i].is_empty()) {
                let (n, f) = (near[i].len() as f64, 0.5 * k[i]);
                pos[i] = old[i].lerp(near[i].iter().fold(Vec3::ZERO, |a, j| a + old[*j]) / n, f);
                // The middle line of a half stays in the middle.
                if old[i].x == 0.0 {
                    pos[i].x = 0.0;
                }
                if was[i].is_empty() {
                    continue;
                }
                let mut w: Vec<(u8, f64)> = was[i].iter().map(|e| (e.0, e.1 * (1.0 - f))).collect();
                for e in near[i].iter().flat_map(|j| &was[*j]) {
                    match w.iter_mut().find(|x| x.0 == e.0) {
                        Some(x) => x.1 += e.1 * f / n,
                        None => w.push((e.0, e.1 * f / n)),
                    }
                }
                skin[i] = w;
            }
        }
        for (i, o) in of.iter().enumerate().filter(|(_, o)| k[**o] > 0.0) {
            self.pos[i] = pos[*o];
            if !self.skin.is_empty() {
                self.skin[i] = crate::body::pack(skin[*o].clone());
            }
        }
    }

    /// Bend normals towards those of a simpler shape, so toon shading falls in clean areas.
    pub fn blend_normals(&mut self, amount: f64, ideal: impl Fn(Vec3) -> Vec3) {
        for (n, p) in self.nrm.iter_mut().zip(&self.pos) {
            *n = n.lerp(ideal(*p).normalized(), amount).normalized();
        }
    }

    pub fn paint_skin(&mut self, f: impl Fn(Vec3) -> Skin) {
        self.skin = self.pos.iter().map(|p| f(*p)).collect();
    }

    pub fn triangles(&self) -> impl Iterator<Item = [u32; 3]> + '_ {
        self.quads.iter().flat_map(|q| {
            let second = (q[2] != q[3]).then_some([q[0], q[2], q[3]]);
            std::iter::once([q[0], q[1], q[2]]).chain(second)
        })
    }
}

/// Closed rings joined into a tube, first ring at the start. Rings turn counter-clockwise seen
/// from the end of the tube looking back at its start. `u` wraps with a seam at the first point.
pub fn tube(rings: &[Vec<Vec3>], uv: impl Fn(f64, usize) -> Uv, cap_start: bool, cap_end: bool) -> Mesh {
    let n = rings[0].len();
    let rows: Vec<Vec<Vec3>> = rings.iter().map(|r| r.iter().copied().chain([r[0]]).collect()).collect();
    let mut m = Mesh::grid(&rows, |j, i| uv(i as f64 / n as f64, j));
    let mut cap = |j: usize, end: bool| {
        let mid = rings[j].iter().fold(Vec3::ZERO, |a, p| a + *p) / n as f64;
        let c = m.vert(mid, uv(0.5, j));
        for i in 0..n {
            let (a, b) = ((j * (n + 1) + i) as u32, (j * (n + 1) + i + 1) as u32);
            if end { m.tri(a, b, c) } else { m.tri(b, a, c) }
        }
    };
    if cap_start {
        cap(0, false);
    }
    if cap_end {
        cap(rings.len() - 1, true);
    }
    m
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_quick_power_is_right_to_the_twelfth_digit() {
        for i in 0..4000 {
            let (x, y) = (3.0 * crate::paint::hash(2 * i), 6.0 * crate::paint::hash(2 * i + 1) - 1.5);
            let (a, b) = (super::near_power(x, y), x.powf(y));
            assert!((a - b).abs() <= 2e-12 * b, "{x}^{y}: {a} instead of {b}");
        }
        assert_eq!((super::near_power(0.0, 0.7), super::near_power(1.0, 5.0), super::near_power(0.3, 0.0)), (0.0, 1.0, 1.0));
    }
}
