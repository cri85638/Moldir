//! The eyes and brows. An eye has two layers that know nothing of each other: its cut, the shape
//! of the lids, and its gaze, everything about the colour of the iris. It has real depth: the ball
//! lies behind the lids, the iris is a bowl in it and the light on the eye floats in front, so all
//! of it shifts when the head turns.

use crate::mesh::Far;
use crate::head::{Expression, Face, Head};
use crate::kin::{blend, near};
use crate::mesh::{mix, ramp, smooth, spline, Mesh};
use crate::paint::{edge, hash, hex, mix3, oval, times, tint, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// How the lids are cut, on top of the lids of the head they belong to. 0 everywhere is that head.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cut {
    /// The highest place of the upper lid: towards the nose (-1) or the temple (1).
    pub peak: f64,
    /// The upper lid: pointed (-1) or as good as straight (1).
    pub top: f64,
    /// The lower lid: drawn up (-1) or hanging deep (1).
    pub bottom: f64,
    /// The corners, up or down in halves of the eye.
    pub inner: f64,
    pub outer: f64,
    /// An outline of its own in place of that of the head.
    pub own: Option<&'static Lids>,
}

/// An outline of the eye from the nose to the temple, in halves of its width and height.
#[derive(Debug, PartialEq)]
pub struct Lids {
    pub upper: [[f64; 2]; 5],
    pub lower: [[f64; 2]; 5],
    /// 0 round through its points, 1 with a corner at each.
    pub sharp: f64,
}

impl Lids {
    fn at(&self, k: usize, t: f64) -> [f64; 2] {
        let l = [&self.upper, &self.lower][k];
        let i = (4.0 * t).min(3.999) as usize;
        let (r, f) = (spline(l, 4.0 * t), 4.0 * t - i as f64);
        [0, 1].map(|c| mix(r[c], mix(l[i][c], l[i + 1][c], f), self.sharp))
    }
}

/// A round eye with a round lower lid.
const ROUND: Lids = Lids { upper: [[-1.0, -0.14], [-0.80, 0.60], [-0.06, 1.0], [0.68, 0.72], [1.0, 0.06]], lower: [[-1.0, -0.14], [-0.74, -0.74], [0.0, -1.0], [0.74, -0.70], [1.0, 0.06]], sharp: 0.0 };

/// One named shape: the sizes the face keeps, then the cut.
pub struct Shape {
    pub name: &'static str,
    pub width: f64,
    pub height: f64,
    pub tilt: f64,
    pub lid: f64,
    pub lash: f64,
    pub flick: f64,
    pub iris: f64,
    pub cut: Cut,
    /// How its lashes are drawn: one of [`crate::lashes::INKS`], or as on the head.
    pub ink: &'static str,
    /// The fold over the lid, 1 the usual one, and the colour on the lid (0 for none).
    pub fold: f64,
    pub shadow: u32,
}

const fn shape(name: &'static str, [width, height, tilt, lid]: [f64; 4], [lash, flick, iris]: [f64; 3], [peak, top, bottom, inner, outer]: [f64; 5]) -> Shape {
    Shape { name, width, height, tilt, lid, lash, flick, iris, cut: Cut { peak, top, bottom, inner, outer, own: None }, ink: "natural", fold: 1.0, shadow: 0 }
}

/// A shape with lashes and mostly lids of its own.
const fn inked(name: &'static str, [width, height, tilt, lid, iris]: [f64; 5], ink: &'static str, own: Option<&'static Lids>, fold: f64, shadow: u32) -> Shape {
    Shape { name, width, height, tilt, lid, lash: 1.0, flick: 0.0, iris, cut: Cut { peak: 0.0, top: 0.0, bottom: 0.0, inner: 0.0, outer: 0.0, own }, ink, fold, shadow }
}

