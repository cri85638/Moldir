//! Plaits and what goes with them: braids laid over the head or hanging from it, coils over the
//! ears, nets, knots, bands of metal and strings of pearls.

use crate::mesh::Far;
use super::{along, beside, even, even_table, hash, mix, rad, ramp, shine_v, spline3, torus, v, Bangs, Chain, Hair, HairParts, Head, Lock, Mesh, Skin, Swing, Tails, Vec3, Zone, DROP, MID, PI, RADII};
use crate::cloth::cord;

/// A braid worn on top of any hairstyle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plait {
    /// All the way round the head.
    Crown,
    /// Over the top from ear to ear.
    Band,
    /// A slim one from each temple, meeting at the back.
    Thin,
    /// Three tight ones on each side of the head.
    Rows,
}

/// Across and outwards for one strand of a braid.
const STRAND: [[f64; 2]; 8] = [[1.0, 0.0], [0.72, 0.66], [0.26, 0.98], [-0.26, 0.98], [-0.72, 0.66], [-1.0, 0.0], [-0.45, -0.7], [0.45, -0.7]];

/// The same for a slim one.
const SLIM: [[f64; 2]; 6] = [[1.0, 0.0], [0.5, 0.92], [-0.5, 0.92], [-1.0, 0.0], [-0.45, -0.7], [0.45, -0.7]];

/// How a braid is made.
pub(super) struct Plaited<'a> {
    pub chain: Option<usize>,
    /// Factor of its thickness, and of that at its end.
    pub size: f64,
    pub thin: f64,
    /// Length of the loose hair past the tie; 0 for none and no tie.
    pub tuft: f64,
    /// Its ends meet.
    pub closed: bool,
    /// Where ribbon draws it in, as shares of its length.
    pub drawn: &'a [f64],
    /// Distance from the crown at both ends, for the picture.
    pub d: [f64; 2],
    pub id: i64,
    /// The way out of the head at a point.
    pub out: &'a dyn Fn(Vec3) -> Vec3,
}

/// Away from the middle of the head, level.
pub(super) fn level_out(p: Vec3) -> Vec3 {
    p - v(MID.x, p.y, MID.z)
}

fn round_out(p: Vec3) -> Vec3 {
    p - v(MID.x, MID.y - 0.10, MID.z)
}

/// A flat ribbon that closes round a braid of thickness `size`: wide across and flat like the braid,
/// with room for the bulge of its strands. `high` is half its width along the braid.
fn ribbon(c: Vec3, way: Vec3, across: Vec3, size: f64, high: f64) -> Mesh {
    let out = way.cross(across);
    let (wide, deep) = (0.112 * size + 0.007, 0.074 * size + 0.007);
    let rings: Vec<Vec<Vec3>> = (0..=20)
        .map(|i| {
            let (s, q) = (f64::from(i % 20) / 20.0 * 2.0 * PI).sin_cos();
            // Rounder than an ellipse at the shoulders, where the strands are.
            let k = (q.abs().raised(2.6) + s.abs().raised(2.6)).raised(-1.0 / 2.6);
            let side = across * (q * k * wide) + out * (s * k * deep);
            let lip = side.normalized();
            [(1.0, -0.004), (0.82, 0.004), (0.0, 0.006), (-0.82, 0.004), (-1.0, -0.004)].iter().map(|(y, l)| c + side + lip * *l + way * (y * high)).chain([c + side * 0.80]).collect()
        })
        .collect();
    crate::mesh::tube(&rings, |_, _| [0.5, 0.5], false, false)
}

impl HairParts {
    /// Add a mesh to `ties`, `gold` or `pearls`, swinging as `at` says.
    fn trim(&mut self, which: usize, m: &Mesh, at: Option<(usize, f64)>) {
        self.trims[which].1.extend(m.pos.iter().map(|_| at));
        self.trims[which].0.append(m);
    }

    pub(super) fn tie(&mut self, m: &Mesh, at: Option<(usize, f64)>) {
        self.trim(0, m, at);
    }
}

