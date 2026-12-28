//! VRM 0.x, for the many programs that read no newer one: the same figure with its bones,
//! expressions, springs and toon materials under their older names.

use crate::faces;
use crate::file::FileOptions;
use crate::finish::Light;
use crate::model::{Model, Toon};
use sculta_core::math::Vec3;
use serde_json::{json, Value};

/// A colour with its opacity.
fn full(c: [f64; 3]) -> Value {
    json!([c[0], c[1], c[2], 1.0])
}

/// A material in the older description; `new` is the same one in the newer.
pub fn material(t: &Toon, l: &Light, new: &Value, merged: bool) -> Value {
    let toon = &new["extensions"]["VRMC_materials_mtoon"];
    // Where shade begins was counted from the other side.
    let soft = 1.0 - l.soft;
    let shift = (-l.shift - (1.0 - soft)).clamp(-1.0, 1.0);
    let half = 0.5 + 0.5 * shift;
    let toony = ((soft - half) / (1.0 - half).max(1e-6)).clamp(0.0, 1.0);
    let (mode, tag, queue) = match t.image.holes() { None => (0.0, "Opaque", 2000), Some(false) => (1.0, "TransparentCutout", 2450), Some(true) => (3.0, "Transparent", 2501) };
    let mut words = serde_json::Map::new();
    if mode == 1.0 { words.insert("_ALPHATEST_ON".into(), json!(true)); }
    if mode == 3.0 { words.insert("_ALPHABLEND_ON".into(), json!(true)); }
    if t.line > 0.0 {
        words.insert("MTOON_OUTLINE_WIDTH_WORLD".into(), json!(true));
        words.insert(if merged { "MTOON_OUTLINE_COLOR_MIXED" } else { "MTOON_OUTLINE_COLOR_FIXED" }.into(), json!(true));
    }
    let picture = |v: &Value| v["index"].as_u64();
    let main = picture(&new["pbrMetallicRoughness"]["baseColorTexture"]);
    let mut pictures = json!({ "_MainTex": main, "_ShadeTexture": picture(&toon["shadeMultiplyTexture"]) });
    if let Some(i) = picture(&toon["outlineWidthMultiplyTexture"]) {
        pictures["_OutlineWidthTexture"] = json!(i);
    }
    if let Some(i) = picture(&new["normalTexture"]) {
        pictures["_BumpMap"] = json!(i);
        words.insert("_NORMALMAP".into(), json!(true));
    }
    if let Some(i) = picture(&new["occlusionTexture"]) {
        pictures["_ShadingGradeTexture"] = json!(i);
    }
    json!({
        "name": t.name, "shader": "VRM/MToon", "renderQueue": queue,
        "floatProperties": {
            "_Cutoff": 0.5, "_BumpScale": 1.0, "_ReceiveShadowRate": 1.0, "_ShadingGradeRate": 1.0, "_ShadeShift": shift, "_ShadeToony": toony, "_LightColorAttenuation": 0.0, "_IndirectLightIntensity": 0.1,
            "_RimLightingMix": 0.5, "_RimFresnelPower": l.narrow, "_RimLift": 0.0,
            // In hundredths of a metre.
            "_OutlineWidth": t.line * 100.0, "_OutlineScaledMaxDistance": 1.0, "_OutlineLightingMix": if merged { 1.0 } else { 0.0 },
            "_DebugMode": 0.0, "_BlendMode": mode, "_OutlineWidthMode": if t.line > 0.0 { 1.0 } else { 0.0 }, "_OutlineColorMode": if merged { 1.0 } else { 0.0 }, "_CullMode": if t.double_sided { 0.0 } else { 2.0 }, "_OutlineCullMode": 1.0,
            "_SrcBlend": if mode == 3.0 { 5.0 } else { 1.0 }, "_DstBlend": if mode == 3.0 { 10.0 } else { 0.0 }, "_ZWrite": 1.0, "_AlphaToMask": if mode == 1.0 { 1.0 } else { 0.0 }
        },
        "vectorProperties": {
            "_Color": [1.0, 1.0, 1.0, 1.0], "_ShadeColor": full(t.shade), "_MainTex": [0.0, 0.0, 1.0, 1.0], "_ShadeTexture": [0.0, 0.0, 1.0, 1.0], "_OutlineWidthTexture": [0.0, 0.0, 1.0, 1.0],
            "_RimColor": full(l.rim.map(|c| c.min(1.0))), "_EmissionColor": full(l.glow.map(|c| c.min(1.0))), "_OutlineColor": full(t.ink)
        },
        "textureProperties": pictures, "keywordMap": words, "tagMap": { "RenderType": tag }
    })
}

/// The older name of a bone.
fn bone(n: &str) -> String {
    n.replace("ThumbProximal", "ThumbIntermediate").replace("ThumbMetacarpal", "ThumbProximal")
}

const FACES: [(&str, &str, &str); 14] = [
    ("happy", "Joy", "joy"), ("angry", "Angry", "angry"), ("sad", "Sorrow", "sorrow"), ("relaxed", "Fun", "fun"), ("aa", "A", "a"), ("ih", "I", "i"), ("ou", "U", "u"), ("ee", "E", "e"), ("oh", "O", "o"),
    ("blink", "Blink", "blink"), ("blinkLeft", "Blink_L", "blink_l"), ("blinkRight", "Blink_R", "blink_r"), ("surprised", "Surprised", "unknown"), ("neutral", "Neutral", "neutral"),
];

