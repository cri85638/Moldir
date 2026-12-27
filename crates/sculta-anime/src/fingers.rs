//! Fingers that bend like fingers: rings of points at every joint, where a finished low body only has
//! long smooth tubes, and what an inker draws on a hand: knuckles, folds and the lines of the palm.

use crate::mesh::Far;
use crate::body::Figure;
use crate::mesh::{mix, ramp, Mesh};
use crate::model::Bone;
use crate::paint::{edge, mix3, stroke, tint, Rgb};
use sculta_core::math::Vec3;
use std::collections::HashMap;

pub const NAMES: [&str; 5] = ["Index", "Middle", "Ring", "Little", "Thumb"];
/// Rings before, on and behind a joint, in metres on a hand of the usual size.
const RINGS: [f64; 3] = [-0.0042, 0.0, 0.0042];

/// A joint: its place, the way the finger runs through it, and the bones on both sides.
struct Joint {
    finger: usize,
    at: Vec3,
    way: Vec3,
    bones: [u8; 2],
}

fn joints(fig: &Figure, bones: &[Bone]) -> Vec<Joint> {
    let id = |n: String| bones.iter().position(|b| b.name == n).expect("finger bone") as u8;
    let mut out = Vec::new();
    for (f, name) in NAMES.iter().enumerate() {
        let k = [0, 1, 2].map(|j| fig.knuckle(f, j));
        let part = if f == 4 { ["Metacarpal", "Proximal", "Distal"] } else { ["Proximal", "Intermediate", "Distal"] };
        for j in 1..3 {
            let before = (k[j] - k[j - 1]).normalized();
            let after = if j == 1 { (k[2] - k[1]).normalized() } else { before };
            out.push(Joint { finger: f, at: k[j], way: (before + after).normalized(), bones: [j - 1, j].map(|i| id(format!("left{name}{}", part[i]))) });
        }
    }
    out
}

