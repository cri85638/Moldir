//! Bone and muscle under the skin: the plain surface of the body gets a finer net where something
//! shows, and every point on it moves in or out by what lies under it.

use crate::body::Figure;
use crate::mesh::{mix, ramp, spline, v, Mesh};
use sculta_core::math::Vec3;
use std::collections::{HashMap, HashSet};

type Key = [i64; 3];

fn key(p: Vec3) -> Key {
    [p.x, p.y, p.z].map(|c| (c * 2e5).round() as i64)
}

fn edge(a: Vec3, b: Vec3) -> (Key, Key) {
    let (a, b) = (key(a), key(b));
    if a < b { (a, b) } else { (b, a) }
}

impl Mesh {
    /// Every quad that `inside` picks becomes four, on a surface as round as its normals say. The
    /// quads around them are cut so that no gap opens.
    pub fn refine(&mut self, inside: impl Fn(&Self, &[u32; 4]) -> bool) {
        self.smooth_normals();
        // Only one half of the body is there: on the middle line the normal has no side.
        for (n, p) in self.nrm.iter_mut().zip(&self.pos) {
            if p.x == 0.0 {
                *n = v(0.0, n.y, n.z).normalized();
            }
        }
        let quads = std::mem::take(&mut self.quads);
        let pick: Vec<bool> = quads.iter().map(|q| q[2] != q[3] && inside(self, q)).collect();
        let sides = |q: [u32; 4]| { let n = if q[2] == q[3] { 3 } else { 4 }; (0..n).map(move |i| (q[i], q[(i + 1) % n])) };
        let mut split: HashSet<(Key, Key)> = HashSet::new();
        for (q, _) in quads.iter().zip(&pick).filter(|(_, p)| **p) {
            split.extend(sides(*q).map(|(a, b)| edge(self.pos[a as usize], self.pos[b as usize])));
        }
        let mut mids: HashMap<(u32, u32), u32> = HashMap::new();
        for (q, pick) in quads.iter().zip(pick) {
            let cut: Vec<Option<u32>> = sides(*q)
                .map(|(a, b)| split.contains(&edge(self.pos[a as usize], self.pos[b as usize])).then(|| *mids.entry((a.min(b), a.max(b))).or_insert_with(|| self.between(a.min(b), a.max(b)))))
                .collect();
            if cut.iter().all(Option::is_none) {
                self.quads.push(*q);
                continue;
            }
            let n = cut.len();
            let all: Vec<u32> = q[..n].to_vec();
            let c = self.middle(&all);
            if pick {
                let e: Vec<u32> = cut.into_iter().flatten().collect();
                // The middle of a round patch from the middles of its sides and its corners.
                let sum = |k: &[u32]| k.iter().fold(Vec3::ZERO, |s, i| s + self.pos[*i as usize]);
                self.pos[c as usize] = sum(&e) / 2.0 - sum(&all) / 4.0;
                for i in 0..4 {
                    self.quad(q[i], e[i], c, e[(i + 3) % 4]);
                }
            } else {
                let ring: Vec<u32> = (0..n).flat_map(|i| std::iter::once(q[i]).chain(cut[i])).collect();
                for i in 0..ring.len() {
                    self.tri(ring[i], ring[(i + 1) % ring.len()], c);
                }
            }
        }
        self.nrm.clear();
    }

    /// A new vertex half way between two, lifted on the curve their normals describe.
    fn between(&mut self, a: u32, b: u32) -> u32 {
        let (i, j) = (a as usize, b as usize);
        let (p, q, m, n) = (self.pos[i], self.pos[j], self.nrm[i], self.nrm[j]);
        let c = self.middle(&[a, b]);
        let d = q - p;
        let mut at = (p + q) / 2.0 + (n * d.dot(n) - m * d.dot(m)) / 8.0;
        if p.x == 0.0 && q.x == 0.0 {
            at.x = 0.0;
        }
        self.pos[c as usize] = at;
        c
    }