pub fn extension(m: &Model, o: &FileOptions, face: Option<usize>, materials: Vec<Value>) -> Value {
    let none = |t: &Option<String>| t.clone().unwrap_or_default();
    let allow = |b: bool| if b { "Allow" } else { "Disallow" };
    let who = ["OnlyAuthor", "ExplicitlyLicensedPerson", "Everyone"][o.avatar];
    let mut meta = json!({
        "title": o.title.as_ref().unwrap_or(&m.name), "version": o.edition.as_deref().unwrap_or("1"), "author": if o.authors.is_empty() { "Sculta".into() } else { o.authors.join(", ") },
        "contactInformation": none(&o.contact), "reference": o.references.join(", "),
        "allowedUserName": who,
        // Never, whatever is asked: characters may be of any age.
        "sexualUssageName": "Disallow",
        "violentUssageName": allow(o.violence), "commercialUssageName": allow(o.trade > 0), "otherPermissionUrl": none(&o.license),
        "licenseName": if !o.terms || o.license.is_none() && !o.credit && o.share && (o.avatar, o.trade, o.change) == (2, 2, 2) { "CC0" } else if o.license.is_some() { "Other" } else if !o.share { "Redistribution_Prohibited" } else {
            match (o.trade > 0, o.change) { (true, 0) => "CC_BY_ND", (true, _) => "CC_BY", (false, 0) => "CC_BY_NC_ND", (false, _) => "CC_BY_NC" }
        },
        "otherLicenseUrl": none(&o.license)
    });
    if let Some(i) = face {
        meta["texture"] = json!(i);
    }
    let human: Vec<Value> = m.bones.iter().enumerate().filter(|(_, b)| b.human).map(|(i, b)| json!({ "bone": bone(&b.name), "node": i, "useDefaultValues": true })).collect();
    let head = m.bones.iter().position(|b| b.name == "head").unwrap_or(0);
    let groups: Vec<Value> = m
        .shapes
        .iter()
        .map(|s| {
            let binds: Vec<Value> = s
                .moves
                .iter()
                .map(|(part, _)| {
                    let index = m.shapes.iter().take_while(|o| o.name != s.name).filter(|o| o.moves.iter().any(|x| x.0 == *part)).count();
                    json!({ "mesh": part, "index": index, "weight": 100.0 })
                })
                .collect();
            let (name, preset) = FACES.iter().find(|f| f.0 == s.name).map_or_else(|| (if faces::TRACKED.iter().any(|t| t.0 == s.name) { format!("{}{}", s.name[..1].to_uppercase(), &s.name[1..]) } else { s.name.to_string() }, "unknown"), |f| (f.1.to_string(), f.2));
            json!({ "name": name, "presetName": preset, "binds": binds, "materialValues": [], "isBinary": false })
        })
        .collect();
    // Its places are counted with the third axis the other way.
    let place = |p: Vec3| json!({ "x": p.x, "y": p.y, "z": -p.z });
    // It knows only balls: a longer one becomes a row of them.
    let colliders: Vec<Value> = m
        .balls
        .iter()
        .map(|b| {
            let long = (b.b - b.a).len();
            let n = if long < 0.2 * b.r { 1 } else { ((long / (0.7 * b.r)).ceil() as usize + 1).min(5) };
            let balls: Vec<Value> = (0..n).map(|i| { let t = if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 }; json!({ "offset": place(b.a.lerp(b.b, t) - m.bones[b.bone].at), "radius": b.r }) }).collect();
            json!({ "node": b.bone, "colliders": balls })
        })
        .collect();
    let springs: Vec<Value> = m
        .springs
        .iter()
        .map(|s| json!({ "comment": s.name, "stiffiness": s.stiffness.min(4.0), "gravityPower": s.gravity, "gravityDir": { "x": 0.0, "y": -1.0, "z": 0.0 }, "dragForce": s.drag, "center": -1, "hitRadius": s.room.iter().copied().filter(|r| *r > 0.0).fold(0.02, f64::min), "bones": [s.bones[0]], "colliderGroups": s.meets }))
        .collect();
    let reach = |k: usize| json!({ "curve": [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0], "xRange": 30.0, "yRange": crate::pose::LOOK[k] });
    json!({
        "exporterVersion": "Sculta", "specVersion": "0.0", "meta": meta,
        "humanoid": { "humanBones": human, "armStretch": 0.05, "legStretch": 0.05, "upperArmTwist": 0.5, "lowerArmTwist": 0.5, "upperLegTwist": 0.5, "lowerLegTwist": 0.5, "feetSpacing": 0.0, "hasTranslationDoF": false },
        "firstPerson": {
            "firstPersonBone": head, "firstPersonBoneOffset": { "x": 0.0, "y": 0.06, "z": 0.0 },
            "meshAnnotations": (0..m.parts.len()).map(|i| json!({ "mesh": i, "firstPersonFlag": "Auto" })).collect::<Vec<_>>(),
            "lookAtTypeName": "Bone", "lookAtHorizontalInner": reach(0), "lookAtHorizontalOuter": reach(0), "lookAtVerticalDown": reach(1), "lookAtVerticalUp": reach(1)
        },
        "blendShapeMaster": { "blendShapeGroups": groups },
        "secondaryAnimation": { "boneGroups": springs, "colliderGroups": colliders },
        "materialProperties": materials
    })
}
