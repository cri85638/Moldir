//! What the desk makes when the hand rests: the maps of the clothes, and a picture of the character as
//! it stands on the page, with cloth that hangs and the light of a studio.

use crate::avatar::{Design, Figure as Shown, Look};
use crate::character::Character;
use crate::maps;
use crate::paint::Image;
use crate::parts::base;
use crate::studio::{number, numbers, part_of, place, Answer, Desk, Pack};
use crate::toon::{self, Shot};
use sculta_core::math::Vec3;
use sculta_core::mesh::PolyMesh;
use serde_json::{json, Value};
use std::sync::Arc;

/// Most pixels of a picture.
const MOST: u64 = 12_000_000;

/// The way of a camera, as degrees around and up.
fn turned(back: Vec3) -> [f64; 2] {
    [back.x.atan2(back.z).to_degrees(), back.y.clamp(-1.0, 1.0).asin().to_degrees()]
}

impl Desk {
    /// A character from its base and parts, and what it holds that the page has brought.
    pub(crate) fn sitter(&self, r: &Value) -> Result<(Character, Vec<(String, Arc<PolyMesh>)>), String> {
        let mut c = base(r["base"].as_str().unwrap_or("girl"))?;
        let mut props = Vec::new();
        for p in r["parts"].as_array().unwrap_or(&Vec::new()) {
            if p[0] == "prop" {
                props.push(self.prop(p)?);
                continue;
            }
            c.apply(&self.part(p)?).map_err(|e| format!("{}: {e}", p[0].as_str().unwrap_or_default()))?;
        }
        Ok((c, props))
    }

    /// The maps of the clothes on the desk: `{ toon, name, id, w, h, at }`, slopes of seams and folds in red and
    /// green, in blue where threads show, and how open a place is where a picture is clear. `known` are those
    /// that the page has; `folds` lets the cloth fall first, which takes a few seconds. Then the scans they are
    /// woven of, `{ name, id, w, h, at, side, steep }`, see [`crate::weave::Tile::picture`], and for every
    /// piece `{ name, nth, tile, at }`, where on its cloth each corner lies, two numbers in shares of the scan.
    pub(crate) fn weave(&self, r: &Value) -> Result<Answer, String> {
        self.who()?;
        let known = |id: &str| r["known"].as_array().is_some_and(|a| a.iter().any(|x| x == id));
        let all = if r["folds"] == true { self.figure(&Value::Null)?.plain_maps() } else { maps::baked(&self.model, &[], false) };
        let m = &self.model;
        let (mut b, mut said, mut tiles, mut woven) = (Pack::default(), Vec::new(), Vec::new(), Vec::new());
        for (t, k) in all.iter().enumerate() {
            let (Some(k), Some(toon)) = (k, m.toons.get(t)) else { continue };
            let mark = m.map(t).map(|m| m.occlusion.pixels());
            let px = k.normal.pixels().iter().zip(k.occlusion.pixels()).enumerate().map(|(i, (n, o))| [n[0], n[1], mark.as_ref().map_or(0, |m| m[i][1]), o[0]]).collect();
            let i = Image::from_rgba(k.normal.w, k.normal.h, px);
            let id = format!("w{:x}", i.digest());
            let at = if known(&id) { Value::Null } else { b.put(i.pixels().as_flattened()) };
            said.push(json!({ "toon": t, "name": toon.name, "id": id, "w": i.w, "h": i.h, "at": at }));
        }
        for (k, p) in m.parts.iter().enumerate() {
            let Some((l, t)) = m.map(p.toon).and_then(|k| k.laid.as_ref()).and_then(|l| l.fabric.tile().map(|t| (l, t))) else { continue };
            let name = l.fabric.name();
            if !tiles.iter().any(|t: &Value| t["name"] == name) {
                let (i, steep) = t.picture(l.fabric.grain());
                let id = format!("w-{name}");
                let at = if known(&id) { Value::Null } else { b.put(i.pixels().as_flattened()) };
                tiles.push(json!({ "name": name, "id": id, "w": i.w, "h": i.h, "at": at, "side": t.side, "steep": steep }));
            }
            let at: Vec<f32> = p.mesh.uv.iter().flat_map(|u| l.at(u[0].into(), u[1].into()).unwrap_or([0.0; 2]).map(|v| (v / t.side) as f32)).collect();
            let nth = m.parts[..k].iter().filter(|q| q.name == p.name).count();
            woven.push(json!({ "name": p.name, "nth": nth, "tile": name, "at": b.floats(at.iter().map(|v| f64::from(*v))) }));
        }
        Ok(Answer { said: json!({ "weaves": said, "tiles": tiles, "woven": woven }), data: b.0 })
    }

