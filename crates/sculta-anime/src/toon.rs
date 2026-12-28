//! Pictures of a model in two flat tones with ink lines, the way an anime viewer shows it.

use crate::mesh::Far;
use crate::finish::Light;
use crate::mesh::{ramp, v};
use crate::model::{Model, Toon};
use crate::paint::{mix3, tint, Rgb};
use crate::photo::Photo;
use sculta_core::math::Vec3;

/// Samples per pixel along each side.
const FINE: usize = 3;

/// Where the camera looks from and at: degrees around (0 front, 90 the character's left), degrees
/// up, the point in the middle and the height of the picture in metres.
#[derive(Debug, Clone, Copy)]
pub struct Shot {
    pub around: f64,
    pub up: f64,
    pub at: Vec3,
    pub tall: f64,
}

/// The camera of a shot over a canvas of so many samples.
#[derive(Debug, Clone, Copy)]
pub(crate) struct View {
    pub right: Vec3,
    pub up: Vec3,
    /// Towards the viewer.
    pub back: Vec3,
    pub at: Vec3,
    /// Samples to the metre, and how far off the camera stands.
    pub k: f64,
    eye: f64,
    mid: [f64; 2],
}

impl View {
    pub fn new(photo: &Photo, s: &Shot, w: usize, h: usize) -> Self {
        let (sa, ca) = s.around.to_radians().sin_cos();
        let (se, ce) = s.up.to_radians().sin_cos();
        let back = v(sa * ce, se, ca * ce);
        let right = v(ca, 0.0, -sa);
        // How far off the camera stands for this angle of view.
        let eye = if photo.lens > 0.0 { 0.5 * s.tall / (0.5 * photo.lens.to_radians()).tan() } else { f64::INFINITY };
        Self { right, up: back.cross(right), back, at: s.at, k: h as f64 / s.tall, eye, mid: [w as f64 / 2.0, h as f64 / 2.0] }
    }

    /// How much larger things are at a depth than in the middle.
    pub fn nearer(&self, near: f64) -> f64 {
        if self.eye.is_finite() { self.eye / (self.eye - near).max(0.05 * self.eye) } else { 1.0 }
    }

    /// Where a place lies on the canvas, y down, and how near it is.
    pub fn place(&self, p: Vec3) -> [f64; 3] {
        let d = p - self.at;
        let near = d.dot(self.back);
        let k = if self.eye.is_finite() { self.k * self.eye / (self.eye - near).max(0.05 * self.eye) } else { self.k };
        [self.mid[0] + d.dot(self.right) * k, self.mid[1] - d.dot(self.up) * k, near]
    }

    /// The place that is seen there, so near.
    pub fn world(&self, x: f64, y: f64, near: f64) -> Vec3 {
        let k = self.k * self.nearer(near);
        self.at + self.right * ((x - self.mid[0]) / k) + self.up * ((self.mid[1] - y) / k) + self.back * near
    }

    /// The way from a place to the viewer.
    pub fn eye_at(&self, p: Vec3) -> Vec3 {
        if self.eye.is_finite() { (self.at + self.back * self.eye - p).normalized() } else { self.back }
    }
}

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
    z: Vec<f32>,
}

/// A vertex on the canvas: position, depth, and what is blended across the triangle.
#[derive(Clone, Copy)]
struct Dot {
    x: f64,
    y: f64,
    z: f64,
    n: Vec3,
    uv: [f64; 2],
}