impl Hair {
    /// Three strands plaited along `line`.
    pub(super) fn plait(&self, parts: &mut HairParts, line: &[Vec3], how: &Plaited) {
        let far = even_table(line);
        let long: f64 = line.windows(2).map(|w| (w[1] - w[0]).len()).sum();
        let tuft = (how.tuft / long).min(0.3);
        let turns = long * (1.0 - tuft) / (0.30 * how.size);
        let turns = if how.closed { turns.round() } else { turns.max(1.5) };
        let section: &[[f64; 2]] = if how.size < 0.6 { &SLIM } else { &STRAND };
        let (sides, per) = (section.len(), section.len() + 1);
        let n = (turns * if how.size < 0.6 { 8.0 } else { 10.0 }).round().clamp(18.0, 100.0) as usize;
        let on = |t: f64| along(line, &far, if how.closed { t.rem_euclid(1.0) } else { t.clamp(0.0, 1.0) });
        // The middle line, the way it leads, across and outwards.
        let frame = |t: f64| {
            let p = on(t);
            let way = (on(t + 0.02) - on(t - 0.02)).normalized();
            let across = (how.out)(p).cross(way).normalized();
            (p, way, across, way.cross(across).normalized())
        };
        // Drawn in by the tie it comes from, by ribbon on the way and by the tie at its end.
        let grip = |at: f64, t: f64| (-((t - at) * long / 0.050).powi(2)).exp();
        let size = |t: f64| {
            let free = how.size * mix(1.0, how.thin, t);
            if how.closed {
                return free;
            }
            let held = how.drawn.iter().map(|at| 0.24 * grip(*at, t)).fold(if how.tuft > 0.0 { 0.40 * grip(1.0 - tuft, t) } else { 0.0 }, f64::max);
            free * mix(0.40, 1.0, ramp(0.0, 0.16 / long, t)) * (1.0 - held)
        };
        let bound = |p: Vec3| how.chain.map(|c| (c, beside(&parts.chains[c].joints, p)));
        let mut done = Mesh::default();
        let mut swing = Vec::new();
        for strand in 0..3 {
            let at = |i: f64| {
                let t = i / (n - 1) as f64 * (1.0 - tuft);
                let turn = 2.0 * PI * (turns * i / (n - 1) as f64 + f64::from(strand) / 3.0);
                let (p, _, across, out) = frame(t);
                (p + across * (0.056 * size(t) * turn.sin()) + out * (0.030 * size(t) * (2.0 * turn).sin()), t)
            };
            let rings: Vec<Vec<Vec3>> = (0..n)
                .map(|i| {
                    let ((p, t), a, b) = (at(i as f64), at(i as f64 - 0.5).0, at(i as f64 + 0.5).0);
                    let way = (b - a).normalized();
                    let across = frame(t).3.cross(way).normalized();
                    let out = way.cross(across).normalized();
                    let w = 0.056 * size(t);
                    section.iter().map(|s| p + across * (s[0] * w) + out * (s[1] * w * 0.72)).collect()
                })
                .collect();
            let strip = [2.0, 5.0, 7.0][strand as usize] / 8.0;
            let m = crate::mesh::tube(&rings, |u, j| {
                let k = (u * sides as f64).round() as usize % sides;
                [(strip + 0.125 * (0.004 + 0.496 * (1.0 - section[k][0]))) as f32, shine_v(mix(how.d[0], how.d[1], j.min(n - 1) as f64 / (n - 1) as f64)) as f32]
            }, !how.closed, !how.closed);
            let place: Swing = (0..n).map(|i| bound(frame(at(i as f64).1).0)).collect();
            swing.extend((0..m.pos.len()).map(|i| if i < n * per { place[i / per] } else if i == n * per { place[0] } else { place[n - 1] }));
            done.append(&m);
        }
        let (p, way, across, out) = frame(1.0 - tuft);
        let small = size(1.0 - tuft);
        let last = bound(p);
        parts.swing.extend(swing);
        parts.hair.append(&done);
        if how.tuft <= 0.0 {
            return;
        }
        // The tie swings with the end of the braid.
        parts.tie(&ribbon(p, way, across, small, 0.020), last);
        for i in 0..6i64 {
            let k = how.id + 20 + i;
            let (s, c) = (f64::from(i as i32) / 6.0 * 2.0 * PI).sin_cos();
            let off = across * c + out * s;
            let long = how.tuft * mix(0.75, 1.1, hash(k));
            let path: Vec<Vec3> = (0..9).map(|j| { let t = f64::from(j) / 8.0; p - way * 0.01 + way.lerp(-Vec3::Y, 0.5 * t).normalized() * (long * t) + off * (small * (0.018 + 0.040 * (PI * 0.75 * t).sin())) }).collect();
            let zone = if how.chain.is_some() { Zone::Tail } else { Zone::Fixed };
            self.add(parts, &Lock { path, steps: Vec::new(), d: [mix(how.d[0], how.d[1], 0.9), how.d[1]], width: 0.040 * small, thick: 0.6, root: 0.5, taper: 0.35, end: 0.0, id: k, layer: 1 + (i % 2) as usize, zone, with: None, wide: Vec::new(), made: None }, how.chain, &|p, _, _| p);
        }
    }

