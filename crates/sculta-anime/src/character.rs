//! A whole character from its description.

use crate::body::Figure;
use crate::cloth::{Bottom, Neck, Outfit, Pattern, Piece, Shoes, Tailor, Top};
use crate::hair::{ball_normal, paint_hair, Bangs, Hair, Tails};
use crate::head::{self, egg_normal, Expression, Face, Head};
use crate::mesh::{ramp, v, Mesh};
use crate::model::{Bone, Model, Part, Shape, Toon};
use crate::paint::{hex, mix3, times, tint, Image, Rgb};
use sculta_core::math::Vec3;

#[derive(Debug, Clone)]
pub struct Character {
    pub name: String,
    /// Metres from the floor to the crown of the head, without hair.
    pub height: f64,
    /// Heads in the height: 2.5 chibi, 6 the usual anime teenager, 7.5 a tall adult.
    pub heads: f64,
    pub male: f64,
    pub face: Face,
    pub hair: Hair,
    pub outfit: Outfit,
    pub glasses: Option<Rgb>,
    pub cat_ears: bool,
    pub hair_bow: Option<Rgb>,
}

impl Default for Character {
    fn default() -> Self {
        let brown = hex(0x7a4a3a);
        Self {
            name: "character".into(),
            height: 1.58,
            heads: 5.8,
            male: 0.0,
            face: Face { skin: hex(0xffe3d3), iris: hex(0x3f8fd6), lash: hex(0x33222e), brow: times(brown, 0.8), eye_size: 1.0, eye_sharp: 0.0, eye_tilt: 0.3, jaw: 0.0 },
            hair: Hair {
                color: brown,
                tips: hex(0xa8644a),
                bangs: Bangs::Straight,
                sides: 0.62,
                back: 0.62,
                tails: Tails::None,
                tail_length: 1.8,
                spiky: 0.0,
                curl: 1.0,
                wave: 0.0,
                volume: 0.4,
                ahoge: false,
                seed: 1,
            },
            outfit: Outfit {
                top: Top::Sailor,
                top_color: hex(0xfbfbfd),
                trim: hex(0x33457c),
                sleeve: 0.97,
                bottom: Bottom::Skirt,
                bottom_color: hex(0x33457c),
                pattern: Pattern::Plain,
                hem: 0.455,
                socks: 0.33,
                sock_color: hex(0x2d3350),
                shoes: Shoes::Loafers,
                shoe_color: hex(0x6b3a2a),
                neck: Neck::Bow,
                neck_color: hex(0xd8344a),
            },
            glasses: None,
            cat_ears: false,
            hair_bow: None,
        }
    }
}

impl Character {
    pub fn build(&self) -> Model {
        let fig = Figure::new(self.height, self.heads, self.male);
        let mut m = Model { name: self.name.clone(), bones: fig.bones(), ..Default::default() };
        let tailor = Tailor { fig: &fig, bones: &m.bones.clone(), outfit: &self.outfit };
        // Lines keep the same weight on the page whatever the size of the head.
        let line = 0.0042 * fig.head.min(0.30);
        let ink = mix3(times(self.face.skin, 0.36), [0.36, 0.12, 0.14], 0.5);
        let skin_shade = [0.965, 0.775, 0.755];

        // Skin of the body, without what the clothes hide.
        let mut body = fig.skin(&m.bones, |p| tailor.shows_skin(p));
        body.smooth_normals();
        let body_paint = Image::flat(self.face.skin);
        self.add(&mut m, "body", body, Toon { name: "body", image: body_paint, shade: skin_shade, line, ink, line_mask: None, double_sided: false });

        self.head(&mut m, &fig, line, ink, skin_shade);
        self.hair(&mut m, &fig, line);
        for Piece { name, mesh, image, double_sided } in tailor.build() {
            let ink = times(average(&image), 0.38);
            self.add(&mut m, name, mesh, Toon { name, image, shade: [0.78, 0.76, 0.88], line, ink, line_mask: None, double_sided });
        }
        m
    }

    fn add(&self, m: &mut Model, name: &'static str, mut mesh: Mesh, toon: Toon) {
        if mesh.nrm.is_empty() {
            mesh.smooth_normals();
        }
        m.toons.push(toon);
        m.parts.push(Part { name, mesh, toon: m.toons.len() - 1 });
    }

