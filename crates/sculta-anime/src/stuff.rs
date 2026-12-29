//! What things are made of, for light: how softly it turns to shade on them, how they shine, and
//! how rough they feel. The colours are in their pictures already.

use crate::mesh::Mesh;
use crate::finish::Light;
use crate::maps::Maps;
use crate::model::{Model, Toon};
use crate::paint::{Image, Rgb};
use sculta_core::math::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stuff {
    /// Drawn, not lit: eyes, lashes, brows.
    pub flat: bool,
    pub face: bool,
    pub hair: bool,
    /// How much light goes into it and comes out beside, 0 to 1.
    pub skin: f64,
    /// Where light turns to shade, and over how wide a stretch.
    pub turn: f64,
    pub edge: f64,
    /// How deep its shade is, and what narrow places take besides.
    pub deep: f64,
    pub hollow: Rgb,
    /// Shade of what has none of its own.
    pub shade: Rgb,
    /// How much brighter it is towards the light than aside of it.
    pub form: f64,
    /// Shine of the lamp, how small its spot is, how much of the colour of the thing is in it.
    pub shine: f64,
    pub tight: f64,
    pub metal: f64,
    /// Light on threads that stand up.
    pub sheen: f64,
    /// Light from behind along the edge.
    pub rim: f64,
    /// How much the hour colours what is only drawn.
    pub hour: f64,
    /// Metres that a dark place of its picture lies deeper than a light one, 0 for none.
    pub bump: f64,
}

impl Stuff {
    pub const CLOTH: Self = Self { flat: false, face: false, hair: false, skin: 0.0, turn: 0.10, edge: 0.24, deep: 1.0, hollow: [0.62, 0.58, 0.72], shade: [0.76, 0.72, 0.84], form: 0.17, shine: 0.02, tight: 14.0, metal: 0.0, sheen: 0.10, rim: 0.85, hour: 0.5, bump: 0.0 };
    pub const SKIN: Self = Self { skin: 1.0, turn: 0.12, edge: 0.34, deep: 1.05, hollow: [0.88, 0.71, 0.68], shade: [0.965, 0.810, 0.785], bump: 0.0065, form: 0.040, shine: 0.070, tight: 30.0, sheen: 0.03, rim: 1.0, ..Self::CLOTH };
    /// Its light and dark are painted: what falls on it is softer.
    pub const FACE: Self = Self { face: true, bump: 0.0, turn: -0.02, edge: 0.42, deep: 0.80, form: 0.030, shine: 0.060, tight: 34.0, rim: 0.8, ..Self::SKIN };
    pub const HAIR: Self = Self { hair: true, turn: 0.06, edge: 0.20, deep: 0.92, hollow: [0.66, 0.60, 0.72], form: 0.08, shine: 0.10, tight: 22.0, sheen: 0.0, rim: 1.25, ..Self::CLOTH };
    pub const DRAWN: Self = Self { flat: true, ..Self::CLOTH };
    pub const LEATHER: Self = Self { edge: 0.18, shine: 0.34, tight: 40.0, sheen: 0.02, form: 0.10, ..Self::CLOTH };
    pub const METAL: Self = Self { edge: 0.14, shine: 0.85, tight: 60.0, metal: 0.55, sheen: 0.0, form: 0.20, ..Self::CLOTH };
    pub const GLOSS: Self = Self { edge: 0.18, shine: 0.55, tight: 70.0, sheen: 0.0, ..Self::CLOTH };

    /// What a piece with this name is usually made of.
    pub fn of(name: &str) -> Self {
        match name {
            "body" | "tan_lines" => Self::SKIN,
            "neck" => Self { bump: 0.0, ..Self::SKIN },
            "face" => Self::FACE,
            "eye_white" | "iris" | "eye_shine" | "lash" | "brow" | "lid_line" | "mouth" | "halo" => Self::DRAWN,
            "hair" | "hair_cut" | "cat_ears" => Self::HAIR,
            n if crate::character::DYED.contains(&n) => Self::HAIR,
            "shoes" | "soles" | "belt" | "belt_end" | "straps" | "feet" | "boots" => Self::LEATHER,
            "buckle" | "hair_gold" | "clasp" | "earrings" | "hat_buckle" | "necklace" => Self::METAL,
            "buttons" | "glasses" | "lenses" | "hair_pearls" | "horns" | "hairpins" => Self::GLOSS,
            _ => Self::CLOTH,
        }
    }

    /// How a viewer with two tones is to draw it: cloth and skin turn to shade more softly than the
    /// rest, and skin has a warm light along its edge.
    pub fn viewed(&self) -> Light {
        let l = Light::default();
        if self.flat || self.face || self.hair {
            l
        } else if self.skin > 0.0 {
            Light { soft: 0.22, shift: -0.02, rim: [0.10, 0.045, 0.035], narrow: 3.6, ..l }
        } else {
            Light { soft: 0.75 * self.edge, shift: -0.04, ..l }
        }
    }

    /// How a picture of heights lies on a triangle, if there is one.
    pub fn relief(&self, g: &Mesh, tri: [u32; 3]) -> Option<Slope> {
        let p = tri.map(|i| g.pos[i as usize]);
        let q = tri.map(|i| g.uv[i as usize].map(f64::from));
        Slope::new(p, q)
    }
}

/// How the two sides of a picture run over a triangle: metres of surface to a whole picture.
pub struct Slope {
    u: Vec3,
    v: Vec3,
}

impl Slope {
    pub fn new(p: [Vec3; 3], q: [[f64; 2]; 3]) -> Option<Self> {
        let (a, b) = (p[1] - p[0], p[2] - p[0]);
        let n = a.cross(b);
        let area = n.dot(n);
        if area < 1e-18 {
            return None;
        }
        // The ways in which u and v grow fastest, by how much for a metre.
        let (x, y) = (b.cross(n) / area, n.cross(a) / area);
        let of = |k: usize| x * (q[1][k] - q[0][k]) + y * (q[2][k] - q[0][k]);
        Some(Self { u: of(0), v: of(1) })
    }

    /// How far a surface leans that rises like this to either side of the picture.
    pub fn lean(&self, [a, b]: [f64; 2]) -> Vec3 {
        self.u * a + self.v * b
    }

    /// How far the surface leans there from the way it faces, where the light places of a picture stand
    /// `deep` metres above the dark ones.
    pub fn at(&self, i: &Image, deep: f64, uv: [f64; 2]) -> Vec3 {
        let (du, dv) = (1.0 / i.w as f64, 1.0 / i.h as f64);
        let high = |u: f64, v: f64| { let c = i.sample(u, v); 0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2] };
        let (gu, gv) = ((high(uv[0] + du, uv[1]) - high(uv[0] - du, uv[1])) / (2.0 * du), (high(uv[0], uv[1] + dv) - high(uv[0], uv[1] - dv)) / (2.0 * dv));
        let lean = (self.u * gu + self.v * gv) * deep;
        let l = lean.len();
        if l > 1.1 { lean * (1.1 / l) } else { lean }
    }
}

impl Model {
    /// How high the places of a piece stand, where that is known.
    pub fn map(&self, toon: usize) -> Option<&Maps> {
        self.maps.get(toon).and_then(Option::as_ref)
    }

    /// What a piece is made of.
    pub fn stuff(&self, toon: usize, t: &Toon) -> Stuff {
        self.stuffs.get(toon).copied().flatten().unwrap_or_else(|| Stuff::of(t.name))
    }
}
