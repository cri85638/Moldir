//! The last hand on a character: colours turned, layers painted over its pictures, and how lines,
//! shade and light are drawn. All of it works on the finished pieces, so nothing else knows of it.

use crate::mesh::Far;
use crate::cache::made_once;
use crate::canvas::{self, digest, Canvas, Layer};
use crate::character::DYED;
use crate::model::Model;
use crate::paint::{mix3, tint, Image, Rgb};

/// What can be named besides a single piece.
pub const GROUPS: [&str; 8] = ["all", "skin", "hair", "eyes", "lashes", "brows", "mouth", "clothes"];

/// Whether a piece belongs to a group, or is the one that is named.
pub fn belongs(piece: &str, group: &str) -> bool {
    let of = match piece {
        "body" | "tan_lines" | "face" | "neck" | "lid_line" => "skin",
        "hair" | "hair_cut" => "hair",
        n if DYED.contains(&n) => "hair",
        "iris" | "eye_white" | "eye_shine" => "eyes",
        "lash" => "lashes",
        "brow" => "brows",
        "mouth" => "mouth",
        _ => "clothes",
    };
    group == "all" || group == piece || group == of
}

/// Colours of a piece turned as a whole.
#[derive(Debug, Clone, PartialEq)]
pub struct Tone {
    pub on: String,
    /// Degrees round the circle of colours.
    pub hue: f64,
    /// Strength of the colours, brightness from -1 to 1, and difference of light and dark.
    pub sat: f64,
    pub light: f64,
    pub contrast: f64,
    /// Everything towards one colour, and how far.
    pub color: Option<Rgb>,
    pub mix: f64,
}

impl Tone {
    pub fn new(on: &str) -> Self {
        Self { on: on.into(), hue: 0.0, sat: 1.0, light: 0.0, contrast: 1.0, color: None, mix: 1.0 }
    }

    pub fn of(&self, c: Rgb) -> Rgb {
        let [h, s, l] = canvas::hsl(c);
        let c = canvas::from_hsl([h + self.hue / 60.0, (s * self.sat).clamp(0.0, 1.0), l]);
        let c = match self.color {
            None => c,
            Some(to) => {
                // Its light and dark stay, in the new colour.
                let [th, ts, tl] = canvas::hsl(to);
                let l = canvas::hsl(c)[2];
                mix3(c, canvas::from_hsl([th, ts, (l + 0.55 * (tl - 0.5)).clamp(0.0, 1.0)]), self.mix)
            }
        };
        c.map(|v| {
            let v = 0.5 + (v - 0.5) * self.contrast;
            if self.light >= 0.0 { v + (1.0 - v) * self.light } else { v * (1.0 + self.light) }.clamp(0.0, 1.0)
        })
    }
}

/// How a group of pieces is drawn, against the usual; none leaves it as it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Finish {
    pub on: String,
    /// Width of the ink line, 1 as usual, and its colour.
    pub line: Option<f64>,
    pub ink: Option<Rgb>,
    /// Colour the shade multiplies with, and how dark it is, 1 as usual.
    pub shade: Option<Rgb>,
    pub dark: Option<f64>,
    /// Where light turns to shade, and how softly.
    pub shift: Option<f64>,
    pub soft: Option<f64>,
    /// Light along the edge: its strength, colour and width.
    pub rim: Option<f64>,
    pub rim_color: Option<Rgb>,
    pub rim_width: Option<f64>,
    /// Light of its own.
    pub glow: Option<f64>,
    pub glow_color: Option<Rgb>,
}

impl Finish {
    pub fn new(on: &str) -> Self {
        Self { on: on.into(), line: None, ink: None, shade: None, dark: None, shift: None, soft: None, rim: None, rim_color: None, rim_width: None, glow: None, glow_color: None }
    }
}

/// How light falls on a surface beyond its two tones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    /// Where shade begins, -1 to 1, and how softly, 0 to 1.
    pub shift: f64,
    pub soft: f64,
    /// Light added along the edge, and the power that keeps it narrow.
    pub rim: Rgb,
    pub narrow: f64,
    pub glow: Rgb,
}

impl Default for Light {
    fn default() -> Self {
        Self { shift: -0.05, soft: 0.05, rim: [0.0; 3], narrow: 5.0, glow: [0.0; 3] }
    }
}

fn dark(shade: Rgb, k: f64) -> Rgb {
    shade.map(|c| c.max(0.02).raised(k).clamp(0.0, 1.0))
}

/// Under what the picture of a piece with these layers is kept.
pub(crate) fn layers_key(canvas: &Canvas, own: &[&Layer]) -> String {
    format!("layers {:x} {:x}", canvas.key, digest(&own))
}

