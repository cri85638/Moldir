//! A face after a picture. What was seen comes as labels on a net over the face: skin, white,
//! coloured, dark, brow, hair; with the outline of the jaw and a few places. Here those measures of
//! our own type of face are searched whose drawing covers it best. Every try is a face as it would
//! be built, within the limits all faces have, so what comes out is always one of ours.
//!
//! Lengths are in head heights from the tip of the chin, to the viewer's right and up, and at a
//! scale at which the eyes lie [`EYES`] over the chin, on the picture as on the model.

use crate::mesh::Far;
use crate::bend::{Bend, Limit};
use crate::character::Character;
use crate::eyes::{self, eye, BrowCut, Gaze, IrisBrush, Light, Pupil, Style, LIGHTS, PUPILS, STYLES};
use crate::head::{Expression, Face, Head, Relief};
use crate::lashes::{self, INKS};
use crate::mesh::{mix, Mesh};
use crate::paint::{hex, times, Rgb};
use crate::parts::base;
use sculta_core::math::Vec3;
use serde_json::{json, Value};

/// How high the eyes lie over the chin, on the picture and on the model.
pub const EYES: f64 = 0.395;

/// Labels and colours on a net of square cells, the first row on top.
struct Net {
    step: f64,
    left: f64,
    top: f64,
    wide: usize,
    cells: Vec<u8>,
    tones: Vec<Option<Rgb>>,
}

impl Net {
    fn at(&self, u: f64, v: f64) -> Option<usize> {
        let (i, j) = ((u - self.left) / self.step, (self.top - v) / self.step);
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.wide && (j as usize) < self.cells.len() / self.wide).then(|| j as usize * self.wide + i as usize)
    }

    fn label(&self, u: f64, v: f64) -> u8 {
        self.at(u, v).map_or(b'?', |k| self.cells[k])
    }
}

/// What was found on the picture.
struct Seen {
    who: String,
    turn: Option<f64>,
    net: Net,
    /// The middle of each iris, the one on the viewer's left first.
    eyes: [Option<[f64; 2]>; 2],
    /// Whether each eye is open and free of hair, 0 to 1.
    clear: [f64; 2],
    /// The outline of the lower face: place, weight, and whether hair hides what lies beyond.
    jaw: Vec<([f64; 2], f64, bool)>,
    /// The tip of the nose.
    nose: Option<[f64; 2]>,
    /// Both corners of the mouth and the height of its middle.
    mouth: Option<([f64; 2], [f64; 2], f64)>,
    marks: Vec<(String, Vec<[f64; 2]>)>,
}

fn num(v: &Value) -> Result<f64, String> {
    v.as_f64().filter(|x| x.is_finite() && x.abs() < 1e4).ok_or_else(|| format!("expected a number, got {v}"))
}

fn place(v: &Value) -> Result<[f64; 2], String> {
    Ok([num(&v[0])?, num(&v[1])?])
}

fn some<T>(v: &Value, f: impl Fn(&Value) -> Result<T, String>) -> Result<Option<T>, String> {
    if v.is_null() { Ok(None) } else { f(v).map(Some) }
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

impl Seen {
    fn read(text: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let n = &v["net"];
        let rows: Vec<&str> = list(&n["rows"]).iter().filter_map(Value::as_str).collect();
        let wide = rows.first().map_or(0, |r| r.len());
        if !(8..=600).contains(&wide) || !(8..=600).contains(&rows.len()) || rows.iter().any(|r| r.len() != wide || !r.is_ascii()) {
            return Err("net.rows takes 8 to 600 rows of equal length".into());
        }
        let step = num(&n["step"])?;
        if !(0.001..0.05).contains(&step) {
            return Err("net.step is outside 0.001..0.05".into());
        }
        let mut tones = Vec::new();
        for r in list(&n["tones"]).iter().filter_map(Value::as_str) {
            // Six digits a cell, or dots where no colour is told.
            if r.len() != 6 * wide || !r.is_ascii() {
                return Err("net.tones takes six digits for every cell".into());
            }
            tones.extend((0..wide).map(|i| u32::from_str_radix(&r[6 * i..6 * i + 6], 16).ok().map(hex)));
        }
        if !tones.is_empty() && tones.len() != wide * rows.len() {
            return Err("net.tones takes as many rows as net.rows".into());
        }
        let pair = |v: &Value| -> Result<[Option<[f64; 2]>; 2], String> { Ok([some(&v[0], place)?, some(&v[1], place)?]) };
        Ok(Self {
            who: v["who"].as_str().unwrap_or("girl").into(),
            turn: some(&v["turn"], num)?,
            net: Net { step, left: num(&n["left"])?, top: num(&n["top"])?, wide, cells: rows.concat().into_bytes(), tones },
            eyes: pair(&v["eyes"])?,
            clear: [v["clear"][0].as_f64().unwrap_or(1.0), v["clear"][1].as_f64().unwrap_or(1.0)],
            jaw: list(&v["jaw"]).iter().map(|p| Ok((place(p)?, p[2].as_f64().unwrap_or(1.0), p[3].as_f64().unwrap_or(0.0) > 0.5))).collect::<Result<_, String>>()?,
            nose: some(&v["nose"], place)?,
            mouth: some(&v["mouth"], |m| Ok((place(&m[0])?, place(&m[1])?, num(&m[2])?)))?,
            marks: list(&v["marks"]).iter().map(|m| Ok((m["color"].as_str().unwrap_or("#000000").to_string(), list(&m["points"]).iter().map(place).collect::<Result<_, String>>()?))).collect::<Result<_, String>>()?,
        })
    }
}

/// How a face shows on the picture: turned, and at the scale of its eyes and chin.
struct Sight<'a> {
    head: Head<'a>,
    bend: Bend,
    turn: (f64, f64),
    chin: [f64; 2],
    scale: f64,
    /// How far beside the marked chin of the picture its middle lies.
    aside: f64,
}

impl<'a> Sight<'a> {
    fn new(face: &'a Face, relief: &'a Relief, [turn, aside]: [f64; 2]) -> Self {
        let mut s = Self { head: Head { relief: Some(relief), ..Head::plain(face) }, bend: Bend::new(face), turn: turn.to_radians().sin_cos(), chin: [0.0; 2], scale: 1.0, aside: 0.0 };
        // The lowest place of the face is its chin.
        let tip = [0.0, 0.10, 0.22].map(|x| s.at(s.head.edge(x)));
        s.chin = [tip[0][0], tip.iter().map(|p| p[1]).fold(f64::MAX, f64::min)];
        let eyes = [1.0, -1.0].map(|side| s.at(s.head.iris_place(side, [0.0; 2]))[1]);
        s.scale = EYES / (0.5 * (eyes[0] + eyes[1])).max(0.05);
        s.aside = aside;
        s
    }

    /// Where a place of the head shows that is given on the plain one.
    fn at(&self, p: Vec3) -> [f64; 2] {
        let p = self.bend.skin(p);
        [(p.x * self.turn.1 + p.z * self.turn.0 - self.chin[0]) * self.scale + self.aside, (p.y - self.chin[1]) * self.scale]
    }

    /// The place on the plain face that shows at `to`, if the picture can show it.
    fn plain(&self, to: [f64; 2]) -> Option<[f64; 2]> {
        let mut q = [(to[0] - self.aside) / self.turn.1.max(0.4), to[1]];
        for _ in 0..40 {
            let p = self.at(self.head.on_face(q[0].clamp(-0.36, 0.36), q[1].clamp(-0.02, 0.76)));
            q[0] += 0.8 * (to[0] - p[0]);
            q[1] += 0.8 * (to[1] - p[1]);
        }
        let p = self.at(self.head.on_face(q[0], q[1]));
        (q[0].abs() < 0.33 && (p[0] - to[0]).far(p[1] - to[1]) < 0.006).then_some(q)
    }
}

/// Moves every number up and down by its step for as long as that helps, then by smaller steps.
fn search(x: &mut [f64], step: &[f64], rounds: usize, cost: &mut dyn FnMut(&[f64]) -> f64) -> f64 {
    let mut best = cost(x);
    let mut step = step.to_vec();
    for _ in 0..rounds {
        for _ in 0..8 {
            let before = best;
            for i in 0..x.len() {
                for _ in 0..2 {
                    let old = x[i];
                    x[i] += step[i];
                    let c = cost(x);
                    if c < best - 1e-9 {
                        best = c;
                        break;
                    }
                    x[i] = old;
                    // The other way next time.
                    step[i] = -step[i];
                }
            }
            if best > before - 1e-7 {
                break;
            }
        }
        step.iter_mut().for_each(|s| *s *= 0.5);
    }
    best
}

/// How far a measure is from where it rests, 1 at its limit.
fn way(x: f64, l: &Limit) -> f64 {
    if x > l.home { (x - l.home) / (l.high - l.home).max(1e-9) } else { (x - l.home) / (l.home - l.low).max(1e-9) }
}

