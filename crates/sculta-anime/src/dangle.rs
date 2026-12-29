//! Bones for what hangs: skirts, the tails of coats, capes, aprons and wide sleeves. A file carries no
//! cloth that falls by itself, but every viewer swings chains of bones and keeps them out of round
//! things. So a piece that hangs gets chains all round, and hips, thighs and shins get capsules as
//! thick as they are. Only files have them: here cloth falls as cloth (see [`crate::sim`]).

use crate::mesh::{mix, ramp, v, Far, Mesh};
use crate::model::{Ball, Bone, Model, Spring};
use sculta_core::math::Vec3;
use std::f64::consts::{PI, TAU};

/// How a piece hangs: its name, the bone it hangs from, how many chains go round the whole body, how
/// many joints down, and from which share of its height on it is free.
struct Kind {
    name: &'static str,
    from: &'static str,
    round: usize,
    down: usize,
    free: f64,
    stiffness: f64,
    drag: f64,
    gravity: f64,
    /// How much is worn between it and the skin, in metres.
    over: f64,
}

/// How the names of bones begin that something hangs from and that turn with another bone all round.
pub const HALF: &str = "hang_";

const KINDS: [Kind; 4] = [
    Kind { name: "skirt", from: "hips", round: 16, down: 3, free: 0.10, stiffness: 0.85, drag: 0.42, gravity: 0.22, over: 0.0 },
    Kind { name: "coat_skirt", from: "hips", round: 12, down: 3, free: 0.06, stiffness: 0.90, drag: 0.45, gravity: 0.25, over: 0.012 },
    Kind { name: "apron", from: "hips", round: 14, down: 3, free: 0.08, stiffness: 0.85, drag: 0.45, gravity: 0.20, over: 0.014 },
    Kind { name: "cape", from: "upperChest", round: 12, down: 4, free: 0.16, stiffness: 0.60, drag: 0.40, gravity: 0.30, over: 0.034 },
];

/// Thighs, shins and hips as round things, as thick as the skin round their bones.
fn legs(m: &Model, skin: &Mesh) -> Vec<Ball> {
    let at = |n: &str| m.bones.iter().position(|b| b.name == n);
    let mut out = Vec::new();
    for side in ["left", "right"] {
        for (from, to) in [("UpperLeg", "LowerLeg"), ("LowerLeg", "Foot")] {
            let (Some(a), Some(b)) = (at(&format!("{side}{from}")), at(&format!("{side}{to}"))) else { continue };
            let (p, q) = (m.bones[a].at, m.bones[b].at);
            let d = q - p;
            // Two of them to a limb, for it is thicker above.
            for (t0, t1) in [(0.12, 0.45), (0.45, 0.95)] {
                let mut mid = Vec3::ZERO;
                let mine = |s: &crate::mesh::Skin| s.iter().filter(|e| usize::from(e.0) == a).map(|e| f64::from(e.1)).sum::<f64>() > 0.4;
                let there: Vec<(Vec3, f64)> = skin.pos.iter().zip(&skin.skin).filter(|(_, s)| mine(s)).map(|(x, _)| (*x, (*x - p).dot(d) / d.dot(d))).filter(|(_, t)| (t0..=t1).contains(t)).collect();
                there.iter().for_each(|(x, t)| mid += *x - p - d * *t);
                if there.is_empty() { continue }
                let off = mid / there.len() as f64;
                let mut wide: Vec<f64> = there.iter().map(|(x, t)| (*x - p - d * *t - off).len()).collect();
                wide.sort_by(f64::total_cmp);
                out.push(Ball { bone: a, a: p + d * t0 + off, b: p + d * t1 + off, r: wide[wide.len() * 85 / 100] });
            }
        }
    }
    out
}