/// Everything asked for, on a finished model.
pub fn apply(m: &mut Model, tones: &[Tone], layers: &[Layer], looks: &[Finish]) {
    for t in 0..m.toons.len() {
        let name = m.toons[t].name;
        let own: Vec<&Tone> = tones.iter().filter(|t| belongs(name, &t.on)).collect();
        if !own.is_empty() {
            let old = m.toons[t].image.clone();
            let turn = |c: Rgb| own.iter().fold(c, |c, t| t.of(c));
            m.toons[t].image = made_once(format!("tone {:x} {own:?}", old.digest()), || recoloured(&old, &turn));
            m.toons[t].ink = turn(m.toons[t].ink);
        }
    }
    let mut on: Vec<&str> = layers.iter().filter(|l| !l.ops.is_empty()).map(|l| l.on.as_str()).collect();
    on.dedup();
    for name in on.iter().enumerate().filter(|(i, n)| !on[..*i].contains(n)).map(|x| x.1) {
        let own: Vec<&Layer> = layers.iter().filter(|l| l.on == *name && !l.ops.is_empty()).collect();
        for k in 0..m.parts.len() {
            if m.parts[k].name != *name {
                continue;
            }
            let canvas = canvas_of(m, k);
            let t = m.parts[k].toon;
            m.toons[t].image = made_once(layers_key(&canvas, &own), || canvas.image(&own));
            m.canvases.push((k, canvas));
        }
    }
    if looks.is_empty() {
        return;
    }
    m.lights = (0..m.toons.len()).map(|t| m.light(t)).collect();
    for (t, light) in m.toons.iter_mut().zip(&mut m.lights) {
        // What is said last about a measure counts, and more about one piece than about all.
        let mut own: Vec<&Finish> = looks.iter().filter(|f| belongs(t.name, &f.on)).collect();
        own.sort_by_key(|f| if f.on == "all" { 0 } else if f.on == t.name { 2 } else { 1 });
        let (mut rim, mut rim_color, mut glow, mut glow_color) = (None, [1.0; 3], 0.0, None);
        for f in own {
            if let Some(k) = f.line { t.line *= k }
            if let Some(c) = f.ink { t.ink = c }
            // Light and dark of a face are painted; only who names it changes that.
            let painted = matches!(t.name, "face" | "neck") && f.on != t.name;
            if !painted && t.shade != [1.0; 3] || f.on == t.name {
                if let Some(c) = f.shade { t.shade = c }
                if let Some(k) = f.dark { t.shade = dark(t.shade, k) }
            }
            if let Some(k) = f.shift { light.shift = k }
            if let Some(k) = f.soft { light.soft = k }
            if let Some(k) = f.rim { rim = Some(k) }
            if let Some(c) = f.rim_color { rim_color = c }
            if let Some(k) = f.rim_width { light.narrow = 14.0 * (1.2f64 / 14.0).raised(k) }
            if let Some(k) = f.glow { glow = k }
            if let Some(c) = f.glow_color { glow_color = Some(c) }
        }
        if let Some(k) = rim { light.rim = rim_color.map(|c| c * k) }
        if glow > 0.0 {
            light.glow = glow_color.unwrap_or_else(|| t.image.average()).map(|c| c * glow);
        }
    }
}

fn recoloured(i: &Image, f: &dyn Fn(Rgb) -> Rgb) -> Image {
    // Neighbours often have the same colour.
    let mut last = ([0u8; 3], f([0.0; 3]).map(|c| (c * 255.0).round() as u8));
    let px = i
        .pixels()
        .into_iter()
        .map(|p| {
            let c = [p[0], p[1], p[2]];
            if c != last.0 {
                last = (c, f(c.map(|c| f64::from(c) / 255.0)).map(|c| (c * 255.0).round() as u8));
            }
            [last.1[0], last.1[1], last.1[2], p[3]]
        })
        .collect();
    Image::from_rgba(i.w, i.h, px)
}

/// Gives a piece of a model a picture that can be painted, and returns it as a canvas.
pub fn canvas_of(m: &mut Model, k: usize) -> Canvas {
    let t = m.parts[k].toon;
    if canvas::crowded(&m.parts[k].mesh) {
        let (mesh, image) = (m.parts[k].mesh.clone(), m.toons[t].image.clone());
        let key = canvas::of_mesh(&mesh);
        let (new, picture, from) = made_once(format!("spread {key:x} {:x}", image.digest()), || canvas::spread(&mesh, &image));
        if let Some(mask) = &m.toons[t].line_mask {
            let same = Image::paint(image.w, image.h, |u, v| mask.sample(u, v));
            m.toons[t].line_mask = Some(canvas::spread(&mesh, &same).1);
        }
        for s in m.shapes.iter_mut().flat_map(|s| s.moves.iter_mut()).filter(|s| s.0 == k) {
            s.1 = from.iter().map(|i| s.1[*i as usize]).collect();
        }
        if let Some(Some(k)) = m.maps.get(t).cloned() {
            let laid = k.laid.as_ref().map(|l| l.moved(canvas::patches(&mesh, &new, &from)));
            m.maps[t] = Some(crate::maps::Maps { height: canvas::spread(&mesh, &k.height).1, occlusion: canvas::spread(&mesh, &k.occlusion).1, laid });
        }
        m.parts[k].mesh = new;
        m.toons[t].image = picture;
    }
    let (mesh, image) = (&m.parts[k].mesh, &m.toons[t].image);
    made_once(format!("canvas {:x} {:x}", canvas::of_mesh(mesh), image.digest()), || Canvas::new(mesh, image))
}

/// Colour of a lit or shaded point with the light along its edge.
pub fn lit(l: &Light, c: Rgb, facing: f64) -> Rgb {
    let rim = (1.0 - facing.clamp(0.0, 1.0)).raised(l.narrow);
    let glow = tint(l.glow, [1.0; 3]);
    [0, 1, 2].map(|i| (c[i] + l.rim[i] * rim + glow[i]).min(1.0))
}
