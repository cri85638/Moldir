//! Organic modelling in Sculta-Pipe: soft volumes (`blob`, `limb`, `block`), what is done to them
//! (`carve`, `paint`, `place`) and `sculpt`, which fuses them into one watertight part.
//!
//! Soft volumes are [`Val::Clay`]. They stay soft while they sit in lists and `_names`, and
//! become a mesh in `sculpt()`, under a public name, or when a mesh operation needs one.

use super::{NamedArgs, Parser, Val};
use sculta_core::math::Vec3;
use sculta_core::op_cache::OpKeyBuilder;
use sculta_core::organic::field::Rot;
use sculta_core::organic::human::{self, Arm, Hair, Human, Leg, Outfit};
use sculta_core::organic::quadruped::{self, Markings, Pose, Quadruped};
use sculta_core::organic::{bird, fish, Bird, Fish};
use sculta_core::organic::{sculpt, Clay, Figure, Prim, Role, SculptOptions};
use sculta_core::PolyMesh;
use std::collections::HashMap;
use std::sync::Arc;

type Kwargs = HashMap<String, Val>;

/// Most soft volumes in one figure.
const MAX_CLAY: usize = 1024;
/// Joint softness when neither the piece nor `sculpt` sets one, as a share of the figure's size.
const DEFAULT_BLEND: f64 = 0.02;
const DEFAULT_COLOR: [f32; 3] = [0.80, 0.66, 0.56];

pub(super) const NAMES: &[&str] = &["blob", "limb", "block", "carve", "paint", "place", "sculpt", "human", "quadruped", "bird", "fish"];

pub(super) fn is_clay_pipe_op(name: &str) -> bool {
    matches!(name, "carve" | "paint" | "place" | "sculpt")
}

pub(super) fn max_positional(name: &str) -> Option<usize> {
    Some(match name {
        "blob" | "block" => 3,
        "limb" | "carve" | "place" => 1,
        "paint" => 2,
        "human" | "quadruped" | "bird" | "fish" => 1,
        _ => return None,
    })
}

pub(super) fn allowed_kwargs(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "blob" => &["rx", "r", "radius", "ry", "rz", "at", "center", "rot", "rotate", "k", "color", "soft", "tag"],
        "limb" => &["points", "pts", "flat", "curved", "at", "rot", "rotate", "k", "k_tip", "color", "soft", "tag"],
        "block" => &["sx", "sy", "sz", "round", "at", "center", "rot", "rotate", "k", "color", "soft", "tag"],
        "carve" => &["shape", "k"],
        "paint" => &["shape", "color", "soft", "grow", "on", "tag"],
        "place" => &["shapes", "at", "rot", "rotate", "scale"],
        "sculpt" => &["shapes", "sym", "k", "detail", "color", "at", "rot", "rotate"],
        "human" => &[
            "height", "heads", "build", "muscle", "figure", "pose", "arm_l", "arm_r", "leg_l", "leg_r", "head", "lean",
            "hair", "outfit", "skin", "hair_color", "eyes", "top", "bottom", "shoes", "at", "rot", "rotate",
        ],
        "quadruped" => &[
            "species", "height", "build", "body", "leg", "neck", "head", "snout", "ear", "tail", "floppy", "pose",
            "markings", "color", "color2", "dark", "eyes", "at", "rot", "rotate",
        ],
        "bird" => &[
            "species", "height", "build", "wings", "neck", "head", "beak", "leg", "tail", "color", "color2", "hood",
            "horn", "eyes", "at", "rot", "rotate",
        ],
        "fish" => &[
            "species", "length", "build", "fins", "tail", "bend", "color", "color2", "fin_color", "eyes", "at", "rot",
            "rotate",
        ],
        _ => return None,
    })
}

/// Whether a value is soft volumes and nothing else.
pub(super) fn holds_clay(v: &Val) -> bool {
    match v {
        Val::Clay(_) => true,
        Val::List(items) => !items.is_empty() && items.iter().all(holds_clay),
        _ => false,
    }
}

