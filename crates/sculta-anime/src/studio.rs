//! The desk of an editor. It holds the character that is on the screen and answers while the pointer
//! moves: what a ray meets, the lock a stroke draws, the stretch of a picture a brush has changed, the
//! joints that take a hand somewhere. Whatever comes of it is a part of the recipe, so a character made
//! again from its recipe is the same one.
//!
//! A question is JSON with `do`, the answer is JSON and bytes: see [`Desk::call`]. Rays and places are in
//! metres on the figure at rest, as its file has it; a ray is `[x, y, z, dx, dy, dz]` with the pressure of
//! the pen after it.

use crate::mesh::Far;
use crate::avatar::{self, Design, Figure as Shown, Look};
use crate::bend::Bend;
use crate::body::Figure;
use crate::cache::made_once;
use crate::canvas::{self, joined, Canvas, Cover, Layer, Op, Pixels, Px, Sheet, Spot, Stroke, Tip, NOWHERE};
use crate::character::{lit_hair, Character, DYED};
use crate::finish;
use crate::hair::free::{self, Tress};
use crate::hair::{Hair, Zone};
use crate::mesh::Mesh;
use crate::model::Model;
use crate::paint::{Image, Rgb};
use crate::parts::{Arg, Part};
use crate::pose::Pose;
use crate::worn::Press;
use crate::{reach, vrm, vrma};
use sculta_core::math::Vec3;
use sculta_core::mesh::PolyMesh;
use sculta_core::scene::Avatar;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// What one is told: a few words and what they are about.
pub struct Answer {
    pub said: Value,
    pub data: Vec<u8>,
}

impl Answer {
    pub(crate) fn of(said: Value) -> Self {
        Self { said, data: Vec::new() }
    }

    /// The length of the text, the text, and the bytes, which start at a multiple of four.
    pub fn packed(self) -> Vec<u8> {
        let mut text = self.said.to_string().into_bytes();
        while text.len() % 4 != 0 {
            text.push(b' ');
        }
        let mut out = Vec::with_capacity(4 + text.len() + self.data.len());
        out.extend((text.len() as u32).to_le_bytes());
        out.extend(text);
        out.extend(self.data);
        out
    }
}

/// Collects bytes and says where each piece of them went.
#[derive(Default)]
pub(crate) struct Pack(pub Vec<u8>);

impl Pack {
    pub fn put(&mut self, b: &[u8]) -> Value {
        while self.0.len() % 4 != 0 {
            self.0.push(0);
        }
        let at = self.0.len();
        self.0.extend_from_slice(b);
        json!([at, b.len()])
    }

    pub fn floats(&mut self, x: impl Iterator<Item = f64>) -> Value {
        let b: Vec<u8> = x.flat_map(|x| (x as f32).to_le_bytes()).collect();
        self.put(&b)
    }

    fn mesh(&mut self, g: &Mesh) -> Value {
        let index: Vec<u8> = g.triangles().flatten().flat_map(u32::to_le_bytes).collect();
        json!({
            "pos": self.floats(g.pos.iter().flat_map(|p| p.to_array())),
            "nrm": self.floats(g.nrm.iter().flat_map(|p| p.to_array())),
            "uv": self.floats(g.uv.iter().flat_map(|u| [f64::from(u[0]), 1.0 - f64::from(u[1])])),
            "index": self.put(&index),
        })
    }
}

/// A quick number for what something is made of.
struct Mix(u64);

impl Mix {
    fn put(&mut self, w: u64) {
        self.0 = (self.0 ^ w).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
    }

    fn place(&mut self, p: Vec3) {
        p.to_array().iter().for_each(|c| self.put((c * 1e6).round() as i64 as u64));
    }

    fn text(&mut self, t: &str) {
        t.bytes().for_each(|b| self.put(b.into()));
        self.put(0xFFFF);
    }

    fn mesh(&mut self, g: &Mesh) {
        g.pos.iter().for_each(|p| self.place(*p));
        g.uv.iter().for_each(|u| self.put(u64::from(u[0].to_bits()) << 32 | u64::from(u[1].to_bits())));
        g.quads.iter().for_each(|q| { self.put(u64::from(q[0]) << 32 | u64::from(q[1])); self.put(u64::from(q[2]) << 32 | u64::from(q[3])) });
    }
}

/// What the page has on the screen.
#[derive(Debug, Clone, PartialEq, Default)]
struct Seen {
    /// Form of all that is not hair, and that of the hair with what it swings on.
    body: u64,
    hair: u64,
    pictures: Vec<[Option<u64>; 2]>,
    looks: u64,
}

/// Pieces that the hair is made of.
fn hairy(name: &str) -> bool {
    matches!(name, "hair" | "hair_ties" | "hair_gold" | "hair_pearls") || DYED.contains(&name)
}

/// From the head as it is before its measures bend it to the figure, and back.
struct Way {
    fig: Figure,
    bend: Bend,
    press: Press,
}

impl Way {
    fn new(c: &Character) -> Self {
        Self { fig: Figure::new(c.shape), bend: Bend::new(&c.face), press: Press::new(&c.extras) }
    }

    fn bent(&self, p: Vec3) -> Vec3 {
        self.bend.hair(self.press.at(p, false))
    }

    fn out(&self, p: Vec3) -> Vec3 {
        self.fig.head_at(self.bent(p))
    }

    /// The head's own place for one on the figure.
    fn back(&self, q: Vec3) -> Vec3 {
        let (zero, one) = (self.fig.head_at(Vec3::ZERO), self.fig.head);
        let to = (q - zero) / one;
        let mut p = to;
        for _ in 0..16 {
            let off = to - self.bent(p);
            p += off;
            if off.len() < 1e-7 {
                break;
            }
        }
        p
    }

    /// A ray in the measure of the head, not yet bent.
    fn ray(&self, r: &Ray) -> (Vec3, Vec3) {
        ((r.from - self.fig.head_at(Vec3::ZERO)) / self.fig.head, r.way)
    }
}

#[derive(Debug, Clone, Copy)]
struct Ray {
    from: Vec3,
    way: Vec3,
    press: f64,
}

impl Ray {
    fn between(&self, o: &Self, t: f64) -> Self {
        Self { from: self.from.lerp(o.from, t), way: self.way.lerp(o.way, t).normalized(), press: self.press + (o.press - self.press) * t }
    }
}

/// A gesture on a layer while it lasts, and the layer as it is after the ones before.
struct Live {
    on: String,
    /// The number of the layer among all of the character, and of the piece and its picture.
    layer_at: usize,
    toon: usize,
    canvas: Canvas,
    /// All layers of the piece, the lowest first, and which of them is painted on.
    own: Vec<Layer>,
    at: usize,
    low: Vec<Px>,
    px: Vec<Px>,
    now: Vec<Px>,
    high: Vec<Pixels>,
    out: Vec<Px>,
    /// Of the gesture in hand: its stroke, what it covers, everything it touched, and the strokes that
    /// ended when it left the surface.
    stroke: Option<Stroke>,
    cover: Cover,
    touched: [usize; 4],
    done: Vec<Op>,
    last: Option<(Ray, Option<Spot>)>,
    /// What shows below the pen, for the blur.
    seen: Option<Vec<Px>>,
    /// The page has the picture in this size.
    whole: bool,
}

