//! Clothes after a picture: a neckline of any form, a smooth skirt, and what is drawn on the cloth.

use crate::mesh::Far;
use super::{edge, mix, mix3, ramp, shade_of, spot, times, v, Image, Mesh, Piece, Rgb, Skin, Spot, Tailor, Top, Vec3, PI};
use crate::garment::Point;

/// Which garment something is drawn on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cloth {
    /// Degrees around the body, 0 in front and positive to the character's left; height as a share of
    /// the chin height.
    Top,
    /// Along both arms, 0 at the shoulder to 1 at the wrist; degrees around, 0 outside.
    Sleeves,
    /// As on the top.
    Bottom,
}

/// A flat shape of one colour on a garment. Later ones lie over earlier ones.
#[derive(Debug, Clone)]
pub struct Print {
    pub on: Cloth,
    pub outline: Vec<[f64; 2]>,
    pub color: Rgb,
}

/// Where a neckline runs, seen from the front: sideways as a share of the way to the shoulder joint,
/// and height.
#[derive(Debug, Clone, Default)]
pub struct Neckline(pub Vec<[f64; 2]>);

/// How far down the back is cut out with it.
const BACK: f64 = 0.35;

impl Neckline {
    /// Its height at a place; none beside it, where the cloth lies on the shoulder.
    fn at(&self, x: f64) -> Option<f64> {
        let p = &self.0;
        let i = p.windows(2).position(|w| x <= w[1][0])?;
        Some(mix(p[i][1], p[i + 1][1], ((x - p[i][0]) / (p[i + 1][0] - p[i][0]).max(1e-6)).clamp(0.0, 1.0)))
    }