/// Gives what hangs in a model its chains, as many as there is room for: a file knows 256 bones.
pub fn hang(m: &mut Model, skin: &Mesh) {
    let pieces: Vec<(usize, &Kind)> = m.parts.iter().enumerate().filter_map(|(i, p)| Some((i, KINDS.iter().find(|k| k.name == p.name)?))).filter(|(i, _)| !m.parts[*i].mesh.pos.is_empty() && m.parts[*i].mesh.skin.len() == m.parts[*i].mesh.pos.len()).collect();
    // An apron goes with the chains of the skirt under it: with its own the two would swing through each other.
    let skirt = pieces.iter().any(|(_, k)| k.name == "skirt");
    let pieces: Vec<(usize, &Kind)> = pieces.into_iter().filter(|(_, k)| k.name != "apron" || !skirt).collect();
    let first = m.balls.len();
    if pieces.is_empty() {
        sleeves(m, first);
        return;
    }
    m.balls.extend(legs(m, skin));
    let legs_end = m.balls.len();
    let body: Vec<usize> = (0..first).filter(|i| ["hips", "spine", "chest", "upperChest"].contains(&m.bones[m.balls[*i].bone].name.as_str())).collect();
    // Which part of the way round a piece covers: an apron has a few chains in front and needs no more room.
    let covers = |part: usize, k: &Kind| {
        let axis = m.bones.iter().find(|b| b.name == k.from).map_or(Vec3::ZERO, |b| b.at);
        let mut met = [false; 40];
        for p in &m.parts[part].mesh.pos { met[((p.x - axis.x).atan2(p.z - axis.z).rem_euclid(TAU) / TAU * 39.99) as usize] = true }
        (met.iter().filter(|b| **b).count() as f64 / 40.0).max(0.2)
    };
    let share: Vec<f64> = pieces.iter().map(|(i, k)| covers(*i, k)).collect();
    // What those that come later are to have left: all they could do with, but no more than an even part.
    let later: Vec<f64> = (0..pieces.len()).map(|n| pieces[n + 1..].iter().zip(&share[n + 1..]).map(|((_, k), s)| (s * k.round as f64).ceil() * (k.down + 1) as f64).sum()).collect();
    let many = pieces.len();
    // Wide sleeves are to have at least the fewest chains they can do with.
    let kept = if m.parts.iter().any(|p| p.name == "sleeves") { bones_of(SLEEVES[SLEEVES.len() - 1]) } else { 0 };
    for (n, (part, k)) in pieces.into_iter().enumerate() {
        let Some(root) = m.bones.iter().position(|b| b.name == k.from) else { continue };
        let axis = m.bones[root].at;
        let g = &m.parts[part].mesh;
        let (low, high) = g.pos.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)));
        let top = high - k.free * (high - low);
        // Below the knee a shin would find its way between chains that hang from the hips alone. So those of
        // a long skirt hang from two bones that turn a good part of the way with the thighs, and only the
        // ones in the middle, before and behind, from the hips.
        let knee = m.bones.iter().find(|b| b.name == "leftLowerLeg").map_or(0.0, |b| b.at.y);
        let long = k.name.ends_with("skirt") && low < knee;
        // Chains fall away where there is no room for all of them; with less than six it is not worth it.
        let room = 254_usize.saturating_sub(m.bones.len() + kept + if long { 2 } else { 0 }) as f64;
        let room = (room - later[n]).max(room / (many - n) as f64);
        let down = if long { 5 } else if (top - low) > 0.62 { k.down + 1 } else { k.down };
        let mut round = k.round;
        while (share[n] * round as f64).ceil() * (down + 1) as f64 > room { round -= 1 }
        if round < 6 || top - low < 0.10 {
            continue;
        }
        let turn = |p: Vec3| (p.x - axis.x).atan2(p.z - axis.z).rem_euclid(TAU);
        // How far off the middle the cloth is, by way round and height.
        let far = |a: f64, y: f64| {
            let (mut sum, mut all) = (0.0, 0.0);
            for p in &g.pos {
                let d = (turn(*p) - a + PI).rem_euclid(TAU) - PI;
                let w = (-(d / 0.16).powi(2) - ((p.y - y) / (0.10 * (top - low)).max(0.02)).powi(2)).exp();
                sum += w * (p.x - axis.x).far(p.z - axis.z);
                all += w;
            }
            (all > 0.35).then(|| sum / all)
        };
        let place = |a: f64, t: f64| { let y = mix(top, low, t); far(a, y).map(|r| v(axis.x + a.sin() * r, y, axis.z + a.cos() * r)) };
        let mut chains: Vec<Option<usize>> = Vec::with_capacity(round);
        let mut made: Vec<(Vec<Vec3>, usize)> = Vec::new();
        for c in 0..round {
            let a = c as f64 / round as f64 * TAU;
            let line: Option<Vec<Vec3>> = (0..=down).map(|j| place(a, j as f64 / down as f64)).collect();
            chains.push(line.map(|l| { made.push((l, c)); made.len() - 1 }));
        }
        if made.len() < 3 {
            continue;
        }
        let halves = long.then(|| {
            ["left", "right"].map(|side| {
                let thigh = format!("{side}UpperLeg");
                let at = m.bones.iter().find(|b| b.name == thigh).map_or(axis, |b| b.at);
                m.bones.push(Bone { name: format!("{HALF}{}_{side}", k.name), parent: Some(root), at, human: false, follows: Some((thigh, 0.85)) });
                m.bones.len() - 1
            })
        });
        let mut starts = Vec::new();
        for (line, c) in &made {
            let start = m.bones.len();
            starts.push(start);
            for (j, p) in line.iter().enumerate() {
                let side = p.x - axis.x;
                let parent = if j > 0 { m.bones.len() - 1 } else { halves.filter(|_| side.abs() > 0.10 * side.far(p.z - axis.z)).map_or(root, |h| h[usize::from(side < 0.0)]) };
                m.bones.push(Bone { name: format!("{}{c}_{j}", k.name), parent: Some(parent), at: *p, human: false, follows: None });
            }
            // Half the way to its neighbour on either side is its to keep clear, as far as there is room at
            // rest: a leg must not pass between two chains.
            let half: Vec<f64> = line[1..].iter().map(|p| 0.55 * (p.x - axis.x).far(p.z - axis.z) * TAU / round as f64).collect();
            let near: Vec<usize> = (first..legs_end).chain(body.iter().copied()).collect();
            let mut meets = Vec::with_capacity(near.len());
            for b in near {
                let ball = Ball { r: m.balls[b].r + if b < legs_end && b >= first { k.over } else { 0.0 }, ..m.balls[b] };
                let gap = line[1..].iter().map(|p| ball.off(*p)).fold(f64::MAX, f64::min);
                if gap > 0.006 && ball.r == m.balls[b].r {
                    meets.push(b);
                } else if b < legs_end && b >= first && ball.r + gap.min(0.006) - 0.006 > 0.45 * ball.r {
                    // Where the cloth lies closer than that a thinner one stands in for it.
                    meets.push(m.balls.len());
                    m.balls.push(Ball { r: ball.r + gap.min(0.006) - 0.006, ..ball });
                }
            }
            let mut own: Vec<f64> = line[1..].iter().zip(&half).map(|(p, h)| meets.iter().map(|b| m.balls[*b].off(*p)).fold(*h, f64::min).max(0.004)).collect();
            own.push(0.0);
            m.springs.push(Spring { name: format!("{}{c}", k.name), bones: (start..start + line.len()).collect(), stiffness: if long { 0.55 * k.stiffness } else { k.stiffness }, drag: k.drag, gravity: if long { 1.6 * k.gravity } else { k.gravity }, limit: 62.0, room: own, meets });
        }
        // Each point goes with the two chains beside it and the two joints above and below it; so does
        // what is sewn on.
        let legs: Vec<usize> = ["leftUpperLeg", "rightUpperLeg", "hips"].iter().filter_map(|n| m.bones.iter().position(|b| b.name == *n)).collect();
        let joints = ["left", "right"].map(|s| ["UpperLeg", "LowerLeg"].map(|n| m.bones.iter().position(|b| b.name == format!("{s}{n}")).unwrap_or(root) as u8));
        let hung = |p: Vec3, s: &crate::mesh::Skin| -> Option<crate::mesh::Skin> {
            // Below the knee it goes with the shin, or the calf of a leg that is left behind would come through it.
            let shin = if long { ramp(knee + 0.10, knee - 0.05, p.y) } else { 0.0 };
            let t = (top - p.y) / (top - low) * down as f64;
            // What is long goes with the legs for the greater part, or a wide step would come through it.
            let free = ramp(-0.35, 0.30, t) * if long { mix(0.35, 0.16, shin) } else { 1.0 };
            if free <= 0.0 {
                return None;
            }
            let a = turn(p) / TAU * round as f64;
            let (c, f) = (a.floor() as usize % round, a.fract());
            let sides = [(chains[c], 1.0 - f), (chains[(c + 1) % round], f)];
            let all: f64 = sides.iter().filter(|e| e.0.is_some()).map(|e| e.1).sum();
            if all < 1e-6 {
                return None;
            }
            let j = (t - 0.5).clamp(0.0, down as f64 - 1.0);
            let (i, h) = (j.floor() as usize, j.fract());
            let mut w: Vec<(u8, f64)> = s.iter().filter(|e| e.1 > 0.0).map(|e| (e.0, f64::from(e.1) * (1.0 - free))).collect();
            if shin > 0.0 {
                // Its left half with the left one, its right half with the right one, and shared where they meet.
                let left = ramp(-0.028, 0.028, p.x);
                let all: f64 = w.iter().map(|e| e.1).sum();
                w.iter_mut().for_each(|e| e.1 *= 1.0 - 0.97 * shin);
                w.extend([(joints[0][1], 0.97 * shin * all * left), (joints[1][1], 0.97 * shin * all * (1.0 - left))]);
            }
            for (chain, k) in sides {
                let Some(n) = chain else { continue };
                for (joint, l) in [(i, 1.0 - h), ((i + 1).min(down - 1), h)] {
                    w.push(((starts[n] + joint) as u8, free * k / all * l));
                }
            }
            Some(crate::body::pack(w))
        };
        for (i, p) in m.parts.iter_mut().enumerate() {
            let sewn = matches!(p.name, "ruffles" | "ribbon" | "buttons" | "pocket" | "belt_end" | "apron") && k.name == "skirt";
            if i != part && !sewn {
                continue;
            }
            for (q, s) in p.mesh.pos.iter().zip(&mut p.mesh.skin) {
                let own = i == part || p.name == "apron" || s.iter().filter(|e| legs.contains(&usize::from(e.0))).map(|e| e.1).sum::<f32>() > 0.6;
                if let Some(new) = own.then(|| hung(*q, s)).flatten() { *s = new }
            }
        }
    }
    sleeves(m, first);
}

