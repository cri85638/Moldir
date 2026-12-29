//! A character as a part of a Sculta scene: Z up and facing `-Y`, with its own pictures and its
//! own file format.

use crate::character::Character;
use crate::finish::Light;
use crate::mesh::{v, Mesh};
use crate::model::{Model, Part, Toon};
use crate::paint::{times, Image, Rgb};
use crate::{parts, toon, vrm};
use sculta_core::math::Vec3;
use sculta_core::mesh::{PolyMesh, Texture};
use sculta_core::scene::Avatar;
use std::sync::Arc;

/// Places something can be fixed to: name, bone, and the offset from the bone in head heights
/// or shares of the girth.
pub const ANCHORS: [&str; 7] = ["head", "face", "chest", "back", "hips", "hand_l", "hand_r"];

/// The finished character: at rest for files, posed for pictures.
#[derive(Debug)]
pub struct Figure {
    rest: Model,
    shown: Model,
    /// The pose it is shown in, bone by bone.
    stand: crate::pose::Pose,
    /// What it was made from, so that it can be changed part by part later.
    pub design: Design,
    /// Bent into its pose, whole and before it is put in its place in the scene.
    bent: Model,
    /// Which parts are shown, where it stands and how far it is turned.
    show: String,
    place: (Vec3, f64),
    /// The same with clothes that have fallen, once somebody looks: in haste, and with all their folds.
    fallen: [std::sync::OnceLock<(Model, Vec<crate::sim::Fit>)>; 2],
    baked: std::sync::OnceLock<Vec<Option<crate::maps::Baked>>>,
    /// The folds of its clothes when it stands at ease, see [`crate::sim::folds`].
    folds: std::sync::OnceLock<Vec<(usize, Mesh, Vec<f32>)>>,
}

/// Everything a character is made of.
#[derive(Debug, Clone)]
pub struct Design {
    pub character: Character,
    /// Props with the place each is fixed to.
    pub props: Vec<(String, Arc<PolyMesh>)>,
    pub pose: String,
    pub face: String,
    /// Where the eyes look: to its left and up, -1 to 1.
    pub look: [f64; 2],
    /// Shape of the left and the right hand, "" as the pose has them.
    pub hands: [String; 2],
}

/// How a character is shown: which parts, and its place in the scene (`turn` in degrees about the
/// vertical).
pub struct Look<'a> {
    pub show: &'a str,
    pub at: Vec3,
    pub turn: f64,
}

fn from_scene(p: Vec3) -> Vec3 {
    v(p.x, p.z, -p.y)
}

fn to_scene(p: Vec3) -> Vec3 {
    v(p.x, -p.z, p.y)
}

/// Leaves out what is not to be shown and puts the rest where it stands in the scene.
fn put(mut m: Model, show: &str, (at, turn): (Vec3, f64)) -> Result<Model, String> {
    parts::keep(&mut m, show)?;
    let (s, c) = turn.to_radians().sin_cos();
    let spin = |p: Vec3| v(p.x * c + p.z * s, p.y, p.z * c - p.x * s);
    for p in &mut m.parts {
        p.mesh.pos.iter_mut().for_each(|p| *p = spin(*p) + at);
        p.mesh.nrm.iter_mut().for_each(|n| *n = spin(*n));
    }
    m.bones.iter_mut().for_each(|b| b.at = spin(b.at) + at);
    Ok(m)
}

impl Figure {
    pub fn new(design: Design, look: &Look) -> Result<Self, String> {
        let c = &design.character;
        // A look at the body alone shows it as a plain mannequin.
        let mut rest = match look.show { "body" => c.mannequin(), "bald" => c.without_hair().build(), _ => c.build() };
        let mut grips = Vec::new();
        for (anchor, mesh) in &design.props {
            fix(&mut rest, anchor, mesh)?;
            match anchor.as_str() {
                "hand_l" => grips.push("left"),
                "hand_r" => grips.push("right"),
                _ => {}
            }
        }
        let asked = parts::Stand { pose: &design.pose, face: &design.face, grips: &grips, hands: [&design.hands[0], &design.hands[1]], look: design.look, joints: &c.joints, taken: &c.grips };
        let (bent, stand) = parts::standing(&rest, &asked)?;
        let place = (from_scene(look.at), look.turn);
        let shown = put(bent.clone(), look.show, place)?;
        Ok(Self { rest, shown, stand, design, bent, show: look.show.into(), place, fallen: Default::default(), baked: Default::default(), folds: Default::default() })
    }

