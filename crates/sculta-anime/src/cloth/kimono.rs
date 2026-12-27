//! A kimono: two crossed fronts with a white collar under them, wide sleeves, a straight wrap to the
//! ankles and a broad sash with its bow. Over a pleated skirt it is what a shrine maiden wears.

use crate::mesh::Far;
use super::{beside, Cut, Fabric, FINE, spot, weave::woven, Bottom, Kind, Piece, Place, Spot, Tailor, Trim, Weave};
use crate::body::Form;
use crate::mesh::{lookup, mix, ramp, smooth, v, Mesh};
use crate::paint::{edge, mix3, times, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// The opening at the neck: how wide it is, how far down it goes in front and behind, and how square.
pub(super) const NECK: [f64; 4] = [0.0560, 0.9030, 0.9440, 1.25];

/// The colour of what is worn under it.
const WHITE: Rgb = [0.985, 0.98, 0.985];

/// Half the angle between the collars, by height.
const INSIDE: [[f64; 2]; 6] = [[0.845, 0.0], [0.862, 4.0], [0.882, 12.0], [0.922, 36.0], [0.944, 60.0], [0.950, 95.0]];

/// Where a sleeve becomes a bag.
const BAG: f64 = 0.24;

impl Tailor<'_> {
    pub(super) fn kimono(&self, out: &mut Vec<Piece>) {
        let o = self.outfit;
        let (base, trim) = (o.top_color, o.trim);
        let maiden = o.bottom == Bottom::Skirt;
        let band = self.band();
        // Over a skirt it is tucked in.
        let low = if maiden { band + 0.003 } else { band - 0.010 };
        let form = self.hung(0.0095 * o.fit, 0.42);
        let end = o.sleeve.clamp(0.55, 0.90);
        let mut m = self.lifted(low, 0.0080 * o.fit, end, &form, &[], false, |t, _| (0.0135 * ramp(-0.12, 0.12, t) + 0.0060 * ramp(0.1, 0.5, t)) * o.fit + 0.0015);
        m.cut(|p| (p.share - low) * 1.5);
        m.cut(|p| end - p.arm);
        m.cut(|p| self.neckline(p.at, NECK[0], NECK[1], NECK[2], NECK[3]));
        m.even_edge(8, |p| p.arm < 0.05 && p.share > 0.80);
        m.hem(0.0036, |p| if p.arm > 0.05 { 0.024 } else { 0.012 });
        let print = self.top_print();
        let folds = self.folds(61, Fabric::COTTON, &Cut { hem: low, loose: 0.42, sleeve: end, ..self.cut() }, &form, [false, maiden, false], base);
        out.push(Piece {
            name: "top",
            mesh: self.top_mesh(&m, false),
            image: Image::paint(FINE, FINE, |u, w| {
                let s = spot(u, w);
                let p = match s {
                    // Between the collars the white cloth under it looks out.
                    Spot::Torso(a, y) if y > 0.845 && a.abs().to_degrees() < lookup(&INSIDE, y)[1] => WHITE,
                    _ => print(s, base),
                };
                folds.on(p, s)
            }),
            double_sided: true,
        });
        let ink = o.ink[0].unwrap_or(beside(base));
        self.crossed(out, &form, low, trim);
        self.bags(out, end, ink);
        if o.bottom == Bottom::Wrap {
            self.wrap(out, ink);
        }
        // The sash is high and broad; a shrine maiden's is the waistband of her skirt.
        if !o.trims.iter().any(|t| t.kind == Kind::Sash) {
            let c = if maiden { o.bottom_color } else { trim };
            self.sash(out, &Trim { kind: Kind::Sash, at: Place::Back, color: c, size: if maiden { 0.8 } else { 1.65 } }, &form);
            if !maiden {
                self.cord_round(out, &form, band + 0.050, beside(c));
            }
        }
    }

    /// What the wrap hangs over.
    pub(super) fn wrap_cover(&self) -> crate::drape::Cover {
        self.fig.skirt_cover(self.band(), 0.0085, [0.015, 0.030, 0.012])
    }

    /// A straight tube, a little narrower at the ankles, the left front over the right.
    fn wrap(&self, out: &mut Vec<Piece>, ink: Rgb) {
        let (f, o) = (self.fig, self.outfit);
        let band = self.band();
        let hem = if o.top_hem > 0.0 { o.top_hem } else { 0.052 };
        let cover = self.wrap_cover();
        let over = |s: f64| mix(-0.30, 0.10, ramp(band, hem, s));
        let (nj, ni) = (17, 64);
        let rows: Vec<Vec<Vec3>> = (0..=nj)
            .map(|j| {
                let s = mix(hem, band + 0.004, f64::from(j) / f64::from(nj));
                let down = ramp(band, hem, s);
                (0..=ni)
                    .map(|i| {
                        // Once round and a hand's breadth more, which lies under the beginning.
                        let t = f64::from(i) / f64::from(ni);
                        let a = over(s) + t * (2.0 * PI + 0.62);
                        let under = smooth((t - 0.86) / 0.10);
                        let fold = 0.0035 * down * (a * 5.0 + 1.0).cos();
                        // The upper front swings out a little at its corner.
                        let corner = ramp(0.10, 0.0, t) * down.powi(3);
                        cover.at(a, f.y(s)) + v(a.sin(), 0.0, a.cos()) * (0.0045 * (1.0 - under) + fold + 0.018 * corner) + Vec3::Y * (0.030 * down * corner)
                    })
                    .collect()
            })
            .collect();
        let mut m = Mesh::grid(&rows, |j, i| [(i as f64 / f64::from(ni)) as f32, (j as f64 / f64::from(nj)) as f32]);
        m.thicken(0.0030);
        self.weigh_skirt(&mut m, band);
        let (base, tall) = (o.top_color, f.y(band) - f.y(hem));
        let folds = super::relief::Hanging::new([0.70, 0.62], Fabric { many: 0.40, ..Fabric::COTTON }, 77, false, base);
        out.push(Piece {
            name: "skirt",
            mesh: m,
            image: Image::paint(FINE, 1024, |u, w| {
                let at = [u * 1.15, w * tall + 5.0];
                let p = woven(o.weave, if o.weave == Weave::Stripes { [at[1], at[0]] } else { at }, base, ink);
                let turn = u * 6.9 * 5.0 + 1.0;
                let p = folds.on(p, u, w, [0.75 * turn.cos() * ramp(0.95, 0.3, w), 0.5 * turn.sin() * ramp(0.95, 0.3, w)]);
                mix3(p, times(base, 0.45), 0.75 * edge(u * 1.15 - 0.0030, 0.0015))
            }),
            double_sided: true,
        });
    }

    /// The collar: a band down each front, the left one over the right, and a white one inside.
    fn crossed(&self, out: &mut Vec<Piece>, form: &Form, low: f64, c: Rgb) {
        let f = self.fig;
        // From the nape over the shoulder to the other side of the sash: angle and height.
        let way = |t: f64, inner: f64| -> [f64; 2] {
            const LINE: [[f64; 2]; 8] = [[180.0, 0.9500], [140.0, 0.9500], [104.0, 0.9490], [72.0, 0.9440], [46.0, 0.9220], [22.0, 0.8820], [-6.0, 0.8260], [-34.0, 0.7560]];
            let p = crate::mesh::spline(&LINE, t * 7.0);
            [(p[0] - inner * 6.0).to_radians(), p[1] + inner * 0.010 * ramp(0.75, 0.35, t) + inner * 0.004]
        };
        let mut lay = |side: f64, from: f64, to: f64, off: f64, c: Rgb, until: f64| {
            let rows: Vec<Vec<Vec3>> = (0..=4)
                .map(|j| {
                    let k = f64::from(j) / 4.0;
                    (0..=48)
                        .map(|i| {
                            let [a, s] = way(f64::from(i) / 48.0 * until, mix(from, to, k));
                            form.off(a * side, f.y(s.max(low)), (off + 0.0022 * (PI * k).sin()) * ramp(0.768, 0.796, s))
                        })
                        .collect()
                })
                .collect();
            let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 48.0, j as f32 / 4.0]);
            if side < 0.0 {
                m.quads.iter_mut().for_each(|q| q.reverse());
            }
            m.thicken(0.0022);
            self.weigh(&mut m);
            let ink = times(c, 0.5);
            out.push(Piece { name: "collar", mesh: m, image: Image::paint(16, 128, move |_, w| mix3(c, ink, 0.55 * edge((w - 0.10).abs().min((w - 0.92).abs()) - 0.010, 0.02))), double_sided: true });
        };
        // The right front lies below, and goes under the left one where they meet.
        for (side, off) in [(-1.0, 0.0036), (1.0, 0.0068)] {
            lay(side, 1.55, 2.55, off, WHITE, 0.80);
            lay(side, -0.25, 1.75, off + 0.0017, c, if side < 0.0 { 0.815 } else { 1.0 });
        }
    }

    /// Wide sleeves: a bag that hangs from the arm. It is cut to the back, so that it falls beside the
    /// body and not into it when the arms are down.
    fn bags(&self, out: &mut Vec<Piece>, end: f64, ink: Rgb) {
        let (f, o) = (self.fig, self.outfit);
        let long = f.g(0.135) * o.puff.clamp(0.2, 1.6);
        let (base, lining) = (o.top_color, mix3(o.trim, [1.0; 3], 0.30));
        const N: usize = 28;
        // Down and back in the pose it is built in.
        let hang = v(0.0, -0.42, -0.91);
        let across = v(0.0, 0.91, -0.42);
        let ring = |t: f64, less: f64| -> Vec<Vec3> {
            let x = ramp(BAG, BAG + 0.10, t);
            let axis = f.arm(t, 0.0, 0.0).lerp(f.arm(t, 0.5 * crate::body::LIMB as f64, 0.0), 0.5);
            let thick = f.g(0.0235) - less;
            // Round corners at its end.
            let deep = long * x * (1.0 - 0.28 * ramp(end - 0.10, end + 0.02, t).powi(2)) - less;
            (0..N)
                .map(|k| {
                    let (s, c) = (k as f64 / N as f64 * 2.0 * PI).sin_cos();
                    let along = if c > 0.0 { thick + deep * c.raised(0.55) } else { thick * -(-c).raised(0.9) };
                    axis + hang * along + across * (thick * s * mix(1.0, 0.62, c.max(0.0) * x))
                })
                .collect()
        };
        let mut m = Mesh::default();
        let mut last: Option<Vec<u32>> = None;
        // Outside to its end, then all the way back in, so that nothing but lining is seen in it.
        let rows = (0..=12).map(|i| (mix(BAG, end + 0.012, f64::from(i) / 12.0), 0.0, 0.0)).chain([(end + 0.010, 0.0035, 1.0), (end - 0.10, 0.0045, 1.0), (end - 0.22, 0.0055, 1.0), (end - 0.34, 0.0060, 1.0), (BAG + 0.02, 0.0065, 1.0)]);
        for (t, less, inside) in rows {
            let ids: Vec<u32> = ring(t, less).into_iter().enumerate().map(|(k, p)| m.vert(p, [(0.5 * ((t - BAG) / (end - BAG)) as f32).clamp(0.0, 0.49) + 0.5 * inside, (k as f64 / N as f64) as f32])).collect();
            if let Some(l) = last {
                m.stitch(&ids, &l, true);
            }
            last = Some(ids);
        }
        // Both have the same picture, not one mirrored: its other half is the lining.
        m.append(&m.mirrored());
        // It goes with the arm it lies on, and what hangs below stays with the upper arm when the
        // elbow bends.
        let joint = f.shoulder();
        let id = |n: String| self.bones.iter().position(|b| b.name == n).expect("bone") as u8;
        m.paint_skin(|p| {
            let side = if p.x < 0.0 { "right" } else { "left" };
            let deep = ((p.y - joint.y) * hang.y + (p.z - joint.z) * hang.z - f.g(0.026)).max(0.0) / long;
            let low = ramp(0.36, 0.66, (p.x.abs() - joint.x) / f.arm_length()) * (1.0 - 0.88 * ramp(0.0, 0.75, deep));
            crate::body::pack(vec![(id(format!("{side}UpperArm")), 1.0 - low), (id(format!("{side}LowerArm")), low)])
        });
        let folds = super::relief::Hanging::new([0.24, 0.16], Fabric { many: 0.6, ..Fabric::COTTON }, 79, false, base);
        out.push(Piece {
            name: "sleeves",
            mesh: m,
            image: Image::paint(1024, 512, |u, w| {
                if u >= 0.5 {
                    return lining;
                }
                let round = (w * 2.0 * PI).cos();
                let at = [u * 0.62 + 1.0, round * 0.5 * (long + 0.05) + if w > 0.5 { 0.9 } else { 0.0 }];
                // Stripes run along the arm, as they do on the sleeve it hangs from.
                let p = woven(o.weave, at, base, ink);
                let turn = round * 7.0 + u * 8.0;
                let much = ramp(0.05, 0.2, u) * ramp(-0.4, 0.4, round);
                let p = folds.on(p, 2.0 * u, 0.5 - 0.5 * round, [-turn.sin() * much, 0.5 * turn.cos() * much]);
                mix3(p, lining, edge(0.4965 - u, 0.004))
            }),
            double_sided: true,
        });
    }

    /// A cord round the middle of a sash with a knot in front.
    fn cord_round(&self, out: &mut Vec<Piece>, form: &Form, s: f64, c: Rgb) {
        let f = self.fig;
        let y = f.y(s);
        let path: Vec<Vec3> = (0..=44).map(|i| { let a = f64::from(i) / 44.0 * 2.0 * PI; form.at(a, y) + v(a.sin(), 0.0, a.cos()) * 0.0112 }).collect();
        let mut m = super::cord(&path, |_| 0.0030);
        m.append(&super::bow(form.at(0.0, y) + Vec3::Z * 0.0130, f.g(0.018)));
        self.weigh(&mut m);
        out.push(Piece { name: "cord", mesh: m, image: Image::flat(c), double_sided: true });
    }
}