    /// Distance from the line, above 0 where there is cloth. As a height above it, it would leap where
    /// the line is steep, and the edge would be cut ragged.
    pub(super) fn cloth(&self, p: Vec3, share: f64, joint: Vec3) -> f64 {
        let high = self.0.last().map_or(1.0, |p| p[1]);
        // Behind, the same form, much flatter.
        let back = ramp(joint.z + 0.010, joint.z - 0.020, p.z);
        let line = Self(self.0.iter().map(|q| [q[0], mix(q[1], high - (high - q[1]) * BACK, back)]).collect());
        let x = p.x.abs() / joint.x;
        let inside = line.at(x).is_none_or(|y| share < y);
        // One share of the height in metres, against the way to the shoulder.
        let q = |c: [f64; 2]| [(c[0] - x) * joint.x, c[1] - share];
        let far = line.0.windows(2).map(|w| {
            let (a, b) = (q(w[0]), q(w[1]));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = (-(a[0] * dx + a[1] * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
            (a[0] + dx * t).far(a[1] + dy * t)
        }).fold(1.0, f64::min);
        if inside { far } else { -far }
    }
}

impl<'a> Tailor<'a> {
    /// The neckline as it is worn: only so low, and higher on whoever is no grown-up.
    pub(super) fn worn_neck(&self) -> Option<Neckline> {
        // The round neck of every T-shirt.
        let usual = (self.outfit.top == Top::TShirt).then(|| Neckline(vec![[0.0, 0.931], [0.20, 0.934], [0.36, 0.943], [0.47, 0.958], [0.51, 0.985]]));
        let n = self.outfit.neckline.as_ref().filter(|n| n.0.len() > 1 && matches!(self.outfit.top, Top::Plain | Top::TShirt)).or(usual.as_ref())?;
        let low = if self.fig.whole() { 0.845 } else { 0.885 };
        // A strap is left on the shoulder.
        let end = n.0[n.0.len() - 1][0];
        let k = if self.outfit.sleeve > 0.0 { 1.0 } else { (0.60 / end.max(1e-6)).min(1.0) };
        Some(Neckline(n.0.iter().map(|p| [p[0] * k, p[1].max(low)]).collect()))
    }

    /// Whether skin shows at the neck of a top with a neckline of its own.
    pub(super) fn bare_neck(&self, p: Vec3) -> Option<bool> {
        let n = self.worn_neck()?;
        let share = self.fig.share(p.y);
        Some(share > 0.78 && n.cloth(p, share, self.fig.shoulder()) < if self.fig.whole() { 0.003 } else { 0.016 })
    }

    /// Cuts the neckline into a top.
    /// How high a top with a neckline goes up the slope of the neck; a T-shirt lies closer to it.
    pub(super) fn neck_top(&self) -> f64 {
        if self.outfit.top == Top::TShirt && self.outfit.neckline.is_none() { 0.964 } else { 0.956 }
    }

    pub(super) fn cut_neck(&self, m: &mut crate::garment::Cloth, n: &Neckline) {
        let joint = self.fig.shoulder();
        // Without sleeves the strap goes over the shoulder, which rises higher there than where the neck ends.
        let strap = if self.outfit.sleeve > 0.0 { f64::MAX } else { n.0.last().map_or(f64::MAX, |p| p[0]) };
        // Where the cloth lies now, not the skin below it: seen from the front the edge is one line.
        m.cut(|p: &Point| {
            let share = self.fig.share(p.at.y);
            // It ends below the neck, not on its slope, and the two edges meet in a curve, not in a tip.
            if share < 0.80 { 1.0 } else { let (a, b) = (n.cloth(p.at, share, joint), self.neck_top() - share + 0.4 * ramp(0.0, 0.05, p.arm).max(ramp(strap - 0.14, strap - 0.02, p.at.x / joint.x))); a.min(b) - (0.013 - (a - b).abs()).max(0.0).powi(2) / 0.052 }
        });
        m.even_edge(10, |p| p.arm < 0.03 && self.fig.share(p.at.y) > 0.82);
    }

    /// How far along the arm a top without sleeves reaches at a height: in over the shoulder, and out
    /// to the seam under the arm.
    pub(super) fn armhole(&self, y: f64) -> f64 {
        let joint = self.fig.shoulder();
        let up = (y - joint.y) / self.fig.g(0.030);
        mix(0.010, -0.085, ramp(-2.2, 1.0, up)) + 0.6 * ramp(0.850, 0.825, self.fig.share(y))
    }

    /// How much the skin gives way under the cloth beside an armhole: little by little, or it would
    /// fold there.
    pub fn beside_the_arm(&self, p: Vec3) -> f64 {
        let f = self.fig;
        if self.outfit.sleeve > 0.0 || f.share(p.y) < 0.80 {
            return 1.0;
        }
        ramp(0.0, -0.012, self.past_the_armhole(p))
    }

    /// How far along the arm a place lies beyond where the skin has to be whole: a little way under
    /// the cloth, more of it up on the shoulder, where the strap stands off when the arm hangs.
    pub(super) fn past_the_armhole(&self, p: Vec3) -> f64 {
        let f = self.fig;
        (p.x.abs() - f.shoulder().x) / f.arm_length() - self.armhole(p.y) + mix(0.018, 0.11, ramp(0.885, 0.910, f.share(p.y)))
    }

    /// Paints what is drawn on the clothes over their own drawing, whose folds and seams stay.
    pub(super) fn printed(&self, out: &mut [Piece]) {
        let o = self.outfit;
        if o.prints.is_empty() {
            return;
        }
        for piece in out {
            let (base, on): (Rgb, &[Cloth]) = match piece.name {
                "top" if !matches!(o.top, Top::Tunic | Top::Gown | Top::Tabard) => (o.top_color, &[Cloth::Top, Cloth::Sleeves]),
                "skirt" if o.smooth => (o.bottom_color, &[Cloth::Bottom]),
                "trousers" => (o.bottom_color, &[Cloth::Bottom]),
                _ => continue,
            };
            let mine: Vec<(&Print, [f64; 4])> = o.prints.iter().filter(|p| on.contains(&p.on)).map(|p| {
                let r = p.outline.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |r, q| [r[0].min(q[0]), r[1].min(q[1]), r[2].max(q[0]), r[3].max(q[1])]);
                (p, r)
            }).collect();
            if mine.is_empty() {
                continue;
            }
            let name = piece.name;
            let old = std::mem::replace(&mut piece.image, Image::flat([0.0; 3]));
            // On a top places are meant as they are seen from the front, so that straight things stay
            // straight over bust, waist and shoulder: every spot of the picture is looked up on the cloth.
            let tris: Vec<[u32; 3]> = piece.mesh.triangles().collect();
            let uv: Vec<[[f32; 2]; 3]> = tris.iter().map(|t| t.map(|i| piece.mesh.uv[i as usize])).collect();
            let pos: Vec<[Vec3; 3]> = tris.iter().map(|t| t.map(|i| piece.mesh.pos[i as usize])).collect();
            let f = self.fig;
            let joint = f.shoulder();
            const ROWS: usize = 40;
            let mut wide = [0.0f64; ROWS + 1];
            if name == "top" {
                for (p, t) in piece.mesh.pos.iter().zip(&piece.mesh.uv) {
                    if matches!(spot(t[0].into(), t[1].into()), Spot::Torso(..)) {
                        let j = ((f.share(p.y) - 0.56) / 0.44 * ROWS as f64).round().clamp(0.0, ROWS as f64) as usize;
                        wide[j] = wide[j].max(p.x.abs());
                    }
                }
                for j in 1..=ROWS {
                    // Up on the shoulders the sleeves begin.
                    if wide[j] == 0.0 || 0.56 + 0.44 * j as f64 / ROWS as f64 > 0.86 { wide[j] = if wide[j - 1] == 0.0 { joint.x } else { wide[j - 1].max(0.98 * joint.x) } }
                }
            }
            let front = |p: Vec3| {
                let t = ((f.share(p.y) - 0.56) / 0.44 * ROWS as f64).clamp(0.0, ROWS as f64 - 1e-6);
                let w = mix(wide[t as usize], wide[t as usize + 1], t.fract()).max(1e-6);
                let a = (p.x.abs() / w).min(1.0).asin().to_degrees();
                (if p.z > joint.z { a } else { 180.0 - a }).copysign(p.x)
            };
            // About one pixel of the picture, in degrees and in height.
            let soft = [0.40, 0.0007];
            let draw = |u: f64, w: f64, p3: Option<Vec3>| {
                let c = old.sample(u, w);
                let (on, at) = match name {
                    "top" => match spot(u, w) {
                        Spot::Torso(a, y) => (Cloth::Top, p3.map_or([a.to_degrees(), y], |p| [front(p), f.share(p.y)])),
                        // The picture of a sleeve runs from under the arm to its top and is the same
                        // in front and behind.
                        Spot::Sleeve(t, k, _) => (Cloth::Sleeves, [t, 180.0 - 180.0 * k]),
                        Spot::Lining => return c,
                    },
                    "skirt" => (Cloth::Bottom, [360.0 * (u - 0.5), mix(o.hem, self.band(), w)]),
                    _ => (Cloth::Bottom, [360.0 * (u - 0.5), 0.80 * w]),
                };
                let soft = if on == Cloth::Sleeves { [0.003, 2.0] } else { soft };
                let mut p = None::<Rgb>;
                for (print, r) in mine.iter().filter(|(p, _)| p.on == on) {
                    if at[0] < r[0] - soft[0] || at[0] > r[2] + soft[0] || at[1] < r[1] - soft[1] || at[1] > r[3] + soft[1] {
                        continue;
                    }
                    let t = cover(&print.outline, at, soft);
                    if t > 0.0 {
                        // Folds and seams are darker than the cloth by as much on every colour.
                        let lit = |k: usize| ((c[k] + 0.03) / (base[k] + 0.03)).clamp(0.45, 1.12);
                        let ink = [0, 1, 2].map(|k| (print.color[k] * lit(k)).min(1.0));
                        p = Some(mix3(p.unwrap_or(c), ink, t));
                    }
                }
                p.unwrap_or(c)
            };
            piece.image = if name == "top" {
                Image::cover(old.w, old.h, base, &uv, |n, k, [u, w]| draw(u, w, Some(pos[n][0] * k[0] + pos[n][1] * k[1] + pos[n][2] * k[2])))
            } else {
                Image::paint(old.w, old.h, |u, w| draw(u, w, None))
            };
        }
    }

    /// The outside of a skirt without pleats, before its folds: from a tube round the thighs to a bell.
    pub(super) fn smooth_cover(&self) -> crate::drape::Cover {
        let (o, band) = (self.outfit, self.band());
        // A long one opens less for its length, or it would be a tent.
        let open = (0.02 + 0.05 * o.flare * o.flare.min(1.0) + 0.20 * (o.flare - 1.0).max(0.0)) * (0.25 / (band - o.hem).max(0.25)).raised(0.65);
        self.fig.skirt_cover(band, 0.0045, [0.80 * open, open, 0.70 * open])
    }

    /// The waves of a skirt that is cut wider than it hangs: how many go round it, and how deep they are
    /// at the hem as a share of how far it is from the middle. Soft cloth lays itself in more of them.
    pub(super) fn smooth_folds(&self) -> (f64, f64) {
        let (f, o) = (self.fig, self.outfit);
        let feel = self.fabric(1).feel();
        // The length at which it bends under its own weight.
        let long = (f64::from(feel.bend) * 1e-6 / (f64::from(feel.weight) * 9.81)).cbrt();
        let waves = (f.g(0.98) / (7.0 * long)).round().clamp(5.0, 14.0);
        let over = (1.6 * (o.flare - 0.30).max(0.0) * (f.y(0.600) - f.y(o.hem)).max(0.0) / f.g(1.0)).min(0.55);
        (waves, 2.0 * over.sqrt() / waves)
    }

    /// The outside of a skirt without pleats, at an angle and a height.
    pub(super) fn smooth_face(&self) -> impl Fn(f64, f64) -> Vec3 + 'a {
        let (f, hem) = (self.fig, self.outfit.hem);
        let (cover, (waves, deep), band) = (self.smooth_cover(), self.smooth_folds(), self.band());
        let from = 0.600_f64.min(band - 0.010);
        move |a, s| {
            // No two waves are alike.
            let way = a + (0.55 / waves) * ((2.0 * a + 0.7).sin() + 0.9 * (3.0 * a + 2.0).sin());
            let down = ((from - s) / (from - hem).max(0.02)).clamp(0.0, 1.0).raised(0.75);
            // Over the hips they only go outwards; lower down there is room behind them.
            let wave = (waves * way).cos() * (1.0 + 0.28 * (2.0 * a + 1.3).sin()) + mix(1.3, 0.25, (2.0 * down).min(1.0));
            cover.at(a, f.y(s)) + v(a.sin(), 0.0, a.cos()) * (cover.far(a, f.y(s)) * deep * down * wave)
        }
    }