    /// The posed character with its clothes as they hang, lie and fold in the pose. Large pictures and
    /// close-ups take the time that fine folds need.
    pub fn dressed(&self, fine: bool) -> &Model {
        self.fall(fine).map_or(&self.shown, |f| &f.0)
    }

    /// How its clothes fit in this pose; nothing if they do not fall.
    pub fn fits(&self) -> &[crate::sim::Fit] {
        let there = self.fallen.iter().find_map(|f| f.get());
        there.or_else(|| self.fall(false)).map_or(&[], |f| &f.1)
    }

    fn fall(&self, fine: bool) -> Option<&(Model, Vec<crate::sim::Fit>)> {
        let how = &self.design.character.drape;
        if !how.on || !matches!(self.show.as_str(), "all" | "clothes") {
            return None;
        }
        let fine = how.fine_always.unwrap_or(fine);
        Some(self.fallen[usize::from(fine)].get_or_init(|| {
            let c = &self.design.character;
            let mut m = self.bent.clone();
            let how = crate::sim::Drape { edge: if fine { how.edge } else { 0.0 }, ..*how };
            let mut fits = crate::sim::fitted(&self.rest, &c.wall(), &self.stand, &mut m, &how, &c.feels());
            fits.extend(c.pressed(&self.rest));
            // Before pieces are left out: their numbers are those of the whole figure.
            if c.photo.tension { crate::fits::paint(&mut m, &fits) }
            (put(m, &self.show, self.place).unwrap_or_else(|_| self.shown.clone()), fits)
        }))
    }

    /// What its clothes are made of and, once they have fallen, how they fit.
    pub fn told(&self) -> String {
        if self.design.character.photo.tension { self.fits(); }
        let there = self.fallen.iter().find_map(|f| f.get()).map_or(&[][..], |f| &f.1);
        crate::fits::told(&self.design.character, &self.rest, there)
    }

    pub fn triangles(&self) -> usize {
        self.rest.triangles()
    }

    /// The character at rest, arms straight out.
    pub fn rest(&self) -> &Model {
        &self.rest
    }

    /// The character as its file has it.
    pub fn packed(&self) -> Model {
        let o = &self.design.character.file;
        let mut m = self.rest.clone();
        if o.track {
            self.design.character.track(&mut m);
        }
        if o.maps { crate::sim::laid_in_folds(&mut m, self.folds()) }
        if o.swing {
            crate::dangle::hang(&mut m, &self.design.character.wall());
            // A cloth that is wound round shows the leg in its slit.
            crate::dangle::spare(&mut m, self.design.character.outfit.bottom != crate::cloth::Bottom::Sarong);
        }
        // One picture for everything has no room for maps.
        if o.maps && o.atlas == 0 {
            m.baked = self.maps().clone();
            for (t, k) in m.toons.iter_mut().zip(&m.baked) { if let Some(i) = k.as_ref().and_then(|k| k.dyed(&t.image)) { t.image = i } }
        }
        crate::slim::slimmed(m, o)
    }

    /// The maps of its clothes, with the folds they fall into when it stands at ease.
    pub fn maps(&self) -> &Vec<Option<crate::maps::Baked>> {
        self.baked.get_or_init(|| crate::maps::baked(&self.rest, self.folds(), true))
    }

    /// The same without its threads, for a page that draws those by itself.
    pub fn plain_maps(&self) -> Vec<Option<crate::maps::Baked>> {
        crate::maps::baked(&self.rest, self.folds(), false)
    }

    fn folds(&self) -> &[(usize, Mesh, Vec<f32>)] {
        self.folds.get_or_init(|| {
            let c = &self.design.character;
            if c.drape.on { crate::sim::folds(&self.rest, &c.wall(), &c.drape, &c.feels()) } else { Vec::new() }
        })
    }