pub const SHAPES: [Shape; 41] = [
    shape("round", [1.00, 1.05, 0.0, 0.00], [1.00, 0.10, 1.00], [0.00, 0.00, 0.00, 0.00, 0.00]),
    shape("almond", [1.10, 0.88, 3.0, 0.00], [0.90, 0.10, 0.98], [0.10, -0.60, -0.25, -0.16, 0.06]),
    shape("doe", [1.04, 1.20, -2.0, 0.00], [1.20, 0.10, 1.08], [-0.10, 0.45, 0.35, 0.00, -0.05]),
    shape("bright", [1.10, 1.14, 3.0, 0.00], [1.05, 0.45, 0.94], [0.15, 0.10, 0.05, -0.05, 0.18]),
    shape("child", [0.90, 1.26, -2.0, 0.00], [0.62, -0.10, 1.16], [0.00, 0.55, 0.45, 0.10, 0.00]),
    shape("gentle", [1.03, 1.02, -6.0, 0.05], [0.80, -0.34, 1.00], [-0.15, 0.20, 0.15, 0.10, -0.14]),
    shape("droopy", [1.08, 0.94, -11.0, 0.05], [1.05, -0.50, 1.00], [-0.45, 0.10, 0.30, 0.20, -0.36]),
    shape("sleepy", [1.06, 0.92, -4.0, 0.42], [1.10, -0.20, 1.04], [0.00, 0.50, 0.00, 0.00, -0.05]),
    shape("hooded", [1.05, 0.88, 1.0, 0.22], [0.72, 0.05, 0.96], [0.30, 0.90, -0.15, 0.00, 0.10]),
    shape("cat", [1.02, 1.08, 7.0, 0.00], [1.10, 0.35, 1.04], [0.15, -0.20, -0.10, -0.30, 0.10]),
    shape("upturned", [1.04, 1.00, 9.0, 0.00], [0.72, 0.55, 1.00], [0.40, 0.10, 0.00, -0.05, 0.36]),
    shape("fox", [1.16, 0.80, 8.0, 0.03], [1.10, 0.42, 0.98], [0.35, -0.20, -0.35, -0.25, 0.25]),
    shape("sharp", [1.08, 0.84, 5.0, 0.02], [0.82, 0.20, 0.96], [0.25, -0.45, -0.30, -0.18, 0.12]),
    shape("stern", [1.04, 0.74, 7.0, 0.08], [0.72, 0.05, 0.96], [0.60, 0.55, -0.25, -0.34, 0.04]),
    shape("hero", [1.02, 1.06, 4.0, 0.00], [0.72, 0.06, 0.98], [0.30, 0.85, -0.15, -0.05, 0.08]),
    shape("narrow", [1.14, 0.60, 2.0, 0.04], [0.76, 0.10, 1.04], [0.10, 0.40, -0.20, 0.00, 0.00]),
    shape("elegant", [1.20, 0.80, 4.0, 0.04], [1.32, 0.40, 0.94], [0.25, -0.10, -0.20, -0.05, 0.10]),
    shape("flat", [1.10, 0.80, 0.0, 0.14], [0.62, 0.00, 1.00], [0.00, 1.00, -0.20, 0.05, 0.05]),
    shape("smiling", [1.08, 0.88, 0.0, 0.00], [0.95, 0.15, 1.02], [0.00, 0.00, -1.00, 0.05, 0.05]),
    // Drawn with a wedge, wings, thorns or single hairs.
    inked("siren", [1.08, 0.86, 1.0, 0.0, 1.04], "wedge", Some(&Lids { upper: [[-1.0, -0.10], [-0.84, 0.62], [-0.15, 0.90], [0.52, 0.76], [1.0, 0.10]], lower: [[-1.0, -0.10], [-0.80, -0.84], [-0.05, -1.0], [0.62, -0.88], [1.0, 0.10]], sharp: 0.35 }), 1.7, 0),
    inked("phoenix", [1.08, 0.90, 1.0, 0.0, 1.0], "swoop", Some(&Lids { upper: [[-1.0, -0.30], [-0.60, 0.52], [-0.10, 0.96], [0.48, 0.90], [1.0, 0.30]], lower: [[-1.0, -0.30], [-0.66, -0.72], [0.02, -0.94], [0.62, -0.94], [1.0, 0.30]], sharp: 0.10 }), 1.9, 0xb4525c),
    inked("vixen", [1.10, 0.90, 6.0, 0.0, 0.98], "wing", Some(&Lids { upper: [[-1.0, -0.42], [-0.70, 0.36], [-0.15, 0.86], [0.46, 0.96], [1.0, 0.62]], lower: [[-1.0, -0.42], [-0.62, -0.84], [0.0, -1.0], [0.62, -0.66], [1.0, 0.62]], sharp: 0.10 }), 1.6, 0),
    inked("languid", [1.12, 0.56, 1.0, 0.0, 1.10], "wing", Some(&Lids { upper: [[-1.0, -0.10], [-0.72, 0.74], [-0.10, 0.96], [0.50, 0.90], [1.0, 0.46]], lower: [[-1.0, -0.10], [-0.78, -0.86], [0.0, -1.0], [0.72, -0.92], [1.0, 0.46]], sharp: 0.35 }), 1.5, 0),
    inked("regal", [1.14, 0.84, 2.0, 0.0, 1.0], "liner", Some(&Lids { upper: [[-1.0, 0.44], [-0.62, 0.80], [0.0, 0.92], [0.56, 0.92], [1.0, 0.70]], lower: [[-1.0, 0.44], [-0.72, -0.56], [0.0, -1.0], [0.68, -0.56], [1.0, 0.70]], sharp: 0.08 }), 1.6, 0),
    inked("doll", [0.96, 1.14, 0.0, 0.0, 1.08], "thorns", Some(&ROUND), 1.7, 0),
    inked("fluffy", [0.96, 1.10, 0.0, 0.0, 1.06], "cloud", Some(&ROUND), 1.3, 0),
    inked("bambi", [0.98, 1.24, 0.0, 0.0, 1.10], "hairs", Some(&ROUND), 1.6, 0),
    inked("idol", [0.98, 1.16, 1.0, 0.0, 1.06], "burst", Some(&ROUND), 1.5, 0),
    inked("block", [1.04, 0.98, 2.0, 0.0, 1.0], "bar", Some(&Lids { upper: [[-1.0, 0.50], [-0.82, 0.94], [0.0, 1.0], [0.78, 1.0], [1.0, 0.72]], lower: [[-1.0, 0.50], [-0.70, -0.52], [-0.36, -1.0], [0.40, -1.0], [1.0, 0.72]], sharp: 0.85 }), 1.6, 0),
    inked("blade", [1.16, 0.62, 9.0, 0.0, 1.06], "liner", Some(&Lids { upper: [[-1.0, -0.36], [-0.48, 0.30], [0.02, 0.72], [0.54, 1.0], [1.0, 0.92]], lower: [[-1.0, -0.36], [-0.56, -0.96], [0.06, -1.0], [0.56, -0.56], [1.0, 0.92]], sharp: 0.75 }), 1.6, 0),
    inked("serpent", [1.14, 0.78, 6.0, 0.0, 1.0], "fang", Some(&Lids { upper: [[-1.0, -0.66], [-0.60, 0.26], [-0.08, 0.92], [0.50, 0.90], [1.0, 0.56]], lower: [[-1.0, -0.66], [-0.62, -0.74], [0.0, -1.0], [0.56, -0.66], [1.0, 0.56]], sharp: 0.40 }), 1.5, 0),
    inked("lady", [1.10, 0.86, 3.0, 0.0, 0.94], "feather", Some(&Lids { upper: [[-1.0, -0.30], [-0.62, 0.46], [-0.05, 0.96], [0.52, 0.86], [1.0, 0.24]], lower: [[-1.0, -0.30], [-0.58, -0.80], [0.05, -1.0], [0.62, -0.72], [1.0, 0.24]], sharp: 0.0 }), 1.8, 0),
    inked("owl", [1.10, 1.10, 0.0, 0.0, 1.0], "hook", Some(&ROUND), 1.3, 0),
    inked("simple", [0.92, 1.02, 0.0, 0.0, 1.06], "line", Some(&ROUND), 0.0, 0),
    inked("glam", [1.06, 0.98, 2.0, 0.0, 0.94], "glam", Some(&ROUND), 1.7, 0),
    inked("diva", [1.08, 0.86, 3.0, 0.10, 1.0], "split", Some(&ROUND), 1.9, 0x9a7f5a),
    inked("magical", [0.94, 1.36, 0.0, 0.0, 1.12], "crown", Some(&ROUND), 1.2, 0),
    inked("puppet", [0.92, 1.12, 0.0, 0.0, 1.06], "heavy", Some(&ROUND), 0.0, 0),
    inked("sly", [1.12, 0.58, -1.0, 0.0, 0.92], "split", Some(&Lids { upper: [[-1.0, 0.10], [-0.58, 0.82], [0.02, 1.0], [0.56, 0.62], [1.0, -0.10]], lower: [[-1.0, 0.10], [-0.60, -0.86], [0.0, -1.0], [0.58, -0.90], [1.0, -0.10]], sharp: 0.15 }), 1.6, 0),
    inked("button", [0.74, 0.96, 0.0, 0.0, 1.08], "line", Some(&ROUND), 0.0, 0),
    inked("smoky", [1.12, 0.78, 2.0, 0.0, 1.08], "smoky", Some(&Lids { upper: [[-1.0, -0.16], [-0.60, 0.60], [0.0, 1.0], [0.56, 0.72], [1.0, 0.10]], lower: [[-1.0, -0.16], [-0.56, -0.72], [0.05, -1.0], [0.60, -0.70], [1.0, 0.10]], sharp: 0.0 }), 0.0, 0x6e5a5c),
];

/// How the colour lies in the iris.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Night above, a wedge of strong light below.
    Glow,
    /// One long gradient.
    Soft,
    /// Bright threads around the pupil.
    Rays,
    /// A ring of the second colour around the pupil.
    Ring,
    /// Dark, with a bright crescent at the lower rim.
    Crescent,
    /// Cut like a stone.
    Gem,
    /// Points of light in the dark.
    Stars,
    /// Almost one dark colour.
    Deep,
    /// Two flat tones with a firm edge.
    Flat,
    /// Rings one inside the other.
    Rings,
    /// Black above, all the light below.
    Half,
    /// Black.
    Ink,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pupil {
    Round,
    Tall,
    Slit,
    Wide,
    Dot,
    Star,
    Heart,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    /// One long light, as the head has it.
    Oval,
    /// A large one and a small one opposite.
    Double,
    /// Three, falling.
    Triple,
    /// A bright window with its cross.
    Window,
    /// A star with four points.
    Sparkle,
    None,
}

pub const STYLES: [(&str, Style); 12] = [("glow", Style::Glow), ("soft", Style::Soft), ("rays", Style::Rays), ("ring", Style::Ring), ("crescent", Style::Crescent), ("gem", Style::Gem), ("stars", Style::Stars), ("deep", Style::Deep), ("flat", Style::Flat), ("rings", Style::Rings), ("half", Style::Half), ("ink", Style::Ink)];
pub const PUPILS: [(&str, Pupil); 8] = [("tall", Pupil::Tall), ("round", Pupil::Round), ("slit", Pupil::Slit), ("wide", Pupil::Wide), ("dot", Pupil::Dot), ("star", Pupil::Star), ("heart", Pupil::Heart), ("none", Pupil::None)];
pub const LIGHTS: [(&str, Light); 6] = [("oval", Light::Oval), ("double", Light::Double), ("triple", Light::Triple), ("window", Light::Window), ("sparkle", Light::Sparkle), ("none", Light::None)];