    /// The edge of a top at the neck as a line to sew on: place, the way down over the cloth, and out.
    pub(super) fn neck_seam(&self, m: &crate::garment::Cloth) -> Vec<[Vec3; 3]> {
        let f = self.fig;
        let row = if let Some(n) = self.worn_neck() {
            let joint = f.shoulder();
            m.edge(|p| { let share = f.share(p.at.y); share > 0.80 && p.arm < 0.03 && n.cloth(p.at, share, joint).min(self.neck_top() - share).abs() < 0.014 })
        } else {
            let top = m.points.iter().filter(|p| p.arm < 0.2).map(|p| p.share).fold(0.0, f64::max);
            m.edge(|p| p.share > top - 0.012 && p.arm < 0.2)
        };
        let come = m.arrives(&row);
        let at: Vec<Vec3> = row.iter().map(|i| m.points[*i as usize].at).collect();
        (0..at.len())
            .map(|i| {
                let along = (at[(i + 1).min(at.len() - 1)] - at[i.saturating_sub(1)]).normalized();
                let down = come[i] * -1.0;
                let down = (down - along * down.dot(along)).normalized();
                // Seen from outside the edge runs to the left of the viewer's right.
                let n = down.cross(along).normalized();
                let own = m.points[row[i] as usize].out;
                [at[i], down, if n.dot(own) < 0.0 { n * -1.0 } else { n }]
            })
            .collect()
    }