fn collect(v: &Val, out: &mut Vec<Clay>, ctx: &str) -> Result<(), String> {
    match v {
        Val::Clay(c) => out.push((**c).clone()),
        Val::List(items) => items.iter().try_for_each(|i| collect(i, out, ctx))?,
        Val::Mesh(_) => {
            return Err(format!(
                "{ctx}: got a finished mesh; it takes soft volumes from blob(), limb(), block() or human(). \
                 Keep helpers soft by starting their name with '_' (_arm = limb(...)), and turn or move them with place()"
            ))
        }
        _ => return Err(format!("{ctx}: expected soft volumes from blob(), limb(), block() or human()")),
    }
    if out.len() > MAX_CLAY {
        return Err(format!("{ctx}: more than {MAX_CLAY} soft volumes in one figure"));
    }
    Ok(())
}

pub(super) fn to_val(clay: Vec<Clay>) -> Val {
    Val::List(clay.into_iter().map(|c| Val::Clay(Arc::new(c))).collect())
}

fn number(kw: &Kwargs, names: &[&str], ctx: &str) -> Result<Option<f64>, String> {
    kw.get_any(names).map(|v| v.as_num(ctx)).transpose()
}

fn point(kw: &Kwargs, names: &[&str], ctx: &str) -> Result<Option<Vec3>, String> {
    kw.get_any(names).map(|v| v.as_vec3(ctx)).transpose()
}

fn color(kw: &Kwargs, ctx: &str) -> Result<Option<[f32; 3]>, String> {
    named_color(kw, "color", ctx)
}

fn named_color(kw: &Kwargs, name: &str, ctx: &str) -> Result<Option<[f32; 3]>, String> {
    let c = kw.get(name).map(|v| v.as_rgba(ctx)).transpose()?;
    Ok(c.map(|c| [c[0], c[1], c[2]].map(|v| v.clamp(0.0, 1.0))))
}

/// The entry of `values` at the position `name` has in `names`.
fn choose<T: Copy>(kw: &Kwargs, key: &str, names: &[&str], values: &[T], ctx: &str) -> Result<Option<T>, String> {
    let Some(given) = text(kw, key, ctx)? else { return Ok(None) };
    names
        .iter()
        .position(|n| *n == given)
        .and_then(|i| values.get(i).copied())
        .map(Some)
        .ok_or_else(|| format!("{ctx}: unknown {key} '{given}' (use {})", names.join(", ")))
}

/// Overwrite `slot` when the call names it.
fn set<T>(slot: &mut T, value: Option<T>) {
    if let Some(v) = value {
        *slot = v;
    }
}

fn human_spec(pos: &[Val], kw: &Kwargs, metre: f64, ctx: &str) -> Result<Human, String> {
    let mut h = Human::default();
    h.height *= metre;
    if let Some(v) = pos.first() {
        h.height = v.as_num(ctx)?;
    }
    if let Some(p) = text(kw, "pose", ctx)? {
        h.pose(&p).map_err(|e| format!("{ctx}: {e}"))?;
    }
    for (slot, key) in [
        (&mut h.height, "height"),
        (&mut h.heads, "heads"),
        (&mut h.build, "build"),
        (&mut h.muscle, "muscle"),
        (&mut h.figure, "figure"),
        (&mut h.lean, "lean"),
    ] {
        set(slot, number(kw, &[key], ctx)?);
    }
    for (side, key) in ["arm_l", "arm_r"].into_iter().enumerate() {
        if let Some(v) = kw.get(key) {
            let bad = || format!("{ctx}: {key} must be (swing, out, bend) or (swing, out, bend, twist) in degrees");
            let Val::List(a) = v else { return Err(bad()) };
            let a = a.iter().map(|x| x.as_num(ctx)).collect::<Result<Vec<_>, _>>()?;
            h.arms[side] = match a[..] {
                [swing, out, bend] => Arm { swing, out, bend, twist: 0.0 },
                [swing, out, bend, twist] => Arm { swing, out, bend, twist },
                _ => return Err(bad()),
            };
        }
    }
    for (side, key) in ["leg_l", "leg_r"].into_iter().enumerate() {
        set(&mut h.legs[side], point(kw, &[key], ctx)?.map(|a| Leg { swing: a.x, out: a.y, bend: a.z }));
    }
    set(&mut h.head, point(kw, &["head"], ctx)?.map(Vec3::to_array));
    let hair = [Hair::Short, Hair::Bob, Hair::Long, Hair::Ponytail, Hair::Bun, Hair::None];
    set(&mut h.hair, choose(kw, "hair", human::HAIR, &hair, ctx)?);
    let outfits = [Outfit::Casual, Outfit::Sport, Outfit::Bodysuit];
    set(&mut h.outfit, choose(kw, "outfit", human::OUTFITS, &outfits, ctx)?);
    for (slot, key) in [
        (&mut h.skin, "skin"),
        (&mut h.hair_color, "hair_color"),
        (&mut h.eyes, "eyes"),
        (&mut h.top, "top"),
        (&mut h.bottom, "bottom"),
        (&mut h.shoes, "shoes"),
    ] {
        set(slot, named_color(kw, key, ctx)?);
    }
    Ok(h)
}