/// Cuts rings into the fingers of the left hand and lets them bend there.
pub fn articulate(m: &mut Mesh, fig: &Figure, bones: &[Bone]) {
    let size = fig.girth / 1.43 * fig.shape.hands;
    let of: Vec<Option<usize>> = bones.iter().map(|b| b.name.strip_prefix("left").and_then(|n| NAMES.iter().position(|f| n.starts_with(f)))).collect();
    let finger = |m: &Mesh, i: u32| (0..5).find(|f| m.skin[i as usize].iter().filter(|e| of[e.0 as usize] == Some(*f)).map(|e| e.1).sum::<f32>() > 0.55);
    let mut own: Vec<Option<usize>> = (0..m.pos.len() as u32).map(|i| finger(m, i)).collect();
    let all = joints(fig, bones);
    for j in &all {
        for ring in RINGS {
            let off = |p: Vec3| (p - j.at).dot(j.way) - ring * size;
            let mut cut: HashMap<(u32, u32), u32> = HashMap::new();
            let quads = std::mem::take(&mut m.quads);
            for q in quads {
                let n = if q[2] == q[3] { 3 } else { 4 };
                // The outline with the new points on its edges.
                let mut line: Vec<(u32, bool)> = Vec::with_capacity(6);
                for i in 0..n {
                    let (a, b) = (q[i], q[(i + 1) % n]);
                    line.push((a, false));
                    if own[a as usize] != Some(j.finger) || own[b as usize] != Some(j.finger) {
                        continue;
                    }
                    let (da, db) = (off(m.pos[a as usize]), off(m.pos[b as usize]));
                    if da * db >= 0.0 || da.abs().min(db.abs()) < 0.0009 * size {
                        continue;
                    }
                    let key = (a.min(b), a.max(b));
                    let new = *cut.entry(key).or_insert_with(|| {
                        // Always from the same end, so that both sides of a seam get the same point.
                        let (a, b, t) = if da < 0.0 { (a as usize, b as usize, da / (da - db)) } else { (b as usize, a as usize, db / (db - da)) };
                        let uv = [0, 1].map(|k| mix(f64::from(m.uv[a][k]), f64::from(m.uv[b][k]), t) as f32);
                        let mut w: Vec<(u8, f64)> = Vec::new();
                        for (b, k) in m.skin[a].iter().map(|e| (e.0, f64::from(e.1) * (1.0 - t))).chain(m.skin[b].iter().map(|e| (e.0, f64::from(e.1) * t))) {
                            match w.iter_mut().find(|e| e.0 == b) {
                                Some(e) => e.1 += k,
                                None => w.push((b, k)),
                            }
                        }
                        let p = m.pos[a].lerp(m.pos[b], t);
                        m.skin.push(crate::body::pack(w));
                        own.push(Some(j.finger));
                        m.vert(p, uv)
                    });
                    line.push((new, true));
                }
                let new: Vec<usize> = (0..line.len()).filter(|i| line[*i].1).collect();
                let ids: Vec<u32> = line.iter().map(|l| l.0).collect();
                match new[..] {
                    [] => m.quads.push(q),
                    [a, b] => {
                        let first: Vec<u32> = ids[a..=b].to_vec();
                        let second: Vec<u32> = ids[b..].iter().chain(&ids[..=a]).copied().collect();
                        fan(m, &first, 0);
                        fan(m, &second, 0);
                    }
                    [a, ..] => fan(m, &ids, a),
                }
            }
        }
    }
    // Round every joint the two bones share the skin evenly, and it is a little thicker above and
    // folded below.
    for i in 0..m.pos.len() {
        let Some(f) = own[i] else { continue };
        for j in all.iter().filter(|j| j.finger == f) {
            let d = (m.pos[i] - j.at).dot(j.way) / size;
            if d.abs() > 0.0062 || !m.skin[i].iter().all(|e| e.1 <= 0.0 || j.bones.contains(&e.0)) {
                continue;
            }
            let child = ramp(-0.0062, 0.0062, d);
            m.skin[i] = crate::body::pack(vec![(j.bones[0], 1.0 - child), (j.bones[1], child)]);
            let side = m.pos[i] - j.at - j.way * (d * size);
            let up = side.normalized();
            let round = ramp(0.0050, 0.0, d.abs());
            m.pos[i] += up * (size * 0.00045 * round * if up.y > -0.35 { 1.0 } else { -0.9 });
        }
    }
}

/// A polygon as quads and triangles, all from its point `k`.
fn fan(m: &mut Mesh, p: &[u32], k: usize) {
    let n = p.len();
    let at = |i: usize| p[(k + i) % n];
    let mut i = 1;
    while i + 1 < n {
        if i + 2 < n {
            m.quad(at(0), at(i), at(i + 1), at(i + 2));
            i += 2;
        } else {
            m.tri(at(0), at(i), at(i + 1));
            i += 1;
        }
    }
}

/// What is drawn on hands, in metres on the finished body.
pub struct Hand {
    knuckles: [[Vec3; 3]; 5],
    size: f64,
    reach: f64,
    sole: f64,
    shift: Vec3,
}

impl Hand {
    pub fn new(plain: &Figure, reach: f64, sole: f64) -> Self {
        Self { knuckles: [0, 1, 2, 3, 4].map(|f| [0, 1, 2].map(|j| plain.knuckle(f, j))), size: plain.girth / 1.43 * plain.shape.hands, reach, sole, shift: plain.hand_shift() }
    }