    /// A skirt without pleats: it falls from the hips in a few soft folds.
    pub(super) fn plain_skirt(&self) -> (Mesh, Image) {
        const AROUND: usize = 96;
        let (f, o) = (self.fig, self.outfit);
        let band = self.band();
        let cover = self.smooth_cover();
        let tall = band - o.hem;
        let rows = ((tall / 0.026).ceil() as usize).clamp(6, 26);
        let face = self.smooth_face();
        let mut m = Mesh::default();
        let mut low: Option<Vec<u32>> = None;
        // The last row turns in: cloth has a thickness at its hem.
        for j in 0..=rows + 1 {
            let t = (j as f64 - 1.0).max(0.0) / rows as f64;
            let s = mix(o.hem, band, t);
            let row = m.row((0..=AROUND).map(|i| {
                let a = (i as f64 / AROUND as f64 - 0.5) * 2.0 * PI;
                let turned = if j == 0 { 0.004 } else { 0.0 };
                (face(a, s) + v(-a.sin() * turned, turned, -a.cos() * turned), [(i as f64 / AROUND as f64) as f32, t as f32])
            }).collect::<Vec<_>>());
            if let Some(l) = low {
                m.stitch(&l, &row, false);
            }
            low = Some(row);
        }
        m.smooth_normals();
        self.bind_skirt(&mut m, band);
        let c = o.bottom_color;
        let (dark, ink) = (shade_of(c), times(c, 0.5));
        let dress = o.dress;
        let (weave, print) = (o.pattern.weave(), o.ink[1].unwrap_or(super::weave::ink_for(o.pattern.weave(), c)));
        let round = cover.far(0.5 * PI, f.y(super::mix(o.hem, band, 0.4)));
        let folds = self.flat_of(self.fabric(1), [0.60, tall]);
        let image = Image::paint(super::FINE, 1024, |u, w| {
            let a = (u - 0.5) * 2.0 * PI;
            let mut p = if weave == super::Weave::Plain { c } else { super::weave::woven(weave, [a * round, w * tall * f.y(1.0)], c, print) };
            if o.pattern == super::Pattern::Hem {
                for (at, half) in [(0.030, 0.0035), (0.042, 0.0012)] {
                    p = mix3(p, print, edge((w * tall - at).abs() - half, 0.0012));
                }
            }
            p = folds.on(p);
            p = super::seam(p, w * tall - 0.012, a * 0.09, true);
            if dress {
                p = mix3(p, dark, 0.8 * edge((w - 0.985).abs() - 0.002, 0.003));
            } else if w * tall > tall - 0.020 {
                p = mix3(p, ink, 0.6 * edge((w * tall - tall + 0.020).abs() - 0.0007, 0.001));
            }
            p
        });
        (m, image)
    }

