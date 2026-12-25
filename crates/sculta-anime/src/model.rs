//! A finished character: parts with toon materials, a humanoid skeleton and face shapes.

use crate::mesh::Mesh;
use crate::paint::{Image, Rgb};
use sculta_core::math::Vec3;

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

#[derive(Debug, Clone, Default)]
pub struct Model {
    pub name: String,
    pub toons: Vec<Toon>,
    pub parts: Vec<Part>,
    pub bones: Vec<Bone>,
    pub shapes: Vec<Shape>,
    /// Bone chains that swing: indices into `bones`, root first.
    pub springs: Vec<Vec<usize>>,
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
}
