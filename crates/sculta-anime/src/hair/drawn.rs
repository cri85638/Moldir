//! Hair after a picture. The picture says where every lock runs and how wide it is; here each one is
//! laid on the volume of the hair, at the depth that puts it in the same place when the head is seen
//! from where the picture was drawn. From there it is a lock like any other: round, lit, and on bones.
//!
//! Places in the picture are in head heights from the tip of the chin: to the viewer's right and up.

use crate::mesh::Far;
use super::{even, mix, rad, ramp, smooth, spline3, v, Chain, Hair, HairParts, Lock, Zone, DROP, MID, RADII};
use sculta_core::math::Vec3;

/// How far in front of the middle of the neck the chin lies, which is where the picture is held on.
const CHIN_Z: f64 = 0.0;

/// How high over the skull hair stands at least at the crown, as that of the other styles does.
const CROWN: f64 = 0.083;

/// The picture: how it looks at the head, and the outline of the mass of the hair.
#[derive(Debug, Clone, Default)]
pub struct Drawn {
    /// Degrees the head is turned to the viewer's right.
    pub turn: f64,
    /// Height, left and right edge of the hair without its tips, from the lowest row to the top.
    pub mass: Vec<[f64; 3]>,
}

/// One lock of the picture from its root to its tip.
#[derive(Debug, Clone)]
pub struct Strand {
    /// Place and half the width there; without widths it has the form of any lock.
    pub points: Vec<[f64; 3]>,
    pub width: f64,
    /// How far it stands off the hair under it.
    pub lift: f64,
    /// 0 under others, 1 in the middle, 2 on top.
    pub layer: usize,
    /// The other side of the head has the same.
    pub mirror: bool,
    /// It hangs behind the ear and the jaw.
    pub behind: bool,
    /// A bundle that comes out of a tie, this far in front of the middle of the neck.
    pub tail: Option<f64>,
}

/// The way from the head to the picture and back.
#[derive(Debug, Clone, Copy)]
struct View {
    s: f64,
    c: f64,
}

impl View {
    /// To the right and towards the viewer, from the middle of the hair.
    fn of(self, x: f64, z: f64) -> (f64, f64) {
        (x * self.c + z * self.s, z * self.c - x * self.s)
    }

    fn back(self, u: f64, w: f64) -> (f64, f64) {
        (u * self.c - w * self.s, u * self.s + w * self.c)
    }

    /// Where the middle of the hair lies to the right of the chin.
    fn middle(self) -> f64 {
        (MID.z - CHIN_Z) * self.s
    }
}

impl Drawn {
    fn view(&self) -> View {
        let (s, c) = rad(self.turn).sin_cos();
        View { s, c }
    }

    /// Both edges at a height, from the middle of the hair.
    fn edges(&self, y: f64) -> Option<[f64; 2]> {
        let m = &self.mass;
        if m.len() < 2 {
            return None;
        }
        let i = m.windows(2).position(|w| y <= w[1][0]).unwrap_or(m.len() - 2);
        let t = ((y - m[i][0]) / (m[i + 1][0] - m[i][0]).max(1e-9)).clamp(0.0, 1.0);
        let mid = self.view().middle();
        // Up to the crown it closes in a dome: a drawing is often flat on top, and a head seen from
        // all sides may not be.
        let high = ((y - MID.y) / (self.top()? - MID.y)).clamp(0.0, 1.0);
        let round = (1.0 - high.raised(2.2)).sqrt();
        let most = |k: usize| m.iter().filter(|r| r[0] > MID.y - 0.10).map(|r| (r[k] - mid).abs()).fold(RADII[0], f64::max) * round;
        Some([(mix(m[i][1], m[i + 1][1], t) - mid).max(-most(1)), (mix(m[i][2], m[i + 1][2], t) - mid).min(most(2))])
    }

    /// How high the hair stands.
    pub(super) fn top(&self) -> Option<f64> {
        self.mass.last().map(|r| r[0].max(MID.y + RADII[1] + CROWN))
    }

    /// Made-up hair stays behind the outline of the picture, or it would bury the points that stand
    /// out from it.
    pub(super) fn held(&self, p: Vec3) -> Vec3 {
        let Some([left, right]) = self.edges(p.y) else { return p };
        let e = self.view();
        let (u, w) = e.of(p.x - MID.x, p.z - MID.z);
        let (mid, half) = (0.5 * (left + right), (0.5 * (right - left) - 0.022).max(0.05));
        let far = (u - mid).abs();
        if far <= 0.75 * half {
            return p;
        }
        let far = 0.75 * half + 0.25 * half * (1.0 - (-(far - 0.75 * half) / (0.25 * half)).exp());
        let (x, z) = e.back(mid + far * (u - mid).signum(), w);
        v(MID.x + x, p.y, MID.z + z)
    }