/// The character on the desk.
#[derive(Default)]
pub struct Desk {
    who: Option<Character>,
    /// The same with its measures settled, as it is built.
    set: Option<Character>,
    props: Vec<(String, Arc<PolyMesh>)>,
    pub(crate) model: Model,
    seen: Option<Seen>,
    live: Option<Live>,
    /// Its clothes in motion.
    pub(crate) swing: Option<crate::sim::live::Live>,
    /// The way of the lock that is being drawn, on the head before it is bent.
    way: Vec<Vec3>,
    /// The lines of all locks made by hand, on the figure.
    lines: Option<Vec<free::Line>>,
    /// Files the page has brought.
    assets: HashMap<String, Vec<u8>>,
}

pub(crate) fn number(v: &Value) -> Option<f64> {
    v.as_f64().filter(|n| n.is_finite())
}

pub(crate) fn numbers<const N: usize>(v: &Value) -> Option<[f64; N]> {
    let a = v.as_array().filter(|a| a.len() >= N)?;
    let mut out = [0.0; N];
    for (o, v) in out.iter_mut().zip(a) {
        *o = number(v)?;
    }
    Some(out)
}

pub(crate) fn place(v: &Value) -> Option<Vec3> {
    numbers::<3>(v).map(Vec3::from_array)
}

fn ray(v: &Value) -> Result<Ray, String> {
    let [x, y, z, a, b, c] = numbers::<6>(v).ok_or("a ray is [x, y, z, dx, dy, dz]")?;
    let way = Vec3::new(a, b, c);
    if way.len() < 1e-9 {
        return Err("a ray needs a way to go".into());
    }
    Ok(Ray { from: Vec3::new(x, y, z), way: way.normalized(), press: v.get(6).and_then(number).unwrap_or(1.0).clamp(0.0, 1.0) })
}

fn rays(v: &Value) -> Result<Vec<Ray>, String> {
    v.as_array().map_or(Ok(Vec::new()), |a| a.iter().map(ray).collect())
}

/// `["hair", "bob", {"color": "#7a4a3a"}]` as a part of the recipe.
pub fn part_of(v: &Value) -> Result<Part, String> {
    let kind = v.get(0).and_then(Value::as_str).ok_or("a part is [name, word, measures]")?;
    let word = v.get(1).and_then(Value::as_str).filter(|w| !w.is_empty()).map(str::to_string);
    let none = Map::new();
    let args = v.get(2).and_then(Value::as_object).unwrap_or(&none);
    let args = args
        .iter()
        .map(|(k, v)| {
            let a = match v {
                Value::Number(n) => Arg::Num(n.as_f64().ok_or("a number is too large")?),
                Value::String(t) => Arg::Text(t.clone()),
                Value::Bool(b) => Arg::Flag(*b),
                Value::Array(a) => {
                    let row = |v: &Value| { let a = v.as_array()?; let mut out = [0.0; 3]; for (o, v) in out.iter_mut().zip(a) { *o = number(v)?; } Some(out) };
                    let all = if a.iter().all(Value::is_number) { row(v).map(|r| vec![r]) } else { a.iter().map(row).collect() };
                    Arg::Points(all.ok_or_else(|| format!("{kind}: {k}= takes places"))?)
                }
                _ => return Err(format!("{kind}: {k}= takes a number, a text or places")),
            };
            Ok((k.clone(), a))
        })
        .collect::<Result<_, String>>()?;
    Part::new(kind, word, args)
}

fn hex(c: Rgb) -> String {
    format!("#{}", c.map(|v| format!("{:02x}", (v.clamp(0.0, 1.0) * 255.0).round() as u8)).concat())
}

fn round(x: f64, by: f64) -> f64 {
    (x * by).round() / by
}

/// The measures of a lock as the recipe has them, without what is usual.
pub fn told(t: &Tress) -> Value {
    let (f, u) = (&t.form, free::Form::default());
    let mut out = Map::new();
    out.insert("points".into(), json!(words(&t.points)));
    let mut put = |k: &str, own: f64, usual: f64| if (own - usual).abs() > 1e-6 { out.insert(k.into(), json!(round(own, 1e4))); };
    put("width", f.width, u.width);
    put("thick", f.thick, u.thick);
    put("twist", f.twist, u.twist);
    put("root", f.root, u.root);
    put("taper", f.taper, u.taper);
    put("end", f.end, u.end);
    put("wave", f.wave, u.wave);
    put("curls", f.curls, u.curls);
    put("fine", f.fine, u.fine);
    put("layer", f.layer as f64, u.layer as f64);
    if f.section != u.section {
        out.insert("section".into(), json!(free::SECTIONS.iter().find(|s| s.1 == f.section).map(|s| s.0)));
    }
    if let Some(c) = f.color {
        out.insert("color".into(), json!(hex(c)));
    }
    if let Some(c) = f.tips {
        out.insert("tips".into(), json!(hex(c)));
    }
    for (k, on) in [("mirror", t.mirror), ("follow", t.follow)] {
        if on {
            out.insert(k.into(), json!(true));
        }
    }
    if let Some(z) = t.zone {
        out.insert("zone".into(), json!(free::ZONES.iter().find(|x| x.1 == Some(z)).map(|x| x.0)));
    }
    Value::Object(out)
}

/// Points of a lock as text: `x,y,z,w x,y,z,w …`.
fn words(points: &[[f64; 4]]) -> String {
    points.iter().map(|p| if p[3] > 0.0 { format!("{},{},{},{}", round(p[0], 1e4), round(p[1], 1e4), round(p[2], 1e4), round(p[3], 1e4)) } else { format!("{},{},{}", round(p[0], 1e4), round(p[1], 1e4), round(p[2], 1e4)) }).collect::<Vec<_>>().join(" ")
}

/// As few points as keep a stroke in a picture within `off`.
fn thinned(p: &[[f64; 3]], off: f64) -> Vec<[f64; 3]> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let (a, b) = (p[0], p[p.len() - 1]);
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let all = (d[0] * d[0] + d[1] * d[1]).max(1e-18);
    let far = |q: &[f64; 3]| {
        let t = (((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1]) / all).clamp(0.0, 1.0);
        // Pressure counts too, a tenth as much.
        (q[0] - a[0] - d[0] * t).far(q[1] - a[1] - d[1] * t).max(0.02 * (q[2] - a[2] - d[2] * t).abs())
    };
    let (i, most) = p.iter().enumerate().map(|(i, q)| (i, far(q))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0));
    if most <= off || i == 0 || i == p.len() - 1 {
        return vec![a, b];
    }
    let mut out = thinned(&p[..=i], off);
    out.extend_from_slice(&thinned(&p[i..], off)[1..]);
    out
}

