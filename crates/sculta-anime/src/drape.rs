//! How cloth lies on a body. A garment does not keep a figure of its own: it rests on the skin where
//! the body stands out, is drawn tight across the hollows between such places, and below the last
//! one it falls.
use crate::mesh::Far;
use crate::body::{Figure, Form, Net, Shape};
use crate::mesh::{mix, ramp};
use sculta_core::math::Vec3;
use std::cell::RefCell;
use std::f64::consts::PI;
use std::sync::Arc;

/// Steps from the front to the back.
const ROUND: usize = 72;
/// Heights, as positions on the body.
const LOW: f64 = 0.024;
const HIGH: f64 = 0.956;
const ROWS: usize = 188;

/// How far something reaches from an upright line inside the body, by height and by the way round
/// from the front to the back; both sides are the same.
#[derive(Debug, Clone)]
pub struct Cover {
    /// Where the line stands.
    mid: f64,
    /// Lowest and highest row in metres.
    ends: [f64; 2],
    /// Between these heights the body goes over into the shoulders.
    neck: [f64; 2],
    far: Vec<[f64; ROUND + 1]>,
}

/// The skin itself, and what a band laid round it at every height would touch.
#[derive(Debug, Clone)]
pub struct Skinned {
    pub skin: Cover,
    pub band: Cover,
}

fn way(i: usize) -> f64 {
    PI * i as f64 / ROUND as f64
}

impl Cover {
    fn empty(f: &Figure) -> Self {
        Self { mid: f.g(-0.004), ends: [f.y(LOW), f.y(HIGH)], neck: [f.y(0.922), f.y(0.948)], far: vec![[0.0; ROUND + 1]; ROWS] }
    }

    fn y(&self, j: usize) -> f64 {
        mix(self.ends[0], self.ends[1], j as f64 / (ROWS - 1) as f64)
    }

    /// How far it reaches in the direction `a` at the height `y`.
    pub fn far(&self, a: f64, y: f64) -> f64 {
        let j = ((y - self.ends[0]) / (self.ends[1] - self.ends[0]) * (ROWS - 1) as f64).clamp(0.0, (ROWS - 1) as f64 - 1e-9);
        let a = (a + PI).rem_euclid(2.0 * PI) - PI;
        let i = (a.abs() / PI * ROUND as f64).min(ROUND as f64 - 1e-9);
        let (j0, i0) = (j as usize, i as usize);
        let (t, u) = (j - j0 as f64, i - i0 as f64);
        let row = |r: &[f64; ROUND + 1]| mix(r[i0], r[i0 + 1], u);
        mix(row(&self.far[j0]), row(&self.far[j0 + 1]), t)
    }

    pub fn at(&self, a: f64, y: f64) -> Vec3 {
        let (s, c) = a.sin_cos();
        let r = self.far(a, y);
        Vec3::new(r * s, y, self.mid + r * c)
    }

    /// Round the foot of the neck the body goes over into the shoulders: 1 where this says nothing.
    pub fn high(&self, y: f64) -> f64 {
        ramp(self.neck[0], self.neck[1], y)
    }

    /// Where the line stands from which it is measured.
    pub fn middle(&self) -> f64 {
        self.mid
    }

    /// The way round of a place.
    pub fn way(&self, p: Vec3) -> f64 {
        p.x.atan2(p.z - self.mid)
    }

    /// Changes every place by its way round and height in metres.
    pub fn each(mut self, to: impl Fn(f64, f64, f64) -> f64) -> Self {
        for j in 0..ROWS {
            let y = self.y(j);
            for (i, r) in self.far[j].iter_mut().enumerate() {
                *r = to(way(i), y, *r);
            }
        }
        self
    }

    pub fn grown(self, by: f64) -> Self {
        self.each(|_, _, r| r + by)
    }

    /// Lies over another one with `gap(share of the height)` between them.
    pub fn over(self, other: &Cover, gap: impl Fn(f64) -> Option<f64>) -> Self {
        self.each(|a, y, r| gap(y).map_or(r, |g| r.max(other.far(a, y) + g)))
    }