impl Canvas {
    fn triangle(&mut self, t: [Dot; 3], mut color: impl FnMut(Vec3, [f64; 2]) -> (Rgb, f64)) {
        let area = (t[1].x - t[0].x) * (t[2].y - t[0].y) - (t[2].x - t[0].x) * (t[1].y - t[0].y);
        if area.abs() < 1e-12 {
            return;
        }
        let span = |f: fn(&Dot) -> f64, top: usize| {
            let (lo, hi) = t.iter().map(f).fold((f64::MAX, f64::MIN), |a, b| (a.0.min(b), a.1.max(b)));
            (lo.floor().max(0.0) as usize, (hi.ceil().max(0.0) as usize).min(top))
        };
        let ((x0, x1), (y0, y1)) = (span(|d| d.x, self.w), span(|d| d.y, self.h));
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let e = |a: &Dot, b: &Dot| ((b.x - a.x) * (py - a.y) - (px - a.x) * (b.y - a.y)) / area;
                let w = [e(&t[1], &t[2]), e(&t[2], &t[0]), e(&t[0], &t[1])];
                if w.iter().any(|w| *w < 0.0) {
                    continue;
                }
                let mix = |f: &dyn Fn(&Dot) -> f64| (0..3).map(|i| w[i] * f(&t[i])).sum::<f64>();
                let z = mix(&|d| d.z) as f32;
                let i = y * self.w + x;
                if z <= self.z[i] {
                    continue;
                }
                let n = t[0].n * w[0] + t[1].n * w[1] + t[2].n * w[2];
                let (c, solid) = color(n, [mix(&|d| d.uv[0]), mix(&|d| d.uv[1])]);
                let c = c.map(|c| c as f32);
                if solid >= 1.0 {
                    (self.z[i], self.px[i]) = (z, c);
                } else if solid > 0.02 {
                    // What lets light through hides nothing that is drawn after it.
                    let k = solid as f32;
                    (0..3).for_each(|j| self.px[i][j] += (c[j] - self.px[i][j]) * k);
                    if solid > 0.5 {
                        self.z[i] = z;
                    }
                }
            }
        }
    }
}

/// Colour of a point and how solid it is; `eye` is the way to the viewer.
fn shade(t: &Toon, by: Option<&Light>, n: Vec3, uv: [f64; 2], light: Vec3, eye: Vec3, photo: Option<&Photo>) -> (Rgb, f64) {
    let c = t.image.sample(uv[0], uv[1]);
    let n = n.normalized();
    let to = n.dot(light);
    let solid = t.image.solid(uv[0], uv[1]);
    let (on, by) = match by {
        None => (ramp(-0.04, 0.05, to - 0.05), None),
        Some(b) => { let (mid, half) = (-b.shift, b.soft.max(0.045)); (ramp(mid - half, mid + half, to), Some(b)) }
    };
    let mut c = mix3(tint(c, t.shade), c, on);
    if let Some(p) = photo {
        // What has no shade of its own still tells light from dark a little.
        c = p.cast(c, if t.shade == [1.0; 3] { 0.75 + 0.25 * on } else { on });
    }
    (by.map_or(c, |b| crate::finish::lit(b, c, n.dot(eye))), solid)
}

/// Top-row-first RGB pixels of one shot.
pub fn draw(m: &Model, s: &Shot, w: usize, h: usize) -> Vec<Rgb> {
    draw_in(m, &Photo::default(), s, w, h).into_iter().map(|p| p.0).collect()
}

/// The same in a studio: colours with how solid each pixel is.
pub fn draw_in(m: &Model, photo: &Photo, s: &Shot, w: usize, h: usize) -> Vec<(Rgb, f64)> {
    if photo.flat { drawn_flat(m, photo, s, w, h) } else { crate::light::draw(m, photo, s, w, h) }
}

