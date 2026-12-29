//! What is worn close to the skin at the beach: swimsuits, bikinis, trunks, rash guards and wetsuits.
//! Each is cut from the skin itself along lines drawn over it from the front and from behind, laid out
//! in flat panels as a pattern for sewing is, and painted there, so that a print is as large on the
//! hip as on the chest. Only grown-ups wear them, and every cut covers bust, seat and crotch.

use super::relief::{Flat, Lay};
use super::swim::{soft, Outline, Swim};
use super::{edge, Bottom, mix, mix3, ramp, seam, weave, Fabric, Image, Piece, Rgb, Tailor, Top, Weave};
use crate::drape::Cover;
use crate::garment::{Cloth, Point, PANELS};
use crate::mesh::{lookup, v, Mesh, Far};
use sculta_core::math::Vec3;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Suit {
    /// One of [`WHOLE`], [`TOPS`] or [`BOTTOMS`].
    pub cut: &'static str,
    pub color: Rgb,
    /// Edges, straps, bows and whatever is set off.
    pub trim: Rgb,
    pub weave: Weave,
    pub ink: Option<Rgb>,
    pub fabric: Fabric,
}

/// Cuts from shoulders to legs; the first is the older one with measures of its own.
pub const WHOLE: [&str; 6] = ["deep", "sport", "halter", "strapless", "one_shoulder", "skirted"];
pub const WETSUITS: [&str; 2] = ["long_wetsuit", "short_wetsuit"];
/// Whether a cut is one piece from the chest over the hips.
pub fn one_piece(cut: &str) -> bool { matches!(cut, "deep" | "burkini") || WHOLE.contains(&cut) || WETSUITS.contains(&cut) }
pub const RASH: [&str; 2] = ["long_rash", "short_rash"];
pub const TOPS: [&str; 28] = [
    "triangle", "string", "wrap", "bandeau", "sport_top", "flounce", "tankini", "high_neck", "one_shoulder_top", "cup", "tie", "cross_back", "square", "short_sleeve", "long_sleeve", "zip", "off_shoulder", "frill_straps", "two_tier", "peplum",
    "gathered", "big_bow", "ring", "fringe_top", "sailor_top", "buttons", "one_frill", "crochet",
];
pub const BOTTOMS: [&str; 19] = ["classic", "string_bottom", "high", "shorty", "side_tie", "skirt_bottom", "bike", "frill", "wrap_bottom", "rings", "belted", "ruched", "drawstring", "bow_bottom", "fringe_bottom", "tiers", "pleated", "sarong", "runner"];
pub const TRUNKS: [&str; 3] = ["brief", "boxer", "jammer"];

/// The usual colours of a cut: cloth, and what is set off from it.
pub fn suit_colors(cut: &str) -> [u32; 2] {
    match cut {
        "sport" => [0x2f4178, 0xffffff], "halter" => [0xff7566, 0xff7566], "strapless" => [0x23a8a2, 0xffffff], "one_shoulder" => [0xa997e0, 0xa997e0], "skirted" => [0xdd3f4d, 0xffffff],
        "long_wetsuit" => [0x2c2f3c, 0x23a8a2], "burkini" => [0xa997e0, 0x2f4178], "short_wetsuit" => [0x2f4178, 0xff7566], "long_rash" => [0xfbfcff, 0x23a8a2], "short_rash" => [0x2f4178, 0xff7566],
        "triangle" | "string" | "tie" | "side_tie" | "string_bottom" => [0xff7566, 0xff7566], "wrap" | "wrap_bottom" | "shorty" => [0x23a8a2, 0x23a8a2], "bandeau" | "classic" | "big_bow" => [0xff7566, 0xff7566],
        "sport_top" => [0x86c9ef, 0x2f4178], "flounce" | "frill" | "off_shoulder" => [0xff9fb8, 0xffffff], "tankini" => [0x46a06f, 0xffffff], "high_neck" => [0x23a8a2, 0x2f4178], "one_shoulder_top" => [0xa997e0, 0xffffff],
        "cup" | "bow_bottom" => [0xff7566, 0xffffff], "cross_back" => [0x2f4178, 0x86c9ef], "square" => [0x46a06f, 0xffffff], "short_sleeve" => [0xfbfcff, 0xff7566], "long_sleeve" => [0x86c9ef, 0x2f4178], "zip" => [0x343849, 0xff7566],
        "frill_straps" | "tiers" => [0xffca52, 0xffffff], "two_tier" => [0x23a8a2, 0xffffff], "peplum" | "buttons" => [0xa997e0, 0xffffff], "gathered" | "one_frill" | "high" | "belted" | "runner" => [0xdd3f4d, 0xffffff], "ring" | "rings" => [0x2f4178, 0xffca52],
        "fringe_top" | "fringe_bottom" => [0xa8744a, 0xe2b98a], "sailor_top" => [0xfbfcff, 0x2f4178], "crochet" => [0xf3e6cb, 0xa8744a], "bike" | "ruched" => [0xa997e0, 0xa997e0], "drawstring" => [0x86c9ef, 0x2f4178], "skirt_bottom" | "pleated" => [0x2f4178, 0xffffff], "sarong" => [0x46a06f, 0x46a06f],
        "brief" => [0x86c9ef, 0x2f4178], "boxer" => [0x343849, 0xff7566], _ => [0x343849, 0x86c9ef],
    }
}

/// Those that go up round the neck.
const COLLARED: [&str; 8] = ["burkini", "high_neck", "zip", "long_sleeve", "long_rash", "short_rash", "long_wetsuit", "short_wetsuit"];
/// Where that collar ends.
const COLLAR: f64 = 0.982;

/// The way round the neck of a place, from the front to the back.
fn round_neck(f: &crate::body::Figure, p: Vec3) -> f64 {
    if p.x == 0.0 { if p.z > f.g(-0.030) { 0.0 } else { std::f64::consts::PI } } else { p.x.atan2(p.z - f.g(-0.030)) }
}

/// How high cloth goes up to the neck in one piece with the rest, by the way round.
fn neck_line(a: f64) -> f64 {
    lookup(&[[0.0, 0.9425], [0.60, 0.9430], [1.10, 0.9445], [1.66, 0.9530], [2.20, 0.9510], [std::f64::consts::PI, 0.9450]], a)[1]
}

/// How far off the skin it lies, in metres, and how thick it is.
const OFF: f64 = 0.0030;
const THICK: f64 = 0.0020;

type Line = Vec<[f64; 2]>;

/// A cut: outlines over the left half of the body, or over all of it when it is not the same on both
/// sides. Above the waist places are given by the width of the shoulders and as a share of the height,
/// below it by the width of the hips and how far above the crotch they lie.
#[derive(Default)]
struct Plan {
    /// What it covers in front and behind.
    faces: [Vec<Line>; 2],
    /// What is left open there.
    open: [Vec<Line>; 2],
    /// Bands from place to place, with half their width, in front and behind.
    bands: [Vec<(Line, f64)>; 2],
    /// Covers arms down to there.
    arm: Option<f64>,
    skew: bool,
}

/// A place on a suit, for whoever paints it.
#[derive(Debug, Clone, Copy)]
struct Spot {
    /// From the nearest edge, in metres.
    d: f64,
    /// Whether it lies on a strap.
    strap: bool,
    /// In front of the seam at the side, in metres, on the outside of body and leg; far away inside.
    side: f64,
    share: f64,
    /// From the middle, by the width of the shoulders, the left side above zero.
    x: f64,
    arm: f64,
    behind: bool,
    /// On its cloth, in metres.
    q: [f64; 2],
}

