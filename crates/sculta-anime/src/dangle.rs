//! Bones for what hangs: short skirts, the tails of coats, capes and aprons. A file carries no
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
    if pieces.is_empty() {
        return;
    }
    let first = m.balls.len();
    m.balls.extend(legs(m, skin));
    let legs_end = m.balls.len();
    let body: Vec<usize> = (0..first).filter(|i| ["hips", "spine", "chest", "upperChest"].contains(&m.bones[m.balls[*i].bone].name.as_str())).collect();
    let many = pieces.len();
    for (n, (part, k)) in pieces.into_iter().enumerate() {
        let Some(root) = m.bones.iter().position(|b| b.name == k.from) else { continue };
        let axis = m.bones[root].at;
        let g = &m.parts[part].mesh;
        let (low, high) = g.pos.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)));
        let top = high - k.free * (high - low);
        // Below the knee a shin finds its way between chains: long skirts do better when each half goes
        // with the leg that is under it, as they are bound already.
        let knee = m.bones.iter().find(|b| b.name == "leftLowerLeg").map_or(0.0, |b| b.at.y);
        if k.name.ends_with("skirt") && low < knee {
            continue;
        }
        // Chains fall away where there is no room for all of them; with less than six it is not worth it.
        let room = 254_usize.saturating_sub(m.bones.len()) / (many - n);
        let down = if (top - low) > 0.62 { k.down + 1 } else { k.down };
        let mut round = k.round;
        while round * (down + 1) > room { round -= 1 }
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
        let mut starts = Vec::new();
        for (line, c) in &made {
            let start = m.bones.len();
            starts.push(start);
            for (j, p) in line.iter().enumerate() {
                let parent = if j == 0 { root } else { m.bones.len() - 1 };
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
            m.springs.push(Spring { name: format!("{}{c}", k.name), bones: (start..start + line.len()).collect(), stiffness: k.stiffness, drag: k.drag, gravity: k.gravity, limit: 62.0, room: own, meets });
        }
        // Each point goes with the two chains beside it and the two joints above and below it; so does
        // what is sewn on.
        let legs: Vec<usize> = ["leftUpperLeg", "rightUpperLeg", "hips"].iter().filter_map(|n| m.bones.iter().position(|b| b.name == *n)).collect();
        let hung = |p: Vec3, s: &crate::mesh::Skin| -> Option<crate::mesh::Skin> {
            let t = (top - p.y) / (top - low) * down as f64;
            let free = ramp(-0.35, 0.30, t);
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
            for (chain, k) in sides {
                let Some(n) = chain else { continue };
                for (joint, l) in [(i, 1.0 - h), ((i + 1).min(down - 1), h)] {
                    w.push(((starts[n] + joint) as u8, free * k / all * l));
                }
            }
            Some(crate::body::pack(w))
        };
        for (i, p) in m.parts.iter_mut().enumerate() {
            let sewn = matches!(p.name, "ruffles" | "ribbon" | "buttons" | "pocket" | "belt_end") && k.name == "skirt";
            if i != part && !sewn {
                continue;
            }
            for (q, s) in p.mesh.pos.iter().zip(&mut p.mesh.skin) {
                let own = i == part || s.iter().filter(|e| legs.contains(&usize::from(e.0))).map(|e| e.1).sum::<f32>() > 0.6;
                if let Some(new) = own.then(|| hung(*q, s)).flatten() { *s = new }
            }
        }
    }
}
