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

    /// The maps of the clothes on the desk: `{ toon, name, id, w, h, at }`, slopes in red, green and blue
    /// and how open a place is where a picture is clear. `known` are those that the page has; `folds`
    /// lets the cloth fall first, which takes a few seconds.
    pub(crate) fn weave(&self, r: &Value) -> Result<Answer, String> {
        self.who()?;
        let known = |id: &str| r["known"].as_array().is_some_and(|a| a.iter().any(|x| x == id));
        let own;
        let all = if r["folds"] == true {
            own = self.figure(&Value::Null)?;
            own.maps().clone()
        } else {
            maps::baked(&self.model, &[])
        };
        let (mut b, mut said) = (Pack::default(), Vec::new());
        for (t, k) in all.iter().enumerate() {
            let (Some(k), Some(toon)) = (k, self.model.toons.get(t)) else { continue };
            let px = k.normal.pixels().iter().zip(k.occlusion.pixels()).map(|(n, o)| [n[0], n[1], n[2], o[0]]).collect();
            let i = Image::from_rgba(k.normal.w, k.normal.h, px);
            let id = format!("w{:x}", i.digest());
            let at = if known(&id) { Value::Null } else { b.put(i.pixels().as_flattened()) };
            said.push(json!({ "toon": t, "name": toon.name, "id": id, "w": i.w, "h": i.h, "at": at }));
        }
        Ok(Answer { said: json!({ "weaves": said }), data: b.0 })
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
