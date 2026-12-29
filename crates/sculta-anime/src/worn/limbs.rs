//! What is worn on neck, hands and back: chokers, necklaces, gloves, wings and tails. Wings and tails
//! have bones of their own and swing.

use crate::mesh::Far;
use super::{line, round, sphere, Worn, Thing};
use crate::body::{pack, Figure};
use crate::character::Character;
use crate::cloth::{bow, cord};
use crate::head::Head;
use crate::mesh::{lookup, mix, ramp, smooth, v, Mesh, Skin};
use crate::model::{Bone, Model, Spring};
use crate::paint::{edge, hash, mix3, oval, stroke, times, tint, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// The loop of the neck a choker lies on.
const LINE: f64 = 1.52;

impl Character {
    pub(super) fn on_body(&self, m: &mut Model, fig: &Figure, line_: f64, e: &Worn, [c, trim]: [Rgb; 2]) {
        match e.what {
            Thing::Choker | Thing::BellChoker | Thing::BowChoker => self.choker(m, fig, line_, e, [c, trim]),
            Thing::WideChoker => self.wide_choker(m, fig, line_, c),
            Thing::Pendant | Thing::Pearls => self.necklace(m, fig, line_, e, [c, trim]),
            Thing::Angel | Thing::Bat | Thing::Fairy => self.wings(m, fig, line_, e, [c, trim]),
            Thing::CatTail | Thing::FoxTail | Thing::DevilTail | Thing::DragonTail => self.tail(m, fig, line_, e, [c, trim]),
            Thing::Lei | Thing::Shells | Thing::Bracelets | Thing::Anklet | Thing::Tote | Thing::Towel | Thing::Bag => self.at_the_beach(m, fig, line_, e, [c, trim]),
            _ => {}
        }
    }

    fn bone(m: &Model, n: &str) -> u8 {
        m.bones.iter().position(|b| b.name == n).expect("humanoid bone") as u8
    }

    fn choker(&self, m: &mut Model, fig: &Figure, line: f64, e: &Worn, [c, trim]: [Rgb; 2]) {
        let h = Head { neck: fig.neck(), ..Head::plain(&self.face) };
        let (neck, head) = (Self::bone(m, "neck"), Self::bone(m, "head"));
        // It goes with the neck it lies on.
        let own = |r: f64| ramp(0.40, 0.62, 0.01 + 0.98 * r / crate::head::JAW);
        let half = 0.17 * e.size.clamp(0.5, 1.6);
        let around: Vec<f64> = (0..=48).map(|i| (f64::from(i) / 48.0 - 0.5) * 2.0 * PI).collect();
        let at = |a: f64, r: f64, off: f64| { let p = h.at(a, r); let d = v(p.x, 0.0, p.z + 0.33 - 0.02).normalized(); fig.head_at(p + d * off) };
        let rows: Vec<Vec<Vec3>> = [(-1.0, 0.006), (-0.8, 0.014), (0.0, 0.016), (0.8, 0.014), (1.0, 0.006)].iter().map(|(j, off)| around.iter().map(|a| at(*a, LINE + half * j, *off)).collect()).collect();
        let mut g = Mesh::grid(&rows, |j, i| [i as f32 / 48.0, j as f32 / 4.0]);
        g.paint_skin(|_| pack(vec![(neck, 1.0 - own(LINE)), (head, own(LINE))]));
        let skin = g.skin[0];
        let bell = e.what == Thing::BellChoker;
        self.sewn(m, "choker", g, Image::paint(64, 64, |_, w| mix3(c, mix3(c, trim, 0.5), 0.8 * edge(((w - 0.5).abs() - 0.36).abs() - 0.02, 0.04))), line);
        let front = at(0.0, LINE, 0.016);
        let mut g = match e.what {
            Thing::BowChoker => bow(front + Vec3::Z * 0.004, 0.034 * e.size),
            Thing::BellChoker => sphere(front + v(0.0, -0.0125, 0.0085) * e.size, 0.0120 * e.size, 0.0),
            _ => sphere(front + v(0.0, -0.0060, 0.0045), 0.0055 * e.size, 0.0),
        };
        g.skin = vec![skin; g.pos.len()];
        let image = if bell { Image::paint(64, 64, |u, w| mix3(mix3(trim, times(trim, 0.55), edge((w - 0.52).abs() - 0.03, 0.03)), times(trim, 0.25), edge(((u - 0.0).abs().min((u - 1.0).abs()) - 0.05).max((w - 0.24).abs() - 0.16), 0.03))) } else { Image::flat(if e.what == Thing::BowChoker { c } else { trim }) };
        self.sewn(m, "pendant", g, image, line);
    }

    /// A band of cloth round the neck, from the foot of it to below the jaw. It bends as the neck does.
    fn wide_choker(&self, m: &mut Model, fig: &Figure, line: f64, c: Rgb) {
        let bone = m.bones.iter().position(|b| b.name == "head").expect("head bone") as u8;
        let bones = m.bones.clone();
        let h = Head { neck: fig.neck(), ..Head::plain(&self.face) };
        let around = Head::columns();
        // Up the neck, and how far off the skin: turned in at both ends, a little fuller between.
        const ROWS: [[f64; 2]; 10] = [[1.40, 0.0004], [1.28, 0.0030], [1.30, 0.0062], [1.50, 0.0058], [1.85, 0.0054], [2.20, 0.0052], [2.55, 0.0054], [2.80, 0.0056], [2.88, 0.0040], [2.80, 0.0004]];
        let mut g = Mesh::default();
        let mut low: Option<Vec<u32>> = None;
        for (j, [r, off]) in ROWS.into_iter().enumerate() {
            let row: Vec<u32> = around
                .iter()
                .enumerate()
                .map(|(i, a)| {
                    // In front it reaches down to the pit of the neck.
                    let r = r - 0.60 * ramp(1.60, 1.28, r) * ramp(0.45, 1.00, a.cos());
                    let at = |a: f64, r: f64| fig.head_at(h.at(a, r));
                    let n = around.len();
                    let side = at(around[(i + 1) % n], r) - at(around[(i + n - 1) % n], r);
                    let up = at(*a, r + 0.15) - at(*a, r - 0.15);
                    let out = side.cross(up).normalized();
                    let p = at(*a, r);
                    let out = if out.dot(p - v(0.0, p.y, at(0.0, r).z.min(0.0) - 0.05)) < 0.0 { out * -1.0 } else { out };
                    let own = ramp(0.40, 0.62, 0.01 + 0.98 * r / crate::head::JAW);
                    let mut w: Vec<(u8, f64)> = fig.skin_at(&bones, p).iter().map(|e| (e.0, f64::from(e.1) * (1.0 - own))).collect();
                    match w.iter_mut().find(|e| e.0 == bone) { Some(e) => e.1 += own, None => w.push((bone, own)) }
                    g.skin.push(crate::body::pack(w));
                    g.vert(p + out * off, [0.5, (j as f64 / 9.0) as f32])
                })
                .collect();
            if let Some(l) = low {
                g.stitch(&l, &row, true);
            }
            low = Some(row);
        }
        let dark = times(c, 0.62);
        let image = Image::paint(8, 256, |_, w| mix3(c, dark, 0.7 * edge(((w - 0.5).abs() - 0.215).abs() - 0.004, 0.008)));
        self.sewn(m, "choker", g, image, line);
    }

    fn necklace(&self, m: &mut Model, fig: &Figure, line_: f64, e: &Worn, [c, trim]: [Rgb; 2]) {
        // Over what is worn, or on the skin.
        let bones = m.bones.clone();
        let cloth: Vec<(&Mesh, Vec<[u32; 3]>)> = m.parts.iter().filter(|p| matches!(p.name, "top" | "body" | "shirt" | "collar" | "dickey" | "jacket" | "vest" | "lapel")).map(|p| (&p.mesh, p.mesh.triangles().collect())).collect();
        // The outermost place of all that on a line of sight.
        let seen = |from: Vec3, d: Vec3| -> Option<Vec3> {
            cloth.iter().flat_map(|(g, t)| t.iter().filter_map(|t| hit(from, d, t.map(|i| g.pos[i as usize])))).min_by(f64::total_cmp).map(|r| from + d * r)
        };
        let low = 0.900 - 0.040 * (e.size - 1.0);
        let (wide, mid) = (fig.g(0.0530), fig.g(-0.024));
        let mut path: Vec<Vec3> = Vec::new();
        // Up the chest to both sides of the neck, seen from in front.
        for i in 0..=18 {
            let t = f64::from(i) / 18.0;
            let (x, s) = (wide * (0.5 * PI * t).sin(), mix(low, 0.950, 1.0 - (0.5 * PI * t).cos().raised(0.8)));
            if let Some(p) = seen(v(x, fig.y(s), 0.5), v(0.0, 0.0, -1.0)) {
                path.push(p);
            }
        }
        // And over the shoulders to the nape, seen from above.
        for i in 1..=16 {
            let a = PI * mix(0.36, 1.0, f64::from(i) / 16.0);
            if let Some(p) = seen(v(1.06 * wide * a.sin(), fig.y(1.02), mid + 1.06 * wide * a.cos()), v(0.0, -1.0, 0.0)) {
                path.push(p);
            }
        }
        if path.len() < 8 {
            return;
        }
        // A chain has no corners, and lies on what it lies on.
        let given = path.clone();
        for _ in 0..12 {
            for i in 1..path.len() - 1 {
                let p = path[i] * 0.5 + (path[i - 1] + path[i + 1]) * 0.25;
                path[i] = v(p.x, p.y.max(given[i].y - 0.004), p.z.max(if given[i].z > mid { given[i].z } else { f64::MIN }));
            }
        }
        path.iter_mut().for_each(|p| { let d = v(p.x, 0.35 * wide, p.z - mid).normalized(); *p += d * 0.0028; });
        path[0].x = 0.0;
        let last = path.len() - 1;
        path[last].x = 0.0;
        let whole: Vec<Vec3> = path.iter().rev().copied().chain(path[1..].iter().map(|p| v(-p.x, p.y, p.z))).collect();
        let mut chain = Mesh::default();
        let mut gem = Mesh::default();
        let down = path[0];
        if e.what == Thing::Pearls {
            let long: f64 = whole.windows(2).map(|w| (w[1] - w[0]).len()).sum();
            let r = 0.0040 * e.size.max(0.7);
            let many = (long / (2.0 * r)) as usize;
            let mut next = 0.0;
            let mut gone = 0.0;
            for w in whole.windows(2) {
                let d = (w[1] - w[0]).len();
                while next <= gone + d && chain.pos.len() < many * 200 {
                    let at = w[0].lerp(w[1], ((next - gone) / d).clamp(0.0, 1.0));
                    chain.append(&pearl(at, r));
                    next += 2.0 * r;
                }
                gone += d;
            }
        } else {
            chain = cord(&whole, |_| 0.0014);
            let r = 0.0095 * e.size;
            // A drop with a gem in a rim.
            let at = down + v(0.0, -1.5 * r, 0.0030);
            gem = round(&line(&[[0.0, 1.35, 0.0], [0.0, 0.2, 0.0], [0.0, -1.1, 0.0]], 8).iter().map(|p| at + *p * r).collect::<Vec<_>>(), Vec3::Z, 12, |t| { let w = lookup(&[[0.0, 0.05], [0.35, 0.55], [0.68, 0.95], [0.90, 0.70], [1.0, 0.10]], t)[1]; [r * w, r * 0.45 * w] });
            chain.append(&sphere(down + v(0.0, 0.0, 0.002), 0.0032, 0.0));
        }
        for (name, mut g, c) in [("necklace", chain, c), ("pendant", gem, trim)] {
            if g.pos.is_empty() {
                continue;
            }
            // The pendant hangs in one piece.
            let whole = fig.skin_at(&bones, down - Vec3::Z * 0.01);
            g.skin = if name == "pendant" { vec![whole; g.pos.len()] } else { g.pos.iter().map(|p| fig.skin_at(&bones, *p)).collect() };
            self.sewn(m, name, g, Image::flat(c), if e.what == Thing::Pearls { 0.4 * line_ } else { 0.7 * line_ });
        }
    }

    /// Gloves: the skin of hands and arms once more, a little larger, as far up as they reach.
    pub(crate) fn gloves(&self, m: &mut Model, fig: &Figure, line: f64) {
        let Some(e) = self.extras.iter().find(|e| e.what == Thing::Gloves) else { return };
        let [cloth, trim] = e.colors(self.hair.color);
        let Some(body) = m.parts.iter().position(|p| p.name == "body") else { return };
        let (joint, long) = (fig.shoulder(), fig.arm_length());
        // Long sleeves end over them.
        let from = e.height.max(if self.outfit.sleeve > 0.75 && self.outfit.coat.is_none() { self.outfit.sleeve - 0.075 } else { 0.0 });
        let along = |p: Vec3| (p.x.abs() - joint.x) / long;
        let skin = &m.parts[body].mesh;
        // Whoever wears sleeves has no skin further up.
        let first = skin.quads.iter().filter(|q| q.iter().all(|i| skin.pos[*i as usize].y > fig.y(0.80) && along(skin.pos[*i as usize]) > 0.2)).flatten().map(|i| along(skin.pos[*i as usize])).fold(f64::MAX, f64::min);
        let from = from.max(first + 0.004).min(0.96);
        let mut g = skin.clone();
        g.quads.retain(|q| q.iter().any(|i| along(g.pos[*i as usize]) > from) && q.iter().all(|i| g.pos[*i as usize].y > fig.y(0.80) && along(g.pos[*i as usize]) > from - 0.2));
        g.compact();
        if g.quads.is_empty() {
            return;
        }
        // They end in a straight line round the arm, whatever the mesh.
        let cut = joint.x + long * from;
        let mut edge_of: Vec<Vec3> = Vec::new();
        for (p, n) in g.pos.iter_mut().zip(&g.nrm) {
            // Room for the cloth, less between the fingers.
            *p += v(0.0, n.y, n.z).lerp(*n, ramp(from + 0.02, from + 0.08, along(*p))) * mix(0.0011, 0.0024, ramp(1.06, 0.92, along(*p)));
            if p.x.abs() < cut {
                if p.x > 0.0 {
                    edge_of.push(*p);
                }
                p.x = cut.copysign(p.x);
            }
        }
        // The rim: a band as wide all round as the arm is there.
        let c = edge_of.iter().fold(Vec3::ZERO, |a, p| a + *p) / edge_of.len().max(1) as f64;
        let mut round_: Vec<[f64; 2]> = edge_of.iter().map(|p| [(p.z - c.z).atan2(p.y - c.y), (p.z - c.z).far(p.y - c.y)]).collect();
        round_.sort_by(|a, b| a[0].total_cmp(&b[0]));
        if round_.len() < 4 {
            return;
        }
        let n = round_.len();
        let all: Vec<[f64; 2]> = [[round_[n - 1][0] - 2.0 * PI, round_[n - 1][1]]].into_iter().chain(round_.iter().copied()).chain([[round_[0][0] + 2.0 * PI, round_[0][1]]]).collect();
        let ring = |t: f64, off: f64| -> Vec<Vec3> {
            (0..28).map(|k| { let a = (f64::from(k) / 28.0 - 0.5) * 2.0 * PI; let r = lookup(&all, a)[1] + off; v(joint.x + long * t, c.y + r * a.cos(), c.z + r * a.sin()) }).collect()
        };
        let mut rim = Mesh::default();
        let mut last: Option<Vec<u32>> = None;
        for (t, off) in [(from + 0.006, -0.0015), (from - 0.004, 0.0022), (from + 0.010, 0.0052), (from + 0.044, 0.0048), (from + 0.052, -0.0010)] {
            let ids = rim.row(ring(t, off).into_iter().map(|p| (p, [0.5, 0.5])));
            if let Some(l) = last {
                rim.stitch(&l, &ids, true);
            }
            last = Some(ids);
        }
        let bones = m.bones.clone();
        let mut rim = rim.both_sides();
        rim.skin = rim.pos.iter().map(|p| fig.skin_at(&bones, *p)).collect();
        g.uv.iter_mut().for_each(|u| *u = [0.5, 0.5]);
        // What is under them is not seen.
        let hidden = |p: Vec3| along(p) > from + 0.055 && p.y > fig.y(0.80);
        let skin = &mut m.parts[body].mesh;
        let pos = skin.pos.clone();
        skin.quads.retain(|q| !q.iter().all(|i| hidden(pos[*i as usize])));
        self.sewn(m, "gloves", g, Image::flat(cloth), 0.75 * line);
        self.sewn(m, "glove_rims", rim, Image::flat(trim), 0.75 * line);
    }

    /// A chain of bones along a line, hung on `parent`, that swings back into its shape.
    fn chain(m: &mut Model, name: &str, parent: &str, path: &[Vec3], many: usize, stiffness: f64, drag: f64, limit: f64) -> Vec<u8> {
        let mut up = Self::bone(m, parent) as usize;
        let mut ids = Vec::new();
        for k in 0..=many {
            let at = path[k * (path.len() - 1) / many];
            m.bones.push(Bone { name: format!("{name}_{k}"), parent: Some(up), at, human: false, follows: None });
            up = m.bones.len() - 1;
            ids.push(up);
        }
        m.springs.push(Spring { name: name.into(), bones: ids.clone(), stiffness, drag, gravity: 0.0, limit, room: vec![0.004; ids.len()], meets: Vec::new() });
        ids.into_iter().map(|i| i as u8).collect()
    }

    fn wings(&self, m: &mut Model, fig: &Figure, line_: f64, e: &Worn, [c, trim]: [Rgb; 2]) {
        // They grow from the shoulder blades through whatever is worn there.
        let k = 0.62 * fig.shape.height * e.size / 1.6;
        let deep = m.parts.iter().filter(|p| matches!(p.name, "top" | "body" | "jacket" | "coat" | "vest")).flat_map(|p| &p.mesh.pos).filter(|p| p.x.abs() < 0.07 && (p.y - fig.y(0.865)).abs() < 0.03).map(|p| p.z).fold(f64::MAX, f64::min);
        let root = v(fig.g(0.030), fig.y(0.865), deep.min(0.0) + 0.006);
        // In the plane of a wing: outwards, up, and how far it lies back.
        let place = |p: [f64; 2], z: f64| root + v(k * p[0], k * p[1], k * (-0.05 - 0.34 * p[0].max(0.0).raised(0.8) + 0.10 * p[0] * p[0]) + z);
        let bend = |p: Vec3| ((p.x - root.x) / k).clamp(0.0, 1.2);
        let mut bits: Vec<(&'static str, Mesh, Image)> = Vec::new();
        match e.what {
            Thing::Angel => {
                // Three rows of feathers under the bow of the wing, the longest at its end.
                let arm = [[0.0, 0.0], [0.16, 0.22], [0.40, 0.42], [0.66, 0.46], [0.80, 0.34]];
                let on = |t: f64| { let p = crate::mesh::spline(&arm, t * 4.0); [p[0], p[1]] };
                let mut far = Mesh::default();
                let mut near = Mesh::default();
                for (row, many, long, back) in [(0, 13, [0.30, 0.86], 0.0), (1, 12, [0.22, 0.46], 0.010), (2, 11, [0.13, 0.24], 0.020)] {
                    for i in 0..many {
                        let t = (f64::from(i) + 0.5 * f64::from(row % 2)) / f64::from(many - 1);
                        let t = t.min(1.0);
                        let from = on(mix(0.10, 1.0, t));
                        // From hanging down at the body to pointing out at the tip.
                        let a = mix(-1.72, -0.62, t.raised(1.25)) + 0.05 * (hash(i64::from(i * 7 + row)) - 0.5);
                        let l = mix(long[0], long[1], (PI * 0.62 * t).sin().raised(0.9)) * (0.96 + 0.08 * hash(i64::from(i * 5 + row * 3)));
                        let w = mix(0.052, 0.062, t) * if row == 0 { 1.10 } else { 1.0 };
                        let d = [a.cos(), a.sin()];
                        let s = [-d[1], d[0]];
                        let rows: Vec<Vec<Vec3>> = (0..=6)
                            .map(|j| {
                                let u = f64::from(j) / 6.0;
                                let half = w * lookup(&[[0.0, 0.55], [0.2, 0.92], [0.6, 1.0], [0.85, 0.78], [1.0, 0.12]], u)[1];
                                (0..=2)
                                    .map(|q| {
                                        let q = f64::from(q) - 1.0;
                                        // Feathers bow down a little to their tips.
                                        let droop = -0.05 * l * u * u;
                                        let p = [from[0] + d[0] * l * u + s[0] * half * q, from[1] + d[1] * l * u + s[1] * half * q + droop];
                                        place(p, k * (back + 0.0035 * f64::from(i % 3) - 0.010 * q * q))
                                    })
                                    .collect()
                            })
                            .collect();
                        let mut one = Mesh::grid(&rows, |j, i| [i as f32 / 2.0, j as f32 / 6.0]);
                        one.thicken(0.0035 * k);
                        if row == 0 { far.append(&one) } else { near.append(&one) }
                    }
                }
                let bow: Vec<Vec3> = (0..=20).map(|i| place(on(f64::from(i) / 20.0), 0.012 * k)).collect();
                near.append(&round(&bow, Vec3::Z, 10, |t| [k * mix(0.036, 0.020, t), k * 0.024]));
                let quill = |c: Rgb| Image::paint(64, 128, move |u, w| mix3(mix3(c, times(trim, 0.90), 0.7 * ramp(0.45, 1.0, w)), times(trim, 0.72), 0.8 * edge((u - 0.5).abs() - 0.02, 0.04) * ramp(1.0, 0.7, w)));
                bits.push(("wings", far, quill(mix3(c, trim, 0.25))));
                bits.push(("wing_tops", near, quill(c)));
            }
            Thing::Bat => {
                // Skin between fingers that fan out from the wrist.
                let wrist = [0.40, 0.46];
                let tips = [[0.98, 0.52], [1.00, 0.06], [0.72, -0.26], [0.36, -0.34]];
                let foot = [0.02, -0.16];
                let mut skin = Mesh::default();
                let mut bones = Mesh::default();
                let all: Vec<[f64; 2]> = tips.iter().copied().chain([foot]).collect();
                let finger = |to: [f64; 2], t: f64| { let mid = [(wrist[0] + to[0]) * 0.5 + 0.05 * (to[1] - wrist[1]).abs(), (wrist[1] + to[1]) * 0.5 + 0.10]; let (a, b, c) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t); [a * wrist[0] + b * mid[0] + c * to[0], a * wrist[1] + b * mid[1] + c * to[1]] };
                for (n, pair) in all.windows(2).enumerate() {
                    // The edge hangs in an arc from tip to tip.
                    let rows: Vec<Vec<Vec3>> = (0..=8)
                        .map(|j| {
                            let t = f64::from(j) / 8.0;
                            (0..=8)
                                .map(|i| {
                                    let q = f64::from(i) / 8.0;
                                    let t = t * (1.0 - 0.26 * (PI * q).sin());
                                    let (a, b) = (finger(pair[0], t), finger(pair[1], t));
                                    place([mix(a[0], b[0], q), mix(a[1], b[1], q)], -0.030 * k * (PI * q).sin() * t)
                                })
                                .collect()
                        })
                        .collect();
                    let _ = n;
                    let mut one = Mesh::grid(&rows, |j, i| [i as f32 / 8.0, j as f32 / 8.0]);
                    one.thicken(0.004 * k);
                    skin.append(&one);
                }
                for tip in tips {
                    bones.append(&round(&(0..=14).map(|i| place(finger(tip, f64::from(i) / 14.0), 0.002)).collect::<Vec<_>>(), Vec3::Z, 8, |t| [k * mix(0.016, 0.004, t); 2]));
                }
                let arm: Vec<Vec3> = line(&[[0.0, 0.0, 0.0], [0.14, 0.26, 0.0], [0.40, 0.46, 0.0]], 12).iter().map(|p| place([p.x, p.y], 0.002)).collect();
                bones.append(&round(&arm, Vec3::Z, 10, |t| [k * mix(0.030, 0.019, t); 2]));
                let claw: Vec<Vec3> = line(&[[0.40, 0.46, 0.0], [0.42, 0.55, 0.0], [0.47, 0.62, 0.0]], 8).iter().map(|p| place([p.x, p.y], 0.002)).collect();
                bones.append(&round(&claw, Vec3::Z, 8, |t| [k * mix(0.018, 0.002, t); 2]));
                bits.push(("wings", skin, Image::paint(128, 128, |u, w| mix3(mix3(trim, times(trim, 0.66), 0.7 * ramp(0.4, 1.0, w)), times(trim, 0.55), 0.6 * edge(((u * 3.0).fract() - 0.5).abs() - 0.03, 0.06) * w))));
                bits.push(("wing_tops", bones, Image::flat(c)));
            }
            _ => {
                // Two pairs: a large one up and out, a small one down.
                let mut all = Mesh::default();
                for (dir, long, wide, from, part) in [(0.72, 1.00, 0.33, [0.0, 0.04], 0.0), (-0.62, 0.66, 0.24, [0.0, -0.02], 0.5)] {
                    let (d, s) = ([f64::cos(dir), f64::sin(dir)], [-f64::sin(dir), f64::cos(dir)]);
                    let rows: Vec<Vec<Vec3>> = (0..=14)
                        .map(|j| {
                            let t = f64::from(j) / 14.0;
                            let half = wide * lookup(&[[0.0, 0.10], [0.2, 0.44], [0.5, 0.88], [0.75, 1.0], [0.90, 0.80], [0.97, 0.52], [1.0, 0.30]], t)[1];
                            (0..=10).map(|i| { let q = f64::from(i) / 5.0 - 1.0; let up = if q > 0.0 { 0.75 } else { 1.05 }; let wave = -0.05 * q * q * ramp(0.75, 1.0, t); place([from[0] + d[0] * (long * t + wave) + s[0] * half * q * up, from[1] + d[1] * (long * t + wave) + s[1] * half * q * up], if part > 0.0 { 0.012 * k } else { 0.0 }) }).collect()
                        })
                        .collect();
                    let mut one = Mesh::grid(&rows, |j, i| [i as f32 / 10.0, (part + 0.499 * j as f64 / 14.0) as f32]);
                    one.thicken(0.003 * k);
                    all.append(&one);
                }
                let dark = times(c, 0.42);
                bits.push(("wings", all, Image::paint(512, 1024, |u, w| {
                    let t = (w * 2.0).fract();
                    let q = [u - 0.5, t];
                    // Light at the root, the second colour at the edge, veins and a dark rim with spots.
                    let mut p = mix3(mix3(c, [1.0; 3], 0.45), mix3(c, trim, ramp(0.35, 0.95, t)), ramp(0.05, 0.5, t));
                    let veins = [[-0.36, 0.86], [-0.17, 0.95], [0.02, 0.97], [0.20, 0.94], [0.38, 0.82]];
                    let vein = veins.iter().map(|e| stroke(q, &[[0.0, 0.02, 0.004], [e[0] * 0.55, e[1] * 0.5, 0.003], [e[0], e[1], 0.002]])).fold(f64::MAX, f64::min);
                    p = mix3(p, dark, 0.75 * edge(vein, 0.006));
                    let rim = (0.5 - q[0].abs()).min(1.0 - t);
                    p = mix3(p, dark, edge(rim - 0.030 - 0.012 * (q[0] * 31.0).cos().abs(), 0.012));
                    for (i, e) in veins.windows(2).enumerate() {
                        let at = [(e[0][0] + e[1][0]) * 0.47, 0.76 - 0.02 * i as f64];
                        p = mix3(p, mix3(trim, [1.0; 3], 0.6), edge(oval(q, at, [0.034, 0.050], 0.0), 0.012));
                    }
                    p
                })));
            }
        }
        // Each wing turns at the shoulder blade and bends once further out.
        let spine = Self::bone(m, "upperChest");
        let path: Vec<Vec3> = (0..=8).map(|i| place([0.75 * f64::from(i) / 8.0, 0.30 * (f64::from(i) / 8.0 * 2.0).min(1.0)], 0.0)).collect();
        let mirror: Vec<Vec3> = path.iter().map(|p| v(-p.x, p.y, p.z)).collect();
        let ids = [Self::chain(m, "wing_left", "upperChest", &path, 2, 1.3, 0.42, 14.0), Self::chain(m, "wing_right", "upperChest", &mirror, 2, 1.3, 0.42, 14.0)];
        for (name, g, image) in bits {
            let mut both = Mesh::default();
            for (side, ids) in ids.iter().enumerate() {
                let mut g = if side == 0 { g.clone() } else { g.mirrored() };
                g.skin = g.pos.iter().map(|p| -> Skin {
                    let t = bend(v(p.x.abs(), p.y, p.z)) / 0.75;
                    let near = ramp(0.03, 0.12, t);
                    let tip = smooth((t - 0.32) / 0.45);
                    pack(vec![(spine, 1.0 - near), (ids[0], near * (1.0 - tip)), (ids[1], near * tip)])
                }).collect();
                both.append(&g);
            }
            self.sewn(m, name, both, image, 0.8 * line_);
        }
    }

    fn tail(&self, m: &mut Model, fig: &Figure, line_: f64, e: &Worn, [c, trim]: [Rgb; 2]) {
        // Out of the small of the back, through skirt or trousers.
        let y = fig.y(0.650);
        let deep = m.parts.iter().filter(|p| matches!(p.name, "skirt" | "trousers" | "body" | "top" | "coat_skirt")).flat_map(|p| &p.mesh.pos).filter(|p| p.x.abs() < 0.03 && (p.y - y).abs() < 0.035).map(|p| p.z).fold(f64::MAX, f64::min);
        let root = v(0.0, y, deep.min(0.0) + 0.012);
        let k = fig.shape.height / 1.6 * e.size;
        let (pts, n): (&[[f64; 3]], usize) = match e.what {
            Thing::FoxTail => (&[[0.0, 0.0, 0.0], [0.01, -0.06, -0.10], [0.04, -0.10, -0.23], [0.10, -0.02, -0.36], [0.15, 0.14, -0.41], [0.14, 0.29, -0.36]], 36),
            Thing::DragonTail => (&[[0.0, 0.0, 0.03], [0.0, -0.14, -0.12], [0.03, -0.33, -0.26], [0.11, -0.47, -0.43], [0.22, -0.50, -0.60], [0.32, -0.42, -0.72]], 40),
            Thing::DevilTail => (&[[0.0, 0.0, 0.0], [0.02, -0.12, -0.10], [0.09, -0.24, -0.22], [0.21, -0.20, -0.32], [0.24, -0.02, -0.33], [0.16, 0.12, -0.33], [0.19, 0.27, -0.34]], 40),
            _ => (&[[0.0, 0.0, 0.0], [0.02, -0.12, -0.10], [0.08, -0.22, -0.23], [0.17, -0.16, -0.34], [0.20, 0.02, -0.36], [0.15, 0.17, -0.34], [0.18, 0.29, -0.31]], 40),
        };
        let path: Vec<Vec3> = line(pts, n).iter().map(|p| root + *p * k).collect();
        let thick = |t: f64| -> f64 {
            k * match e.what {
                Thing::FoxTail => lookup(&[[0.0, 0.020], [0.12, 0.036], [0.35, 0.070], [0.60, 0.086], [0.80, 0.070], [0.93, 0.036], [1.0, 0.004]], t)[1] * (1.0 + 0.05 * (t * 40.0).sin() * ramp(0.1, 0.3, t)),
                Thing::DragonTail => mix(0.062, 0.006, t.raised(0.85)),
                Thing::DevilTail => mix(0.0105, 0.0065, t),
                _ => lookup(&[[0.0, 0.016], [0.5, 0.0185], [0.88, 0.0170], [0.97, 0.0110], [1.0, 0.003]], t)[1],
            }
        };
        let mut g = round(&path, Vec3::X, if e.what == Thing::FoxTail { 20 } else { 14 }, |t| [thick(t); 2]);
        if e.what == Thing::FoxTail {
            // Tufts break the outline.
            for i in 0..34 {
                let t = mix(0.22, 0.93, f64::from(i) / 33.0);
                let j = (t * n as f64) as usize;
                let along = (path[(j + 1).min(n)] - path[j.saturating_sub(1)]).normalized();
                let side = along.cross(Vec3::X).normalized();
                let a = f64::from(i) * 2.4;
                let out = side * a.cos() + along.cross(side) * a.sin();
                let r = thick(t);
                let tuft: Vec<Vec3> = (0..=5).map(|q| { let q = f64::from(q) / 5.0; path[j] + out * (r * (0.72 + 0.62 * q - 0.10 * q * q)) + along * (r * 1.45 * q) }).collect();
                let at = g.pos.len();
                g.append(&round(&tuft, out, 7, |q| [r * 0.42 * (1.0 - q).max(0.02), r * 0.20 * (1.0 - q).max(0.02)]));
                g.uv[at..].iter_mut().for_each(|u| u[1] = (t + 0.10 * f64::from(u[1])) as f32);
            }
        }
        let mut extra = Mesh::default();
        if e.what == Thing::DevilTail {
            // The end is a spade.
            let tip = path[n];
            let d = (path[n] - path[n - 2]).normalized();
            let s = d.cross(Vec3::Z).normalized();
            let b = s.cross(d);
            let l = 0.105 * k;
            let rings: Vec<Vec<Vec3>> = (0..=10)
                .map(|j| {
                    let t = f64::from(j) / 10.0;
                    let w = l * lookup(&[[0.0, 0.05], [0.12, 0.30], [0.30, 0.52], [0.55, 0.34], [0.80, 0.14], [1.0, 0.01]], t)[1];
                    // The lower corners hang back.
                    (0..14).map(|q| { let (sn, cs) = (f64::from(q) / 14.0 * 2.0 * PI).sin_cos(); tip + d * (l * (t - 0.10) - 0.35 * w * cs.abs().powi(2) * ramp(0.6, 0.2, t)) + s * (w * cs) + b * (0.24 * w * sn) }).collect()
                })
                .collect();
            extra = crate::mesh::tube(&rings, |u, j| [u as f32, j as f32 / 10.0], true, true);
        }
        if e.what == Thing::DragonTail {
            // Plates along its back.
            for i in 0..11 {
                let t = mix(0.05, 0.90, f64::from(i) / 10.0);
                let j = ((t * n as f64) as usize).max(1);
                let along = (path[j + 1] - path[j - 1]).normalized();
                let up = (Vec3::Y - along * along.y).normalized();
                let r = thick(t);
                let spike: Vec<Vec3> = (0..=4).map(|q| { let q = f64::from(q) / 4.0; path[j] + up * (r * (0.70 + 1.05 * q)) + along * (0.45 * r * q * q) }).collect();
                extra.append(&round(&spike, along, 8, |q| [r * 0.12 * (1.0 - q).max(0.05), r * 0.52 * (1.0 - q).max(0.03)]));
            }
        }
        let ids = Self::chain(m, "tail", "hips", &path, 6, if e.what == Thing::DragonTail { 1.0 } else { 0.62 }, 0.28, 26.0);
        let hips = Self::bone(m, "hips");
        // Every place goes with the joints it lies between.
        let weigh = |g: &mut Mesh| {
            g.skin = g.pos.iter().map(|p| {
                let j = (0..=n).min_by(|a, b| (path[*a] - *p).len().total_cmp(&(path[*b] - *p).len())).unwrap_or(0);
                let t = j as f64 / n as f64 * 6.0;
                if t < 0.35 {
                    let own = t / 0.35;
                    return pack(vec![(hips, 1.0 - own), (ids[0], own)]);
                }
                let (i, q) = ((t as usize).min(5), t - (t as usize).min(5) as f64);
                let q = smooth(q);
                pack(vec![(ids[i.saturating_sub(usize::from(q < 0.5))], if q < 0.5 { 0.5 - q } else { 0.0 }), (ids[i], if q < 0.5 { 0.5 + q } else { 1.5 - q }), (ids[(i + 1).min(5)], if q < 0.5 { 0.0 } else { q - 0.5 })])
            }).collect();
        };
        weigh(&mut g);
        let image = Image::paint(256, 512, |u, w| match e.what {
            Thing::FoxTail => {
                let jag = 0.045 * ((u * 7.0).fract() - 0.5).abs() * 2.0;
                let p = mix3(c, tint(c, [0.84, 0.74, 0.78]), 0.6 * edge(((u * 11.0 + w * 3.0).fract() - 0.5).abs() - 0.06, 0.10));
                mix3(p, trim, edge(0.76 + jag - w, 0.006))
            }
            Thing::DragonTail => {
                let belly = edge((u - 0.5).abs() - 0.17, 0.02);
                let scale = { let (a, b) = (u * 14.0, w * 34.0); let row = b.floor(); let q = [(a + 0.5 * row.rem_euclid(2.0)).fract() - 0.5, b.fract()]; edge((q[0].far(q[1] * 0.9) - 0.52).abs() - 0.03, 0.06) };
                mix3(mix3(c, times(c, 0.72), 0.7 * scale), mix3(trim, times(trim, 0.80), 0.8 * edge(((w * 30.0).fract() - 0.5).abs() - 0.06, 0.08)), belly)
            }
            _ => c,
        });
        self.sewn(m, "tail", g, image, line_);
        if !extra.pos.is_empty() {
            weigh(&mut extra);
            self.sewn(m, "tail_tip", extra, Image::flat(if e.what == Thing::DevilTail { c } else { trim }), line_);
        }
    }
}

fn pearl(at: Vec3, r: f64) -> Mesh {
    let rings: Vec<Vec<Vec3>> = [(-0.80, 0.60), (0.0, 1.0), (0.80, 0.60)].iter().map(|(y, w)| (0..8).map(|i| { let (s, c) = (2.0 * PI * f64::from(i) / 8.0).sin_cos(); at + v(w * s, *y, w * c) * r }).collect()).collect();
    crate::mesh::tube(&rings, |_, _| [0.5, 0.5], true, true)
}

/// How far along a ray a triangle is hit.
pub(crate) fn hit(from: Vec3, d: Vec3, t: [Vec3; 3]) -> Option<f64> {
    let (a, b) = (t[1] - t[0], t[2] - t[0]);
    let p = d.cross(b);
    let det = a.dot(p);
    if det.abs() < 1e-14 {
        return None;
    }
    let s = from - t[0];
    let u = s.dot(p) / det;
    let q = s.cross(a);
    let w = d.dot(q) / det;
    let r = b.dot(q) / det;
    (u >= -1e-6 && w >= -1e-6 && u + w <= 1.0 + 1e-6 && r > 0.0).then_some(r)
}