// ---- the head ----

/// The front of the plain head from the edge of the jaw up, row by row from its middle to the side.
struct Shell(Vec<Vec<Vec3>>);

impl Shell {
    fn new(face: &Face) -> Self {
        let h = Head::plain(face);
        Self([4.0, 4.3, 4.7, 5.2, 5.8, 6.5, 7.3, 8.2, 9.2, 10.4].iter().map(|r| (0..=12).map(|i| h.shell(f64::from(i) / 12.0, *r)).collect()).collect())
    }

    /// Its lines as the picture shows them on one side of the face.
    fn lines(&self, s: &Sight, side: f64) -> Vec<[[f64; 2]; 2]> {
        let p: Vec<Vec<[f64; 2]>> = self.0.iter().map(|r| r.iter().map(|p| s.at(Vec3::new(p.x * side, p.y, p.z))).collect()).collect();
        let mut out = Vec::with_capacity(2 * p.len() * p[0].len());
        for j in 0..p.len() {
            for i in 0..p[0].len() {
                if i + 1 < p[0].len() {
                    out.push([p[j][i], p[j][i + 1]]);
                }
                if j + 1 < p.len() {
                    out.push([p[j][i], p[j + 1][i]]);
                }
            }
        }
        out
    }
}

/// How far out a set of lines reaches at a height, to the right (1) or to the left (-1).
fn reach(lines: &[[[f64; 2]; 2]], v: f64, side: f64) -> Option<f64> {
    lines
        .iter()
        .filter(|l| (l[0][1] <= v) != (l[1][1] <= v))
        .map(|l| mix(l[0][0], l[1][0], (v - l[0][1]) / (l[1][1] - l[0][1])) * side)
        .reduce(f64::max)
        .map(|u| u * side)
}

const HEAD_KEYS: [&str; 6] = ["width", "cheeks", "jaw", "chin", "point", "tip"];

fn with_head(face: &Face, x: &[f64]) -> Face {
    let mut f = *face;
    (f.width, f.cheeks, f.jaw, f.chin, f.point, f.tip) = (x[0], x[1], x[2], x[3], x[4], x[5]);
    (f.nose_y, f.mouth_y, f.mouth, f.eye_gap, f.eye_y) = (x[6], x[7], x[8], x[9], x[10]);
    f
}

/// Form of the head, places of nose, mouth and eyes, and how it is turned and set.
fn fit_head(seen: &Seen, face: &Face, relief: &Relief) -> (Face, [f64; 2]) {
    const ALL: usize = 11;
    let shell = Shell::new(&Face { kin: face.kin, ..Face::default() });
    let limits = face.limits();
    let l = |part: &str, key: &str| *limits.iter().find(|l| l.part == part && l.key == key).expect("limit");
    let of: Vec<Limit> = HEAD_KEYS.iter().map(|k| l("head", k)).chain([l("nose", "y"), l("mouth", "y"), l("mouth", "width"), l("eyes", "gap"), l("eyes", "y")]).collect();
    // After the measures how far aside the head lies, and at the end its turn.
    let start: Vec<f64> = of.iter().map(|l| l.home).chain([0.0]).collect();
    let step: Vec<f64> = of.iter().map(|l| 0.30 * (l.high - l.low)).chain([0.02]).collect();
    // A few far off places must not pull at all the others.
    let err = |d: f64, sigma: f64| { let q = (d / sigma).powi(2); q / (1.0 + q / 12.0) };
    let many = (seen.jaw.iter().map(|j| j.1).sum::<f64>() / 12.0).max(1.0);
    // The eye on the far side looks narrower.
    let seen_wide = match [0, 1].map(|k| if seen.clear[k] > 0.7 { opening(seen, k) } else { None }) { [Some(a), Some(b)] => Some((b / a).ln()), _ => None };
    let ends = { let h = Head { relief: Some(relief), ..Head::plain(face) }; [0.0, 0.5, 1.0].map(|t| { let [up, low] = h.lids(&Expression::CALM, t); let p = h.eye_at(1.0, [0.5 * (up[0] + low[0]), 0.5 * (up[1] + low[1])]); h.on_face(p[0], p[1]) }) };
    let cost = |x: &[f64], turn: f64, rough: bool| -> f64 {
        let tried = with_head(face, x);
        let f = if rough { tried.eased() } else { tried.settled() };
        let s = Sight::new(&f, relief, [turn, x[ALL]]);
        let mut c = err(x[ALL], 0.020);
        for (side, at) in [-1.0, 1.0].into_iter().zip(&seen.eyes) {
            if let Some(at) = at {
                // Eyes may look aside, so their irises say only roughly where they are.
                let p = s.at(s.head.iris_place(side, [0.0; 2]));
                c += 1.5 * err(p[0] - at[0], 0.014);
            }
        }
        if let Some(at) = seen.nose {
            let p = s.at(s.head.on_face(0.0, mix(0.243, 0.250, f.kin)));
            c += err(p[1] - at[1], 0.012) + 1.2 * err(p[0] - at[0], 0.016);
        }
        if let Some((a, b, v)) = seen.mouth {
            let (y, half) = s.head.mouth_place();
            let [q, m, r] = [-half, 0.0, half].map(|x| s.at(s.head.on_face(x, y)));
            // Smiles and open mouths are wider than a mouth at rest.
            c += err(m[1] - v, 0.010) + 0.5 * err(m[0] - 0.5 * (a[0] + b[0]), 0.020) + 0.7 * err((r[0] - q[0]) - (b[0] - a[0]), 0.030);
        }
        if let Some(seen) = seen_wide {
            let wide = |side: f64| { let u = ends.map(|p| s.at(Vec3::new(p.x * side, p.y, p.z))[0]); u.iter().copied().fold(f64::MIN, f64::max) - u.iter().copied().fold(f64::MAX, f64::min) };
            c += 0.8 * err((wide(1.0) / wide(-1.0).max(1e-3)).max(0.05).ln() - seen, 0.12);
        }
        let lines = [-1.0, 1.0].map(|side| shell.lines(&s, side));
        for (at, w, open) in &seen.jaw {
            let side = if at[0] < 0.0 { 0 } else { 1 };
            let sign = 2.0 * side as f64 - 1.0;
            if let Some(u) = reach(&lines[side], at[1], sign) {
                let d = (u - at[0]) * sign;
                // Behind hair the face may go on, but it is not narrower than what shows of it.
                c += w / many * if *open && d > 0.0 { 0.15 * err(d, 0.05) } else { err(d, 0.010) };
            }
        }
        c + 0.9 * x.iter().zip(&of).map(|(x, l)| way(*x, l).powi(2)).sum::<f64>()
    };
    let turns: Vec<f64> = seen.turn.map_or_else(|| (-9..=9).map(|k| 5.0 * f64::from(k)).collect(), |t| vec![t]);
    let mut best: Option<(f64, Vec<f64>, f64)> = None;
    for t in turns {
        let mut x = start.clone();
        let c = search(&mut x, &step, 2, &mut |x| cost(x, t, true)) + 0.02 * (t / 20.0).powi(2);
        if best.as_ref().is_none_or(|b| c < b.0) {
            best = Some((c, x, t));
        }
    }
    let (_, mut x, mut turn) = best.expect("a turn");
    if seen.turn.is_none() {
        x.push(turn);
        let mut steps: Vec<f64> = step.iter().map(|s| 0.5 * s).collect();
        steps.push(3.0);
        search(&mut x, &steps, 9, &mut |x| cost(&x[..=ALL], x[ALL + 1].clamp(-50.0, 50.0), false) + 0.02 * (x[ALL + 1] / 20.0).powi(2));
        turn = x.pop().unwrap_or(0.0).clamp(-50.0, 50.0);
    } else {
        let steps: Vec<f64> = step.iter().map(|s| 0.5 * s).collect();
        search(&mut x, &steps, 9, &mut |x| cost(x, turn, false));
    }
    (with_head(face, &x).settled(), [turn, x[ALL]])
}

// ---- the eyes ----

/// What a cell of a drawn eye is.
const SKIN: u8 = 0;
const WHITE: u8 = 1;
const IRIS: u8 = 2;
const LASH: u8 = 3;

/// The part of the net round one eye, enlarged or reduced until the eye has a size ours can have.
struct Window {
    side: f64,
    mid: [f64; 2],
    zoom: f64,
    /// How much taller it is taken than drawn.
    tall: f64,
    /// Corner on the upper left, from the middle.
    from: [f64; 2],
    wide: usize,
    high: usize,
    labels: Vec<u8>,
    weight: f64,
    /// How many cells of it belong to the eye.
    full: f64,
    /// The middle of its opening, if all of it shows.
    heart: Option<[f64; 2]>,
}