    /// What a page needs to show it: no face tracking, a picture for every piece, VRM 1.0.
    pub fn view_file(&self) -> Vec<u8> {
        // Cloth that falls on the page keeps out of legs as far as a light net can tell; the rest they give way.
        let mut m = self.rest.clone();
        crate::dangle::spare(&mut m, false);
        vrm::write(&m)
    }

    /// Its face as a small square picture.
    pub fn portrait(&self, size: usize) -> Image {
        toon::portrait(&self.shown, &self.design.character.photo, size)
    }

    /// The pose it is shown in: every bone that is turned, in degrees about X, Y and Z.
    pub fn stand(&self) -> &crate::pose::Pose {
        &self.stand
    }

    /// Pieces that are to be painted but that it does not have.
    pub fn missing(&self) -> Vec<String> {
        self.design.character.missing(&self.rest)
    }

    /// The posed character as an ordinary mesh, one material and picture per piece.
    pub fn mesh(&self) -> PolyMesh {
        let m = &self.shown;
        let mut out = PolyMesh::default();
        for part in &m.parts {
            let t = &m.toons[part.toon];
            let mat = out.materials.len() as u16;
            out.materials.push(sculta_core::mesh::Material {
                name: part.name.into(),
                color: [1.0, 1.0, 1.0, 1.0],
                metallic: 0.0,
                roughness: 0.9,
                double_sided: t.double_sided,
                base_color_tex: Some(Texture { name: part.name.into(), mime: "image/png", data: t.image.png().into(), sampler: [9729, 9987, 10497, 33071] }),
                ..Default::default()
            });
            let base = out.verts.len();
            out.verts.extend(part.mesh.pos.iter().map(|p| to_scene(*p)));
            for q in &part.mesh.quads {
                let n = if q[2] == q[3] { 3 } else { 4 };
                out.faces.push(sculta_core::mesh::Face {
                    verts: q[..n].iter().map(|i| *i as usize + base).collect(),
                    lineage: out.faces.len() as _,
                    tags: [part.name.into()].into_iter().collect(),
                    op_id: 0,
                    mat_id: mat,
                    uvs: q[..n].iter().map(|i| part.mesh.uv[*i as usize]).collect(),
                    colors: Vec::new(),
                    surface: None,
                });
            }
        }
        out.smooth_angle_deg = Some(60.0);
        out
    }
}

/// Sizes a mesh about its own origin, turns it by degrees about X, then Y, then Z, and moves it.
pub fn placed(mesh: &mut PolyMesh, shift: Vec3, turn: Vec3, size: f64) {
    let [(sx, cx), (sy, cy), (sz, cz)] = [turn.x, turn.y, turn.z].map(|a| a.to_radians().sin_cos());
    for p in &mut mesh.verts {
        let q = *p * size;
        let q = Vec3::new(q.x, q.y * cx - q.z * sx, q.y * sx + q.z * cx);
        let q = Vec3::new(q.x * cy + q.z * sy, q.y, q.z * cy - q.x * sy);
        *p = Vec3::new(q.x * cz - q.y * sz, q.x * sz + q.y * cz, q.z) + shift;
    }
}