    /// Lies over these points with `gap` between them; below the lowest of them it hangs as far out as there.
    pub fn clears(mut self, points: impl Iterator<Item = Vec3>, gap: f64) -> Self {
        let mut most = vec![[0.0_f64; ROUND + 1]; ROWS];
        let tall = (self.ends[1] - self.ends[0]) / (ROWS - 1) as f64;
        for p in points {
            let (r, a) = (p.x.far(p.z - self.mid), self.way(p).abs());
            let (j, i) = (((p.y - self.ends[0]) / tall).round(), (a / PI * ROUND as f64).round() as usize);
            if j < 0.0 || j >= ROWS as f64 { continue }
            // Points stand apart, and what lies over them is not drawn in between two of them.
            for row in &mut most[(j as usize).saturating_sub(4)..(j as usize + 5).min(ROWS)] {
                for m in &mut row[i.saturating_sub(5)..(i + 6).min(ROUND + 1)] { *m = m.max(r) }
            }
        }
        for i in 0..=ROUND {
            let mut last = 0.0;
            for j in (0..ROWS).rev() {
                if most[j][i] > 0.0 { last = most[j][i] }
                if last > 0.0 { self.far[j][i] = self.far[j][i].max(last + gap) }
            }
        }
        self
    }

    /// Stays inside another one, `gap` under it, where `there` says so.
    pub fn within(self, other: &Cover, gap: f64, there: impl Fn(f64) -> bool) -> Self {
        self.each(|a, y, r| if there(y) { r.min(other.far(a, y) - gap) } else { r })
    }

    /// What a finished form reaches.
    pub fn of(f: &Figure, form: &Form) -> Self {
        let mut c = Self::empty(f);
        for j in 0..ROWS {
            let y = c.y(j);
            let ring: Vec<[f64; 2]> = (0..=2 * ROUND).map(|i| { let p = form.at(PI * i as f64 / (2 * ROUND) as f64, y); [c.way(p).abs(), p.x.far(p.z - c.mid)] }).collect();
            let mut k = 0;
            for i in 0..=ROUND {
                while k + 2 < ring.len() && ring[k + 1][0] < way(i) {
                    k += 1;
                }
                let (p, q) = (ring[k], ring[k + 1]);
                c.far[j][i] = mix(p[1], q[1], ((way(i) - p[0]) / (q[0] - p[0]).max(1e-9)).clamp(0.0, 1.0));
            }
        }
        c
    }

    /// Drawn tight from the lowest to the highest of the heights in `span`: `pull` says for each way
    /// round how much of a hollow it bridges, 0 none to 1 all, and how far it leaves the body at most.
    pub fn taut(mut self, span: [f64; 2], pull: impl Fn(f64) -> [f64; 2]) -> Self {
        let rows: Vec<usize> = (0..ROWS).filter(|j| (span[0]..=span[1]).contains(&self.y(*j))).collect();
        for i in 0..=ROUND {
            let [share, most] = pull(way(i));
            // The upper hull of its outline seen from the side.
            let mut hull: Vec<usize> = Vec::new();
            for j in rows.iter().copied() {
                while let [.., a, b] = hull[..] {
                    let (p, q, r) = (self.far[a][i], self.far[b][i], self.far[j][i]);
                    if (q - p) * (j - a) as f64 <= (r - p) * (b - a) as f64 { hull.pop(); } else { break }
                }
                hull.push(j);
            }
            for w in hull.windows(2) {
                let (p, q) = (self.far[w[0]][i], self.far[w[1]][i]);
                for j in w[0] + 1..w[1] {
                    let gap = share * (mix(p, q, (j - w[0]) as f64 / (w[1] - w[0]) as f64) - self.far[j][i]);
                    // It comes to its limit gently.
                    self.far[j][i] += if most > 0.0 { most * (gap / most).tanh() } else { 0.0 };
                }
            }
        }
        self
    }

