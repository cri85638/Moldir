//! `character("girl", [body(...), eyes(...), hair(...), wear(...), prop(...)])`: an anime character
//! put together from parts.
//!
//! A part is a value of its own, so it can be named, kept in lists and overridden: a later part
//! changes only what it names. In place of a base name an existing character can be given, which
//! is then changed: `hero = character(hero, [eyes(gap=1.05)])`. The character is an ordinary mesh; a scene part that is given one
//! unchanged also gets the rigged figure behind it, which draws its own previews and writes
//! `.vrm` and `.glb`.

use super::{Parser, Val};
use sculta_anime::avatar::{Design, Figure, Look, ANCHORS};
use sculta_anime::parts::{base, kind, Arg, Part, BASES, FACES, KINDS, SHOWS};
use sculta_core::math::Vec3;
use sculta_core::PolyMesh;
use std::collections::HashMap;
use std::sync::Arc;

/// A part waiting to be put on a character.
#[derive(Debug, Clone)]
pub(crate) enum Piece {
    Part(Part),
    Prop(String, Arc<PolyMesh>),
}

const NAME: &str = "character";
const KEYS: &[&str] = &["parts", "pose", "face", "look", "hands", "show", "name", "at", "rot"];
/// Most parts in one character, and most props.
const MAX_PARTS: usize = 768;
const MAX_PROPS: usize = 32;

pub(super) fn is_ours(name: &str) -> bool {
    name == NAME || kind(name).is_some()
}

pub(super) fn names() -> impl Iterator<Item = &'static str> {
    std::iter::once(NAME).chain(KINDS.iter().map(|k| k.0))
}

pub(super) fn max_positional(name: &str) -> usize {
    match name {
        NAME | "prop" => 2,
        _ => 1,
    }
}

pub(super) fn allowed_kwargs(name: &str) -> &'static [&'static str] {
    kind(name).map_or(KEYS, |k| k.2)
}

fn collect(v: &Val, out: &mut Vec<Piece>, ctx: &str) -> Result<(), String> {
    match v {
        Val::Piece(p) => out.push((**p).clone()),
        Val::List(items) => items.iter().try_for_each(|i| collect(i, out, ctx))?,
        _ => return Err(format!("{ctx}: parts must come from {}", KINDS.map(|k| format!("{}()", k.0)).join(", "))),
    }
    if out.len() > MAX_PARTS {
        return Err(format!("{ctx}: more than {MAX_PARTS} parts"));
    }
    Ok(())
}

fn argument(v: &Val, key: &str, ctx: &str) -> Result<Arg, String> {
    Ok(match v {
        Val::Num(n) => Arg::Num(*n),
        Val::Bool(b) => Arg::Flag(*b),
        Val::Str(s) | Val::BareAxis(s) => Arg::Text(s.clone()),
        Val::List(rows) if matches!(rows.first(), Some(Val::List(_))) => {
            let mut wide = false;
            let mut row = |r: &Val| match r {
                Val::List(r) if matches!(r.len(), 2..=4) => {
                    wide |= r.len() == 4;
                    let mut out = [0.0; 4];
                    for (o, v) in out.iter_mut().zip(r.iter()) {
                        *o = v.as_num(ctx)?;
                    }
                    Ok(out)
                }
                _ => Err(format!("{ctx}: {key}= takes rows of two to four numbers")),
            };
            let rows = rows.iter().map(&mut row).collect::<Result<Vec<_>, String>>()?;
            if wide { Arg::Path(rows) } else { Arg::Points(rows.iter().map(|r| [r[0], r[1], r[2]]).collect()) }
        }
        // A place, a way or a turn; everything else in one row of numbers is a colour.
        Val::List(r) if matches!(key, "at" | "move" | "turn" | "wind" | "light") && matches!(r.len(), 2 | 3) => {
            let mut out = [0.0; 3];
            for (o, v) in out.iter_mut().zip(r.iter()) {
                *o = v.as_num(ctx)?;
            }
            Arg::Points(vec![out])
        }
        Val::List(_) => {
            let c = v.as_rgba(&format!("{ctx}: {key}="))?;
            Arg::Color([c[0], c[1], c[2]].map(f64::from))
        }
        _ => return Err(format!("{ctx}: {key}= does not take a mesh; use prop(\"head\", mesh)")),
    })
}