/// Add a Sculta mesh to the model, stiff on its bone, with its own colours in two tones.
pub(crate) fn fix(m: &mut Model, anchor: &str, mesh: &PolyMesh) -> Result<(), String> {
    let bone = |n: &str| m.bones.iter().position(|b| b.name == n).expect("humanoid bone");
    let head = m.bones[bone("head")].at;
    let face = m.parts.iter().find(|p| p.name == "face").map(|p| {
        p.mesh.pos.iter().fold((f64::MAX, f64::MIN, f64::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y), a.2.max(p.z)))
    });
    let (low, top, front) = face.unwrap_or((head.y, head.y + 0.2, 0.1));
    let chest = m.bones[bone("upperChest")].at;
    let body = |n: &str, s: f64| {
        // The surface of the clothes in front of or behind a bone.
        let y = m.bones[bone(n)].at.y;
        let z = m.parts.iter().filter(|p| matches!(p.name, "top" | "skirt" | "trousers")).flat_map(|p| &p.mesh.pos).filter(|p| (p.y - y).abs() < 0.03 && p.x.abs() < 0.05).map(|p| p.z * s).fold(0.0, f64::max);
        v(0.0, y, z * s)
    };
    let hand = |side: &str| {
        let (a, b) = (m.bones[bone(&format!("{side}Hand"))].at, m.bones[bone(&format!("{side}MiddleProximal"))].at);
        a.lerp(b, 0.72) - Vec3::Y * 0.016
    };
    let (name, at) = match anchor {
        "head" => ("head", v(0.0, top, head.z)),
        "face" => ("head", v(0.0, low + 0.39 * (top - low), front - 0.015)),
        "chest" => ("upperChest", body("upperChest", 1.0)),
        "back" => ("upperChest", { let b = body("upperChest", -1.0); v(0.0, chest.y, b.z) }),
        "hips" => ("hips", m.bones[bone("hips")].at),
        "hand_l" => ("leftHand", hand("left")),
        "hand_r" => ("rightHand", hand("right")),
        other if m.bones.iter().any(|b| b.name == other) => (other, m.bones[bone(other)].at),
        other => return Err(format!("prop: \"{other}\" is not one of {}, nor a bone such as leftFoot", ANCHORS.join("|"))),
    };
    let bone = bone(name) as u8;
    let (mut g, toon) = inked(mesh, at, m.toons.iter().filter(|t| t.name != "hair_cut").map(|t| t.line).fold(0.0, f64::max));
    g.skin = vec![[(bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; g.pos.len()];
    m.toons.push(toon);
    m.parts.push(Part { name: "worn", mesh: g, toon: m.toons.len() - 1 });
    Ok(())
}

/// A Sculta mesh with its own colours, drawn in two tones with an ink line.
fn inked(src: &PolyMesh, at: Vec3, line: f64) -> (Mesh, Toon) {
    // One picture with a square per colour.
    let mut colors: Vec<Rgb> = Vec::new();
    let mut g = Mesh::default();
    let normals: Vec<Vec3> = src
        .faces
        .iter()
        .map(|f| {
            let p: Vec<Vec3> = f.verts.iter().map(|i| from_scene(src.verts[*i])).collect();
            (0..p.len()).fold(Vec3::ZERO, |n, i| n + p[i].cross(p[(i + 1) % p.len()]))
        })
        .collect();
    let mut around: Vec<Vec<usize>> = vec![Vec::new(); src.verts.len()];
    for (i, f) in src.faces.iter().enumerate() {
        f.verts.iter().for_each(|x| around[*x].push(i));
    }
    for (i, f) in src.faces.iter().enumerate() {
        let c = f.colors.first().or_else(|| src.materials.get(usize::from(f.mat_id)).map(|m| &m.color));
        let c = c.map_or([0.8; 3], |c| [c[0], c[1], c[2]].map(f64::from));
        let k = colors.iter().position(|x| (0..3).all(|j| (x[j] - c[j]).abs() < 0.012)).unwrap_or_else(|| {
            if colors.len() < 256 {
                colors.push(c);
            }
            colors.len() - 1
        });
        let own = normals[i].normalized();
        let ids: Vec<u32> = f
            .verts
            .iter()
            .map(|x| {
                // Smooth over gentle bends, sharp over edges.
                let near = around[*x].iter().filter(|j| normals[**j].normalized().dot(own) > 0.74);
                g.nrm.push(near.fold(Vec3::ZERO, |a, j| a + normals[*j]).normalized());
                g.vert(at + from_scene(src.verts[*x]), [((k % 16) as f32 + 0.5) / 16.0, ((k / 16) as f32 + 0.5) / 16.0])
            })
            .collect();
        for t in 1..ids.len() - 1 {
            g.tri(ids[0], ids[t], ids[t + 1]);
        }
    }
    let main = colors.first().copied().unwrap_or([0.8; 3]);
    let image = Image::paint(128, 128, |u, y| colors.get((y * 16.0) as usize * 16 + (u * 16.0) as usize).copied().unwrap_or(main));
    (g, Toon { name: "worn", image, shade: [0.76, 0.74, 0.86], line, ink: times(main, 0.35), line_mask: None, double_sided: true })
}

impl Avatar for Figure {
    fn file(&self) -> Vec<u8> {
        let o = &self.design.character.file;
        let (m, face) = crate::cache::both(|| self.packed(), || o.thumbnail.then(|| self.portrait(512)));
        vrm::write_as(&m, o, face.as_ref())
    }

    fn motion(&self) -> Vec<u8> {
        let face: Vec<(String, f64)> = crate::faces::mix(&self.design.face).unwrap_or_default().into_iter().filter(|f| f.0 != "calm").collect();
        crate::vrma::write(&self.rest, &[crate::vrma::still(&self.stand, &face)])
    }

    fn picture(&self, others: &[&dyn Avatar], props: &[&PolyMesh], view: &str, size: usize) -> Option<Vec<u8>> {
        let fine = size >= 600 || view.contains('@');
        if others.is_empty() && props.is_empty() {
            return toon::png_in(self.dressed(fine), &self.design.character.photo, view, size, true);
        }
        let mut all = self.dressed(fine).clone();
        all.lights.resize(all.toons.len(), Light::default());
        all.stuffs.resize(all.toons.len(), None);
        all.maps.resize(all.toons.len(), None);
        let mut add = |parts: Vec<(Part, Toon, Light, Option<crate::stuff::Stuff>, Option<crate::maps::Maps>)>| {
            for (mut p, t, l, s, h) in parts {
                p.toon = all.toons.len();
                all.toons.push(t);
                all.lights.push(l);
                all.stuffs.push(s);
                all.maps.push(h);
                all.parts.push(p);
            }
        };
        for o in others {
            let o = o.as_any().downcast_ref::<Self>()?.dressed(fine);
            add(o.parts.iter().map(|p| (p.clone(), o.toons[p.toon].clone(), o.light(p.toon), o.stuffs.get(p.toon).copied().flatten(), o.map(p.toon).cloned())).collect());
        }
        for p in props {
            let (mesh, toon) = inked(p, Vec3::ZERO, 0.001);
            add(vec![(Part { name: "prop", mesh, toon: 0 }, toon, Light::default(), None, None)]);
        }
        toon::png_in(&all, &self.design.character.photo, view, size, false)
    }

    fn summary(&self) -> String {
        let [lo, hi] = self.shown.bounds();
        let at = |n: &str| {
            let p = self.shown.bones.iter().find(|b| b.name == n).map_or(Vec3::ZERO, |b| to_scene(b.at));
            format!("({:.2},{:.2},{:.2})", p.x + 0.0, p.y + 0.0, p.z + 0.0)
        };
        // Between the eyes, and the lowest point of the face: enough to lay a picture over it.
        let part = |n: &str| self.shown.parts.iter().find(|p| p.name == n).map(|p| &p.mesh.pos).filter(|p| !p.is_empty());
        let spot = |p: Vec3| { let p = to_scene(p); format!("({:.3},{:.3},{:.3})", p.x + 0.0, p.y + 0.0, p.z + 0.0) };
        let face = match (part("iris"), part("face")) {
            (Some(i), Some(f)) => {
                let eyes = i.iter().fold(Vec3::ZERO, |a, p| a + *p) / i.len() as f64;
                let chin = f.iter().fold(f[0], |a, p| if p.y < a.y { *p } else { a });
                format!(" eyes={} chin={}", spot(eyes), spot(chin))
            }
            _ => String::new(),
        };
        format!(
            "character {:.2} tall, {} tris, {} bones, {} expressions and 52 for face tracking; head={} hand_l={} hand_r={}{face}{}",
            hi.y - lo.y,
            self.rest.triangles(),
            self.rest.bones.len(),
            self.rest.shapes.len(),
            at("head"),
            at("leftHand"),
            at("rightHand"),
            self.told(),
        )
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
