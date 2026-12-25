//! VRM 1.0 (a glTF binary with a humanoid skeleton, toon materials and face expressions). The same
//! bytes named `.glb` open in any glTF viewer.

use crate::model::Model;
use crate::paint::Rgb;
use sculta_core::math::Vec3;
use serde_json::{json, Map, Value};

#[derive(Default)]
struct Buffer {
    bytes: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Buffer {
    fn view(&mut self, data: &[u8], target: Option<u32>) -> usize {
        while self.bytes.len() % 4 != 0 {
            self.bytes.push(0);
        }
        let mut v = json!({ "buffer": 0, "byteOffset": self.bytes.len(), "byteLength": data.len() });
        if let Some(t) = target {
            v["target"] = json!(t);
        }
        self.bytes.extend_from_slice(data);
        self.views.push(v);
        self.views.len() - 1
    }

    fn floats<const N: usize>(&mut self, rows: impl Iterator<Item = [f32; N]> + Clone, kind: &str, bounds: bool) -> usize {
        let data: Vec<u8> = rows.clone().flatten().flat_map(f32::to_le_bytes).collect();
        let count = data.len() / (4 * N);
        let view = self.view(&data, (kind != "MAT4").then_some(34962));
        let mut a = json!({ "bufferView": view, "componentType": 5126, "count": count, "type": kind });
        if bounds {
            let fold = |init: f32, f: fn(f32, f32) -> f32| {
                rows.clone().fold([init; N], |mut m, r| {
                    (0..N).for_each(|i| m[i] = f(m[i], r[i]));
                    m
                })
            };
            a["min"] = json!(fold(f32::MAX, f32::min).to_vec());
            a["max"] = json!(fold(f32::MIN, f32::max).to_vec());
        }
        self.accessors.push(a);
        self.accessors.len() - 1
    }
}

fn vec3(p: &Vec3) -> [f32; 3] {
    [p.x as f32, p.y as f32, p.z as f32]
}

fn linear(c: Rgb) -> Rgb {
    c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) })
}