impl Desk {
    /// Answers a question. `do` is one of
    /// `make` (`base`, `parts`, `hair`), `again` (everything anew), `asset` (`name`, `data`), `file`, `count`,
    /// `weave` (`folds`, `known`), `take` (a picture: `base`, `parts`, `joints`, `face`, `look`, `eye`, `at`, `lens`, `w`, `h`),
    /// `pick` (`ray`, `on`), `colour`, `net` (`on`), `paint` (`phase`, `on`, `layer`, `part`, `rays` or `uv`),
    /// `guide` (`lift`), `draw` (`start`, `rays`, `lift`, `part`), `lock` (`part`, `change`), `strand` (`ray`),
    /// `strands`, `stamp` (`word`, `size`), `loosen` (`group`), `reach` (`grip`, `to`, `pose`), `motion` (`frames`) and `play` (`data`).
    pub fn call(&mut self, question: &str) -> Result<Answer, String> {
        let r: Value = serde_json::from_str(question).map_err(|e| format!("not a question: {e}"))?;
        match r["do"].as_str().unwrap_or_default() {
            "make" => self.make(&r),
            // `known` says that the page still has its pictures.
            "again" => {
                match &mut self.seen {
                    Some(s) if r["known"] == true => s.body = !s.body,
                    s => *s = None,
                }
                self.view(false)
            }
            "asset" => {
                let (Some(name), Some(data)) = (r["name"].as_str(), r["data"].as_str()) else { return Err("asset: takes name and data".into()) };
                self.assets.insert(name.into(), sculta_core::picture::from_base64(data)?);
                Ok(Answer::of(json!({})))
            }
            "file" => {
                // Patterns were painted for the body they were first worn on: a file has them for this one.
                crate::paint::forget("clothes");
                crate::cache::forget("clothes");
                let mut f = self.figure(&r)?;
                // It bears the name of the character and says what may be done with it.
                if let Some(n) = r["name"].as_str().map(str::trim).filter(|n| !n.is_empty()) {
                    let o = &mut f.design.character.file;
                    o.title.get_or_insert_with(|| n.chars().take(80).collect());
                    o.terms = true;
                }
                Ok(Answer { said: json!({}), data: f.file() })
            }
            "count" => self.count(),
            "weave" => self.weave(&r),
            "hang" => self.hang(),
            "swing" => self.swing(&r),
            "take" => self.take(&r),
            "pick" => self.pick(&r),
            "colour" => self.colour(&r),
            "net" => self.net(&r),
            "paint" => self.paint(&r),
            "guide" => {
                let (way, hair) = self.head()?;
                let mut g = hair.guide_net(r["lift"].as_f64().unwrap_or(0.03), r["low"].as_f64().unwrap_or(-0.6));
                g.pos.iter_mut().for_each(|p| *p = way.out(*p));
                g.smooth_normals();
                let mut b = Pack::default();
                Ok(Answer { said: b.mesh(&g), data: b.0 })
            }
            "draw" => self.draw(&r),
            "lock" => self.lock(&r),
            "stamp" => Self::stamp(&r),
            "strand" => self.strand(&r),
            "strands" => self.strands(),
            "loosen" => self.loosen(&r),
            "reach" => self.reach(&r),
            "motion" => self.motion(&r),
            "play" => self.play(&r),
            other => Err(format!("the desk does not know \"{other}\"")),
        }
    }

    pub(crate) fn who(&self) -> Result<&Character, String> {
        self.who.as_ref().ok_or_else(|| "there is no character on the desk yet".into())
    }

    /// The map of the head and the hair of the character on the desk.
    fn head(&self) -> Result<(Way, &Hair), String> {
        let c = self.set.as_ref().ok_or("there is no character on the desk yet")?;
        Ok((Way::new(c), &c.hair))
    }

    fn make(&mut self, r: &Value) -> Result<Answer, String> {
        let (c, props) = self.sitter(r)?;
        let mut m = crate::paint::drafting(r["draft"] == true, || c.build());
        for (at, mesh) in &props {
            avatar::fix(&mut m, at, mesh)?;
        }
        // A piece with a layer lies spread out for painting, even before anything is on it.
        let mut on: Vec<&str> = c.layers.iter().map(|l| l.on.as_str()).collect();
        on.sort_unstable();
        on.dedup();
        for k in 0..m.parts.len() {
            if on.contains(&m.parts[k].name) && !m.canvases.iter().any(|x| x.0 == k) {
                let canvas = finish::canvas_of(&mut m, k);
                m.canvases.push((k, canvas));
            }
        }
        let mut warn = c.odd_proportions();
        warn.extend(c.missing(&m));
        // A gesture may go on where its layer is still the one it was.
        let same = self.live.as_ref().is_some_and(|l| {
            let own: Vec<&Layer> = c.layers.iter().filter(|x| x.on == l.on).collect();
            own.len() == l.own.len() && own.iter().zip(&l.own).all(|(a, b)| *a == b) && c.layers.get(l.layer_at).is_some_and(|x| *x == l.own[l.at]) && m.canvases.iter().any(|x| x.1.key == l.canvas.key && m.parts[x.0].toon == l.toon)
        });
        if !same {
            self.live = None;
        }
        self.set = Some(c.settled());
        (self.who, self.props, self.model, self.lines) = (Some(c), props, m, None);
        let mut out = self.view(r["hair"] == true)?;
        out.said["warn"] = json!(warn);
        Ok(out)
    }

    /// A part whose picture may be one that the page has brought: `"image": "@name"`.
    pub(crate) fn part(&self, v: &Value) -> Result<Part, String> {
        let mut part = part_of(v)?;
        for (_, a) in part.args.iter_mut().filter(|a| a.0 == "image") {
            if let Arg::Text(t) = a {
                if let Some(name) = t.strip_prefix('@') {
                    *a = Arg::Bytes(self.assets.get(name).ok_or_else(|| format!("there is no picture \"{name}\""))?.clone().into());
                }
            }
        }
        Ok(part)
    }

    /// `["prop", "head", {"file": name, "at": , "turn": , "size": }]`: something the page has brought.
    pub(crate) fn prop(&self, p: &Value) -> Result<(String, Arc<PolyMesh>), String> {
        let (at, a) = (p[1].as_str().unwrap_or("head"), &p[2]);
        let name = a["file"].as_str().ok_or("prop: takes file=")?;
        let data = self.assets.get(name).ok_or_else(|| format!("prop: there is no file \"{name}\""))?;
        let (shift, turn) = (place(&a["at"]).unwrap_or(Vec3::ZERO), place(&a["turn"]).unwrap_or(Vec3::ZERO));
        let size = a["size"].as_f64().unwrap_or(1.0).clamp(0.001, 1000.0);
        let end = name.rsplit('.').next().unwrap_or("glb").to_lowercase();
        let known = made_once(format!("prop {name} {}", data.len()), || sculta_core::import::import_mesh_bytes(data, &end).map(Arc::new));
        let mut mesh = known?.as_ref().clone();
        avatar::placed(&mut mesh, shift, turn, size);
        Ok((at.into(), Arc::new(mesh)))
    }

    fn seen_now(&self) -> Seen {
        let m = &self.model;
        let (mut body, mut hair, mut looks) = (Mix(1), Mix(2), Mix(3));
        for (k, p) in m.parts.iter().enumerate() {
            let h = if hairy(p.name) { &mut hair } else { &mut body };
            h.text(p.name);
            h.mesh(&p.mesh);
            // A line, holes and a second side are made when a file is read, not turned on later.
            let t = &m.toons[p.toon];
            h.put(u64::from(t.line > 0.0) | u64::from(t.double_sided) << 1 | t.image.holes().map_or(0, |half| 1 + u64::from(half)) << 2);
            for s in &m.shapes {
                if let Some((_, d)) = s.moves.iter().find(|x| x.0 == k) {
                    h.text(s.name);
                    d.iter().for_each(|d| h.place(*d));
                }
            }
        }
        for b in &m.bones {
            let h = if b.name.starts_with("hair") { &mut hair } else { &mut body };
            h.text(&b.name);
            h.place(b.at);
        }
        for s in &m.springs {
            let h = if s.bones.first().is_some_and(|i| m.bones[*i].name.starts_with("hair")) { &mut hair } else { &mut body };
            [s.stiffness, s.drag, s.gravity, s.limit].iter().chain(&s.room).for_each(|c| h.put((c * 1e6) as i64 as u64));
        }
        m.balls.iter().for_each(|b| { hair.place(b.a); hair.place(b.b); hair.put((b.r * 1e6) as i64 as u64) });
        for (t, toon) in m.toons.iter().enumerate() {
            looks.text(&format!("{:?}", (toon.shade, toon.line, toon.ink, m.light(t))));
        }
        Seen { body: body.0, hair: hair.0, pictures: m.toons.iter().map(|t| [Some(t.image.digest()), t.line_mask.as_ref().map(Image::digest)]).collect(), looks: looks.0 }
    }