    /// A place of the plain volume, from its middle, on the volume of the picture: at every height it
    /// is as wide as drawn, and as much deeper. `r` is half the width, the depth in front and behind.
    pub(super) fn fitted(&self, x: f64, z: f64, y: f64, r: [f64; 3]) -> (f64, f64) {
        let Some([left, right]) = self.edges(y) else { return (x, z) };
        let e = self.view();
        let reach = |r: [f64; 3], to: f64| to * (r[0] * e.c).far(if to * e.s > 0.0 { r[1] } else { r[2] } * e.s);
        // Never inside the skull.
        let round = 1.0 - ((y - MID.y).max(0.0) / self.top().map_or(RADII[1], |t| t - MID.y)).min(1.0).powi(2);
        let bone = [RADII[0], RADII[2], RADII[3]].map(|r| r * round.sqrt() + 0.030);
        let skull = |to: f64| reach(bone, to);
        let bare = ramp(0.20, 0.45, y);
        let (a, b) = (reach(r, -1.0), reach(r, 1.0));
        let (left, right) = (mix(left, left.min(skull(-1.0)), bare), mix(right, right.max(skull(1.0)), bare));
        // Each side by itself from the middle of the head: moved over as a whole, it would let the
        // skull through on the slant.
        let by = |to: f64, from: f64| (to / if from.abs() < 1e-6 { 1e-6f64.copysign(from) } else { from }).clamp(0.60, 2.10);
        let (l, far) = (by(left, a), by(right, b));
        let (u, w) = e.of(x, z);
        let k = 0.5 * (l + far);
        let deep = mix(1.0, k, 0.6).max((bone[1] / r[1].max(1e-6)).min(1.3) * bare).max(1.0);
        e.back(u * if u < 0.0 { l } else { far }, w * deep)
    }
}

impl Hair {
    /// Where the picture shows `u`, `y`: on the near side of the hair, or beside it at the depth of its
    /// edge. Also how squarely the surface faces the viewer there.
    fn seen(&self, d: &Drawn, u: f64, y: f64, behind: bool) -> (Vec3, f64) {
        let e = d.view();
        let top = self.crown();
        let deep = if y > MID.y { ((y.min(top - 1e-3) - MID.y) / (top - MID.y)).clamp(0.0, 1.0).acos() * 2.0 / std::f64::consts::PI } else { 1.0 + (MID.y - y) / DROP };
        let u = u - e.middle();
        const N: usize = 90;
        let ring: Vec<(f64, f64)> = (0..N).map(|i| { let p = self.shell(rad(4.0 * i as f64), deep, 0.0) - MID; e.of(p.x, p.z) }).collect();
        let (lo, hi) = ring.iter().fold(((9.0, 0.0), (-9.0, 0.0)), |(l, h): ((f64, f64), (f64, f64)), p| (if p.0 < l.0 { *p } else { l }, if p.0 > h.0 { *p } else { h }));
        let w = if u <= lo.0 {
            lo.1
        } else if u >= hi.0 {
            hi.1
        } else {
            (0..N).filter_map(|i| {
                let (a, b) = (ring[i], ring[(i + 1) % N]);
                ((a.0 <= u) != (b.0 <= u)).then(|| mix(a.1, b.1, (u - a.0) / (b.0 - a.0)))
            }).fold(if behind { f64::MAX } else { f64::MIN }, |a, b| if behind { a.min(b).max(-0.30) } else { a.max(b) })
        };
        // Hair that is wide stands off to the sides and not in front of the face: beside it lies no
        // nearer to the viewer than on a head without it.
        let reach = |a: f64, b: f64| ((RADII[0] + 0.03) * a).far((RADII[2] + 0.03) * b);
        let plain = reach(e.s, e.c) * (1.0 - (u / reach(e.c, e.s)).powi(2)).max(0.0).sqrt();
        let w = mix(w, w.min(plain), ramp(0.92, 0.62, y));
        let across = ((u - 0.5 * (lo.0 + hi.0)) / (0.5 * (hi.0 - lo.0)).max(1e-6)).abs().min(1.0);
        let (x, z) = e.back(u, w);
        (v(MID.x + x, y, MID.z + z), (1.0 - across * across).sqrt())
    }