    /// Elastic cloth pulled over it, `off` metres thick: a sheet in balance between its own pull, round the
    /// body and up and down, and what holds it out. It lies on what stands out and goes straight across
    /// what does not, and where it ends nothing pulls. `there` says where there is cloth, by the way round
    /// and the height in metres. The second is how hard it presses, by the same places: nothing where it
    /// is free of the skin.
    pub fn stretched(&self, there: impl Fn(f64, f64) -> bool, pull: [f64; 2], off: f64) -> (Self, Self) {
        let on: Vec<[bool; ROUND + 1]> = (0..ROWS).map(|j| { let y = self.y(j); std::array::from_fn(|i| there(way(i), y)) }).collect();
        let floor = |j: usize, i: usize| self.far[j][i] + off;
        let mut out = self.clone().grown(off);
        let tall = self.y(1) - self.y(0);
        let (turn, up) = ((PI / ROUND as f64).cos(), pull[1] / (tall * tall));
        let step = PI / ROUND as f64;
        // Where the pull of the four neighbours would take it, and how strongly.
        let goal = |far: &[[f64; ROUND + 1]], j: usize, i: usize| -> [f64; 2] {
            let (l, r) = (if i == 0 { 1 } else { i - 1 }, if i == ROUND { ROUND - 1 } else { i + 1 });
            let (mut sum, mut all) = (0.0, 0.0);
            if on[j][l] && on[j][r] {
                let (a, b) = (far[j][l], far[j][r]);
                let k = pull[0] / (far[j][i] * step).powi(2);
                sum += k * 2.0 * a * b * turn / (a + b);
                all += k;
            }
            if j > 0 && j + 1 < ROWS && on[j - 1][i] && on[j + 1][i] {
                sum += up * 0.5 * (far[j - 1][i] + far[j + 1][i]);
                all += up;
            }
            [sum, all]
        };
        for round in 0..260 {
            let mut most = 0.0_f64;
            for k in 0..ROWS * (ROUND + 1) {
                let k = if round % 2 == 0 { k } else { ROWS * (ROUND + 1) - 1 - k };
                let (j, i) = (k / (ROUND + 1), k % (ROUND + 1));
                if !on[j][i] { continue }
                let [sum, all] = goal(&out.far, j, i);
                if all == 0.0 { continue }
                let old = out.far[j][i];
                let new = (old + 1.72 * (sum / all - old)).max(floor(j, i));
                most = most.max((new - old).abs());
                out.far[j][i] = new;
            }
            if most < 2e-6 { break }
        }
        let mut press = self.clone();
        for j in 0..ROWS {
            for i in 0..=ROUND {
                let [sum, all] = if on[j][i] { goal(&out.far, j, i) } else { [0.0; 2] };
                press.far[j][i] = if out.far[j][i] <= floor(j, i) + 1e-5 { (all * out.far[j][i] - sum).max(0.0) } else { 0.0 };
            }
        }
        (out, press)
    }

    /// Down from the height `from` it falls: it never comes back in below what holds it out, and
    /// opens by `flare(way round, height)` for every metre.
    pub fn fallen(mut self, from: f64, flare: impl Fn(f64, f64) -> f64) -> Self {
        for j in (0..ROWS - 1).rev() {
            let (y, step) = (self.y(j), self.y(j + 1) - self.y(j));
            if y < from {
                for i in 0..=ROUND {
                    self.far[j][i] = self.far[j][i].max(self.far[j + 1][i] + flare(way(i), y) * step);
                }
            }
        }
        self
    }

    /// Evens it out between the heights in `span`; cloth has no edges where it leaves the body.
    pub fn even(mut self, rounds: usize, span: [f64; 2]) -> Self {
        for _ in 0..rounds {
            let old = self.far.clone();
            for j in 1..ROWS - 1 {
                if !(span[0]..=span[1]).contains(&self.y(j)) {
                    continue;
                }
                for i in 0..=ROUND {
                    let (l, r) = (old[j][if i == 0 { 1 } else { i - 1 }], old[j][if i == ROUND { ROUND - 1 } else { i + 1 }]);
                    self.far[j][i] = 0.4 * old[j][i] + 0.15 * (l + r + old[j - 1][i] + old[j + 1][i]);
                }
            }
        }
        self
    }
}

impl Skinned {
    fn new(f: &Figure, net: &Net) -> Self {
        let mut skin = Cover::empty(f);
        let mut band = skin.clone();
        let mut cuts: Vec<Vec<[[f64; 2]; 2]>> = vec![Vec::new(); ROWS];
        let tall = (skin.ends[1] - skin.ends[0]) / (ROWS - 1) as f64;
        for q in &net.faces {
            if q.iter().any(|i| net.arm[*i as usize] > 0.03) {
                continue;
            }
            let p = q.map(|i| net.pos[i as usize]);
            for t in [[p[0], p[1], p[2]], [p[0], p[2], p[3]]] {
                let (lo, hi) = t.iter().fold((f64::MAX, f64::MIN), |e, p| (e.0.min(p.y), e.1.max(p.y)));
                let first = ((lo - skin.ends[0]) / tall).ceil().max(0.0) as usize;
                for (j, cut) in cuts.iter_mut().enumerate().skip(first) {
                    let y = skin.y(j) + 1e-7;
                    if y > hi {
                        break;
                    }
                    let on: Vec<[f64; 2]> = [(0, 1), (1, 2), (2, 0)].iter().filter(|(a, b)| (t[*a].y < y) != (t[*b].y < y)).map(|(a, b)| { let q = t[*a].lerp(t[*b], (y - t[*a].y) / (t[*b].y - t[*a].y)); [q.x, q.z - skin.mid] }).collect();
                    if let [a, b] = on[..] {
                        cut.push([a, b]);
                    }
                }
            }
        }
        // How far a line between two places lies out in a direction.
        let reach = |[a, b]: [[f64; 2]; 2], [s, c]: [f64; 2]| {
            let (ka, kb) = (a[0] * c - a[1] * s, b[0] * c - b[1] * s);
            if (ka > 1e-12 && kb > 1e-12) || (ka < -1e-12 && kb < -1e-12) || (ka - kb).abs() < 1e-12 {
                return None;
            }
            let t = ka / (ka - kb);
            let r = mix(a[0], b[0], t) * s + mix(a[1], b[1], t) * c;
            (r > 0.0).then_some(r)
        };
        for (j, cut) in cuts.iter().enumerate() {
            let mut all: Vec<[f64; 2]> = cut.iter().flatten().flat_map(|p| [*p, [-p[0], p[1]]]).collect();
            all.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
            let mut ring: Vec<[f64; 2]> = Vec::new();
            for back in [false, true] {
                let start = ring.len();
                let mut add = |p: [f64; 2]| {
                    while ring.len() >= start + 2 {
                        let (a, b) = (ring[ring.len() - 2], ring[ring.len() - 1]);
                        if (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) <= 0.0 { ring.pop(); } else { break }
                    }
                    ring.push(p);
                };
                if back { all.iter().rev().for_each(|p| add(*p)) } else { all.iter().for_each(|p| add(*p)) }
                ring.pop();
            }
            for i in 0..=ROUND {
                let (s, c) = way(i).sin_cos();
                let hull = (0..ring.len()).filter_map(|k| reach([ring[k], ring[(k + 1) % ring.len()]], [s, c])).fold(0.0, f64::max);
                band.far[j][i] = hull;
                let own = cut.iter().filter_map(|e| reach(*e, [s, c])).fold(0.0, f64::max);
                skin.far[j][i] = if own > 0.0 { own } else { hull };
            }
        }
        Self { skin, band }
    }
}