    /// Binds a skirt to hips, spine and thighs.
    pub(super) fn bind_skirt(&self, m: &mut Mesh, band: f64) {
        // A long one is pushed by the shins too.
        if self.outfit.hem < 0.235 { return self.weigh_skirt(m, band) }
        let f = self.fig;
        let id = |n: &str| self.bones.iter().position(|b| b.name == n).expect("bone") as u8;
        let (hips, left, right, spine) = (id("hips"), id("leftUpperLeg"), id("rightUpperLeg"), id("spine"));
        m.paint_skin(|p| -> Skin {
            let s = f.share(p.y);
            // The cloth over a thigh goes with it, the folds between the legs hang back.
            let over = ramp(0.0, 0.045, p.x.abs() / f.girth);
            let leg = mix(0.78, 0.86, over) * (1.0 - ramp(0.535, 0.655, s));
            let l = ramp(-0.075, 0.075, p.x / f.girth);
            let up = 0.5 * ramp(band - 0.065, band + 0.005, s);
            crate::body::pack(vec![(hips, (1.0 - leg) * (1.0 - up)), (spine, (1.0 - leg) * up), (left, leg * l), (right, leg * (1.0 - l))])
        });
    }

    /// The pattern of a top over its colour.
    pub(super) fn top_print(&self) -> impl Fn(Spot, Rgb) -> Rgb + 'a {
        let (f, o) = (self.fig, self.outfit);
        let ink = o.ink[0].unwrap_or(super::weave::ink_for(o.weave, o.top_color));
        let (arm, girth) = (f.arm_length(), f.g(0.112));
        let upright = o.top == Top::Kimono && o.weave == super::Weave::Stripes;
        move |s: Spot, p: Rgb| {
            if o.weave == super::Weave::Plain || p != o.top_color {
                return p;
            }
            let at = match s {
                Spot::Torso(a, y) => [a * girth, f.y(y)],
                Spot::Sleeve(t, k, _) => [k * f.g(0.110) + 1.0, -crate::body::even(t) * arm],
                Spot::Lining => return p,
            };
            // The stripes of a kimono run down.
            super::weave::woven(o.weave, if upright { [at[1], at[0]] } else { at }, p, ink)
        }
    }

    /// A top without a collar: its edge at the neck, and the folds all tops share.
    pub(super) fn plain_paint(&self, s: Spot, p: Rgb) -> Rgb {
        let _ = s;
        p
    }
}

/// How much of a shape lies at a place, with an edge as soft as `soft`.
fn cover(o: &[[f64; 2]], p: [f64; 2], soft: [f64; 2]) -> f64 {
    let (mut d, mut inside) = (f64::MAX, false);
    for i in 0..o.len() {
        let (a, b) = (o[i], o[(i + 1) % o.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        let q = |c: [f64; 2]| [(c[0] - p[0]) / soft[0], (c[1] - p[1]) / soft[1]];
        let (a, b) = (q(a), q(b));
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let t = (-(a[0] * dx + a[1] * dy) / (dx * dx + dy * dy).max(1e-18)).clamp(0.0, 1.0);
        d = d.min((a[0] + dx * t).far(a[1] + dy * t));
    }
    (0.5 + if inside { 0.5 } else { -0.5 } * d).clamp(0.0, 1.0)
}