/// Cells an eye takes to its sides, over it and under it, in head heights.
const ROOM: [f64; 3] = [0.165, 0.130, 0.110];

impl Window {
    fn new(seen: &Seen, side: usize, zoom: f64, tall: f64) -> Option<Self> {
        let mid = seen.eyes[side].filter(|_| seen.clear[side] > 0.05)?;
        let step = seen.net.step;
        let (wide, high) = ((2.0 * ROOM[0] / step) as usize, ((ROOM[1] + ROOM[2]) / step) as usize);
        let from = [-ROOM[0], ROOM[1]];
        let labels: Vec<u8> = (0..wide * high)
            .map(|k| {
                let d = [from[0] + (0.5 + (k % wide) as f64) * step, from[1] - (0.5 + (k / wide) as f64) * step];
                seen.net.label(mid[0] + d[0] / zoom, mid[1] + d[1] / (zoom * tall))
            })
            .collect();
        let full = labels.iter().map(|l| match l { b'w' | b'c' | b'p' | b'l' => 1.0, b'd' => 0.6, _ => 0.0 }).sum::<f64>();
        let on: Vec<usize> = (0..labels.len()).filter(|k| matches!(labels[*k], b'w' | b'c' | b'p' | b'l')).collect();
        let sum = on.iter().fold([0.0; 2], |a, k| [a[0] + (0.5 + (k % wide) as f64) * step, a[1] - (0.5 + (k / wide) as f64) * step]);
        let heart = (seen.clear[side] > 0.93 && on.len() > 60).then(|| [0, 1].map(|k| mid[k] + from[k] + sum[k] / on.len() as f64));
        Some(Self { side: 2.0 * side as f64 - 1.0, mid, zoom, tall, from, wide, high, labels, weight: seen.clear[side], full: full.max(80.0), heart })
    }

    /// Paints an outline into a drawing of the eye.
    fn fill(&self, cells: &mut [u8], step: f64, p: &[[f64; 2]], what: u8, over: impl Fn(u8) -> bool) {
        let at = |p: &[f64; 2]| [(p[0] - self.mid[0] - self.from[0]) / step - 0.5, (self.from[1] - (p[1] - self.mid[1])) / step - 0.5];
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for q in p {
            let y = at(q)[1];
            (lo, hi) = (lo.min(y), hi.max(y));
        }
        let mut cuts = [0.0f64; 24];
        for j in lo.ceil().max(0.0) as usize..=hi.floor().clamp(-1.0, self.high as f64 - 1.0).max(0.0) as usize {
            let y = j as f64;
            let mut n = 0;
            for i in 0..p.len() {
                let (a, b) = (at(&p[i]), at(&p[(i + 1) % p.len()]));
                if (a[1] <= y) != (b[1] <= y) && n < cuts.len() {
                    cuts[n] = a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                    n += 1;
                }
            }
            cuts[..n].sort_by(f64::total_cmp);
            for c in cuts[..n].chunks_exact(2) {
                let (a, b) = (c[0].ceil().max(0.0) as usize, c[1].floor().min(self.wide as f64 - 1.0));
                if b < 0.0 {
                    continue;
                }
                for i in a..=b as usize {
                    let k = j * self.wide + i;
                    if k < cells.len() && over(cells[k]) {
                        cells[k] = what;
                    }
                }
            }
        }
    }
}

/// How wide the opening of an eye is on the picture, from its middle to each side.
fn opening(seen: &Seen, side: usize) -> Option<f64> {
    let mid = seen.eyes[side].filter(|_| seen.clear[side] > 0.35)?;
    let step = seen.net.step;
    let mut ends = [0.0f64; 2];
    for j in -7..=7 {
        for (e, s) in ends.iter_mut().zip([-1.0, 1.0]) {
            let mut gap = 0;
            for i in 0..(0.17 / step) as usize {
                let u = i as f64 * step;
                match seen.net.label(mid[0] + s * u, mid[1] + f64::from(j) * step) {
                    b'w' | b'c' | b'p' | b'l' => { *e = e.max(u); gap = 0; }
                    b'd' if u < 0.06 => gap = 0,
                    _ => gap += 1,
                }
                if gap > 3 {
                    break;
                }
            }
        }
    }
    (ends[0] + ends[1] > 0.03).then_some(ends[0] + ends[1])
}

/// How tall it is over and under its middle.
fn height(seen: &Seen, side: usize) -> Option<f64> {
    let mid = seen.eyes[side].filter(|_| seen.clear[side] > 0.35)?;
    let step = seen.net.step;
    let mut rows: Vec<f64> = (-4..=4)
        .map(|i| (-28..=28).filter(|j| matches!(seen.net.label(mid[0] + f64::from(i) * step, mid[1] + f64::from(*j) * step), b'w' | b'c' | b'p' | b'l')).count() as f64 * step)
        .collect();
    rows.sort_by(f64::total_cmp);
    (rows[5] > 0.01).then_some(rows[5])
}

/// The opening of the eyes, from corner to corner and back, in eye units.
fn lids(h: &Head) -> Vec<[f64; 2]> {
    const N: usize = 22;
    let all: Vec<[[f64; 2]; 2]> = (0..=N).map(|i| h.lids(&Expression::CALM, i as f64 / N as f64)).collect();
    all.iter().map(|l| l[0]).chain(all.iter().rev().map(|l| l[1])).collect()
}

/// How badly a drawn cell suits a seen one. Lines beside the eye are not held against it before the
/// lashes are drawn.
fn misfit(seen: u8, drawn: u8, inked: bool) -> f64 {
    match (seen, drawn) {
        (b's', SKIN) | (b'w', WHITE) | (b'c' | b'p' | b'l', IRIS) | (b'd', LASH) => 0.0,
        (b's', LASH) => 0.8,
        (b's', _) => 1.0,
        (b'w', IRIS) => 0.60,
        (b'l', WHITE) => 0.40,
        (b'l', _) => 0.90,
        (b'w', LASH) => 1.0,
        (b'w', _) => 1.0,
        (b'd', SKIN) => if inked { 0.55 } else { 0.08 },
        (b'd', IRIS) => 0.06,
        (b'd', _) => 0.60,
        (b'p', LASH) => 0.15,
        (b'c', LASH) => 0.30,
        (b'c' | b'p', WHITE) => 0.70,
        (b'c' | b'p', _) => 0.90,
        // Hair, or nothing certain.
        _ => 0.0,
    }
}

struct Eyes<'a> {
    seen: &'a Seen,
    relief: &'a Relief,
    turn: [f64; 2],
    windows: Vec<Window>,
}

impl Eyes<'_> {
    /// How far a drawn opening has to move to lie on the seen one: drawn heads rarely have both eyes
    /// where a turned model has them.
    fn moved(w: &Window, [lid, iris]: [&[[f64; 2]]; 2]) -> [f64; 2] {
        let Some(to) = w.heart else {
            let n = iris.len() as f64;
            return [0, 1].map(|k| w.mid[k] - iris.iter().map(|p| p[k]).sum::<f64>() / n);
        };
        let (mut area, mut mid) = (0.0, [0.0; 2]);
        for i in 0..lid.len() {
            let (a, b) = (lid[i], lid[(i + 1) % lid.len()]);
            let k = a[0] * b[1] - b[0] * a[1];
            area += k;
            mid = [mid[0] + (a[0] + b[0]) * k, mid[1] + (a[1] + b[1]) * k];
        }
        if area.abs() < 1e-6 { [0.0; 2] } else { [0, 1].map(|k| (to[k] - mid[k] / (3.0 * area)).clamp(-0.06, 0.06)) }
    }

    /// The two outlines of an eye on the picture, opening and iris.
    fn outlines(&self, s: &Sight, open: &[[f64; 2]], side: f64, look: [f64; 2]) -> [Vec<[f64; 2]>; 2] {
        let lid = open.iter().map(|e| { let p = s.head.eye_at(side, *e); s.at(s.head.on_face(p[0], p[1])) }).collect();
        let iris = (0..24)
            .map(|i| {
                let (q, k) = (f64::from(i) / 24.0 * std::f64::consts::TAU).sin_cos();
                s.at(s.head.iris_place(side, [k + side * look[0], q + look[1]]))
            })
            .collect();
        [lid, iris]
    }

    fn cost(&self, f: &Face, look: [f64; 2], lash: Option<&Mesh>) -> f64 {
        let s = Sight::new(f, self.relief, self.turn);
        let open = lids(&s.head);
        let (mut sum, mut all, mut off) = (0.0, 0.0, Vec::new());
        for w in &self.windows {
            let mut cells = vec![SKIN; w.wide * w.high];
            let step = self.seen.net.step;
            let [mut lid, mut iris] = self.outlines(&s, &open, w.side, look);
            let d = Self::moved(w, [&lid, &iris]);
            lid.iter_mut().chain(&mut iris).for_each(|p| *p = [p[0] + d[0], p[1] + d[1]]);
            if w.heart.is_some() {
                off.push([d[0] * w.side, d[1]]);
            }
            if let Some(m) = lash {
                let p: Vec<[f64; 2]> = m.pos.iter().map(|p| { let p = s.at(Vec3::new(p.x * w.side, p.y, p.z)); [p[0] + d[0], p[1] + d[1]] }).collect();
                for t in m.triangles() {
                    w.fill(&mut cells, step, &t.map(|i| p[i as usize]), LASH, |_| true);
                }
            }
            w.fill(&mut cells, step, &lid, WHITE, |c| c != LASH);
            w.fill(&mut cells, step, &iris, IRIS, |c| c == WHITE);
            let c: f64 = w.labels.iter().zip(&cells).map(|(a, b)| misfit(*a, *b, lash.is_some())).sum();
            sum += w.weight * c / w.full;
            all += w.weight;
        }
        // What both have to move by is the place of our own eyes.
        let place: f64 = (0..2).map(|k| (off.iter().map(|d| d[k]).sum::<f64>() / off.len().max(1) as f64).powi(2)).sum();
        if all > 0.0 { sum / all + 60.0 * place } else { 0.0 }
    }

    /// The upper and lower lashes of the left eye on the plain face.
    fn lashes(&self, f: &Face) -> Mesh {
        Head { relief: Some(self.relief), ..Head::plain(f) }.lashes(1.0, &Expression::CALM)
    }
}