    /// A line on the volume of the hair: angle in degrees, distance from the crown and lift, splined.
    fn on_hair(&self, marks: &[[f64; 3]], n: usize) -> Vec<Vec3> {
        (0..=n)
            .map(|i| {
                let [a, d, lift] = crate::mesh::spline(marks, i as f64 / n as f64 * (marks.len() - 1) as f64);
                self.shell(rad(a), d, lift)
            })
            .collect()
    }

    /// The braids worn on top of the style.
    pub(super) fn worn(&self, parts: &mut HairParts, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) {
        let wide = self.plait_width;
        for (i, p) in self.plaits.iter().enumerate() {
            let id = 900 + 100 * i as i64;
            let on = Plaited { chain: None, size: wide, thin: 1.0, tuft: 0.0, closed: false, drawn: &[], d: [0.75, 1.0], id, out: &round_out };
            match p {
                Plait::Crown => {
                    let lift = if self.loose() { 0.050 } else { 0.022 };
                    let ring: Vec<Vec3> = (0..=72).map(|i| { let a = f64::from(i) * 5.0; self.shell(rad(a), 0.60 + 0.24 * (1.0 - rad(a).cos()) * 0.5, lift) }).collect();
                    self.plait(parts, &ring, &Plaited { size: 1.05 * wide, closed: true, d: [0.80, 0.95], ..on });
                }
                Plait::Band => {
                    let arc: Vec<Vec3> = (0..=48)
                        .map(|i| {
                            let (s, c) = rad(-102.0 + 204.0 * f64::from(i) / 48.0).sin_cos();
                            let (a, d) = self.on_shell(MID + v(s * 0.98, c, 0.40 * c.max(0.0) + 0.04).normalized() * 0.4);
                            // It comes out from behind the locks beside the face.
                            self.shell(a, d, mix(0.040, -0.030, ramp(0.55, -0.15, c)))
                        })
                        .collect();
                    self.plait(parts, &arc, &Plaited { size: 0.80 * wide, d: [0.95, 0.70], ..on });
                }
                Plait::Thin => {
                    for s in [1.0, -1.0] {
                        let mut line = self.on_hair(&[[44.0 * s, 0.60, 0.010], [62.0 * s, 0.74, 0.050], [95.0 * s, 0.84, 0.056], [135.0 * s, 0.86, 0.060], [172.0 * s, 0.84, 0.066]], 40);
                        let end = line[40];
                        // Side by side down the back.
                        line.extend((1..=12).map(|i| { let t = f64::from(i) / 12.0; clear(end + v(-0.004 * s * t, -0.62 * t, -0.030 * (PI * t).sin() - 0.05 * t), false, false) }));
                        parts.chains.push(Chain { zone: Zone::Tail, joints: even(&line[41..], 4), thick: 0.03 });
                        let chain = Some(parts.chains.len() - 1);
                        self.plait(parts, &line, &Plaited { chain, size: 0.46 * wide, thin: 0.85, tuft: 0.13, d: [0.75, 2.0], id: id + i64::from(s > 0.0) * 40, ..on });
                        if self.pearls {
                            self.string(parts, &line[4..38], 9);
                        }
                    }
                }
                Plait::Rows => {
                    for s in [1.0, -1.0] {
                        for (k, [a, d, end]) in [[36.0, 0.58, 0.84], [50.0, 0.74, 1.02], [66.0, 0.89, 1.20]].into_iter().enumerate() {
                            let line = self.on_hair(&[[a * s, d, 0.004], [(a + 14.0) * s, d + 0.02, 0.034], [(a + 48.0) * s, mix(d, end, 0.45), 0.040], [(a + 84.0) * s, end, 0.042], [(a + 100.0) * s, end + 0.16, -0.010]], 36);
                            self.plait(parts, &line, &Plaited { size: 0.38 * wide, thin: 0.9, d: [0.8, 1.2], id: id + 3 * k as i64, ..on });
                        }
                    }
                }
            }
        }
    }