    /// What the page has to change to show the character: everything, only the hair, only pictures and
    /// looks, or nothing. `hair` says that it can take the hair alone.
    fn view(&mut self, hair: bool) -> Result<Answer, String> {
        self.who()?;
        let now = self.seen_now();
        let (old, m) = (self.seen.take(), &self.model);
        let known = |id: u64| old.as_ref().is_some_and(|o| o.pictures.iter().flatten().flatten().any(|x| *x == id));
        let mut b = Pack::default();
        let kind = match &old {
            Some(o) if *o == now => "same",
            Some(o) if o.body == now.body && o.hair == now.hair && o.pictures.len() == now.pictures.len() => "paint",
            // Bones and springs wait until the hair is done.
            Some(o) if hair && o.body == now.body => "hair",
            _ => "all",
        };
        let mut said = json!({ "kind": kind });
        if kind == "all" {
            said["file"] = b.put(&vrm::write_blank(m));
            // Clothes that were hung on the figure before it are not its own.
            self.swing = None;
        }
        if kind == "hair" {
            let own: Vec<Value> = m.parts.iter().filter(|p| hairy(p.name)).map(|p| { let mut g = b.mesh(&p.mesh); g["toon"] = json!(p.toon); g["name"] = json!(p.name); g }).collect();
            said["hair"] = json!(own);
        }
        if kind != "same" {
            let mut sent: Vec<u64> = Vec::new();
            let mut pictures = Vec::new();
            for i in m.toons.iter().flat_map(|t| std::iter::once(&t.image).chain(&t.line_mask)) {
                let id = i.digest();
                if !known(id) && !sent.contains(&id) {
                    sent.push(id);
                    pictures.push(json!({ "id": format!("{id:x}"), "w": i.w, "h": i.h, "at": b.put(i.pixels().as_flattened()) }));
                }
            }
            said["pictures"] = json!(pictures);
            said["toons"] = json!((0..m.toons.len()).map(|t| self.toon(t)).collect::<Vec<_>>());
        }
        said["pieces"] = json!(m.parts.iter().map(|p| json!({ "name": p.name, "toon": p.toon, "faces": p.mesh.triangles().count(), "canvas": m.canvases.iter().any(|c| m.parts[c.0].name == p.name) })).collect::<Vec<_>>());
        self.seen = Some(now);
        Ok(Answer { said, data: b.0 })
    }

    /// How a surface is drawn, as its material in a file says it.
    fn toon(&self, t: usize) -> Value {
        let (toon, l) = (&self.model.toons[t], self.model.light(t));
        json!({
            "name": toon.name,
            "map": format!("{:x}", toon.image.digest()),
            "mask": toon.line_mask.as_ref().map(|i| format!("{:x}", i.digest())),
            "shade": vrm::linear(toon.shade),
            "line": toon.line,
            "ink": vrm::linear(toon.ink),
            "both": toon.double_sided,
            "holes": match toon.image.holes() { None => 0, Some(false) => 1, Some(true) => 2 },
            "shift": l.shift,
            "toony": 1.0 - l.soft,
            "rim": vrm::linear(l.rim),
            "narrow": l.narrow,
            "glow": vrm::linear(l.glow.map(|c| c.min(1.0))),
        })
    }

    /// The finished character with its pose, for its file.
    pub(crate) fn figure(&self, r: &Value) -> Result<Shown, String> {
        let text = |k: &str, usual: &str| r[k].as_str().unwrap_or(usual).to_string();
        let design = Design { character: self.who()?.clone(), props: self.props.clone(), pose: text("pose", "relaxed"), face: text("face", "calm"), look: [0.0; 2], hands: Default::default() };
        Shown::new(design, &Look { show: "all", at: Vec3::ZERO, turn: 0.0 })
    }

    /// How much there is of everything, on the screen and in the file.
    fn count(&self) -> Result<Answer, String> {
        let of = |m: &Model| {
            let mut pictures: Vec<&Image> = Vec::new();
            for i in m.toons.iter().flat_map(|t| std::iter::once(&t.image).chain(&t.line_mask)).chain(&m.shades) {
                if !pictures.iter().any(|p| p.is(i)) {
                    pictures.push(i);
                }
            }
            json!({
                "triangles": m.triangles(), "points": m.parts.iter().map(|p| p.mesh.pos.len()).sum::<usize>(), "pieces": m.parts.len(), "materials": m.toons.len(), "bones": m.bones.len(),
                "springs": m.springs.len(), "shapes": m.shapes.len(), "pictures": pictures.len(), "largest": pictures.iter().map(|p| p.w.max(p.h)).max().unwrap_or(0),
                "memory": pictures.iter().map(|p| p.w * p.h * 4).sum::<usize>(),
            })
        };
        let f = self.figure(&Value::Null)?;
        Ok(Answer::of(json!({ "now": of(&self.model), "file": of(&f.packed()) })))
    }

    /// The nearest piece a ray meets, or the place on the one named.
    fn met(&self, r: &Ray, on: Option<&str>) -> Option<(usize, f64, Spot)> {
        let m = &self.model;
        let all = (0..m.parts.len()).filter(|k| on.map_or(!matches!(m.parts[*k].name, "eye_shine" | "lid_line"), |n| m.parts[*k].name == n));
        all.filter_map(|k| self.sheet(k).pick(r.from, r.way).map(|(far, s)| (k, far, s))).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// A piece as it lies in its picture.
    fn sheet(&self, k: usize) -> Arc<Sheet> {
        if let Some((_, c)) = self.model.canvases.iter().find(|c| c.0 == k) {
            return Arc::clone(&c.sheet);
        }
        let p = &self.model.parts[k];
        let i = &self.model.toons[p.toon].image;
        made_once(format!("sheet {} {:x} {} {}", p.name, canvas::of_mesh(&p.mesh), i.w, i.h), || Arc::new(Sheet::new(&p.mesh, i.w, i.h)))
    }

    fn pick(&self, r: &Value) -> Result<Answer, String> {
        let met = self.met(&ray(&r["ray"])?, r["on"].as_str());
        Ok(Answer::of(met.map_or(json!({}), |(k, far, s)| json!({ "on": self.model.parts[k].name, "far": far, "uv": s.uv, "at": s.at.to_array(), "face": s.face.to_array() }))))
    }

    /// The colour at a place of a piece.
    fn colour(&self, r: &Value) -> Result<Answer, String> {
        let on = r["on"].as_str();
        let found = if let Some(uv) = numbers::<2>(&r["uv"]) {
            self.model.parts.iter().position(|p| Some(p.name) == on).map(|k| (k, uv))
        } else {
            self.met(&ray(&r["ray"])?, on).map(|(k, _, s)| (k, s.uv))
        };
        let Some((k, uv)) = found else { return Ok(Answer::of(json!({}))) };
        let toon = self.model.parts[k].toon;
        let c = match &self.live {
            Some(l) if l.toon == toon => {
                let (w, h) = (l.canvas.sheet.w, l.canvas.sheet.h);
                let i = (((1.0 - uv[1]) * h as f64) as usize).min(h - 1) * w + ((uv[0] * w as f64) as usize).min(w - 1);
                [0, 1, 2].map(|c| f64::from(l.out[i][c]) / 255.0)
            }
            _ => self.model.toons[toon].image.sample(uv[0], uv[1]),
        };
        Ok(Answer::of(json!({ "colour": hex(c), "on": self.model.parts[k].name })))
    }

    /// The edges of a piece in its picture, from the top left corner.
    fn net(&self, r: &Value) -> Result<Answer, String> {
        let on = r["on"].as_str().unwrap_or_default();
        let p = self.model.parts.iter().find(|p| p.name == on).ok_or_else(|| format!("there is no piece \"{on}\""))?;
        let mut edges: Vec<[u32; 2]> = p.mesh.quads.iter().flat_map(|q| (0..4).map(|i| [q[i], q[(i + 1) % 4]])).filter(|e| e[0] != e[1]).map(|e| [e[0].min(e[1]), e[0].max(e[1])]).collect();
        edges.sort_unstable();
        edges.dedup();
        let mut b = Pack::default();
        let at = b.floats(edges.iter().flatten().flat_map(|i| { let u = p.mesh.uv[*i as usize]; [f64::from(u[0]), 1.0 - f64::from(u[1])] }));
        Ok(Answer { said: json!({ "lines": at, "toon": p.toon }), data: b.0 })
    }
}

/// Painting.
impl Desk {
    /// A sticker on nothing, `size` pixels wide.
    fn stamp(r: &Value) -> Result<Answer, String> {
        let shape = crate::stickers::Shape::Drawn(r["word"].as_str().and_then(crate::stickers::named).ok_or("stamp: there is no such sticker")?);
        let n = r["size"].as_u64().unwrap_or(64).clamp(8, 512) as usize;
        let half = 0.5 * n as f64;
        let px = (0..n * n).flat_map(|i| {
            let p = [((i % n) as f64 + 0.5 - half) / half, (half - (i / n) as f64 - 0.5) / half];
            crate::stickers::at(&shape, p, 1.0 / half, None, None).map_or([0; 4], |(c, a)| [c[0], c[1], c[2], a].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8))
        });
        Ok(Answer { said: json!({ "size": n }), data: px.collect() })
    }

