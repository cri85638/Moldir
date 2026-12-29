//! VRM 1.0 (a glTF binary with a humanoid skeleton, toon materials and face expressions). The same
//! bytes named `.glb` open in any glTF viewer.

use crate::mesh::Far;
use crate::faces;
use crate::file::FileOptions;
use crate::model::Model;
use crate::paint::{Image, Rgb};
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

    /// How far points move. Where most of them stay, only the others are written.
    fn moves(&mut self, d: &[Vec3]) -> usize {
        let on: Vec<(usize, [f32; 3])> = d.iter().map(vec3).enumerate().filter(|(_, p)| p.iter().any(|c| c.abs() > 1e-6)).collect();
        if on.len() * 4 > d.len() * 3 || on.is_empty() {
            return self.floats(d.iter().map(vec3), "VEC3", true);
        }
        let small = d.len() <= 65_535;
        let which: Vec<u8> = on.iter().flat_map(|(i, _)| if small { (*i as u16).to_le_bytes().to_vec() } else { (*i as u32).to_le_bytes().to_vec() }).collect();
        let far: Vec<u8> = on.iter().flat_map(|(_, p)| *p).flat_map(f32::to_le_bytes).collect();
        let (which, far) = (self.view(&which, None), self.view(&far, None));
        let end = |f: fn(f32, f32) -> f32| [0, 1, 2].map(|k| on.iter().map(|(_, p)| p[k]).fold(0.0, f));
        self.accessors.push(json!({
            "componentType": 5126, "count": d.len(), "type": "VEC3", "min": end(f32::min), "max": end(f32::max),
            "sparse": { "count": on.len(), "indices": { "bufferView": which, "componentType": if small { 5123 } else { 5125 } }, "values": { "bufferView": far } }
        }));
        self.accessors.len() - 1
    }
}

/// How much sooner the deepest furrow of cloth turns to shade than the cloth around it.
pub const SHUT: f64 = 0.45;

/// The name of a movement in the list of expressions: those of face tracking start with a capital there.
fn listed(name: &str) -> String {
    if faces::TRACKED.iter().any(|t| t.0 == name) { name[..1].to_uppercase() + &name[1..] } else { name.into() }
}

fn vec3(p: &Vec3) -> [f32; 3] {
    [p.x as f32, p.y as f32, p.z as f32]
}

pub(crate) fn linear(c: Rgb) -> Rgb {
    c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).raised(2.4) })
}

pub fn write(m: &Model) -> Vec<u8> {
    write_as(m, &FileOptions::default(), None)
}

/// The figure as VRM 0.x has it: it looks the other way.
fn about_face(m: &Model) -> Model {
    let turn = |p: &mut Vec3| (p.x, p.z) = (-p.x, -p.z);
    let mut m = m.clone();
    for p in &mut m.parts {
        p.mesh.pos.iter_mut().chain(&mut p.mesh.nrm).for_each(turn);
    }
    m.bones.iter_mut().for_each(|b| turn(&mut b.at));
    m.shapes.iter_mut().flat_map(|s| &mut s.moves).flat_map(|x| &mut x.1).for_each(turn);
    m.balls.iter_mut().for_each(|b| { turn(&mut b.a); turn(&mut b.b) });
    m
}

/// The file as it is asked for; `face` is a small picture of the character.
pub fn write_as(m: &Model, o: &FileOptions, face: Option<&Image>) -> Vec<u8> {
    written(m, o, face, false)
}

/// The file with a single dot in place of every picture, for who gets them another way.
pub fn write_blank(m: &Model) -> Vec<u8> {
    written(m, &FileOptions::default(), None, true)
}