    /// Both edges of the volume at a height, as the picture shows them.
    fn sides(&self, d: &Drawn, y: f64) -> (f64, f64) {
        let e = d.view();
        let deep = self.below_crown(y);
        let drawn = d.edges(y).map_or((0.0, 0.0), |[l, h]| (l + e.middle(), h + e.middle()));
        (0..60).map(|i| { let p = self.shell(rad(6.0 * i as f64), deep, 0.0) - MID; e.of(p.x, p.z).0 + e.middle() }).fold(drawn, |(l, h), u| (l.min(u), h.max(u)))
    }

    /// Distance from the crown of a height, as `shell` counts it.
    pub(super) fn below_crown(&self, y: f64) -> f64 {
        let top = self.crown();
        if y > MID.y { ((y - MID.y) / (top - MID.y)).min(1.0).acos() * 2.0 / std::f64::consts::PI } else { 1.0 + (MID.y - y) / DROP }
    }

    /// The locks of the picture.
    pub(super) fn strands(&self) -> Vec<Lock> {
        let plain = Drawn::default();
        let d = self.drawn.as_ref().unwrap_or(&plain);
        let e = d.view();
        let mut out = Vec::new();
        for (i, s) in self.strands.iter().enumerate().filter(|(_, s)| s.tail.is_none()) {
            let id = 3000 + 2 * i as i64;
            // Even steps along the drawn line.
            let line: Vec<Vec3> = s.points.iter().map(|p| v(p[0], p[1], p[2])).collect();
            let fine: Vec<Vec3> = (0..=80).map(|k| spline3(&line, f64::from(k) / 80.0 * (line.len() - 1) as f64)).collect();
            let long: f64 = fine.windows(2).map(|w| (w[1] - w[0]).len()).sum();
            let n = (long / mix(0.034, 0.026, self.curls.max(0.5 * self.wave.min(1.0)))).round().clamp(12.0, mix(46.0, 64.0, self.curls)) as usize;
            let fine = even(&fine, n);
            // On its way over the head it stays on the volume, or it would stand off like a handle; only
            // towards its tip may it stand out, and below the ears it hangs free.
            let fine: Vec<Vec3> = fine
                .iter()
                .enumerate()
                .map(|(k, p)| {
                    let (lo, hi) = self.sides(d, p.y);
                    let free = 0.012 + 0.30 * ramp(0.42, 0.18, p.y) + 0.60 * ramp(0.55, 0.95, k as f64 / (n - 1) as f64);
                    v(p.x.clamp(lo.min(0.0) - free, hi.max(0.0) + free), p.y, p.z)
                })
                .collect();
            // Which way it lies on the head, then its depth evened out: where it leaves the volume
            // the depth would jump, and that shows from the side.
            let mut depth: Vec<f64> = fine.iter().map(|p| { let (q, _) = self.seen(d, p.x, p.y, s.behind && p.y < 0.50); e.of(q.x - MID.x, q.z - MID.z).1 }).collect();
            // Below the widest line hair hangs straight down from where it leaves the head.
            if !s.behind {
                if let Some(k) = fine.iter().position(|p| p.y < 0.50).filter(|k| *k > 0) {
                    let from = depth[k - 1];
                    depth[k..].iter_mut().for_each(|w| *w = mix(from, *w, 0.20));
                    // What the picture shows over the clothes lies in front of the shoulder.
                    if fine[n - 1].y < -0.26 {
                        depth.iter_mut().zip(&fine).for_each(|(w, p)| *w = w.max(mix(*w, 0.20, ramp(0.42, 0.02, p.y))));
                    }
                }
            }
            for _ in 0..3 {
                let old = depth.clone();
                for k in 1..n - 1 {
                    depth[k] = 0.25 * old[k - 1] + 0.5 * old[k] + 0.25 * old[k + 1];
                }
            }
            let path: Vec<Vec3> = fine
                .iter()
                .zip(&depth)
                .enumerate()
                .map(|(k, (p, w))| {
                    let t = k as f64 / (n - 1) as f64;
                    let (_, square) = self.seen(d, p.x, p.y, s.behind && p.y < 0.50);
                    // Towards the viewer only, so it stays where it was drawn.
                    let w = w + (s.lift * smooth(t * 3.0) - 0.014 * (1.0 - smooth(t * 5.0))) * mix(0.35, 1.0, square);
                    let (x, z) = e.back(p.x - e.middle(), w);
                    v(MID.x + x, p.y, MID.z + z)
                })
                .collect();
            // Waves and ringlets are asked for: a picture shows them too coarsely to follow.
            let run: Vec<f64> = path.windows(2).scan(0.0, |far, w| { *far += (w[1] - w[0]).len(); Some(*far) }).collect();
            let path: Vec<Vec3> = path
                .iter()
                .enumerate()
                .map(|(k, p)| {
                    let far = if k == 0 { 0.0 } else { run[k - 1] };
                    let out = v(p.x - MID.x, 0.0, p.z - MID.z).normalized();
                    let side = v(out.z, 0.0, -out.x);
                    let loose = ramp(0.12, 0.60, far);
                    let w = self.wave * 0.024 * loose * (far * 11.0 + 0.9 * self.rnd(id)).sin();
                    let (turn, coil) = (far * 30.0 + 6.3 * self.rnd(id + 1), self.curls * 0.026 * loose);
                    *p + side * (w + coil * turn.sin()) + out * (0.6 * w + coil * (turn.cos() + 0.6))
                })
                .collect();
            let at = path[n * 2 / 3] - MID;
            let far = at.x.atan2(at.z).to_degrees().abs();
            let tip = path[n - 1];
            let zone = if tip.y > MID.y + 0.12 { Zone::Spike } else if far < 50.0 { Zone::Fringe } else if far < 88.0 { Zone::Side } else { Zone::Back };
            let (from, to) = (self.below_crown(fine[0].y), self.below_crown(tip.y));
            let wide: Vec<f64> = if line.iter().any(|p| p.z > 0.0) { fine.iter().map(|p| p.z.max(0.0012)).collect() } else { Vec::new() };
            let width = if wide.is_empty() { s.width } else { wide.iter().copied().fold(0.0, f64::max) };
            // The ring of light and the roots lie at a height, however the lock gets there.
            let to = to.max(from + 0.25);
            let mut far = 0.0f64;
            let steps: Vec<f64> = fine.iter().map(|p| { far = far.max((self.below_crown(p.y) - from) / (to - from)).min(1.0); far }).collect();
            let l = Lock { path, steps, d: [from, to], width, thick: 0.34, root: 0.55, taper: 0.42, end: 0.0, id, layer: s.layer, zone, with: None, wide, made: None };
            let mut all = vec![l];
            let l = &all[0];
            if s.layer > 0 && l.width > 0.055 {
                // Slimmer ones lie on a broad one, inside its outline, and stop short of its tip.
                let across: Vec<Vec3> = (0..n).map(|k| { let along = l.path[(k + 1).min(n - 1)] - l.path[k.saturating_sub(1)]; (l.path[k] - v(MID.x, l.path[k].y.min(MID.y + 0.1), MID.z)).cross(along).normalized() }).collect();
                let broad = |k: usize| l.wide.get(k).copied().unwrap_or(l.width);
                let some: Vec<Lock> = [(if self.rnd(id) > 0.0 { 0.42 } else { -0.42 }, 0.46, 0.92)]
                    .into_iter()
                    .enumerate()
                    .map(|(j, (side, share, long))| {
                        let r = self.rnd(id * 5 + j as i64);
                        let side = side + 0.12 * r;
                        let m = ((n as f64 * (long + 0.05 * r)) as usize).clamp(6, n);
                        let t = |k: usize| k as f64 / (m - 1) as f64;
                        Lock {
                            path: (0..m).map(|k| l.path[k] + across[k] * (side * broad(k)) + (l.path[k] - MID).normalized() * (0.30 * broad(k) * smooth(t(k) * 3.0))).collect(),
                            wide: (0..m).map(|k| (broad(k) * share * (1.0 - ramp(0.45, 1.0, t(k)).raised(1.4))).max(0.0012)).collect(),
                            steps: l.steps[..m].to_vec(),
                            width: l.width * share,
                            id: id * 10 + j as i64,
                            layer: 2,
                            with: Some(id),
                            ..l.clone()
                        }
                    })
                    .collect();
                all.extend(some);
            }
            if s.mirror {
                let twin: Vec<Lock> = all.iter().map(|l| Lock { path: l.path.iter().map(|p| v(-p.x, p.y, p.z)).collect(), id: if l.with.is_some() { l.id + 5 } else { id + 1 }, with: l.with.map(|_| id + 1), ..l.clone() }).collect();
                all.extend(twin);
            }
            out.extend(all);
        }
        out
    }