    /// A new vertex in the middle of others, with the mean of all they carry.
    fn middle(&mut self, of: &[u32]) -> u32 {
        let k = of.len() as f32;
        let uv = of.iter().fold([0.0; 2], |s, i| { let u = self.uv[*i as usize]; [s[0] + u[0] / k, s[1] + u[1] / k] });
        let at = of.iter().fold(Vec3::ZERO, |s, i| s + self.pos[*i as usize]) / f64::from(k);
        let c = self.vert(at, uv);
        self.nrm.push(of.iter().fold(Vec3::ZERO, |s, i| s + self.nrm[*i as usize]).normalized());
        if !self.skin.is_empty() {
            let mut w: Vec<(u8, f64)> = Vec::new();
            for e in of.iter().flat_map(|i| self.skin[*i as usize]).filter(|e| e.1 > 0.0) {
                match w.iter_mut().find(|x| x.0 == e.0) { Some(x) => x.1 += f64::from(e.1), None => w.push((e.0, f64::from(e.1))) }
            }
            self.skin.push(crate::body::pack(w));
        }
        c
    }
}

/// A furrow or a ridge along a line on the front or the back of the body: sideways and up in shares
/// of the girth, half its width, and how far it stands out.
struct Stroke {
    pts: Vec<[f64; 4]>,
    low: [f64; 2],
    high: [f64; 2],
}