    /// Lays everything out for a gesture on the layer that has the number `at` among all layers.
    fn ready(&mut self, at: usize) -> Result<(), String> {
        let c = self.who()?;
        let l = c.layers.get(at).ok_or("there is no such layer")?;
        if c.uncovers(l) {
            return Err("clothes are cut open only on grown-ups".into());
        }
        if self.live.as_ref().is_some_and(|x| x.layer_at == at && x.on == l.on) {
            return Ok(());
        }
        let on = l.on.clone();
        let (k, canvas) = self.model.canvases.iter().find(|x| self.model.parts[x.0].name == on).ok_or_else(|| format!("there is no piece \"{on}\""))?;
        let own: Vec<Layer> = c.layers.iter().filter(|x| x.on == on && !c.uncovers(x)).cloned().collect();
        let i = c.layers[..at].iter().filter(|x| x.on == on && !c.uncovers(x)).count();
        let all: Vec<&Layer> = own.iter().collect();
        let low = canvas.composed(&all[..i]);
        let px = canvas.layer(&own[i], &all[..i]).to_vec();
        let high: Vec<Pixels> = (i + 1..own.len()).map(|n| canvas.layer(&own[n], &all[..n])).collect();
        let mut live = Live { on, layer_at: at, toon: self.model.parts[*k].toon, canvas: canvas.clone(), at: i, now: px.clone(), out: low.clone(), low, px, high, own, stroke: None, cover: Cover::new(&canvas.sheet), touched: NOWHERE, done: Vec::new(), last: None, seen: None, whole: false };
        let (w, h) = (live.canvas.sheet.w, live.canvas.sheet.h);
        let i = &self.model.toons[live.toon].image;
        live.whole = (i.w, i.h) == (w, h);
        live.shown([0, 0, w, h]);
        self.live = Some(live);
        Ok(())
    }

    /// `phase` is `ready`, `start`, `move`, `end` or `cancel` for strokes, `pour` for the bucket and `stick` or
    /// `stuck` for a sticker that is held or let go.
    fn paint(&mut self, r: &Value) -> Result<Answer, String> {
        let phase = r["phase"].as_str().unwrap_or("ready");
        self.ready(r["layer"].as_u64().ok_or("paint: takes the number of a layer")? as usize)?;
        let on = self.live.as_ref().map(|l| l.on.clone()).unwrap_or_default();
        // What it holds: a brush without its way yet, or a bucket or sticker without its place.
        let mut part = r["part"].clone();
        if part.is_array() {
            let (k, v) = if phase == "start" { ("points", json!("0,0")) } else { ("at", json!([0.5, 0.5])) };
            part[2][k] = v;
        }
        let mut held = if part.is_array() && matches!(phase, "start" | "pour" | "stick" | "stuck") { Some(self.part(&part)?) } else { None };
        // Where the pen went, as rays or as places in the picture.
        let k = self.model.parts.iter().position(|p| p.name == on).ok_or("the piece is gone")?;
        let sheet = self.sheet(k);
        let hit = |r: &Ray| sheet.pick(r.from, r.way).map(|x| x.1);
        let flat: Option<Vec<[f64; 3]>> = r["uv"].as_array().map(|a| a.iter().filter_map(|p| { let [u, v] = numbers::<2>(p)?; Some([u.clamp(0.0, 1.0), v.clamp(0.0, 1.0), p.get(2).and_then(number).unwrap_or(1.0).clamp(0.0, 1.0)]) }).collect());
        let way = rays(&r["rays"])?;
        let Some(live) = &mut self.live else { return Err("nothing is laid out".into()) };
        let mut said = json!({ "toon": live.toon, "size": [live.canvas.sheet.w, live.canvas.sheet.h] });
        let spot = || flat.as_ref().and_then(|f| f.last()).map(|p| [p[0], p[1]]).or_else(|| way.last().and_then(hit).map(|s| s.uv)).map(|uv| uv.map(|c| round(c, 1e4)));
        let area = match phase {
            "ready" => NOWHERE,
            "start" | "move" => {
                if phase == "start" {
                    live.dropped();
                    live.stroke = Some(live.stroke_of(held.as_ref().ok_or("paint: takes a part")?)?);
                    if live.stroke.as_ref().is_some_and(|s| s.tip == Tip::Blur) {
                        live.seen = Some(live.below());
                    }
                }
                match &flat {
                    Some(f) => live.went(f),
                    None => live.led(&way, &hit),
                }
            }
            "end" => {
                let (area, points) = live.ended();
                said["points"] = json!(points);
                area
            }
            "cancel" => live.dropped(),
            "pour" | "stick" | "stuck" => {
                let old = live.dropped();
                let Some(at) = spot() else {
                    return Ok(live.told(said, old));
                };
                let part = held.as_mut().ok_or("paint: takes a part")?;
                part.args.iter_mut().filter(|a| a.0 == "at").for_each(|a| a.1 = Arg::Points(vec![[at[0], at[1], 0.0]]));
                let op = live.op_of(part)?;
                said["at"] = json!(at);
                let area = live.put(&op, phase != "stick");
                joined(old, area)
            }
            other => return Err(format!("paint: \"{other}\" is not a phase")),
        };
        let done = matches!(phase, "end" | "pour" | "stuck") && area[2] > area[0];
        let out = live.told(said, area);
        if !done {
            return Ok(out);
        }
        // From now on this is the picture; made again from the recipe it is known already.
        let (toon, image) = (live.toon, live.kept());
        let mut out = out;
        out.said["id"] = json!(format!("{:x}", image.digest()));
        if let Some(s) = self.seen.as_mut().and_then(|s| s.pictures.get_mut(toon)) {
            s[0] = Some(image.digest());
        }
        self.model.toons[toon].image = image;
        Ok(out)
    }
}