    /// What sits on the knots over the ears, or hangs from them.
    pub(super) fn at_the_ears(&self, parts: &mut HairParts, c: Vec3, s: f64, id: i64) {
        let on = Plaited { chain: None, size: 0.70 * self.tail_width, thin: 1.0, tuft: 0.0, closed: false, drawn: &[], d: [0.95, 1.15], id, out: &level_out };
        match self.tails {
            Tails::Horns => {
                // Two turns of a braid, the middle further out.
                let face = v(s, 0.0, 0.10).normalized();
                let coil: Vec<Vec3> = (0..=60)
                    .map(|i| {
                        let t = f64::from(i) / 60.0;
                        let (sn, cs) = (2.0 * PI * 2.1 * t + 2.4).sin_cos();
                        let r = mix(0.122, 0.020, t.raised(0.9)) * self.tail_width;
                        c + v(0.028 * s + 0.052 * s * t, r * sn, 0.0) + face.cross(Vec3::Y) * (r * cs * -s)
                    })
                    .collect();
                self.plait(parts, &coil, &Plaited { thin: 0.75, out: &|_| face, ..on });
            }
            Tails::Temples => {
                // Down beside the cheek and up again behind it.
                let m = |x: f64, y: f64, z: f64| v(x * s, y + self.tail_y, z);
                let low = 0.62 - 0.46 * (self.tail_length / 1.2);
                let marks = [m(0.335, 0.70, -0.16), m(0.372, 0.60, -0.085), m(0.366, 0.40, -0.070), m(0.342, low + 0.06, -0.085), m(0.340, low - 0.02, -0.135), m(0.356, low + 0.08, -0.190), m(0.385, 0.44, -0.200), m(0.372, 0.66, -0.215)];
                let line: Vec<Vec3> = (0..=56).map(|i| spline3(&marks, f64::from(i) / 56.0 * 7.0)).collect();
                self.plait(parts, &line, &on);
            }
            Tails::Loops => {
                let len = 0.24 * self.tail_length / 1.2;
                let m = |x: f64, y: f64, z: f64| v(x * s, y, z);
                let marks = [m(0.235, 0.235, -0.575), m(0.285, 0.175, -0.575), m(0.320, 0.26 - len, -0.540), m(0.355, 0.20 - len, -0.450), m(0.375, 0.28 - len, -0.365), m(0.385, 0.32, -0.330), m(0.375, 0.52, -0.325), m(0.345, 0.62, -0.345)];
                let line: Vec<Vec3> = (0..=56).map(|i| spline3(&marks, f64::from(i) / 56.0 * 7.0)).collect();
                self.plait(parts, &line, &on);
                parts.tie(&torus(m(0.262, 0.205, -0.583), v(0.6 * s, -0.7, -0.2).normalized(), 0.050 * self.tail_width, 0.018), None);
            }
            _ => {
                // Hair rolled up in a net of gold.
                let size = v(0.105, 0.165, 0.150) * self.tail_width;
                let at = |a: f64, e: f64, k: f64| c + v(0.040 * s + s * size.x * k * e.cos() * a.cos(), size.y * k * e.sin(), size.z * k * e.cos() * a.sin());
                let rows: Vec<Vec<Vec3>> = (0..=12).map(|j| (0..=28).map(|i| at(-s * 2.0 * PI * f64::from(i) / 28.0, PI * (f64::from(j) / 12.0 - 0.5), 1.0)).collect()).collect();
                let m = Mesh::grid(&rows, |j, i| [((i as f64 / 28.0 * 3.0 + j as f64 * 0.03 + 4.0) / 8.0) as f32, shine_v(1.15 - 0.012 * j as f64) as f32]);
                parts.swing.extend(m.pos.iter().map(|_| None));
                parts.hair.append(&m);
                for turn in [1.0, -1.0] {
                    for k in 0..9 {
                        let path: Vec<Vec3> = (0..=11).map(|j| { let t = f64::from(j) / 11.0; at(2.0 * PI * f64::from(k) / 9.0 + turn * 2.1 * t, PI * (t * 0.94 + 0.03 - 0.5), 1.035) }).collect();
                        parts.trim(1, &cord(&path, |_| 0.0042), None);
                    }
                }
                let rim: Vec<Vec3> = (0..=24).map(|i| at(2.0 * PI * f64::from(i) / 24.0, 0.42 * PI, 1.04)).collect();
                parts.trim(1, &cord(&rim, |_| 0.0085), None);
            }
        }
    }