/// A neckline and an armhole, closed under the arm and along the lower edge.
fn upper(neck: &[[f64; 2]], arm: &[[f64; 2]], low: f64) -> Line {
    let mut o = soft(neck);
    o.extend(soft(arm));
    let side = arm[arm.len() - 1][1];
    o.extend([[2.3, side], [2.3, low], [0.0, low]]);
    o
}

const ARM: [[f64; 2]; 7] = [[0.79, 0.990], [0.77, 0.955], [0.785, 0.925], [0.84, 0.900], [0.94, 0.880], [1.05, 0.868], [1.20, 0.862]];
/// The same for bikini tops, which end lower under the arm.
const SLIM: [[f64; 2]; 7] = [[0.77, 0.990], [0.74, 0.955], [0.745, 0.925], [0.79, 0.896], [0.89, 0.870], [1.02, 0.855], [1.20, 0.849]];
const RACER: [[f64; 2]; 7] = [[0.79, 0.990], [0.62, 0.945], [0.50, 0.912], [0.52, 0.888], [0.72, 0.868], [1.00, 0.860], [1.20, 0.862]];
/// The leg from the hip to the crotch, in front and behind; behind it covers the seat.
const LEG: [[f64; 2]; 7] = [[0.86, 0.076], [0.70, 0.070], [0.52, 0.054], [0.38, 0.034], [0.26, 0.017], [0.17, 0.010], [0.09, 0.006]];
const SEAT: [[f64; 2]; 7] = [[1.02, 0.076], [0.92, 0.052], [0.74, 0.030], [0.50, 0.014], [0.31, 0.008], [0.17, 0.006], [0.09, 0.005]];

/// Both sides of a brief: its upper edge, from the middle to the side, and its legs.
fn brief(front: &[[f64; 2]], back: &[[f64; 2]], legs: f64) -> [Line; 2] {
    let one = |waist: &[[f64; 2]], leg: &[[f64; 2]; 7]| {
        let mut o = soft(waist);
        let side = waist[waist.len() - 1][1];
        let leg: Vec<[f64; 2]> = leg.iter().map(|p| [p[0], if p[1] > 0.010 { 0.010 + (p[1] - 0.010) * (legs - 0.010) / 0.066 } else { p[1] }]).collect();
        o.extend([[2.3, side], [2.3, legs]]);
        o.extend(soft(&leg));
        o.push([0.0, -0.006]);
        o
    };
    [one(front, &LEG), one(back, &SEAT)]
}