/// Inside a skirt that goes all round and falls well below the knee, shins are drawn in: a file has bones for its
/// cloth, not cloth that falls, and the calf of a leg that is left far behind would come through it.
pub fn spare(m: &mut Model, closed: bool) {
    let at = |n: &str| m.bones.iter().find(|b| b.name == n).map(|b| b.at);
    let Some((low, top)) = m.parts.iter().find(|p| p.name == "skirt").map(|p| p.mesh.pos.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)))) else { return };
    // Under any skirt the hips keep a little back: a thigh that is lifted takes them along further than the cloth.
    for p in m.parts.iter_mut().filter(|p| matches!(p.name, "body" | "undershorts")) {
        if p.mesh.nrm.len() != p.mesh.pos.len() { continue }
        for (x, n) in p.mesh.pos.iter_mut().zip(&p.mesh.nrm) {
            let own = ramp(top - 0.015, top - 0.060, x.y) * ramp(low + 0.030, low + 0.110, x.y);
            if own > 0.0 && x.x.abs() < 0.40 { *x = *x - *n * (0.0075 * own) }
        }
    }
    if !closed { return }
    let legs: Vec<[Vec3; 3]> = ["left", "right"].iter().filter_map(|s| Some([at(&format!("{s}UpperLeg"))?, at(&format!("{s}LowerLeg"))?, at(&format!("{s}Foot"))?])).collect();
    let [[hip, knee, foot], _] = legs[..] else { return };
    let shin = knee.y - foot.y;
    if low > knee.y - 0.35 * shin { return }
    for p in m.parts.iter_mut().filter(|p| matches!(p.name, "body" | "socks")) {
        for x in p.mesh.pos.iter_mut().filter(|x| x.y > low && x.y < hip.y) {
            let own = ramp(low + 0.04 * shin, low + 0.28 * shin, x.y) * ramp(knee.y + 0.55 * shin, knee.y + 0.10 * shin, x.y);
            if own <= 0.0 { continue }
            let [a, b, c] = legs[usize::from(x.x < 0.0)];
            let (from, to) = if x.y > b.y { (b, a) } else { (c, b) };
            let mid = from.lerp(to, ((x.y - from.y) / (to.y - from.y)).clamp(0.0, 1.0));
            *x = v(mix(x.x, mid.x, 0.42 * own), x.y, mix(x.z, mid.z, 0.42 * own));
        }
    }
}