fn text(kw: &Kwargs, name: &str, ctx: &str) -> Result<Option<String>, String> {
    kw.get(name).map(|v| v.as_str(ctx).map(str::to_string)).transpose()
}

/// `(x,y,z)` rounded for a message, without the minus sign rounding can leave on a zero.
fn coords(p: Vec3, digits: usize) -> String {
    let unit = 10f64.powi(digits as i32);
    let [x, y, z] = p.to_array().map(|v| (v * unit).round() / unit + 0.0);
    format!("({x:.digits$},{y:.digits$},{z:.digits$})")
}

/// `(x, y, z, r)` points.
fn limb_points(v: &Val, ctx: &str) -> Result<Vec<(Vec3, f64)>, String> {
    let bad = || format!("{ctx}: expected [(x, y, z, r), ...], a radius r at every point");
    let Val::List(items) = v else { return Err(bad()) };
    items
        .iter()
        .map(|it| match it {
            Val::List(p) if p.len() == 4 => Ok((
                Vec3::new(p[0].as_num(ctx)?, p[1].as_num(ctx)?, p[2].as_num(ctx)?),
                p[3].as_num(ctx)?,
            )),
            _ => Err(bad()),
        })
        .collect()
}

/// The species name of an animal, first argument or `species=`.
fn species<'a>(pos: &'a [Val], kw: &'a Kwargs, names: &[&str], ctx: &str) -> Result<&'a str, String> {
    pos.first()
        .or(kw.get("species"))
        .ok_or_else(|| format!("{ctx}: missing species, one of {}", names.join(", ")))?
        .as_str(ctx)
}

fn quadruped_spec(pos: &[Val], kw: &Kwargs, metre: f64, ctx: &str) -> Result<Quadruped, String> {
    let name = species(pos, kw, quadruped::SPECIES, ctx)?;
    let mut q = Quadruped::species(name).map_err(|e| format!("{ctx}: {e}"))?;
    q.height *= metre;
    for (slot, key) in [
        (&mut q.height, "height"),
        (&mut q.build, "build"),
        (&mut q.body, "body"),
        (&mut q.leg, "leg"),
        (&mut q.neck, "neck"),
        (&mut q.head, "head"),
        (&mut q.snout, "snout"),
        (&mut q.ear, "ear"),
        (&mut q.tail, "tail"),
    ] {
        set(slot, number(kw, &[key], ctx)?);
    }
    set(&mut q.floppy, kw.get("floppy").map(|v| v.as_bool(ctx)).transpose()?);
    let poses = [Pose::Stand, Pose::Walk, Pose::Run, Pose::Sit];
    set(&mut q.pose, choose(kw, "pose", quadruped::POSES, &poses, ctx)?);
    let markings = [Markings::Plain, Markings::Belly, Markings::Stripes, Markings::Patches, Markings::Socks];
    set(&mut q.markings, choose(kw, "markings", quadruped::MARKINGS, &markings, ctx)?);
    for (slot, key) in
        [(&mut q.color, "color"), (&mut q.color2, "color2"), (&mut q.dark, "dark"), (&mut q.eyes, "eyes")]
    {
        set(slot, named_color(kw, key, ctx)?);
    }
    Ok(q)
}