    /// The colour `c` of a place on the finished body (in its lengths), seen from above or below.
    pub fn on(&self, c: Rgb, skin: Rgb, at: Vec3, above: bool) -> Rgb {
        let p = Vec3::new(at.x * self.reach, at.y * self.reach + self.sole, at.z * self.reach) + self.shift;
        let s = self.size;
        let root = self.knuckles[4][0];
        if p.x < root.x - 0.012 * s {
            return c;
        }
        let (ink, warm) = (tint(skin, [0.80, 0.55, 0.51]), tint(skin, [0.985, 0.80, 0.77]));
        let mut c = c;
        // The finger it lies on, how far along and how far beside its line.
        let near = (0..5)
            .map(|f| {
                let k = &self.knuckles[f];
                let way = (k[2] - k[1]).normalized();
                let q = p - k[1];
                let along = q.dot(way);
                let side = way.cross(Vec3::Y).normalized();
                (f, along / s, q.dot(side) / s)
            })
            .min_by(|a, b| {
                // A place beyond the ends of a finger belongs to it less.
                let far = |q: &(usize, f64, f64)| {
                    let k = &self.knuckles[q.0];
                    let (low, high) = (-(k[1] - k[0]).len() / s - 0.012, (k[2] - k[1]).len() / s + 0.030);
                    q.2.abs() + 3.0 * (low - q.1).max(q.1 - high).max(0.0)
                };
                far(a).total_cmp(&far(b))
            })
            .expect("fingers");
        let (f, along, beside) = near;
        let k = &self.knuckles[f];
        let first = -(k[1] - k[0]).len() / s;
        let last = (k[2] - k[1]).len() / s;
        let half = if f == 3 { 0.0052 } else { 0.0064 };
        let line = |x: f64, bow: f64, wide: f64, long: f64| edge(stroke([along, beside], &[[x + bow, -long, 0.0], [x, 0.0, wide], [x + bow, long, 0.0]]), 0.0009);
        if beside.abs() < half * 2.2 && along > first - 0.014 {
            if above {
                // Folds over the joints, warm skin on the knuckles.
                let glow = |x: f64, r: f64| ramp(r, 0.0, ((along - x) / 1.2).far(beside));
                c = mix3(c, warm, 0.75 * (if f < 4 { glow(first, 0.0105) } else { 0.0 }).max(glow(0.0, 0.0085)).max(glow(last, 0.0065)));
                let folds = line(-0.0016, 0.0009, 0.00030, 0.0036).max(line(0.0014, -0.0009, 0.00030, 0.0034)).max(0.8 * line(last, 0.0004, 0.00025, 0.0030));
                c = mix3(c, ink, 0.62 * folds);
            } else {
                // Two folds under the middle joint, one under the last, and pads between them.
                let folds = line(-0.0008, 0.0004, 0.00036, 0.0050).max(0.7 * line(0.0012, 0.0004, 0.00026, 0.0042)).max(line(last, 0.0004, 0.00034, 0.0046));
                c = mix3(c, ink, 0.70 * folds);
                let tip = ramp(last + 0.006, last + 0.013, along);
                c = mix3(c, warm, 0.8 * tip);
                if f < 4 {
                    c = mix3(c, ink, 0.70 * line(first + 0.0130, 0.0, 0.00036, 0.0052));
                }
            }
        }
        if !above {
            // The three lines of the palm: heart, head and life.
            let q = [(p.x - root.x) / s, (p.z - self.knuckles[1][0].z) / s];
            let mark = |pts: &[[f64; 3]]| edge(stroke(q, pts), 0.0010);
            let lines = mark(&[[0.0470, 0.0050, 0.0], [0.0440, -0.0040, 0.0005], [0.0400, -0.0160, 0.0005], [0.0370, -0.0270, 0.0001]])
                .max(mark(&[[0.0390, 0.0130, 0.0001], [0.0340, 0.0020, 0.0005], [0.0260, -0.0120, 0.0004], [0.0200, -0.0210, 0.0]]))
                .max(mark(&[[0.0400, 0.0140, 0.0001], [0.0300, 0.0080, 0.0005], [0.0180, 0.0010, 0.0006], [0.0060, -0.0010, 0.0001]]));
            c = mix3(c, ink, 0.55 * lines);
        }
        c
    }
}