fn written(m: &Model, o: &FileOptions, face: Option<&Image>, blank: bool) -> Vec<u8> {
    let turned;
    let m = if o.old { turned = about_face(m); &turned } else { m };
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
            if let Some(from) = bone.follows.as_ref().filter(|_| !o.old).and_then(|(name, share)| Some((m.bones.iter().position(|b| b.name == *name)?, share))) {
                let how = if bone.name.starts_with(crate::dangle::HALF) { json!({ "rotation": { "source": from.0, "weight": from.1 } }) } else { json!({ "roll": { "source": from.0, "rollAxis": "X", "weight": from.1 } }) };
                n["extensions"] = json!({ "VRMC_node_constraint": { "specVersion": "1.0", "constraint": how } });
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
                targets.push(json!({ "POSITION": b.moves(d) }));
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
    let mut older = Vec::new();
    let mut shared = Vec::new();
    let dot = Image::flat([1.0; 3]);
    if !blank {
        // To press them takes long, and each keeps what came of it.
        let all: Vec<&Image> = m.toons.iter().flat_map(|t| std::iter::once(&t.image).chain(&t.line_mask)).chain(&m.shades).chain(m.baked.iter().flatten().flat_map(|k| [&k.normal, &k.occlusion, &k.height])).collect();
        crate::cache::each(&all, |i| { i.png(); });
    }
    for (n, t) in m.toons.iter().enumerate() {
        // Pieces laid together share their pictures.
        let mut put = |i: &Image, name: String, b: &mut Buffer, images: &mut Vec<Value>| {
            if let Some((_, k)) = shared.iter().find(|s: &&(Image, usize)| blank || s.0.is(i)) {
                return json!({ "index": k });
            }
            let i = if blank { &dot } else { i };
            let view = b.view(i.png(), None);
            images.push(json!({ "name": name, "mimeType": "image/png", "bufferView": view }));
            if blank || !m.shades.is_empty() {
                shared.push((i.clone(), images.len() - 1));
            }
            json!({ "index": images.len() - 1 })
        };
        let tex = put(&t.image, t.name.into(), &mut b, &mut images);
        let mask = t.line_mask.as_ref().map(|i| put(i, format!("{}_line", t.name), &mut b, &mut images));
        let shade = m.shades.get(n).map_or_else(|| tex.clone(), |i| put(i, format!("{}_shade", t.name), &mut b, &mut images));
        let mut mat = json!({
            "name": t.name,
            "doubleSided": t.double_sided,
            "pbrMetallicRoughness": { "baseColorTexture": tex, "metallicFactor": 0.0, "roughnessFactor": 1.0 },
            "extensions": {
                "KHR_materials_unlit": {},
                "VRMC_materials_mtoon": {
                    "specVersion": "1.0",
                    "shadeColorFactor": linear(t.shade),
                    "shadeMultiplyTexture": shade,
                    "shadingShiftFactor": -0.05,
                    "shadingToonyFactor": 0.95,
                    "giEqualizationFactor": 0.9,
                    "outlineWidthMode": if t.line > 0.0 { "worldCoordinates" } else { "none" },
                    "outlineWidthFactor": t.line,
                    "outlineColorFactor": linear(t.ink),
                    "outlineLightingMixFactor": if m.shades.is_empty() { 0.0 } else { 1.0 }
                }
            }
        });
        if let Some(i) = mask {
            mat["extensions"]["VRMC_materials_mtoon"]["outlineWidthMultiplyTexture"] = i;
        }
        // What clothes have besides their colours. Their occlusion also draws the furrows into the shade
        // of viewers with two tones; the format knows no displacement, so that is told apart.
        if let Some(k) = m.baked.get(n).and_then(Option::as_ref).filter(|_| !blank) {
            let mut own = |i: &Image, what: &str| put(i, format!("{}_{what}", t.name), &mut b, &mut images)["index"].clone();
            let (normal, occlusion, height) = (own(&k.normal, "normal"), own(&k.occlusion, "occlusion"), own(&k.height, "displacement"));
            mat["normalTexture"] = json!({ "index": normal, "scale": 1.0 });
            mat["occlusionTexture"] = json!({ "index": occlusion, "strength": 1.0 });
            mat["extras"] = json!({ "displacementTexture": { "index": height }, "displacementScale": k.deep, "displacementBias": -0.5 * k.deep });
            mat["extensions"]["VRMC_materials_mtoon"]["shadingShiftTexture"] = json!({ "index": occlusion, "scale": SHUT });
        }
        if let Some(half) = t.image.holes() {
            mat["alphaMode"] = json!(if half { "BLEND" } else { "MASK" });
            if half {
                mat["extensions"]["VRMC_materials_mtoon"]["transparentWithZWrite"] = json!(true);
            } else {
                mat["alphaCutoff"] = json!(0.5);
            }
        }
        {
            let l = m.light(n);
            let toon = &mut mat["extensions"]["VRMC_materials_mtoon"];
            let mapped = !toon["shadingShiftTexture"].is_null();
            (toon["shadingShiftFactor"], toon["shadingToonyFactor"]) = (json!(l.shift - if mapped { SHUT } else { 0.0 }), json!(1.0 - l.soft));
            if l.rim != [0.0; 3] {
                (toon["parametricRimColorFactor"], toon["parametricRimFresnelPowerFactor"], toon["rimLightingMixFactor"]) = (json!(linear(l.rim)), json!(l.narrow), json!(0.5));
            }
            if l.glow != [0.0; 3] {
                mat["emissiveFactor"] = json!(linear(l.glow.map(|c| c.min(1.0))));
            }
        }
        if o.old {
            older.push(crate::vrm0::material(t, &m.light(n), &mat, !m.shades.is_empty()));
            mat["extensions"] = json!({ "KHR_materials_unlit": {} });
        }
        materials.push(mat);
    }
    let face = face.map(|i| {
        let view = b.view(i.png(), None);
        images.push(json!({ "name": "thumbnail", "mimeType": "image/png", "bufferView": view }));
        images.len() - 1
    });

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
            let [blink, mouth] = s.leaves;
            (listed(s.name), json!({ "isBinary": false, "morphTargetBinds": binds, "overrideBlink": blink, "overrideLookAt": "none", "overrideMouth": mouth }))
        })
        .partition(|(n, _)| !faces::PRESETS.contains(&n.as_str()));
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
            "meta": meta(m, o, face),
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
    if o.old {
        used = vec!["KHR_materials_unlit", "VRM"];
        ext = json!({ "VRM": crate::vrm0::extension(m, o, face, older) });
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
    packed(&doc, b.bytes)
}

