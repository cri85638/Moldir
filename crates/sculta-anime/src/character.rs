//! A whole character from its description.

use crate::fabric::Fabric;
use crate::maps::Maps;
use crate::mesh::Far;
use crate::bend::Bend;
use crate::body::{Figure, Shape as Build};
use crate::cache::{both, made_once};
use crate::canvas::{Blend, Layer};
use crate::cloth::{bow, cord, Bottom, Neck, Outfit, Pattern, Piece, Shoes, Tailor, Top, Weave};
use crate::file::FileOptions;
use crate::finish::{Finish, Tone};
use crate::hair::{ball_normal, paint_hair, Hair, Tails, Zone};
use crate::head::{self, Expression, Face, Head, Relief};
use crate::marks::Mark;
use crate::mesh::{mix, ramp, v, Mesh};
use crate::model::{Ball, Bone, Model, Part, Shape, Spring, Toon};
use crate::paint::{hex, mix3, painted_once, times, tint, Image, Rgb};
use crate::photo::Photo;
use crate::skin::{self, Colours};
use crate::worn::{Place, Press, Worn};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

#[derive(Debug, Clone)]
pub struct Character {
    pub name: String,
    pub shape: Build,
    pub face: Face,
    pub hair: Hair,
    pub outfit: Outfit,
    pub glasses: Option<Rgb>,
    pub cat_ears: bool,
    pub hair_bow: Option<Rgb>,
    /// What lies on the skin of the face.
    pub marks: Vec<Mark>,
    /// Hats, ears, jewellery, gloves, wings and the like.
    pub extras: Vec<Worn>,
    /// The last hand: colours turned, layers painted by hand, and how it is drawn.
    pub tones: Vec<Tone>,
    pub layers: Vec<Layer>,
    pub looks: Vec<Finish>,
    /// The layer that is painted on.
    pub at_layer: usize,
    /// Expressions made anew or of its own.
    pub faces: Vec<(&'static str, Expression)>,
    /// Bones turned by hand, in degrees, in place of what the pose does with them, and hands, feet and
    /// the like that are taken somewhere.
    pub joints: Vec<(String, [f64; 3])>,
    pub grips: Vec<(String, Vec3)>,
    /// How the clothes fall in pictures.
    pub drape: crate::sim::Drape,
    pub photo: Photo,
    /// Things worn that were moved by hand.
    pub places: Vec<(&'static str, Place)>,
    /// What its file is like.
    pub file: FileOptions,
    /// Lighter skin where a bikini top and shorts kept the sun off; only on grown-ups.
    pub tan: Option<Rgb>,
    /// Varnish on the nails.
    pub nails: Option<Rgb>,
}

/// Pieces of hair with colours of their own, as many as one character has.
pub const DYED: [&str; 8] = ["hair_2", "hair_3", "hair_4", "hair_5", "hair_6", "hair_7", "hair_8", "hair_9"];

/// How light falls on hair, while it is still in the measure of the head.
pub(crate) fn lit_hair(g: &mut Mesh) {
    g.smooth_normals();
    g.blend_normals(0.70, ball_normal);
    // Long hair hangs straight down for the light, or all its locks turn dark at one height.
    for (n, p) in g.nrm.iter_mut().zip(&g.pos) {
        n.y = mix(n.y, n.y.max(0.12), ramp(0.25, -0.05, p.y));
        *n = n.normalized();
    }
}

/// How far the points of the pieces of a face go, by the number of the piece.
type Moves = Vec<(usize, Vec<Vec3>)>;

/// What moves between two faces, in metres.
fn moved(to: &[(&'static str, Mesh)], from: &[(&'static str, Mesh)], head: f64) -> Moves {
    to.iter()
        .zip(from)
        .enumerate()
        .filter_map(|(k, ((_, a), (_, b)))| {
            let d: Vec<Vec3> = a.pos.iter().zip(&b.pos).map(|(a, b)| (*a - *b) * head).collect();
            d.iter().any(|d| d.len() > 1e-6).then_some((k, d))
        })
        .collect()
}

impl Default for Character {
    fn default() -> Self {
        let brown = hex(0x7a4a3a);
        Self {
            name: "character".into(),
            shape: Build::default(),
            face: Face { brow: mix3(brown, [0.62, 0.50, 0.46], 0.35), ..Face::default() },
            hair: Hair { color: brown, tips: hex(0xa8644a), ..Hair::default() },
            outfit: Outfit {
                fabric: [None; 4],
                top: Top::Sailor,
                top_color: hex(0xfbfbfd),
                trim: hex(0x33457c),
                sleeve: 0.97,
                fit: 1.0,
                top_hem: 0.0,
                flare: 1.0,
                neck_size: 1.0,
                bottom: Bottom::Skirt,
                bottom_color: hex(0x33457c),
                pattern: Pattern::Plain,
                weave: Weave::Plain,
                ink: [None; 2],
                hem: 0.470,
                smooth: false,
                dress: false,
                neckline: None,
                prints: Vec::new(),
                socks: 0.33,
                sock_color: hex(0x2d3350),
                shoes: Shoes::Loafers,
                shoe_color: hex(0x6b3a2a),
                sole_color: hex(0x26262c),
                neck: Neck::Bow,
                neck_color: hex(0xd8344a),
                under: hex(0x4a5168),
                boot_straps: None,
                coat: None,
                belt: None,
                puff: 0.0,
                trims: Vec::new(),
                layer: None,
                apron: None,
                cape: None,
                swim: None,
                suits: [None; 2],
                finish: crate::cloth::Finish::Tailored,
                bottom_trim: hex(0xffffff),
                rise: 0.0,
            },
            glasses: None,
            cat_ears: false,
            hair_bow: None,
            marks: Vec::new(),
            extras: Vec::new(),
            tones: Vec::new(),
            layers: Vec::new(),
            looks: Vec::new(),
            at_layer: 0,
            faces: Vec::new(),
            joints: Vec::new(),
            grips: Vec::new(),
            drape: crate::sim::Drape::default(),
            photo: Photo::default(),
            places: Vec::new(),
            file: FileOptions::default(),
            tan: None,
            nails: None,
        }
    }
}

impl Character {
    /// The nearest character that looks good: whatever was asked for, all measures stay within what
    /// finished ones have.
    pub fn settled(&self) -> Self {
        let shape = self.shape.settled();
        // The face goes with the body: fuller in the cheeks on a stout one, a little hollow on a
        // slim one, with a stronger jaw on a trained one.
        let flesh = 0.5 * (shape.arm_width + shape.leg_width) - 1.0 + 0.5 * (shape.waist - 1.04).max(0.0);
        let (more, less, firm) = ((flesh - 0.04).clamp(0.0, 0.30), (-flesh - 0.04).clamp(0.0, 0.14), (shape.muscle - 1.2).clamp(0.0, 0.8));
        let mut face = self.face;
        face.cheeks += 0.16 * more - 0.18 * less;
        face.jaw += 0.24 * more + 0.05 * firm * shape.male;
        // Whatever was asked for in whatever order: nobody but a grown-up goes without clothes.
        let mut outfit = self.outfit.clone();
        let mut tan = self.tan;
        if shape.adult && crate::looks::LOOKS[face.look].young {
            face.look = 0;
        }
        if !Figure::new(shape).whole() {
            (outfit.swim, outfit.suits, tan) = (None, [None; 2], None);
            if outfit.top == Top::None {
                outfit.top = Top::Shirt;
            }
            if outfit.bottom == Bottom::None {
                (outfit.bottom, outfit.hem) = (Bottom::Shorts, 0.50);
            }
        }
        Self { shape, face: face.settled(), outfit, tan, ..self.clone() }
    }

    pub fn build(&self) -> Model {
        let mut m = self.plain();
        if self.layers.iter().any(|l| self.uncovers(l)) {
            let decent: Vec<Layer> = self.layers.iter().filter(|l| !self.uncovers(l)).cloned().collect();
            crate::finish::apply(&mut m, &self.tones, &decent, &self.looks);
        } else {
            crate::finish::apply(&mut m, &self.tones, &self.layers, &self.looks);
        }
        m
    }

    /// Whether a layer would cut holes in what a teenager wears: only grown-ups go without clothes.
    pub fn uncovers(&self, l: &Layer) -> bool {
        l.blend == Blend::Cut && (l.on == "body" || crate::finish::belongs(&l.on, "clothes")) && !Figure::new(self.shape.settled()).whole()
    }

    /// The character before the last hand is laid on it.
    pub fn plain(&self) -> Model {
        self.settled().built()
    }

    fn built(&self) -> Model {
        let fig = Figure::new(self.shape);
        let mut m = Model { name: self.name.clone(), bones: fig.bones(), ..Default::default() };
        let tailor = Tailor { fig: &fig, skin: self.face.skin, bones: &m.bones.clone(), outfit: &self.outfit, bench: Default::default() };
        // Lines keep the same weight on the page whatever the size of the head.
        let line = 0.0042 * fig.head.min(0.30);
        let ink = mix3(times(self.face.skin, 0.36), [0.36, 0.12, 0.14], 0.5);
        let skin_shade = [0.965, 0.810, 0.785];

        // The same clothes once more, painted in heights.
        let clay = self.outfit.clay();
        let bones = m.bones.clone();
        let heights = || made_once(format!("heights {} {:?} {clay:?}", crate::paint::draft(), self.shape), || {
            let hand = Tailor { fig: &fig, skin: [0.5; 3], bones: &bones, outfit: &clay, bench: Default::default() };
            crate::paint::raising(|| hand.build()).into_iter().map(|p| (p.name, (p.image.w >= 32 && p.image.h >= 32).then(|| { let k = Maps::of(&p.image); Maps { laid: k.laid.map(|l| l.cut_to(&p.mesh)), ..k } }))).collect::<Vec<_>>()
        });
        // Clothes, their heights and the head take most of the time and know nothing of each other. What is made
        // of the head here is only kept, for when its turn comes.
        let head = || { let mut m = Model { bones: bones.clone(), ..Default::default() }; self.head(&mut m, &fig, line, ink); };
        let dress = || made_once(format!("clothes {} {:?} {:?} {:?}", crate::paint::draft(), self.shape, self.outfit, self.face.skin), || tailor.build());
        let (clothes, (heights, ())) = both(dress, || both(heights, head));
        // The skin: all of a grown-up's body, whatever is worn over it, and of a teenager only what
        // the clothes leave free.
        let whole = fig.whole();
        let collar = self.collar(&fig);
        let (body, patches) = made_once(format!("skin {:?} {:?} {collar:?}", self.shape, self.outfit.in_form()), || {
            let suits = tailor.fits();
            let (mut body, patches) = fig.skin(&m.bones, whole || tailor.barefoot() || tailor.own_feet(), &collar, |p| if whole { !tailor.suited(&suits, p) } else { tailor.shows_skin(p) });
            // Beside the edge of what is worn close the skin gives way a little, as flesh does under elastic.
            if whole && !suits.is_empty() {
                body.smooth_normals();
                let push: Vec<Vec3> = body.pos.iter().zip(&body.nrm).map(|(p, n)| *n * (-0.0045 * ramp(0.003, 0.014, tailor.under_suits(&suits, *p)))).collect();
                body.pos.iter_mut().zip(push).for_each(|(p, d)| *p += d);
            }
            if tailor.own_feet() {
                tailor.into_shoes(&mut body);
            }
            body.smooth_normals();
            if whole {
                // Close pieces take the skin along; a skirt only at the hips, and what hangs down does not.
                let close = |_: Vec3| 1.0;
                let hips = |p: Vec3| ramp(fig.y(0.540), fig.y(0.590), p.y);
                let over: Vec<(&Mesh, &dyn Fn(Vec3) -> f64)> = clothes
                    .iter()
                    .filter_map(|c| match c.name {
                        "top" | "shirt" | "trousers" | "socks" | "shoe_tops" => Some((&c.mesh, &close as &dyn Fn(Vec3) -> f64)),
                        "skirt" => Some((&c.mesh, &hips as &dyn Fn(Vec3) -> f64)),
                        _ => None,
                    })
                    .collect();
                tailor.into_shoes(&mut body);
                // More where a joint folds the cloth against the skin.
                let joints = ["leftUpperArm", "rightUpperArm", "leftLowerArm", "rightLowerArm", "leftLowerLeg", "rightLowerLeg"].map(|n| (m.bones.iter().find(|b| b.name == n).map_or(Vec3::ZERO, |b| b.at), if n.ends_with("UpperArm") { if self.outfit.sleeve > 0.0 { 0.022 } else { 0.0 } } else { 0.006 }));
                // Skin that shows stays as it is, and where the neck of the head begins nothing moves, or
                // the two would part.
                let ring: Vec<Vec3> = collar.iter().flat_map(|c| [c[0], v(-c[0].x, c[0].y, c[0].z)]).collect();
                let free = |p: Vec3| if tailor.shows_skin(p) { 0.0 } else if p.y < fig.y(0.92) { tailor.beside_the_arm(p) } else { ramp(0.002, 0.030, ring.iter().map(|r| (*r - p).len()).fold(f64::MAX, f64::min)) };
                crate::fit::under(&mut body, &over, |p| joints.iter().map(|(at, more)| 0.0045 + more * ramp(fig.g(0.085), fig.g(0.040), (p - *at).len())).fold(0.0, f64::max), |p| if p.x.abs() > fig.shoulder().x + 0.2 * fig.arm_length() { 0.010 } else { 0.034 }, free);
                // Folds close when arms hang: where skin comes near its cloth then, it gives way more.
                let part = |name, mesh: &Mesh| {
                    let mut mesh = mesh.clone();
                    if mesh.nrm.is_empty() {
                        mesh.smooth_normals();
                    }
                    Part { name, mesh, toon: 0 }
                };
                let flat: Vec<&Mesh> = over.iter().map(|o| o.0).collect();
                let met = crate::fit::over(&body, &flat, 0.010);
                let mut still = Model { bones: m.bones.clone(), parts: over.iter().map(|o| part("cloth", o.0)).collect(), ..Default::default() };
                still.parts.push(part("body", &body));
                let mut need = vec![0.0_f64; body.pos.len()];
                for pose in ["relaxed", "walk"] {
                    let bent = still.posed(&crate::pose::named(pose).expect("pose"), &[]);
                    let (skin, cloth) = bent.parts.split_last().expect("body");
                    let cloth: Vec<&Mesh> = cloth.iter().map(|p| &p.mesh).collect();
                    for (i, met) in met.iter().enumerate() {
                        if let Some(met) = met.filter(|_| free(body.pos[i]) > 0.3) {
                            need[i] = need[i].max((0.003 - met.above(skin.mesh.pos[i], &cloth)).clamp(0.0, 0.025));
                        }
                    }
                }
                let push: Vec<Vec3> = met.iter().zip(&need).map(|(m, need)| m.map_or(Vec3::ZERO, |m| m.out(&flat) * -need)).collect();
                crate::fit::dent(&mut body, &push);
            } else {
                // Where skin goes on a little way under cloth it lies deeper.
                for (p, n) in body.pos.iter_mut().zip(&body.nrm) {
                    if !tailor.shows_skin(*p) {
                        *p = *p - *n * if p.y < fig.y(0.60) { 0.009 } else { 0.005 };
                    }
                }
            }
            for (n, p) in body.nrm.iter_mut().zip(&body.pos) {
                let near = ramp(-0.40, -0.20, (p.y - fig.chin) / fig.head) * ramp(0.26, 0.16, p.x.abs() / fig.head);
                *n = n.lerp(head::neck_normal(*n).normalized(), near).normalized();
            }
            (body, patches)
        });
        let colours = Colours { skin: self.face.skin, under: (!whole).then_some(self.outfit.under), warmth: 0.8, straps: !matches!(self.outfit.top, Top::TShirt | Top::Sailor | Top::Gown | Top::Tunic | Top::Kimono) && self.outfit.neckline.is_none(), tan: self.tan, nails: self.nails };
        let s = &self.shape;
        let body_key = format!("body {:?} {colours:?}", (s.male, s.muscle, s.heads, s.bust.min(1.0), whole));
        self.add(&mut m, "body", body, Toon { name: "body", image: Image::flat(self.face.skin), shade: skin_shade, line, ink, line_mask: None, double_sided: false });
        // Its picture is painted while hair is made.
        let ((), body_paint) = both(|| {
            if let Some(light) = self.tan {
                self.add(&mut m, "tan_lines", tailor.strap_marks(), Toon { name: "tan_lines", image: Image::flat(light), shade: skin_shade, line: 0.0, ink, line_mask: None, double_sided: false });
            }
            self.bust(&mut m, &fig);
            self.head(&mut m, &fig, line, ink);
            // Under a swimming cap no hair is seen.
            if !self.extras.iter().any(|e| matches!(e.what, crate::worn::Thing::SwimCap | crate::worn::Thing::SwimHood)) { self.hair(&mut m, &fig, line) }
            self.extras(&mut m, &fig, line);
        }, || painted_once(&body_key, || skin::paint(colours, &fig, &patches)));
        m.toons[0].image = body_paint;
        for (k, Piece { name, mesh, image, double_sided }) in clothes.into_iter().enumerate() {
            let ink = times(image.average(), 0.38);
            // Wide sleeves fold over themselves when an arm bends: their lining draws no line.
            let line_mask = (name == "sleeves").then(|| painted_once("sleeve lines", || Image::paint(64, 4, |u, _| [f64::from(u8::from(u < 0.45)); 3])));
            self.add(&mut m, name, mesh, Toon { name, shade: crate::cloth::relief::Shades::of(image.average()).shade(), image, line, ink, line_mask, double_sided });
            let n = m.toons.len();
            m.maps.resize(n, None);
            m.stuffs.resize(n, None);
            m.maps[n - 1] = heights.get(k).filter(|h| h.0 == name).and_then(|h| h.1.clone());
            m.stuffs[n - 1] = tailor.made_of(name).map(Fabric::stuff);
        }
        self.gloves(&mut m, &fig, line);
        self.worn(&mut m, &fig, line);
        m
    }

    /// The same person as a head without hair, whose face lies in no shade of it.
    #[must_use]
    pub fn without_hair(&self) -> Self {
        let hair = crate::hair::Hair { own: false, unseen: true, free: Vec::new(), combs: Vec::new(), strands: Vec::new(), extra: Vec::new(), drawn: None, bangs: crate::hair::Bangs::None, ..self.hair.clone() };
        Self { hair, ..self.clone() }
    }

    /// The body without clothes or hair as a grey mannequin, to judge proportions.
    pub fn mannequin(&self) -> Model {
        self.settled().bare()
    }

    fn bare(&self) -> Model {
        let fig = Figure::new(self.shape);
        let mut m = Model { name: self.name.clone(), bones: fig.bones(), ..Default::default() };
        let line = 0.0042 * fig.head.min(0.30);
        let (mut body, patches) = fig.skin(&m.bones, true, &self.collar(&fig), |_| true);
        body.smooth_normals();
        let colours = Colours { skin: hex(0xd5dae6), under: (!fig.whole()).then_some(hex(0xaab3c8)), warmth: 0.0, straps: true, tan: None, nails: None };
        self.add(&mut m, "body", body, Toon { name: "body", image: skin::paint(colours, &fig, &patches), shade: [0.80, 0.82, 0.90], line, ink: hex(0x3a4560), line_mask: None, double_sided: false });
        self.bust(&mut m, &fig);
        self.head(&mut m, &fig, line, hex(0x3a4560));
        m
    }

    /// What each piece is made of, by its name; nothing for what is no cloth.
    pub fn made_of(&self) -> impl Fn(&str) -> Option<Fabric> + '_ {
        let c = self.settled();
        let fig = Figure::new(c.shape);
        move |name| Tailor { fig: &fig, skin: c.face.skin, bones: &[], outfit: &c.outfit, bench: Default::default() }.made_of(name)
    }

    /// How the cloth of each piece feels, for whoever lets it fall.
    pub fn feels(&self) -> impl Fn(&str) -> crate::sim::Feel + '_ {
        let c = self.settled();
        let fig = Figure::new(c.shape);
        let k = self.drape;
        move |name| {
            let tailor = Tailor { fig: &fig, skin: c.face.skin, bones: &[], outfit: &c.outfit, bench: Default::default() };
            let mut f = tailor.made_of(name).unwrap_or(Fabric::Cotton).feel();
            f.full = f.full.map(|v| v * k.folds as f32);
            // What is worn tighter than usual is cut smaller than whoever wears it.
            let tight = match name { "top" => 1.0 - c.outfit.fit, "coat" => c.outfit.coat.map_or(0.0, |k| 1.0 - k.fit), _ => 0.0 }.max(0.0) as f32;
            f.full = [f.full[0] * (1.0 - tight).max(0.0), f.full[1] - 0.22 * tight];
            f.weight *= k.weight as f32;
            f
        }
    }