/// The colour of the eyes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gaze {
    pub main: Rgb,
    /// The light below; a lighter main colour when left out.
    pub second: Option<Rgb>,
    /// The dark above.
    pub night: Option<Rgb>,
    /// Main colour, light and dark of the left eye when the two differ.
    pub left: Option<(Rgb, Option<Rgb>, Option<Rgb>)>,
    pub style: Style,
    pub pupil: Pupil,
    pub light: Light,
}

impl Default for Gaze {
    fn default() -> Self {
        Self { main: hex(0x4a86c8), second: None, night: None, left: None, style: Style::Glow, pupil: Pupil::Tall, light: Light::Oval }
    }
}

/// Named colours: main, light below, dark above (0 for the usual one) and how it is painted.
pub const PALETTES: [(&str, u32, u32, u32, Style); 40] = [
    ("sky", 0x3f9de8, 0xb4e4ff, 0, Style::Glow),
    ("sapphire", 0x2352d6, 0x6ea4ff, 0, Style::Glow),
    ("navy", 0x2b428f, 0x6d8edb, 0, Style::Soft),
    ("ice", 0x7fc0e4, 0xeefaff, 0x3c5a80, Style::Rays),
    ("aqua", 0x25bcd2, 0xb4fff2, 0, Style::Glow),
    ("teal", 0x1a9996, 0x86eedd, 0, Style::Glow),
    ("mint", 0x5cc9a2, 0xdcfff0, 0x2f5f5a, Style::Soft),
    ("emerald", 0x169552, 0x8cf09c, 0, Style::Glow),
    ("jade", 0x379f7a, 0xc4f4d4, 0, Style::Rays),
    ("lime", 0x86c428, 0xf0ff9c, 0, Style::Glow),
    ("olive", 0x76842f, 0xdadf84, 0, Style::Soft),
    ("gold", 0xe0ab1c, 0xfff3a4, 0x6a3f16, Style::Rays),
    ("amber", 0xdf861a, 0xffd862, 0, Style::Glow),
    ("honey", 0xc08435, 0xffe2a4, 0x4a2c1c, Style::Soft),
    ("hazel", 0x8f6a30, 0x93ad5e, 0x3c2a1c, Style::Ring),
    ("brown", 0x7c4a2b, 0xd49a66, 0x2e1b16, Style::Soft),
    ("coffee", 0x4c2f24, 0x8f6248, 0x1f1413, Style::Deep),
    ("black", 0x2d2b36, 0x716c82, 0x121118, Style::Deep),
    ("ruby", 0xd21f38, 0xff8070, 0, Style::Glow),
    ("crimson", 0x8f1729, 0xff5346, 0x250a14, Style::Crescent),
    ("coral", 0xef6a55, 0xffd3b4, 0x6a2430, Style::Soft),
    ("rose", 0xdb5682, 0xffc6d6, 0x5a2040, Style::Soft),
    ("sakura", 0xef93b4, 0xfff0f5, 0x8a4668, Style::Rays),
    ("violet", 0x7444cf, 0xcaa4ff, 0, Style::Glow),
    ("amethyst", 0x964abd, 0xf4aef2, 0x34174f, Style::Gem),
    ("lavender", 0x9c8ddc, 0xf0eaff, 0x4a4180, Style::Soft),
    ("silver", 0x8d95a8, 0xf4f8ff, 0x3a3f50, Style::Rays),
    ("sunset", 0xbe3a6b, 0xffbe4c, 0x3a1a4a, Style::Soft),
    ("ocean", 0x245cc4, 0x62f2d2, 0x141f52, Style::Soft),
    ("aurora", 0x279783, 0xb884ff, 0x15304e, Style::Ring),
    ("galaxy", 0x4d2b9e, 0xff80dc, 0x140d34, Style::Stars),
    ("candy", 0xf7619f, 0x94e6ff, 0x702a74, Style::Soft),
    ("flame", 0xd6381a, 0xffd644, 0x3e0d12, Style::Rays),
    ("forest", 0x2d6a3b, 0xe0ba58, 0x14281c, Style::Ring),
    ("orange", 0xf4702a, 0xffd0a0, 0x5a2418, Style::Flat),
    ("copper", 0xa8552e, 0xffb980, 0x32160f, Style::Gem),
    ("wine", 0x6d1c3c, 0xd9688c, 0x1e0a16, Style::Half),
    ("magenta", 0xd3209c, 0xff9ce8, 0x3c0c3e, Style::Glow),
    ("neon", 0x2be36a, 0xe6ffb0, 0x0b1a14, Style::Crescent),
    ("white", 0xd9dfea, 0xffffff, 0x8f97ab, Style::Rings),
];

impl Gaze {
    pub fn palette(name: &str) -> Option<Self> {
        let (_, main, second, night, style) = PALETTES.iter().find(|p| p.0 == name)?;
        Some(Self { main: hex(*main), second: Some(hex(*second)), night: (*night > 0).then(|| hex(*night)), style: *style, ..Self::default() })
    }

    /// The three colours of one eye: dark above, main, light below.
    pub fn tones(&self, left: bool) -> [Rgb; 3] {
        let (c, second, night) = if left { self.left } else { None }.unwrap_or((self.main, self.second, self.night));
        // The colour at its strongest, but still the one asked for.
        let most = c.iter().copied().fold(0.01, f64::max);
        let strong = mix3(c.map(|k| (k / most).raised(1.25)), times(c, 1.15), 0.50);
        let night = night.unwrap_or_else(|| mix3(hex(0x343248), times(c, 0.45), 0.30));
        let light = second.unwrap_or_else(|| mix3(strong, [1.0, 0.98, 0.76], 0.46));
        [night, strong, light]
    }
}

/// The line of a brow, on top of that of the head it belongs to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrowCut {
    /// 0 the line of the head, 1 a line of its own from the numbers below.
    pub own: f64,
    /// How high it bends, and where: 0 at the nose, 1 at the temple.
    pub arch: f64,
    pub peak: f64,
    /// The bend: 0 round, 1 a corner.
    pub corner: f64,
    pub length: f64,
    /// Thickness at both ends.
    pub inner: f64,
    pub outer: f64,
    /// Drawn with a clean edge in place of single hairs.
    pub clean: bool,
    /// Where a shaved line cuts it, 0 for none.
    pub slit: f64,
}

impl Default for BrowCut {
    fn default() -> Self {
        Self { own: 0.0, arch: 0.0, peak: 0.55, corner: 0.0, length: 1.0, inner: 1.0, outer: 1.0, clean: false, slit: 0.0 }
    }
}

