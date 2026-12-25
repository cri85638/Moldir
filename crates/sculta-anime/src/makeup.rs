//! What is painted on a face: skin, marks, eyes and mouth.

use crate::head::{Face, Head, Mark, Pupil, EYE};
use crate::mesh::ramp;
use crate::paint::{edge, flower, hash, heart, hex, mix3, oval, slab, star, stroke, times, tint, Image, Rgb};

/// The skin seen from the front: `x` is `u - 0.5`, `y` is `v`, both in head heights.
pub fn paint_skin(f: &Face) -> Image {
    let warm = tint(f.skin, [0.985, 0.835, 0.800]);
    let blush = mix3(tint(f.skin, [1.0, 0.70, 0.67]), [1.0, 0.45, 0.45], 0.10);
    let head = Head { face: f };
    let [ex, ey] = head.eye_middle();
    let (hw, hh) = (EYE[0] * f.eye_width, EYE[1] * f.eye_height);
    let nose = 0.236 + 0.01 * f.nose_y;
    let mouth = 0.138 + 0.01 * f.mouth_y;
    let cheek = ey - hh - 0.040;
    Image::paint(1024, 1024, |u, y| {
        let x = u - 0.5;
        let side = x.abs();
        let mut c = f.skin;
        // Warm rims around the eyes, stronger towards the outer corner.
        let socket = oval([side, y], [ex + 0.012, ey + 0.10 * hh], [hw * 1.02, hh * 1.05], f.eye_tilt);
        c = mix3(c, warm, 0.50 * edge(socket, 0.055));
        if let Some(s) = f.shadow {
            let lid = oval([side, y], [ex + 0.10 * hw, ey + 0.34 * hh], [hw * 1.06, hh * 1.02], f.eye_tilt + 6.0);
            c = mix3(c, s, 0.75 * edge(lid, 0.040) * ramp(ey - 0.7 * hh, ey + 0.3 * hh, y));
            let low = oval([side, y], [ex + 0.35 * hw, ey - 0.25 * hh], [hw * 0.80, hh * 0.95], f.eye_tilt);
            c = mix3(c, s, 0.40 * edge(low, 0.030));
        }
        let glow = oval([side, y], [ex + 0.030, cheek], [0.066, 0.034], 8.0);
        c = mix3(c, blush, 0.72 * f.blush * edge(glow, 0.105));
        // The nose is a touch of shade under its tip and a light on it.
        c = mix3(c, warm, 0.60 * edge(oval([x, y], [0.0, nose - 0.012], [0.015, 0.0060], 0.0), 0.012));
        c = mix3(c, times(warm, 0.78), 0.55 * f.nose * edge(oval([x, y], [0.0, nose - 0.014], [0.0052, 0.0019], 0.0), 0.0035));
        c = mix3(c, [1.0; 3], 0.62 * edge(oval([x, y], [0.002, nose + 0.010], [0.0038, 0.0062], -12.0), 0.005));
        // Lips: a hint of shade, or paint.
        c = mix3(c, warm, 0.34 * edge(oval([x, y], [0.0, mouth - 0.027], [0.024, 0.0040], 0.0), 0.009));
        if let Some(p) = f.lips {
            let k = f.mouth * 0.036;
            let above = oval([side, y], [0.36 * k, mouth + 0.0018], [0.64 * k, 0.0060], 14.0);
            let below = oval([x, y], [0.0, mouth - 0.0052], [0.78 * k, 0.0088], 0.0);
            c = mix3(c, p, 0.80 * edge(above.min(below), 0.004));
            c = mix3(c, mix3(p, [1.0; 3], 0.6), 0.50 * edge(oval([x, y], [0.10 * k, mouth - 0.0078], [0.28 * k, 0.0017], 0.0), 0.003));
        }
        for (m, color) in &f.marks {
            let (k, mc) = mark(*m, [x, y], [ex, ey], [hw, hh], mouth, *color);
            c = mix3(c, mc, k);
        }
        if u > 0.97 && y < 0.03 {
            // The hollow of the ears.
            c = tint(f.skin, [0.96, 0.76, 0.72]);
        }
        // Under the hair.
        mix3(c, tint(f.skin, [0.95, 0.76, 0.74]), 0.80 * ramp(0.60, 0.78, y))
    })
}