const EYE_KEYS: [&str; 12] = ["width", "height", "tilt", "iris", "gap", "y", "top", "bottom", "peak", "inner", "outer", "lid"];

fn eye_slots(f: &mut Face) -> [&mut f64; 12] {
    let c = &mut f.cut;
    [&mut f.eye_width, &mut f.eye_height, &mut f.eye_tilt, &mut f.iris_size, &mut f.eye_gap, &mut f.eye_y, &mut c.top, &mut c.bottom, &mut c.peak, &mut c.inner, &mut c.outer, &mut f.lid]
}

/// The face with its eyes of a named shape, as the recipe gives it.
fn shaped(face: &Face, k: usize) -> Face {
    let s = &eyes::SHAPES[k];
    let mut f = *face;
    (f.eye_width, f.eye_height, f.eye_tilt, f.lid) = (s.width, s.height, s.tilt, s.lid);
    (f.lash_size, f.flick, f.iris_size, f.cut) = (s.lash, s.flick, s.iris, s.cut);
    (f.ink, f.lash_cut, f.fold, f.shadow) = (lashes::ink(s.ink), [1.0; 4], s.fold, (s.shadow > 0).then(|| hex(s.shadow)));
    (f.home.eye, f.home.cut) = ([s.width, s.height, s.tilt, s.lid, s.lash, s.flick, s.iris], s.cut);
    f
}