fn bird_spec(pos: &[Val], kw: &Kwargs, metre: f64, ctx: &str) -> Result<Bird, String> {
    let mut b = Bird::species(species(pos, kw, bird::SPECIES, ctx)?).map_err(|e| format!("{ctx}: {e}"))?;
    b.height *= metre;
    for (slot, key) in [
        (&mut b.height, "height"),
        (&mut b.build, "build"),
        (&mut b.wings, "wings"),
        (&mut b.neck, "neck"),
        (&mut b.head, "head"),
        (&mut b.beak, "beak"),
        (&mut b.leg, "leg"),
        (&mut b.tail, "tail"),
    ] {
        set(slot, number(kw, &[key], ctx)?);
    }
    for (slot, key) in [
        (&mut b.color, "color"),
        (&mut b.color2, "color2"),
        (&mut b.hood, "hood"),
        (&mut b.horn, "horn"),
        (&mut b.eyes, "eyes"),
    ] {
        set(slot, named_color(kw, key, ctx)?);
    }
    Ok(b)
}

fn fish_spec(pos: &[Val], kw: &Kwargs, metre: f64, ctx: &str) -> Result<Fish, String> {
    let mut f = Fish::species(species(pos, kw, fish::SPECIES, ctx)?).map_err(|e| format!("{ctx}: {e}"))?;
    f.length *= metre;
    for (slot, key) in [
        (&mut f.length, "length"),
        (&mut f.build, "build"),
        (&mut f.fins, "fins"),
        (&mut f.tail, "tail"),
        (&mut f.bend, "bend"),
    ] {
        set(slot, number(kw, &[key], ctx)?);
    }
    for (slot, key) in
        [(&mut f.color, "color"), (&mut f.color2, "color2"), (&mut f.fin_color, "fin_color"), (&mut f.eyes, "eyes")]
    {
        set(slot, named_color(kw, key, ctx)?);
    }
    Ok(f)
}