pub fn write(m: &Model) -> Vec<u8> {
    let mut b = Buffer::default();
    let bones = m.bones.len();
    // Nodes: bones first, then one node per part.
    let mut nodes: Vec<Value> = m
        .bones
        .iter()
        .enumerate()
        .map(|(i, bone)| {
            let base = bone.parent.map_or(Vec3::ZERO, |p| m.bones[p].at);
            let kids: Vec<usize> = (0..bones).filter(|k| m.bones[*k].parent == Some(i)).collect();
            let mut n = json!({ "name": bone.name, "translation": vec3(&(bone.at - base)) });
            if !kids.is_empty() {
                n["children"] = json!(kids);
            }
            if let Some(from) = bone.follows.as_ref().and_then(|(name, share)| Some((m.bones.iter().position(|b| b.name == *name)?, share))) {
                n["extensions"] = json!({ "VRMC_node_constraint": { "specVersion": "1.0", "constraint": { "roll": { "source": from.0, "rollAxis": "X", "weight": from.1 } } } });
            }
            n
        })
        .collect();

    let mut meshes = Vec::new();
    for (k, part) in m.parts.iter().enumerate() {
        let g = &part.mesh;
        let mut attr = json!({
            "POSITION": b.floats(g.pos.iter().map(vec3), "VEC3", true),
            "NORMAL": b.floats(g.nrm.iter().map(vec3), "VEC3", false),
            "TEXCOORD_0": b.floats(g.uv.iter().map(|u| [u[0], 1.0 - u[1]]), "VEC2", false),
        });
        if !g.skin.is_empty() {
            let joints: Vec<u8> = g.skin.iter().flat_map(|s| s.map(|(j, w)| if w > 0.0 { j } else { 0 })).collect();
            let view = b.view(&joints, Some(34962));
            b.accessors.push(json!({ "bufferView": view, "componentType": 5121, "count": g.skin.len(), "type": "VEC4" }));
            attr["JOINTS_0"] = json!(b.accessors.len() - 1);
            attr["WEIGHTS_0"] = json!(b.floats(g.skin.iter().map(|s| s.map(|(_, w)| w)), "VEC4", false));
        }
        let index: Vec<u8> = g.triangles().flatten().flat_map(u32::to_le_bytes).collect();
        let view = b.view(&index, Some(34963));
        b.accessors.push(json!({ "bufferView": view, "componentType": 5125, "count": index.len() / 4, "type": "SCALAR" }));
        let mut prim = json!({ "attributes": attr, "indices": b.accessors.len() - 1, "material": part.toon });
        let mut names = Vec::new();
        let mut targets = Vec::new();
        for s in &m.shapes {
            if let Some((_, d)) = s.moves.iter().find(|(p, _)| *p == k) {
                names.push(s.name);
                targets.push(json!({ "POSITION": b.floats(d.iter().map(vec3), "VEC3", true) }));
            }
        }
        let mut mesh = json!({ "name": part.name });
        if !targets.is_empty() {
            prim["targets"] = json!(targets);
            mesh["extras"] = json!({ "targetNames": names });
        }
        mesh["primitives"] = json!([prim]);
        meshes.push(mesh);
        let mut node = json!({ "name": part.name, "mesh": k });
        if !g.skin.is_empty() {
            node["skin"] = json!(0);
        }
        nodes.push(node);
    }

    let inverse = b.floats(
        m.bones.iter().map(|n| {
            let p = vec3(&n.at);
            [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., -p[0], -p[1], -p[2], 1.]
        }),
        "MAT4",
        false,
    );

    let mut images = Vec::new();
    let mut materials = Vec::new();
    for t in &m.toons {
        let view = b.view(t.image.png(), None);
        images.push(json!({ "name": t.name, "mimeType": "image/png", "bufferView": view }));
        let tex = json!({ "index": images.len() - 1 });
        let mask = t.line_mask.as_ref().map(|i| {
            let view = b.view(i.png(), None);
            images.push(json!({ "name": format!("{}_line", t.name), "mimeType": "image/png", "bufferView": view }));
            json!({ "index": images.len() - 1 })
        });
        let mut mat = json!({
            "name": t.name,
            "doubleSided": t.double_sided,
            "pbrMetallicRoughness": { "baseColorTexture": tex, "metallicFactor": 0.0, "roughnessFactor": 1.0 },
            "extensions": {
                "KHR_materials_unlit": {},
                "VRMC_materials_mtoon": {
                    "specVersion": "1.0",
                    "shadeColorFactor": linear(t.shade),
                    "shadeMultiplyTexture": tex,
                    "shadingShiftFactor": -0.05,
                    "shadingToonyFactor": 0.95,
                    "giEqualizationFactor": 0.9,
                    "outlineWidthMode": if t.line > 0.0 { "worldCoordinates" } else { "none" },
                    "outlineWidthFactor": t.line,
                    "outlineColorFactor": linear(t.ink),
                    "outlineLightingMixFactor": 0.0
                }
            }
        });
        if let Some(i) = mask {
            mat["extensions"]["VRMC_materials_mtoon"]["outlineWidthMultiplyTexture"] = i;
        }
        materials.push(mat);
    }

    let human: Map<String, Value> =
        m.bones.iter().enumerate().filter(|(_, n)| n.human).map(|(i, n)| (n.name.clone(), json!({ "node": i }))).collect();
    let (custom, preset): (Map<String, Value>, Map<String, Value>) = m
        .shapes
        .iter()
        .map(|s| {
            let binds: Vec<Value> = s
                .moves
                .iter()
                .map(|(part, _)| {
                    let index = m.shapes.iter().take_while(|o| o.name != s.name).filter(|o| o.moves.iter().any(|x| x.0 == *part)).count();
                    json!({ "node": bones + part, "index": index, "weight": 1.0 })
                })
                .collect();
            (s.name.to_string(), json!({ "isBinary": false, "morphTargetBinds": binds }))
        })
        .partition(|(n, _)| crate::parts::OWN_FACES.contains(&n.as_str()));
    // Hair that swings. Every ball is a group of its own, so that each chain meets only those it
    // hangs clear of.
    let from = |b: &crate::model::Ball, p: Vec3| vec3(&(p - m.bones[b.bone].at));
    let balls: Vec<Value> = m.balls.iter().map(|b| json!({ "node": b.bone, "shape": { "capsule": { "offset": from(b, b.a), "radius": b.r, "tail": from(b, b.b) } } })).collect();
    let groups: Vec<Value> = (0..balls.len()).map(|i| json!({ "name": format!("body{i}"), "colliders": [i] })).collect();
    let springs: Vec<Value> = m
        .springs
        .iter()
        .map(|s| {
            let joints: Vec<Value> = s
                .bones
                .iter()
                .zip(&s.room)
                .map(|(n, room)| {
                    json!({ "node": n, "hitRadius": room, "stiffness": s.stiffness, "gravityPower": s.gravity, "gravityDir": [0.0, -1.0, 0.0], "dragForce": s.drag,
                        "extensions": { "VRMC_springBone_limit": { "specVersion": "1.0-draft", "limit": { "cone": { "angle": s.limit.to_radians() } } } } })
                })
                .collect();
            json!({ "name": s.name, "joints": joints, "colliderGroups": s.meets })
        })
        .collect();

    let roots: Vec<usize> = (0..nodes.len()).filter(|i| *i >= bones || m.bones[*i].parent.is_none()).collect();
    let mut used = vec!["KHR_materials_unlit", "VRMC_vrm", "VRMC_materials_mtoon"];
    // Whoever stands 30 degrees aside is looked at as far as the eyes turn.
    let reach = |k: usize| json!({ "inputMaxValue": 30.0, "outputScale": crate::pose::LOOK[k] });
    let mut ext = json!({
        "VRMC_vrm": {
            "specVersion": "1.0",
            "meta": {
                "name": m.name,
                "version": "1",
                "authors": ["Sculta"],
                "licenseUrl": "https://vrm.dev/licenses/1.0/",
                "avatarPermission": "everyone",
                "commercialUsage": "corporation",
                "creditNotation": "unnecessary",
                "allowRedistribution": true,
                "modification": "allowModificationRedistribution"
            },
            "humanoid": { "humanBones": human },
            "lookAt": {
                "offsetFromHeadBone": [0.0, 0.06, 0.0],
                "type": "bone",
                "rangeMapHorizontalInner": reach(0),
                "rangeMapHorizontalOuter": reach(0),
                "rangeMapVerticalDown": reach(1),
                "rangeMapVerticalUp": reach(1)
            },
            "expressions": { "preset": preset, "custom": custom }
        }
    });
    if m.bones.iter().any(|b| b.follows.is_some()) {
        used.push("VRMC_node_constraint");
    }
    if !springs.is_empty() {
        used.extend(["VRMC_springBone", "VRMC_springBone_limit"]);
        ext["VRMC_springBone"] = json!({ "specVersion": "1.0", "colliders": balls, "colliderGroups": groups, "springs": springs });
    }
    while b.bytes.len() % 4 != 0 {
        b.bytes.push(0);
    }
    let textures: Vec<Value> = (0..images.len()).map(|i| json!({ "source": i, "sampler": 0 })).collect();
    let doc = json!({
        "asset": { "version": "2.0", "generator": "Sculta" },
        "extensionsUsed": used,
        "extensions": ext,
        "scene": 0,
        "scenes": [{ "nodes": roots }],
        "nodes": nodes,
        "meshes": meshes,
        "skins": [{ "joints": (0..bones).collect::<Vec<_>>(), "inverseBindMatrices": inverse, "skeleton": 0 }],
        "materials": materials,
        "textures": textures,
        "images": images,
        "samplers": [{ "magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 33071 }],
        "accessors": b.accessors,
        "bufferViews": b.views,
        "buffers": [{ "byteLength": b.bytes.len() }]
    });
    let mut text = doc.to_string().into_bytes();
    while text.len() % 4 != 0 {
        text.push(b' ');
    }
    let total = 12 + 8 + text.len() + 8 + b.bytes.len();
    let mut out = Vec::with_capacity(total);
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend((total as u32).to_le_bytes());
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(b"JSON");
    out.extend(text);
    out.extend((b.bytes.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(b.bytes);
    out
}