/// Name, then size, height and tilt, then arch, peak, corner, length, inner and outer thickness.
/// The ones from [`CLEAN`] on have a clean edge.
pub const BROWS: [(&str, [f64; 3], [f64; 6]); 29] = [
    ("natural", [1.00, 0.0, 0.0], [0.00, 0.55, 0.0, 1.00, 1.00, 1.00]),
    ("soft", [0.80, 0.2, -2.0], [0.50, 0.50, 0.0, 0.95, 0.90, 0.90]),
    ("straight", [1.10, 0.0, 0.0], [0.12, 0.55, 0.0, 1.00, 1.00, 1.05]),
    ("flat", [1.55, -0.3, -2.0], [0.00, 0.55, 0.0, 0.95, 0.95, 1.35]),
    ("arched", [1.00, 0.0, 0.0], [1.00, 0.62, 0.0, 1.00, 1.00, 0.95]),
    ("high", [0.80, 0.8, 0.0], [1.35, 0.64, 0.1, 1.02, 0.95, 0.80]),
    ("angled", [1.10, 0.0, 2.0], [1.05, 0.70, 0.9, 1.02, 1.05, 0.85]),
    ("round", [0.95, 0.4, -4.0], [1.05, 0.50, 0.0, 0.88, 0.95, 0.95]),
    ("thin", [0.42, 0.2, 0.0], [0.80, 0.60, 0.0, 1.02, 1.00, 0.90]),
    ("thick", [1.90, -0.2, 1.0], [0.38, 0.62, 0.1, 1.00, 1.05, 1.10]),
    ("bushy", [2.50, -0.3, 1.0], [0.28, 0.60, 0.0, 1.02, 1.00, 1.30]),
    ("sharp", [1.20, -0.2, 7.0], [0.35, 0.78, 0.5, 1.06, 1.15, 0.60]),
    ("fierce", [1.90, -0.8, 12.0], [0.25, 0.82, 0.6, 1.02, 1.20, 0.75]),
    ("stern", [1.45, -0.9, 6.0], [0.05, 0.70, 0.0, 1.00, 1.20, 0.90]),
    ("gentle", [0.85, 0.3, -6.0], [0.50, 0.50, 0.0, 0.95, 0.85, 0.95]),
    ("worried", [0.95, 0.6, -13.0], [0.15, 0.45, 0.0, 0.92, 1.05, 0.80]),
    ("long", [0.90, 0.0, 2.0], [0.55, 0.62, 0.0, 1.24, 1.00, 0.75]),
    ("short", [1.60, 0.3, 0.0], [0.30, 0.50, 0.0, 0.58, 1.05, 1.00]),
    ("tapered", [1.70, 0.0, 4.0], [0.55, 0.66, 0.2, 1.10, 1.35, 0.35]),
    ("ribbon", [0.80, 0.3, 0.0], [0.95, 0.55, 0.0, 1.06, 0.90, 0.60]),
    ("leaf", [1.60, 0.2, 3.0], [0.50, 0.52, 0.0, 1.10, 1.25, 0.05]),
    ("bow", [1.50, 0.5, -3.0], [1.80, 0.50, 0.0, 1.00, 0.10, 0.10]),
    ("comma", [1.55, 0.3, 1.0], [0.75, 0.40, 0.0, 0.98, 2.00, 0.05]),
    ("dot", [2.60, 1.3, 0.0], [0.00, 0.50, 0.0, 0.15, 1.00, 1.00]),
    ("bean", [2.20, 1.0, -5.0], [0.45, 0.50, 0.0, 0.44, 1.00, 0.95]),
    ("slash", [1.70, -0.5, 10.0], [0.00, 0.60, 0.0, 1.14, 0.70, 0.10]),
    ("corner", [1.55, -0.1, 9.0], [0.95, 0.74, 1.0, 1.06, 0.85, 0.15]),
    ("wistful", [1.30, 0.6, -13.0], [0.35, 0.40, 0.0, 1.04, 1.20, 0.10]),
    ("slit", [1.55, -0.2, 4.0], [0.45, 0.66, 0.2, 1.06, 1.05, 0.40]),
];

/// First of the brows with a clean edge.
pub const CLEAN: usize = 19;

/// Middle and half size of the opening of the left eye before anything is changed.
pub fn eye(kin: f64) -> [[f64; 2]; 2] {
    [0, 1].map(|i| blend(kin, |k| k.eye[i]))
}

/// The iris in eye units: middle and half size.
fn iris_at(f: &Face) -> [[f64; 2]; 2] {
    let (k, tall) = (f.iris_size, f.eye_height);
    // It stays round when the lids close in on it.
    [[-0.18, mix(0.153, 0.230, f.kin)], [mix(0.671, 0.620, f.kin) * k / f.eye_width.raised(0.6), mix(1.189, 1.143, f.kin) * k * mix(1.0, tall, 0.45) / tall]]
}

/// How deep the lids reach in, in head heights.
pub(crate) const LID: f64 = 0.045;

/// How far the ball lies behind the face at a place in eye units: it bulges in the middle.
fn sink(f: &Face, e: [f64; 2]) -> f64 {
    // Under the lids it falls away, so that a turning eye stays below the skin.
    // The wider the eye, the further its corners swing out.
    let wide = (f.eye_width - 1.0).max(0.0);
    // Full cheeks slope up to the lower lid.
    let full = (f.cheeks - 1.0).max(0.0);
    let under = if e[0] < 0.0 { 0.068 } else { 0.115 } * (1.0 + 3.0 * wide) * (e[0].abs() - 0.95 + 1.1 * wide).max(0.0) + 0.055 * (e[1].abs() - 0.82).max(0.0) + full * (-0.40 - e[1]).max(0.0) * e[0].clamp(0.0, 1.0);
    0.0045 + 0.0060 * (0.85 * e[0] * e[0] + 0.32 * e[1] * e[1]).min(1.35) + under
}

/// Depth of the bowl of the iris under its rim.
const BOWL: f64 = 0.021;