impl Stroke {
    fn at(&self, q: [f64; 2]) -> f64 {
        if q[0] < self.low[0] || q[0] > self.high[0] || q[1] < self.low[1] || q[1] > self.high[1] {
            return 0.0;
        }
        let mut best = (f64::MAX, 0.0);
        for w in self.pts.windows(2) {
            let ([ax, ay, ar, ah], [bx, by, br, bh]) = (w[0], w[1]);
            let (dx, dy) = (bx - ax, by - ay);
            let t = (((q[0] - ax) * dx + (q[1] - ay) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
            let far = (q[0] - ax - t * dx).hypot(q[1] - ay - t * dy) / mix(ar, br, t).max(1e-6);
            if far < best.0 {
                best = (far, mix(ah, bh, t));
            }
        }
        best.1 * (1.0 - best.0 * best.0).max(0.0).powi(2)
    }
}

/// What lies under the skin of the torso of one figure.
pub struct Torso<'a> {
    fig: &'a Figure,
    front: Vec<Stroke>,
    back: Vec<Stroke>,
}

impl<'a> Torso<'a> {
    pub fn new(fig: &'a Figure) -> Self {
        let g = fig.girth;
        let s = &fig.shape;
        let male = fig.male;
        let strong = (s.muscle * male / 1.2).clamp(0.0, 1.0);
        // `[sideways, position on the body, half width, how far it stands out in thousandths]`.
        let stroke = |k: f64, pts: &[[f64; 4]]| {
            let rows: Vec<[f64; 4]> = pts.iter().map(|[x, y, r, h]| [*x, fig.y(*y) / g, *r, h * k * 0.001]).collect();
            let n = 6 * (rows.len() - 1);
            let pts: Vec<[f64; 4]> = (0..=n).map(|i| spline(&rows, i as f64 / 6.0)).collect();
            let end = |k: usize, up: f64| pts.iter().map(|p| up * p[k] + p[2]).fold(f64::MIN, f64::max) * up;
            Stroke { low: [end(0, -1.0), end(1, -1.0)], high: [end(0, 1.0), end(1, 1.0)], pts }
        };
        let wide = mix(1.0, 1.22, male) * s.shoulders;
        let w = |x: f64| x * wide;
        let bone = mix(1.0, 1.15, male);
        let lean = mix(0.50, 1.25, strong);
        let front = vec![
            // Collar bone: a rounded end beside the pit of the neck, a slim shaft that swings back
            // towards the shoulder, a hollow above it and a shallower one below its outer half.
            stroke(bone, &[[w(0.0100), 0.9365, 0.0085, 2.6], [w(0.0220), 0.9400, 0.0074, 2.6], [w(0.0400), 0.9455, 0.0072, 2.3], [w(0.0580), 0.9460, 0.0076, 1.6], [w(0.0740), 0.9430, 0.0090, 0.4]]),
            stroke(bone, &[[w(0.0220), 0.9560, 0.0100, -1.4], [w(0.0380), 0.9590, 0.0125, -2.4], [w(0.0540), 0.9580, 0.0110, -1.0]]),
            stroke(bone, &[[w(0.0400), 0.9270, 0.0150, -0.4], [w(0.0580), 0.9250, 0.0170, -1.5], [w(0.0700), 0.9180, 0.0150, -0.4]]),
            stroke(bone, &[[0.0, 0.9480, 0.0085, -2.8], [0.0, 0.9400, 0.0080, -2.4]]),
            // Breast bone and the line down to the navel.
            stroke(lean, &[[0.0, 0.8900, 0.0120, -0.1], [0.0, 0.8500, 0.0120, -0.9], [0.0, 0.8150, 0.0130, -1.6], [0.0, 0.7950, 0.0140, -1.7], [0.0, 0.7600, 0.0095, -1.5], [0.0, 0.7250, 0.0090, -1.2]]),
            stroke(1.0, &[[0.0, 0.7190, 0.0065, -2.2], [0.0, 0.7130, 0.0060, -3.0]]),
            // The edge of the ribs, from under the breast bone out and down, and the soft hollow
            // below it.
            stroke(lean, &[[0.0140, 0.7990, 0.0180, 0.3], [0.0340, 0.7890, 0.0210, 1.7], [0.0550, 0.7720, 0.0210, 1.6], [0.0700, 0.7560, 0.0170, 0.3]]),
            stroke(lean, &[[0.0130, 0.7780, 0.0150, -0.3], [0.0360, 0.7620, 0.0180, -1.2], [0.0560, 0.7440, 0.0170, -0.4]]),
            // The outer edge of the straight muscle of the belly, and the belly itself.
            stroke(lean, &[[0.0400, 0.7750, 0.0170, -0.3], [0.0410, 0.7400, 0.0190, -2.0], [0.0390, 0.7050, 0.0190, -2.0], [0.0330, 0.6650, 0.0180, -0.3]]),
            stroke(mix(1.0, 0.6, male), &[[0.0, 0.6950, 0.0300, 0.6], [0.0, 0.6680, 0.0330, 1.9], [0.0, 0.6400, 0.0300, 0.6]]),
            // Three furrows across it on a trained man.
            stroke(strong, &[[0.0020, 0.7860, 0.0075, -0.9], [0.0180, 0.7830, 0.0080, -1.3], [0.0320, 0.7850, 0.0060, -0.2]]),
            stroke(strong, &[[0.0020, 0.7540, 0.0075, -0.9], [0.0180, 0.7510, 0.0080, -1.3], [0.0330, 0.7530, 0.0060, -0.2]]),
            stroke(strong, &[[0.0040, 0.7220, 0.0075, -0.6], [0.0180, 0.7200, 0.0080, -1.0], [0.0320, 0.7220, 0.0060, -0.2]]),
        ];
        let (blade, cord) = (mix(0.75, 1.15, strong), mix(0.85, 1.20, strong));
        let back = vec![
            // Spine between the long muscles, deepest in the small of the back.
            stroke(cord, &[[0.0, 0.9300, 0.0130, -0.3], [0.0, 0.8900, 0.0150, -1.2], [0.0, 0.8300, 0.0145, -1.8], [0.0, 0.7600, 0.0135, -2.7], [0.0, 0.7100, 0.0135, -2.3], [0.0, 0.6700, 0.0130, -0.6]]),
            stroke(cord, &[[0.0240, 0.8500, 0.0190, 0.2], [0.0225, 0.7900, 0.0190, 1.3], [0.0230, 0.7300, 0.0190, 1.4], [0.0250, 0.6850, 0.0190, 0.2]]),
            // Shoulder blade: a flat plate under the skin, a little firmer along its inner edge and
            // at its lower corner, with a soft hollow around it.
            stroke(blade, &[[w(0.0480), 0.9180, 0.0260, 0.6], [w(0.0450), 0.8900, 0.0290, 2.2], [w(0.0420), 0.8620, 0.0250, 2.0]]),
            stroke(blade, &[[w(0.0310), 0.9150, 0.0140, 0.2], [w(0.0300), 0.8850, 0.0150, 0.9], [w(0.0340), 0.8560, 0.0150, 1.1], [w(0.0420), 0.8440, 0.0150, 0.5]]),
            stroke(blade, &[[w(0.0150), 0.9150, 0.0130, -0.2], [w(0.0160), 0.8800, 0.0140, -0.7], [w(0.0200), 0.8480, 0.0140, -0.4]]),
            stroke(blade, &[[w(0.0300), 0.8250, 0.0170, -0.4], [w(0.0480), 0.8280, 0.0190, -1.0], [w(0.0660), 0.8420, 0.0190, -0.6]]),
            // The ridge of the blade out to the point of the shoulder.
            stroke(blade, &[[w(0.0330), 0.9200, 0.0150, 0.2], [w(0.0540), 0.9310, 0.0150, 1.2], [w(0.0740), 0.9400, 0.0150, 0.4]]),
        ];
        Self { fig, front, back }
    }

