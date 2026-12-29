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
    Hawaiian,
    Palms,
    Leaves,
    Waves,
    Fruits,
    TieDye,
    Strawberries,
    Lemons,
    Daisies,
    Sakura,
    Scales,
    Leopard,
    Bandana,
    Sunset,
    Rainbow,
    Seeds,
}

pub const WEAVES: [(&str, Weave); 25] = [
    ("plain", Weave::Plain),
    ("stripes", Weave::Stripes),
    ("dots", Weave::Dots),
    ("flowers", Weave::Flowers),
    ("gingham", Weave::Gingham),
    ("plaid", Weave::Plaid),
    ("argyle", Weave::Argyle),
    ("stars", Weave::Stars),
    ("hearts", Weave::Hearts),
    ("hawaiian", Weave::Hawaiian),
    ("palms", Weave::Palms),
    ("leaves", Weave::Leaves),
    ("waves", Weave::Waves),
    ("fruits", Weave::Fruits),
    ("tie_dye", Weave::TieDye),
    ("strawberries", Weave::Strawberries),
    ("lemons", Weave::Lemons),
    ("daisies", Weave::Daisies),
    ("sakura", Weave::Sakura),
    ("scales", Weave::Scales),
    ("leopard", Weave::Leopard),
    ("bandana", Weave::Bandana),
    ("sunset", Weave::Sunset),
    ("rainbow", Weave::Rainbow),
    ("seeds", Weave::Seeds),
];

/// Things strewn over the cloth, one to a cell with a jog in every second row: the smallest value of
/// `shape(place from its middle, which one)`. None of them goes further than `reach` from its middle, soft edge
/// and all; most places lie beyond nearly all of them, and drawing takes long.
fn strewn(p: [f64; 2], cell: f64, reach: f64, shape: impl Fn([f64; 2], i64) -> f64) -> f64 {
    let j0 = (p[1] / cell).floor();
    let mut best = 1.0_f64;
    for dj in -1..=1 {
        let j = j0 + f64::from(dj);
        let jog = 0.5 * j.rem_euclid(2.0);
        let i0 = (p[0] / cell - jog).floor();
        for di in -1..=1 {
            let i = i0 + f64::from(di);
            let q = [p[0] - (i + jog + 0.5) * cell, p[1] - (j + 0.5) * cell];
            if q[0].far(q[1]) > reach { continue }
            let id = (i as i64).wrapping_mul(7919).wrapping_add((j as i64).wrapping_mul(104_729));
            best = best.min(shape(q, id));
        }
    }
    best
}

/// Things drawn over the cloth one after the other, one to a cell and out of line: `draw` gets the colour
/// so far, the place from the middle of the thing, and which one it is. `reach` as for [`strewn`].
fn strewed(p: [f64; 2], cell: f64, reach: f64, base: Rgb, draw: impl Fn(Rgb, [f64; 2], i64) -> Rgb) -> Rgb {
    let j0 = (p[1] / cell).floor();
    let mut out = base;
    for dj in -1..=1 {
        let j = j0 + f64::from(dj);
        let jog = 0.5 * j.rem_euclid(2.0);
        let i0 = (p[0] / cell - jog).floor();
        for di in -1..=1 {
            let i = i0 + f64::from(di);
            // Out of line by a ninth of a cell at most.
            if (p[0] - (i + jog + 0.5) * cell).abs().max((p[1] - (j + 0.5) * cell).abs()) > reach + 0.111 * cell { continue }
            let id = (i as i64).wrapping_mul(7919).wrapping_add((j as i64).wrapping_mul(104_729));
            let shift = [0.22 * (hash(id + 11) - 0.5), 0.22 * (hash(id + 12) - 0.5)];
            let q = [p[0] - (i + jog + 0.5 + shift[0]) * cell, p[1] - (j + 0.5 + shift[1]) * cell];
            if q[0].far(q[1]) <= reach { out = draw(out, q, id) }
        }
    }
    out
}

fn turned(q: [f64; 2], a: f64) -> [f64; 2] {
    let (s, c) = a.sin_cos();
    [q[0] * c + q[1] * s, q[1] * c - q[0] * s]
}