impl Live {
    fn layer(&self) -> &Layer {
        &self.own[self.at]
    }

    /// A step on this layer.
    fn op_of(&self, part: &Part) -> Result<Op, String> {
        let mut c = Character { layers: vec![Layer { ops: Vec::new(), ..self.layer().clone() }], ..Character::default() };
        c.apply(part).map_err(|e| format!("{}: {e}", part.kind))?;
        c.layers.remove(0).ops.pop().ok_or_else(|| format!("{} does not paint", part.kind))
    }

    fn stroke_of(&self, part: &Part) -> Result<Stroke, String> {
        match self.op_of(part)? { Op::Stroke(s) => Ok(Stroke { points: Vec::new(), ..s }), _ => Err("not a brush".into()) }
    }

    /// All that shows up to this layer.
    fn below(&self) -> Vec<Px> {
        let mut out = self.low.clone();
        canvas::laid(&mut out, &self.px, self.layer(), None);
        out
    }

    /// Puts the finished picture together again in an area.
    fn shown(&mut self, area: [usize; 4]) {
        let [x0, y0, x1, y1] = area;
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let w = self.canvas.sheet.w;
        for y in y0..y1 {
            self.out[y * w + x0..y * w + x1].copy_from_slice(&self.low[y * w + x0..y * w + x1]);
        }
        if !self.own[self.at].hidden {
            canvas::laid(&mut self.out, &self.now, &self.own[self.at], Some((area, w)));
        }
        for (l, px) in self.own[self.at + 1..].iter().zip(&self.high).filter(|x| !x.0.hidden) {
            canvas::laid(&mut self.out, px, l, Some((area, w)));
        }
    }

    /// The picture in an area, for the page.
    fn told(&mut self, mut said: Value, area: [usize; 4]) -> Answer {
        let area = if std::mem::replace(&mut self.whole, true) { area } else { [0, 0, self.canvas.sheet.w, self.canvas.sheet.h] };
        let [x0, y0, x1, y1] = area;
        if x1 <= x0 || y1 <= y0 {
            return Answer::of(said);
        }
        said["area"] = json!(area);
        let w = self.canvas.sheet.w;
        Answer { said, data: (y0..y1).flat_map(|y| self.out[y * w + x0..y * w + x1].as_flattened()).copied().collect() }
    }

    /// Takes back the gesture in hand.
    fn dropped(&mut self) -> [usize; 4] {
        let area = std::mem::replace(&mut self.touched, NOWHERE);
        self.done.clear();
        (self.stroke, self.last, self.seen) = (None, None, None);
        self.cover = Cover::new(&self.canvas.sheet);
        self.copied(area);
        self.shown(area);
        area
    }

    /// The layer as it was, in an area.
    fn copied(&mut self, [x0, y0, x1, y1]: [usize; 4]) {
        let w = self.canvas.sheet.w;
        for y in y0..y1.max(y0) {
            self.now[y * w + x0..y * w + x1].copy_from_slice(&self.px[y * w + x0..y * w + x1]);
        }
    }

    /// The pen went on over the picture.
    fn went(&mut self, to: &[[f64; 3]]) -> [usize; 4] {
        let mut area = NOWHERE;
        for p in to {
            area = joined(area, self.point([p[0], p[1]], p[2]));
        }
        area
    }

    /// The pen went on over the figure, as rays. Where it leaves the surface the stroke ends, and where it
    /// comes back another one begins.
    fn led(&mut self, way: &[Ray], hit: &dyn Fn(&Ray) -> Option<Spot>) -> [usize; 4] {
        let mut area = NOWHERE;
        for r in way {
            let to = hit(r);
            let Some((from, old)) = self.last else {
                if let Some(s) = to {
                    area = joined(area, self.point(s.uv, r.press));
                }
                self.last = Some((*r, to));
                continue;
            };
            // A quick hand leaves wide steps; what lies between is asked for as well.
            let steps = match (&old, &to) { (Some(a), Some(b)) => ((b.at - a.at).len() / 0.010).ceil().clamp(1.0, 16.0) as usize, (None, None) => 1, _ => 6 };
            let mut before = old;
            for k in 1..=steps {
                let now = from.between(r, k as f64 / steps as f64);
                let s = if k == steps { to } else { hit(&now) };
                let jump = match (&before, &s) { (Some(a), Some(b)) => (b.at - a.at).len() > 0.05 + 0.5 * self.stroke.as_ref().map_or(0.0, |s| s.size) || a.face.dot(b.face) < -0.5, (None, Some(_)) => true, _ => false };
                if jump {
                    area = joined(area, self.parted());
                }
                if let Some(s) = &s {
                    area = joined(area, self.point(s.uv, now.press));
                }
                before = s;
            }
            self.last = Some((*r, before));
        }
        area
    }

    /// One point more of the stroke.
    fn point(&mut self, uv: [f64; 2], press: f64) -> [usize; 4] {
        let Some(s) = &mut self.stroke else { return NOWHERE };
        let p = [round(uv[0].clamp(0.0, 1.0), 1e4), round(uv[1].clamp(0.0, 1.0), 1e4), round(press.max(0.01), 1e2)];
        if s.points.last().is_some_and(|l| l[0] == p[0] && l[1] == p[1]) || s.points.len() >= 3900 {
            return NOWHERE;
        }
        s.points.push(p);
        let s = s.clone();
        let from = s.points.len().saturating_sub(2);
        let whole = std::mem::replace(&mut self.cover.area, NOWHERE);
        self.cover.stroke(&self.canvas.sheet, &s, from);
        let new = self.cover.area;
        self.cover.area = joined(whole, new);
        self.drawn(&s, new);
        new
    }

    /// The stroke in hand on the layer, in an area.
    fn drawn(&mut self, s: &Stroke, area: [usize; 4]) {
        self.copied(area);
        // Strokes of the same gesture that have ended lie below it.
        let whole = std::mem::replace(&mut self.cover.area, area);
        let seen = self.seen.take().unwrap_or_default();
        canvas::stroked(&mut self.now, &self.canvas.sheet, s, &self.cover, self.own[self.at].locked, &|| seen.clone());
        self.seen = Some(seen).filter(|s| !s.is_empty());
        self.cover.area = whole;
        self.touched = joined(self.touched, area);
        self.shown(area);
    }

    /// The stroke in hand is finished and lies on the layer.
    fn parted(&mut self) -> [usize; 4] {
        let Some(s) = self.stroke.clone().filter(|s| !s.points.is_empty()) else { return NOWHERE };
        let old = self.cover.area;
        let s = Stroke { points: thinned(&s.points, 0.0004), ..s };
        self.cover = Cover::new(&self.canvas.sheet);
        self.cover.stroke(&self.canvas.sheet, &s, 0);
        let area = joined(old, self.cover.area);
        self.drawn(&s, area);
        // What comes next is painted over it.
        let [x0, y0, x1, y1] = area;
        let w = self.canvas.sheet.w;
        for y in y0..y1.max(y0) {
            self.px[y * w + x0..y * w + x1].copy_from_slice(&self.now[y * w + x0..y * w + x1]);
        }
        if s.tip == Tip::Blur {
            self.seen = Some(self.below());
        }
        self.done.push(Op::Stroke(s));
        if let Some(s) = &mut self.stroke {
            s.points.clear();
        }
        self.cover = Cover::new(&self.canvas.sheet);
        area
    }

