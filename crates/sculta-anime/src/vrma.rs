//! Movements and poses as VRM animation files (`.vrma`), which play on any VRM figure: rotations of
//! the humanoid bones against the figure at rest, the way of the hips, and faces.

use crate::faces;
use crate::model::Model;
use crate::pose::{mul, turn, Pose, M3};
use sculta_core::math::Vec3;
use serde_json::{json, Map, Value};

/// A rotation as x, y, z, w.
pub type Quat = [f64; 4];

/// One moment of a movement.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Frame {
    pub time: f64,
    /// Bone by its VRM name and how it is turned against the figure at rest.
    pub turns: Vec<(String, Quat)>,
    /// How far the hips are from where they stand, in metres.
    pub hips: [f64; 3],
    pub faces: Vec<(String, f64)>,
}

pub fn quat(m: &M3) -> Quat {
    let t = m[0][0] + m[1][1] + m[2][2];
    let q = if t > 0.0 {
        let s = (t + 1.0).sqrt() * 2.0;
        [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, 0.25 * s]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [0.25 * s, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [(m[0][1] + m[1][0]) / s, 0.25 * s, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, 0.25 * s, (m[1][0] - m[0][1]) / s]
    };
    let l = q.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-12);
    q.map(|c| c / l)
}

pub fn matrix(q: Quat) -> M3 {
    let l = q.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-12);
    let [x, y, z, w] = q.map(|c| c / l);
    [[1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)], [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)], [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)]]
}

/// A pose as a single moment.
pub fn still(pose: &Pose, faces: &[(String, f64)]) -> Frame {
    let mut turns: Vec<(String, [f64; 3])> = Vec::new();
    for (n, t) in pose {
        match turns.iter_mut().find(|x| x.0 == *n) { Some(x) => (0..3).for_each(|i| x.1[i] += t[i]), None => turns.push((n.clone(), *t)) }
    }
    Frame { time: 0.0, turns: turns.into_iter().map(|(n, t)| (n, quat(&turn(t)))).collect(), hips: [0.0; 3], faces: faces.to_vec() }
}

/// The pose of a moment.
pub fn pose(f: &Frame) -> Pose {
    f.turns.iter().map(|(n, q)| (n.clone(), crate::reach::degrees(&matrix(*q)))).collect()
}

