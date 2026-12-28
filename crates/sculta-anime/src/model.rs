//! A finished character: parts with toon materials, a humanoid skeleton and face shapes.

use crate::canvas::Canvas;
use crate::finish::Light;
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
    /// It turns along the arm by itself, by a share of what another bone does: that bone's name and
    /// the share. Bones that clothes hang from ([`crate::dangle::HALF`]) turn with it every way.
    pub follows: Option<(String, f64)>,
}

/// Offsets of the vertices of some parts when an expression is fully on.
#[derive(Debug, Clone)]
pub struct Shape {
    pub name: &'static str,
    /// What it leaves of blinking and of speech while it is worn, as the format calls it.
    pub leaves: [&'static str; 2],
    pub moves: Vec<(usize, Vec<Vec3>)>,
}

#[derive(Debug, Clone, Default)]
pub struct Model {
    pub name: String,
    pub toons: Vec<Toon>,
    pub parts: Vec<Part>,
    pub bones: Vec<Bone>,
    pub shapes: Vec<Shape>,
    /// Bone chains that swing.
    pub springs: Vec<Spring>,
    /// What they must not swing into.
    pub balls: Vec<Ball>,
    /// How light falls on each of `toons`, where it is not the usual way.
    pub lights: Vec<Light>,
    /// What each of `toons` is made of, where it is not what its name says.
    pub stuffs: Vec<Option<crate::stuff::Stuff>>,
    /// How high the places of each of `toons` stand, where it is cloth.
    pub maps: Vec<Option<crate::maps::Maps>>,
    /// The same as a file holds them, once they are made.
    pub baked: Vec<Option<crate::maps::Baked>>,
    /// A picture of its own for the shade of each of `toons`, where they have one.
    pub shades: Vec<Image>,
    /// Pieces that are painted on, by their number in `parts`, with what lies under the paint.
    pub canvases: Vec<(usize, Canvas)>,
}

/// A chain of bones that swings back into its shape.
#[derive(Debug, Clone)]
pub struct Spring {
    pub name: String,
    /// Indices into `bones`, root first.
    pub bones: Vec<usize>,
    /// Pull back to its shape, share of its speed it loses, and pull down, as VRM counts them.
    pub stiffness: f64,
    pub drag: f64,
    pub gravity: f64,
    /// Furthest it turns from its shape at each joint, in degrees.
    pub limit: f64,
    /// Room each joint keeps to the balls, in metres.
    pub room: Vec<f64>,
    /// The ones of `balls` it meets.
    pub meets: Vec<usize>,
}

/// A round piece of the body: all places within `r` of a line, fixed to a bone.
#[derive(Debug, Clone, Copy)]
pub struct Ball {
    pub bone: usize,
    pub a: Vec3,
    pub b: Vec3,
    pub r: f64,
}

impl Ball {
    /// How far a place is outside of it, negative inside.
    pub fn off(&self, p: Vec3) -> f64 {
        let d = self.b - self.a;
        let t = ((p - self.a).dot(d) / d.dot(d).max(1e-12)).clamp(0.0, 1.0);
        (p - self.a - d * t).len() - self.r
    }
}

impl Model {
    /// How light falls on a surface in a viewer: as it was asked for, or as its stuff takes it.
    pub fn light(&self, toon: usize) -> Light {
        self.lights.get(toon).copied().unwrap_or_else(|| self.toons.get(toon).map_or(Light::default(), |t| self.stuff(toon, t).viewed()))
    }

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