    /// The pen is lifted: what it drew, stroke by stroke.
    fn ended(&mut self) -> ([usize; 4], Vec<String>) {
        self.parted();
        let area = std::mem::replace(&mut self.touched, NOWHERE);
        let done = std::mem::take(&mut self.done);
        let text = |p: &[f64; 3]| if p[2] >= 1.0 { format!("{},{}", p[0], p[1]) } else { format!("{},{},{}", p[0], p[1], p[2]) };
        let points = done.iter().filter_map(|o| if let Op::Stroke(s) = o { Some(s.points.iter().map(text).collect::<Vec<_>>().join(" ")) } else { None }).collect();
        self.own[self.at].ops.extend(done);
        (self.stroke, self.last, self.seen) = (None, None, None);
        (area, points)
    }

    /// The bucket, or a sticker; it stays when it is let go.
    fn put(&mut self, op: &Op, stays: bool) -> [usize; 4] {
        let (w, h, locked) = (self.canvas.sheet.w, self.canvas.sheet.h, self.own[self.at].locked);
        let area = if let Op::Sticker(s) = op {
            s.stick(&mut self.now, &self.canvas.sheet, locked)
        } else {
            let seen = self.below();
            self.canvas.done(&mut self.now, op, locked, &|| seen.clone());
            [0, 0, w, h]
        };
        self.shown(area);
        self.touched = area;
        if stays {
            self.px.copy_from_slice(&self.now);
            self.own[self.at].ops.push(op.clone());
            self.touched = NOWHERE;
        }
        area
    }

    /// The finished picture, remembered under what it was made from.
    fn kept(&self) -> Image {
        let all: Vec<&Layer> = self.own.iter().collect();
        self.canvas.remember(self.layer(), &all[..self.at], self.px.as_slice().into());
        let own: Vec<&Layer> = self.own.iter().filter(|l| !l.ops.is_empty()).collect();
        made_once(finish::layers_key(&self.canvas, &own), || Image::from_rgba(self.canvas.sheet.w, self.canvas.sheet.h, self.out.clone()))
    }
}

/// Hair by hand.
impl Desk {
    /// A lock from its words, on the hair of the character.
    fn tress(&self, p: &Value) -> Result<Tress, String> {
        let part = part_of(p)?;
        let mut c = Character { hair: Hair { free: Vec::new(), combs: Vec::new(), ..self.head()?.1.clone() }, ..Character::default() };
        c.apply(&part).map_err(|e| format!("{}: {e}", part.kind))?;
        c.hair.free.pop().ok_or_else(|| "not a free strand".into())
    }

    /// A lock as it will look, with its points and lines on the figure.
    fn formed(&self, t: &Tress) -> Result<Answer, String> {
        let (way, hair) = self.head()?;
        let clear = self.set.as_ref().map(|c| c.clearing(&way.fig)).ok_or("there is no character on the desk yet")?;
        let (mut g, lines) = hair.formed(t, &clear);
        g.pos.iter_mut().for_each(|p| *p = way.bent(*p));
        lit_hair(&mut g);
        g.pos.iter_mut().for_each(|p| *p = way.fig.head_at(*p));
        let mut b = Pack::default();
        let mut said = b.mesh(&g);
        said["points"] = json!(words(&t.points));
        said["handles"] = json!(t.points.iter().map(|p| { let q = way.out(Vec3::new(p[0], p[1], p[2])); [q.x, q.y, q.z, p[3] * way.fig.head] }).collect::<Vec<_>>());
        said["lines"] = json!(lines.iter().map(|l| b.floats(l.iter().flat_map(|p| way.out(*p).to_array()))).collect::<Vec<_>>());
        said["long"] = json!(free::long(&t.points));
        Ok(Answer { said, data: b.0 })
    }

    /// The places of rays on the guide.
    fn on_guide(&self, all: &[Ray], lift: f64, mut last: Option<Vec3>) -> Result<Vec<Vec3>, String> {
        let (way, hair) = self.head()?;
        let mut out = Vec::new();
        for r in all {
            let (from, dir) = way.ray(r);
            // The guide is not bent, the head is: the ray is moved the other way until both meet.
            let mut p = hair.guided(from, dir, lift, last);
            for _ in 0..3 {
                let off = way.bent(p) - p;
                p = hair.guided(from - off, dir, lift, last);
            }
            last = Some(p);
            out.push(p);
        }
        Ok(out)
    }

    fn draw(&mut self, r: &Value) -> Result<Answer, String> {
        let lift = r["lift"].as_f64().unwrap_or(0.03).clamp(-0.05, 0.6);
        if r["start"] == true {
            self.way.clear();
        }
        let new = self.on_guide(&rays(&r["rays"])?, lift, self.way.last().copied())?;
        self.way.extend(new);
        let points = self.head()?.1.stroked(&self.way, lift);
        if points.len() < 2 || free::long(&points) < 0.02 {
            return Ok(Answer::of(json!({})));
        }
        let mut p = r["part"].clone();
        p[2]["points"] = json!(words(&points));
        self.formed(&self.tress(&p)?)
    }

