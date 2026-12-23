//! `character(...)`: an anime character from names, colours and measures.
//!
//! The value is an ordinary mesh. A part that is given one unchanged also gets the rigged
//! character behind it, which draws its own previews and writes `.vrm` and `.glb`.

use super::{Parser, Val};
use sculta_anime::avatar::{Figure, Worn, ANCHORS};
use sculta_anime::describe::{describe, Arg, KEYS, OUTSIDE};
use sculta_core::math::Vec3;
use std::collections::HashMap;
use std::sync::Arc;

pub(super) const NAME: &str = "character";
/// Most pieces one character can wear.
const MAX_WORN: usize = 32;

pub(super) fn allowed_kwargs() -> &'static [&'static str] {
    &KEYS
}

impl Parser<'_> {
    pub(super) fn eval_character(&mut self, pos: &[Val], kw: &HashMap<String, Val>, ctx: &str) -> Result<Val, String> {
        let base = pos.first().map_or(Ok("girl"), |v| v.as_str(ctx))?;
        let mut args = Vec::new();
        for (k, v) in kw.iter().filter(|(k, _)| !OUTSIDE.contains(&k.as_str())) {
            let arg = match v {
                Val::Num(n) => Arg::Num(*n),
                Val::Bool(b) => Arg::Flag(*b),
                Val::Str(s) | Val::BareAxis(s) => Arg::Text(s.clone()),
                Val::List(_) => {
                    let c = v.as_rgba(&format!("{ctx}: {k}="))?;
                    Arg::Color([c[0], c[1], c[2]].map(f64::from))
                }
                _ => return Err(format!("{ctx}: {k}= does not take a mesh; use wear=[(\"head\", mesh)]")),
            };
            args.push((k.clone(), arg));
        }
        args.sort_by(|a, b| a.0.cmp(&b.0));
        let mut d = describe(base, &args).map_err(|e| format!("{ctx}: {e}"))?;
        if !kw.contains_key("name") {
            if let Some(part) = self.current_target.as_deref() {
                d.character.name = part.trim_start_matches('_').to_string();
            }
        }
        let mut worn = Vec::new();
        if let Some(w) = kw.get("wear") {
            let bad = || format!("{ctx}: wear= takes [(\"{}\", mesh), ...]", ANCHORS.join("|"));
            let Val::List(items) = w else { return Err(bad()) };
            // One pair may come without the list around it.
            let one = matches!(items.first(), Some(Val::Str(_)));
            let pairs = if one { std::slice::from_ref(w) } else { &items[..] };
            if pairs.len() > MAX_WORN {
                return Err(format!("{ctx}: wear= takes at most {MAX_WORN} pieces; join some with add()"));
            }
            for p in pairs {
                let Val::List(p) = p else { return Err(bad()) };
                match &p[..] {
                    [Val::Str(a), Val::Mesh(m)] => worn.push(Worn { anchor: a.clone(), mesh: m }),
                    _ => return Err(bad()),
                }
            }
        }
        let at = kw.get("at").map_or(Ok(Vec3::ZERO), |v| v.as_vec3(ctx))?;
        let turn = kw.get("rot").map_or(Ok(0.0), |v| match v {
            Val::List(_) => v.as_vec3(ctx).map(|r| r.z),
            _ => v.as_num(ctx),
        })?;
        let figure = Figure::new(&d, &worn, at, turn).map_err(|e| format!("{ctx}: {e}"))?;
        let mesh = Arc::new(figure.mesh());
        self.avatars.push((Arc::clone(&mesh), Arc::new(figure)));
        Ok(Val::Mesh(mesh))
    }
}