impl Parser<'_> {
    pub(super) fn eval_character(&mut self, name: &str, pos: &[Val], kw: &HashMap<String, Val>, ctx: &str) -> Result<Val, String> {
        let tell = |e: String| format!("{ctx}: {e}");
        if name == "prop" {
            let [Val::Str(at), Val::Mesh(m)] = pos else {
                return Err(format!("{ctx}: takes a place and a mesh: prop(\"{}\", mesh)", ANCHORS.join("|")));
            };
            // A bone goes as well as one of the places with a name.
            let bone = at.starts_with("left") || at.starts_with("right") || ["hips", "spine", "chest", "upperChest", "neck"].contains(&at.as_str());
            if !ANCHORS.contains(&at.as_str()) && !bone {
                return Err(format!("{ctx}: \"{at}\" is not one of {}, nor a bone such as leftFoot", ANCHORS.join("|")));
            }
            let three = |k: &str| kw.get(k).map_or(Ok(Vec3::ZERO), |v| v.as_vec3(ctx));
            let (shift, turn, size) = (three("at")?, three("turn")?, kw.get("size").map_or(Ok(1.0), |v| v.as_num(ctx))?);
            if !(0.001..=1000.0).contains(&size) {
                return Err(format!("{ctx}: size={size} is outside 0.001..1000"));
            }
            let mut mesh = Arc::clone(m);
            if !kw.is_empty() {
                let [(sx, cx), (sy, cy), (sz, cz)] = [turn.x, turn.y, turn.z].map(|a| a.to_radians().sin_cos());
                for p in &mut Arc::make_mut(&mut mesh).verts {
                    let q = *p * size;
                    let q = Vec3::new(q.x, q.y * cx - q.z * sx, q.y * sx + q.z * cx);
                    let q = Vec3::new(q.x * cy + q.z * sy, q.y, q.z * cy - q.x * sy);
                    *p = Vec3::new(q.x * cz - q.y * sz, q.x * sz + q.y * cz, q.z) + shift;
                }
            }
            return Ok(Val::Piece(Arc::new(Piece::Prop(at.clone(), mesh))));
        }
        if name != NAME {
            let word = pos.first().map(|v| v.as_str(ctx).map(str::to_string)).transpose()?;
            let mut args = kw.iter().map(|(k, v)| Ok((k.clone(), argument(v, k, ctx)?))).collect::<Result<Vec<_>, String>>()?;
            args.sort_by(|a, b| a.0.cmp(&b.0));
            // A picture may be written out in the script or lie in a file.
            for (_, a) in args.iter_mut().filter(|a| a.0 == "image") {
                if let Arg::Text(t) = a {
                    if !t.starts_with("data:") {
                        *a = Arg::Bytes(self.scene.read_asset(t).map_err(tell)?.into());
                    }
                }
            }
            return Ok(Val::Piece(Arc::new(Piece::Part(Part::new(name, word, args).map_err(tell)?))));
        }

        // A name, or a character made earlier, also in another call.
        let mut design = match pos.first() {
            Some(Val::Mesh(m)) => {
                let made = self.avatars.iter().find(|a| Arc::ptr_eq(&a.0, m)).map(|a| &*a.1).or_else(|| self.scene.avatar_of(m));
                let made = made.and_then(|a| a.as_any().downcast_ref::<Figure>());
                made.ok_or_else(|| format!("{ctx}: that mesh is not a character, or was changed after it was made"))?.design.clone()
            }
            who => {
                let who = who.map_or(Ok(BASES[0]), |v| v.as_str(ctx))?;
                Design { character: base(who).map_err(tell)?, props: Vec::new(), pose: "relaxed".into(), face: FACES[0].into(), look: [0.0; 2], hands: Default::default() }
            }
        };
        let mut pieces = Vec::new();
        for v in pos.get(1).into_iter().chain(kw.get("parts")) {
            collect(v, &mut pieces, ctx)?;
        }
        let c = &mut design.character;
        for p in &pieces {
            match p {
                Piece::Part(p) => c.apply(p).map_err(|e| format!("{ctx}: {}(): {e}", p.kind))?,
                // One thing at a place: a new prop takes the old one's.
                Piece::Prop(at, mesh) => {
                    if pos.first().is_some_and(|v| matches!(v, Val::Mesh(_))) {
                        design.props.retain(|p| p.0 != *at);
                    }
                    design.props.push((at.clone(), Arc::clone(mesh)));
                }
            }
        }
        if design.props.len() > MAX_PROPS {
            return Err(format!("{ctx}: at most {MAX_PROPS} props; join some with add()"));
        }
        let text = |k: &str, default: &str| kw.get(k).map_or(Ok(default.to_string()), |v| v.as_str(ctx).map(str::to_string));
        c.name = text("name", "")?;
        if c.name.is_empty() {
            c.name = self.current_target.as_deref().unwrap_or(NAME).trim_start_matches('_').to_string();
        }
        let at = kw.get("at").map_or(Ok(Vec3::ZERO), |v| v.as_vec3(ctx))?;
        let turn = kw.get("rot").map_or(Ok(0.0), |v| match v {
            Val::List(_) => v.as_vec3(ctx).map(|r| r.z),
            _ => v.as_num(ctx),
        })?;
        for w in c.odd_proportions() {
            self.scene.push_warning(tell(w));
        }
        (design.pose, design.face) = (text("pose", &design.pose)?, text("face", &design.face)?);
        match kw.get("look") {
            None => {}
            Some(Val::Str(s)) => {
                design.look = match s.as_str() {
                    "ahead" => [0.0, 0.0],
                    "left" => [1.0, 0.0],
                    "right" => [-1.0, 0.0],
                    "up" => [0.0, 1.0],
                    "down" => [0.0, -1.0],
                    _ => return Err(format!("{ctx}: look=\"{s}\" is not one of ahead|left|right|up|down, or (left, up) from -1 to 1")),
                }
            }
            Some(Val::List(l)) if l.len() == 2 => {
                let to = [l[0].as_num(ctx)?, l[1].as_num(ctx)?];
                if to.iter().any(|v| !(-1.0..=1.0).contains(v)) {
                    return Err(format!("{ctx}: look=(left, up) takes numbers from -1 to 1"));
                }
                design.look = to;
            }
            Some(_) => return Err(format!("{ctx}: look= takes ahead|left|right|up|down, or (left, up) from -1 to 1")),
        }
        design.hands = match kw.get("hands") {
            None => design.hands,
            Some(Val::List(l)) if l.len() == 2 => [l[0].as_str(ctx)?.to_string(), l[1].as_str(ctx)?.to_string()],
            Some(v) => [v.as_str(ctx)?.to_string(), v.as_str(ctx)?.to_string()],
        };
        let figure = Figure::new(design, &Look { show: &text("show", SHOWS[0])?, at, turn }).map_err(tell)?;
        for w in figure.missing() {
            self.scene.push_warning(tell(w));
        }
        let mesh = Arc::new(figure.mesh());
        self.avatars.push((Arc::clone(&mesh), Arc::new(figure)));
        Ok(Val::Mesh(mesh))
    }
}