    /// The hair gathered inside a tie, so that nothing shows through between it and the braid.
    pub(super) fn gathered(&self, parts: &mut HairParts, c: Vec3, out: Vec3, r: f64) {
        let side = out.cross(if out.x.abs() < 0.8 { Vec3::X } else { Vec3::Z }).normalized();
        let up = out.cross(side);
        let rows: Vec<Vec<Vec3>> = (0..=8)
            .map(|j| {
                let (s, q) = (PI * (f64::from(j) / 8.0 - 0.5)).sin_cos();
                (0..=14).map(|i| { let (a, b) = (f64::from(i) / 14.0 * 2.0 * PI).sin_cos(); c + out * (s * r * 1.35) + (side * b + up * a) * (q * r) }).collect()
            })
            .collect();
        let m = Mesh::grid(&rows, |j, i| [((4.0 + 3.0 * (1.0 - (2.0 * i as f64 / 14.0 - 1.0).abs())) / 8.0) as f32, shine_v(1.0 + 0.01 * j as f64) as f32]);
        parts.swing.extend(m.pos.iter().map(|_| None));
        parts.hair.append(&m);
    }

    /// Hair tied in an open knot of itself.
    pub(super) fn knot(&self, parts: &mut HairParts, c: Vec3, out: Vec3, r: f64) {
        let side = if out.x.abs() < 0.5 { Vec3::X } else { Vec3::Z };
        let up = out.cross(side).normalized();
        let side = up.cross(out);
        let line: Vec<Vec3> = (0..=72)
            .map(|i| {
                let t = f64::from(i) / 72.0 * 2.0 * PI;
                c + side * ((t.sin() + 2.0 * (2.0 * t).sin()) * r / 3.0) + up * ((t.cos() - 2.0 * (2.0 * t).cos()) * r / 3.0) + out * (0.40 * r - (3.0 * t).sin() * r * 0.42)
            })
            .collect();
        let rings: Vec<Vec<Vec3>> = (0..73)
            .map(|i| {
                let way = (line[(i + 1) % 72] - line[(i + 71) % 72]).normalized();
                let across = out.cross(way).normalized();
                let up = way.cross(across);
                (0..8).map(|q| { let (s, c) = (f64::from(q) / 8.0 * 2.0 * PI).sin_cos(); line[i] + across * (c * r * 0.44) + up * (s * r * 0.36) }).collect()
            })
            .collect();
        let m = crate::mesh::tube(&rings, |u, j| [((4.0 + 3.0 * (1.0 - (2.0 * u - 1.0).abs())) / 8.0) as f32, shine_v(0.92 + 0.10 * (j as f64 / 72.0 * 2.0 * PI).sin()) as f32], false, false);
        parts.swing.extend(m.pos.iter().map(|_| None));
        parts.hair.append(&m);
    }