fn plan(cut: &str, male: bool) -> Plan {
    let two = |f: Line, b: Line| Plan { faces: [vec![f], vec![b]], ..Default::default() };
    let straps = |mut p: Plan, x: f64, wide: f64, from: [f64; 2]| {
        p.bands[0].push((vec![[x, from[0]], [x, 0.992]], wide));
        p.bands[1].push((vec![[x, from[1]], [x, 0.992]], wide));
        p
    };
    // A bikini leaves the upper part of the chest free, up to the collar bones, and covers a hand's breadth round the
    // tip of the bust: 30 mm at least to every side, see `Character::uncovered`.
    let round = [[0.0, 0.878], [0.24, 0.882], [0.42, 0.898], [0.52, 0.935], [0.56, 0.990]];
    let scoop = [[0.0, 0.900], [0.24, 0.903], [0.42, 0.916], [0.52, 0.945], [0.56, 0.990]];
    let nape = [[0.0, 0.926], [0.20, 0.931], [0.36, 0.948], [0.50, 0.975], [0.56, 0.990]];
    let square = [[0.0, 0.8625], [0.25, 0.8625], [0.475, 0.864], [0.525, 0.876], [0.545, 0.920], [0.555, 0.990]];
    let heart = [[0.0, 0.822], [0.10, 0.841], [0.26, 0.861], [0.50, 0.870], [0.76, 0.864], [1.00, 0.850], [1.20, 0.846]];
    let level = |s: f64| [[0.0, s], [0.40, s], [0.80, s], [1.20, s]];
    // Along the ribs, without a neckline.
    let band = |top: &[[f64; 2]], low: f64| { let mut o = soft(top); let side = top[top.len() - 1][1]; o.extend([[2.3, side], [2.3, low], [0.0, low]]); o };
    let low = 0.792;
    let mut p = match cut {
        "sport" | "skirted" | "sport_top" | "tankini" => {
            let end = if cut == "sport_top" { low } else if cut == "tankini" { 0.664 } else { 0.72 };
            let (neck, arm) = if cut == "sport_top" || cut == "tankini" { (&round, &SLIM) } else { (&scoop, &ARM) };
            two(upper(neck, arm, end), upper(&nape, if cut == "sport" || cut == "sport_top" { &RACER } else { arm }, end))
        }
        "peplum" | "sailor_top" => two(upper(&[[0.0, 0.848], [0.16, 0.864], [0.34, 0.896], [0.50, 0.945], [0.56, 0.990]], &SLIM, low), upper(&nape, &SLIM, low)),
        "halter" | "tied_dress" => {
            let front: Line = upper(&[[0.0, 0.846], [0.09, 0.866], [0.18, 0.905], [0.26, 0.945], [0.30, 0.990]], &[[0.56, 0.990], [0.60, 0.950], [0.70, 0.918], [0.84, 0.892], [0.97, 0.874], [1.08, 0.862], [1.20, 0.856]], 0.72);
            two(front, band(&[[0.0, 0.790], [0.40, 0.792], [0.80, 0.812], [1.20, 0.840]], 0.72))
        }
        "wrap" => {
            let front: Line = upper(&[[0.0, 0.828], [0.10, 0.848], [0.20, 0.876], [0.31, 0.915], [0.36, 0.950], [0.38, 0.990]], &[[0.53, 0.990], [0.55, 0.950], [0.61, 0.912], [0.74, 0.882], [0.90, 0.862], [1.04, 0.850], [1.20, 0.844]], 0.784);
            two(front, band(&level(0.828), 0.784))
        }
        "strapless" => two(band(&heart, 0.72), band(&[[0.0, 0.838], [0.40, 0.840], [0.80, 0.850], [1.20, 0.862]], 0.72)),
        "bandeau" | "big_bow" | "fringe_top" | "ring" | "two_tier" | "flounce" | "off_shoulder" => {
            let mut p = two(band(&[[0.0, 0.857], [0.20, 0.861], [0.50, 0.870], [0.80, 0.864], [1.00, 0.851], [1.20, 0.846]], 0.794), band(&level(0.832), 0.794));
            if cut == "ring" {
                // Drawn together in the middle, where the ring is.
                p.open[0].push(vec![[0.0, 0.92], [0.20, 0.92], [0.085, 0.842], [0.0, 0.842]]);
                p.open[0].push(vec![[0.0, 0.818], [0.085, 0.818], [0.17, 0.780], [0.0, 0.780]]);
            }
            p
        }
        "cup" | "tie" | "gathered" | "buttons" | "strapped" => {
            let deep = if cut == "tie" { -0.008 } else { 0.0 };
            let front: Vec<[f64; 2]> = heart.iter().map(|p| [p[0], p[1] + deep * ramp(0.30, 0.0, p[0])]).collect();
            two(band(&front, low), band(&level(0.830), low))
        }
        "square" | "frill_straps" => two(upper(&square, &SLIM, low), upper(&[[0.0, 0.868], [0.25, 0.868], [0.475, 0.870], [0.525, 0.882], [0.545, 0.918], [0.555, 0.990]], &SLIM, low)),
        "cross_back" => {
            let mut p = straps(two(band(&[[0.0, 0.858], [0.25, 0.861], [0.50, 0.871], [0.78, 0.864], [1.00, 0.851], [1.20, 0.846]], low), band(&level(0.830), low)), 0.66, 0.056, [0.852, 0.95]);
            // From each shoulder to the other side.
            p.bands[1] = vec![(vec![[0.66, 0.992], [0.60, 0.950], [0.0, 0.885], [-0.55, 0.826]], 0.056)];
            p.bands[1].push((vec![[-0.66, 0.992], [-0.60, 0.950], [0.0, 0.885], [0.55, 0.826]], 0.056));
            p
        }
        "high_neck" | "zip" => two(upper(&[[0.0, 0.982], [0.20, 0.982], [0.52, 0.982]], &[[0.62, 0.990], [0.64, 0.955], [0.70, 0.925], [0.82, 0.898], [0.96, 0.878], [1.08, 0.866], [1.20, 0.862]], low), upper(&[[0.0, 0.982], [0.20, 0.982], [0.52, 0.982]], &[[0.62, 0.990], [0.60, 0.950], [0.58, 0.915], [0.66, 0.888], [0.86, 0.870], [1.05, 0.864], [1.20, 0.862]], low)),
        "one_shoulder" | "one_shoulder_top" | "one_frill" => {
            let end = if cut == "one_shoulder" { 0.72 } else { low };
            // Over the left shoulder, down to under the right arm.
            let side = |deep: f64| {
                let mut o = soft(&if end == low { [[-1.20, 0.846], [-1.00, 0.852], [-0.60, 0.864 - deep], [-0.10, 0.878 - deep], [0.28, 0.901 - deep], [0.46, 0.944], [0.52, 0.990]] } else { [[-1.20, 0.858], [-1.00, 0.866], [-0.60, 0.880 - deep], [-0.10, 0.895 - deep], [0.28, 0.916 - deep], [0.46, 0.950], [0.52, 0.990]] });
                let (arm, side) = if end == low { (&SLIM, 0.846) } else { (&ARM, 0.858) };
                o.extend(soft(arm));
                o.extend([[2.3, arm[6][1]], [2.3, end], [-2.3, end], [-2.3, side]]);
                o
            };
            Plan { skew: true, ..two(side(0.0), side(0.010)) }
        }
        "triangle" | "crochet" | "string" => {
            let k = if cut == "string" { 0.0 } else { 1.0 };
            // The line towards the other cup; the one towards the arm is a straight cut, see `Fit::cups`.
            let mut cup = soft(&[[0.15 - 0.03 * k, 0.7965], [0.17 - 0.03 * k, 0.822], [0.23 - 0.03 * k, 0.848], [0.355 - 0.01 * k, 0.871], [0.49, 0.886 + 0.004 * k], [0.62, 0.897 + 0.004 * k]]);
            cup.extend([[9.0, 0.905], [9.0, 0.7965]]);
            two(cup, Vec::new())
        }
        "short_sleeve" | "long_sleeve" | "short_rash" | "long_rash" | "short_wetsuit" | "long_wetsuit" | "burkini" => {
            let end = match cut { "short_sleeve" | "long_sleeve" => 0.772, "short_rash" | "long_rash" => 0.640, "short_wetsuit" => 0.440, _ => 0.085 };
            let neck: Line = if cut == "short_sleeve" { vec![[0.0, 0.918], [0.22, 0.921], [0.42, 0.934], [0.55, 0.956], [0.61, 0.990]] } else { vec![[0.0, 0.982], [0.54, 0.982]] };
            let mut o = if neck.len() > 2 { soft(&neck) } else { neck };
            o.extend([[9.0, 0.982], [9.0, end], [0.0, end]]);
            let mut b: Line = if cut == "short_sleeve" { soft(&[[0.0, 0.940], [0.24, 0.943], [0.44, 0.953], [0.56, 0.970], [0.61, 0.990]]) } else { vec![[0.0, 0.982], [0.54, 0.982]] };
            b.extend([[9.0, 0.982], [9.0, end], [0.0, end]]);
            Plan { arm: Some(match cut { "short_sleeve" => 0.26, "short_rash" => 0.34, "short_wetsuit" => 0.36, _ => 0.955 }), ..two(o, b) }
        }
        _ => Plan::default(),
    };
    // What goes round hips and legs.
    let waist = |front: f64, side: f64, back: f64| ([[0.0, front], [0.30, front + 0.001], [0.62, mix(front, side, 0.45)], [0.90, side], [1.20, side]], [[0.0, back], [0.35, back], [0.65, mix(back, side, 0.4)], [0.90, side], [1.20, side]]);
    let lower = |(front, back): ([[f64; 2]; 5], [[f64; 2]; 5]), legs: f64| brief(&front, &back, legs);
    let legged = |(front, back): ([[f64; 2]; 5], [[f64; 2]; 5]), hem: f64| {
        let one = |w: &[[f64; 2]]| { let mut o = soft(w); o.extend([[2.3, w[4][1]], [2.3, hem], [0.0, hem]]); o };
        [one(&front), one(&back)]
    };
    let hips = match cut {
        "sport" | "strapless" | "one_shoulder" | "halter" | "skirted" => Some(lower(waist(0.20, 0.20, 0.20), 0.062)),
        "classic" | "frill" | "bow_bottom" | "fringe_bottom" | "belted" | "sarong" | "skirt_bottom" | "tiers" | "pleated" => Some(lower(waist(0.084, 0.094, 0.098), 0.052)),
        "ruched" | "drawstring" => Some(lower(waist(0.098, 0.106, 0.110), 0.052)),
        "string_bottom" => {
            let [mut f, mut b] = lower(waist(0.068, 0.080, 0.086), 0.062);
            // Cords go on from here.
            for (o, at) in [(&mut f, 0.66), (&mut b, 0.84)] { o.iter_mut().for_each(|q| q[0] = q[0].min(at)) }
            Some([f, b])
        }
        "side_tie" => {
            let [mut f, mut b] = lower(waist(0.080, 0.090, 0.094), 0.050);
            for (o, at) in [(&mut f, 0.82), (&mut b, 0.93)] { o.iter_mut().for_each(|q| q[0] = q[0].min(at)) }
            Some([f, b])
        }
        "rings" => {
            // The rings lie in a gap beside the hip bones.
            p.open[0].push(vec![[0.70, 10.20], [0.90, 10.20], [0.90, 10.02], [0.70, 10.02]]);
            Some(lower(waist(0.082, 0.092, 0.096), 0.050))
        }
        "high" => Some(lower(waist(0.160, 0.166, 0.168), 0.056)),
        "wrap_bottom" => Some(brief(&[[0.0, 0.112], [0.25, 0.128], [0.52, 0.148], [0.80, 0.160], [1.20, 0.162]], &waist(0.160, 0.162, 0.164).1, 0.058)),
        "brief" => Some(lower(waist(0.082, 0.090, 0.094), 0.046)),
        "shorty" => Some(legged(waist(0.098, 0.106, 0.110), -0.022)),
        "runner" => Some(legged(waist(0.100, 0.108, 0.112), -0.040)),
        "boxer" => Some(legged(waist(0.086, 0.092, 0.096), -0.052)),
        "bike" => Some(legged(waist(0.150, 0.156, 0.158), -0.140)),
        "jammer" => Some(legged(waist(0.100, 0.106, 0.110), -0.200)),
        _ => None,
    };
    if let Some([f, b]) = hips {
        // Marked, so that they are measured from the crotch.
        let mark = |o: Line| o.into_iter().map(|q| [q[0], q[1] + 10.0]).collect();
        p.faces[0].push(mark(f));
        p.faces[1].push(mark(b));
    }
    // The bust of a man needs no shaping, his shoulders more room.
    if male {
        for b in p.bands.iter_mut().flatten() { b.1 *= 0.8 }
    }
    p
}