impl Head<'_> {
    /// The lids at `t` of the way from the inner to the outer corner, in eye units, after the
    /// expression has moved them.
    pub(crate) fn lids(&self, e: &Expression, t: f64) -> [[f64; 2]; 2] {
        let [her, his] = crate::kin::kin();
        let (k, c) = (self.face.kin, &self.face.cut);
        let at = |x: &[[f64; 2]], y: &[[f64; 2]], t: f64| { let (p, q) = (spline(x, t * 8.0), spline(y, t * 8.0)); [mix(p[0], q[0], k), mix(p[1], q[1], k)] };
        let up_at = |t: f64| c.own.map_or_else(|| at(&her.upper, &his.upper, t), |l| l.at(0, t));
        let mut up = up_at(t);
        // The highest place wanders: every place takes the height of one beside it.
        let from = if c.peak > 0.0 { t.raised(1.0 + 0.9 * c.peak) } else { 1.0 - (1.0 - t).raised(1.0 - 0.9 * c.peak) };
        up[1] = up_at(from)[1];
        let (i, o) = (up_at(0.0), up_at(1.0));
        let line = |x: f64| mix(i[1], o[1], ((x - i[0]) / (o[0] - i[0])).clamp(0.0, 1.0));
        // Rounder shoulders or a point, at the same height.
        let (b0, high) = (line(up[0]), 1.12);
        let b = ((up[1] - b0) / high).max(0.0);
        up[1] = if up[1] > b0 { b0 + high * b.raised(2f64.raised(-0.9 * c.top)) } else { up[1] };
        let mut low = c.own.map_or_else(|| at(&her.lower, &his.lower, t), |l| l.at(1, t));
        let l0 = line(low[0]);
        // Deep ones are round, not pointed.
        let d = ((l0 - low[1]) / 1.12).max(0.0);
        let d = if low[1] < l0 { -1.12 * d.raised(1.0 - 0.45 * c.bottom.max(0.0)) } else { low[1] - l0 };
        low[1] = l0 + d * (1.0 + 0.45 * c.bottom);
        // Corners, with what lies beside them.
        let corner = c.inner * (1.0 - t).powi(3) + c.outer * t.powi(3);
        up[1] += corner;
        low[1] += corner;
        let shut = 1.0 - e.eyes * (1.0 - 0.6 * self.face.lid);
        // Closed lids meet in a shallow bow low down, or on an arch when the eyes smile.
        let bow = 1.0 - (2.0 * t - 1.0).powi(2);
        let calm = mix(low[1] + 0.12, 0.30 * line(low[0]) - 0.40 - 0.36 * bow * self.face.eye_height.raised(-0.6), 0.75);
        let meet = mix(calm, bow * 0.75 - 0.45, e.joy);
        let gap = 0.02;
        let (top, base) = (mix(up[1], meet + gap, shut), mix(low[1], meet - gap, shut));
        // Narrowed eyes: the lower lid comes up, close to the middle of what is open.
        let base = mix(base, (0.5 * (top + base) - gap).max(base), 0.9 * e.squint);
        [[mix(up[0], low[0], shut), top], [low[0], base]]
    }

    fn eye_point(&self, side: f64, e: [f64; 2], back: f64) -> Vec3 {
        let p = self.eye_at(side, e);
        self.on_face(p[0], p[1]) - Vec3::Z * back
    }

    /// A place of the iris in eye units, from its middle in halves of its size. The iris stands
    /// upright in every eye, however the lids are tilted.
    fn on_iris(&self, x: f64, y: f64) -> [f64; 2] {
        let f = self.face;
        let ([c, r], [_, half]) = (iris_at(f), eye(f.kin));
        let k = half[1] * f.eye_height / (half[0] * f.eye_width);
        let (s, q) = f.eye_tilt.to_radians().sin_cos();
        let [x, y] = crate::looks::iris(f.look, f.much, f.kin, [x * r[0], y * r[1] * k]);
        [c[0] + x * q + y * s, c[1] + (y * q - x * s) / k]
    }

    /// A place of the iris on the plain face: from its middle towards the temple and up, in halves of
    /// its size.
    pub(crate) fn iris_place(&self, side: f64, [x, y]: [f64; 2]) -> Vec3 {
        let e = self.on_iris(x, y);
        let q = (x * x + y * y).min(1.0);
        let [c, _] = iris_at(self.face);
        self.eye_point(side, e, mix(sink(self.face, c), sink(self.face, e), q) + BOWL * (1.0 - q).raised(0.8))
    }

    /// The point an eye turns about: behind its middle, straight into the face, so that the turning
    /// eye slides along under the lids.
    pub(crate) fn pivot(&self, side: f64) -> Vec3 {
        const DEEP: f64 = 0.17;
        let at = |x: f64, y: f64| self.eye_point(side, [x, y], 0.0);
        let out = (at(0.6, 0.0) - at(-0.6, 0.0)).cross(at(0.0, 0.6) - at(0.0, -0.6)).normalized();
        crate::bend::Bend::new(self.face).skin(at(0.0, 0.0)) - out * (DEEP * out.z.signum())
    }

    /// The white, from the rim of the iris outwards.
    pub(crate) fn white(&self, side: f64) -> Mesh {
        const SEG: usize = 32;
        let f = self.face;
        let half = eye(f.kin)[1];
        let room = [1.05 + 0.030 / (half[0] * f.eye_width), 1.10 + 0.021 / (half[1] * f.eye_height)];
        let mut m = Mesh::default();
        let mut low: Option<Vec<u32>> = None;
        for k in [0.0, 0.12, 0.30, 0.55, 0.80, 1.0] {
            let row: Vec<u32> = (0..SEG)
                .map(|i| {
                    let (s, q) = (i as f64 / SEG as f64 * 2.0 * PI).sin_cos();
                    let rim = self.on_iris(0.985 * q, 0.985 * s);
                    // Out to a frame well behind the lids.
                    let to = |p: f64, d: f64, lim: f64| if d > 1e-6 { ((lim - p) / d).max(0.0) } else if d < -1e-6 { ((-lim - p) / d).max(0.0) } else { 9.0 };
                    let d = [q, s * 1.2];
                    // Far enough that no edge shows when the eye turns.
                    let far = to(rim[0], d[0], room[0]).min(to(rim[1], d[1], room[1])).max(0.04);
                    let e = [rim[0] + d[0] * far * k, rim[1] + d[1] * far * k];
                    m.vert(self.eye_point(side, e, sink(self.face, e)), [(0.5 + e[0] / 3.0).clamp(0.01, 0.99) as f32, (0.5 + e[1] / 4.0).clamp(0.01, 0.99) as f32])
                })
                .collect();
            if let Some(l) = low {
                m.stitch(&row, &l, true);
            }
            low = Some(row);
        }
        if side < 0.0 {
            m.quads.iter_mut().for_each(|q| q.reverse());
        }
        m
    }

    /// The iris, a bowl whose rim lies on the ball.
    pub(crate) fn iris(&self, side: f64) -> Mesh {
        const SEG: usize = 32;
        let [c, _] = iris_at(self.face);
        let mut m = Mesh::default();
        let put = |x: f64, y: f64, m: &mut Mesh| {
            let e = self.on_iris(x, y);
            let q = (x * x + y * y).min(1.0);
            // The rim lies on the ball everywhere, the bottom of the bowl under its middle.
            let back = mix(sink(self.face, c), sink(self.face, e), q) + BOWL * (1.0 - q).raised(0.8);
            // Each eye has its half of the picture, not mirrored: both catch the same light.
            let half = if side > 0.0 { 0.75 } else { 0.25 };
            m.vert(self.eye_point(side, e, back), [(half + 0.25 * x * side) as f32, (0.5 + 0.5 * y) as f32])
        };
        let mid = put(0.0, 0.0, &mut m);
        let rings = [0.22, 0.45, 0.68, 0.86, 1.0];
        for r in rings {
            for i in 0..SEG {
                let (s, k) = (i as f64 / SEG as f64 * 2.0 * PI).sin_cos();
                put(k * r, s * r, &mut m);
            }
        }
        let id = |j: usize, i: usize| (1 + j * SEG + i % SEG) as u32;
        for i in 0..SEG {
            m.tri(mid, id(0, i), id(0, i + 1));
            for j in 0..rings.len() - 1 {
                m.quad(id(j, i), id(j + 1, i), id(j + 1, i + 1), id(j, i + 1));
            }
        }
        if side < 0.0 {
            m.quads.iter_mut().for_each(|q| if q[2] == q[3] { q.swap(0, 1) } else { q.reverse() });
        }
        m
    }

    /// The light on the eye, floating right behind the lids.
    pub(crate) fn shine(&self, side: f64) -> Mesh {
        let f = self.face;
        let mut m = Mesh::default();
        // An outline around a middle, in units of the iris as the viewer sees it.
        let mut blob = |at: [f64; 2], pts: Vec<[f64; 2]>| {
            let put = |p: [f64; 2], m: &mut Mesh| {
                m.vert(self.eye_point(side, self.on_iris(side * p[0], p[1]), 0.0030), [0.5, 0.5])
            };
            let mid = put(at, &mut m);
            let ring: Vec<u32> = pts.iter().map(|p| put([at[0] + p[0], at[1] + p[1]], &mut m)).collect();
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                // Mirrored twice, by the place and by the side: it always turns the same way.
                m.tri(mid, a, b);
            }
        };
        let s = f.shine;
        let round = |w: f64, h: f64, deg: f64| -> Vec<[f64; 2]> {
            let (sn, cs) = deg.to_radians().sin_cos();
            (0..18).map(|i| { let (q, k) = (f64::from(i) / 18.0 * 2.0 * PI).sin_cos(); [s * (w * k * cs - h * q * sn), s * (w * k * sn + h * q * cs)] }).collect()
        };
        // A woman's light stands, a man's lies.
        let main = round(mix(0.24, 0.27, f.kin), mix(0.155, 0.10, f.kin), mix(-38.0, 0.0, f.kin));
        let at = [-0.60, mix(0.24, -0.14, f.kin)];
        match f.gaze.light {
            Light::Oval => {
                blob(at, main);
                blob([0.46, -0.46], round(0.065, 0.055, 0.0));
            }
            Light::Double => {
                blob([-0.42, 0.36], round(0.25, 0.21, -30.0));
                blob([0.42, -0.42], round(0.12, 0.10, -30.0));
            }
            Light::Triple => {
                blob([-0.42, 0.38], round(0.24, 0.19, -30.0));
                blob([-0.60, -0.10], round(0.10, 0.09, 0.0));
                blob([0.44, -0.40], round(0.13, 0.11, 0.0));
            }
            Light::Window => {
                for (x, y) in [(-0.58, 0.44), (-0.34, 0.48), (-0.57, 0.16), (-0.33, 0.20)] {
                    blob([x, y], [[-0.10, -0.12], [0.10, -0.10], [0.10, 0.12], [-0.10, 0.10]].map(|p| p.map(|k| k * s)).to_vec());
                }
                blob([0.44, -0.44], round(0.08, 0.07, 0.0));
            }
            Light::Sparkle => {
                let star = |big: f64| (0..16).map(|i| { let (q, k) = (f64::from(i) / 16.0 * 2.0 * PI).sin_cos(); let a = if i % 4 == 0 { 1.0 } else if i % 4 == 2 { 0.26 } else { 0.40 }; [s * big * a * k, s * big * a * q] }).collect::<Vec<_>>();
                blob([-0.40, 0.34], star(0.36));
                blob([0.42, -0.38], star(0.18));
            }
            // Nothing to see, but the part stays: faces move the same parts in every character.
            Light::None => blob([0.0, 0.0], round(0.0, 0.0, 0.0)),
        }
        m
    }

    /// The lashes: the drawn shape of the upper ones with their points, and the fine lower line.
    /// Every point keeps its place beside the lid it is nearest to, so they close with the eye.
    pub(crate) fn lashes(&self, side: f64, e: &Expression) -> Mesh {
        let (kin, f) = (near(self.face.kin), self.face);
        if let Some(d) = f.ink {
            return self.drawn(side, e, d);
        }
        let [at, half] = kin.eye;
        let lash = crate::looks::lashes(f.look, f.kin).unwrap_or(&kin.lash);
        let calm: Vec<[[f64; 2]; 2]> = (0..=48).map(|i| { let t = f64::from(i) / 6.0; [spline(&kin.upper, t), spline(&kin.lower, t)] }).collect();
        let now: Vec<[[f64; 2]; 2]> = (0..=48).map(|i| self.lids(e, f64::from(i) / 48.0)).collect();
        let open = e.eyes.clamp(0.0, 1.0);
        let mut m = Mesh::default();
        for p in &lash.at {
            let q = [(p[0] - at[0]) / half[0], (p[1] - at[1]) / half[1]];
            let far = |i: usize, k: usize| { let l = calm[i][k]; (l[0] - q[0]).far((l[1] - q[1]) * half[1] / half[0]) };
            let best = |k: usize| (0..calm.len()).min_by(|a, b| far(*a, k).total_cmp(&far(*b, k))).unwrap_or(0);
            let (u, l) = (best(0), best(1));
            // Only the thin line under the eye belongs to the lower lid.
            let (i, k) = if q[1] < -0.55 && q[0] < 0.75 { (l, 1) } else { (u, 0) };
            let size = f.lash_size * if k == 0 { mix(0.62, 1.0, open) } else { 1.0 };
            // Low eyes keep lashes of the usual height.
            let rise = f.eye_height.raised(-0.6);
            let off = [(q[0] - calm[i][k][0]) * size, (q[1] - calm[i][k][1]) * size * rise + if k == 0 { 0.5 * f.flick * ramp(0.7, 1.5, q[0]) } else { 0.0 }];
            // What hangs down at the outer corner folds up with the eye.
            let off = [off[0], if off[1] < 0.0 && k == 0 { off[1] * mix(0.25, 1.0, open) } else { off[1] }];
            let s = self.eye_at(side, [now[i][k][0] + off[0], now[i][k][1] + off[1]]);
            m.vert(self.beside(s[0], s[1]) + Vec3::Z * if k == 0 { 0.0075 } else { 0.004 }, [0.5, 0.5]);
        }
        for t in &lash.tris {
            if side > 0.0 { m.tri(t[0], t[1], t[2]) } else { m.tri(t[1], t[0], t[2]) }
        }
        m
    }

    pub(crate) fn brow(&self, side: f64, e: &Expression) -> Mesh {
        let (kin, f) = (near(self.face.kin), self.face);
        let brow = crate::looks::brows(f.look, f.kin).unwrap_or(&kin.brow);
        let (all, b) = (&brow.at, &f.brow_cut);
        let (x0, x1) = all.iter().fold((1.0, 0.0), |a: (f64, f64), p| (a.0.min(p[0]), a.1.max(p[0])));
        let level = all.iter().map(|p| p[1]).sum::<f64>() / all.len() as f64;
        // A bend that rises to its highest place and falls behind it.
        let bend = |t: f64| {
            let k = if t < b.peak { t / b.peak } else { (1.0 - t) / (1.0 - b.peak) }.clamp(0.0, 1.0);
            mix((0.5 * PI * k).sin(), k, b.corner)
        };
        let thick = |t: f64| {
            let k = if t < 0.5 { 2.0 * t } else { 2.0 * t - 1.0 };
            let k = if b.clean { smooth(k) } else { k };
            f.brow_size * if t < 0.5 { mix(b.inner, 1.0, k) } else { mix(1.0, b.outer, k) }
        };
        // Short brows keep to the middle over the eye.
        let along = |t: f64| x0 + (x1 - x0) * (t * b.length + 0.40 * (1.0 - b.length).max(0.0));
        let moved = |x: f64, t: f64| 0.01 * f.brow_y + f.brow_tilt.to_radians() * (x - 0.16) + 0.026 * e.brow + 0.042 * e.brow_slant * (t - 0.45);
        let own = |t: f64| level - 0.010 + 0.034 * b.arch * bend(t);
        let mut m = Mesh::default();
        if b.clean {
            let half = mix(0.0050, 0.0066, f.kin);
            let ends = if b.slit > 0.0 { vec![[0.0, b.slit - 0.022], [b.slit + 0.022, 1.0]] } else { vec![[0.0, 1.0]] };
            for [from, to] in ends {
                const N: usize = 26;
                let mut last: Option<[u32; 2]> = None;
                for i in 0..=N {
                    // Closer together towards the ends, which are round.
                    let t = mix(from, to, 0.5 - 0.5 * (PI * i as f64 / N as f64).cos());
                    let x = along(t);
                    let slope = (own((t + 0.02).min(1.0)) - own((t - 0.02).max(0.0))) / (along((t + 0.02).min(1.0)) - along((t - 0.02).max(0.0)));
                    let k = 1.0 / slope.far(1.0);
                    let h = half * thick(t);
                    // As wide as it is thick at a round end.
                    let cap = |d: f64| { let d = (d * (x1 - x0) * b.length / h.max(1e-5)).min(1.0); (1.0 - (1.0 - d) * (1.0 - d)).sqrt() };
                    let h = h * cap(t) * cap(1.0 - t);
                    // The shaved line leans.
                    let lean = if b.slit > 0.0 && (t - b.slit).abs() < 0.03 { 0.35 } else { -slope * k };
                    let now = [1.0, -1.0].map(|s| { let (x, y) = (x + s * h * lean, own(t) + s * h * k); m.vert(self.on_face(side * x, y + moved(x, t)) + Vec3::Z * 0.005, [0.5, 0.5]) });
                    if let Some(o) = last {
                        if side > 0.0 { m.quad(o[1], now[1], now[0], o[0]) } else { m.quad(o[0], now[0], now[1], o[1]) }
                    }
                    last = Some(now);
                }
            }
            return m;
        }
        for p in all {
            // The middle of the stroke here: size makes it thicker, not longer.
            let (low, high) = all.iter().filter(|q| (q[0] - p[0]).abs() < 0.014).fold((1.0, 0.0), |a: (f64, f64), q| (a.0.min(q[1]), a.1.max(q[1])));
            let (mid, t) = (0.5 * (low + high), (p[0] - x0) / (x1 - x0));
            let x = along(t);
            // Heavy brows are evenly thick, or every uneven spot would grow with them.
            let even = (0.0052 / (0.5 * (high - low)).max(0.0012)).raised(0.75 * ramp(1.3, 2.2, f.brow_size));
            let y = mix(mid, own(t), b.own) + (p[1] - mid) * thick(t) * even + moved(x, t);
            m.vert(self.on_face(side * x, y) + Vec3::Z * 0.005, [0.5, 0.5]);
        }
        for t in &brow.tris {
            if side > 0.0 { m.tri(t[0], t[1], t[2]) } else { m.tri(t[1], t[0], t[2]) }
        }
        m
    }
}