    /// Whether the picture cannot show a lock, so that it has to be made up.
    pub(super) fn unseen(&self, d: &Drawn, l: &Lock) -> bool {
        let e = d.view();
        let p = l.path[l.path.len() * 2 / 3] - MID;
        let (u, w) = e.of(p.x, p.z);
        w < match l.zone { Zone::Spike => -0.75, _ => mix(-0.04, 0.24, ramp(0.75, 1.0, self.back)) } * u.far(w)
    }

    /// Whether the locks of the picture lie over the ears on both sides, or the ears would stick out
    /// of them.
    pub(super) fn hides_the_ears(&self) -> bool {
        let locks = self.strands();
        [1.0, -1.0].iter().all(|s| {
            locks.iter().filter(|l| l.path[l.path.len() - 1].y < 0.25).any(|l| l.path.iter().any(|p| p.x * s > 0.27 && (0.27..0.44).contains(&p.y) && (p.z - MID.z).abs() < 0.17))
        })
    }

    /// Tied bundles of the picture, each on a chain of its own.
    pub(super) fn bundles(&self, parts: &mut HairParts, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) {
        let plain = Drawn::default();
        let e = self.drawn.as_ref().unwrap_or(&plain).view();
        for (i, s) in self.strands.iter().enumerate() {
            let Some(z) = s.tail else { continue };
            // In a plane from side to side of the head: at any turn it hangs beside it.
            let line: Vec<Vec3> = s.points.iter().map(|p| v((p[0] - (z - CHIN_Z) * e.s) / e.c.max(0.35), p[1], z)).collect();
            let fine: Vec<Vec3> = (0..=80).map(|k| spline3(&line, f64::from(k) / 80.0 * (line.len() - 1) as f64)).collect();
            let half = if s.points.iter().any(|p| p[2] > 0.0) { s.points.iter().map(|p| p[2]).fold(0.0, f64::max) } else { s.width };
            // The tie sits close to the head, whatever room the picture leaves there, and the tail
            // comes along.
            let near = {
                let way = line[0] - MID;
                let (a, deep) = self.on_shell(line[0]);
                let far = way.len() - (self.shell(a, deep.min(0.98), 0.0) - MID).len() - 0.085;
                way.normalized() * far.max(0.0)
            };
            let fine: Vec<Vec3> = fine.iter().map(|p| *p - near).collect();
            // Its roots come out of the head to the tie.
            let tie = line[0] - near;
            let way = tie - MID;
            let (a, deep) = self.on_shell(tie);
            let head = self.shell(a, deep.min(0.98), 0.0) - MID;
            let root = MID + way.normalized() * (head.len() - 0.035).min(way.len() - 0.02);
            let fine: Vec<Vec3> = even(&[root, tie], 6).into_iter().chain(fine.into_iter().skip(1)).collect();
            for side in if s.mirror { &[1.0, -1.0][..] } else { &[1.0] } {
                let seven: Vec<Vec3> = even(&fine, 7).iter().map(|p| v(p.x * side, p.y, p.z)).collect();
                let long: f64 = fine.windows(2).map(|w| (w[1] - w[0]).len()).sum();
                let joints: Vec<Vec3> = (0..=50).map(|k| clear(spline3(&seven, f64::from(k) / 50.0 * 6.0), z > MID.z + 0.08, false)).collect();
                parts.chains.push(Chain { zone: Zone::Tail, joints: even(&joints, (4.0 + 1.5 * long).round().clamp(4.0, 9.0) as usize), thick: half });
                let tie = v(tie.x * side, tie.y, tie.z);
                let out = (tie - seven[0]).normalized();
                let width = half / 0.120;
                self.bundle(parts, &seven, parts.chains.len() - 1, 2000 + 40 * i as i64 + i64::from(*side < 0.0) * 20, out, long, width, 1.0, clear);
                parts.tie(&super::torus(tie, out, 0.030 + 0.016 * width, 0.017), None);
            }
        }
    }

    /// Top of the volume.
    pub(super) fn crown(&self) -> f64 {
        self.drawn.as_ref().and_then(Drawn::top).unwrap_or(MID.y + RADII[1] + 0.032 + 0.045 * self.volume + 0.055 * self.spiky + 0.010)
    }
}

/// Used by the tests: where a place of the head shows in the picture.
pub fn shown(turn: f64, p: Vec3) -> [f64; 2] {
    let (s, c) = rad(turn).sin_cos();
    let e = View { s, c };
    [e.of(p.x - MID.x, p.z - MID.z).0 + e.middle(), p.y]
}