/// Lids and iris: the shape that is nearest, and its own measures.
fn fit_eyes(e: &Eyes, face: &Face) -> (Face, usize, [f64; 2], f64) {
    const ALL: usize = EYE_KEYS.len();
    let of = |f: &Face| -> Vec<Limit> { let l = f.limits(); EYE_KEYS.iter().map(|k| *l.iter().find(|l| l.part == "eyes" && l.key == *k).expect("limit")).collect() };
    let put = |f: &Face, x: &[f64]| {
        let mut f = *f;
        eye_slots(&mut f).into_iter().zip(x).for_each(|(s, x)| *s = *x);
        f.eased().cleared()
    };
    let start = |f: &Face| -> Vec<f64> { let mut f = *f; eye_slots(&mut f).iter().map(|x| **x).chain([0.0, 0.0]).collect() };
    let cost = |f: &Face, l: &[Limit], x: &[f64], lash: bool| {
        let g = put(f, x);
        let look = [x[ALL].clamp(-0.6, 0.6), x[ALL + 1].clamp(-0.5, 0.5)];
        let m = lash.then(|| e.lashes(&g));
        // Among equals the one that needs less bending.
        e.cost(&g, look, m.as_ref()) + 0.008 * x[..ALL].iter().zip(l).map(|(x, l)| way(*x, l).powi(2)).sum::<f64>() + 0.03 * (look[0] * look[0] + look[1] * look[1])
    };
    let steps = |l: &[Limit], k: f64, many: usize| -> Vec<f64> { l.iter().enumerate().map(|(i, l)| if i < many { k * (l.high - l.low) } else { 0.0 }).chain([0.6 * k, 0.6 * k]).collect() };
    let mut found: Vec<(f64, usize, Vec<f64>)> = (0..eyes::SHAPES.len())
        .map(|k| {
            let f = shaped(face, k);
            let l = of(&f);
            let mut x = start(&f);
            x[4] = face.eye_gap;
            x[5] = face.eye_y;
            // Size, tilt and place first.
            let c = search_some(&mut x, &steps(&l, 0.22, 6), 3, &mut |x| cost(&f, &l, x, false));
            (c, k, x)
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.truncate(5);
    for (c, k, x) in &mut found {
        let f = shaped(face, *k);
        let l = of(&f);
        *c = search_some(x, &steps(&l, 0.14, ALL), 4, &mut |x| cost(&f, &l, x, false));
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (c, k, x) = found.swap_remove(0);
    (put(&shaped(face, k), &x), k, [x[ALL].clamp(-0.6, 0.6), x[ALL + 1].clamp(-0.5, 0.5)], c)
}

/// [`search`] over those numbers alone that have a step.
fn search_some(x: &mut [f64], step: &[f64], rounds: usize, cost: &mut dyn FnMut(&[f64]) -> f64) -> f64 {
    let on: Vec<usize> = (0..x.len()).filter(|i| step[*i] != 0.0).collect();
    let mut some: Vec<f64> = on.iter().map(|i| x[*i]).collect();
    let steps: Vec<f64> = on.iter().map(|i| step[*i]).collect();
    let mut full = x.to_vec();
    let c = search(&mut some, &steps, rounds, &mut |s| {
        on.iter().zip(s).for_each(|(i, v)| full[*i] = *v);
        cost(&full)
    });
    on.iter().zip(&some).for_each(|(i, v)| x[*i] = *v);
    c
}

fn lash_slots(f: &mut Face) -> [&mut f64; 6] {
    let [band, wing, long, lower] = &mut f.lash_cut;
    [&mut f.lash_size, &mut f.flick, band, wing, long, lower]
}

/// Which drawing of lashes suits, and how much of it: `None` for those of the head.
fn fit_lashes(e: &Eyes, face: &Face, look: [f64; 2]) -> (Face, Option<usize>, f64) {
    const KEYS: [&str; 6] = ["size", "flick", "band", "wing", "long", "lower"];
    let mut best: Option<(f64, Option<usize>, Face)> = None;
    for k in std::iter::once(None).chain((0..INKS.len()).map(Some)) {
        let mut f = *face;
        (f.ink, f.lash_cut) = (k.map(|k| &INKS[k]), [1.0; 4]);
        let all = f.limits();
        let l: Vec<Limit> = KEYS.iter().map(|k| *all.iter().find(|l| l.part == "lashes" && l.key == *k).expect("limit")).collect();
        let mut x: Vec<f64> = lash_slots(&mut f).iter().map(|x| **x).collect();
        let put = |x: &[f64]| { let mut g = f; lash_slots(&mut g).into_iter().zip(x).for_each(|(s, x)| *s = *x); g.eased().cleared() };
        // Those of the head have no band and no wing of their own.
        let steps: Vec<f64> = l.iter().enumerate().map(|(i, l)| if k.is_none() && i > 1 { 0.0 } else { 0.20 * (l.high - l.low) }).collect();
        let c = search_some(&mut x, &steps, 2, &mut |x| { let g = put(x); e.cost(&g, look, Some(&e.lashes(&g))) + 0.006 * x.iter().zip(&l).map(|(x, l)| way(*x, l).powi(2)).sum::<f64>() });
        if best.as_ref().is_none_or(|b| c < b.0) {
            best = Some((c, k, put(&x)));
        }
    }
    let (c, k, f) = best.expect("lashes");
    (f, k, c)
}

// ---- the brows ----

/// The brows: whichever drawing of ours has its outline nearest to that of the picture.
fn fit_brows(seen: &Seen, face: &Face, relief: &Relief, turn: [f64; 2]) -> Option<(Face, usize, f64)> {
    let n = &seen.net;
    // The places on the edge of what is a brow, but not where hair cuts it off, and its size.
    let read = |side: usize| -> Option<(f64, [f64; 2], Vec<[f64; 2]>, f64)> {
        let mid = seen.eyes[side]?;
        let (wide, high) = ((0.38 / n.step) as usize, (0.31 / n.step) as usize);
        let at = |i: usize, j: usize| [mid[0] - 0.19 + i as f64 * n.step, mid[1] + 0.02 + j as f64 * n.step];
        let (mut edge, mut all) = (Vec::new(), 0);
        for (i, j) in (0..high).flat_map(|j| (0..wide).map(move |i| (i, j))) {
            let p = at(i, j);
            if n.label(p[0], p[1]) == b'b' {
                all += 1;
                if [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].iter().any(|d| !matches!(n.label(p[0] + d[0] * n.step, p[1] + d[1] * n.step), b'b' | b'h')) {
                    edge.push(p);
                }
            }
        }
        (all > 9).then_some((2.0 * side as f64 - 1.0, mid, edge, f64::from(all) * n.step * n.step))
    };
    let mut both: Vec<_> = (0..2).filter_map(read).collect();
    // One that is mostly hidden says little about the other.
    let most = both.iter().map(|b| b.3).fold(0.0, f64::max);
    both.retain(|b| b.3 > 0.35 * most);
    if both.is_empty() {
        return None;
    }
    const KEYS: [&str; 9] = ["y", "tilt", "size", "length", "arch", "peak", "inner", "outer", "corner"];
    fn slots(f: &mut Face) -> [&mut f64; 9] {
        let b = &mut f.brow_cut;
        [&mut f.brow_y, &mut f.brow_tilt, &mut f.brow_size, &mut b.length, &mut b.arch, &mut b.peak, &mut b.inner, &mut b.outer, &mut b.corner]
    }
    let named = |k: usize| {
        let (w, [size, y, tilt], [arch, peak, corner, length, inner, outer]) = eyes::BROWS[k];
        let mut f = *face;
        (f.brow_size, f.brow_y, f.brow_tilt) = (size, y, tilt);
        f.brow_cut = BrowCut { own: f64::from(u8::from(w != "natural")), arch, peak, corner, length, inner, outer, clean: k >= eyes::CLEAN, slit: 0.0 };
        (f.home.brow, f.home.line) = ([size, y, tilt], f.brow_cut);
        f
    };
    // How far the outlines lie from each other on the average, in hundredths of the head.
    let cost = |f: &Face| {
        let s = Sight::new(f, relief, turn);
        let m = s.head.brow(1.0, &Expression::CALM);
        let mut sum = 0.0;
        for (side, mid, edge, size) in &both {
            let eye = s.at(s.head.iris_place(*side, [0.0; 2]));
            let p: Vec<[f64; 2]> = m.pos.iter().map(|p| { let p = s.at(Vec3::new(p.x * side, p.y, p.z)); [0, 1].map(|k| p[k] + mid[k] - eye[k]) }).collect();
            let area: f64 = m.triangles().map(|t| { let [a, b, c] = t.map(|i| p[i as usize]); 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() }).sum();
            // Hair may cover the rest of it.
            let shows: Vec<&[f64; 2]> = p.iter().filter(|p| !matches!(n.label(p[0], p[1]), b'h' | b'?')).collect();
            let near = |a: &[f64; 2], all: &mut dyn Iterator<Item = &[f64; 2]>| all.map(|b| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).fold(0.01, f64::min).sqrt();
            let there = edge.iter().map(|a| near(a, &mut p.iter())).sum::<f64>() / edge.len().max(1) as f64;
            let back = shows.iter().map(|a| near(a, &mut edge.iter())).sum::<f64>() / shows.len().max(1) as f64;
            let share = shows.len() as f64 / p.len() as f64;
            sum += 100.0 * (there + back) + 0.35 * (area * share.max(0.3) / size).max(0.05).ln().abs();
        }
        sum / both.len() as f64
    };
    let mut best: Option<(f64, usize, Face)> = None;
    for k in 0..eyes::BROWS.len() {
        // A dot, two marks or a shaved line are never meant by accident.
        if matches!(eyes::BROWS[k].0, "dot" | "slit" | "bow") {
            continue;
        }
        let mut f = named(k);
        let all = f.limits();
        let l: Vec<Limit> = KEYS.iter().map(|k| *all.iter().find(|l| l.part == "brows" && l.key == *k).expect("limit")).collect();
        let mut x: Vec<f64> = slots(&mut f).iter().map(|x| **x).collect();
        let put = |x: &[f64]| { let mut g = f; slots(&mut g).into_iter().zip(x).for_each(|(s, x)| *s = *x); g.eased().cleared() };
        let steps: Vec<f64> = l.iter().enumerate().map(|(i, l)| if k == 0 && i > 3 { 0.0 } else { 0.22 * (l.high - l.low) }).collect();
        let c = search_some(&mut x, &steps, 4, &mut |x| cost(&put(x)) + 0.05 * x.iter().zip(&l).map(|(x, l)| way(*x, l).powi(2)).sum::<f64>());
        // Brows of single hairs fray when they are turned far.
        let c = c + if f.brow_cut.clean { 0.0 } else { 0.05 * (x[1].abs() - 7.0).max(0.0) };
        if best.as_ref().is_none_or(|b| c < b.0) {
            best = Some((c, k, put(&x)));
        }
    }
    best.map(|(_, k, f)| (f, k, (0.25 * cost(&f)).min(1.0)))
}

// ---- the colours of the iris ----

/// The colour of [`Gaze`] whose main tone is `strong`: [`Gaze::tones`] the other way round. No main
/// tone is darker than half, so a dark one keeps its hue.
fn before(strong: Rgb) -> Rgb {
    let most = strong.iter().copied().fold(0.02, f64::max);
    let top = ((most - 0.50) / 0.575).clamp(0.02, 1.0);
    let bright = 0.50 + 0.575 * top;
    strong.map(|k| {
        let to = k / most * bright;
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..30 {
            let r: f64 = 0.5 * (lo + hi);
            if 0.50 * r.raised(1.25) + 0.575 * top * r < to { lo = r } else { hi = r }
        }
        0.5 * (lo + hi) * top
    })
}

/// Solves three equations; `None` if they say too little.
fn solve(mut a: [[f64; 4]; 3]) -> Option<[f64; 3]> {
    for i in 0..3 {
        let p = (i..3).max_by(|x, y| a[*x][i].abs().total_cmp(&a[*y][i].abs()))?;
        a.swap(i, p);
        if a[i][i].abs() < 1e-9 {
            return None;
        }
        for r in 0..3 {
            if r != i {
                let k = a[r][i] / a[i][i];
                for c in i..4 {
                    a[r][c] -= k * a[i][c];
                }
            }
        }
    }
    Some([0, 1, 2].map(|i| a[i][3] / a[i][i]))
}

/// The three tones, the way they lie in the iris, and the pupil: whatever paints it most alike.
fn fit_gaze(e: &Eyes, face: &Face, look: [f64; 2]) -> Option<(Gaze, f64)> {
    if e.seen.net.tones.is_empty() {
        return None;
    }
    let s = Sight::new(face, e.relief, e.turn);
    let open = lids(&s.head);
    // Every seen place of the iris: which eye, where in it, its colour and its label.
    let mut spots: Vec<(bool, [f64; 2], Rgb, u8)> = Vec::new();
    let step = e.seen.net.step;
    for w in &e.windows {
        let [mut lid, iris] = e.outlines(&s, &open, w.side, look);
        let off = Eyes::moved(w, [&lid, &iris]);
        lid.iter_mut().for_each(|p| *p = [p[0] + off[0], p[1] + off[1]]);
        let mut cells = vec![SKIN; w.wide * w.high];
        w.fill(&mut cells, step, &lid, WHITE, |_| true);
        let [mid, right, up] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|q| { let p = s.at(s.head.iris_place(w.side, [q[0] + w.side * look[0], q[1] + look[1]])); [p[0] + off[0], p[1] + off[1]] });
        let (rx, ry) = (((right[0] - mid[0]) * w.side).abs().max(1e-3), (up[1] - mid[1]).abs().max(1e-3));
        for k in (0..cells.len()).filter(|k| cells[*k] == WHITE) {
            let d = [w.from[0] + (0.5 + (k % w.wide) as f64) * step, w.from[1] - (0.5 + (k / w.wide) as f64) * step];
            let at = [(w.mid[0] + d[0] - mid[0]) / rx, (w.mid[1] + d[1] - mid[1]) / ry];
            if at[0].far(at[1]) > 0.90 || w.labels[k] == b'h' || w.labels[k] == b'?' {
                continue;
            }
            // Right under the upper lid lash and iris run into each other.
            if (1..=2).any(|j| k < j * w.wide || cells[k - j * w.wide] != WHITE) {
                continue;
            }
            let Some(c) = e.seen.net.at(w.mid[0] + d[0] / w.zoom, w.mid[1] + d[1] / (w.zoom * w.tall)).and_then(|k| e.seen.net.tones[k]) else { continue };
            spots.push((w.side > 0.0, at, c, w.labels[k]));
        }
    }
    let grey = |c: Rgb| 0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    // The light on the eye is not its colour.
    let own: Vec<_> = spots.iter().filter(|s| matches!(s.3, b'c' | b'p' | b'd')).copied().collect();
    if own.len() < 24 {
        return None;
    }
    // What one would call the colour of the eye: its middle tone, away from pupil, rim and lid.
    let mut open: Vec<Rgb> = own.iter().filter(|s| s.3 == b'c' && s.1[1] < 0.35 && (0.25..0.85).contains(&s.1[0].far(s.1[1]))).map(|s| s.2).collect();
    if open.len() < 12 {
        open = own.iter().map(|s| s.2).collect();
    }
    let usual = [0, 1, 2].map(|k| { let mut c: Vec<f64> = open.iter().map(|c| c[k]).collect(); c.sort_by(f64::total_cmp); c[c.len() / 2] });
    let (deep, pale) = (hex(0x343248).map(|k| 0.70 * k), [0.46, 0.4508, 0.3496]);
    // What may be told apart: all three tones, or some follow from the main one as they do when a
    // recipe names no other. Which share of every free colour goes into night, main and light, and
    // what is added.
    type Way = (usize, [[f64; 3]; 3], [Rgb; 3], f64);
    let ways: [Way; 4] = [
        (1, [[0.115, 0.0, 0.0], [1.0, 0.0, 0.0], [0.54, 0.0, 0.0]], [deep, [0.0; 3], pale], 0.0),
        (2, [[0.115, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], [deep, [0.0; 3], [0.0; 3]], 0.0006),
        (2, [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.54, 0.0, 0.0]], [[0.0; 3], [0.0; 3], pale], 0.0006),
        (3, [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], [[0.0; 3]; 3], 0.0012),
    ];
    let mut best: Option<(f64, Gaze)> = None;
    for (_, style) in STYLES {
        for (_, pupil) in PUPILS {
            if matches!(pupil, Pupil::Star | Pupil::Heart | Pupil::Wide | Pupil::Dot) {
                // Signs, not found by chance.
                continue;
            }
            let g = Gaze { style, pupil, light: Light::Oval, ..Gaze::default() };
            let f = Face { gaze: g, ..*face };
            let brush = IrisBrush::new(&f);
            // Everything painted is a sum of the tones, each times a number of its place, and a rest.
            let parts: Vec<[f64; 4]> = own
                .iter()
                .map(|(left, at, _, _)| {
                    let with = |t: [f64; 3]| brush.at(*left, at[0], at[1], t.map(|k| [k; 3]))[1];
                    let rest = with([0.0; 3]);
                    [with([1.0, 0.0, 0.0]) - rest, with([0.0, 1.0, 0.0]) - rest, with([0.0, 0.0, 1.0]) - rest, rest]
                })
                .collect();
            // The usual ones when others are hardly better.
            let rare = match style { Style::Glow | Style::Soft => 0.0, Style::Flat | Style::Deep | Style::Rays => 0.0010, _ => 0.0030 } + match pupil { Pupil::Tall | Pupil::Round => 0.0, Pupil::None => 0.0045, _ => 0.0060 };
            for (free, share, more, cost) in &ways {
                let mut tones = [[0.0; 3]; 3];
                for c in 0..3 {
                    let mut a = [[0.0; 4]; 3];
                    for (p, s) in parts.iter().zip(&own) {
                        let q = [0, 1, 2].map(|j| (0..3).map(|i| p[i] * share[i][j]).sum::<f64>());
                        let left = s.2[c] - p[3] - (0..3).map(|i| p[i] * more[i][c]).sum::<f64>();
                        for i in 0..3 {
                            (0..3).for_each(|j| a[i][j] += q[i] * q[j]);
                            a[i][3] += q[i] * left;
                        }
                    }
                    // Towards the usual tone, a little, and others only as far as they are seen.
                    let hold = own.len() as f64 * 0.012;
                    a[0][0] += hold;
                    a[0][3] += hold * usual[c];
                    for i in 1..3 {
                        a[i][i] += if i < *free { 0.05 * hold } else { 1.0 };
                        a[i][3] += if i < *free { 0.05 * hold * usual[c] } else { 0.0 };
                    }
                    let x = solve(a).unwrap_or([usual[c]; 3]);
                    (0..3).for_each(|i| tones[i][c] = ((0..3).map(|j| share[i][j] * x[j]).sum::<f64>() + more[i][c]).clamp(0.0, 1.0));
                }
                // Dark above, light below: anything else is no eye of ours.
                let [n, m, l] = tones.map(grey);
                if n > 0.80 * m + 0.02 || l < 1.02 * m {
                    continue;
                }
                let err: f64 = own.iter().map(|(left, at, c, _)| { let p = brush.at(*left, at[0], at[1], tones); (0..3).map(|k| (p[k] - c[k]).powi(2)).sum::<f64>().min(0.35) }).sum::<f64>() / own.len() as f64;
                let err = err + rare + cost;
                if best.as_ref().is_none_or(|b| err < b.0) {
                    let (night, light) = (share[0][1] > 0.0, share[2][0] == 0.0);
                    best = Some((err, Gaze { main: before(tones[1]), second: light.then_some(tones[2]), night: night.then_some(tones[0]), ..g }));
                }
            }
        }
    }
    let (err, mut g) = best?;
    // Two eyes of different colours, only if both show enough and are far from alike.
    let half = |left: bool| -> Option<Rgb> { let s: Vec<_> = own.iter().filter(|s| s.0 == left && s.3 == b'c').collect(); (s.len() > 24).then(|| [0, 1, 2].map(|k| s.iter().map(|s| s.2[k]).sum::<f64>() / s.len() as f64)) };
    if let (Some(a), Some(b)) = (half(false), half(true)) {
        let hue = |c: Rgb| { let m = grey(c).max(0.05); c.map(|k| k / m) };
        let (p, q) = (hue(a), hue(b));
        if (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>().sqrt() > 0.75 {
            // Each by itself then.
            let strong = |c: Rgb| before(times(c, 1.10));
            g = Gaze { main: strong(a), second: None, night: None, left: Some((strong(b), None, None)), ..g };
        }
    }
    g.light = light(&spots);
    Some((g, err))
}

/// Which of our lights lies on the eye most like the ones seen: how many there are and how large.
fn light(spots: &[(bool, [f64; 2], Rgb, u8)]) -> Light {
    let mut most: Vec<f64> = Vec::new();
    for left in [false, true] {
        let on: Vec<[f64; 2]> = spots.iter().filter(|s| s.0 == left && matches!(s.3, b'w' | b'l') && s.1[0].far(s.1[1]) < 0.80).map(|s| s.1).collect();
        let all = spots.iter().filter(|s| s.0 == left).count();
        // Cells that touch belong together.
        let mut group: Vec<usize> = (0..on.len()).collect();
        for i in 0..on.len() {
            for j in 0..i {
                if (on[i][0] - on[j][0]).far(on[i][1] - on[j][1]) < 0.16 {
                    let (a, b) = (group[i], group[j]);
                    group.iter_mut().filter(|g| **g == a).for_each(|g| *g = b);
                }
            }
        }
        let mut sizes: Vec<f64> = (0..on.len()).map(|k| group.iter().filter(|g| **g == k).count() as f64 / all.max(1) as f64).filter(|n| *n > 0.012).collect();
        sizes.sort_by(|a, b| b.total_cmp(a));
        if sizes.len() > most.len() || (sizes.len() == most.len() && sizes.iter().sum::<f64>() > most.iter().sum()) {
            most = sizes;
        }
    }
    match most.len() {
        0 => Light::None,
        1 => if most[0] > 0.05 { Light::Double } else { Light::Oval },
        2 => Light::Double,
        _ => Light::Triple,
    }
}

// ---- all of it ----

fn code(c: Rgb) -> String {
    let b = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("\"#{:02x}{:02x}{:02x}\"", b[0], b[1], b[2])
}

/// `key=value` for every measure that is not where it rests.
fn keys(f: &Face, part: &str, skip: &[&str]) -> Vec<String> {
    f.limits()
        .iter()
        .zip(f.values())
        .filter(|(l, _)| l.part == part && !skip.contains(&l.key))
        .filter_map(|(l, x)| {
            let near = if matches!(l.key, "tilt" | "y") { 0.08 } else { 0.012 };
            ((x - l.home).abs() > near).then(|| format!("{}={}", l.key, trim(x)))
        })
        .collect()
}

fn trim(x: f64) -> String {
    let s = format!("{x:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

fn call(name: &str, word: Option<&str>, keys: Vec<String>) -> Option<String> {
    let all: Vec<String> = word.map(|w| format!("\"{w}\"")).into_iter().chain(keys).collect();
    (!all.is_empty()).then(|| format!("{name}({})", all.join(", ")))
}

/// Reads what was seen and answers with the parts of the recipe, how well they cover it, and the
/// outlines of the drawing to lay over the picture.
pub fn face(text: &str) -> Result<String, String> {
    let seen = Seen::read(text)?;
    let c: Character = base(&seen.who)?;
    let start = c.face;
    let relief = Relief::new(&start);
    let (head, turn) = fit_head(&seen, &start, &relief);
    // Eyes smaller or larger than any of ours keep their form and take the nearest size.
    let wide = 2.0 * eye(start.kin)[1][0];
    let shows: Vec<f64> = (0..2).filter_map(|k| opening(&seen, k)).collect();
    let zoom = shows.iter().copied().reduce(f64::max).map_or(1.0, |w| w.clamp(0.86 * wide, 1.16 * wide) / w);
    // The slits of a true to life drawing would look tired on our face.
    let least = 0.58 * 2.0 * eye(start.kin)[1][1];
    let tall = (0..2).filter_map(|k| height(&seen, k)).reduce(f64::max).map_or(1.0, |h| (least / (h * zoom)).raised(0.75).clamp(1.0, 1.6));
    let windows: Vec<Window> = (0..2).filter_map(|k| Window::new(&seen, k, zoom, tall)).collect();
    let open = !windows.is_empty() && windows.iter().any(|w| w.labels.iter().filter(|l| matches!(l, b'w' | b'c' | b'p' | b'l')).count() > 60);
    let e = Eyes { seen: &seen, relief: &relief, turn, windows };
    let mut out = Vec::new();
    let mut f = head;
    let mut score = serde_json::Map::new();
    let mut look = [0.0; 2];
    let mut shape = None;
    let mut ink = None;
    if open {
        let (g, k, at, _) = fit_eyes(&e, &f);
        let (g, i, cost) = fit_lashes(&e, &g, at);
        // The lids once more, now that the lashes over them are known.
        (f, look) = lids_again(&e, &g, at);
        (shape, ink) = (Some(eyes::SHAPES[k].name), Some(i));
        score.insert("eyes".into(), json!((1.0 - cost).clamp(0.0, 1.0)));
    }
    let brow = fit_brows(&seen, &f, &relief, turn);
    if let Some((g, k, cost)) = &brow {
        f = *g;
        score.insert("brows".into(), json!((1.0 - cost).clamp(0.0, 1.0)));
        out.push((3, call("brows", Some(eyes::BROWS[*k].0), keys(&f, "brows", &[]))));
    }
    out.push((0, call("head", None, keys(&f, "head", &["ears"]))));
    if let Some(word) = shape {
        out.push((1, call("eyes", Some(word), keys(&f, "eyes", &["pupil", "shine", "fold"]))));
        let word = ink.flatten().map_or("natural", |k| INKS[k].name);
        out.push((1, call("lashes", Some(word), keys(&f, "lashes", &[]))));
        if let Some((g, err)) = fit_gaze(&e, &f, look) {
            score.insert("iris".into(), json!((1.0 - err.sqrt()).clamp(0.0, 1.0)));
            let name = |list: &[(&str, bool)]| list.iter().find(|x| x.1).map_or(String::new(), |x| x.0.to_string());
            let mut k = vec![format!("color={}", code(g.main))];
            k.extend(g.second.map(|c| format!("second={}", code(c))));
            k.extend(g.night.map(|c| format!("night={}", code(c))));
            k.extend(g.left.map(|l| format!("left={}", code(l.0))));
            k.push(format!("style=\"{}\"", name(&STYLES.map(|s| (s.0, s.1 == g.style)))));
            k.push(format!("pupil=\"{}\"", name(&PUPILS.map(|s| (s.0, s.1 == g.pupil)))));
            k.push(format!("light=\"{}\"", name(&LIGHTS.map(|s| (s.0, s.1 == g.light)))));
            out.push((2, call("iris", None, k)));
        }
    } else {
        out.push((1, call("eyes", None, keys(&f, "eyes", &["pupil", "shine", "fold"]))));
    }
    out.push((4, call("nose", None, keys(&f, "nose", &[]))));
    out.push((5, call("mouth", None, keys(&f, "mouth", &[]))));
    let s = Sight::new(&f, &relief, turn);
    for (tone, points) in &seen.marks {
        let at: Vec<[f64; 2]> = points.iter().filter_map(|p| s.plain(*p)).collect();
        if at.len() >= 3 && 4 * at.len() >= 3 * points.len() {
            let row: Vec<String> = at.iter().map(|p| format!("({:.3},{:.3})", p[0], p[1])).collect();
            out.push((6, Some(format!("mark(points=[{}], color=\"{tone}\")", row.join(",")))));
        }
    }
    out.sort_by_key(|p| p.0);
    let parts: Vec<String> = out.into_iter().filter_map(|p| p.1).collect();
    // Eyes over the chin on the model itself: other tools measure by it.
    let bend = Bend::new(&f);
    let plain = Head::plain(&f);
    let over = bend.skin(plain.iris_place(1.0, [0.0; 2])).y - bend.skin(plain.edge(0.0)).y;
    Ok(json!({ "parts": parts, "turn": (10.0 * turn[0]).round() / 10.0, "over": (1e4 * over).round() / 1e4, "zoom": zoom, "score": score, "draw": drawing(&e, &f, look, open, brow.is_some()) }).to_string())
}

/// Lids and lashes looked at together, starting from what was found for each.
fn lids_again(e: &Eyes, face: &Face, look: [f64; 2]) -> (Face, [f64; 2]) {
    const ALL: usize = EYE_KEYS.len();
    let all = face.limits();
    let l: Vec<Limit> = EYE_KEYS.iter().map(|k| *all.iter().find(|l| l.part == "eyes" && l.key == *k).expect("limit")).collect();
    let mut f = *face;
    let mut x: Vec<f64> = eye_slots(&mut f).iter().map(|x| **x).chain(look).collect();
    let put = |x: &[f64]| { let mut g = *face; eye_slots(&mut g).into_iter().zip(x).for_each(|(s, x)| *s = *x); g.eased().cleared() };
    let steps: Vec<f64> = l.iter().map(|l| 0.05 * (l.high - l.low)).chain([0.03, 0.03]).collect();
    search_some(&mut x, &steps, 2, &mut |x| {
        let g = put(x);
        e.cost(&g, [x[ALL], x[ALL + 1]], Some(&e.lashes(&g))) + 0.008 * x[..ALL].iter().zip(&l).map(|(x, l)| way(*x, l).powi(2)).sum::<f64>()
    });
    (put(&x), [x[ALL], x[ALL + 1]])
}

/// Outlines of the found face in the places of the picture.
fn drawing(e: &Eyes, f: &Face, look: [f64; 2], open: bool, brow: bool) -> Value {
    let s = Sight::new(f, e.relief, e.turn);
    let round = |p: [f64; 2]| p.map(|c| (1e4 * c).round() / 1e4);
    let lid = lids(&s.head);
    let lash = e.lashes(f);
    let mut out = json!({ "lids": [], "iris": [], "lash": [], "brow": [], "jaw": [] });
    let push = |out: &mut Value, k: &str, p: Vec<[f64; 2]>| out[k].as_array_mut().expect("list").push(json!(p.into_iter().map(round).collect::<Vec<_>>()));
    if open {
        for w in &e.windows {
            let [a, b] = e.outlines(&s, &lid, w.side, look);
            let off = Eyes::moved(w, [&a, &b]);
            let back = |p: [f64; 2]| [0, 1].map(|k| w.mid[k] + (p[k] + off[k] - w.mid[k]) / (w.zoom * [1.0, w.tall][k]));
            push(&mut out, "lids", a.into_iter().map(back).collect());
            push(&mut out, "iris", b.into_iter().map(back).collect());
            let p: Vec<[f64; 2]> = lash.pos.iter().map(|p| back(s.at(Vec3::new(p.x * w.side, p.y, p.z)))).collect();
            for t in lash.triangles() {
                push(&mut out, "lash", t.iter().map(|i| p[*i as usize]).collect());
            }
        }
    }
    if brow {
        for side in [1.0, -1.0] {
            let m = s.head.brow(side, &Expression::CALM);
            let (eye, k) = (s.at(s.head.iris_place(side, [0.0; 2])), usize::from(side > 0.0));
            let mid = e.seen.eyes[k].unwrap_or(eye);
            let p: Vec<[f64; 2]> = m.pos.iter().map(|p| { let p = s.at(*p); [p[0] + mid[0] - eye[0], p[1] + mid[1] - eye[1]] }).collect();
            for t in m.triangles() {
                push(&mut out, "brow", t.iter().map(|i| p[*i as usize]).collect());
            }
        }
    }
    let shell = Shell::new(&Face { kin: f.kin, ..Face::default() });
    for side in [-1.0, 1.0] {
        let lines = shell.lines(&s, side);
        push(&mut out, "jaw", (0..=42).filter_map(|i| { let v = 0.004 + 0.01 * f64::from(i); reach(&lines, v, side).map(|u| [u, v]) }).collect());
    }
    let (y, half) = s.head.mouth_place();
    push(&mut out, "jaw", (0..=8).map(|i| { let x = half * (f64::from(i) / 4.0 - 1.0); s.at(s.head.on_face(x, y)) }).collect());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A drawing of a face as labels: what a perfect picture of it would give.
    fn drawn(who: &str, f: &Face, turn: f64) -> String {
        let f = f.settled();
        let relief = Relief::new(&f);
        let s = Sight::new(&f, &relief, [turn, 0.0]);
        let (step, left, top, wide, high) = (0.005, -0.42, 0.72, 168usize, 148usize);
        let mut cells = vec![b's'; wide * high];
        let mut tones = vec![[0.0; 3]; wide * high];
        let whole = |label: u8| Window { side: 1.0, mid: [0.0; 2], zoom: 1.0, tall: 1.0, from: [left, top], wide, high, labels: vec![label], weight: 1.0, full: 1.0, heart: None };
        let w = whole(0);
        let open = lids(&s.head);
        let lash = Head { relief: Some(&relief), ..Head::plain(&f) }.lashes(1.0, &Expression::CALM);
        let eyes = Eyes { seen: &Seen { who: who.into(), turn: None, net: Net { step, left, top, wide, cells: vec![], tones: vec![] }, eyes: [None; 2], clear: [0.0; 2], jaw: vec![], nose: None, mouth: None, marks: vec![] }, relief: &relief, turn: [turn, 0.0], windows: vec![] };
        let brush = IrisBrush::new(&f);
        let mut mids = Vec::new();
        for side in [-1.0, 1.0] {
            let [lid, iris] = eyes.outlines(&s, &open, side, [0.0; 2]);
            for m in [&lash, &s.head.brow(1.0, &Expression::CALM)].into_iter().zip([b'd', b'b']) {
                let p: Vec<[f64; 2]> = m.0.pos.iter().map(|p| s.at(Vec3::new(p.x * side, p.y, p.z))).collect();
                for t in m.0.triangles() {
                    w.fill(&mut cells, step, &t.map(|i| p[i as usize]), m.1, |_| true);
                }
            }
            w.fill(&mut cells, step, &lid, b'w', |c| c != b'd');
            w.fill(&mut cells, step, &iris, b'c', |c| c == b'w');
            let [mid, right, up] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|q| s.at(s.head.iris_place(side, q)));
            for k in 0..cells.len() {
                let at = [(left + (0.5 + (k % wide) as f64) * step - mid[0]) / ((right[0] - mid[0]) * side).abs(), (top - (0.5 + (k / wide) as f64) * step - mid[1]) / (up[1] - mid[1])];
                if cells[k] == b'c' && at[0].hypot(at[1]) < 1.05 {
                    tones[k] = brush.at(side > 0.0, at[0], at[1], f.gaze.tones(side > 0.0));
                }
            }
            mids.push(mid);
        }
        let shell = Shell::new(&Face { kin: f.kin, ..Face::default() });
        let jaw: Vec<Value> = [-1.0, 1.0].iter().flat_map(|side| { let l = shell.lines(&s, *side); (1..15).filter_map(move |i| { let v = 0.02 * f64::from(i); reach(&l, v, *side).map(|u| json!([u, v, 1.0, 0])) }).collect::<Vec<_>>() }).collect();
        let (y, half) = s.head.mouth_place();
        let [a, m, b] = [-half, 0.0, half].map(|x| s.at(s.head.on_face(x, y)));
        let rows: Vec<String> = cells.chunks(wide).map(|r| String::from_utf8_lossy(r).into()).collect();
        let shades: Vec<String> = tones.chunks(wide).map(|r| r.iter().map(|c| code(*c)[2..8].to_string()).collect()).collect();
        json!({ "who": who, "net": { "step": step, "left": left, "top": top, "rows": rows, "tones": shades }, "eyes": mids, "jaw": jaw, "nose": s.at(s.head.on_face(0.0, mix(0.243, 0.250, f.kin))), "mouth": [a, b, m[1]] }).to_string()
    }

    /// What a recipe makes of a base.
    fn made(who: &str, parts: &[&str]) -> Face {
        let mut c = base(who).expect("base");
        for p in parts {
            let mut it = p.split(' ');
            let (kind, mut word, mut args) = (it.next().expect("kind"), None, Vec::new());
            for a in it {
                match a.split_once('=') {
                    Some((k, v)) => args.push((k.to_string(), v.parse().map_or_else(|_| crate::parts::Arg::Text(v.into()), crate::parts::Arg::Num))),
                    None => word = Some(a.to_string()),
                }
            }
            c.apply(&crate::parts::Part::new(kind, word, args).expect("part")).expect("applies");
        }
        c.face
    }

    /// Reads `eyes("cat", width=1.02)` back into the words `made` takes.
    fn words(call: &str) -> String {
        call.replace(['(', ')', ','], " ").replace('"', "").split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_drawn_face_is_found_again() {
        for (who, turn, parts) in [
            ("girl", 0.0, vec!["eyes cat", "iris emerald", "brows angled", "head chin=1.1 jaw=0.92", "mouth y=0.6"]),
            ("woman", -18.0, vec!["eyes droopy height=1.05", "lashes wing", "iris violet", "brows thin", "head cheeks=1.06"]),
            ("man", 12.0, vec!["eyes stern", "iris amber style=soft", "brows fierce", "head jaw=1.1 chin=1.12"]),
            ("boy", 0.0, vec!["eyes block", "iris sky", "brows thick y=0.8", "nose y=-0.8"]),
        ] {
            let was = made(who, &parts).settled();
            let said: Value = serde_json::from_str(&face(&drawn(who, &was, turn)).expect("reads")).expect("json");
            let got: Vec<String> = list(&said["parts"]).iter().filter_map(Value::as_str).map(words).collect();
            let now = made(who, &got.iter().map(String::as_str).collect::<Vec<_>>()).settled();
            assert!((said["turn"].as_f64().expect("turn") - turn).abs() < 4.0, "{who}: turned {}", said["turn"]);
            // The same openings, lashes and brows, cell by cell.
            let cells = |f: &Face| -> Vec<u8> { let v: Value = serde_json::from_str(&drawn(who, f, turn)).expect("json"); list(&v["net"]["rows"]).iter().filter_map(Value::as_str).collect::<String>().into_bytes() };
            let (a, b) = (cells(&was), cells(&now));
            for (what, on, least) in [("eyes", &(|c: u8| matches!(c, b'w' | b'c')) as &dyn Fn(u8) -> bool, 0.88), ("iris", &|c| c == b'c', 0.86), ("lashes", &|c| c == b'd', 0.60)] {
                let (both, any) = a.iter().zip(&b).fold((0.0, 0.0), |s, (a, b)| (s.0 + f64::from(u8::from(on(*a) && on(*b))), s.1 + f64::from(u8::from(on(*a) || on(*b)))));
                assert!(both / any > least, "{who}: {what} cover {:.2}", both / any);
            }
            // Brows are thin: how far their middles and ends lie from each other says more.
            let ends = |f: &Face| -> [[f64; 2]; 3] {
                let m = Head::plain(f).brow(1.0, &Expression::CALM);
                let (x0, x1) = m.pos.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.x), a.1.max(p.x)));
                [0.12, 0.5, 0.88].map(|t| { let x = mix(x0, x1, t); let near: Vec<_> = m.pos.iter().filter(|p| (p.x - x).abs() < 0.014).collect(); [x, near.iter().map(|p| p.y).sum::<f64>() / near.len().max(1) as f64] })
            };
            for (a, b) in ends(&was).iter().zip(&ends(&now)) {
                assert!((a[0] - b[0]).abs() < 0.020 && (a[1] - b[1]).abs() < 0.010, "{who}: brow at {a:.3?} came to lie at {b:.3?}");
            }
            // Its colours.
            let (p, q) = (was.gaze.tones(false), now.gaze.tones(false));
            let far = |a: Rgb, b: Rgb| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt();
            assert!(far(p[1], q[1]) < 0.16, "{who}: main colour {:?} became {:?}", p[1], q[1]);
        }
    }

    #[test]
    fn nonsense_is_refused() {
        for bad in ["", "{}", "{\"net\":{\"rows\":[\"ss\"]}}", "{\"who\":\"cat\",\"net\":{\"step\":0.01,\"left\":0,\"top\":0,\"rows\":[\"ssssssss\",\"ssssssss\",\"ssssssss\",\"ssssssss\",\"ssssssss\",\"ssssssss\",\"ssssssss\",\"ssssssss\"]}}"] {
            assert!(face(bad).is_err(), "{bad}");
        }
    }
}
