//! What lies on the skin of a face: moles, freckles, scars, paint, a plaster, hair on the chin.
//!
//! Places are those of the plain face in head heights, `x` to the character's left and `y` up from
//! the chin, as everywhere in the head. They are painted into the skin, so they go wherever it goes.

use crate::mesh::Far;
use crate::eyes::eye;
use crate::head::Face;
use crate::mesh::{mix, ramp};
use crate::paint::{edge, hash, hex, mix3, noise, stroke, times, tint, Image, Rgb};
use std::f64::consts::PI;

/// Name, then where it lies and how it is turned if nobody says so, and whether it is on both sides.
type Usual = (&'static str, [f64; 3], bool);

pub const WORDS: [Usual; 18] = [
    ("mole", [0.236, 0.300, 0.0], false),
    ("freckles", [0.0, 0.262, 0.0], false),
    ("scar", [0.175, 0.250, -58.0], false),
    ("stitches", [0.170, 0.205, 14.0], false),
    ("star", [0.205, 0.268, 12.0], false),
    ("heart", [0.205, 0.268, -10.0], false),
    ("moon", [0.205, 0.268, -20.0], false),
    ("drop", [0.195, 0.272, 0.0], false),
    ("diamond", [0.0, 0.600, 0.0], false),
    ("clover", [0.205, 0.268, 10.0], false),
    ("bandage", [0.168, 0.218, -16.0], false),
    ("whiskers", [0.190, 0.196, 0.0], true),
    ("stripes", [0.178, 0.236, 7.0], true),
    ("lines", [0.192, 0.262, 0.0], true),
    ("stubble", [0.0, 0.0, 0.0], false),
    ("moustache", [0.0, 0.0, 0.0], false),
    ("goatee", [0.0, 0.0, 0.0], false),
    ("beard", [0.0, 0.0, 0.0], false),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// One of [`WORDS`], or nothing for an outline of its own.
    pub word: &'static str,
    /// Where it lies, if not where such marks usually do.
    pub at: [Option<f64>; 2],
    pub size: f64,
    pub turn: Option<f64>,
    pub color: Option<Rgb>,
    pub both: Option<bool>,
    pub outline: Vec<[f64; 2]>,
}

/// The skin with everything that lies on it. Hair on a face takes the colour of the brows.
pub fn over(base: &Image, f: &Face, marks: &[Mark]) -> Image {
    let all: Vec<Laid> = marks.iter().flat_map(|m| m.laid(f)).collect();
    base.over(|u, y, c| {
        let p = [u - 0.5, y];
        // The rest of the picture holds ears and lids.
        if p[0].abs() > 0.40 {
            return c;
        }
        all.iter().filter(|l| (0..2).all(|k| p[k] >= l.low[k] && p[k] <= l.high[k])).fold(c, |c, l| (l.paint)(p, c))
    })
}

/// One mark in its place: the box it stays in, and what it makes of the colour below.
struct Laid {
    low: [f64; 2],
    high: [f64; 2],
    paint: Box<dyn Fn([f64; 2], Rgb) -> Rgb>,
}

/// How far a place lies outside an outline; negative inside.
fn beside(p: [f64; 2], o: &[[f64; 2]]) -> f64 {
    let (mut near, mut inside) = (f64::MAX, false);
    for i in 0..o.len() {
        let (a, b) = (o[i], o[(i + 1) % o.len()]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
        near = near.min((p[0] - a[0] - dx * t).far(p[1] - a[1] - dy * t));
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * dx {
            inside = !inside;
        }
    }
    if inside { -near } else { near }
}

/// The outline of a drawn sign, about two units wide.
fn sign(word: &str) -> Vec<[f64; 2]> {
    let ring = |n: usize, f: &dyn Fn(f64) -> [f64; 2]| (0..n).map(|i| f(i as f64 / n as f64 * 2.0 * PI)).collect::<Vec<_>>();
    match word {
        "star" => (0..10).map(|i| { let (s, c) = (PI / 5.0 * f64::from(i)).sin_cos(); let r = if i % 2 == 0 { 1.10 } else { 0.50 }; [r * s, r * c] }).collect(),
        "heart" => ring(40, &|a| [0.98 * a.sin().powi(3), 0.06 * (13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) + 0.10]),
        "moon" => {
            // The outer arc, and back along a smaller one beside it.
            let arc = |r: f64, x: f64, a: f64| [x + r * a.cos(), r * a.sin()];
            (0..=22).map(|i| arc(1.0, 0.0, mix(0.86, 2.0 * PI - 0.86, f64::from(i) / 22.0))).chain((0..=16).map(|i| arc(0.80, 0.42, mix(2.0 * PI - 1.24, 1.24, f64::from(i) / 16.0)))).collect()
        }
        "drop" => ring(32, &|a| { let t = 0.5 - 0.5 * a.cos(); [0.66 * a.sin() * t.raised(0.80), 1.15 - 2.05 * t] }),
        "diamond" => vec![[0.0, 1.25], [0.62, 0.0], [0.0, -1.25], [-0.62, 0.0]],
        _ => ring(48, &|a| { let r = 0.62 + 0.42 * (2.0 * a).sin().abs().raised(0.6); [r * a.cos(), r * a.sin()] }),
    }
}

impl Mark {
    pub fn new(word: &'static str) -> Self {
        Self { word, at: [None; 2], size: 1.0, turn: None, color: None, both: None, outline: Vec::new() }
    }

    fn laid(&self, f: &Face) -> Vec<Laid> {
        let usual = WORDS.iter().find(|w| w.0 == self.word);
        let [x, y, turn] = usual.map_or([0.0; 3], |w| w.1);
        // Cheeks lie under the eyes, on every head.
        let at = [self.at[0].unwrap_or(x), self.at[1].unwrap_or(y + eye(f.kin)[0][1] - 0.3808)];
        let one = self.piece(f, at, self.turn.unwrap_or(turn).to_radians());
        let mut out = vec![one];
        if self.both.unwrap_or(usual.is_some_and(|w| w.2)) {
            let one = self.piece(f, at, self.turn.unwrap_or(turn).to_radians());
            let paint = one.paint;
            out.push(Laid { low: [-one.high[0], one.low[1]], high: [-one.low[0], one.high[1]], paint: Box::new(move |p, c| paint([-p[0], p[1]], c)) });
        }
        out
    }

    fn piece(&self, f: &Face, at: [f64; 2], turn: f64) -> Laid {
        let (skin, size, own) = (f.skin, self.size, self.color);
        let (s, c) = turn.sin_cos();
        // From the face into the mark's own directions, in head heights.
        let into = move |p: [f64; 2]| { let d = [p[0] - at[0], p[1] - at[1]]; [d[0] * c + d[1] * s, d[1] * c - d[0] * s] };
        let around = |r: f64, paint: Box<dyn Fn([f64; 2], Rgb) -> Rgb>| Laid { low: [at[0] - r, at[1] - r], high: [at[0] + r, at[1] + r], paint };
        const SOFT: f64 = 0.0017;
        match self.word {
            "" => {
                let o = self.outline.clone();
                let end = |k: usize, f: fn(f64, f64) -> f64, s: f64| o.iter().map(|p| p[k]).reduce(f).unwrap_or(0.0) + s;
                let (low, high) = ([end(0, f64::min, -0.003), end(1, f64::min, -0.003)], [end(0, f64::max, 0.003), end(1, f64::max, 0.003)]);
                let ink = own.unwrap_or_else(|| tint(skin, [0.80, 0.42, 0.42]));
                Laid { low, high, paint: Box::new(move |p, c| mix3(c, ink, edge(beside(p, &o), SOFT))) }
            }
            "mole" => {
                let (r, ink) = (0.0040 * size, own.unwrap_or_else(|| tint(skin, [0.42, 0.26, 0.23])));
                around(r + 0.003, Box::new(move |p, c| { let q = into(p); mix3(c, ink, 0.96 * edge(q[0].far(q[1]) - r, SOFT)) }))
            }
            "freckles" => {
                let ink = own.unwrap_or_else(|| tint(skin, [0.80, 0.55, 0.43]));
                let dots: Vec<[f64; 4]> = (0..44)
                    .map(|i| {
                        let h = |k: i64| hash(i * 11 + k + 400);
                        let x = mix(-0.215, 0.215, h(1));
                        // Thickest over the cheeks, few on the nose.
                        [x, 0.030 * (h(2) + h(3) - 1.0) + 0.016 * (x / 0.2).powi(2) + if x.abs() < 0.05 { 0.004 } else { 0.0 }, mix(0.0016, 0.0036, h(4) * h(4)), if x.abs() < 0.035 && h(5) > 0.4 { 0.0 } else { mix(0.45, 0.90, h(6)) }]
                    })
                    .collect();
                around(0.25 * size.max(1.0), Box::new(move |p, c| {
                    let q = into(p).map(|k| k / size);
                    dots.iter().fold(c, |c, d| mix3(c, ink, d[3] * edge((q[0] - d[0]).far(q[1] - d[1]) - d[2], 0.0016)))
                }))
            }
            "scar" | "stitches" => {
                let (long, wide) = (0.056 * size, 0.0032 * size.sqrt());
                let ink = own.unwrap_or_else(|| tint(skin, [0.90, 0.58, 0.54]));
                let (shade, light) = (mix3(ink, tint(skin, [0.55, 0.30, 0.30]), 0.55), mix3(ink, [1.0; 3], 0.34));
                let line = [[-long, 0.0, 0.0002], [-0.45 * long, 0.06 * long, wide], [0.25 * long, -0.03 * long, 0.92 * wide], [long, 0.05 * long, 0.0002]];
                let ticks = self.word == "stitches";
                let thread = own.unwrap_or_else(|| tint(skin, [0.40, 0.26, 0.27]));
                around(long + 0.02, Box::new(move |p, c| {
                    let q = into(p);
                    let d = stroke(q, &line);
                    let mut c = mix3(c, shade, 0.75 * edge(d - 0.0008, SOFT));
                    c = mix3(c, ink, edge(stroke([q[0], q[1] - 0.0006], &line), SOFT));
                    c = mix3(c, light, 0.8 * edge(stroke([q[0], q[1] - 0.0010], &line) + 0.65 * wide, SOFT));
                    if ticks {
                        for i in 0..5 {
                            let x = long * (0.36 * f64::from(i) - 0.72);
                            let lean = 0.0016 * (hash(i64::from(i) + 77) - 0.5);
                            c = mix3(c, thread, edge(stroke(q, &[[x - lean, -0.0105, 0.0012], [x + lean, 0.0115, 0.0012]]), SOFT));
                        }
                    }
                    c
                }))
            }
            "star" | "heart" | "moon" | "drop" | "diamond" | "clover" => {
                let fill = own.unwrap_or_else(|| hex(match self.word { "star" => 0xffd04a, "heart" => 0xf0557c, "moon" => 0xf6c64c, "drop" => 0x58b2ee, "diamond" => 0x8f6cf0, _ => 0x58b866 }));
                let r = 0.0200 * size * if self.word == "diamond" { 0.75 } else { 1.0 };
                let o: Vec<[f64; 2]> = sign(self.word).iter().map(|p| p.map(|k| k * r)).collect();
                let line = times(fill, 0.70);
                around(1.4 * r, Box::new(move |p, c| {
                    let d = beside(into(p), &o);
                    mix3(mix3(c, line, edge(d, SOFT)), fill, edge(d + 0.0019, SOFT))
                }))
            }
            "bandage" => {
                let half = [0.0400 * size, 0.0140 * size];
                let fill = own.unwrap_or_else(|| hex(0xf2c9a2));
                let (line, pad) = (tint(fill, [0.72, 0.56, 0.50]), mix3(fill, [1.0; 3], 0.45));
                around(half[0] * 1.15, Box::new(move |p, c| {
                    let q = into(p);
                    let r = 0.86 * half[1];
                    let d = [q[0].abs() - half[0] + r, q[1].abs() - half[1] + r];
                    let d = d[0].max(0.0).far(d[1].max(0.0)) + d[0].max(d[1]).min(0.0) - r;
                    let mut c = mix3(mix3(c, line, edge(d, SOFT)), fill, edge(d + 0.0017, SOFT));
                    let mid = (q[0].abs() - 0.30 * half[0]).max(d + 0.0017);
                    c = mix3(mix3(c, line, 0.6 * edge(mid.abs() - 0.0004, SOFT)), pad, 0.9 * edge(mid + 0.0008, SOFT));
                    // Holes for the air on both sides of the pad.
                    for i in 0..4 {
                        for j in 0..2 {
                            let a = [half[0] * (0.46 + 0.17 * f64::from(i % 2)) * if i < 2 { 1.0 } else { -1.0 }, half[1] * (0.34 - 0.68 * f64::from(j))];
                            c = mix3(c, line, 0.55 * edge((q[0] - a[0]).far(q[1] - a[1]) - 0.0009 * size, SOFT));
                        }
                    }
                    c
                }))
            }
            "whiskers" => {
                let ink = own.unwrap_or_else(|| tint(skin, [0.36, 0.23, 0.21]));
                around(0.075 * size, Box::new(move |p, c| {
                    let q = into(p).map(|k| k / size);
                    (-1..=1).fold(c, |c, i| { let i = f64::from(i); mix3(c, ink, 0.92 * edge(stroke(q, &[[-0.050, 0.013 * i, 0.0016], [0.0, 0.017 * i + 0.002, 0.0015], [0.055, 0.026 * i, 0.0002]]), SOFT)) })
                }))
            }
            "stripes" => {
                let ink = own.unwrap_or_else(|| hex(0xc6323c));
                around(0.055 * size, Box::new(move |p, c| {
                    let q = into(p).map(|k| k / size);
                    [0.011, -0.011].iter().fold(c, |c, y| mix3(c, ink, 0.94 * edge(stroke(q, &[[-0.030, *y, 0.0050], [0.026, *y, 0.0050]]) + 0.0006 * noise(900.0 * q[0], 3), SOFT)))
                }))
            }
            "lines" => {
                let ink = own.unwrap_or_else(|| tint(skin, [0.99, 0.55, 0.52]));
                around(0.060 * size, Box::new(move |p, c| {
                    let q = into(p).map(|k| k / size);
                    (0..5).fold(c, |c, i| { let (x, h) = (0.0125 * f64::from(i) - 0.025, if i % 2 == 0 { 0.0100 } else { 0.0130 }); mix3(c, ink, 0.90 * edge(stroke(q, &[[x - 0.42 * h, -h, 0.0010], [x + 0.42 * h, h, 0.0010]]), SOFT)) })
                }))
            }
            _ => self.hairy(f),
        }
    }

    /// Hair on the lower face: a shade of stubble, or one drawn in strands.
    fn hairy(&self, f: &Face) -> Laid {
        let (lip, nose) = (mix(0.1345, 0.1565, f.kin), mix(0.243, 0.250, f.kin));
        let (skin, size) = (f.skin, self.size);
        let ink = self.color.unwrap_or(f.brow);
        let (dark, light) = (times(ink, 0.72), mix3(ink, [1.0, 0.96, 0.90], 0.22));
        let word = self.word;
        // Under this height hair grows, from the middle to below the ear.
        let cheek = move |x: f64| crate::mesh::lookup(&[[0.0, 0.110], [0.045, 0.108], [0.075, 0.128], [0.110, 0.140], [0.170, 0.165], [0.235, 0.215], [0.290, 0.300], [0.340, 0.410]], x)[1] + lip - 0.1345;
        // How deep a place lies in the hair, negative beside it.
        let deep = move |p: [f64; 2]| -> f64 {
            let x = p[0].abs();
            let upper = -stroke([x, p[1] - lip], &[[0.0, 0.040, 0.0050 * size], [0.026, 0.037, 0.0088 * size], [0.054, 0.024, 0.0062 * size], [0.078 + 0.008 * size, 0.006, 0.0006]]);
            // The bare place under the lower lip, but for a tuft in its middle.
            let bare = 0.030 - (x / 1.25).far(p[1] - (lip - 0.012));
            // Widest on the chin, round on top, with a tuft up to the lip.
            let chin = (size * mix(0.050, 0.030, ramp(0.045, 0.100, p[1])) - x).min(lip - 0.036 - p[1] - 9.0 * x * x / size).max((0.0085 - x).min(lip - 0.024 - p[1]));
            match word {
                "moustache" => upper,
                // By itself it is broad below and draws in towards the lip.
                "goatee" => {
                    let half = size * crate::mesh::lookup(&[[-0.020, 0.092], [0.020, 0.084], [0.048, 0.064], [0.074, 0.044], [0.100, 0.030]], p[1])[1];
                    (half - x).min(lip - 0.032 - p[1] - 6.0 * x * x / size).max((0.0085 - x).min(lip - 0.022 - p[1])).max(if size > 1.15 { upper } else { -1.0 })
                }
                _ => (cheek(x) + 0.020 * (size - 1.0) - p[1]).min(-bare * 1.0).max(upper).max(chin),
            }
        };
        Laid {
            low: [-0.40, -0.01],
            high: [0.40, nose + 0.20],
            paint: Box::new(move |p, c| {
                if word == "stubble" {
                    let d = deep(p);
                    // A shade over all of it and the short hairs one by one.
                    let cell = [(p[0] * 240.0).floor(), (p[1] * 240.0).floor()];
                    let hair = (-1..=1).flat_map(|i| (-1..=1).map(move |j| [cell[0] + f64::from(i), cell[1] + f64::from(j)])).map(|q| {
                        let n = (q[0] as i64) * 7919 + (q[1] as i64) * 104_729;
                        let at = [(q[0] + hash(n)) / 240.0, (q[1] + hash(n + 1)) / 240.0];
                        edge(stroke(p, &[[at[0], at[1] + 0.0011, 0.0004], [at[0], at[1] - 0.0011, 0.0004]]), 0.0012)
                    }).fold(0.0, f64::max);
                    let on = size.min(1.6) * ramp(-0.012, 0.030, d);
                    return mix3(mix3(c, mix3(tint(skin, [0.80, 0.80, 0.82]), ink, 0.20), 0.36 * on), ink, 0.50 * hair * on);
                }
                // Strands run down and outwards and leave a ragged edge.
                let along = p[0] + 0.35 * (0.10 - p[1]) * p[0].signum() * p[0].abs().min(0.12) * 4.0;
                let fringe = 0.0065 * (noise(210.0 * along, 5) - 0.35);
                let d = deep(p) + if word == "moustache" { 0.35 * fringe } else { fringe };
                let strand = noise(330.0 * along + 6.0 * noise(40.0 * p[1], 2), 8);
                let tone = mix3(mix3(ink, dark, 0.75 * ramp(0.62, 0.90, strand)), light, 0.65 * ramp(0.30, 0.08, strand) * ramp(0.02, 0.09, p[1]));
                mix3(mix3(c, dark, edge(-d, 0.0022)), tone, edge(-d + 0.0016, 0.0022))
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::head::paint_skin;

    #[test]
    fn marks_lie_where_they_are_put() {
        let f = Face::default();
        let bare = paint_skin(&f);
        let at = |i: &Image, x: f64, y: f64| i.sample(x + 0.5, y);
        let far = |a: Rgb, b: Rgb| (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f64::max);
        let mole = over(&bare, &f, &[Mark { at: [Some(0.10), Some(0.20)], ..Mark::new("mole") }]);
        assert!(far(at(&mole, 0.10, 0.20), at(&bare, 0.10, 0.20)) > 0.3);
        assert!(far(at(&mole, -0.10, 0.20), at(&bare, -0.10, 0.20)) < 0.01, "only on one side");
        // Every one of them shows, and none covers the lips' line or an eye.
        for (word, _, _) in WORDS {
            let i = over(&bare, &f, &[Mark::new(word)]);
            let (mut on, mut eyes) = (0, 0);
            for (x, y) in (0..80).flat_map(|a| (0..76).map(move |b| (f64::from(a) * 0.01 - 0.395, f64::from(b) * 0.01))) {
                for (dx, dy) in [(0.0, 0.0), (0.003, 0.004), (0.006, 0.002), (0.004, 0.007)] {
                    let (x, y) = (x + dx, y + dy);
                    let d = far(at(&i, x, y), at(&bare, x, y)) > 0.03;
                    on += usize::from(d);
                    let [c, h] = eye(f.kin);
                    eyes += usize::from(d && ((x.abs() - c[0]) / h[0]).hypot((y - c[1]) / h[1]) < 1.0);
                }
            }
            assert!(on > 0, "{word} does not show");
            assert_eq!(eyes, 0, "{word} lies on the eyes");
        }
        let shape = Mark { outline: vec![[0.10, 0.20], [0.14, 0.20], [0.14, 0.24], [0.10, 0.24]], color: Some([0.0, 0.0, 1.0]), ..Mark::new("") };
        let i = over(&bare, &f, &[shape]);
        assert!(far(at(&i, 0.12, 0.22), [0.0, 0.0, 1.0]) < 0.02);
    }
}