/// Writes a movement made on this figure.
pub fn write(m: &Model, frames: &[Frame]) -> Vec<u8> {
    let bones: Vec<usize> = (0..m.bones.len()).filter(|i| m.bones[*i].human && !matches!(m.bones[*i].name.as_str(), "leftEye" | "rightEye")).collect();
    let place = |i: usize| bones.iter().position(|b| *b == i);
    let mut names: Vec<&str> = frames.iter().flat_map(|f| f.faces.iter().map(|x| x.0.as_str())).collect();
    names.sort_unstable();
    names.dedup();
    // The nearest bone above that is in the file too.
    let above = |i: usize| { let mut p = m.bones[i].parent; while let Some(q) = p { if let Some(k) = place(q) { return Some((k, q)); } p = m.bones[q].parent; } None };
    let mut nodes: Vec<Value> = bones
        .iter()
        .map(|i| {
            let at = m.bones[*i].at - above(*i).map_or(Vec3::ZERO, |a| m.bones[a.1].at);
            let kids: Vec<usize> = bones.iter().enumerate().filter(|(_, b)| above(**b).is_some_and(|a| a.1 == *i)).map(|x| x.0).collect();
            let mut n = json!({ "name": m.bones[*i].name, "translation": [at.x as f32, at.y as f32, at.z as f32] });
            if !kids.is_empty() {
                n["children"] = json!(kids);
            }
            n
        })
        .collect();
    let first = nodes.len();
    nodes.extend(names.iter().map(|n| json!({ "name": n, "translation": [0.0, 0.0, 0.0] })));
    let (mut bytes, mut views, mut accessors): (Vec<u8>, Vec<Value>, Vec<Value>) = Default::default();
    let mut put = |rows: Vec<f32>, wide: usize, kind: &str, ends: bool| {
        views.push(json!({ "buffer": 0, "byteOffset": bytes.len(), "byteLength": rows.len() * 4 }));
        let mut a = json!({ "bufferView": views.len() - 1, "componentType": 5126, "count": rows.len() / wide, "type": kind });
        if ends {
            a["min"] = json!([rows.iter().copied().fold(f32::MAX, f32::min)]);
            a["max"] = json!([rows.iter().copied().fold(f32::MIN, f32::max)]);
        }
        accessors.push(a);
        rows.iter().for_each(|v| bytes.extend(v.to_le_bytes()));
        accessors.len() - 1
    };
    let time = put(frames.iter().map(|f| f.time as f32).collect(), 1, "SCALAR", true);
    let (mut channels, mut samplers) = (Vec::new(), Vec::new());
    let mut track = |node: usize, path: &str, output: usize| {
        samplers.push(json!({ "input": time, "output": output, "interpolation": "LINEAR" }));
        channels.push(json!({ "sampler": samplers.len() - 1, "target": { "node": node, "path": path } }));
    };
    for (k, i) in bones.iter().enumerate() {
        let name = &m.bones[*i].name;
        if !frames.iter().any(|f| f.turns.iter().any(|t| t.0 == *name)) {
            continue;
        }
        let mut last = [0.0, 0.0, 0.0, 1.0];
        let mut rows = Vec::with_capacity(frames.len() * 4);
        for f in frames {
            let mut q = f.turns.iter().find(|t| t.0 == *name).map_or([0.0, 0.0, 0.0, 1.0], |t| t.1);
            // The same rotation has two signs; the nearer one turns the short way.
            if (0..4).map(|i| q[i] * last[i]).sum::<f64>() < 0.0 {
                q = q.map(|c| -c);
            }
            last = q;
            rows.extend(q.map(|c| c as f32));
        }
        track(k, "rotation", put(rows, 4, "VEC4", false));
    }
    if let Some(hips) = bones.iter().position(|i| m.bones[*i].name == "hips") {
        let at = m.bones[bones[hips]].at;
        track(hips, "translation", put(frames.iter().flat_map(|f| [at.x + f.hips[0], at.y + f.hips[1], at.z + f.hips[2]].map(|c| c as f32)).collect(), 3, "VEC3", false));
    }
    for (k, n) in names.iter().enumerate() {
        track(first + k, "translation", put(frames.iter().flat_map(|f| [f.faces.iter().find(|x| x.0 == *n).map_or(0.0, |x| x.1) as f32, 0.0, 0.0]).collect(), 3, "VEC3", false));
    }
    let human: Map<String, Value> = bones.iter().enumerate().map(|(k, i)| (m.bones[*i].name.clone(), json!({ "node": k }))).collect();
    let mut face: [Map<String, Value>; 2] = Default::default();
    for (k, n) in names.iter().enumerate() {
        face[usize::from(!faces::PRESETS.contains(n))].insert((*n).to_string(), json!({ "node": first + k }));
    }
    let [preset, custom] = face;
    let mut ext = json!({ "specVersion": "1.0", "humanoid": { "humanBones": human } });
    if !names.is_empty() {
        ext["expressions"] = json!({ "preset": preset, "custom": custom });
    }
    let roots: Vec<usize> = bones.iter().enumerate().filter(|(_, i)| above(**i).is_none()).map(|x| x.0).chain(first..nodes.len()).collect();
    let doc = json!({
        "asset": { "version": "2.0", "generator": "Sculta" },
        "extensionsUsed": ["VRMC_vrm_animation"],
        "extensions": { "VRMC_vrm_animation": ext },
        "scene": 0, "scenes": [{ "nodes": roots }], "nodes": nodes,
        "animations": [{ "name": m.name, "channels": channels, "samplers": samplers }],
        "accessors": accessors, "bufferViews": views, "buffers": [{ "byteLength": bytes.len() }]
    });
    crate::vrm::packed(&doc, bytes)
}