/// How strongly a mark covers the skin at `p`, and with which colour.
fn mark(m: Mark, p: [f64; 2], eye: [f64; 2], half: [f64; 2], mouth: f64, c: Rgb) -> (f64, Rgb) {
    let [x, y] = p;
    let ([ex, ey], [hw, hh]) = (eye, half);
    let under = ey - hh - 0.030;
    let line = |pts: &[[f64; 3]]| edge(stroke(p, pts), 0.0022);
    match m {
        Mark::MoleEye => (edge((x - ex - 0.35 * hw).hypot(y - under + 0.004) - 0.0042, 0.0025), c),
        Mark::MoleMouth => (edge((x - 0.058).hypot(y - mouth + 0.022) - 0.0042, 0.0025), c),
        Mark::Freckles => {
            let k = (0..22).map(|i| {
                let (a, b) = (hash(i * 3 + 11), hash(i * 3 + 12));
                let q = [(2.0 * a - 1.0) * 0.185, 0.272 + 0.026 * (2.0 * b - 1.0) - 0.02 * (2.0 * a - 1.0).powi(2)];
                edge((x - q[0]).hypot(y - q[1]) - 0.0024 - 0.0014 * hash(i + 77), 0.0024)
            });
            (0.55 * k.fold(0.0, f64::max), c)
        }
        Mark::Scar => {
            let a = line(&[[0.115, 0.215, 0.0006], [0.165, 0.245, 0.0030], [0.215, 0.268, 0.0006]]);
            let b = (0..3).map(|i| { let t = 0.135 + 0.028 * f64::from(i); line(&[[t - 0.004, 0.247 + 0.014 * f64::from(i), 0.0010], [t + 0.010, 0.218 + 0.014 * f64::from(i), 0.0010]]) }).fold(0.0, f64::max);
            (0.85 * a.max(b), c)
        }
        Mark::ScarEye => (0.85 * line(&[[ex + 0.020, ey + hh + 0.125, 0.0008], [ex + 0.004, ey + 0.4 * hh, 0.0040], [ex - 0.012, ey - hh - 0.075, 0.0008]]), c),
        Mark::Bandage => {
            let (s, k) = 18f64.to_radians().sin_cos();
            let q = [x - 0.170, y - 0.232];
            let q = [q[0] * k + q[1] * s, q[1] * k - q[0] * s];
            let pad = slab(q, [0.0, 0.0], [0.036, 0.0125], 0.010);
            let c = mix3(c, times(c, 0.88), edge(slab(q, [0.0, 0.0], [0.012, 0.0125], 0.001).abs() - 0.0008, 0.0014));
            (edge(pad, 0.002), if edge(pad.abs() - 0.0009, 0.0016) > 0.5 { times(c, 0.72) } else { c })
        }
        Mark::Star => (edge(star([x - ex - 0.30 * hw, y - under + 0.004], 0.021, 5, 0.42, 0.2), 0.002), c),
        Mark::Heart => (edge(heart([x - ex - 0.30 * hw, y - under + 0.006], 0.021), 0.002), c),
        Mark::Teardrop => {
            let q = [x - ex, y - under + 0.012];
            let k = if q[1] > 0.0 { (1.0 - q[1] / 0.030).max(0.0) } else { 1.0 };
            (edge((q[0] / k.max(0.05)).hypot(q[1] / if q[1] > 0.0 { 3.0 } else { 1.0 }) - 0.0095, 0.002), c)
        }
        Mark::Whiskers => {
            let k = [0.030, 0.0, -0.030].map(|d| edge(stroke([x.abs(), y], &[[0.175, 0.222 + 0.55 * d, 0.0008], [0.225, 0.224 + 0.95 * d, 0.0034], [0.272, 0.232 + 1.35 * d, 0.0008]]), 0.0022));
            (0.9 * k.into_iter().fold(0.0, f64::max), c)
        }
        Mark::Stripes => {
            let q = [x.abs(), y];
            let k = [0.0, 0.024].map(|d| edge(stroke(q, &[[0.150 + 0.2 * d, under - 0.004 - d, 0.0058], [0.235 + 0.2 * d, under + 0.014 - d, 0.0012]]), 0.0022));
            (k[0].max(k[1]), c)
        }
        Mark::Diamond => {
            let q = [x, y - 0.585];
            (edge((q[0].abs() * 1.7 + q[1].abs()) - 0.030, 0.003), mix3(c, [1.0; 3], 0.5 * edge((q[0].abs() * 1.7 + q[1].abs()) - 0.012, 0.004)))
        }
        Mark::Flower => (edge(flower([x - ex - 0.55 * hw, y - under - 0.004], 0.024, 5), 0.002), mix3(c, hex(0xfff0b0), edge((x - ex - 0.55 * hw).hypot(y - under - 0.004) - 0.0055, 0.002))),
        Mark::Circuit => {
            let k = line(&[[ex + 0.2 * hw, under + 0.006, 0.0018], [ex + 0.2 * hw, 0.225, 0.0018], [ex + 0.75 * hw, 0.185, 0.0018], [ex + 0.75 * hw, 0.150, 0.0018]])
                .max(line(&[[ex + 0.75 * hw, under + 0.014, 0.0018], [ex + 0.75 * hw, 0.240, 0.0018], [ex + 1.15 * hw, 0.212, 0.0018]]))
                .max(edge((x - ex - 0.75 * hw).hypot(y - 0.146) - 0.0050, 0.002));
            (k, c)
        }
    }
}