/// The upper lid over the ball as heights by place, for the shadow it throws.
fn lid_line(f: &Face) -> Vec<f64> {
    let h = Head::plain(f);
    let up: Vec<[f64; 2]> = (0..=64).map(|i| h.lids(&Expression::CALM, f64::from(i) / 64.0)[0]).collect();
    (0..=60)
        .map(|i| {
            let x = f64::from(i) / 20.0 - 1.5;
            let k = up.windows(2).position(|w| x <= w[1][0]).unwrap_or(up.len() - 2);
            let t = ((x - up[k][0]) / (up[k + 1][0] - up[k][0]).max(1e-6)).clamp(0.0, 1.0);
            mix(up[k][1], up[k + 1][1], t)
        })
        .collect()
}

/// How dark the lid makes a place of the eye, 0 to 1: a firm edge under the lashes that follows
/// the lid, and a soft rest below it.
fn lid_shadow(line: &[f64], e: [f64; 2]) -> f64 {
    let x = ((e[0] + 1.5) * 20.0).clamp(0.0, 59.999);
    let (i, t) = (x as usize, x.fract());
    let d = mix(line[i], line[i + 1], t) - e[1];
    0.72 * ramp(0.52, 0.40, d) + 0.28 * ramp(1.05, 0.30, d)
}