    /// Hangs the clothes of the figure on the desk so that they can swing: which pieces do, as
    /// `{ name, nth, toon, n }` with their number of corners, and the names of the bones that `swing` is told.
    pub(crate) fn hang(&mut self) -> Result<Answer, String> {
        let c = self.who()?.clone();
        self.swing = if c.drape.on { crate::sim::live::Live::new(&self.model, &c.wall(), &c.feels()) } else { None };
        let m = &self.model;
        let nth = |k: usize| m.parts[..k].iter().filter(|p| p.name == m.parts[k].name).count();
        let all: Vec<Value> = self.swing.iter().flat_map(|s| s.pieces()).map(|(k, n)| json!({ "name": m.parts[k].name, "nth": nth(k), "toon": m.parts[k].toon, "n": n })).collect();
        Ok(Answer::of(json!({ "pieces": all, "bones": m.bones.iter().map(|b| b.name.to_string()).collect::<Vec<_>>() })))
    }

    /// The clothes a moment later: `at` has twelve numbers for every bone, three rows that take a place at
    /// rest to where it is now, `dt` is in seconds and `wind` in newtons to a square metre. The answer has all
    /// pieces as they would lie at rest for the bones to carry them, places and then normals, piece by piece;
    /// with `tight`, after all of them how tightly every corner is held, and with `say` how each garment fits.
    pub(crate) fn swing(&mut self, r: &Value) -> Result<Answer, String> {
        let s = self.swing.as_mut().ok_or("swing: nothing hangs")?;
        let all: Vec<f32> = r["at"].as_array().ok_or("swing: takes at")?.iter().map(|v| v.as_f64().unwrap_or(0.0) as f32).collect();
        if all.len() % 12 != 0 || all.len() / 12 != self.model.bones.len() || all.iter().any(|v| !v.is_finite()) { return Err("swing: at has twelve numbers for every bone".into()) }
        let bones: Vec<[f32; 12]> = all.chunks_exact(12).map(|c| std::array::from_fn(|i| c[i])).collect();
        let wind = numbers::<3>(&r["wind"]).unwrap_or([0.0; 3]).map(|v| v as f32);
        let mut out = s.step(&bones, number(&r["dt"]).unwrap_or(0.0) as f32, wind, number(&r["floor"]).unwrap_or(0.0) as f32);
        if r["tight"] == true { out.extend(s.tight()) }
        let mut said = json!({});
        if r["say"] == true {
            let (fits, m, c) = (s.fits(), &self.model, self.who()?);
            let made = c.made_of();
            said["fits"] = fits
                .iter()
                .map(|f| {
                    let cloth = made(f.name).unwrap_or(crate::fabric::Fabric::Cotton);
                    json!({ "name": f.name, "cloth": cloth.name(), "weight": (1000.0 * cloth.feel().weight).round(), "how": crate::fits::how(f.tight), "at": crate::fits::place(&m.bones[f.at as usize].name), "tight": f.tight, "pull": f.pull, "drawn": f.drawn, "off": f.off })
                })
                .collect();
        }
        Ok(Answer { said, data: out.iter().flat_map(|v| v.to_le_bytes()).collect() })
    }

    /// A picture of a character that need not be the one on the desk, `w` by `h`: `joints` are its bones
    /// `[name, x, y, z]` in degrees, `face` its expression, `look` where the eyes turn. The camera is told
    /// from the hips: where it is (`eye`), what is in the middle (`at`) and its angle (`lens`).
    pub(crate) fn take(&self, r: &Value) -> Result<Answer, String> {
        let (mut c, props) = self.sitter(r)?;
        for j in r["joints"].as_array().unwrap_or(&Vec::new()) {
            let name = j[0].as_str().ok_or("take: a joint is [bone, x, y, z]")?;
            c.apply(&part_of(&json!(["joint", name, { "x": j[1], "y": j[2], "z": j[3] }]))?)?;
        }
        let [w, h] = ["w", "h"].map(|k| r[k].as_u64().unwrap_or(1080).clamp(64, 4096));
        if w * h > MOST {
            return Err("take: the picture is too large".into());
        }
        let (Some(eye), Some(at)) = (place(&r["eye"]), place(&r["at"])) else { return Err("take: takes eye and at, from the hips".into()) };
        let lens = number(&r["lens"]).unwrap_or(22.0).clamp(4.0, 90.0);
        let far = (eye - at).len();
        if far < 0.02 {
            return Err("take: the camera stands in what it looks at".into());
        }
        let look = numbers::<2>(&r["look"]).unwrap_or([0.0; 2]);
        let face = r["face"].as_str().filter(|f| !f.is_empty()).unwrap_or("calm").to_string();
        c.photo.lens = lens;
        let photo = c.photo.clone();
        let f = Shown::new(Design { character: c, props, pose: "t".into(), face, look, hands: Default::default() }, &Look { show: "all", at: Vec3::ZERO, turn: 0.0 })?;
        let m = f.dressed(true);
        let hips = m.bones.iter().find(|b| b.name == "hips").map_or(Vec3::ZERO, |b| b.at);
        let [around, up] = turned((eye - at) / far);
        let shot = Shot { around, up, at: hips + at, tall: 2.0 * far * (0.5 * lens.to_radians()).tan() };
        let px = toon::draw_in(m, &photo, &shot, w as usize, h as usize);
        let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Ok(Answer { said: json!({ "w": w, "h": h }), data: px.iter().flat_map(|(c, a)| [byte(c[0]), byte(c[1]), byte(c[2]), byte(*a)]).collect() })
    }
}