/// In two flat tones, as a plain anime viewer shows it.
fn drawn_flat(m: &Model, photo: &Photo, s: &Shot, w: usize, h: usize) -> Vec<(Rgb, f64)> {
    let (fw, fh) = (w * FINE, h * FINE);
    let mut c = Canvas { w: fw, h: fh, px: Vec::with_capacity(fw * fh), z: vec![f32::MIN; fw * fh] };
    for y in 0..fh {
        let p = photo.wall(y as f64 / fh as f64).map(|c| c as f32);
        c.px.extend(std::iter::repeat_n(p, fw));
    }
    let view = View::new(photo, s, fw, fh);
    let View { right, up, back, k, .. } = view;
    // The key light comes over the viewer's right shoulder in every shot.
    let light = photo.light.map_or((right * 0.42 + up * 0.52 + back).normalized(), |[side, high]| {
        let ((ss, cs), (sh, ch)) = (side.to_radians().sin_cos(), high.to_radians().sin_cos());
        right * (ss * ch) + up * sh + back * (cs * ch)
    });
    let studio = (!photo.usual_light()).then_some(photo);
    // What lets light through is drawn over the rest.
    let clear = |p: &&crate::model::Part| m.toons[p.toon].image.holes() == Some(true);
    for part in m.parts.iter().filter(|p| !clear(p)).chain(m.parts.iter().filter(clear)) {
        let (g, t) = (&part.mesh, &m.toons[part.toon]);
        let (by, holes) = (m.lights.get(part.toon), t.image.holes().is_some());
        let dots: Vec<Dot> = (0..g.pos.len())
            .map(|i| {
                let [x, y, z] = view.place(g.pos[i]);
                Dot { x, y, z, n: g.nrm[i], uv: g.uv[i].map(f64::from) }
            })
            .collect();
        let hull: Vec<Dot> = if t.line > 0.0 {
            // Never thinner than a visible pen, never fat in close-ups.
            let wide = t.line.max(0.42 * FINE as f64 / k);
            (0..g.pos.len())
                .map(|i| {
                    let on = t.line_mask.as_ref().map_or(1.0, |m| m.sample(dots[i].uv[0], dots[i].uv[1])[1]);
                    let [x, y, z] = view.place(g.pos[i] + g.nrm[i] * (wide * on));
                    Dot { x, y, z: if on > 0.5 { z } else { f64::from(f32::MIN) }, ..dots[i] }
                })
                .collect()
        } else {
            Vec::new()
        };
        for tri in g.triangles() {
            let d = tri.map(|i| dots[i as usize]);
            // The canvas has y down, so faces towards the viewer turn the other way.
            let front = (d[1].x - d[0].x) * (d[2].y - d[0].y) - (d[2].x - d[0].x) * (d[1].y - d[0].y) < 0.0;
            if front || t.double_sided {
                let turn = if front { 1.0 } else { -1.0 };
                c.triangle(d, |n, uv| shade(t, by, n * turn, uv, light, back, studio));
            }
            if !hull.is_empty() {
                let o = tri.map(|i| hull[i as usize]);
                if (o[1].x - o[0].x) * (o[2].y - o[0].y) - (o[2].x - o[0].x) * (o[1].y - o[0].y) > 0.0 {
                    c.triangle(o, |_, uv| (t.ink, if holes { f64::from(u8::from(t.image.solid(uv[0], uv[1]) > 0.5)) } else { 1.0 }));
                }
            }
        }
    }
    let per = (FINE * FINE) as f32;
    let clear = photo.behind.is_none();
    let mut out: Vec<(Rgb, f64)> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w * FINE, i / w * FINE);
            let (mut sum, mut on) = ([0.0f32; 3], 0.0);
            for j in 0..FINE {
                for k in 0..FINE {
                    let n = (y + j) * fw + x + k;
                    if clear && c.z[n] == f32::MIN {
                        continue;
                    }
                    let p = c.px[n];
                    (0..3).for_each(|q| sum[q] += p[q]);
                    on += 1.0;
                }
            }
            (sum.map(|s| f64::from(s / f32::max(on, 1.0))), f64::from(on / per))
        })
        .collect();
    if photo.bloom > 0.0 {
        let mut px: Vec<Rgb> = out.iter().map(|p| p.0).collect();
        photo.glow(&mut px, w, h);
        out.iter_mut().zip(px).for_each(|(o, c)| o.0 = c);
    }
    out
}

fn shot(m: &Model, name: &str, aspect: f64) -> Option<Shot> {
    let [lo, hi] = m.bounds();
    let head = m.bones.iter().find(|b| b.name == "head").map_or(hi, |b| b.at);
    // The head bone sits a tenth of a head above the chin.
    let size = m.parts.iter().find(|p| p.name == "face").map_or(0.25, |p| {
        let (a, b) = p.mesh.pos.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.y), r.1.max(p.y)));
        b - a
    });
    let mid = v(0.5 * (lo.x + hi.x), 0.5 * (lo.y + hi.y), 0.5 * (lo.z + hi.z));
    let all = |around: f64| {
        let (s, c) = around.to_radians().sin_cos();
        let wide = (hi.x - lo.x) * c.abs() + (hi.z - lo.z) * s.abs();
        Shot { around, up: 0.0, at: mid, tall: ((hi.y - lo.y) * 1.06).max(wide * 1.06 / aspect) }
    };
    let near = |around: f64, y: f64, tall: f64| Shot { around, up: 0.0, at: v(head.x, head.y + y * size, head.z), tall: tall * size };
    Some(match name {
        "front" => all(0.0),
        "three_quarter" => all(35.0),
        "left_side" => all(90.0),
        "right_side" => all(-90.0),
        "back" => all(180.0),
        "top" => Shot { up: 90.0, tall: (hi.x - lo.x).max(hi.z - lo.z) * 1.1, ..all(0.0) },
        "face" => near(0.0, 0.47, 1.85),
        "face_side" => near(42.0, 0.47, 1.85),
        _ => return None,
    })
}