    /// Whether this figure has its own chest: a grown woman or a man. Others keep the soft one of
    /// their outline.
    pub fn own_chest(fig: &Figure) -> bool {
        fig.male > 0.5 || Figure::fullest(&fig.shape) > 1.0
    }

    /// How far the chest stands out at a place on the front.
    fn chest(&self, x: f64, y: f64) -> f64 {
        let f = self.fig;
        let s = f.front();
        if !Self::own_chest(f) || s.out <= 0.0 {
            return 0.0;
        }
        let soft = {
            let (dx, dy) = (x - s.x, y - s.y);
            let r = dx.hypot(dy).max(1e-9);
            // Its reach goes over smoothly from one side to the next.
            let (out, up) = (ramp(-1.0, 1.0, dx / r), ramp(-1.0, 1.0, dy / r));
            let reach = (dx / r / mix(0.98 * s.x, 1.18 * s.wide, out)).hypot(dy / r / mix(1.15 * s.down, 1.60 * s.up, up));
            // Firm below, where it turns back to the ribs, and running out slowly above.
            (1.0 - (r * reach).powi(2)).max(0.0).powf(mix(0.90, 2.0, up))
        };
        let plate = {
            let q = x / f.g(1.0) / f.shape.chest.max(0.5);
            // The lower edge hangs lowest under the middle of the plate and climbs to the armpit;
            // higher up it runs on into the arm.
            let edge = f.y(spline(&[[0.8290], [0.8180], [0.8150], [0.8190], [0.8330], [0.8600]], (q / 0.0200).clamp(0.0, 5.0))[0]);
            let up = (y - edge) / f.g(1.0);
            ramp(-0.0040, 0.0190, up) * (1.0 - 0.55 * ramp(0.018, 0.060, up)) * (1.0 - ramp(0.050, 0.098, up)) * ramp(-0.0020, 0.0150, q) * (1.0 - ramp(0.0780, 0.1020, q) * (1.0 - ramp(0.012, 0.050, up)))
        };
        s.out * mix(soft, 1.35 * plate, f.male)
    }

    /// Moves the points of the left half of the torso; it runs out over the shoulder.
    pub fn carve(&self, m: &mut Mesh) {
        let g = self.fig.girth;
        let (joint, low) = (self.fig.shoulder().x, self.fig.y(0.560));
        let on = |p: Vec3| if p.y < low { 0.0 } else { 1.0 - ramp(joint - 0.006 * g, joint + 0.040 * g, p.x) };
        let mut run = |f: &dyn Fn(Vec3, Vec3) -> Vec3| {
            m.smooth_normals();
            for i in 0..m.pos.len() {
                let (p, mut n) = (m.pos[i], m.nrm[i]);
                let k = on(p);
                if k <= 0.0 {
                    continue;
                }
                if p.x == 0.0 {
                    n = v(0.0, n.y, n.z).normalized();
                }
                m.pos[i] = p + f(p, n) * k;
            }
        };
        run(&|p, n| v(0.35 * n.x.max(0.0), 0.0, 1.0) * (self.chest(p.x, p.y) * ramp(0.05, 0.50, n.z)));
        run(&|p, n| {
            let q = [p.x / g, p.y / g];
            let sum = |s: &[Stroke]| s.iter().map(|s| s.at(q)).sum::<f64>();
            let (a, b) = (ramp(0.02, 0.40, n.z), ramp(0.02, 0.40, -n.z));
            n * (g * if a > 0.0 { a * sum(&self.front) } else if b > 0.0 { b * sum(&self.back) } else { 0.0 })
        });
        m.nrm.clear();
    }
}