    /// One smooth tail wound with ribbon, crosswise, down to a loose end.
    pub(super) fn wound(&self, parts: &mut HairParts, line: &[Vec3], chain: usize, id: i64) {
        let far = even_table(line);
        let long: f64 = line.windows(2).map(|w| (w[1] - w[0]).len()).sum();
        let tuft = (0.24 / long).min(0.3);
        let wide = |t: f64| 0.074 * self.tail_width * mix(0.80, 1.0, ramp(0.0, 0.12, t)) * mix(1.0, 0.66, t);
        let point = |t: f64, turn: f64, k: f64| {
            let t = t * (1.0 - tuft);
            let p = along(line, &far, t);
            let way = (along(line, &far, (t + 0.02).min(1.0)) - along(line, &far, (t - 0.02).max(0.0))).normalized();
            let across = level_out(p).cross(way).normalized();
            let out = way.cross(across);
            let (s, c) = turn.sin_cos();
            (p + across * (c * k * wide(t)) + out * (s * k * wide(t)), p, way)
        };
        const N: usize = 40;
        let rings: Vec<Vec<Vec3>> = (0..N).map(|j| (0..12).map(|q| point(j as f64 / (N - 1) as f64, f64::from(q) / 12.0 * 2.0 * PI, 1.0).0).collect()).collect();
        let m = crate::mesh::tube(&rings, |u, j| [((1.0 + 6.0 * (1.0 - (2.0 * u - 1.0).abs())) / 8.0) as f32, shine_v(1.05 + self.tail_length / DROP * j.min(N - 1) as f64 / N as f64) as f32], true, true);
        let place: Swing = (0..N).map(|j| Some((chain, beside(&parts.chains[chain].joints, point(j as f64 / (N - 1) as f64, 0.0, 0.0).1)))).collect();
        parts.swing.extend((0..m.pos.len()).map(|i| if i < N * 13 { place[i / 13] } else if i == N * 13 { place[0] } else { place[N - 1] }));
        parts.hair.append(&m);
        // Two ribbons against each other.
        let turns = (long / 0.26).round();
        for s in [1.0, -1.0] {
            let n = (turns * 12.0) as usize;
            let flat = |t: f64| { let (p, c, way) = point(t, s * turns * 2.0 * PI * t + 0.5 * PI, 1.05); (p, (p - c).normalized(), way) };
            let rows: Vec<Vec<Vec3>> = (0..=n).map(|i| { let (p, out, way) = flat(i as f64 / n as f64); let w = way * 0.013; vec![p - w + out * 0.002, p + out * 0.008, p + w + out * 0.002, p - out * 0.006] }).collect();
            let m = crate::mesh::tube(&rows, |_, _| [0.5, 0.5], true, true);
            let at: Swing = (0..=n).map(|i| Some((chain, beside(&parts.chains[chain].joints, point(i as f64 / n as f64, 0.0, 0.0).1)))).collect();
            let per = 5;
            parts.trims[0].1.extend((0..m.pos.len()).map(|i| at[(i / per).min(n)]));
            parts.trims[0].0.append(&m);
        }
        let (_, p, way) = point(1.0, 0.0, 0.0);
        let last = Some((chain, beside(&parts.chains[chain].joints, p)));
        parts.tie(&torus(p, way, 0.050 * self.tail_width, 0.018), last);
        for i in 0..7i64 {
            let k = id + 20 + i;
            let (s, c) = (f64::from(i as i32) / 7.0 * 2.0 * PI).sin_cos();
            let side = way.cross(Vec3::Z).normalized();
            let off = side * c + way.cross(side) * s;
            let long = 0.24 * mix(0.75, 1.1, hash(k));
            let path: Vec<Vec3> = (0..9).map(|j| { let t = f64::from(j) / 8.0; p - way * 0.01 + way * (long * t) + off * (0.018 + 0.045 * (PI * 0.75 * t).sin()) }).collect();
            self.add(parts, &Lock { path, steps: Vec::new(), d: [1.0 + 0.9 * self.tail_length / DROP, 1.0 + self.tail_length / DROP], width: 0.042, thick: 0.6, root: 0.5, taper: 0.35, end: 0.0, id: k, layer: 1 + (i % 2) as usize, zone: Zone::Tail, with: None, wide: Vec::new(), made: None }, Some(chain), &|p, _, _| p);
        }
    }