    fn head(&self, m: &mut Model, fig: &Figure, line: f64, ink: Rgb, shade: Rgb) {
        let bone = m.bones.iter().position(|b| b.name == "head").expect("head bone") as u8;
        let f = &self.face;
        let h = Head { face: f };
        let calm = Expression::CALM;
        let build = |e: &Expression| {
            let p = h.build(e);
            [("face", p.skin), ("eye_white", p.white), ("iris", p.iris), ("lash", p.lash), ("brow", p.brow), ("lid_line", p.line), ("mouth", p.mouth)]
        };
        let first = m.parts.len();
        let base = build(&calm);
        let lit = [1.0; 3];
        for (name, mut g) in base.clone() {
            g.smooth_normals();
            if name == "face" {
                g.blend_normals(0.75, egg_normal);
            }
            g.pos.iter_mut().for_each(|p| *p = fig.head_at(*p));
            g.skin = vec![[(bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; g.pos.len()];
            let flat = |c: Rgb| Image::flat(c);
            let (image, shade, line, mask) = match name {
                "face" => (head::paint_skin(f), shade, line, Some(head::line_mask())),
                "eye_white" => (head::paint_white(f), lit, 0.0, None),
                "iris" => (head::paint_iris(f), lit, 0.0, None),
                "lash" => (flat(f.lash), lit, 0.0, None),
                "brow" => (flat(f.brow), lit, 0.0, None),
                "lid_line" => (flat(tint(f.skin, [0.74, 0.50, 0.48])), lit, 0.0, None),
                _ => (head::paint_mouth(f), lit, 0.0, None),
            };
            self.add(m, name, g, Toon { name, image, shade, line, ink, line_mask: mask, double_sided: false });
        }
        let e = |eyes, joy, mouth, smile, brow, brow_slant| Expression { eyes, joy, mouth, smile, brow, brow_slant };
        for (name, x) in [
            ("happy", e(0.0, 1.0, 0.75, 1.0, 0.5, 0.0)),
            ("angry", e(0.82, 0.0, 0.0, -0.9, -0.7, 1.0)),
            ("sad", e(0.70, 0.0, 0.0, -0.7, 0.4, -1.0)),
            ("relaxed", e(0.62, 0.0, 0.0, 0.9, 0.2, -0.2)),
            ("surprised", e(1.12, 0.0, 0.55, 0.0, 1.0, 0.0)),
            ("blink", e(0.0, 0.0, 0.0, 0.35, 0.0, 0.0)),
            ("aa", e(1.0, 0.0, 1.0, 0.35, 0.0, 0.0)),
            ("oh", e(1.0, 0.0, 0.70, -0.2, 0.0, 0.0)),
            ("ih", e(1.0, 0.0, 0.30, 0.8, 0.0, 0.0)),
        ] {
            let moves = build(&x)
                .iter()
                .zip(&base)
                .enumerate()
                .filter_map(|(k, ((_, a), (_, b)))| {
                    let d: Vec<Vec3> = a.pos.iter().zip(&b.pos).map(|(a, b)| (*a - *b) * fig.head).collect();
                    d.iter().any(|d| d.len() > 1e-6).then_some((first + k, d))
                })
                .collect();
            m.shapes.push(Shape { name, moves });
        }
    }

    fn hair(&self, m: &mut Model, fig: &Figure, line: f64) {
        let bone = m.bones.iter().position(|b| b.name == "head").expect("head bone") as u8;
        // Locks rest on the clothes instead of sinking into them.
        let room = fig.torso(0.024 + if self.outfit.top == Top::Hoodie { 0.012 } else { 0.0 });
        let clear = |p: Vec3| {
            let w = fig.head_at(p);
            let share = w.y / fig.chin;
            if share > 1.0 || share < 0.57 {
                return p;
            }
            let share = share.min(0.958);
            let a = (w.x / fig.girth).atan2((w.z - fig.g(-0.012)) / fig.girth);
            let s = room.at(a, fig.y(share));
            let (r, want) = ((w.x).hypot(w.z - fig.g(-0.012)), s.x.hypot(s.z - fig.g(-0.012)));
            let ease = ramp(1.0, 0.955, w.y / fig.chin);
            if r >= want {
                return p;
            }
            let k = 1.0 + (want / r.max(1e-6) - 1.0) * ease;
            v(p.x * k, p.y, ((w.z - fig.g(-0.012)) * k + fig.g(-0.012)) / fig.head - 0.185)
        };
        let mut h = self.hair.build(&clear);
        h.hair.smooth_normals();
        h.hair.blend_normals(0.35, ball_normal);
        // Tails hang on their own bones.
        let mut chains: Vec<Vec<u8>> = Vec::new();
        for (c, chain) in h.chains.iter().enumerate() {
            let mut ids = Vec::new();
            let mut parent = bone as usize;
            for (k, p) in [0usize, 2, 3, 4, 5].iter().map(|i| chain[*i]).enumerate() {
                m.bones.push(Bone { name: format!("hair{c}_{k}"), parent: Some(parent), at: fig.head_at(p), human: false });
                parent = m.bones.len() - 1;
                ids.push(parent);
            }
            chains.push(ids.iter().map(|i| *i as u8).collect());
            m.springs.push(ids);
        }
        h.hair.skin = h
            .swing
            .iter()
            .map(|s| match s {
                None => [(bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)],
                Some((c, t)) => {
                    // Bones sit at these shares of the way down the tail.
                    let at = [0.17, 0.50, 0.67, 0.83, 1.01];
                    let k = at.windows(2).position(|w| *t < w[1]).unwrap_or(3);
                    let f = ramp(at[k], at[k + 1], *t) as f32;
                    [(chains[*c][k], 1.0 - f), (chains[*c][(k + 1).min(3)], f), (0, 0.0), (0, 0.0)]
                }
            })
            .collect();
        h.hair.pos.iter_mut().for_each(|p| *p = fig.head_at(*p));
        let c = self.hair.color;
        let toon = Toon { name: "hair", image: paint_hair(&self.hair), shade: [0.74, 0.67, 0.80], line, ink: mix3(times(c, 0.28), [0.12, 0.06, 0.10], 0.3), line_mask: None, double_sided: false };
        self.add(m, "hair", h.hair, toon);
        if !h.ties.pos.is_empty() {
            let color = self.hair_bow.unwrap_or(self.outfit.neck_color);
            h.ties.pos.iter_mut().for_each(|p| *p = fig.head_at(*p));
            h.ties.skin = vec![[(bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; h.ties.pos.len()];
            self.add(m, "hair_ties", h.ties, Toon { name: "hair_ties", image: Image::flat(color), shade: [0.74, 0.67, 0.80], line, ink: times(color, 0.38), line_mask: None, double_sided: false });
        }
    }
}

fn average(i: &Image) -> Rgb {
    let n = i.px.len() as f64;
    i.px.iter().fold([0.0; 3], |a, c| [a[0] + c[0] / n, a[1] + c[1] / n, a[2] + c[2] / n])
}