/// Where the skin gets an ink line: not around the eyes nor inside the ears.
pub fn line_mask(f: &Face) -> Image {
    let [ex, ey] = Head { face: f }.eye_middle();
    let (hw, hh) = (EYE[0] * f.eye_width + 0.045, EYE[1] * f.eye_height + 0.045);
    Image::paint(128, 128, |u, y| {
        let eye = oval([(u - 0.5).abs(), y], [ex, ey], [hw, hh], 0.0) < 0.0;
        if eye || (u > 0.95 && y < 0.10) { [0.0; 3] } else { [1.0; 3] }
    })
}

/// The white of the eye lies in the shade of the lid.
pub fn paint_white(f: &Face) -> Image {
    let shade = mix3(tint(f.white, [0.79, 0.79, 0.90]), f.skin, 0.12);
    Image::paint(64, 64, |u, y| {
        let c = mix3(f.white, shade, 0.95 * ramp(0.56, 0.68, y + 0.06 * (2.0 * u - 1.0).powi(2)));
        mix3(c, mix3(shade, f.skin, 0.5), 0.5 * ramp(0.40, 0.52, (u - 0.5).abs()))
    })
}

/// A drawn iris: night above, light gathering below, a firm rim and a pupil. The large lights are
/// pieces of their own.
pub fn paint_iris(f: &Face, right: bool) -> Image {
    let c = if right { f.iris_right.unwrap_or(f.iris) } else { f.iris };
    let light = mix3(c.map(|k| (k * 1.28 + 0.10).min(1.0)), [1.0, 0.97, 0.88], 0.30);
    let low = if right && f.iris_right.is_some() { light } else { f.iris_low.unwrap_or(light) };
    let deep = mix3(times(c, 0.34), [0.12, 0.07, 0.24], 0.35);
    let night = mix3(times(c, 0.16), [0.07, 0.04, 0.13], 0.5);
    let bright = mix3(low, [1.0; 3], 0.48);
    let k = f.pupil;
    Image::paint(512, 512, |u, w| {
        let (x, y) = (2.0 * u - 1.0, 2.0 * w - 1.0);
        let r = x.hypot(y);
        let a = y.atan2(x);
        // From light below to dark above.
        let mut p = mix3(low, c, ramp(-0.80, -0.02, y));
        p = mix3(p, deep, 0.90 * ramp(-0.05, 0.62, y));
        // Rays run in from the lower rim to the pupil.
        let teeth = ((a * 17.0 + 0.8 * (a * 5.0).sin()) / 1.0).sin().abs();
        let ray = edge(teeth - 0.55 * ramp(0.88, 0.42, r), 0.35) * ramp(0.40, 0.52, r) * (1.0 - ramp(-0.35, 0.18, y));
        p = mix3(p, bright, 0.34 * ray);
        // A crescent of light at the bottom and a few sparks in it.
        let crescent = edge(r - 0.80, 0.05) * edge(0.80 - x.hypot(y - 0.30), 0.07) * (1.0 - ramp(-0.30, -0.05, y));
        p = mix3(p, bright, 0.72 * crescent);
        for (sx, sy, sr) in [(-0.46, -0.30, 0.070), (-0.28, -0.52, 0.045), (0.52, -0.12, 0.045)] {
            p = mix3(p, bright, 0.55 * edge((x - sx).hypot(y - sy) - sr, 0.035));
        }
        // Around the pupil a paler ring.
        let ring = (x / 0.80).hypot(y - 0.03) - 0.47 * k;
        p = mix3(p, light, 0.40 * edge(ring.abs() - 0.035, 0.05) * (1.0 - ramp(-0.10, 0.30, y)));
        // The pupil.
        let q = [x, y - 0.03];
        let dark = |d: f64, soft: f64| edge(d, soft);
        p = match f.pupil_cut {
            Pupil::Oval => mix3(p, night, dark(oval(q, [0.0, 0.0], [0.250 * k, 0.330 * k], 0.0), 0.045)),
            Pupil::Round => mix3(p, night, dark(q[0].hypot(q[1]) - 0.290 * k, 0.045)),
            Pupil::Slit => mix3(p, night, dark(q[0].abs() - 0.115 * k * (1.0 - (q[1] / 0.62).powi(2)).max(0.0), 0.040) * f64::from(u8::from(q[1].abs() < 0.62))),
            Pupil::Diamond => mix3(p, night, dark((q[0].abs() * 1.5 + q[1].abs()) * 0.7 - 0.26 * k, 0.040)),
            Pupil::Ring => {
                let p = mix3(p, night, dark(q[0].hypot(q[1]) - 0.210 * k, 0.040));
                mix3(p, bright, 0.90 * edge((q[0].hypot(q[1]) - 0.40 * k).abs() - 0.032, 0.035))
            }
            Pupil::None => p,
            cut => {
                // Bright signs on a dark ground.
                let p = mix3(p, deep, 0.85 * edge(q[0].hypot(q[1]) - 0.44 * k, 0.16));
                let d = match cut {
                    Pupil::Star => star(q, 0.47 * k, 5, 0.42, 0.0),
                    Pupil::Heart => heart([q[0], q[1] + 0.05], 0.44 * k),
                    Pupil::Flower => flower(q, 0.44 * k, 5),
                    _ => (q[0].abs() - 0.085 * k).max(q[1].abs() - 0.42 * k).min((q[1].abs() - 0.085 * k).max(q[0].abs() - 0.34 * k)),
                };
                mix3(p, mix3(bright, [1.0; 3], 0.45), edge(d, 0.045))
            }
        };
        // The lid's shadow has an edge of its own.
        let lid = y - 0.36 + 0.22 * x * x;
        p = mix3(p, night, 0.52 * edge(-lid, 0.10));
        // A cool reflection close under the lashes.
        p = mix3(p, mix3(c, [0.62, 0.66, 0.92], 0.65), 0.22 * edge(oval([x, y], [0.10, 0.66], [0.52, 0.12], 0.0), 0.12));
        // The rim, heavier above.
        p = mix3(p, deep, 0.92 * ramp(0.80 - 0.07 * ramp(0.0, 0.8, y), 0.90, r));
        mix3(p, night, 0.95 * ramp(0.90, 0.965, r))
    })
}