    /// Where ribbon is wound round a braid that hangs, as shares of its length.
    pub(super) fn drawn(line: &[Vec3]) -> Vec<f64> {
        let long: f64 = line.windows(2).map(|w| (w[1] - w[0]).len()).sum();
        let n = (long / 0.34).floor() as usize;
        (1..n).map(|i| i as f64 / n as f64).collect()
    }

    /// Ribbon round a braid of thickness `size`, tapering to `thin`, at the places `drawn`.
    pub(super) fn bands(parts: &mut HairParts, line: &[Vec3], chain: usize, size: f64, thin: f64, drawn: &[f64]) {
        let far = even_table(line);
        for t in drawn {
            let p = along(line, &far, *t);
            let way = (along(line, &far, t + 0.02) - along(line, &far, t - 0.02)).normalized();
            let at = Some((chain, beside(&parts.chains[chain].joints, p)));
            parts.tie(&ribbon(p, way, level_out(p).cross(way).normalized(), size * mix(1.0, thin, *t) * 0.76, 0.034), at);
        }
    }

    /// A narrow band of metal round the head: on the skin of the brow, over the hair elsewhere.
    pub(super) fn fillet_band(&self, parts: &mut HairParts, head: &Head) {
        let skin = Skin::new(head);
        let ring: Vec<Vec3> = (0..72)
            .map(|i| {
                let a = rad(f64::from(i) * 5.0);
                let d = 0.735 + 0.13 * (1.0 - a.cos()) * 0.5;
                let over = self.shell(a, d, if self.loose() { 0.066 + 0.022 * ramp(0.2, 0.9, a.cos()) } else { 0.038 }) - MID;
                let dir = over.normalized();
                let bare = if self.bangs == Bangs::None { ramp(38.0, 62.0, a.cos().acos().to_degrees()) } else { ramp(8.0, 40.0, a.cos().acos().to_degrees()) };
                let on = skin.radius(dir).max(1.0 / ((dir.x / RADII[0]).powi(2) + (dir.y / RADII[1]).powi(2) + (dir.z / RADII[if dir.z > 0.0 { 2 } else { 3 }]).powi(2)).sqrt() - 0.03) + 0.014;
                MID + dir * mix(on, over.len(), bare)
            })
            .collect();
        let rings: Vec<Vec<Vec3>> = (0..=72)
            .map(|i| {
                let p = ring[i % 72];
                let out = level_out(p).normalized();
                let h = Vec3::Y * 0.015;
                vec![p - out * 0.004, p + h, p + h * 0.8 + out * 0.008, p - h * 0.8 + out * 0.008, p - h]
            })
            .collect();
        parts.trim(1, &crate::mesh::tube(&rings, |_, _| [0.5, 0.5], false, false), None);
        // A stone in its middle.
        let c = ring[0] + Vec3::Z * 0.012;
        let gem: Vec<Vec<Vec3>> = [[0.0, 0.004], [0.6, 0.014], [1.0, 0.0]].iter().map(|[k, z]| (0..=8).map(|i| { let (s, q) = (f64::from(i) / 8.0 * 2.0 * PI).sin_cos(); c + v(s * 0.020 * (1.0 - k), q * 0.026 * (1.0 - k), z + 0.010 * k) }).collect()).collect();
        parts.trim(0, &Mesh::grid(&gem, |_, _| [0.5, 0.5]), None);
    }

    /// Pearls along a line.
    fn string(&self, parts: &mut HairParts, line: &[Vec3], n: usize) {
        let far = even_table(line);
        for i in 0..n {
            let p = along(line, &far, (i as f64 + 0.5) / n as f64);
            let c = p + round_out(p).normalized() * 0.030;
            let rows: Vec<Vec<Vec3>> = (0..=5).map(|j| (0..=8).map(|q| { let (e, a) = (PI * (f64::from(j) / 5.0 - 0.5), 2.0 * PI * f64::from(q) / 8.0); c + v(e.cos() * a.sin(), e.sin(), e.cos() * a.cos()) * 0.015 }).collect()).collect();
            parts.trim(2, &Mesh::grid(&rows, |_, _| [0.5, 0.5]), None);
        }
    }
}