/// The cut of a suit on one body: how far inside its edge a place of the skin lies, in metres.
pub struct Fit<'a> {
    tailor: &'a Tailor<'a>,
    faces: [Vec<Outline>; 2],
    open: [Vec<Outline>; 2],
    bands: [Vec<(Line, f64)>; 2],
    arm: Option<f64>,
    skew: bool,
    form: crate::body::Form,
    low: f64,
    /// Lowest place it covers, as a share of the height.
    pub end: f64,
    /// Whether it goes up round the neck.
    high: bool,
    /// Two cups that nothing but cords holds together, and where a cup ends towards the arm: a straight cut from
    /// its tip to the side, by a place on it and the way to the inside.
    cups: Option<[Vec3; 2]>,
    /// How the cloth lies round the trunk once it is pulled on, and how hard it presses there.
    pub sheet: Option<Arc<(Cover, Cover)>>,
}

/// Distance to a line of places, in the unit they are in.
fn beside(line: &[[f64; 2]], q: [f64; 2]) -> f64 {
    line.windows(2).fold(f64::MAX, |far, w| {
        let (d, e) = ([w[1][0] - w[0][0], w[1][1] - w[0][1]], [q[0] - w[0][0], q[1] - w[0][1]]);
        let t = ((d[0] * e[0] + d[1] * e[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-12)).clamp(0.0, 1.0);
        far.min((e[0] - t * d[0]).hypot(e[1] - t * d[1]))
    })
}

impl Fit<'_> {
    pub(super) fn low(&self) -> f64 { self.low }

    fn metre(&self) -> f64 { self.tailor.fig.y(1.0) - self.tailor.fig.y(0.0) }

    /// Pulls the cloth over the trunk: how it lies comes from its own pull and from what stands out below.
    fn pull(&mut self, cut: &str) {
        type Pulled = ((crate::body::Shape, String, Option<Swim>), Arc<(Cover, Cover)>);
        // It is asked for by everything that has to do with one suit: the last few are kept.
        thread_local! { static LAST: std::cell::RefCell<Vec<Pulled>> = const { std::cell::RefCell::new(Vec::new()) } }
        let f = self.tailor.fig;
        let key = (f.shape.clone(), cut.to_string(), self.tailor.outfit.swim.filter(|_| cut == "deep").map(|s| Swim { color: [0.0; 3], trim: [0.0; 3], ink: None, weave: Weave::Plain, ..s }));
        let known = LAST.with_borrow(|l| l.iter().find(|e| e.0 == key).map(|e| e.1.clone()));
        self.sheet = Some(known.unwrap_or_else(|| {
            let s = f.skinned();
            let sides: &[f64] = if self.skew { &[1.0, -1.0] } else { &[1.0] };
            let low = f.y(self.low + 0.004);
            let (sheet, press) = s.skin.stretched(|a, y| {
                if y < low || y > f.y(0.945) { return false }
                let p = s.skin.at(a, y);
                sides.iter().any(|q| self.at(p.x * q, f.share(y), p.z, -1.0) > -0.0055)
            }, [1.0, 1.15], OFF);
            // It presses evenly over a finger's breadth.
            let new = Arc::new((sheet, press.even(6, [low, f.y(0.945)])));
            LAST.with_borrow_mut(|l| { if l.len() > 5 { l.remove(0); } l.push((key, new.clone())) });
            new
        }));
    }

    /// How far the cloth stands off the skin at a place of the trunk.
    fn gap(&self, p: Vec3) -> f64 {
        let Some(sheet) = self.sheet.as_ref().map(|s| &s.0) else { return 0.0 };
        let s = self.tailor.fig.skinned();
        let a = s.skin.way(v(p.x.abs(), p.y, p.z));
        sheet.far(a, p.y) - s.skin.far(a, p.y) - OFF
    }

    /// Front and back meet at the side, where the seam is.
    pub(super) fn mid(&self, share: f64, arm: f64) -> f64 {
        let (f, joint) = (self.tailor.fig, self.tailor.fig.shoulder());
        if arm > 0.0 { return joint.z }
        let [_, _, z0, z1, _] = lookup(&self.form.0, f.y(share.clamp(self.low + 0.03, 0.90)));
        let trunk = mix(0.5 * (z0 + z1), joint.z, ramp(0.84, 0.92, share));
        if share > self.low + 0.03 { return trunk }
        let leg = |k: f64| f.leg(f.y(share), k, 0.0).z;
        mix(trunk, 0.5 * (leg(3.0) + leg(11.0)), ramp(self.low + 0.03, self.low - 0.03, share))
    }

    /// Above zero inside. `side` is -1 for the right half of the body.
    pub fn far(&self, p: &Point, side: f64) -> f64 { self.at(p.at.x * side, p.share, p.at.z, p.arm) }

    pub fn at(&self, x: f64, share: f64, z: f64, arm: f64) -> f64 { self.read(x, share, z, arm, false) }

    /// `bare` leaves the straps out.
    fn read(&self, x: f64, share: f64, z: f64, arm: f64, bare: bool) -> f64 {
        let f = self.tailor.fig;
        let q = [if self.skew { x } else { x.abs() }, f.y(share)];

        let one = |k: usize| {
            let mut d = self.faces[k].iter().map(|o| o.inside(q)).fold(-0.08, f64::max);
            if !bare { for (b, wide) in &self.bands[k] { d = d.max(wide - beside(b, q)) } }
            for o in &self.open[k] { d = d.min(-o.inside(q)) }
            d
        };
        let mut d = match self.cups {
            Some([on, to]) => {
                // Where two edges meet the corner is a little round.
                let (a, b) = (one(0), (v(q[0], q[1], z) - on).dot(to));
                let near = (0.5 + 0.5 * (b - a) / 0.012).clamp(0.0, 1.0);
                mix(b, a, near) - 0.012 * near * (1.0 - near)
            }
            None => mix(one(0), one(1), ramp(0.022, -0.022, z - self.mid(share, arm))),
        };
        if let Some(end) = self.arm { d = d.min((end - arm) * f.arm_length()) } else if arm > 0.30 { d = -0.05 }
        // What the line just misses lies on it, or scraps as thin as a hair would be left.
        if d.abs() < 0.0008 { 0.0 } else { d }
    }
}

impl<'a> Tailor<'a> {
    /// Where the legs part, as a share of the height, and how wide the hips are.
    pub(super) fn hips(&self, net: &crate::body::Net) -> [f64; 2] {
        let low = net.pos.iter().zip(&net.share).filter(|(p, _)| p.x == 0.0).map(|(_, s)| *s).fold(f64::MAX, f64::min);
        [low, net.pos.iter().zip(&net.share).filter(|(_, s)| (low..low + 0.10).contains(*s)).map(|(p, _)| p.x).fold(0.0, f64::max)]
    }