/// A PNG of one view, or a sheet with the whole figure from three sides and two close-ups.
///
/// `view` takes the names Sculta's previews use. A close-up is `front@x,y,z,size` with the point
/// in scene coordinates (Z up, facing `-Y`).
///
/// `single` adds close-ups of the face to the sheet.
pub fn png(m: &Model, view: &str, size: usize, single: bool) -> Option<Vec<u8>> {
    png_in(m, &Photo::default(), view, size, single)
}

/// The face as a square picture.
pub fn portrait(m: &Model, photo: &Photo, size: usize) -> crate::paint::Image {
    let s = shot(m, "face", 1.0).unwrap_or(Shot { around: 0.0, up: 0.0, at: Vec3::ZERO, tall: 1.0 });
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    crate::paint::Image::from_rgba(size, size, draw_in(m, photo, &s, size, size).iter().map(|(c, a)| [byte(c[0]), byte(c[1]), byte(c[2]), byte(*a)]).collect())
}

/// The same picture taken in a studio.
pub fn png_in(m: &Model, photo: &Photo, view: &str, size: usize, single: bool) -> Option<Vec<u8>> {
    let to_png = |w: usize, h: usize, px: Vec<(Rgb, f64)>| {
        let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        if photo.behind.is_some() {
            return crate::paint::Image::from_pixels(w, h, &px.iter().map(|p| p.0).collect::<Vec<_>>()).png().to_vec();
        }
        crate::paint::Image::from_rgba(w, h, px.iter().map(|(c, a)| [byte(c[0]), byte(c[1]), byte(c[2]), byte(*a)]).collect()).png().to_vec()
    };
    let (view, spot) = sculta_core::render::parse_view(view).ok()?;
    let view = match view.as_str() {
        "quad" | "all" => "sheet",
        "front" | "f" => "front",
        "back" | "b" => "back",
        // The viewer's right is the character's left.
        "right" | "r" => "left_side",
        "left" | "l" => "right_side",
        "top" | "t" => "top",
        _ => "three_quarter",
    };
    if let Some([x, y, z, tall]) = spot {
        let base = shot(m, if view == "sheet" { "front" } else { view }, 1.0)?;
        return Some(to_png(size, size, draw_in(m, photo, &Shot { at: v(x, z, -y), tall, ..base }, size, size)));
    }
    if view != "sheet" {
        let [lo, hi] = m.bounds();
        // A picture as wide as the scene asks for, within reason.
        let shape = ((hi.x - lo.x).max(hi.z - lo.z) / (hi.y - lo.y).max(1e-6)).clamp(0.62, 1.8);
        let w = if view == "top" { size } else { (size as f64 * shape) as usize };
        let s = shot(m, view, w as f64 / size as f64)?;
        return Some(to_png(w, size, draw_in(m, photo, &s, w, size)));
    }
    let (h, tall) = (size, size / 2);
    let [lo, hi] = m.bounds();
    let shape = 1.06 * (hi.x - lo.x).far(hi.z - lo.z) / (hi.y - lo.y).max(1e-6);
    let body = (size as f64 * shape.clamp(0.4375, if single { 0.75 } else { 1.0 })) as usize;
    let mut cells: Vec<(usize, usize, usize, usize, &str)> = vec![
        (0, 0, body, h, "front"),
        (body, 0, body, h, "three_quarter"),
        (2 * body, 0, body, h, "back"),
        (3 * body, 0, tall, tall, "face"),
        (3 * body, tall, tall, h - tall, "face_side"),
    ];
    if !single {
        cells.truncate(3);
    }
    let w = 3 * body + if single { tall } else { 0 };
    let mut shots: Vec<Shot> = cells.iter().map(|c| shot(m, c.4, c.2 as f64 / c.3 as f64)).collect::<Option<_>>()?;
    // The whole figures share one scale.
    let most = shots[..3].iter().map(|s| s.tall).fold(0.0, f64::max);
    shots[..3].iter_mut().for_each(|s| s.tall = most);
    let mut px = vec![([0.0; 3], 0.0); w * h];
    let drawn: Vec<Vec<(Rgb, f64)>> = cells.iter().zip(&shots).map(|(c, s)| draw_in(m, photo, s, c.2, c.3)).collect();
    for ((x, y, cw, _, _), d) in cells.iter().zip(drawn) {
        for (j, row) in d.chunks(*cw).enumerate() {
            let at = (y + j) * w + x;
            px[at..at + cw].copy_from_slice(row);
        }
    }
    Some(to_png(w, h, px))
}