/// How many chains there are along a wide sleeve and how many joints each has, by the room there is.
const SLEEVES: [(usize, usize); 4] = [(5, 3), (4, 3), (4, 2), (3, 2)];

/// The bones of both sleeves with that many chains and joints.
fn bones_of((along, down): (usize, usize)) -> usize {
    2 * along * (down + 1)
}

/// Chains for wide sleeves: a few along the forearm on each side, that hang from it.
fn sleeves(m: &mut Model, first: usize) {
    let Some(part) = m.parts.iter().position(|p| p.name == "sleeves") else { return };
    let Some(&(along, down)) = SLEEVES.iter().find(|n| bones_of(**n) + m.bones.len() <= 254) else { return };
    let at = |m: &Model, n: &str| m.bones.iter().position(|b| b.name == n);
    let near: Vec<usize> = (0..m.balls.len()).filter(|i| *i >= first || m.bones.get(m.balls[*i].bone).is_some_and(|b| ["hips", "spine", "chest"].contains(&b.name.as_str()))).collect();
    for (name, s) in [("left", 1.0), ("right", -1.0)] {
        let (Some(upper), Some(lower)) = (at(m, &format!("{name}UpperArm")), at(m, &format!("{name}LowerArm"))) else { continue };
        let (arm, elbow) = (m.bones[upper].at, m.bones[lower].at);
        let g = &m.parts[part].mesh;
        let mine: Vec<Vec3> = g.pos.iter().filter(|p| p.x * s > 0.0).copied().collect();
        let (lo, hi) = mine.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.x * s), a.1.max(p.x * s)));
        // Where it ends there, as seen from the arm: it is cut to hang behind it, not only below.
        let ends = |x: f64| {
            let there: Vec<Vec3> = mine.iter().filter(|p| (p.x * s - x).abs() < 0.6 * (hi - lo) / along as f64).map(|p| v(0.0, p.y - arm.y, p.z - arm.z)).collect();
            let far = there.iter().map(|p| p.len()).fold(0.0, f64::max);
            let last: Vec<&Vec3> = there.iter().filter(|p| p.len() > 0.85 * far).collect();
            last.iter().fold(Vec3::ZERO, |a, p| a + **p) * (1.0 / last.len().max(1) as f64)
        };
        if mine.len() < 12 || hi - lo < 0.05 { continue }
        let place = |k: usize| lo + (hi - lo) * (k as f64 + 0.5) / along as f64;
        let hang: Vec<Vec3> = (0..along).map(|k| ends(place(k))).collect();
        if hang.iter().all(|h| h.len() < 0.10) { continue }
        let mut starts = Vec::new();
        for (k, way) in hang.iter().enumerate() {
            let start = m.bones.len();
            starts.push(start);
            let x = place(k);
            for j in 0..=down {
                let t = j as f64 / down as f64;
                let parent = if j > 0 { m.bones.len() - 1 } else if x > elbow.x * s { lower } else { upper };
                m.bones.push(Bone { name: format!("sleeve_{name}{k}_{j}"), parent: Some(parent), at: v(x * s, arm.y, arm.z) + *way * mix(0.10, 1.0, t), human: false, follows: None });
            }
            let mut room: Vec<f64> = (1..=down).map(|_| 0.010).collect();
            room.push(0.0);
            m.springs.push(Spring { name: format!("sleeve_{name}{k}"), bones: (start..=start + down).collect(), stiffness: 0.22, drag: 0.42, gravity: 0.30, limit: 45.0, room, meets: near.clone() });
        }
        let g = &mut m.parts[part].mesh;
        for (p, w) in g.pos.iter().zip(&mut g.skin).filter(|(p, _)| p.x * s > 0.0) {
            let a = ((p.x * s - lo) / (hi - lo) * along as f64 - 0.5).clamp(0.0, along as f64 - 1.0);
            let (c, f) = ((a as usize).min(along - 2), a - (a as usize).min(along - 2) as f64);
            let way = hang[c] * (1.0 - f) + hang[c + 1] * f;
            let t = (v(0.0, p.y - arm.y, p.z - arm.z).dot(way) / way.dot(way).max(1e-4) - 0.10) / 0.90 * down as f64;
            // It is sewn on by the shoulder, and opens there if it falls as far as at the hand.
            let free = ramp(0.10, 1.10, t) * mix(0.5, 1.0, a / (along as f64 - 1.0));
            if free <= 0.0 { continue }
            let j = (t - 0.5).clamp(0.0, down as f64 - 1.0);
            let (i, h) = ((j as usize).min(down - 1), j.fract());
            let mut new: Vec<(u8, f64)> = w.iter().filter(|e| e.1 > 0.0).map(|e| (e.0, f64::from(e.1) * (1.0 - free))).collect();
            for (n, k) in [(starts[c], 1.0 - f), (starts[c + 1], f)] {
                for (joint, l) in [(i, 1.0 - h), ((i + 1).min(down - 1), h)] { new.push(((n + joint) as u8, free * k * l)) }
            }
            *w = crate::body::pack(new);
        }
    }
}