/// A leaf from its stalk at the middle upwards: how far outside of it a place lies, and beside its rib.
fn leaf(q: [f64; 2], long: f64, wide: f64) -> [f64; 2] {
    let t = (q[1] / long).clamp(0.0, 1.0);
    let half = wide * (std::f64::consts::PI * t.powf(0.8)).sin().max(0.0);
    [if q[1] < 0.0 || q[1] > long { q[0].far((q[1] - q[1].clamp(0.0, long)).abs()) } else { q[0].abs() - half }, q[0].abs()]
}

/// A flower with so many petals: how far outside of it a place lies.
fn flower(q: [f64; 2], r: f64, petals: f64, turn: f64, deep: f64) -> f64 {
    let t = q[1].atan2(q[0]) + turn;
    q[0].far(q[1]) - r * (1.0 - deep + deep * (0.5 * petals * t).cos().abs().raised(0.65))
}

fn rgb(h: u32) -> Rgb { crate::paint::hex(h) }

/// The usual colour of a pattern on a cloth of this colour.
pub fn ink_for(w: Weave, base: Rgb) -> Rgb {
    match w {
        Weave::Hawaiian | Weave::Sakura => rgb(0xff7f98),
        Weave::Palms | Weave::Waves | Weave::Bandana | Weave::Daisies | Weave::Scales => [1.0; 3],
        Weave::Leaves => rgb(0x2f8a5f),
        Weave::Strawberries | Weave::Fruits => rgb(0xe8475a),
        Weave::Lemons => rgb(0xffd23e),
        Weave::Leopard => rgb(0x4a2f1c),
        Weave::Seeds => rgb(0x33202a),
        _ => super::beside(base),
    }
}

/// How far a place of crocheted cloth lies from the nearest thread: below zero on one. A net of
/// diamonds with a round in each.
pub fn crocheted(p: [f64; 2]) -> f64 {
    let c = 0.0150;
    let q = [(p[0] / c).rem_euclid(1.0) - 0.5, (p[1] / c).rem_euclid(1.0) - 0.5].map(|v| v * c);
    let net = ((q[0].abs() + q[1].abs() - 0.5 * c) * std::f64::consts::FRAC_1_SQRT_2).abs() - 0.0013;
    let round = (q[0].far(q[1]) - 0.0026).abs() - 0.0009;
    let bars = q[0].abs().min(q[1].abs()).max(0.0) - 0.0006;
    net.min(round).min(if q[0].far(q[1]) > 0.0026 { bars } else { 1.0 })
}

/// Where upwards in a pattern a place of a trunk lies, from how far down the cloth it is and how high it lies (see
/// [`crate::garment::Cloth::down`]): what runs round a body in lines is level.
pub fn along(w: Weave, [down, high]: [f64; 2]) -> f64 {
    if matches!(w, Weave::Stripes | Weave::Sunset | Weave::Rainbow | Weave::Gingham | Weave::Plaid) { high } else { 2.0 - down }
}