/// The eye as the painter of the face finds it.
pub(crate) struct Spot {
    line: Vec<f64>,
    /// The black along the upper lid, in head heights from the middle of the eye: place and half
    /// width.
    lid: Vec<[f64; 3]>,
    mid: [f64; 2],
    size: [f64; 2],
    turn: (f64, f64),
    /// Middle and size on the head as it came.
    plain: [[f64; 2]; 2],
}

impl Spot {
    pub(crate) fn new(f: &Face) -> Self {
        let [at, half] = eye(f.kin);
        let (mid, size) = (at, [half[0] * f.eye_width, half[1] * f.eye_height]);
        let h = Head::plain(f);
        let lid = (0..=40)
            .map(|i| {
                let t = f64::from(i) / 40.0;
                let p = h.flat(h.lids(&Expression::CALM, t)[0]);
                // Never wider than the lashes over it, and gone where those of the head thin out.
                let wide = f.ink.map_or(0.0050 * ramp(0.14, 0.32, t), |d| 0.0050f64.min(0.75 * half[0] * f.lash_size * f.lash_cut[0] * d.thick(t)));
                [p[0], p[1], wide - 0.0010]
            })
            .collect();
        Self { line: lid_line(f), lid, mid, size, turn: f.eye_tilt.to_radians().sin_cos(), plain: [at, half] }
    }

    /// Eye units of a place of the face, seen on its left half.
    fn units(&self, x: f64, y: f64) -> [f64; 2] {
        let (x, y, (s, c)) = (x - self.mid[0], y - self.mid[1], self.turn);
        [(x * c + y * s) / self.size[0], (y * c - x * s) / self.size[1]]
    }

    /// Where the colours around the eye of the plain head lie for this one, so that they go with
    /// its size and place.
    pub(crate) fn unmoved(&self, x: f64, y: f64) -> [f64; 2] {
        let e = self.units(x, y);
        let near = ramp(2.3, 1.35, (0.85 * e[0]).far(0.62 * e[1]));
        [mix(x, self.plain[0][0] + e[0] * self.plain[1][0], near), mix(y, self.plain[0][1] + e[1] * self.plain[1][1], near)]
    }

    /// The skin right beside the upper lid, 0 to 1: it has the colour of the lashes, so that none
    /// of it shows between them and the eye from the side.
    pub(crate) fn rim(&self, x: f64, y: f64) -> f64 {
        let p = [x - self.mid[0], y - self.mid[1]];
        if p[0].far(p[1]) > 1.6 * self.size[0].max(self.size[1]) {
            return 0.0;
        }
        ramp(0.0010, -0.0010, crate::paint::stroke(p, &self.lid))
    }

    /// Whether a place is close to the eye, 0 to 1.
    pub(crate) fn near(&self, x: f64, y: f64) -> f64 {
        let e = self.units(x, y);
        ramp(2.3, 1.2, (0.85 * e[0]).far(0.62 * e[1]))
    }

    /// How strong the colour on the lid is at a place.
    pub(crate) fn lid(&self, x: f64, y: f64) -> f64 {
        let e = self.units(x, y);
        if e[0].abs() > 1.5 {
            return 0.0;
        }
        let i = ((e[0] + 1.5) * 20.0).clamp(0.0, 59.999);
        let (k, t) = (i as usize, i.fract());
        // From the lid up to the fold, thinner towards the corners.
        let over = (e[1] - mix(self.line[k], self.line[k + 1], t)) * self.size[1] / 0.0445;
        let high = 1.15 * (1.0 - (e[0] / 1.38).powi(4)).max(0.0);
        ramp(-0.35, -0.05, over) * ramp(high, 0.45 * high, over) * ramp(-1.12, -0.80, e[0]) * ramp(1.30, 0.85, e[0]) * 0.85
    }
}

pub fn paint_white(f: &Face) -> Image {
    let line = lid_line(f);
    let shade = mix3([0.70, 0.64, 0.72], f.skin, 0.22);
    let pink = tint(f.skin, [0.96, 0.66, 0.62]);
    Image::paint(256, 256, |u, w| {
        let e = [(u - 0.5) * 3.0, (w - 0.5) * 4.0];
        let mut c = [0.985, 0.980, 0.985];
        // The ball turns away towards the corners.
        c = mix3(c, shade, 0.42 * ramp(0.62, 1.10, e[0].abs()));
        c = mix3(c, pink, 0.60 * ramp(-0.86, -1.04, e[0]));
        mix3(c, shade, 0.92 * lid_shadow(&line, e))
    })
}

/// Distance-like value of the pupil, negative inside.
fn pupil_edge(p: Pupil, x: f64, y: f64, k: f64) -> f64 {
    let (x, y) = (x / k, (y - 0.06) / k);
    match p {
        Pupil::Tall => oval([x, y], [0.0, 0.03], [0.215, 0.300], 0.0),
        Pupil::Round => oval([x, y], [0.0, 0.0], [0.250, 0.250], 0.0),
        Pupil::Slit => {
            // Two arcs that meet in points.
            let half = 0.150 * (1.0 - (y / 0.56).powi(2)).max(0.0);
            x.abs() - half + 0.10 * (y.abs() - 0.56).max(0.0)
        }
        Pupil::Wide => oval([x, y], [0.0, 0.0], [0.360, 0.380], 0.0),
        Pupil::Dot => oval([x, y], [0.0, 0.0], [0.085, 0.105], 0.0),
        Pupil::Star => {
            let a = (x.atan2(y) / (0.4 * PI)).rem_euclid(1.0);
            let k = (2.0 * a - 1.0).abs();
            x.far(y) - mix(0.17, 0.37, k.raised(1.5))
        }
        Pupil::Heart => {
            let (x, y) = (x.abs(), y + 0.06);
            let lobe = (x - 0.13).far(y - 0.12) - 0.155;
            let tip = (x * 0.77 + (0.12 - y) * 0.64 - 0.255).max(y - 0.12).max(-y - 0.30);
            lobe.min(tip)
        }
        Pupil::None => 1.0,
    }
}

/// Both irises side by side, the right one first.
pub fn paint_iris(f: &Face) -> Image {
    let brush = IrisBrush::new(f);
    let tones = [f.gaze.tones(false), f.gaze.tones(true)];
    Image::paint(768, 384, |u, w| {
        let left = u >= 0.5;
        brush.at(left, 4.0 * (u - if left { 0.75 } else { 0.25 }), 2.0 * w - 1.0, tones[usize::from(left)])
    })
}

/// How the iris of a face is painted, place by place.
pub(crate) struct IrisBrush<'a> {
    f: &'a Face,
    line: Vec<f64>,
}