/// Lashes are darkest along the lid and at both ends; the light warms the middle of the stroke.
pub fn paint_lash(f: &Face) -> Image {
    let warm = mix3(f.lash, tint(f.skin, [0.62, 0.30, 0.30]), 0.42);
    Image::paint(64, 32, |u, w| mix3(f.lash, warm, 0.85 * ramp(0.45, 1.0, w) * ramp(0.05, 0.30, u) * ramp(0.78, 0.50, u)))
}

pub fn paint_tear() -> Image {
    Image::paint(32, 32, |u, w| {
        let c = mix3([0.62, 0.84, 0.98], [0.86, 0.95, 1.0], ramp(0.2, 0.8, w));
        mix3(c, [1.0; 3], edge((u - 0.38).hypot(w - 0.42) - 0.13, 0.08))
    })
}

/// The open mouth: dark, with teeth above and the tongue below. The strip at the right holds the
/// colours of the lip line and of a fang.
pub fn paint_mouth(f: &Face) -> Image {
    let ink = f.lips.map_or_else(|| tint(f.skin, [0.70, 0.40, 0.40]), |l| times(l, 0.55));
    Image::paint(128, 96, |u, w| {
        if u > 0.91 {
            return if w > 0.45 { [0.99, 0.985, 0.97] } else { ink };
        }
        let x = 2.0 * u / 0.90 - 1.0;
        let mut p = mix3([0.45, 0.13, 0.17], [0.62, 0.20, 0.23], 1.0 - w);
        p = mix3(p, [0.95, 0.52, 0.53], edge(oval([x, w], [0.0, 0.04], [0.66, 0.40], 0.0), 0.05));
        p = mix3(p, [0.99, 0.66, 0.65], 0.6 * edge(oval([x, w], [-0.12, 0.22], [0.26, 0.09], 0.0), 0.10));
        mix3(p, [0.99, 0.985, 0.97], edge((0.80 + 0.16 * x * x) - w, 0.05))
    })
}