    /// The whole skin at rest, also what clothes hide: cloth is kept out of it. Nobody sees it, and no
    /// file holds it.
    pub fn wall(&self) -> Mesh {
        let c = self.settled();
        let fig = Figure::new(c.shape);
        let bones = fig.bones();
        let mut m = fig.skin(&bones, true, &c.collar(&fig), |_| true).0;
        m.smooth_normals();
        m
    }

    /// How what is worn close fits: it was pulled on when it was made, see [`crate::cloth::Tailor::fits`].
    pub fn pressed(&self, m: &Model) -> Vec<crate::sim::Fit> {
        let c = self.settled();
        let fig = Figure::new(c.shape);
        let tailor = Tailor { fig: &fig, skin: c.face.skin, bones: &m.bones, outfit: &c.outfit, bench: Default::default() };
        let suits = tailor.fits();
        if suits.is_empty() { return Vec::new() }
        m.parts.iter().enumerate().filter(|(_, p)| matches!(p.name, "swimsuit" | "swim_top" | "swim_bottom")).filter_map(|(part, p)| {
            let all: Vec<[f64; 2]> = p.mesh.pos.iter().map(|q| tailor.pressed(&suits, *q)).collect();
            let top = (0..all.len()).max_by(|a, b| all[*a][0].total_cmp(&all[*b][0]))?;
            let mut off: Vec<f64> = all.iter().map(|a| a[1]).collect();
            off.sort_by(f64::total_cmp);
            // Cut a little smaller than the body, more so round it than along it.
            let feel = tailor.made_of(p.name)?.feel();
            let drawn = [0.16_f32, 0.09];
            Some(crate::sim::Fit { name: p.name, part, drawn, pull: feel.weft * drawn[0], at: p.mesh.skin[top][0].0, tight: 0.85 * all[top][0] as f32, off: off[off.len() / 2] as f32, map: all.iter().map(|a| 0.85 * a[0] as f32).collect() })
        }).collect()
    }