impl Figure {
    /// The outline of the body under clothes.
    pub fn skinned(&self) -> Arc<Skinned> {
        thread_local! { static LAST: RefCell<Option<(Shape, Arc<Skinned>)>> = const { RefCell::new(None) } }
        LAST.with(|last| {
            let mut last = last.borrow_mut();
            match &*last {
                Some((shape, s)) if *shape == self.shape => s.clone(),
                _ => {
                    let s = Arc::new(Skinned::new(self, &self.net(&self.bones())));
                    *last = Some((self.shape, s.clone()));
                    s
                }
            }
        })
    }

    /// Something close round the body, `ease` metres off, that does not go into its hollows.
    pub fn close(&self, ease: f64) -> Form {
        self.torso(ease).covered(self.skinned().band.clone().grown(ease))
    }

    /// A skirt from its waist, held `room` metres off the hips, down to the hem. `flare` is how much
    /// it opens for every metre it falls: in front, at the sides and behind.
    pub fn skirt_cover(&self, top: f64, room: f64, flare: [f64; 3]) -> Cover {
        let s = self.skinned();
        let hip = self.y(0.600);
        let span = [self.y(0.560), self.y(top)];
        s.band
            .clone()
            .each(|_, y, r| r + mix(0.0060, room, ramp(self.y(top), self.y(top - 0.060), y)))
            .taut(span, |_| [0.35, 0.012])
            .fallen(self.y(top) - 0.004, |a, y| {
                let (sn, c) = a.sin_cos();
                let open = flare[1] * sn * sn + if c > 0.0 { flare[0] } else { flare[2] } * c * c;
                // From where the hips are widest it falls in one straight line.
                open * ramp(hip + self.g(0.050), hip - self.g(0.010), y)
            })
            .even(10, [self.y(LOW), self.y(top) - 0.010])
    }
}

impl Form {
    /// Where a place on the skin comes to lie on the form: straight out from the middle, so that
    /// neighbours stay neighbours. Without a cover it goes by the way round `a`.
    pub fn beyond(&self, skin: Vec3, y: f64, a: f64) -> Vec3 {
        match &self.4 {
            Some(c) => c.at(c.way(skin), y).lerp(self.at(a, y), c.high(y)),
            None => self.at(a, y),
        }
    }

    /// The angle under which [`Form::at`] gives a place.
    pub fn way(&self, p: Vec3) -> f64 {
        let to = |p: Vec3| match &self.4 {
            Some(c) => c.way(p),
            None => p.x.atan2(p.z),
        };
        let (mut lo, mut hi, goal) = (0.0, PI, to(p));
        for _ in 0..24 {
            let m = 0.5 * (lo + hi);
            if to(self.at(m, p.y)) < goal { lo = m } else { hi = m }
        }
        0.5 * (lo + hi)
    }

    /// The same form lying where `cover` says, up to the collar bones.
    pub fn covered(mut self, cover: Cover) -> Self {
        self.4 = Some(Arc::new(cover));
        self
    }
}