/// Reads a movement, at most `most` moments of it, with every rotation against a figure at rest and the way
/// of the hips in shares of their height.
pub fn read(data: &[u8], most: usize) -> Result<Vec<Frame>, String> {
    let bad = |w: &str| format!("the animation cannot be read: {w}");
    let word = |i: usize| data.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    if data.get(..4) != Some(b"glTF") {
        return Err(bad("it is not a .vrma file"));
    }
    let long = word(12).ok_or_else(|| bad("it ends too early"))?;
    let j: Value = serde_json::from_slice(data.get(20..20 + long).ok_or_else(|| bad("it ends too early"))?).map_err(|e| bad(&e.to_string()))?;
    let bin = data.get(28 + long..).unwrap_or(&[]);
    let ext = &j["extensions"]["VRMC_vrm_animation"];
    let human = ext["humanoid"]["humanBones"].as_object().ok_or_else(|| bad("it is no VRM animation"))?;
    let nodes = j["nodes"].as_array().ok_or_else(|| bad("it has no bones"))?;
    let size = |v: &Value| v.as_u64().map(|n| n as usize);
    let floats = |i: &Value| -> Option<Vec<f64>> {
        let a = &j["accessors"][size(i)?];
        let v = &j["bufferViews"][size(&a["bufferView"])?];
        let wide = match a["type"].as_str()? { "SCALAR" => 1, "VEC3" => 3, "VEC4" => 4, _ => return None };
        let (kind, count) = (size(&a["componentType"])?, size(&a["count"])?.min(1_000_000));
        let bytes = match kind { 5126 => 4, 5122 | 5123 => 2, 5120 | 5121 => 1, _ => return None };
        let from = size(&v["byteOffset"]).unwrap_or(0) + size(&a["byteOffset"]).unwrap_or(0);
        let step = size(&v["byteStride"]).unwrap_or(wide * bytes);
        (0..count * wide)
            .map(|k| {
                let at = from + k / wide * step + k % wide * bytes;
                let b = bin.get(at..at + bytes)?;
                Some(match kind {
                    5126 => f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]])),
                    5122 => (f64::from(i16::from_le_bytes([b[0], b[1]])) / 32767.0).max(-1.0),
                    5123 => f64::from(u16::from_le_bytes([b[0], b[1]])) / 65535.0,
                    5120 => (f64::from(b[0] as i8) / 127.0).max(-1.0),
                    _ => f64::from(b[0]) / 255.0,
                })
            })
            .collect()
    };
    let list = |v: &Value| v.as_array().map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<f64>>());
    let parent = |i: usize| nodes.iter().position(|n| n["children"].as_array().is_some_and(|c| c.iter().any(|k| size(k) == Some(i))));
    // How a bone lies in the file at rest, against the world.
    let lies = |mut i: usize| {
        let mut m = turn([0.0; 3]);
        for _ in 0..nodes.len() {
            if let Some(q) = list(&nodes[i]["rotation"]).filter(|q| q.len() == 4) {
                m = mul(&matrix([q[0], q[1], q[2], q[3]]), &m);
            }
            match parent(i) { Some(p) => i = p, None => break }
        }
        m
    };
    let tracks = j["animations"][0]["channels"].as_array().ok_or_else(|| bad("nothing moves in it"))?;
    // Times, values, how many numbers belong to one, and whether they come with tangents.
    type Track = (Vec<f64>, Vec<f64>, usize, bool, bool);
    let track = |node: usize, path: &str| -> Option<Track> {
        let c = tracks.iter().find(|c| size(&c["target"]["node"]) == Some(node) && c["target"]["path"] == path)?;
        let s = &j["animations"][0]["samplers"][size(&c["sampler"])?];
        let how = s["interpolation"].as_str().unwrap_or("LINEAR");
        let (t, v) = (floats(&s["input"])?, floats(&s["output"])?);
        let wide = if path == "rotation" { 4 } else { 3 };
        (!t.is_empty() && v.len() >= t.len() * wide).then_some((t, v, wide, how == "CUBICSPLINE", how == "STEP"))
    };
    let at = |(t, v, wide, tangents, steps): &Track, now: f64| -> Vec<f64> {
        let k = t.iter().rposition(|x| *x <= now).unwrap_or(0);
        let n = (k + 1).min(t.len() - 1);
        let f = if n == k || *steps { 0.0 } else { ((now - t[k]) / (t[n] - t[k]).max(1e-9)).clamp(0.0, 1.0) };
        let row = |k: usize| if *tangents { &v[(3 * k + 1) * wide..(3 * k + 2) * wide] } else { &v[k * wide..(k + 1) * wide] };
        let (a, b) = (row(k), row(n));
        let sign = if *wide == 4 && a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
        a.iter().zip(b).map(|(a, b)| a + (b * sign - a) * f).collect()
    };
    let mut bones = Vec::new();
    for (name, b) in human {
        let Some(node) = size(&b["node"]).filter(|n| *n < nodes.len()) else { continue };
        if let Some(t) = track(node, "rotation") {
            let (own, up) = (lies(node), parent(node).map_or(turn([0.0; 3]), lies));
            bones.push((name.clone(), t, own, up));
        }
    }
    let hips = human.get("hips").and_then(|b| size(&b["node"])).and_then(|n| Some((track(n, "translation")?, list(&nodes[n]["translation"])?, n)));
    // Taller figures take longer steps.
    let tall = hips.as_ref().map_or(1.0, |(_, at, _)| at.get(1).copied().unwrap_or(1.0).abs().max(0.1));
    let mut faces = Vec::new();
    for kind in ["preset", "custom"] {
        for (name, b) in ext["expressions"][kind].as_object().into_iter().flatten() {
            if let Some(t) = size(&b["node"]).and_then(|n| track(n, "translation")) {
                faces.push((name.clone(), t));
            }
        }
    }
    let end = bones.iter().map(|b| &b.1).chain(hips.iter().map(|h| &h.0)).chain(faces.iter().map(|f| &f.1)).filter_map(|t| t.0.last()).copied().fold(0.0, f64::max);
    if bones.is_empty() && faces.is_empty() {
        return Err(bad("none of its bones move"));
    }
    let count = ((end * 30.0).ceil() as usize + 1).clamp(1, most.max(1));
    Ok((0..count)
        .map(|i| {
            let time = if count > 1 { end * i as f64 / (count - 1) as f64 } else { 0.0 };
            let turns = bones
                .iter()
                .map(|(name, t, own, up)| {
                    let q = at(t, time);
                    let m = mul(&mul(up, &matrix([q[0], q[1], q[2], q[3]])), &{ let mut o = turn([0.0; 3]); (0..9).for_each(|k| o[k / 3][k % 3] = own[k % 3][k / 3]); o });
                    (name.clone(), quat(&m))
                })
                .collect();
            let way = hips.as_ref().map_or([0.0; 3], |(t, rest, _)| { let p = at(t, time); [0, 1, 2].map(|k| (p[k] - rest.get(k).copied().unwrap_or(0.0)) / tall) });
            Frame { time, turns, hips: way, faces: faces.iter().map(|(n, t)| (n.clone(), at(t, time)[0].clamp(0.0, 1.0))).collect() }
        })
        .collect())
}
