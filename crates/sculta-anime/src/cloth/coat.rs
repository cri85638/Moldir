//! What a travelling mage wears: a long hooded coat, open in front, with a buttoned flap across the
//! chest, a dark tabard under it that ends in a point, a belt low on the hips and straps wound round
//! tall boots. All of it is cut from the net of the body like the other clothes.

use crate::mesh::Far;
use super::{shade_of, spot, Coat, Long, Piece, Spot, Tailor, FALL, FINE};
use crate::body::{Form, LIMB};
use crate::drape::Cover;
use crate::mesh::{mix, ramp, v, Mesh};
use crate::paint::{edge, hex, mix3, times, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

const LIGHT: Rgb = [0.933, 0.902, 0.855];

/// A skirt that goes on where a form ends.
pub(super) struct Hang {
    pub(super) cover: Cover,
    /// Where it begins to fall, and where it ends.
    from: f64,
    hem: f64,
    /// Depth of its folds at the hem in metres.
    deep: f64,
}

impl Tailor<'_> {
    /// Cloth over the torso with `ease` room, hanging straight from chest and shoulder blades.
    pub(super) fn hung(&self, ease: f64, loose: f64) -> Form {
        let f = self.fig;
        let mut form = f.torso(ease);
        for r in form.0.iter_mut().filter(|r| f.share(r[0]) > 0.945) {
            (r[1], r[2], r[3]) = (r[1] - 0.5 * ease, r[2] - 0.5 * ease, r[3] + 0.5 * ease);
        }
        let s = f.skinned();
        let span = [f.y(0.640), f.y(0.925)];
        let cover = s.skin.clone().each(|a, y, r| mix(r, s.band.far(a, y), 0.5 + 0.5 * loose) + ease).taut(span, |_| [loose, 0.030]).even(12, [f.y(0.620), f.y(0.925)]);
        form.covered(cover)
    }

    /// The skirt below such a form; `flare` is how much it opens for every metre in front, at the
    /// sides and behind.
    pub(super) fn hang(&self, form: &Form, hem: f64, flare: [f64; 3], deep: f64) -> Hang { self.hang_from(form, FALL, hem, flare, deep) }

    fn hang_from(&self, form: &Form, start: f64, hem: f64, flare: [f64; 3], deep: f64) -> Hang {
        let f = self.fig;
        let cover = form.4.as_deref().expect("a cover").clone();
        let from = f.y(start + 0.012);
        let cover = cover
            .fallen(from, |a, y| {
                let (sn, c) = a.sin_cos();
                (flare[1] * sn * sn + if c > 0.0 { flare[0] } else { flare[2] } * c * c) * ramp(from, from - 0.10, y)
            })
            .even(8, [f.y(0.03), from]);
        Hang { cover, from: start, hem, deep }
    }

    fn at(&self, h: &Hang, a: f64, s: f64, off: f64) -> Vec3 {
        let f = self.fig;
        let down = ((h.from - s) / (h.from - h.hem)).clamp(0.0, 1.0);
        let wave = (a * 7.0 + 0.8 * (a * 3.0 + 0.6).sin()).cos();
        h.cover.at(a, f.y(s)) + v(a.sin(), 0.0, a.cos()) * (off + h.deep * down * wave)
    }

    /// A dark close tunic with a band collar; its skirt is short at the sides and pointed in front.
    pub(super) fn tabard(&self, out: &mut Vec<Piece>) {
        let (f, o) = (self.fig, self.outfit);
        let (base, line) = (o.top_color, o.trim);
        // The waistband lies under it.
        for p in out.iter_mut().filter(|p| p.name == "trousers") {
            let g = &mut p.mesh;
            g.quads.retain(|q| q.iter().all(|i| g.pos[*i as usize].y < f.y(0.640)));
        }
        let form = self.hung(0.0060 * o.fit, 0.45);
        let end = o.sleeve;
        let mut m = self.lifted(0.645, 0.0060 * o.fit, end, &form, &[], false, |t, _| 0.0080 * o.fit * ramp(-0.12, 0.12, t) + 0.0015);
        m.cut(|p| (p.share - 0.645) * 1.5);
        m.cut(|p| end - p.arm);
        self.collar_up(&mut m, &form, 0.966, false, &|_| 0.0);
        m.hem(0.0032, |p| if p.arm > 0.05 { 0.030 } else { 0.012 });
        let folds = self.top_of(self.fabric(0));
        out.push(Piece { name: "top", mesh: self.top_mesh(&m, false), image: Image::paint(FINE, FINE, |u, w| { let s = spot(u, w); folds.on(base, s) }), double_sided: true });
        let long = if o.top_hem > 0.0 { o.top_hem } else { 0.372 };
        let hem = |a: f64| long + 0.115 * (a.abs() / 0.85).min(1.0) - 0.03 * ramp(1.6, PI, a.abs());
        let top = FALL + 0.010;
        let h = self.hang(&form, long, [0.05, 0.06, 0.05], 0.0010);
        let (nj, ni) = (16, 80);
        let rows: Vec<Vec<Vec3>> = (0..=nj)
            .map(|j| (0..=ni).map(|i| { let a = mix(-PI, PI, f64::from(i) / f64::from(ni)); self.at(&h, a, mix(hem(a), top, f64::from(j) / f64::from(nj)), 0.0012) }).collect())
            .collect();
        let mut m = Mesh::grid(&rows, |j, i| [(i as f64 / f64::from(ni)) as f32, (j as f64 / f64::from(nj)) as f32]);
        m.thicken(0.003);
        self.weigh_skirt(&mut m, top);
        let folds = self.flat_of(self.fabric(0), [0.55, (top - long).max(0.1)]);
        let image = Image::paint(FINE, 1024, |u, w| {
            let a = (u - 0.5) * 2.0 * PI;
            let up = w * (top - hem(a));
            let p = mix3(folds.on(base), line, edge((up - 0.034).abs() - 0.0062, 0.0015) * edge(0.075 - a.abs(), 0.01));
            // A diamond where the two lines would meet.
            mix3(p, line, edge(a.abs() / 0.050 + (up - 0.036).abs() / 0.021 - 1.0, 0.06))
        });
        out.push(Piece { name: "skirt", mesh: m, image, double_sided: true });
        // A light band collar with a brown edge and tab.
        let neck = f.torso(0.0050);
        let rows: Vec<Vec<[f64; 2]>> = (0..=5).map(|j| (0..=40).map(|i| [mix(-PI, PI, f64::from(i) / 40.0), mix(0.957, 0.990, f64::from(j) / 5.0)]).collect()).collect();
        let mut collar = self.drape(&neck, &rows, |_, j| 0.0025 + 0.0035 * j);
        self.steady(&mut collar);
        let brown = hex(0x8a6238);
        out.push(Piece {
            name: "collar",
            mesh: collar,
            image: Image::paint(512, 64, |u, w| {
                let tab = edge((u - 0.5).abs() - 0.030, 0.004);
                mix3(mix3(LIGHT, brown, edge(0.72 - w, 0.05).max(tab)), times(brown, 0.45), edge(((u - 0.5).abs() - 0.031).abs() - 0.003, 0.004))
            }),
            double_sided: true,
        });
    }

    /// Bones by place, but stiff across the shoulders whatever the arms do.
    pub(super) fn steady(&self, m: &mut Mesh) {
        m.paint_skin(|p| self.fig.skin_at(self.bones, v(p.x * 0.35, p.y, p.z)));
    }

    /// A light garment falls from the chest in one piece, a coat from the hips.
    fn falls_from(kind: Long) -> f64 { if kind == Long::Hooded { FALL } else { 0.792 } }

    fn coat_hang(&self, k: &Coat) -> (Form, Hang) {
        let form = self.hung(0.0190 * k.fit, 0.70);
        let hang = self.hang_from(&form, Self::falls_from(k.kind), k.hem, [0.085, 0.120, 0.120].map(|w| w * k.flare), 0.0050 * k.flare);
        (form, hang)
    }

    /// Draws what is worn under a garment in behind its form, as far as `much` says, 0 to 1.
    pub(super) fn tuck(g: &mut Mesh, form: &Form, much: impl Fn(Vec3) -> f64) {
        let far = |q: Vec3| q.x.hypot(q.z);
        for p in &mut g.pos {
            let over = far(*p) - (far(form.at(form.way(v(p.x.abs(), p.y, p.z)), p.y)) - 0.0065);
            let k = 1.0 - over.max(0.0) * much(*p) / far(*p).max(1e-6);
            (p.x, p.z) = (p.x * k, p.z * k);
        }
    }

    pub(super) fn coat(&self, out: &mut Vec<Piece>) {
        let Some(k) = &self.outfit.coat else { return };
        let f = self.fig;
        let (form, hang) = self.coat_hang(k);
        let (base, trim) = (k.color, k.trim);
        let ink = times(base, 0.42);
        // Open at the throat, closed on the chest, open again from there to the hem.
        let hem = k.hem;
        let kind = k.kind;
        let fall = Self::falls_from(kind);
        let open = move |s: f64| if kind == Long::Robe { mix(0.50, 0.62, ramp(0.90, hem, s)) } else if kind != Long::Hooded { if s > 0.870 { super::Tailor::v_open(s, if kind == Long::Kaftan { 0.868 } else { 0.905 }, 0.952, if kind == Long::Kaftan { 30.0 } else { 24.0 }) } else { 0.0 } } else if s > 0.90 { 0.42 * ramp(0.905, 0.950, s) } else if s > fall { 0.36 * ((0.812 - s) / (0.812 - fall)).max(0.0) } else { mix(0.36, 0.60, (fall - s) / (fall - hem)) };
        // Under it only the neck of a top is seen and what lies in the opening. The rest would push through,
        // so it goes, and the edge of what stays is tucked in behind the coat.
        let way = |p: Vec3| form.way(v(p.x.abs(), p.y, p.z));
        let past = |p: Vec3| way(p) - open(f.share(p.y));
        let seen = |p: Vec3| if p.y > f.y(0.945) { p.x.abs() < f.g(mix(0.030, 0.062, ramp(0.950, 0.972, f.share(p.y)))) } else { p.z > 0.0 && past(p) < 0.20 };
        for p in out.iter_mut().filter(|p| matches!(p.name, "top" | "shirt" | "border" | "lapel" | "buttons" | "ribbon" | "tie")) {
            let g = &mut p.mesh;
            g.quads.retain(|q| q.iter().all(|i| seen(g.pos[*i as usize])));
            Self::tuck(g, &form, |p| ramp(-0.14, 0.0, past(p)) * ramp(0.955, 0.930, f.share(p.y)));
        }
        // So is a waistband, where the lower edge of the coat's trunk lies on it.
        let inner = self.hung(0.0190 * k.fit - 0.0070, 0.70);
        for g in out.iter_mut().filter(|p| matches!(p.name, "trousers" | "skirt")).map(|p| &mut p.mesh) {
            Self::tuck(g, &inner, |p| ramp(-0.10, 0.0, past(p)) * ramp(fall - 0.045, fall - 0.015, f.share(p.y)));
        }
        // The tips of a collar stay under the hood.
        for g in out.iter_mut().filter(|p| p.name == "collar").map(|p| &mut p.mesh) {
            let low = f.y(0.9285);
            g.quads.retain(|q| q.iter().any(|i| g.pos[*i as usize].y > low));
            // Cut off along a line, not from square to square.
            g.pos.iter_mut().for_each(|p| p.y = p.y.max(low));
        }
        // A wide skirt is held together by it: its pleats draw in as a whole, or they would fall into one.
        for g in out.iter_mut().filter(|p| p.name == "skirt").map(|p| &mut p.mesh) {
            let old: Vec<[f64; 3]> = g.pos.iter().map(|p| [p.x.atan2(p.z), p.y, p.x.hypot(p.z)]).collect();
            for (p, o) in g.pos.iter_mut().zip(&old) {
                let near = |q: &&[f64; 3]| (q[1] - o[1]).abs() < 0.016 && ((q[0] - o[0] + 3.0 * PI).rem_euclid(2.0 * PI) - PI).abs() < 0.20;
                let most = old.iter().filter(near).map(|q| q[2]).fold(o[2], f64::max);
                let s = f.share(p.y);
                let q = self.at(&hang, o[0], s.clamp(hem, fall), 0.0);
                let k = mix(1.0, ((q.x.hypot(q.z) - 0.011) / most.max(1e-6)).min(1.0), ramp(fall + 0.02, fall - 0.02, s));
                (p.x, p.z) = (p.x * k, p.z * k);
            }
            g.smooth_normals();
        }
        // What is sewn on it stands out further than the coat does.
        out.retain(|p| !matches!(p.name, "pocket" | "flaps" | "cords") && !p.mesh.quads.is_empty());
        let seams = move |mut p: Rgb, a: f64| {
            for at in [0.78, 1.22, 2.35] {
                p = mix3(p, ink, 0.75 * edge((a.abs() - at).abs() * 0.15 - 0.0009, 0.0014));
            }
            p
        };
        let (low, end) = (if fall > FALL { fall - 0.001 } else { fall - 0.012 }, match kind { Long::Hooded => 0.80, Long::Robe => 0.66, Long::Kaftan => 0.64, Long::Poncho => 0.46 });
        let sleeve = |t: f64| (0.0190 * ramp(-0.12, 0.12, t) + 0.0110 * ramp(0.30, 0.80, t)) * k.fit + 0.0015;
        // Wide sleeves hang down from the arm.
        let bag = |t: f64, round: Vec3| match kind { Long::Hooded => 0.0, Long::Poncho => 0.020, _ => 0.062 } * ramp(0.10, end, t).raised(0.8) * f.shape.height / 1.65 * (0.18 + 0.82 * (-round.y).max(0.0));
        let mut m = self.lifted(low, 0.0150 * k.fit, end, &form, &[], false, |t, round| sleeve(t) + bag(t, round));
        // Under a bust cloth hangs lower than the skin it was cut from.
        m.cut(|p| if fall > FALL { if p.arm > 0.02 { 1.0 } else { (f.share(p.at.y) - low) * 1.5 } } else { (p.share - low) * 1.5 });
        m.cut(|p| end - p.arm);
        m.cut(|p| self.neckline(p.at, 0.0560, 0.9450, 0.9480, 2.2));
        m.cut(|p| if open(p.share) <= 0.0 || p.skin.x > 0.62 * f.shoulder().x { 1.0 } else { p.way - open(p.share) });
        // Drawn along the chest, the edge of an open front would go in and out with the net of the skin.
        if kind == Long::Robe { m.even_edge(14, |p| p.arm < 0.02 && p.share < 0.930 && p.share > low + 0.016) }
        m.hem(if kind == Long::Hooded { 0.0040 } else { 0.0014 }, |p| if p.arm > 0.05 { 0.020 } else { 0.012 });
        let folds = self.top_of(self.fabric(3));
        let down = m.down();
        let ink_of = k.ink.unwrap_or(super::weave::ink_for(k.weave, base));
        let printed = |t: &Self, s: Spot, p: Rgb| if k.weave == super::Weave::Plain { p } else { match s {
            Spot::Torso(a, y) => super::weave::woven(k.weave, [a * t.fig.g(0.120), super::weave::along(k.weave, down(a, y))], p, ink_of),
            Spot::Sleeve(q, k2, _) => super::weave::woven(k.weave, [k2 * t.fig.g(0.130) + 1.0, -crate::body::even(q) * t.fig.arm_length()], p, ink_of),
            Spot::Lining => p,
        } };
        // A border of the second colour, on a kaftan with a row of golden stitches beside it.
        let bordered = |p: Rgb, d: f64, s: Spot| {
            let along = match s { Spot::Torso(a, y) => a * 0.11 + y * 1.4, Spot::Sleeve(_, _, k) => k * 0.36, Spot::Lining => 0.0 };
            let wide = match kind { Long::Kaftan => 0.0125, Long::Robe => 0.0085, _ => 0.0 };
            let p = if wide > 0.0 { mix3(p, trim, edge(d - wide, 0.0010)) } else { p };
            if kind != Long::Kaftan { return p }
            mix3(p, hex(0xd9a92e), edge((d - 0.0185).abs() - 0.0010, 0.0008) * edge(((along / 0.0075).rem_euclid(1.0) - 0.5).abs() - 0.28, 0.08))
        };
        out.push(Piece {
            name: "coat",
            mesh: self.top_mesh(&m, false),
            image: Image::paint(FINE, FINE, |u, w| {
                let s = spot(u, w);
                let p = printed(self, s, base);
                if kind != Long::Hooded {
                    let d = match s {
                        // From the edge at the neck, or the open front, and from the end of the sleeves.
                        Spot::Torso(a, y) => if kind == Long::Robe || y > 0.868 { (a.abs() - open(y)) * 0.115 } else { (a * 0.115).hypot((0.868 - y) * 1.41) },
                        Spot::Sleeve(t, _, _) => (end - t) * 0.45,
                        Spot::Lining => 1.0,
                    };
                    return folds.on(bordered(p, d, s), s);
                }
                folds.on(match s {
                    Spot::Torso(a, y) => {
                        let p = if y < 0.93 { seams(p, a) } else { p };
                        if y < 0.812 { mix3(p, trim, edge((a.abs() - open(y)) * 0.14 - 0.021, 0.0015)) } else { p }
                    }
                    Spot::Sleeve(t, _, _) => mix3(p, ink, 0.8 * edge((t - 0.035).abs() * 0.3 - 0.0008, 0.0014)),
                    Spot::Lining => p,
                }, s)
            }),
            double_sided: true,
        });
        let (nj, ni) = (18, 80);
        let top = fall + 0.006;
        let rows: Vec<Vec<Vec3>> = (0..=nj)
            .map(|j| {
                let s = mix(hem, top, f64::from(j) / f64::from(nj));
                // What falls from the chest is one with what is above it, and goes over into its fall little by little.
                let own = if fall > FALL { ramp(top - 0.115, top - 0.006, s) } else { 0.0 };
                (0..=ni)
                    .map(|i| {
                        let a = mix(open(s) - 2.0 * PI, -open(s), f64::from(i) / f64::from(ni));
                        let p = self.at(&hang, a, s, 0.0008);
                        if own > 0.0 { p.lerp(form.at(a, f.y(s)) + v(a.sin(), 0.0, a.cos()) * 0.0012, own) } else { p }
                    })
                    .collect()
            })
            .collect();
        let mut m = Mesh::grid(&rows, |j, i| [(i as f64 / f64::from(ni)) as f32, (0.5 + 0.5 * j as f64 / f64::from(nj)) as f32]);
        let n = m.uv.len();
        m.thicken(0.005);
        // The inside has its own colour in the lower half of the picture.
        m.uv[n..].iter_mut().for_each(|u| u[1] = 0.25);
        self.weigh_skirt(&mut m, top.min(FALL + 0.006));
        if fall > FALL {
            // Above the hips it goes with the trunk.
            for (s, p) in m.skin.iter_mut().zip(&m.pos).filter(|(_, p)| p.y > f.y(FALL - 0.010)) {
                let own = ramp(FALL - 0.010, FALL + 0.050, f.share(p.y));
                let all: Vec<(u8, f64)> = s.iter().map(|e| (e.0, f64::from(e.1) * (1.0 - own))).chain(f.skin_at(self.bones, *p).iter().map(|e| (e.0, f64::from(e.1) * own))).collect();
                let mut one: Vec<(u8, f64)> = Vec::new();
                for (b, w) in all { match one.iter_mut().find(|e| e.0 == b) { Some(e) => e.1 += w, None => one.push((b, w)) } }
                *s = crate::body::pack(one);
            }
        }
        let lining = if kind == Long::Hooded { mix3(times(base, 0.52), trim, 0.10) } else { times(base, 0.86) };
        let round = 2.0 * PI * f.g(0.128);
        let folds = self.flat_of(self.fabric(3), [0.62, (top - hem).max(0.1)]).laid(super::Lay::Halves);
        out.push(Piece {
            name: "coat_skirt",
            mesh: m,
            image: Image::paint(FINE, 1024, |u, w| {
                if w < 0.49 {
                    return lining;
                }
                let s = mix(hem, top, (w - 0.5) * 2.0);
                let a = mix(open(s), PI, 1.0 - (2.0 * u - 1.0).abs());
                let r = mix(0.145, 0.225, ((fall - s) / (fall - hem)).max(0.0));
                if kind != Long::Hooded {
                    let y = f.y(s);
                    let p = if k.weave == super::Weave::Plain { base } else { super::weave::woven(k.weave, [(u - 0.5) * round, y], base, ink_of) };
                    let low = y - f.y(hem);
                    let d = if kind == Long::Robe { low.min((a - open(s)) * r) } else { low };
                    return folds.on(bordered(p, d, Spot::Torso(u * round / 0.11, 0.0)));
                }
                mix3(folds.on(seams(base, a)), trim, edge((a - open(s)) * r - 0.023, 0.0015))
            }),
            double_sided: true,
        });
        if kind == Long::Kaftan { self.laces(out, &form, trim) }
        if kind == Long::Poncho { self.cowl(out, k); self.big_pocket(out, &form.clone().covered(hang.cover.clone()), base) }
        if kind != Long::Hooded { return }
        // Wide turned-back cuffs with a light edge.
        let mut m = Mesh::default();
        let mut last: Option<Vec<u32>> = None;
        for (i, (t, more)) in [(0.70, 0.0), (0.705, 0.0105), (0.727, 0.0120), (0.732, 0.0100), (0.82, 0.0110), (0.950, 0.0130), (0.953, 0.0085), (0.79, 0.0040)].into_iter().enumerate() {
            let row: Vec<u32> = (0..LIMB)
                .map(|q| {
                    let mut p = f.arm(t, q as f64, sleeve(t) + more);
                    p.y -= 0.005;
                    m.vert(p, [q as f32 / LIMB as f32, ((i as f64 + 0.5) / 8.0) as f32])
                })
                .collect();
            if let Some(l) = last {
                m.stitch(&l, &row, true);
            }
            last = Some(row);
        }
        m.close_rings(1.0);
        let mut m = m.both_sides();
        self.weigh(&mut m);
        out.push(Piece { name: "cuffs", mesh: m, image: Image::paint(64, 256, |_, w| if w < 0.375 { LIGHT } else { trim }), double_sided: true });
        self.cowl(out, k);
        if k.flap {
            self.flap(out, &form, base, trim);
        }
    }

    /// Two short cords that hang where the neck of a kaftan ends.
    fn laces(&self, out: &mut Vec<Piece>, form: &Form, c: Rgb) {
        let f = self.fig;
        let mut m = Mesh::default();
        for side in [1.0, -1.0] {
            let p: Vec<Vec3> = (0..=8).map(|i| { let t = f64::from(i) / 8.0; form.off(side * (0.01 + 0.07 * t), f.y(0.867) - (0.075 + 0.010 * side) * t, 0.0040 + 0.003 * (PI * t).sin()) }).collect();
            m.append(&super::cord(&p, |t| if t > 0.94 { 0.0034 } else { 0.0019 }));
        }
        m.smooth_normals();
        self.weigh(&mut m);
        out.push(Piece { name: "cords", mesh: m, image: Image::flat(c), double_sided: true });
    }

    /// A pocket for both hands.
    fn big_pocket(&self, out: &mut Vec<Piece>, form: &Form, c: Rgb) {
        let f = self.fig;
        let rows: Vec<Vec<[f64; 2]>> = (0..=6).map(|j| { let t = f64::from(j) / 6.0; let s = mix(0.690, 0.752, t); (0..=14).map(|i| [form.angle(f.g(0.075) * mix(1.0, 0.72, t), f.y(s)) * (f64::from(i) / 7.0 - 1.0), s]).collect() }).collect();
        let dark = shade_of(c);
        out.push(Piece { name: "pocket", mesh: self.drape(form, &rows, |_, j| 0.0026 + 0.0030 * (PI * j).sin()), image: Image::paint(256, 128, |u, w| mix3(c, dark, 0.8 * edge(((u - 0.5).abs() - 0.47).abs().min((w - 0.05).abs()).min((w - 0.94).abs()) - 0.008, 0.012))), double_sided: true });
    }

    /// A full hood lying round the shoulders; its halves meet in a V at the throat.
    fn cowl(&self, out: &mut Vec<Piece>, k: &Coat) {
        let f = self.fig;
        let n = 40;
        let rings: Vec<Vec<Vec3>> = (0..=n)
            .map(|i| {
                let a = mix(-176.0, 176.0, f64::from(i) / f64::from(n)).to_radians();
                // `a` runs round the back: 0 is the nape.
                let (around, back) = (PI + a, 0.5 + 0.5 * a.cos());
                let (sn, cs) = around.sin_cos();
                let grow = mix(1.0, 1.16, f.male);
                // In front it dips to the point of the V.
                let y = f.y(mix(0.944, 0.968, ramp(0.0, 0.5, back))) - f.g(0.022) * ramp(0.16, 0.0, back);
                let c0 = v(f.g(0.057 * grow) * sn, y, f.g(-0.031) + f.g(if cs > 0.0 { 0.045 } else { 0.042 }) * cs);
                let out_dir = v(sn, 0.0, cs);
                let (wide, tall) = (f.g(mix(0.0190, 0.0390, back.raised(1.3))), f.g(mix(0.0190, 0.0370, back)));
                let mid = c0 + out_dir * (wide * mix(0.35, 0.80, back));
                (0..14)
                    .map(|k| {
                        let (s, q) = (f64::from(k) / 14.0 * 2.0 * PI).sin_cos();
                        // The bottom of the hood sags into a soft point behind.
                        let sag = f.g(0.055) * back.powi(5) * (-s).max(0.0);
                        mid + out_dir * (q * wide) + Vec3::Y * (s * tall - sag)
                    })
                    .collect()
            })
            .collect();
        let mut hood = crate::mesh::tube(&rings, |u, j| [u as f32, j as f32 / n as f32], true, true);
        hood.quads.iter_mut().for_each(|q| if q[2] == q[3] { q.swap(0, 1) } else { q.reverse() });
        self.steady(&mut hood);
        let image = Image::paint(256, 64, |u, _| mix3(k.color, k.trim, ramp(0.27, 0.285, u) * (1.0 - ramp(0.57, 0.585, u))));
        out.push(Piece { name: "hood", mesh: hood, image, double_sided: true });
    }

    /// A framed flap over the chest with a button on each side and two tabs below it.
    fn flap(&self, out: &mut Vec<Piece>, form: &Form, base: Rgb, trim: Rgb) {
        let f = self.fig;
        let patch = |x: [f64; 2], y: [f64; 2], off: f64| {
            let rows: Vec<Vec<[f64; 2]>> = (0..=6)
                .map(|j| {
                    let s = mix(y[0], y[1], f64::from(j) / 6.0);
                    (0..=20).map(|i| [form.angle(f.g(mix(x[0], x[1], f64::from(i) / 20.0)), f.y(s)), s]).collect()
                })
                .collect();
            let mut m = self.drape(form, &rows, |_, _| off);
            self.steady(&mut m);
            m
        };
        // A frame with round corners.
        let frame = |wide: f64, tall: f64, edge_w: f64| {
            Image::paint(512, 256, move |u, w| {
                let r = 0.010;
                let (x, y) = (((u - 0.5).abs() - 0.5) * wide + edge_w + r, ((w - 0.5).abs() - 0.5) * tall + edge_w + r);
                let d = x.max(0.0).far(y.max(0.0)) + x.max(y).min(0.0) - r;
                mix3(trim, base, edge(d, 0.0015))
            })
        };
        for s in [1.0, -1.0] {
            let side = |a: f64, b: f64| if s > 0.0 { [a, b] } else { [-b, -a] };
            out.push(Piece { name: "flap_tab", mesh: patch(side(0.016, 0.070), [0.790, 0.842], 0.0060), image: frame(0.079, 0.050, 0.011), double_sided: true });
            out.push(Piece { name: "flap_strap", mesh: patch(side(0.056, 0.066), [0.897, 0.942], 0.0050), image: Image::flat(trim), double_sided: true });
        }
        out.push(Piece { name: "flap", mesh: patch([-0.076, 0.076], [0.818, 0.907], 0.0110), image: frame(0.222, 0.108, 0.0135), double_sided: true });
        let mut m = Mesh::default();
        for x in [-0.040, 0.040] {
            let y = f.y(0.864);
            let a = form.angle(f.g(x), y);
            let at = form.off(a, y, 0.011);
            let face = (at - form.at(a, y)).normalized();
            let side = Vec3::Y.cross(face).normalized();
            let up = face.cross(side);
            let rings: Vec<Vec<Vec3>> = [(0.0165, 0.0), (0.0175, 0.004), (0.0150, 0.0085), (0.0080, 0.0105)]
                .iter()
                .map(|(r, h)| (0..20).map(|q| { let (s, c) = (f64::from(q) / 20.0 * 2.0 * PI).sin_cos(); at + side * (c * r) + up * (s * r) + face * *h }).collect())
                .collect();
            m.append(&crate::mesh::tube(&rings, |_, _| [0.5, 0.5], true, true));
        }
        self.steady(&mut m);
        out.push(Piece { name: "buttons", mesh: m, image: Image::flat(times(trim, 0.8)), double_sided: false });
    }

    /// A belt lying low on the hips, over the coat if there is one, tied so that its end hangs down.
    pub(super) fn hip_belt(&self, out: &mut Vec<Piece>) {
        let o = self.outfit;
        let Some(c) = o.belt else { return };
        let f = self.fig;
        let (form, hang) = match &o.coat {
            Some(k) => self.coat_hang(k),
            None => { let form = self.hung(0.0160, 0.45); let h = self.hang(&form, 0.38, [0.05, 0.06, 0.05], 0.0); (form, h) }
        };
        let ink = times(c, 0.5);
        // Lower in front, a little higher on the left hip.
        let mid = |a: f64| 0.676 - 0.026 * (0.5 + 0.5 * a.cos()).powi(3) + 0.007 * a.sin();
        let rows: Vec<Vec<Vec3>> = (0..=4)
            .map(|j| (0..=80).map(|i| { let a = mix(-PI, PI, f64::from(i) / 80.0); self.at(&hang, a, mid(a) + mix(-0.0130, 0.0130, f64::from(j) / 4.0), 0.0085) }).collect())
            .collect();
        let mut belt = Mesh::grid(&rows, |j, i| [i as f32 / 80.0, j as f32 / 4.0]);
        belt.thicken(0.006);
        self.weigh_skirt(&mut belt, FALL + 0.02);
        let edges = move |w: f64| mix3(c, ink, 0.8 * edge(((w - 0.5).abs() - 0.42).abs() - 0.012, 0.02));
        out.push(Piece { name: "belt", mesh: belt, image: Image::paint(16, 128, |_, w| edges(w)), double_sided: true });
        // The end comes out of a knot; `t` runs down it.
        let strip = |x: [f64; 2], s: [f64; 2], half: [f64; 2], off: f64, n: i32| {
            let rows: Vec<Vec<Vec3>> = (0..=n)
                .map(|j| {
                    let t = 1.0 - f64::from(j) / f64::from(n);
                    let (x, s, half) = (mix(x[0], x[1], t), mix(s[0], s[1], t), mix(half[0], half[1], t));
                    (0..=4).map(|i| self.at(&hang, form.angle(f.g(x) + half * mix(-1.0, 1.0, f64::from(i) / 4.0), f.y(FALL)), s, off)).collect()
                })
                .collect();
            let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 4.0, 1.0 - j as f32 / n as f32]);
            m.thicken(0.005);
            self.weigh_skirt(&mut m, FALL + 0.02);
            m
        };
        let metal = hex(0xb9bcc2);
        out.push(Piece {
            name: "belt_end",
            mesh: strip([-0.004, -0.016], [0.645, 0.405], [0.014, 0.012], 0.013, 16),
            image: Image::paint(64, 512, |u, w| if w > 0.945 { metal } else { edges(u) }),
            double_sided: true,
        });
        out.push(Piece { name: "belt_knot", mesh: strip([0.010, -0.004], [0.666, 0.628], [0.016, 0.022], 0.0180, 6), image: Image::paint(64, 64, |u, _| edges(u)), double_sided: true });
        let at = self.at(&hang, form.angle(f.g(-0.004), f.y(FALL)), 0.646, 0.0185);
        let rings: Vec<Vec<Vec3>> = [(0.0085, 0.0), (0.0080, 0.004), (0.0045, 0.006)].iter().map(|(r, h)| (0..14).map(|q| { let (s, c) = (f64::from(q) / 14.0 * 2.0 * PI).sin_cos(); at + v(c * r, s * r, *h) }).collect()).collect();
        let mut stud = crate::mesh::tube(&rings, |_, _| [0.5, 0.5], true, true);
        self.weigh_skirt(&mut stud, FALL + 0.02);
        out.push(Piece { name: "belt_stud", mesh: stud, image: Image::flat(metal), double_sided: false });
    }

    /// Two loops round each boot that cross in front and behind.
    pub(super) fn straps(&self, out: &mut Vec<Piece>, c: Rgb) {
        let f = self.fig;
        let mut m = Mesh::default();
        for (way, off) in [(1.0, 0.0105), (-1.0, 0.0130)] {
            let rows: Vec<Vec<Vec3>> = (0..=3)
                .map(|j| {
                    (0..=48)
                        .map(|i| {
                            let k = f64::from(i) / 48.0 * LIMB as f64;
                            let turn = (k * 360.0 / LIMB as f64 - 54.0).to_radians();
                            let s = 0.184 + way * 0.080 * turn.sin() + mix(-0.019, 0.019, f64::from(j) / 3.0);
                            // On its own side, or it would hang on both legs.
                            let p = f.stocking(f.y(s), k, off);
                            v(p.x.max(f.g(0.0004)), p.y, p.z)
                        })
                        .collect()
                })
                .collect();
            let mut one = Mesh::grid(&rows, |_, _| [0.5, 0.5]);
            one.thicken(0.004);
            m.append(&one);
        }
        let mut m = m.both_sides();
        self.weigh(&mut m);
        out.push(Piece { name: "straps", mesh: m, image: Image::flat(c), double_sided: true });
    }
}
