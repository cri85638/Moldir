//! A finished character: parts with toon materials, a humanoid skeleton and face shapes.

use crate::mesh::Mesh;
use crate::paint::{Image, Rgb};
use sculta_core::math::Vec3;

/// What a surface is; it decides how light and shadow treat it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Cloth,
    /// Skin of the body: the shadow begins with a warm edge.
    Skin,
    /// The face: lit as one clean shape, shadowed only by hair and headwear.
    Face,
    /// Eyes and brows: no light of their own, faintly visible through hair.
    Eye,
    /// Drawn on the skin: mouth, marks.
    Drawn,
    Hair,
}

/// How a surface is drawn in two tones.
#[derive(Debug, Clone)]
pub struct Toon {
    pub name: &'static str,
    pub image: Image,
    /// Multiplies the picture where the surface is in shadow.
    pub shade: Rgb,
    /// Width of the ink line around the part in metres, 0 for none.
    pub line: f64,
    pub ink: Rgb,
    /// Where the ink line is drawn: white for full width, black for none.
    pub line_mask: Option<Image>,
    pub double_sided: bool,
    pub kind: Kind,
    /// Its shadow falls on the face.
    pub over_face: bool,
    /// Reflections by the direction a surface faces (a matcap), added to its colour.
    pub shine: Option<Image>,
    /// Light of its own, 0 to 1.
    pub glow: f64,
    /// 1 solid, less lets what is behind it through.
    pub alpha: f64,
}

impl Default for Toon {
    fn default() -> Self {
        Self {
            name: "",
            image: Image::flat([1.0; 3]),
            shade: [0.76, 0.72, 0.86],
            line: 0.0,
            ink: [0.2; 3],
            line_mask: None,
            double_sided: false,
            kind: Kind::Cloth,
            over_face: false,
            shine: None,
            glow: 0.0,
            alpha: 1.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Part {
    pub name: &'static str,
    pub mesh: Mesh,
    pub toon: usize,
}

#[derive(Debug, Clone)]
pub struct Bone {
    /// Name in the VRM humanoid, or any other name for hair and cloth chains.
    pub name: String,
    pub parent: Option<usize>,
    pub at: Vec3,
    pub human: bool,
}

/// Offsets of the vertices of some parts when an expression is fully on.
#[derive(Debug, Clone)]
pub struct Shape {
    pub name: &'static str,
    pub moves: Vec<(usize, Vec<Vec3>)>,
}

/// Bones that swing, root first, and how.
#[derive(Debug, Clone)]
pub struct Spring {
    pub bones: Vec<usize>,
    /// Pull back to the modelled shape, weight, and calming, all around 0 to 1.
    pub stiff: f64,
    pub weight: f64,
    pub calm: f64,
    /// Size of each joint when it meets the body, in metres.
    pub radius: f64,
}

/// A round part of the body swinging hair and cloth stay out of: bone, both ends, radius.
#[derive(Debug, Clone)]
pub struct Bumper {
    pub bone: usize,
    pub from: Vec3,
    pub to: Vec3,
    pub radius: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Model {
    pub name: String,
    pub toons: Vec<Toon>,
    pub parts: Vec<Part>,
    pub bones: Vec<Bone>,
    pub shapes: Vec<Shape>,
    pub springs: Vec<Spring>,
    pub bumpers: Vec<Bumper>,
    /// Two colours that suit the character, for what stands behind it in pictures.
    pub mood: [Rgb; 2],
}

impl Model {
    pub fn triangles(&self) -> usize {
        self.parts.iter().map(|p| p.mesh.triangles().count()).sum()
    }

    pub fn bounds(&self) -> [Vec3; 2] {
        let mut b = [Vec3::from_array([f64::MAX; 3]), Vec3::from_array([f64::MIN; 3])];
        for p in self.parts.iter().flat_map(|p| &p.mesh.pos) {
            b[0] = Vec3::new(b[0].x.min(p.x), b[0].y.min(p.y), b[0].z.min(p.z));
            b[1] = Vec3::new(b[1].x.max(p.x), b[1].y.max(p.y), b[1].z.max(p.z));
        }
        b
    }

    /// Index of a bone that every figure has.
    pub fn bone(&self, name: &str) -> usize {
        self.bones.iter().position(|b| b.name == name).expect("humanoid bone")
    }
}
