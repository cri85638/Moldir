//! Printed and woven cloth: the colour of a pattern at a place on it, in metres.

use crate::mesh::Far;
use crate::mesh::mix;
use crate::paint::{edge, hash, mix3, times, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weave {
    Plain,
    Stripes,
    Dots,
    Flowers,
    Gingham,
    Plaid,
    Argyle,
    Stars,
    Hearts,
}

pub const WEAVES: [(&str, Weave); 9] = [
    ("plain", Weave::Plain),
    ("stripes", Weave::Stripes),
    ("dots", Weave::Dots),
    ("flowers", Weave::Flowers),
    ("gingham", Weave::Gingham),
    ("plaid", Weave::Plaid),
    ("argyle", Weave::Argyle),
    ("stars", Weave::Stars),
    ("hearts", Weave::Hearts),
];

/// Things strewn over the cloth, one to a cell with a jog in every second row: the smallest value of
/// `shape(place from its middle, which one)`.
fn strewn(p: [f64; 2], cell: f64, shape: impl Fn([f64; 2], i64) -> f64) -> f64 {
    let j0 = (p[1] / cell).floor();
    let mut best = f64::MAX;
    for dj in -1..=1 {
        let j = j0 + f64::from(dj);
        let jog = 0.5 * j.rem_euclid(2.0);
        let i0 = (p[0] / cell - jog).floor();
        for di in -1..=1 {
            let i = i0 + f64::from(di);
            let id = (i as i64).wrapping_mul(7919).wrapping_add((j as i64).wrapping_mul(104_729));
            best = best.min(shape([p[0] - (i + jog + 0.5) * cell, p[1] - (j + 0.5) * cell], id));
        }
    }
    best
}

/// `base` with a pattern of the colour `ink` over it, at the place `p` in metres.
pub fn woven(w: Weave, p: [f64; 2], base: Rgb, ink: Rgb) -> Rgb {
    let soft = 0.0011;
    let line = |x: f64, step: f64| ((x / step).rem_euclid(1.0) - 0.5).abs() * step;
    match w {
        Weave::Plain => base,
        Weave::Stripes => mix3(base, ink, edge(line(p[1], 0.030) - 0.0068, soft)),
        Weave::Dots => mix3(base, ink, edge(strewn(p, 0.021, |q, _| q[0].far(q[1]) - 0.0043), soft)),
        Weave::Gingham => {
            let on = |x: f64| edge(line(x, 0.022) - 0.0055, soft);
            mix3(base, ink, 0.42 * (on(p[0]) + on(p[1])))
        }
        Weave::Plaid => {
            let wide = |x: f64| edge(line(x, 0.056) - 0.0115, soft);
            let thin = |x: f64| edge(line(x + 0.028, 0.056) - 0.0011, soft);
            let c = mix3(base, times(base, 0.58), 0.45 * (wide(p[0]) + wide(p[1])));
            mix3(c, ink, 0.90 * thin(p[0]).max(thin(p[1])))
        }
        Weave::Argyle => {
            // Upright diamonds in two tones with a thin line crossing them.
            let (a, b) = (p[0] / 0.044 + p[1] / 0.064, p[0] / 0.044 - p[1] / 0.064);
            let on = |x: f64| edge(((x.rem_euclid(2.0)) - 1.0).abs() * 0.03 - 0.015, soft);
            let both = on(a) * on(b) + (1.0 - on(a)) * (1.0 - on(b));
            let thin = |x: f64| edge((x.rem_euclid(1.0) - 0.5).abs() * 0.030 - 0.0005, soft);
            mix3(mix3(base, ink, 0.62 * both), mix3(ink, [1.0; 3], 0.5), 0.8 * thin(a).max(thin(b)))
        }
        Weave::Stars => mix3(base, ink, edge(strewn(p, 0.034, |q, id| {
            let turn = 0.6 * (hash(id) - 0.5);
            let (r, t) = (q[0].far(q[1]), q[0].atan2(q[1]) + turn);
            let k = (t.rem_euclid(std::f64::consts::TAU / 5.0) / (std::f64::consts::TAU / 5.0) - 0.5).abs() * 2.0;
            r - mix(0.0036, 0.0088, k.raised(1.5))
        }), soft)),
        Weave::Hearts => mix3(base, ink, edge(strewn(p, 0.030, |q, _| {
            let (x, y) = (q[0].abs() / 0.0072, (q[1] + 0.0008) / 0.0072);
            let up = y - 0.62 * x.min(1.2).raised(0.72);
            (x.far(up * 1.10) - 1.0) * 0.0062
        }), soft)),
        Weave::Flowers => {
            let cell = 0.052;
            let (i, j) = ((p[0] / cell).floor(), (p[1] / cell).floor());
            let mut out = base;
            for (di, dj) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (f64::from(a), f64::from(b)))) {
                let id = ((i + di) as i64).wrapping_mul(7919).wrapping_add(((j + dj) as i64).wrapping_mul(104_729));
                if hash(id) < 0.34 {
                    continue;
                }
                let at = [(i + di + 0.2 + 0.6 * hash(id + 1)) * cell, (j + dj + 0.2 + 0.6 * hash(id + 2)) * cell];
                let r = mix(0.0085, 0.0165, hash(id + 3));
                let q = [p[0] - at[0], p[1] - at[1]];
                let (far, turn) = (q[0].far(q[1]), q[1].atan2(q[0]) + 6.3 * hash(id + 4));
                let petal = (2.5 * turn).cos().abs();
                out = mix3(out, ink, edge(far - r * (0.52 + 0.48 * petal.raised(0.65)), soft));
                // A line down each petal and a yellow middle.
                out = mix3(out, times(ink, 0.80), 0.7 * edge(((2.5 * turn).sin().abs() * far - 0.0005).max(far - 0.62 * r), 0.0009));
                out = mix3(out, mix3(ink, [1.0, 0.86, 0.45], 0.75), edge(far - 0.20 * r, soft));
            }
            out
        }
    }
}