/// Who made it and what others may do with it. Whoever says nothing about it gives it to everybody.
fn meta(m: &Model, o: &FileOptions, face: Option<usize>) -> Value {
    let mut out = json!({
        "name": m.name,
        "version": "1",
        "authors": ["Sculta"],
        "licenseUrl": "https://vrm.dev/licenses/1.0/",
        "avatarPermission": "everyone",
        "commercialUsage": "corporation",
        "creditNotation": "unnecessary",
        "allowRedistribution": true,
        "modification": "allowModificationRedistribution"
    });
    if let Some(i) = face {
        out["thumbnailImage"] = json!(i);
    }
    if !o.terms {
        return out;
    }
    out["name"] = json!(o.title.as_ref().unwrap_or(&m.name));
    out["version"] = json!(o.edition.as_deref().unwrap_or("1"));
    if !o.authors.is_empty() { out["authors"] = json!(o.authors) }
    if let Some(t) = &o.contact { out["contactInformation"] = json!(t) }
    if let Some(t) = &o.rights { out["copyrightInformation"] = json!(t) }
    if !o.references.is_empty() { out["references"] = json!(o.references) }
    if let Some(t) = &o.license { out["otherLicenseUrl"] = json!(t) }
    out["avatarPermission"] = json!(["onlyAuthor", "onlySeparatelyLicensedPerson", "everyone"][o.avatar]);
    out["commercialUsage"] = json!(["personalNonProfit", "personalProfit", "corporation"][o.trade]);
    out["modification"] = json!(["prohibited", "allowModification", "allowModificationRedistribution"][o.change]);
    out["creditNotation"] = json!(if o.credit { "required" } else { "unnecessary" });
    out["allowRedistribution"] = json!(o.share);
    out["allowExcessivelyViolentUsage"] = json!(o.violence);
    out["allowPoliticalOrReligiousUsage"] = json!(o.politics);
    // Never, whatever is asked: characters may be of any age.
    out["allowExcessivelySexualUsage"] = json!(false);
    out["allowAntisocialOrHateUsage"] = json!(false);
    out
}

/// A description and its bytes as one binary file.
pub(crate) fn packed(doc: &Value, bytes: Vec<u8>) -> Vec<u8> {
    let mut text = doc.to_string().into_bytes();
    while text.len() % 4 != 0 {
        text.push(b' ');
    }
    let total = 12 + 8 + text.len() + 8 + bytes.len();
    let mut out = Vec::with_capacity(total);
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend((total as u32).to_le_bytes());
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(b"JSON");
    out.extend(text);
    out.extend((bytes.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(bytes);
    out
}