    /// Which of the places that whoever is dressed keeps covered are not, in a figure at rest: seen from
    /// straight in front or behind, cloth has to lie before the skin there.
    pub fn uncovered(&self, m: &Model) -> Vec<&'static str> {
        let fig = Figure::new(self.settled().shape);
        let wall = self.wall();
        let cloth: Vec<[Vec3; 3]> = m.parts.iter().filter(|p| crate::finish::belongs(p.name, "clothes") && p.name != "tan_lines").flat_map(|p| p.mesh.triangles().map(|t| t.map(|i| p.mesh.pos[i as usize]))).collect();
        let (low, wide) = (wall.pos.iter().filter(|p| p.x.abs() < 0.004 && fig.share(p.y) > 0.40).map(|p| p.y).fold(f64::MAX, f64::min), fig.shoulder().x);
        let all = |of: &dyn Fn(&Vec3) -> bool| -> Vec<Vec3> { wall.pos.iter().zip(&wall.nrm).filter(|(p, _)| of(p)).map(|(p, _)| *p).collect() };
        let tip = all(&|p| p.x > 0.20 * wide && p.x < 0.80 * wide && (0.78..0.90).contains(&fig.share(p.y))).into_iter().max_by(|a, b| a.z.total_cmp(&b.z)).unwrap_or(Vec3::ZERO);
        let seat = all(&|p| p.x > 0.20 * wide && p.x < 0.60 * wide && (0.015..0.09).contains(&(p.y - low))).into_iter().min_by(|a, b| a.z.total_cmp(&b.z)).unwrap_or(Vec3::ZERO);
        let near = |c: Vec3, r: f64, z: f64| all(&|p| v(p.x.abs() - c.x, p.y - c.y, p.z - c.z).len() < r && p.z * z > 0.0);
        let covered = |p: &Vec3, z: f64| cloth.iter().any(|t| crate::worn::hit(v(p.x + 1e-5, p.y + 1e-5, p.z + 0.4 * z), v(0.0, 0.0, -z), *t).is_some_and(|r| r < 0.4015));
        let mut out = Vec::new();
        for (name, places, z) in [("bust", if fig.male < 0.5 { near(tip, 0.030, 1.0) } else { Vec::new() }, 1.0), ("crotch", all(&|p| p.x.abs() < 0.10 * wide && p.z > 0.0 && (0.004..0.035).contains(&(p.y - low))), 1.0), ("seat", near(seat, 0.030, -1.0), -1.0)] {
            if !places.iter().all(|p| covered(p, z)) { out.push(name) }
        }
        out
    }

    pub(crate) fn add(&self, m: &mut Model, name: &'static str, mut mesh: Mesh, toon: Toon) {
        if mesh.nrm.is_empty() {
            mesh.smooth_normals();
        }
        m.toons.push(toon);
        m.parts.push(Part { name, mesh, toon: m.toons.len() - 1 });
    }

    /// Where the skin of the body goes over into the neck of the head, the left half of the ring,
    /// and the way down along the neck at each place.
    fn collar(&self, fig: &Figure) -> Vec<[Vec3; 2]> {
        let h = Head { neck: fig.neck(), ..Head::plain(&self.face) };
        let at = |a: f64, r: f64| { let p = fig.head_at(h.at(a, r)); v(if a.sin() < 1e-9 { 0.0 } else { p.x }, p.y, p.z) };
        let around = Head::columns();
        around[..=around.len() / 2].iter().map(|a| { let p = at(*a, head::COLLAR); [p, p - at(*a, head::COLLAR + 0.2)] }).collect()
    }

    pub fn head(&self, m: &mut Model, fig: &Figure, line: f64, ink: Rgb) {
        let bone = m.bones.iter().position(|b| b.name == "head").expect("head bone") as u8;
        let bones = m.bones.clone();
        let f = &self.face;
        let h = Head { neck: fig.neck(), tuck: self.hair.over_ears(), ..Head::plain(f) };
        // Each eye turns on a bone of its own.
        let eyes = [("leftEye", 1.0), ("rightEye", -1.0)].map(|(name, side)| {
            m.bones.push(Bone { name: name.into(), parent: Some(bone as usize), at: fig.head_at(h.pivot(side)), human: true, follows: None });
            (m.bones.len() - 1) as u8
        });
        let calm = Expression::CALM;
        let build = |e: &Expression| {
            let mut p = h.build(e);
            if e.iris != 1.0 {
                let small = Face { iris_size: f.iris_size * e.iris, ..*f };
                let q = Head { face: &small, ..h }.build(e);
                (p.white, p.iris, p.shine) = (q.white, q.iris, q.shine);
            }
            [("face", p.skin), ("neck", p.neck), ("eye_white", p.white), ("iris", p.iris), ("eye_shine", p.shine), ("lash", p.lash), ("brow", p.brow), ("lid_line", p.line), ("mouth", p.mouth)]
        };
        let first = m.parts.len();
        // What its pictures show of a face: most measures leave them as they are.
        let of = f.in_paint();
        let kept_mask = |key: &str, paint: &dyn Fn() -> Image| painted_once(key, paint);
        // The face at rest and what every look moves on it, which is most of the work of a character.
        let form = f.in_form();
        let (base, shapes) = made_once(format!("head {form:?} {:?} {} {}", fig.neck(), h.tuck, fig.head), || {
            let base = build(&calm);
            let shapes: Vec<(&'static str, Moves)> = crate::faces::NAMED.iter().map(|(name, x)| (*name, moved(&build(x), &base, fig.head))).collect();
            (base, shapes)
        });
        let lit = [1.0; 3];
        // Face and neck share the light where they meet.
        let mut whole = base[0].1.clone();
        whole.append(&base[1].1);
        whole.smooth_normals();
        let cut = base[0].1.pos.len();
        for (name, mut g) in base.clone() {
            match name {
                "face" => g.nrm = whole.nrm[..cut].to_vec(),
                "neck" => g.nrm = whole.nrm[cut..].to_vec(),
                _ => g.smooth_normals(),
            }
            g.pos.iter_mut().for_each(|p| *p = fig.head_at(*p));
            g.skin = vec![[(bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; g.pos.len()];
            if matches!(name, "eye_white" | "iris" | "eye_shine") {
                // The light on the eye follows only half the way: it belongs to the lamp.
                let own = if name == "eye_shine" { 0.6 } else { 1.0 };
                for (s, p) in g.skin.iter_mut().zip(&g.pos) {
                    *s = [(eyes[usize::from(p.x < 0.0)], own), (bone, 1.0 - own), (0, 0.0), (0, 0.0)];
                }
            }
            if name == "neck" {
                // The jaw goes with the head, the neck bends with the body it grows out of.
                for ((s, p), uv) in g.skin.iter_mut().zip(&g.pos).zip(&g.uv) {
                    let own = ramp(0.40, 0.62, f64::from(uv[1]));
                    let mut w: Vec<(u8, f64)> = fig.skin_at(&bones, *p).iter().map(|e| (e.0, f64::from(e.1) * (1.0 - own))).collect();
                    match w.iter_mut().find(|e| e.0 == bone) { Some(e) => e.1 += own, None => w.push((bone, own)) }
                    *s = crate::body::pack(w);
                }
            }
            let flat = |c: Rgb| Image::flat(c);
            // Each picture is painted again only when something it shows has changed.
            let kept = |paint: &dyn Fn() -> Image| painted_once(&format!("{name} {of:?}"), paint);
            let kept_iris = |paint: &dyn Fn() -> Image| painted_once(&format!("{name} {:?} {} {} {of:?}", f.gaze, f.look, f.much), paint);
            let (image, shade, line, mask) = match name {
                // The light throws no shade on a face and the neck under it: all of it is painted.
                "face" => {
                    let bare = head::skin_picture(f);
                    let skin = if self.marks.is_empty() { bare } else { painted_once(&format!("{name} {of:?} {:?} {:?}", f.brow, self.marks), || crate::marks::over(&bare, f, &self.marks)) };
                    (skin, lit, line, Some(kept_mask("face mask", &head::line_mask)))
                }
                "neck" => (painted_once(&format!("neck {:?} {}", f.skin, f.kin), || head::paint_neck(f.skin, f.kin)), lit, line, Some(kept_mask("neck mask", &head::neck_mask))),
                "eye_white" => (kept(&|| crate::eyes::paint_white(f)), lit, 0.0, None),
                "iris" => (kept_iris(&|| crate::eyes::paint_iris(f)), lit, 0.0, None),
                "eye_shine" => (flat([1.0; 3]), lit, 0.0, None),
                "lash" => (flat(f.lash), lit, 0.0, None),
                "brow" => (flat(f.brow), lit, 0.0, None),
                "lid_line" => (flat(mix3(tint(f.skin, [0.86, 0.68, 0.62]), f.lash, 0.95 * (f.fold - 1.0).clamp(0.0, 0.8))), lit, 0.0, None),
                _ => (painted_once(&format!("mouth {:?} {:?}", f.skin, f.lips), || head::paint_mouth(f)), lit, 0.0, None),
            };
            self.add(m, name, g, Toon { name, image, shade, line, ink, line_mask: mask, double_sided: name == "lash" });
        }
        // Where the body goes over into the neck both have one light.
        let [body, neck] = [m.parts.iter().position(|p| p.name == "body"), m.parts.iter().position(|p| p.name == "neck")];
        if let (Some(b), Some(n)) = (body, neck) {
            let key = |p: Vec3| [p.x, p.y, p.z].map(|c| (c * 2e5).round() as i64);
            let ring: std::collections::HashSet<_> = self.collar(fig).into_iter().flat_map(|[p, _]| [key(p), key(v(-p.x, p.y, p.z))]).collect();
            let mut whole = m.parts[b].mesh.clone();
            let cut = whole.pos.len();
            whole.append(&m.parts[n].mesh);
            whole.smooth_normals();
            // The line round the neck keeps its thickness on the way to where they meet.
            let g = &mut m.parts[n].mesh;
            for (k, uv) in g.nrm.iter_mut().zip(&g.uv) {
                *k = k.lerp(head::neck_normal(*k).normalized(), ramp(0.45, 0.02, f64::from(uv[1]))).normalized();
            }
            for (part, from) in [(b, 0), (n, cut)] {
                let g = &mut m.parts[part].mesh;
                for (i, _) in g.pos.iter().enumerate().filter(|(_, p)| ring.contains(&key(**p))) {
                    // Turned up like those beside them, or the light would cut a dark wedge there.
                    g.nrm[i] = head::neck_normal(whole.nrm[from + i]).normalized();
                }
            }
            // Throat and nape run through the ring without a step.
            let up = |p: Vec3| (p.y - fig.chin) / fig.head;
            let body_free: Vec<f64> = m.parts[b].mesh.pos.iter().map(|p| ramp(-0.36, -0.22, up(*p)) * ramp(0.34, 0.24, p.x.abs() / fig.head)).collect();
            let neck_free: Vec<f64> = m.parts[n].mesh.uv.iter().map(|uv| { let (u, w) = (f64::from(uv[0]), f64::from(uv[1])); mix(ramp(0.52, 0.34, w), ramp(0.985, 0.80, w), ramp(0.50, 0.62, u)) }).collect();
            let (low, high) = m.parts.split_at_mut(b.max(n));
            let (one, two) = if b < n { (&mut low[b].mesh, &mut high[0].mesh) } else { (&mut high[0].mesh, &mut low[n].mesh) };
            crate::fair::across(one, two, 14, [&|i| body_free[i], &|i| neck_free[i]]);
        }
        let own = |x: &Expression| made_once(format!("look {form:?} {:?} {} {} {x:?}", fig.neck(), h.tuck, fig.head), || moved(&build(x), &base, fig.head));
        let mut add = |name, moves: Moves| m.shapes.push(Shape { name, leaves: crate::faces::leaves(name, &self.faces), moves: moves.into_iter().map(|(k, d)| (first + k, d)).collect() });
        for (name, moves) in shapes {
            // Some may have been made anew.
            let moves = self.faces.iter().find(|x| x.0 == name).map_or(moves, |x| own(&x.1));
            add(name, moves);
        }
        for (name, x) in self.faces.iter().filter(|x| !crate::faces::NAMED.iter().any(|n| n.0 == x.0)) {
            add(name, own(x));
        }
    }

    /// Adds the single movements that face tracking works with. No picture shows them, so they are
    /// made only for the file.
    pub fn track(&self, m: &mut Model) {
        self.settled().tracked(m);
    }

    fn tracked(&self, m: &mut Model) {
        let Some(first) = m.parts.iter().position(|p| p.name == "face") else { return };
        let fig = Figure::new(self.shape);
        let relief = Relief::new(&self.face);
        let h = Head { neck: fig.neck(), tuck: self.hair.over_ears(), relief: Some(&relief), ..Head::plain(&self.face) };
        let calm = h.build(&Expression::CALM);
        for (name, x) in crate::faces::TRACKED {
            let from = crate::faces::from(name);
            let rest: Vec<(usize, Mesh)> = h.moved(&from, &calm);
            let moves = h
                .moved(&x, &calm)
                .into_iter()
                .filter_map(|(k, a)| {
                    let own = match k { 0 => &calm.skin, 1 => &calm.neck, 5 => &calm.lash, 6 => &calm.brow, 7 => &calm.line, _ => &calm.mouth };
                    // Most start from the calm face, one from an open mouth.
                    let b = if from == Expression::CALM { own } else { rest.iter().find(|r| r.0 == k).map_or(own, |r| &r.1) };
                    let d: Vec<Vec3> = a.pos.iter().zip(&b.pos).map(|(a, b)| (*a - *b) * fig.head).collect();
                    d.iter().any(|d| d.len() > 2e-5).then_some((first + k, d))
                })
                .collect();
            m.shapes.push(Shape { name, leaves: ["none"; 2], moves });
        }
    }

    /// Lets the bust of a grown woman swing a little and come to rest: a small one is firm, a large
    /// one slower and wider in its moves.
    fn bust(&self, m: &mut Model, fig: &Figure) {
        let Some([root, tip]) = fig.breast() else { return };
        let size = ramp(0.3, 2.6, self.shape.bust);
        let sway = self.shape.sway;
        // As many turns to and fro in a second as a body of that size makes, somewhat more than in
        // life, as on finished avatars; VRM counts the pull for a joint of one metre.
        let beat = mix(5.0, 3.5, size);
        let stiffness = (2.0 * std::f64::consts::PI * beat / 60.0).powi(2) * (tip - root).len() * 60.0;
        for side in ["left", "right"] {
            let of = |n: &str| m.bones.iter().position(|b| b.name == format!("{side}{n}")).expect("bone of the bust");
            let bones = vec![of("Bust"), of("BustEnd")];
            m.springs.push(Spring { name: format!("bust_{side}"), bones, stiffness: stiffness / sway.max(0.2), drag: mix(0.11, 0.08, size), gravity: 0.0, limit: mix(11.0, 16.0, size) * sway, room: vec![0.0; 2], meets: Vec::new() });
        }
    }

    /// The body as round pieces that hair slides off: head, neck, chest, shoulders and arms, with
    /// room for what is worn over them.
    fn balls(&self, m: &Model, fig: &Figure) -> Vec<Ball> {
        let bone = |n: &str| m.bones.iter().position(|b| b.name == n).expect("humanoid bone");
        let cloth = 0.018 + match self.outfit.top { _ if self.outfit.coat.is_some() => 0.022, Top::Hoodie => 0.026, Top::Blazer => 0.017, Top::Sweater => 0.014, _ => 0.0 };
        let (h, hd) = (fig.head, |x: f64, y: f64, z: f64| fig.head_at(v(x, y, z)));
        let f = &self.face;
        let mut out = vec![
            Ball { bone: bone("head"), a: hd(0.0, 0.585, -0.265), b: hd(0.0, 0.585, -0.405), r: 0.366 * h * f.width.min(1.0) },
            // The face from the brow to the jaw.
            Ball { bone: bone("head"), a: hd(0.0, 0.44, -0.185), b: hd(0.0, 0.27, -0.175), r: 0.262 * h * f.width.min(1.0) },
            Ball { bone: bone("neck"), a: v(0.0, fig.y(0.955), fig.g(-0.026)), b: hd(0.0, 0.10, -0.32), r: 0.165 * h },
        ];
        // Across the trunk, as deep as it is and as wide.
        let form = fig.torso(cloth);
        for (name, share) in [("hips", 0.60), ("hips", 0.65), ("spine", 0.70), ("chest", 0.76), ("chest", 0.82), ("upperChest", 0.875), ("upperChest", 0.920)] {
            let [_, wide, front, back, _] = crate::mesh::lookup(&form.0, fig.y(share));
            let r = 0.5 * (front - back);
            let at = |x: f64| v(x, fig.y(share), 0.5 * (front + back));
            let half = (wide - r).max(0.001);
            out.push(Ball { bone: bone(name), a: at(half), b: at(-half), r });
        }
        let s = form.1;
        if s.out > 0.004 {
            let r = 0.9 * s.wide + cloth;
            let front = form.at(form.angle(s.x, s.y), s.y).z;
            for side in [1.0, -1.0] {
                let at = v(side * s.x, s.y, front + s.at(s.x, s.y) * 0.0 - r);
                out.push(Ball { bone: bone("upperChest"), a: at, b: at, r });
            }
        }
        let (joint, long) = (fig.shoulder(), fig.arm_length());
        for (side, x) in [("left", 1.0), ("right", -1.0)] {
            let n = |b: &str| bone(&format!("{side}{b}"));
            let at = |along: f64| v((joint.x + along * long) * x, joint.y, joint.z);
            let width = fig.shape.arm_width.max(1.0) * (1.0 + 0.30 * fig.shape.muscle * fig.male);
            out.push(Ball { bone: n("Shoulder"), a: v(fig.g(0.030) * x, joint.y + fig.g(0.004), joint.z), b: at(0.0), r: fig.g(0.030) * (1.0 + 0.20 * fig.shape.muscle * fig.male) + cloth });
            out.push(Ball { bone: n("UpperArm"), a: at(0.0), b: at(0.50), r: fig.g(0.031) * width + cloth });
            out.push(Ball { bone: n("LowerArm"), a: at(0.50), b: at(1.0), r: fig.g(0.026) * width + cloth });
            // The palm and the fingers: a hand in the hair pushes the locks aside.
            let bone_at = |b: &str| m.bones[n(b)].at;
            let (palm, tip) = (bone_at("MiddleProximal"), bone_at("MiddleDistal"));
            out.push(Ball { bone: n("Hand"), a: at(1.0).lerp(palm, 0.25), b: palm, r: fig.g(0.0150) * fig.shape.hands });
            out.push(Ball { bone: n("MiddleProximal"), a: palm, b: tip, r: fig.g(0.0090) * fig.shape.hands });
        }
        out
    }

    /// Keeps locks on the chest or on the back instead of sinking into the shoulders. Told whether a
    /// lock falls in front, and whether it was made by hand: that one keeps its line where it is out
    /// already, however often it is asked.
    pub(crate) fn clearing<'a>(&self, fig: &'a Figure) -> impl Fn(Vec3, bool, bool) -> Vec3 + 'a {
        let room = fig.torso(0.031 + if self.outfit.top == Top::Hoodie || self.outfit.coat.is_some() { 0.016 } else { 0.0 });
        move |p: Vec3, in_front: bool, by_hand: bool| {
            let w = fig.head_at(p);
            let share = fig.share(w.y);
            if !(0.57..1.05).contains(&share) {
                return p;
            }
            let [_, wide, front, back, _] = crate::mesh::lookup(&room.0, fig.y(share.min(0.952)));
            let front = front + room.1.at(w.x, w.y);
            // Hanging arms make the shoulders wider than the ribs.
            let wide = wide.max(fig.shoulder().x + fig.g(0.040) * ramp(0.70, 0.86, share));
            let mid = 0.5 * (front + back);
            let round = (1.0 - (w.x.abs() / wide).raised(2.6)).max(0.0).raised(1.0 / 2.6);
            // Up at the neck it only begins to count.
            let over = ramp(1.05, 0.945, share);
            let give = if by_hand { fig.g(0.10) * (1.0 - over) } else { 0.0 };
            let z = if in_front { w.z.max(mid + (front - mid) * round - give) } else { w.z.min(mid + (back - mid) * round + give) };
            let z = if by_hand { z } else { w.z + (z - w.z) * over };
            v(p.x, p.y, (z - fig.g(crate::body::HEAD_Z)) / fig.head - crate::body::NECK_Z)
        }
    }

    /// The shade the hair throws on forehead and cheeks, laid on the picture of the face, which is the
    /// face as seen from in front. Without it hair looks like a hat.
    fn shade_face(&self, m: &mut Model, hair: &[&Mesh]) {
        let Some(t) = m.parts.iter().find(|p| p.name == "face").map(|p| p.toon) else { return };
        let on = crate::hair::before_the_face(hair);
        let sum = on.iter().enumerate().fold(0u64, |a, (i, v)| a.wrapping_mul(31).wrapping_add((*v * 16.0) as u64 + i as u64 % 7));
        let face = m.toons[t].image.clone();
        let tone = mix3([0.955, 0.80, 0.79], [1.0; 3], 0.08);
        m.toons[t].image = made_once(format!("shade on the face {:x} {sum:x}", face.digest()), || {
            face.over(|u, y, c| {
                // The ear and the rims of the lids have their places at the lower right.
                if u > 0.885 || y < 0.10 {
                    return c;
                }
                let k = crate::hair::shaded_by(&on, u - 0.5, y);
                if k > 0.0 { mix3(c, [0, 1, 2].map(|i| c[i] * tone[i]), k) } else { c }
            })
        });
    }

    pub fn hair(&self, m: &mut Model, fig: &Figure, line: f64) {
        let bone = m.bones.iter().position(|b| b.name == "head").expect("head bone") as u8;
        let clear = self.clearing(fig);
        let mut h = self.hair.build(&Head { neck: fig.neck(), tuck: self.hair.over_ears(), ..Head::plain(&self.face) }, &clear);
        // A mesh can name 256 bones. Where there are more, the shortest locks go with the head.
        let room = 250_usize.saturating_sub(m.bones.len() + Press::bones(&self.extras));
        while h.chains.iter().map(|c| c.joints.len()).sum::<usize>() > room {
            let long = |c: &crate::hair::Chain| c.joints.windows(2).map(|w| (w[1] - w[0]).len()).sum::<f64>();
            let Some(k) = (0..h.chains.len()).min_by(|a, b| long(&h.chains[*a]).total_cmp(&long(&h.chains[*b]))) else { break };
            h.chains.remove(k);
            for s in h.swing.iter_mut().chain(h.trims.iter_mut().chain(&mut h.dyed).flat_map(|t| t.1.iter_mut())) {
                *s = s.filter(|s| s.0 != k).map(|(c, t)| (c - usize::from(c > k), t));
            }
        }
        if !self.hair.unseen {
            self.shade_face(m, &std::iter::once(&h.hair).chain(h.dyed.iter().map(|d| &d.0)).collect::<Vec<_>>());
        }
        // The hair takes the form of the head under it.
        let bend = Bend::new(&self.face);
        // A hat presses it down.
        let press = Press::new(&self.extras);
        let tails: Vec<bool> = h.chains.iter().map(|c| c.zone == Zone::Tail).collect();
        let of = |s: &Option<(usize, f64)>| s.is_some_and(|s| tails[s.0]);
        for (m, swing) in std::iter::once((&mut h.hair, &h.swing)).chain(h.trims.iter_mut().chain(&mut h.dyed).map(|t| (&mut t.0, &t.1))) {
            for (p, s) in m.pos.iter_mut().zip(swing) {
                *p = bend.hair(press.at(*p, of(s)));
            }
        }
        for c in &mut h.chains {
            let tail = c.zone == Zone::Tail;
            c.joints.iter_mut().for_each(|p| *p = bend.hair(press.at(*p, tail)));
        }
        for g in std::iter::once(&mut h.hair).chain(h.dyed.iter_mut().map(|d| &mut d.0)) {
            lit_hair(g);
        }
        // Every lock hangs on bones of its own.
        let mut balls = self.balls(m, fig);
        let body = balls.len();
        let mut chains: Vec<Vec<u8>> = Vec::new();
        for (c, chain) in h.chains.iter().enumerate() {
            let mut ids = Vec::new();
            let mut parent = bone as usize;
            for (k, p) in chain.joints.iter().enumerate() {
                m.bones.push(Bone { name: format!("hair{c}_{k}"), parent: Some(parent), at: fig.head_at(*p), human: false, follows: None });
                parent = m.bones.len() - 1;
                ids.push(parent);
            }
            chains.push(ids.iter().map(|i| *i as u8).collect());
            // How it moves: the fringe a little, long hair a lot, and all of it back to its shape. A
            // little firmer than on finished avatars, whose hair has no shape of its own to lose.
            let long = chain.joints.windows(2).map(|w| (w[1] - w[0]).len()).sum::<f64>();
            let (stiffness, drag, limit) = match chain.zone {
                Zone::Fringe => (0.66, 0.30, 18.0),
                Zone::Side => (mix(0.92, 0.70, ramp(0.3, 1.0, long)), 0.33, 20.0),
                Zone::Back => (mix(1.00, 0.76, ramp(0.3, 1.4, long)), 0.33, mix(18.0, 34.0, ramp(0.5, 1.2, long))),
                Zone::Tail => (0.64, 0.26, 27.0),
                Zone::Spike | Zone::Fixed => (0.90, 0.28, 15.0),
                Zone::Stray => (0.68, 0.21, 26.0),
            };
            let asked = self.hair.moves(chain.zone);
            let (stiffness, drag, limit) = (stiffness * asked.stiff.unwrap_or(1.0), asked.drag.unwrap_or(drag), asked.limit.unwrap_or(limit));
            // It meets what it hangs clear of at rest, and keeps no more room than it has there.
            let at: Vec<Vec3> = chain.joints.iter().map(|p| fig.head_at(*p)).collect();
            let mut meets: Vec<usize> = (0..body).filter(|b| at[1..].iter().all(|p| balls[*b].off(*p) >= 0.0)).collect();
            let thick = chain.thick * fig.head;
            let mut room: Vec<f64> = at[1..].iter().map(|p| meets.iter().map(|b| balls[*b].off(*p)).fold(thick.max(0.008) + 0.010, f64::min)).collect();
            // Where it lies closer at rest it gets a smaller ball of its own in the same place, so that it
            // never sinks deeper into face, neck or shoulders than it is made to lie.
            for b in (0..body).filter(|b| !meets.contains(b)).collect::<Vec<_>>() {
                let ball = balls[b];
                let r = at[1..].iter().zip(&room).map(|(p, room)| ball.off(*p) + ball.r - room).fold(f64::MAX, f64::min) - 0.0010;
                if r > 0.45 * ball.r {
                    meets.push(balls.len());
                    balls.push(Ball { r, ..ball });
                }
            }
            if let Some(k) = asked.room {
                room.iter_mut().for_each(|r| *r *= k);
            }
            room.push(0.0);
            m.springs.push(Spring { name: format!("{:?}{c}", chain.zone).to_lowercase(), bones: ids, stiffness, drag, gravity: asked.gravity.unwrap_or(0.0), limit, room, meets });
        }
        m.balls = balls;
        // The bones of a point: the head, or two neighbours of its chain.
        let swung = |chains: &[Vec<u8>], s: &Option<(usize, f64)>| match s {
            None => [(bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)],
            Some((c, t)) => {
                let ids = &chains[*c];
                let k = (t.max(0.0) as usize).min(ids.len() - 2);
                let f = if *t < 0.0 { ramp(-1.0, 0.0, *t) } else { t - k as f64 } as f32;
                let (from, to) = if *t < 0.0 { (bone, ids[0]) } else { (ids[k], ids[k + 1]) };
                [(from, 1.0 - f), (to, f), (0, 0.0), (0, 0.0)]
            }
        };
        h.hair.skin = h
            .swing
            .iter()
            .map(|s| swung(&chains, s))
            .collect();
        h.hair.pos.iter_mut().for_each(|p| *p = fig.head_at(*p));
        let c = self.hair.color;
        // Finer than on skin and cloth: hair has many edges.
        let toon = Toon { name: "hair", image: painted_once(&self.hair.in_paint(self.face.skin), || paint_hair(&self.hair, self.face.skin)), shade: crate::paint::in_shade(c, 0.62), line: 0.6 * line, ink: mix3(times(c, 0.60), [0.20, 0.10, 0.18], 0.22), line_mask: None, double_sided: false };
        self.add(m, "hair", h.hair, toon);
        for (((mut g, at), [c, tips]), name) in std::mem::take(&mut h.dyed).into_iter().zip(self.hair.palette()).zip(DYED) {
            if g.pos.is_empty() {
                continue;
            }
            g.pos.iter_mut().for_each(|p| *p = fig.head_at(*p));
            g.skin = at.iter().map(|s| swung(&chains, s)).collect();
            let own = Hair { color: c, tips, dye: Vec::new(), ..self.hair.clone() };
            let image = painted_once(&own.in_paint(self.face.skin), || paint_hair(&own, self.face.skin));
            self.add(m, name, g, Toon { name, image, shade: crate::paint::in_shade(c, 0.62), line: 0.6 * line, ink: mix3(times(c, 0.60), [0.20, 0.10, 0.18], 0.22), line_mask: None, double_sided: false });
        }
        let color = self.hair.tie.or(self.hair_bow).unwrap_or(self.outfit.neck_color);
        for ((mut g, at), (name, color, shade)) in h.trims.into_iter().zip([("hair_ties", color, [0.74, 0.67, 0.80]), ("hair_gold", self.hair.metal, [0.62, 0.50, 0.46]), ("hair_pearls", hex(0xf4ece0), [0.80, 0.74, 0.80])]) {
            if g.pos.is_empty() {
                continue;
            }
            g.pos.iter_mut().for_each(|p| *p = fig.head_at(*p));
            g.skin = at.iter().map(|s| swung(&chains, s)).collect();
            self.add(m, name, g, Toon { name, image: Image::flat(color), shade, line: if name == "hair_ties" { line } else { 0.6 * line }, ink: times(color, 0.38), line_mask: None, double_sided: false });
        }
    }
}