impl<'a> IrisBrush<'a> {
    pub(crate) fn new(f: &'a Face) -> Self {
        Self { f, line: lid_line(f) }
    }

    /// The colour at a place from the middle of the iris in halves of its size, sideways as the
    /// viewer sees it, with the three tones of [`Gaze::tones`]. Every colour of it is a mixture of
    /// those and of black.
    pub(crate) fn at(&self, left: bool, x: f64, y: f64, [night, main, light]: [Rgb; 3]) -> Rgb {
        let (f, g) = (self.f, &self.f.gaze);
        let h = Head::plain(f);
        // Drawn styles stay flat, the painted ones get threads and a deep bowl.
        let rich = if matches!(g.style, Style::Flat | Style::Rings | Style::Half | Style::Ink) { 0.30 } else { 1.0 };
        let black = hex(0x100c14);
        let (r, a) = (x.far(y), y.atan2(x));
        let dark = times(night, 0.72);
        // Threads of the iris, from the pupil to the rim.
        let thread = |n: f64, turn: f64| 0.5 + 0.5 * (a * n + 1.7 * (a * 5.0 + turn).sin() + turn).sin();
        let fine = thread(38.0, 0.0) * thread(23.0, 1.3);
        let down = |from: f64, to: f64| ramp(from, to, y);
        let mut p = match g.style {
            Style::Glow => {
                let mut p = mix3(night, dark, down(0.0, 0.9));
                p = mix3(p, mix3(night, main, 0.45), 0.80 * down(0.10, -0.50) * ramp(0.25, 0.75, x.abs()));
                let wide = mix(0.24, 0.76, down(0.05, -0.70));
                let wedge = ramp(wide + 0.10, wide - 0.12, x.abs()) * down(0.14, -0.10);
                p = mix3(p, main, 0.95 * wedge);
                p = mix3(p, light, 0.88 * ramp(wide * 0.92, wide * 0.40, (x + 0.04).abs()) * down(-0.10, -0.44));
                mix3(p, times(main, 0.72), 0.55 * down(-0.62, -0.92) * wedge)
            }
            Style::Soft => {
                let p = mix3(night, main, down(0.55, -0.15));
                mix3(p, light, 0.92 * down(-0.12, -0.80))
            }
            Style::Rays => {
                let mut p = mix3(night, main, down(0.70, 0.0));
                p = mix3(p, light, 0.80 * thread(16.0, 0.4).powi(2) * ramp(0.26, 0.42, r) * ramp(0.92, 0.55, r) * down(0.75, -0.15));
                mix3(p, light, 0.60 * down(-0.35, -0.90))
            }
            Style::Ring => {
                let p = mix3(night, main, down(0.60, -0.10));
                let ring = ramp(0.26, 0.34, r) * ramp(0.62, 0.42, r + 0.05 * thread(20.0, 0.9));
                mix3(p, light, 0.88 * ring * down(0.80, 0.0).max(0.35))
            }
            Style::Crescent => {
                let p = mix3(dark, mix3(night, main, 0.60), down(0.40, -0.50));
                // The far wall of the bowl catches the light.
                let c = ramp(0.52, 0.66, x.far(y - 0.22)) * down(0.15, -0.40);
                mix3(mix3(p, main, 0.95 * c), light, 0.85 * ramp(0.72, 0.92, x.far(y - 0.22)) * down(-0.20, -0.60))
            }
            Style::Gem => {
                // Facets: wedges around the pupil in two rows, each in one tone, light along the cuts.
                let row = usize::from(r > 0.58);
                let n = [7.0, 11.0][row];
                let i = (a / (2.0 * PI) + 0.5) * n + 0.5 * row as f64;
                let k = hash(i.floor() as i64 * 31 + row as i64 * 977 + 5);
                let p = mix3(night, main, (down(0.65, -0.15) + 0.9 * (k - 0.5)).clamp(0.0, 1.0));
                let p = mix3(p, light, (1.1 * down(0.15, -0.85) * (0.10 + k)).clamp(0.0, 0.95));
                let cut = ((i.fract() - 0.5).abs() - 0.5).abs() * 2.0 * PI / n * r;
                mix3(p, light, 0.70 * ramp(0.030, 0.008, cut.min((r - 0.58).abs())) * down(0.60, -0.10))
            }
            Style::Stars => {
                let mut p = mix3(dark, main, down(0.45, -0.55));
                p = mix3(p, light, 0.70 * down(-0.35, -0.95));
                for i in 0..26 {
                    let (d, t) = (0.34 + 0.56 * hash(i * 7 + 1), 2.0 * PI * hash(i * 7 + 2));
                    let size = 0.016 + 0.046 * hash(i * 7 + 3).powi(3);
                    p = mix3(p, mix3(light, [1.0; 3], 0.65), 0.95 * edge((x - d * t.cos()).far(y - d * t.sin()) - size, 0.022));
                }
                p
            }
            Style::Deep => {
                let p = mix3(night, main, 0.85 * down(0.40, -0.60));
                mix3(p, light, 0.42 * down(-0.35, -0.95))
            }
            Style::Flat => {
                let p = mix3(main, mix3(night, main, 0.40), edge(0.16 + 0.10 * x * x - y, 0.05));
                mix3(p, light, 0.85 * edge(oval([x, y], [0.0, -0.62], [0.52, 0.26], 0.0), 0.05))
            }
            Style::Rings => {
                let ring = |at: f64, wide: f64| edge((r - at).abs() - wide, 0.05);
                let p = mix3(mix3(main, dark, 0.55 * ring(0.52, 0.030).max(ring(0.80, 0.030))), light, (0.95 * ring(0.36, 0.070)).max(0.80 * ring(0.67, 0.060)));
                mix3(p, mix3(night, main, 0.35), 0.62 * ramp(-0.05, 0.75, y))
            }
            Style::Half => {
                let p = mix3(main, light, down(-0.30, -0.95));
                mix3(p, mix3(black, night, 0.12), edge(-0.06 - 0.16 * x * x - y, 0.09))
            }
            Style::Ink => mix3(mix3(black, night, 0.25), main, 0.40 * down(-0.45, -0.95)),
        };
        // Threads everywhere, strongest towards the rim.
        p = mix3(p, times(p, 0.62), rich * 0.42 * fine * ramp(0.30, 0.80, r));
        p = mix3(p, mix3(p, light, 0.55), rich * 0.30 * thread(29.0, 2.2) * ramp(0.25, 0.45, r) * ramp(0.90, 0.60, r) * down(0.35, -0.35));
        // A bowl: the wall under the light is dark, the one across from it bright.
        let wall = ramp(0.35, 0.95, r);
        p = mix3(p, dark, rich * 0.45 * wall * ramp(-0.10, 0.75, (0.80 * y - 0.60 * x) / r.max(0.01)));
        p = mix3(p, light, rich * 0.34 * ramp(0.58, 0.80, r) * ramp(0.95, 0.84, r) * ramp(0.35, 0.95, (0.60 * x - 0.80 * y) / r.max(0.01)));
        // The pupil lies at the bottom of it, with a breath of light around.
        let d = pupil_edge(g.pupil, x, y, f.pupil);
        p = mix3(p, mix3(main, light, 0.35), rich * 0.45 * edge(d - 0.07, 0.12) * down(0.55, 0.0));
        p = mix3(p, mix3(black, night, 0.30 * down(0.10, -0.30)), 0.97 * edge(d, 0.045));
        // The dark rim, soft inside and firm outside.
        p = mix3(p, mix3(black, night, 0.55), 0.75 * ramp(0.76, 0.94, r));
        p = mix3(p, black, ramp(0.92, 0.965, r));
        // Then the shadow of the lid over all of it.
        let e = h.on_iris(if left { x } else { -x }, y);
        mix3(p, mix3(black, night, 0.35), 0.66 * lid_shadow(&self.line, e))
    }
}