    /// A lock with something done to it.
    fn lock(&mut self, r: &Value) -> Result<Answer, String> {
        let mut t = self.tress(&r["part"])?;
        let c = &r["change"];
        let (way, hair) = self.head()?;
        let at = |p: &[f64; 4]| Vec3::new(p[0], p[1], p[2]);
        // Widths of its own, as many as it has points.
        let widths = |t: &Tress| -> Vec<f64> { let n = t.points.len(); t.points.iter().enumerate().map(|(i, p)| if p[3] > 0.0 { p[3] } else { t.form.wide(i as f64 / (n - 1) as f64) }).collect() };
        if let Some(k) = c["smooth"].as_f64() {
            t.points = free::smoothed(&t.points, k);
        }
        if c["flip"] == true {
            t.points = free::flipped(&t.points);
        }
        if let Some(n) = c["count"].as_u64() {
            t.points = free::evened(&t.points, (n as usize).clamp(2, 32));
        }
        if let Some(k) = c["longer"].as_f64() {
            t.points = free::longer(&t.points, k.clamp(0.05, 6.0));
        }
        if let Some(k) = c["lift"].as_f64() {
            t.points = hair.lifted(&t.points, k);
        }
        if let Some(rows) = c["retouch"].as_array() {
            let all = rows.iter().map(ray).collect::<Result<Vec<_>, _>>()?;
            let stroke = self.on_guide(&all, hair.height(&t.points), None)?;
            t.points = free::retouched(&t.points, &stroke, c["reach"].as_f64().unwrap_or(0.09));
        }
        if let Some(i) = c["handle"].as_u64().map(|i| i as usize).filter(|i| *i < t.points.len()) {
            if let Some(w) = c["width"].as_f64() {
                let mut all = widths(&t);
                all[i] = w.clamp(0.001, 0.4);
                t.points.iter_mut().zip(all).for_each(|(p, w)| p[3] = w);
            }
            if !c["ray"].is_null() {
                let r = ray(&c["ray"])?;
                let old = at(&t.points[i]);
                let to = if c["guide"] == true {
                    self.on_guide(&[r], hair.height(&t.points[i..=i]), None)?[0]
                } else {
                    // On the plane through it that faces who looks at it.
                    let h = way.out(old);
                    way.back(r.from + r.way * ((h - r.from).dot(r.way)))
                };
                let (move_by, soft) = (to - old, c["soft"].as_f64().unwrap_or(0.0).clamp(0.0, 1.0));
                let places: Vec<Vec3> = t.points.iter().map(at).collect();
                for (j, p) in t.points.iter_mut().enumerate() {
                    let near = if j == i { 1.0 } else { (-((places[j] - places[i]).len() / (0.45 * soft + 1e-6)).powi(2)).exp() };
                    (p[0], p[1], p[2]) = (p[0] + move_by.x * near, p[1] + move_by.y * near, p[2] + move_by.z * near);
                }
            }
            if c["remove"] == true && t.points.len() > 2 {
                t.points.remove(i);
            }
        }
        if let Some(k) = c["insert"].as_f64() {
            let n = t.points.len();
            let f = (k * (n - 1) as f64).clamp(0.0, (n - 1) as f64 - 1e-6);
            if n < 32 {
                let p = crate::mesh::spline(&t.points, f);
                t.points.insert(f as usize + 1, p);
            }
        }
        if let Some(m) = numbers::<16>(&c["matrix"]) {
            // As the page writes it: column by column.
            let put = |p: Vec3| Vec3::new(m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12], m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13], m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14]);
            let size = Vec3::new(m[0], m[1], m[2]).len();
            for p in &mut t.points {
                let q = way.back(put(way.out(at(p))));
                *p = [q.x, q.y, q.z, p[3] * size];
            }
            t.form.width = (t.form.width * size).clamp(0.003, 0.4);
        }
        if t.points.iter().flatten().any(|c| !c.is_finite() || c.abs() > 7.9) {
            return Err("that is too far away".into());
        }
        t.points.iter_mut().for_each(|p| *p = p.map(|c| round(c, 1e4)));
        let mut out = self.formed(&t)?;
        out.said["width"] = json!(round(t.form.width, 1e4));
        Ok(out)
    }

    fn lined(&mut self) -> Result<&[free::Line], String> {
        if self.lines.is_none() {
            let (way, hair) = self.head()?;
            let clear = self.set.as_ref().map(|c| c.clearing(&way.fig)).ok_or("there is no character on the desk yet")?;
            let mut all = hair.lines(&clear);
            for l in &mut all {
                l.path.iter_mut().for_each(|p| *p = way.out(*p));
                l.wide.iter_mut().for_each(|w| *w *= way.fig.head);
            }
            self.lines = Some(all);
        }
        Ok(self.lines.as_deref().unwrap_or_default())
    }

    /// The lock or the group a ray meets.
    fn strand(&mut self, r: &Value) -> Result<Answer, String> {
        let ray = ray(&r["ray"])?;
        let slack = r["slack"].as_f64().unwrap_or(0.004);
        let mut best: Option<(f64, Value)> = None;
        for l in self.lined()? {
            for (i, w) in l.path.windows(2).enumerate() {
                let mid = (w[0] + w[1]) * 0.5;
                let far = (mid - ray.from).dot(ray.way);
                let gap = (ray.from + ray.way * far - mid).len() - 0.5 * (w[1] - w[0]).len() - l.wide.get(i).copied().unwrap_or(0.01);
                let score = far + 6.0 * gap.max(0.0);
                if gap < slack && far > 0.0 && best.as_ref().is_none_or(|b| score < b.0) {
                    best = Some((score, json!({ "group": l.group, "number": l.number, "twin": l.twin })));
                }
            }
        }
        Ok(Answer::of(best.map_or(json!({}), |b| b.1)))
    }

    /// The middle lines of all locks made by hand.
    fn strands(&mut self) -> Result<Answer, String> {
        let mut b = Pack::default();
        let all: Vec<Value> = self.lined()?.iter().map(|l| json!({ "group": l.group, "number": l.number, "twin": l.twin, "line": b.floats(l.path.iter().flat_map(|p| p.to_array())) })).collect();
        Ok(Answer { said: json!({ "strands": all }), data: b.0 })
    }

    /// The style, or one group, as locks that can be changed one by one.
    fn loosen(&self, r: &Value) -> Result<Answer, String> {
        let c = self.set.as_ref().ok_or("there is no character on the desk yet")?;
        // As they lie on the body, so that their points are where the locks are seen.
        let (way, _) = self.head()?;
        let clear = c.clearing(&way.fig);
        let all = match r["group"].as_u64() {
            Some(i) => c.hair.untangled(c.hair.combs.get(i as usize).ok_or("there is no such group")?, &clear),
            None => {
                let own = Hair { free: Vec::new(), combs: Vec::new(), ..c.hair.clone() };
                own.loosened(&crate::head::Head { neck: Figure::new(c.shape).neck(), tuck: own.over_ears(), ..crate::head::Head::plain(&c.face) }, &clear)
            }
        };
        let still = |t: &&Tress| t.points.len() > 1 && free::long(&t.points) > 0.011 && t.zone != Some(Zone::Fixed) || t.points.len() > 1;
        Ok(Answer::of(json!({ "strands": all.iter().filter(still).map(told).collect::<Vec<_>>() })))
    }
}

/// Poses and movements.
impl Desk {
    fn reach(&self, r: &Value) -> Result<Answer, String> {
        let mut pose: Pose = Vec::new();
        for (bone, t) in r["pose"].as_object().into_iter().flatten() {
            pose.push((bone.clone(), numbers::<3>(t).ok_or("a turn is [x, y, z] in degrees")?));
        }
        let to = place(&r["to"]).ok_or("reach: to= takes [x, y, z]")?;
        let out = reach::solve(&self.model, &pose, r["grip"].as_str().unwrap_or_default(), to)?;
        let new: Map<String, Value> = out.iter().filter(|(n, t)| !pose.iter().any(|(o, u)| o == n && t.iter().zip(u).all(|(a, b)| (a - b).abs() < 1e-6))).map(|(n, t)| (n.clone(), json!(t.map(|a| round(a, 1e2))))).collect();
        Ok(Answer::of(json!({ "pose": new })))
    }

    /// Moments as a `.vrma` file: each has `time`, `turns` (quaternions), `hips` and `faces`.
    fn motion(&self, r: &Value) -> Result<Answer, String> {
        self.who()?;
        let frames: Vec<vrma::Frame> = r["frames"]
            .as_array()
            .ok_or("motion: takes frames")?
            .iter()
            .map(|f| vrma::Frame {
                time: f["time"].as_f64().unwrap_or(0.0),
                turns: f["turns"].as_object().into_iter().flatten().filter_map(|(n, q)| Some((n.clone(), numbers::<4>(q)?))).collect(),
                hips: numbers::<3>(&f["hips"]).unwrap_or([0.0; 3]),
                faces: f["faces"].as_object().into_iter().flatten().filter_map(|(n, k)| Some((n.clone(), number(k)?))).collect(),
            })
            .collect();
        if frames.is_empty() {
            return Err("motion: takes one moment at least".into());
        }
        Ok(Answer { said: json!({ "frames": frames.len() }), data: vrma::write(&self.model, &frames) })
    }

    fn play(&self, r: &Value) -> Result<Answer, String> {
        let data = sculta_core::picture::from_base64(r["data"].as_str().ok_or("play: takes data")?)?;
        let frames = vrma::read(&data, r["most"].as_u64().unwrap_or(3600) as usize)?;
        let near = |c: f64| round(c, 1e5);
        // The way of the hips goes with the height of whoever moves.
        let tall = self.model.bones.iter().find(|b| b.name == "hips").map_or(1.0, |b| b.at.y);
        Ok(Answer::of(json!({ "frames": frames.iter().map(|f| json!({
            "time": f.time,
            "turns": f.turns.iter().map(|(n, q)| (n.clone(), json!(q.map(near)))).collect::<Map<_, _>>(),
            "hips": f.hips.map(|c| near(c * tall)),
            "faces": f.faces.iter().map(|(n, k)| (n.clone(), json!(near(*k)))).collect::<Map<_, _>>(),
        })).collect::<Vec<_>>() })))
    }
}