    pub(super) fn fit(&'a self, cut: &str) -> Fit<'a> {
        let f = self.fig;
        let joint = f.shoulder();
        let [low, hip] = self.hips(&self.net());
        let mut fit = Fit { tailor: self, faces: Default::default(), open: Default::default(), bands: Default::default(), arm: None, skew: false, form: f.torso(0.0), low, end: low, high: COLLARED.contains(&cut), cups: None, sheet: None };
        if let "triangle" | "crochet" | "string" = cut {
            let s = f.skinned();
            let string = f64::from(u8::from(cut == "string"));
            // The tip above, the end of the hem at the side below.
            let (y, goal) = (f.y(mix(0.888, 0.884, string)), mix(0.575, 0.545, string) * joint.x);
            let (mut a, mut b) = (0.0, 0.5 * std::f64::consts::PI);
            for _ in 0..24 { let m = 0.5 * (a + b); if s.skin.at(m, y).x < goal { a = m } else { b = m } }
            let tip = s.skin.at(a, y);
            let end = s.skin.at(mix(1.44, 1.26, string), f.y(0.797));
            let out = v(0.80, 0.10, 0.60);
            let to = (tip - end).cross(out).normalized();
            // The inside is where the middle of the chest is.
            let chest = v(0.0, f.y(0.840), s.skin.at(0.0, f.y(0.840)).z);
            fit.cups = Some([tip, if (chest - tip).dot(to) < 0.0 { to * -1.0 } else { to }]);
        }
        if cut == "deep" {
            if let Some(s) = &self.outfit.swim {
                let [front, back, window] = self.deep(s, low, hip);
                (fit.faces, fit.end) = ([vec![front], vec![back]], low - 0.004);
                if s.window { fit.open[0].push(window) }
            }
            fit.pull(cut);
            return fit;
        }
        let p = plan(cut, f.male > 0.5);
        let to = |q: &[f64; 2]| if q[1] > 5.0 { [q[0] * hip, f.y(low + q[1] - 10.0)] } else { [q[0] * joint.x, f.y(q[1])] };
        let lines = |all: &[Vec<Line>; 2]| all.each_ref().map(|v| v.iter().filter(|o| !o.is_empty()).map(|o| {
            let hips = o[0][1] > 5.0;
            let o: Line = o.iter().map(to).collect();
            // What does not reach the middle is there on both sides.
            if p.skew && !hips { Outline::whole(o) } else if o[0][0] > 0.0 { Outline::whole(o) } else { Outline::new(&o) }
        }).collect::<Vec<_>>());
        (fit.faces, fit.open, fit.arm, fit.skew) = (lines(&p.faces), lines(&p.open), p.arm, p.skew);
        fit.bands = p.bands.each_ref().map(|v| v.iter().map(|(l, w)| (l.iter().map(to).collect(), w * joint.x)).collect());
        fit.end = p.faces.iter().flatten().flatten().map(|q| if q[1] > 5.0 { low + q[1] - 10.0 } else { q[1] }).fold(f64::MAX, f64::min);
        if !cut.is_empty() { fit.pull(cut) }
        fit
    }

    /// How hard what is worn close presses at a place, 0 where it is free of the skin to 1, and how far
    /// off it lies there, in metres.
    pub fn pressed(&self, fits: &[Fit], p: Vec3) -> [f64; 2] {
        let f = self.fig;
        let s = f.skinned();
        let a = s.skin.way(v(p.x.abs(), p.y, p.z));
        let share = f.share(p.y);
        fits.iter().filter_map(|k| k.sheet.as_ref().map(|s| (k, s))).filter(|(k, _)| share > k.end - 0.02).map(|(k, s)| (k, &s.0, &s.1)).map(|(k, sheet, press)| {
            if share < k.low + 0.045 || share > 0.80 && p.x.abs() > f.shoulder().x * 1.08 { return [0.30, OFF] }
            [(press.far(a, p.y) / 62.0).min(1.0).powf(0.7), sheet.far(a, p.y) - s.skin.far(a, p.y)]
        }).fold([0.0, 0.0], |a, b| [a[0].max(b[0]), a[1].max(b[1])])
    }

    /// Everything worn on the skin, with what it is.
    fn worn_close(&self) -> Vec<Suit> {
        let o = self.outfit;
        if !self.fig.whole() { return Vec::new() }
        o.swim.iter().map(|s| Suit { cut: "deep", color: s.color, trim: s.trim, weave: s.weave, ink: s.ink, fabric: Fabric::Lycra }).chain(o.suits.iter().flatten().copied()).collect()
    }

    pub fn fits(&'a self) -> Vec<Fit<'a>> {
        self.worn_close().iter().map(|s| self.fit(s.cut)).collect()
    }

    /// Whether a place of the skin lies a finger's breadth inside a suit. It goes then: nothing can
    /// come through.
    pub fn suited(&self, fits: &[Fit], p: Vec3) -> bool {
        let f = self.fig;
        let (share, arm) = (f.share(p.y), (p.x.abs() - f.shoulder().x) / f.arm_length());
        // Only one half of the skin is asked for: what goes there has to be covered on both sides. The
        // neck of the head goes on where that of the body ends.
        let arm = if share > 0.80 { arm } else { -1.0 };
        (share < if fits.iter().any(|k| k.high) { 0.950 } else { 0.935 } || arm > 0.10) && [1.0, -1.0].iter().all(|side| fits.iter().any(|k| k.at(p.x * side, share, p.z, arm) > 0.018 && (arm > 0.0 || share < k.low + 0.05 || k.gap(p) < 0.008)))
    }

    /// How far inside a suit a place of the skin lies, in metres; nothing where none is worn.
    pub fn under_suits(&self, fits: &[Fit], p: Vec3) -> f64 {
        let f = self.fig;
        let (share, arm) = (f.share(p.y), (p.x.abs() - f.shoulder().x) / f.arm_length());
        fits.iter().map(|k| k.at(p.x, share, p.z, if share > 0.80 { arm } else { -1.0 })).fold(0.0, f64::max)
    }

    pub(super) fn suits(&self, out: &mut Vec<Piece>) {
        for s in self.worn_close() {
            let name = if one_piece(s.cut) { "swimsuit" } else if BOTTOMS.contains(&s.cut) || TRUNKS.contains(&s.cut) { "swim_bottom" } else { "swim_top" };
            out.push(self.suit(&s, name));
            self.sew_on(&s, out);
        }
    }

    /// A suit cut, laid out and painted.
    fn suit(&self, s: &Suit, name: &'static str) -> Piece {
        let f = self.fig;
        let joint = f.shoulder();
        let fit = self.fit(s.cut);
        let (low, arms) = (fit.low, fit.arm.map_or(0.30, |a| a + 0.16));
        let thick = matches!(s.fabric, Fabric::Neoprene);
        let net = self.net();
        let mut m = Cloth::new(&net, |p| p.share > fit.end - 0.060 && p.arm < arms);
        // Over the chest cloth lies evenly, whatever the net of the skin under it is like.
        let chest = |p: &Point| ramp(1.95, 1.60, p.way) * ramp(0.735, 0.765, p.share) * ramp(0.930, 0.905, p.share) * ramp(-0.01, -0.09, p.arm);
        m.untie(f.g(0.0150), |p| chest(p) > 0.05);
        m.denser(|_| true);
        m.spread(50, chest);
        // Stretched from leg to leg and from the belly down, and across the seat, it follows no fold.
        m.iron(30, |p| {
            let x = p.skin.x / joint.x;
            0.9 * ramp(low - 0.035, low - 0.010, p.share) * ramp(low + 0.135, low + 0.095, p.share) * ramp(0.95, 0.60, x) * if p.skin.z > fit.mid(p.share, p.arm) { ramp(-0.02, 0.01, p.skin.z) } else { ramp(0.55, 0.30, x) }
        });
        let sheet = &fit.sheet.as_ref().expect("pulled on").0;
        let round = f.skinned();
        let skin = &round.skin;
        // On the trunk it lies as it was pulled over it, on limbs and shoulders on the skin. Below the band of a skirt
        // nothing is seen of it, and it leaves the room to that.
        let under = matches!(s.cut, "skirt_bottom" | "pleated" | "tiers" | "sarong" | "skirted" | "burkini");
        let band = self.band();
        // Nor is it under a dress or a shirt: spanning the hollow of a back it would come through them.
        let o = self.outfit;
        let hem = if o.top == Top::None { f64::MAX } else { self.cut().hem };
        let below = matches!(o.bottom, Bottom::Skirt | Bottom::Sarong | Bottom::Shorts | Bottom::Pants);
        let hid = |share: f64| (if hem < 1.0 { ramp(hem - 0.004, hem + 0.024, share) } else { 0.0 }).max(if under || below { ramp(band + 0.028, band - 0.004, share) } else { 0.0 });
        let trunk = |p: &Point| {
            let x = p.skin.x / joint.x;
            // Down to where the legs part it spans the front, as far as it is the outside of the body.
            let out = p.skin.x.far(p.skin.z - sheet.middle()) / skin.far(skin.way(p.skin), p.skin.y).max(1e-6);
            let from = mix(0.030, 0.006, ramp(0.86, 0.97, out));
            (1.0 - hid(p.share)) * ramp(low + from, low + from + 0.030, p.share) * (1.0 - (ramp(0.58, 0.88, x) * ramp(0.862, 0.900, p.share)).max(ramp(0.905, 0.940, p.share))) * ramp(0.02, -0.06, p.arm)
        };
        m.shape(|p| {
            let on = v(p.skin.x, p.skin.y, if p.skin.z > 0.0 { p.at.z.max(p.skin.z) } else { p.at.z.min(p.skin.z) });
            let own = trunk(p);
            if own <= 0.0 { return on }
            let y = f.y(p.share);
            on.lerp(sheet.at(sheet.way(p.skin), y), own)
        });
        if COLLARED.contains(&s.cut) {
            // From the chest to the neck it goes straight, over collar bones and what lies between them.
            m.iron(40, |p| 0.92 * ramp(0.905, 0.930, p.share) * ramp(0.75, 0.50, p.skin.x / joint.x) * ramp(-0.02, -0.09, p.arm));
        }
        // Panels: front and back meet at the sides, along the legs and the sleeves.
        // How far in front of that seam a point lies is kept: later it moves a little.
        for p in &mut m.points { p.leg = p.at.z - fit.mid(p.share, p.arm) }
        m.slice(|p| p.leg);
        if fit.arm.is_some() { m.slice(|p| p.arm) }
        let panel = |p: &[&Point]| {
            let n = p.len() as f64;
            let arm = p.iter().map(|p| p.arm).sum::<f64>() / n > 0.0 && fit.arm.is_some();
            let front = p.iter().map(|p| p.leg).sum::<f64>() > 0.0;
            2 * usize::from(arm) + usize::from(!front)
        };
        m.flatten(panel, |k, p| if k < 2 {
            let wide = (0.5 * (f.girth + joint.x)).max(p.at.x.abs() + 1e-6);
            [wide * (p.at.x / wide).clamp(-1.0, 1.0).asin(), p.at.y]
        } else { [p.at.x, p.at.y] });
        if COLLARED.contains(&s.cut) {
            // The skin of the body ends at the foot of the neck in a ragged line: cloth leaves it in an even
            // one below that, and goes on up from there.
            m.cut(|p| if p.arm < 0.2 { (neck_line(round_neck(f, p.at)) - p.share) * (f.y(1.0) - f.y(0.0)) } else { 1.0 });
            m.even_edge(12, |p| p.share > 0.925 && p.arm < 0.2 && p.skin.x > 0.0);
            let foot = m.edge(|p| p.share > 0.925 && p.arm < 0.2);
            let first = m.points.len();
            self.neck_up(&mut m);
            // No fold is left where the two meet on the shoulder.
            m.iron(24, |p| 0.85 * ramp(0.915, 0.940, p.share) * ramp(0.981, 0.972, p.share) * ramp(0.10, 0.02, p.arm));
            for i in first..m.points.len() {
                let below = if i < first + foot.len() { foot[i - first] as usize } else { i - foot.len() };
                let from = m.points[below].clone();
                let up = (m.points[i].at - from.at).len();
                let p = &mut m.points[i];
                p.flat = from.flat;
                p.flat.iter_mut().for_each(|q| q[1] += up);
                p.skin = from.skin + Vec3::Y * (p.at.y - from.at.y);
                // So far from any arm that whoever paints it knows it.
                p.arm = -10.0;
            }
        }
        // One half after the other: they need not be the same.
        let half = |side: f64| {
            let far = |p: &Point| fit.far(p, side);
            // Where the neck of the head begins the skin stands higher than the net it is cut from.
            let necked = COLLARED.contains(&s.cut) || matches!(s.cut, "wrap" | "halter" | "tied_dress");
            let mut m = m.clone();
            m.denser(|p| far(p).abs() < 0.012);
            m.cut(far);
            for p in &mut m.points { p.deep = far(p) }
            m.even_edge(6, |p| p.skin.x > 0.002);
            // In front of the armpit is a hollow, and an edge that followed it would lie in a wave.
            let hollow = |p: &Point| ramp(0.76, 0.86, p.skin.x / joint.x) * ramp(0.835, 0.850, p.share) * ramp(0.915, 0.895, p.share) * ramp(0.08, 0.04, p.arm) * ramp(-0.010, 0.005, p.skin.z);
            m.taut(90, hollow);
            m.deepen(|p| ramp(0.44, 0.56, p.skin.x / joint.x) * ramp(0.800, 0.825, p.share) * ramp(0.945, 0.925, p.share) * ramp(0.08, 0.04, p.arm));
            m.follow(&net, |p| if p.arm < -5.0 { 0.0 } else { ramp(0.55, 0.72, p.skin.x / joint.x) * ramp(0.790, 0.815, p.share) });
            // What is worn above lies over what is worn below, and an edge a little higher than the rest.
            let over = if name == "swim_top" && fit.end < 0.76 { if matches!(self.outfit.bottom, Bottom::Skirt | Bottom::Sarong) { 0.0105 } else { 0.0042 } } else { 0.0 };

            m.raise_as(|p| (if thick { 0.0046 } else { mix(OFF, OFF.min(0.0014), hid(p.share)) }) * (1.0 - trunk(p)) + if thick { 0.0016 } else { 0.0 } + over * ramp(0.79, 0.74, p.share) + 0.0010 * ramp(0.012, 0.0, p.deep) + if necked { 0.0065 * if p.arm < -5.0 { ramp(0.976, 0.955, p.share) } else { 1.0 } * ramp(0.926, 0.952, p.share) * ramp(0.95, 0.60, p.skin.x / joint.x) } else { 0.0 });
            m.hem(if thick { 0.0030 } else { THICK }, |p| if p.share < low + 0.020 && p.share > low - 0.010 && p.skin.x < 0.02 { 0.0010 } else { 0.0035 });
            let kind = |p: &[&Point], lining: bool| panel(p) as u8 + if lining { 8 } else { 0 };
            let told = |uv: &dyn Fn(u8, &Point) -> [f64; 2]| m.mesh(kind, |k, p| uv(k, p).map(|v| v as f32));
            let mesh = told(&|k, p| p.flat[usize::from(k % 8)]);
            // Where a collar begins is seen by its place: a line round the foot of the neck.
            let collar = |p: &Point| {
                if !COLLARED.contains(&s.cut) || p.arm > 0.10 || p.share < 0.925 { return p.arm }
                let up = f.share(p.at.y) - neck_line(round_neck(f, p.at)) - 0.0035;
                if p.arm > 0.02 && up < 0.0 { p.arm } else { (-5.0 - 260.0 * up).clamp(-10.0, -0.05) }
            };
            let more = [told(&|_, p| [p.deep, p.share]).uv, told(&|_, p| [p.skin.x * side / joint.x, collar(p)]).uv, told(&|_, p| [{ let z = p.leg; if p.arm > 0.0 || p.skin.x < 0.5 * joint.x || (p.share < low && p.skin.x < f.leg(f.y(p.share), 3.0, 0.0).x) { if z < 0.0 { -0.5 } else { 0.5 } } else { z } }, 0.0]).uv, told(&|k, p| [f64::from(k), if fit.bands[0].is_empty() { 1.0 } else { fit.read(p.at.x * side, p.share, p.at.z, p.arm, true) }]).uv];
            (mesh, more)
        };
        let (left, a) = half(1.0);
        let (right, b) = if fit.skew { half(-1.0) } else { (left.clone(), a.clone()) };
        // How the panels lie side by side in the picture.
        let mut room = [[f64::MAX, f64::MIN, f64::MAX, f64::MIN]; PANELS];
        for (m, a) in [(&left, &a), (&right, &b)] {
            for (uv, k) in m.uv.iter().zip(&a[3]) {
                let r = &mut room[k[0] as usize % 8];
                let q = uv.map(f64::from);
                *r = [r[0].min(q[0]), r[1].max(q[0]), r[2].min(q[1]), r[3].max(q[1])];
            }
        }
        const GAP: f64 = 0.012;
        let trunk = room[..2].iter().filter(|r| r[1] > r[0]);
        let high = trunk.clone().map(|r| r[3]).fold(f64::MIN, f64::max);
        let deep = trunk.clone().map(|r| r[2]).fold(f64::MAX, f64::min);
        let mut at = GAP;
        // Where the middle, or the inner end, of each panel lies, for the left and the right half.
        let mut place = [[[0.0, 0.0]; 2]; PANELS];
        for k in 0..2 {
            if room[k][1] > room[k][0] {
                at += room[k][1];
                place[k] = [[at, GAP - deep]; 2];
                at += room[k][1] + GAP;
            }
        }
        let mut tall = high - deep + 2.0 * GAP;
        if fit.arm.is_some() {
            // Sleeves in two rows beside them, each row with both sides one after the other.
            let wide = (2..4).map(|k| room[k][1] - room[k][0]).fold(0.0, f64::max);
            for k in 2..4 {
                let up = (k - 2) as f64 * (room[2][3] - room[2][2] + GAP) + GAP - room[k][2];
                place[k] = [[at - room[k][0], up], [at + wide + GAP + room[k][1], up]];
                tall = tall.max(up + room[k][3] + GAP);
            }
            at += 2.0 * (wide + GAP);
        }
        let size = [at, tall];
        let put = |m: &mut Mesh, a: &[Vec<[f32; 2]>; 4], side: usize| {
            for (uv, k) in m.uv.iter_mut().zip(&a[3]) {
                let [x, y] = place[k[0] as usize % 8][side];
                let q = uv.map(f64::from);
                *uv = [((x + if side == 0 { q[0] } else { -q[0] }) / size[0]) as f32, ((y + q[1]) / size[1]) as f32];
            }
        };
        let cloth: [Vec<[f32; 2]>; 2] = [left.uv.clone(), right.uv.clone()];
        let (mut left, mut right) = (left, right);
        put(&mut left, &a, 0);
        put(&mut right, &b, 1);
        let first = left.pos.len();
        let mesh = self.halves(left, right);
        // Every corner knows what it shows.
        let spots: Vec<(Spot, bool)> = [(&a, &cloth[0], 1.0, 1.0), (&b, &cloth[1], if fit.skew { 1.0 } else { -1.0 }, -1.0)].into_iter().flat_map(|(a, cloth, mirror, side)| (0..a[0].len()).map(move |i| {
            let k = a[3][i][0] as usize;
            let q = cloth[i].map(f64::from);
            let shift = [0.0, 0.37, 0.71, 1.13][k % 8];
            (Spot { d: f64::from(a[0][i][0]), strap: false, side: f64::from(a[2][i][0]), share: f64::from(a[0][i][1]), x: f64::from(a[1][i][0]) * mirror, arm: f64::from(a[1][i][1]), behind: k % 2 == 1, q: [q[0] * side + shift, q[1]] }, k >= 8)
        })).collect();
        debug_assert_eq!(first, a[0].len());
        let bare: Vec<f64> = a[3].iter().chain(&b[3]).map(|v| f64::from(v[1])).collect();
        let tris: Vec<[u32; 3]> = mesh.triangles().filter(|t| t.iter().all(|i| !spots[*i as usize].1)).collect();
        let flat = Flat { fabric: s.fabric, size, lay: Lay::Whole };
        let dots = |metres: f64| ((metres / 0.00065) as usize).next_power_of_two().clamp(256, 2048);
        let places: Vec<[[f32; 2]; 3]> = tris.iter().map(|t| t.map(|i| mesh.uv[i as usize])).collect();
        let ground = if crate::paint::raised() { [0.5; 3] } else { s.color };
        let mut image = Image::cover(dots(size[0]), dots(size[1]), ground, &places, |n, k, _| {
            let t = tris[n].map(|i| spots[i as usize].0);
            let sum = |g: &dyn Fn(&Spot) -> f64| (0..3).map(|i| k[i] * g(&t[i])).sum::<f64>();
            let strap = (0..3).map(|i| k[i] * bare[tris[n][i] as usize]).sum::<f64>() < 0.0;
            let at = Spot { d: sum(&|s| s.d), strap, side: sum(&|s| s.side), share: sum(&|s| s.share), x: sum(&|s| s.x), arm: sum(&|s| s.arm), behind: t[0].behind, q: [sum(&|s| s.q[0]), sum(&|s| s.q[1])] };
            flat.fabric.on(self.suit_paint(s, &fit, at))
        });
        image.laid = Some(flat.told());
        Piece { name, mesh, image, double_sided: true }
    }

    /// From an even line at the foot of the neck up round it: it leaves as the cloth arrives and ends upright.
    fn neck_up(&self, m: &mut Cloth) {
        const STEPS: usize = 8;
        let f = self.fig;
        let [neck, chest] = ["neck", "upperChest"].map(|n| self.bones.iter().position(|b| b.name == n).expect("known bone") as u8);
        let mut row = m.edge(|p| p.share > 0.925 && p.arm < 0.2);
        for _ in 0..12 {
            let old: Vec<Vec3> = row.iter().map(|i| m.points[*i as usize].at).collect();
            for i in 1..row.len().max(2) - 1 { m.points[row[i] as usize].at = old[i] * 0.5 + (old[i - 1] + old[i + 1]) * 0.25 }
        }
        let foot: Vec<Point> = row.iter().map(|i| m.points[*i as usize].clone()).collect();
        // Its points follow each other round the neck as they do along that line, never one over another.
        let mut far = vec![0.0];
        for w in foot.windows(2) { far.push(far[far.len() - 1] + (w[1].at - w[0].at).len()) }
        let long = far[far.len() - 1].max(1e-6);
        let mut come = m.arrives(&row);
        for _ in 0..6 {
            let old = come.clone();
            for i in 1..come.len().max(2) - 1 { come[i] = (old[i] * 0.5 + (old[i - 1] + old[i + 1]) * 0.25).normalized() }
        }
        // A man's neck is thicker than the form under his shirts.
        let form = f.torso(0.0035 + 0.0055 * f.male);
        let ends: Vec<Vec3> = foot.iter().zip(&far).map(|(p, far)| {
            let goal = mix(round_neck(f, p.at), std::f64::consts::PI * far / long, 0.75);
            let y = f.y(COLLAR + 0.005 * goal.sin().powi(2) + 0.003 * (0.5 - 0.5 * goal.cos()));
            let (mut a, mut b) = (0.0, std::f64::consts::PI);
            for _ in 0..24 { let m = 0.5 * (a + b); if round_neck(f, form.at(m, y)) < goal { a = m } else { b = m } }
            if p.at.x == 0.0 { let q = form.at(goal, y); v(0.0, q.y, q.z) } else { form.at(0.5 * (a + b), y) }
        }).collect();
        for k in 1..=STEPS {
            let t = k as f64 / STEPS as f64;
            let (t2, t3) = (t * t, t * t * t);
            let next = foot.iter().zip(&come).zip(&ends).map(|((p, d), q)| {
                let far = (*q - p.at).len();
                let at = p.at * (2.0 * t3 - 3.0 * t2 + 1.0) + *d * (far * (t3 - 2.0 * t2 + t)) + *q * (3.0 * t2 - 2.0 * t3) + Vec3::Y * (far * (t3 - t2));
                let at = if p.at.x == 0.0 { v(0.0, at.y, at.z) } else { at };
                // At the foot it goes with the shoulders, above with the neck.
                let own = ramp(0.0, 0.75, t);
                let mut p = Point { at, skin: at, share: mix(p.share, COLLAR, t), ..p.clone() };
                p.pull.iter_mut().for_each(|e| e.1 *= 1.0 - own);
                p.pull.extend([(neck, 0.90 * own), (chest, 0.10 * own)]);
                p.gather();
                p
            }).collect();
            row = m.grow(&row, next);
        }
    }

    /// The colour of a place: the print, what is set off from it, the edges and the threads that hold them.
    fn suit_paint(&self, s: &Suit, fit: &Fit, at: Spot) -> Rgb {
        let ink = s.ink.unwrap_or(weave::ink_for(s.weave, s.color));
        let mut p = if s.weave == Weave::Plain { s.color } else { weave::woven(s.weave, at.q, s.color, ink) };
        let net = (s.fabric == Fabric::Crochet).then(|| edge(weave::crocheted(at.q), 0.0008));
        // Lined with cloth a shade darker.
        if let Some(k) = net { p = mix3(super::times(p, 0.80), p, k) }
        let line = |p: Rgb, d: f64, c: Rgb| mix3(p, c, edge(d, 0.0008));
        let plain = s.trim == s.color || (at.share < 0.735 && matches!(s.cut, "skirt_bottom" | "pleated" | "tiers" | "sarong" | "skirted"));
        // Where the sleeve begins: in front of the shoulder, and further out under the arm.
        let sleeve = 0.4 * (at.arm + 0.02 - 0.12 * ramp(0.892, 0.858, at.share));
        // What is of the second colour.
        match s.cut {
            "sport" if at.share < 0.80 => p = line(p, (at.side - 0.016).abs() - 0.0032, if plain { [1.0; 3] } else { s.trim }),
            "long_rash" => {
                let yoke = at.share - (0.872 + 0.010 * (at.x * 1.6).cos());
                p = line(p, -(yoke * fit.metre()).max(sleeve), s.trim);
            }
            "short_rash" => p = line(line(p, -sleeve, s.trim), 0.008 - at.d.max(0.0) - 10.0 * ramp(0.70, 0.60, at.share), s.trim),
            "long_sleeve" | "short_sleeve" => p = line(p, -sleeve, s.trim),
            "long_wetsuit" | "short_wetsuit" => p = line(p, at.side.abs() + 0.002 - 0.032 * ramp(0.60, 0.70, at.share) * ramp(0.880, 0.800, at.share), s.trim),
            // The hood goes on over the shoulders; the legs are of its colour too.
            "burkini" => p = line(p, ((0.888 + 0.045 * at.x * at.x - at.share).max((at.arm + 0.02) * 0.4) * fit.metre()).min((at.share - fit.low + 0.012) * fit.metre()), s.trim),
            "boxer" | "jammer" => p = line(p, (at.side - 0.014).abs() - 0.0070, s.trim),
            _ => {}
        }
        // Folds of what is drawn together, a line where one side lies over the other, and seams.
        let hips = at.share - fit.low;
        let fold = |deep: f64, turns: f64| if crate::paint::raised() { 0.13 * deep * (turns * std::f64::consts::TAU).sin() } else { 0.0 };
        let lift = match s.cut {
            "ruched" => fold(ramp(0.050, 0.004, at.side.abs()), at.q[1] / 0.0105 + 0.4 * (at.q[0] * 60.0).sin()),
            "gathered" => fold(ramp(0.05, 0.35, at.x.abs()) * 0.6 + 0.4, at.q[0] / 0.0110 + 0.35 * (at.q[1] * 70.0).sin()),
            "strapless" if !at.behind => fold(ramp(0.45, 0.05, at.x.abs()) * ramp(0.78, 0.81, at.share), at.q[1] / 0.0095 + 6.0 * at.q[0]),
            "bandeau" | "ring" if !at.behind => fold(ramp(0.55, 0.05, at.x.abs()), at.q[1] / 0.0100 + 3.0 * at.q[0]),
            _ => net.map_or(0.0, |k| if crate::paint::raised() { 0.16 * (k - 0.5) } else { 0.0 }),
        };
        // Straps and a collar that stands up are of it too.
        if at.strap || at.arm < -5.0 { p = s.trim }
        if crate::paint::raised() { p = [0.5 + lift; 3] }
        // The edge is turned in and sewn down.
        let wide = if matches!(s.cut, "string" | "string_bottom") { 0.0034 } else { 0.0052 } * self.outfit.swim.filter(|_| s.cut == "deep").map_or(1.0, |s| s.cut.seam);
        if !plain && !at.strap && !matches!(s.cut, "long_rash" | "short_rash" | "long_wetsuit" | "short_wetsuit" | "burkini" | "boxer" | "jammer" | "long_sleeve" | "short_sleeve") { p = line(p, at.d - wide, s.trim) }
        let p = match s.cut {
            "tankini" => seam(p, (at.share - 0.797) * fit.metre(), at.q[0], true),
            "wrap_bottom" if !at.behind => seam(p, (hips - 0.116 + 0.052 * at.x) * fit.metre(), at.q[0], true),
            "wrap" if !at.behind && at.share < 0.90 => seam(p, (at.share - 0.828 - 0.075 * at.x) * fit.metre() * 0.8, at.q[0], true),
            "buttons" => seam(p, ((at.x.abs() - 0.42).abs() - 0.0) * 0.11, at.q[1], false),
            _ => p,
        };
        seam(p, at.d - wide - 0.0008, at.q[0] + at.q[1], true)
    }
}