impl Character {
    /// Glasses, cat ears and a hair bow, all fixed to the head.
    fn extras(&self, m: &mut Model, fig: &Figure, line: f64) {
        let bone = m.bones.iter().position(|b| b.name == "head").expect("head bone") as u8;
        let puff = 0.05 * self.hair.volume;
        let bend = Bend::new(&self.face);
        let mut fix = |name: &'static str, mut g: Mesh, image: Image, both: bool| {
            g.pos.iter_mut().for_each(|p| *p = fig.head_at(*p));
            g.skin = vec![[(bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; g.pos.len()];
            let ink = times(image.average(), 0.38);
            self.add(m, name, g, Toon { name, image, shade: [0.76, 0.70, 0.82], line, ink, line_mask: None, double_sided: both });
        };
        if let Some(c) = self.glasses {
            let f = &self.face;
            let mut g = Mesh::default();
            let [at, _] = head::eye(f.kin);
            let (ex, ey) = (0.97 * at[0], at[1] - 0.004);
            let (w, h) = (0.108 * f.eye_width.max(0.95), 0.079 * f.eye_height.clamp(0.94, 1.4));
            // The lenses follow the curve of the face a little ahead of the lashes.
            let front = |x: f64| 0.126 - 1.15 * (x.abs() - 0.04).max(0.0).powi(2);
            for s in [1.0, -1.0] {
                let at = |t: f64| {
                    let (sn, cs) = (t * 2.0 * PI).sin_cos();
                    let soft = |x: f64| x.signum() * x.abs().raised(0.78);
                    let x = s * ex + w * soft(cs);
                    v(x, ey + h * soft(sn), front(x))
                };
                let rim: Vec<Vec3> = (0..=36).map(|i| at(f64::from(i) / 36.0)).collect();
                g.append(&cord(&rim, |_| 0.0024));
                let out = s * (ex + w);
                let arm = [v(out, ey + 0.028, front(out)), v(s * 0.32, ey + 0.032, 0.0), v(s * 0.352, ey + 0.034, -0.12), v(s * 0.366, ey + 0.030, -0.27), v(s * 0.362, ey - 0.030, -0.36)];
                g.append(&cord(&arm, |_| 0.0024));
            }
            let gap = ex - w;
            let bridge: Vec<Vec3> = (0..=6).map(|i| { let x = f64::from(i) / 3.0 - 1.0; v(gap * x, ey + 0.016 + 0.010 * (1.0 - x * x), front(0.0) + 0.004) }).collect();
            g.append(&cord(&bridge, |_| 0.0024));
            g.pos.iter_mut().for_each(|p| *p = bend.worn(*p));
            fix("glasses", g, Image::flat(c), false);
        }
        let mut added = vec!["glasses"; usize::from(self.glasses.is_some())];
        if self.cat_ears {
            let mut g = Mesh::default();
            let one = {
                let rings: Vec<Vec<Vec3>> = (0..=9)
                    .map(|j| {
                        let t = f64::from(j) / 9.0;
                        let r = (1.0 - t.raised(1.35)).max(0.015);
                        let c = v(0.215 + 0.045 * t, 0.875 + puff + 0.27 * t, -0.29 + 0.015 * t);
                        (0..16)
                            .map(|k| {
                                let (sn, cs) = (f64::from(k) / 16.0 * 2.0 * PI).sin_cos();
                                // Hollow in front, round behind.
                                let z = if cs > 0.0 { 0.020 * cs - 0.030 * r * (1.0 - sn * sn) } else { 0.075 * cs * r };
                                c + v(0.125 * r * sn, -0.055 * r * sn, z)
                            })
                            .collect()
                    })
                    .collect();
                crate::mesh::tube(&rings, |u, j| [u as f32, (f64::from(j as u32) / 9.0) as f32], true, true)
            };
            g.append(&one);
            g.append(&one.mirrored());
            let (c, pink) = (self.hair.color, tint(self.face.skin, [1.0, 0.74, 0.74]));
            let image = Image::paint(256, 128, |u, w| {
                let x = (u + 0.5).fract() - 0.5;
                mix3(c, pink, crate::paint::edge(x.abs() - 0.155 * (1.0 - 0.55 * w), 0.02) * ramp(0.93, 0.86, w))
            });
            g.pos.iter_mut().for_each(|p| *p = bend.hair(*p));
            fix("cat_ears", g, image, false);
            added.push("cat_ears");
        }
        if let Some(c) = self.hair_bow {
            // On the ties of tied hair, otherwise on the side of the head.
            let spots: Vec<(Vec3, Vec3)> = match self.hair.tails {
                Tails::Twin => vec![(v(0.40, 0.83, -0.32), v(0.45, 0.35, 1.0)), (v(-0.40, 0.83, -0.32), v(-0.45, 0.35, 1.0))],
                Tails::Pony => vec![(v(0.0, 0.96, -0.78), v(0.0, 0.7, -1.0))],
                Tails::Low => vec![(v(0.0, 0.265, -0.755), v(0.0, 0.1, -1.0))],
                Tails::Bun => vec![(v(0.0, 0.43, -0.83), v(0.0, 0.3, -1.0))],
                Tails::HalfUp => vec![(v(0.0, 0.84, -0.90), v(0.0, 0.35, -1.0))],
                _ => vec![(v(0.262 + 0.6 * puff, 0.905 + 0.8 * puff, -0.215), v(0.75, 0.55, 0.75))],
            };
            let mut g = Mesh::default();
            for (at, face) in spots {
                let z = face.normalized();
                let x = Vec3::Y.cross(z).normalized();
                let y = z.cross(x);
                g.append(&bow(Vec3::ZERO, 0.17).mapped(|p| at + x * p.x + y * p.y + z * p.z));
            }
            g.pos.iter_mut().for_each(|p| *p = bend.hair(*p));
            fix("hair_bow", g, Image::flat(c), true);
            added.push("hair_bow");
        }
        // Each of them is one piece: the last ones, in this order.
        let first = m.parts.len() - added.len();
        for (i, name) in added.into_iter().enumerate().filter(|_| !self.places.is_empty()) {
            let after = m.parts.split_off(first + i + 1);
            self.shift(m, name, (first + i, m.bones.len()));
            m.parts.extend(after);
        }
    }
}