/// `base` with a pattern of the colour `ink` over it, at the place `p` in metres.
pub fn woven(w: Weave, p: [f64; 2], base: Rgb, ink: Rgb) -> Rgb {
    let soft = 0.0011;
    let line = |x: f64, step: f64| ((x / step).rem_euclid(1.0) - 0.5).abs() * step;
    match w {
        Weave::Plain => base,
        Weave::Stripes => mix3(base, ink, edge(line(p[1], 0.030) - 0.0068, soft)),
        Weave::Dots => mix3(base, ink, edge(strewn(p, 0.021, 0.0056, |q, _| q[0].far(q[1]) - 0.0043), soft)),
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
        Weave::Stars => mix3(base, ink, edge(strewn(p, 0.034, 0.011, |q, id| {
            let turn = 0.6 * (hash(id) - 0.5);
            let (r, t) = (q[0].far(q[1]), q[0].atan2(q[1]) + turn);
            let k = (t.rem_euclid(std::f64::consts::TAU / 5.0) / (std::f64::consts::TAU / 5.0) - 0.5).abs() * 2.0;
            r - mix(0.0036, 0.0088, k.raised(1.5))
        }), soft)),
        Weave::Hearts => mix3(base, ink, edge(strewn(p, 0.030, 0.0165, |q, _| {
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
                if q[0].far(q[1]) > r + 2.0 * soft { continue }
                let (far, turn) = (q[0].far(q[1]), q[1].atan2(q[0]) + 6.3 * hash(id + 4));
                let petal = (2.5 * turn).cos().abs();
                out = mix3(out, ink, edge(far - r * (0.52 + 0.48 * petal.raised(0.65)), soft));
                // A line down each petal and a yellow middle.
                out = mix3(out, times(ink, 0.80), 0.7 * edge(((2.5 * turn).sin().abs() * far - 0.0005).max(far - 0.62 * r), 0.0009));
                out = mix3(out, mix3(ink, [1.0, 0.86, 0.45], 0.75), edge(far - 0.20 * r, soft));
            }
            out
        }
        Weave::Hawaiian => {
            let green = |k: f64| mix3(rgb(0x7fd0c2), rgb(0x3f9d80), k);
            let out = strewed(p, 0.078, 0.039, base, |out, q, id| {
                (0..3).fold(out, |out, k| {
                    let a = 6.28 * hash(id + 20 + k) + 2.1 * k as f64;
                    let [d, rib] = leaf(turned(q, a), 0.036, 0.0088);
                    let c = mix3(out, green(hash(id + 30 + k)), edge(d, soft));
                    mix3(c, [1.0; 3], 0.35 * edge(d.max(rib - 0.0005), 0.0007))
                })
            });
            let out = strewed([p[0] + 0.039, p[1] + 0.022], 0.078, 0.012, out, |out, q, id| {
                let turn = 6.28 * hash(id + 5);
                let d = flower(q, 0.0100, 5.0, turn, 0.42);
                let c = mix3(out, rgb(0xffd45e), edge(d, soft));
                mix3(c, rgb(0xff7566), edge(q[0].far(q[1]) - 0.0021, soft))
            });
            strewed(p, 0.078, 0.022, out, |out, q, id| {
                let turn = 6.28 * hash(id + 6);
                let d = flower(q, 0.0190, 5.0, turn, 0.40);
                let far = q[0].far(q[1]);
                let c = mix3(mix3(out, [1.0; 3], edge(d - 0.0011, soft)), ink, edge(d, soft));
                let c = mix3(c, times(ink, 0.72), 0.75 * edge(far - 0.0055, 0.004));
                let s = turned(q, turn + 0.9);
                mix3(c, rgb(0xffd45e), edge((s[0].abs() - 0.0009).max(-s[1]).max(s[1] - 0.0105), 0.0008))
            })
        }
        Weave::Palms => strewed(p, 0.062, 0.042, base, |out, q, id| {
            let q = [q[0], q[1] - 0.006];
            let lean = 0.14 * (hash(id + 3) - 0.5);
            let trunk = ((q[0] - lean * q[1] - 0.10 * q[1] * q[1] / 0.026).abs() - 0.0015).max(q[1]).max(-0.030 - q[1]);
            let crown = [-2.25, -1.45, -0.55, 0.55, 1.45, 2.25].iter().map(|a: &f64| { let r = turned(q, -a * 0.86); leaf([r[0] - 0.22 * a.signum() * r[1] * r[1] / 0.018, r[1]], 0.0185, 0.0031)[0] }).fold(f64::MAX, f64::min);
            mix3(out, ink, edge(trunk.min(crown), 0.0009))
        }),
        Weave::Leaves => {
            let light = mix3(ink, [1.0; 3], 0.45);
            strewed(p, 0.050, 0.038, base, |out, q, id| {
                (0..2).fold(out, |out, k| {
                    let r = turned([q[0] - 0.012 * k as f64, q[1] + 0.010 * k as f64], 6.28 * hash(id + 7 + k));
                    let [d, rib] = leaf([r[0], r[1] + 0.017], 0.034, 0.0092);
                    let c = mix3(out, if (id + k) & 1 == 0 { ink } else { light }, edge(d, soft));
                    let veins = ((r[1] * 1.0 - r[0].abs() * 0.9) / 0.0062).rem_euclid(1.0) - 0.5;
                    mix3(c, base, 0.55 * edge(d.max((rib - 0.0005).min(veins.abs() * 0.0062 - 0.0004)), 0.0007))
                })
            })
        }
        Weave::Waves => {
            // Rows of crests that roll over to one side.
            let (cw, ch) = (0.046, 0.030);
            let row = (p[1] / ch).floor();
            let q = [(p[0] / cw + 0.5 * row.rem_euclid(2.0)).rem_euclid(1.0) * cw, p[1] - row * ch];
            let line = |pts: &[[f64; 3]]| crate::paint::stroke(q, pts);
            let d = line(&[[0.0, 0.006, 0.0011], [0.010, 0.010, 0.0011], [0.020, 0.018, 0.0012], [0.030, 0.0205, 0.0012], [0.037, 0.0165, 0.0012], [0.0365, 0.0115, 0.0011], [0.032, 0.0105, 0.0010], [0.0305, 0.0135, 0.0008]])
                .min(line(&[[0.030, 0.0065, 0.0010], [0.038, 0.0045, 0.0011], [0.046, 0.006, 0.0011]]))
                .min(line(&[[0.004, 0.0015, 0.0007], [0.014, 0.0045, 0.0008], [0.022, 0.0095, 0.0007]]));
            mix3(base, ink, edge(d, soft))
        }
        Weave::Fruits => strewed(p, 0.060, 0.028, base, |out, q, id| if id & 1 == 0 {
            // A slice of melon.
            let q = turned([q[0], q[1]], 0.5 * (hash(id + 2) - 0.5));
            let (r, half) = (q[0].far(q[1] - 0.006), q[1] - 0.006);
            let c = mix3(out, rgb(0x3f9d6b), edge((r - 0.0195).max(half), soft));
            let c = mix3(c, [1.0; 3], edge((r - 0.0172).max(half), soft));
            let c = mix3(c, ink, edge((r - 0.0158).max(half), soft));
            [[-0.007, 0.001], [0.0, -0.002], [0.007, 0.001], [-0.0035, -0.0065], [0.0035, -0.0065]].iter().fold(c, |c, s| mix3(c, rgb(0x33202a), edge(((q[0] - s[0]) / 0.7).far(q[1] - s[1]) - 0.0013, 0.0007)))
        } else {
            // A pineapple.
            let q = turned([q[0], q[1] + 0.004], 0.5 * (hash(id + 2) - 0.5));
            let crown = [-0.75, -0.35, 0.0, 0.35, 0.75].iter().map(|a: &f64| leaf(turned([q[0], q[1] - 0.0085], -a), 0.0150 - 0.004 * a.abs(), 0.0026)[0]).fold(f64::MAX, f64::min);
            let c = mix3(out, rgb(0x3f9d6b), edge(crown, soft));
            let d = (q[0] / 0.0090).far(q[1] / 0.0125) - 1.0;
            let c = mix3(c, rgb(0xffc23e), edge(d * 0.010, soft));
            let lines = |s: f64| (((q[0] + s * q[1] * 0.8) / 0.0062).rem_euclid(1.0) - 0.5).abs() * 0.0062;
            mix3(c, rgb(0xc9811c), 0.8 * edge((lines(1.0).min(lines(-1.0)) - 0.0004).max(d * 0.010), 0.0006))
        }),
        Weave::TieDye => {
            const DYES: [u32; 5] = [0xffd45e, 0xff7f8f, 0xa997e0, 0x5bb8e8, 0x7fd6a8];
            let cell = 0.46;
            let q = [(p[0] / cell + 0.5).rem_euclid(1.0) - 0.5, ((p[1] - 0.10) / cell).rem_euclid(1.0) - 0.5].map(|v| v * cell);
            let r = q[0].far(q[1]);
            let rough = crate::paint::noise(p[0] * 38.0, 3) + crate::paint::noise(p[1] * 41.0, 9) - 1.0;
            let t = (q[1].atan2(q[0]) / std::f64::consts::TAU + r * 3.4 + 0.035 * rough).rem_euclid(1.0) * 10.0;
            let (k, f) = (t.floor() as usize, t.fract());
            let c = mix3(rgb(DYES[k % 5]), rgb(DYES[(k + 1) % 5]), crate::mesh::ramp(0.62, 1.0, f));
            // White is left where it was folded.
            let c = mix3(c, base, 0.80 * edge((f - 0.16).abs() - 0.08 - 0.03 * rough, 0.10));
            mix3(c, base, 0.5 * edge(r - 0.006, 0.016))
        }
        Weave::Strawberries => strewed(p, 0.038, 0.0155, base, |out, q, id| {
            let q = turned(q, 0.7 * (hash(id + 2) - 0.5));
            let t = ((q[1] + 0.0100) / 0.0170).clamp(0.0, 1.0);
            let d = if q[1] < -0.0100 { q[0].far(q[1] + 0.0100) } else { (q[0].abs() - 0.0079 * (1.0 - (1.0 - t).powi(2)).max(0.0).sqrt() * (1.0 - 0.18 * t * t)).max(q[1] - 0.0070) };
            let c = mix3(out, ink, edge(d, soft));
            let c = [[-0.0035, 0.002], [0.0035, 0.002], [0.0, -0.0015], [-0.0025, -0.0050], [0.0028, -0.0048]].iter().fold(c, |c, s| mix3(c, [1.0, 0.96, 0.80], edge((q[0] - s[0]).far((q[1] - s[1]) / 1.5) - 0.0006, 0.0006)));
            let leaves = [-1.5, -0.8, 0.0, 0.8, 1.5].iter().map(|a| leaf(turned([q[0], q[1] - 0.0062], -a), 0.0072, 0.0017)[0]).fold(f64::MAX, f64::min);
            mix3(c, rgb(0x46a06f), edge(leaves, 0.0008))
        }),
        Weave::Lemons => strewed(p, 0.046, 0.026, base, |out, q, id| {
            let q = turned(q, 6.28 * hash(id + 2));
            let leaves = leaf(turned([q[0] - 0.0100, q[1]], -1.0), 0.0135, 0.0036)[0];
            let c = mix3(out, rgb(0x46a06f), edge(leaves, soft));
            // Pointed at both ends.
            let d = (q[1].abs() - 0.0088 * (1.0 - (q[0] / 0.0135).powi(2)).max(0.0).sqrt() - 0.0012 * edge((q[0].abs() - 0.0128).abs() - 0.0010, 0.0010)).max(q[0].abs() - 0.0150);
            let c = mix3(c, ink, edge(d, soft));
            mix3(c, [1.0; 3], 0.55 * edge((q[0] + 0.004).far((q[1] - 0.0036) * 2.6) - 0.0030, 0.0010))
        }),
        Weave::Daisies => strewed(p, 0.040, 0.0145, base, |out, q, id| {
            let r = mix(0.0085, 0.0115, hash(id + 1));
            let d = flower(q, r, 9.0, 6.28 * hash(id + 2), 0.46);
            let c = mix3(mix3(out, times(base, 0.86), 0.5 * edge(d - 0.0012, soft)), ink, edge(d, soft));
            mix3(c, rgb(0xffa62e), edge(q[0].far(q[1]) - 0.30 * r, soft))
        }),
        Weave::Sakura => {
            let out = strewed([p[0] + 0.02, p[1] + 0.012], 0.047, 0.0095, base, |out, q, id| {
                // Loose petals.
                let r = turned(q, 6.28 * hash(id + 4));
                mix3(out, mix3(ink, [1.0; 3], 0.35), edge(leaf(r, 0.0075, 0.0026)[0], soft))
            });
            strewed(p, 0.047, 0.0155, out, |out, q, id| {
                let r = mix(0.0085, 0.0135, hash(id + 1));
                let turn = 6.28 * hash(id + 2);
                let (far, t) = (q[0].far(q[1]), q[1].atan2(q[0]) + turn);
                // Every petal has a notch.
                let k = ((t / (std::f64::consts::TAU / 5.0)).rem_euclid(1.0) - 0.5).abs() * 2.0;
                let rim = r * (0.50 + 0.50 * (1.0 - k).max(0.0).raised(0.42)) - 0.20 * r * (1.0 - k / 0.16).max(0.0);
                let c = mix3(out, ink, edge(far - rim, soft));
                let c = mix3(c, mix3(ink, [1.0; 3], 0.55), 0.8 * edge(far - 0.62 * r, 0.004));
                mix3(c, rgb(0xc93a68), edge(far - 0.16 * r, soft))
            })
        }
        Weave::Scales => {
            let (w, h) = (0.026, 0.0165);
            let j0 = (p[1] / h).floor();
            // The upper rows lie over the lower ones.
            (0..3).fold(base, |out, k| {
                let j = j0 + 2.0 - f64::from(k) - 0.0;
                let x = ((p[0] / w + 0.5 * j.rem_euclid(2.0)).rem_euclid(1.0) - 0.5) * w;
                let y = p[1] - (j + 0.35) * h;
                let r = x.far(y * 0.92);
                if y > 0.0 || r > 0.5 * w { return out }
                let c = mix3(base, mix3(base, [1.0; 3], 0.22), crate::mesh::ramp(0.0, 0.5 * w, r));
                mix3(c, ink, 0.80 * edge((r - 0.5 * w + 0.0012).abs() - 0.0007, 0.0008))
            })
        }
        Weave::Leopard => strewed(p, 0.030, 0.0145, base, |out, q, id| {
            let turn = 6.28 * hash(id + 3);
            let q = turned(q, turn);
            let (far, t) = ((q[0] * 1.18).far(q[1]), q[1].atan2(q[0]));
            let r = mix(0.0058, 0.0092, hash(id + 1)) * (1.0 + 0.16 * (3.0 * t + 4.0 * hash(id + 2)).sin());
            let c = mix3(out, mix3(base, times(ink, 1.25), 0.45), edge(far - 0.72 * r, 0.0014));
            // The ring is open in two or three places.
            let gap = (t * if id & 1 == 0 { 1.0 } else { 1.5 } + 1.3).cos().abs() - 0.32;
            mix3(c, ink, edge(((far - r).abs() - 0.0021 * crate::mesh::ramp(0.0, 0.35, gap)).max(-gap * 0.01), 0.0010))
        }),
        Weave::Bandana => {
            let cell = 0.066;
            let dots = strewn([p[0] + 0.5 * cell, p[1]], cell, 0.0155, |q, _| {
                let k = (q[1].atan2(q[0]) / std::f64::consts::TAU * 12.0).rem_euclid(1.0) - 0.5;
                let r = q[0].far(q[1]);
                (((r - 0.0125).far(k * std::f64::consts::TAU / 12.0 * r)) - 0.0011).min(r - 0.0022).min((r - 0.0062).abs() - 0.0006)
            });
            let c = mix3(base, ink, edge(dots, 0.0008));
            strewed(p, cell, 0.029, c, |out, q, id| {
                // A drop that curls over, with a rim and a flower in it.
                let q = turned(q, 1.57 * (id.rem_euclid(4)) as f64 + 0.5);
                let y = (q[1] + 0.017) / 0.036;
                let x = q[0] - 0.007 * (y - 0.4).max(0.0).powi(2) * 2.6;
                let half = 0.0105 * (1.0 - y).max(0.0).raised(0.75) * (y.max(0.0) * 4.0).min(1.0).raised(0.5);
                let d = if (0.0..=1.0).contains(&y) { x.abs() - half } else { 0.01 };
                let c = mix3(out, ink, edge(d.abs() - 0.0008, 0.0008));
                let c = mix3(c, ink, edge(((d + 0.0034).abs() - 0.0005).max(((q[1] / 0.0034).rem_euclid(1.0) - 0.5).abs() * 0.0034 - 0.0010), 0.0008));
                mix3(c, ink, edge(flower([x, q[1] + 0.0075], 0.0036, 5.0, 0.3, 0.5), 0.0008))
            })
        }
        Weave::Sunset => {
            // From yellow over coral to violet and back, all over the height of whoever wears it.
            const SKY: [u32; 4] = [0x8a5fd0, 0xff6f7d, 0xffa24e, 0xffd967];
            let t = 1.0 - ((p[1] - 0.78) / 0.62).rem_euclid(2.0);
            let t = (1.0 - t.abs()) * 3.0;
            let k = (t.floor() as usize).min(2);
            mix3(rgb(SKY[k]), rgb(SKY[k + 1]), crate::mesh::smooth(t - k as f64))
        }
        Weave::Rainbow => {
            const ROWS: [u32; 6] = [0xff7566, 0xffb14a, 0xffe15c, 0x6cc98a, 0x5bb8e8, 0xa997e0];
            let t = ((p[1] + 0.25 * p[0]) / 0.0145).rem_euclid(6.0);
            let (k, f) = (t.floor() as usize % 6, t.fract());
            mix3(rgb(ROWS[k]), rgb(ROWS[(k + 1) % 6]), crate::mesh::ramp(0.93, 1.0, f))
        }
        Weave::Seeds => mix3(base, ink, edge(strewn(p, 0.026, 0.0075, |q, id| {
            let q = turned(q, 0.6 * (hash(id + 2) - 0.5));
            let t = ((q[1] + 0.0038) / 0.0082).clamp(0.0, 1.0);
            if (0.0..=1.0).contains(&((q[1] + 0.0038) / 0.0082)) { q[0].abs() - 0.0026 * (1.0 - t).raised(0.7) * (t * 5.0).min(1.0).raised(0.5) } else { q[0].far(q[1]) }
        }), 0.0008)),
    }
}