impl Parser<'_> {
    /// Evaluate an organic function; `None` when `name` is not one.
    pub(super) fn eval_organic(
        &mut self,
        name: &str,
        pos: &[Val],
        kw: &Kwargs,
        ctx: &str,
    ) -> Result<Option<Val>, String> {
        let tell = |e: String| format!("{ctx}: {}", e.split_once(": ").map_or(e.as_str(), |(_, m)| m));
        let size = |i: usize, names: &[&str]| -> Result<Option<f64>, String> {
            Ok(match number(kw, names, ctx)? {
                Some(v) => Some(v),
                None => pos.get(i).map(|v| v.as_num(ctx)).transpose()?,
            })
        };
        let shape = |names: &[&str]| {
            pos.first().or(kw.get_any(names)).ok_or_else(|| format!("{ctx}: missing soft volume"))
        };
        let at = || Ok::<_, String>(point(kw, &["at", "center"], ctx)?.unwrap_or(Vec3::ZERO));
        let rot = || Ok::<_, String>(Rot::euler_deg(point(kw, &["rot", "rotate"], ctx)?.unwrap_or(Vec3::ZERO)));
        let prim = match name {
            "blob" => {
                let rx = size(0, &["rx", "r", "radius"])?.ok_or_else(|| format!("{ctx}: missing radius"))?;
                let ry = size(1, &["ry"])?.unwrap_or(rx);
                let rz = size(2, &["rz"])?.unwrap_or(ry);
                Prim::blob(at()?, Vec3::new(rx, ry, rz), rot()?).map_err(tell)?
            }
            "block" => {
                let sx = size(0, &["sx"])?.ok_or_else(|| format!("{ctx}: missing size"))?;
                let sy = size(1, &["sy"])?.unwrap_or(sx);
                let sz = size(2, &["sz"])?.unwrap_or(sy);
                let round = number(kw, &["round"], ctx)?.unwrap_or(0.15 * sx.min(sy).min(sz));
                Prim::block(at()?, Vec3::new(sx, sy, sz), round, rot()?).map_err(tell)?
            }
            "limb" => {
                let pts = limb_points(shape(&["points", "pts"])?, ctx)?;
                let flat = point(kw, &["flat"], ctx)?.unwrap_or(Vec3::splat(1.0));
                let curved = kw.get("curved").map(|v| v.as_bool(ctx)).transpose()?.unwrap_or(true);
                let p = Prim::limb(&pts, curved, flat, Rot::IDENTITY).map_err(tell)?;
                p.placed(&rot()?, Vec3::ZERO, at()?)
            }
            "carve" | "paint" => {
                let mut clay = Vec::new();
                collect(shape(&["shape"])?, &mut clay, ctx)?;
                let tint = match (kw.get("color"), pos.get(1)) {
                    (None, Some(v)) => {
                        color(&HashMap::from([("color".to_string(), v.clone())]), ctx)?
                    }
                    _ => color(kw, ctx)?,
                };
                let (soft, grow, k) =
                    (number(kw, &["soft"], ctx)?, number(kw, &["grow"], ctx)?, number(kw, &["k"], ctx)?);
                let tag = text(kw, "tag", ctx)?;
                let only: Vec<String> = match kw.get("on") {
                    None => Vec::new(),
                    Some(Val::List(items)) => {
                        items.iter().map(|v| v.as_str(ctx).map(str::to_string)).collect::<Result<_, _>>()?
                    }
                    Some(v) => vec![v.as_str(ctx)?.to_string()],
                };
                if name == "paint" && tint.is_none() && grow.is_none() && tag.is_none() {
                    return Err(format!("{ctx}: needs color=(r,g,b), grow= or tag="));
                }
                for c in &mut clay {
                    if name == "carve" {
                        c.role = Role::Carve;
                        c.blend = k.or(c.blend);
                        c.blend_tip = k.or(c.blend_tip);
                    } else {
                        c.role = Role::Paint;
                        c.color = tint;
                        c.soft = soft;
                        c.grow = grow.unwrap_or(0.0);
                        c.only.clone_from(&only);
                        c.tag = tag.clone();
                    }
                }
                return Ok(Some(if clay.len() == 1 { Val::Clay(Arc::new(clay.remove(0))) } else { to_val(clay) }));
            }
            "place" => {
                let mut clay = Vec::new();
                collect(shape(&["shapes"])?, &mut clay, ctx)?;
                let scale = number(kw, &["scale"], ctx)?.unwrap_or(1.0);
                if !scale.is_finite() || scale <= 0.0 {
                    return Err(format!("{ctx}: scale must be a positive number (got {scale})"));
                }
                let (rot, at) = (rot()?, at()?);
                // Left and right pairs mean the figure is whole: moving it off the middle must
                // not make sym="x" copy the pieces that used to sit there.
                let whole = clay.iter().any(|c| c.prims.len() > 1);
                return Ok(Some(to_val(
                    clay.into_iter()
                        .map(|c| {
                            let mut c = c.scaled(scale).map_prims(|p| p.placed(&rot, Vec3::ZERO, at));
                            c.one_sided |= whole;
                            c
                        })
                        .collect(),
                )));
            }
            "human" | "quadruped" | "bird" | "fish" => {
                let metre = 1.0 / self.scene.unit.meters_per_unit();
                let (figure, base) = match name {
                    "human" => human_spec(pos, kw, metre, ctx).map(|h| (h.build(), h.skin)),
                    "quadruped" => quadruped_spec(pos, kw, metre, ctx).map(|q| (q.build(), q.color)),
                    "bird" => bird_spec(pos, kw, metre, ctx).map(|b| (b.build(), b.color)),
                    _ => fish_spec(pos, kw, metre, ctx).map(|f| (f.build(), f.color)),
                }?;
                let figure = figure.map_err(|e| format!("{ctx}: {e}"))?;
                return Ok(Some(self.figure_val(name, figure, base, &rot()?, at()?)));
            }
            "sculpt" => {
                let mut shapes = pos.to_vec();
                shapes.extend(kw.get("shapes").cloned());
                return Ok(Some(Val::Mesh(Arc::new(self.sculpt_vals(&shapes, kw, ctx)?))));
            }
            _ => return Ok(None),
        };
        let mut c = Clay::new(prim);
        c.blend = number(kw, &["k"], ctx)?;
        // A blob has no far end: its one softness holds all over.
        c.blend_tip = if name == "limb" { number(kw, &["k_tip"], ctx)? } else { c.blend };
        c.color = color(kw, ctx)?;
        c.soft = number(kw, &["soft"], ctx)?;
        c.tag = text(kw, "tag", ctx)?;
        Ok(Some(Val::Clay(Arc::new(c))))
    }

    /// Place a ready-made figure and tell the caller where its main points ended up.
    fn figure_val(&mut self, name: &str, figure: Figure, base: [f32; 3], rot: &Rot, at: Vec3) -> Val {
        let mut figure = figure.placed(rot, at);
        for c in figure.clay.iter_mut().filter(|c| c.role == Role::Add) {
            c.color.get_or_insert(base);
        }
        let size = figure.anchors.iter().map(|a| a.1.len()).fold(0.0, f64::max);
        // Four significant digits of the figure's size are plenty to aim at a face.
        let digits = (3.0 - size.max(1e-6).log10().floor()).clamp(0.0, 6.0) as usize;
        let places: Vec<String> = figure
            .anchors
            .iter()
            .map(|(n, p)| format!("{n}={}", coords(*p, digits)))
            .collect();
        self.scene.push_note(format!("{name} points: {}", places.join(" ")));
        to_val(figure.clay)
    }

    /// Fuse soft volumes into one mesh, with the options `sculpt()` takes.
    pub(super) fn sculpt_vals(&mut self, shapes: &[Val], kw: &Kwargs, ctx: &str) -> Result<PolyMesh, String> {
        let mut clay = Vec::new();
        for v in shapes {
            collect(v, &mut clay, ctx)?;
        }
        match text(kw, "sym", ctx)?.as_deref() {
            None | Some("none" | "off") => {}
            Some("x") => clay = clay.into_iter().map(Clay::paired_x).collect(),
            Some(other) => {
                return Err(format!(
                    "{ctx}: sym must be \"x\" (left and right alike) or \"none\", got \"{other}\"; figures face -Y"
                ))
            }
        }
        let mut span = sculta_core::math::Aabb::empty();
        for p in clay.iter().filter(|c| c.role == Role::Add).flat_map(|c| &c.prims) {
            span.min = span.min.min(p.bounds().min);
            span.max = span.max.max(p.bounds().max);
        }
        let longest = if span.is_valid() { span.size().x.max(span.size().y).max(span.size().z) } else { 0.0 };
        let limit = self.scene.max_faces_per_part;
        let mut opts = SculptOptions {
            detail: number(kw, &["detail"], ctx)?.unwrap_or(1.0),
            blend: number(kw, &["k"], ctx)?.unwrap_or(longest * DEFAULT_BLEND),
            color: color(kw, ctx)?.unwrap_or(DEFAULT_COLOR),
            max_faces: if limit == 0 { usize::MAX } else { limit },
            op_id: 0,
        };
        let turn = point(kw, &["rot", "rotate"], ctx)?;
        let shift = point(kw, &["at"], ctx)?;

        let key = self.scene.has_op_cache().then(|| {
            let mut key = OpKeyBuilder::default();
            key.text("sculpt");
            key.debug(&(&clay, &opts, turn, shift));
            key
        });
        let key = key.and_then(|k| self.scene.op_key(k));
        if let Some((mesh, ..)) = key.as_ref().and_then(|k| self.scene.cached_op(k)) {
            return Ok(mesh);
        }
        let mark = self.scene.op_mark();
        opts.op_id = self.scene.next_op();
        let made = sculpt(&clay, &opts).map_err(|e| format!("{ctx}: {}", e.trim_start_matches("sculpt: ")))?;
        if made.detail < opts.detail * 0.9 {
            self.scene.push_warning(format!(
                "{ctx}: detail lowered from {} to {:.2} to stay under {limit} faces; split the figure into parts for more",
                opts.detail, made.detail
            ));
        }
        if made.lost > 0 {
            self.scene.push_warning(format!(
                "{ctx}: {} pieces are too small for a figure of this size and may be missing; raise detail or make them a part of their own",
                made.lost
            ));
        }
        if let [_, loose, ..] = made.islands.as_slice() {
            let c = loose.center();
            self.scene.push_warning(format!(
                "{ctx}: {} separate pieces; one near {} does not touch the rest. Overlap it or raise its k",
                made.islands.len(),
                coords(c, 3)
            ));
        }
        let mut mesh = made.mesh;
        if let Some(r) = turn {
            mesh.rotate_deg(r.x, r.y, r.z);
        }
        if let Some(p) = shift {
            mesh.translate(p);
        }
        let result = (mesh, None, (None, None));
        if let Some(key) = key {
            self.scene.store_op(key, &mark, &result);
        }
        Ok(result.0)
    }
}
