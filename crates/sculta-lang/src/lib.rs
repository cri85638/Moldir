//! sculta-lang: Parsers and transactional evaluators for Sculta's modeling languages.
//!
//! - `pipeline` (`Sculta-Pipe`, default): Declarative pipe notation
//!   (`name = prim(...) | op(...)`) with named keyword arguments and semantic selectors.
//! - `compact` (`Sculta-DSL`): Positional line-oriented notation
//!   (`new f box 4 2 .4` / `sub f cyl .5 1 @ ...`).

mod bare_expr;
pub mod compact;
mod pipe_expr;
pub mod pipeline;
mod repair;

/// Measures of an anime face after what was found on a picture, for the picture tools of the skill.
pub use sculta_anime::seen::face as read_face;

use sculta_core::{Observation, Scene, SceneError};
use std::fmt;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

/// Typed error returned by `eval_script_typed`, eliminating string-sniffing at CLI/server boundaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LangError {
    InvariantViolation {
        context: String,
        part: String,
        reason: String,
    },
    Message(String),
}

impl LangError {
    pub fn from_scene(context: impl Into<String>, err: SceneError) -> Self {
        let context = context.into();
        match err {
            SceneError::InvariantViolation { part, reason } => Self::InvariantViolation {
                context,
                part,
                reason,
            },
            other => Self::Message(format!("{context}: {other}")),
        }
    }

    pub fn is_invariant_violation(&self) -> bool {
        matches!(self, Self::InvariantViolation { .. })
    }
}

impl fmt::Display for LangError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvariantViolation {
                context,
                part,
                reason,
            } => write!(
                f,
                "{context}: invariant violation on '{part}': {reason} (auto-rolled back)"
            ),
            Self::Message(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for LangError {}

impl From<String> for LangError {
    fn from(s: String) -> Self {
        Self::Message(s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    Pipe,
    Compact,
}

impl Dialect {
    pub fn parse_name(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "pipe" | "sculta-pipe" | "a" | "default" => Ok(Self::Pipe),
            "compact" | "dsl" | "sculta-dsl" | "b" => Ok(Self::Compact),
            _ => Err(format!("unknown dialect '{s}' (use 'pipe' or 'compact')")),
        }
    }
}

/// Evaluate a script in the chosen dialect against a Scene, returning a compact Observation.
/// On any error, the Scene is automatically rolled back to its pre-eval state (transactional!).
pub fn eval_script(scene: &mut Scene, dialect: Dialect, src: &str) -> Result<Observation, String> {
    eval_script_typed(scene, dialect, src).map_err(|e| e.to_string())
}

/// Typed variant of [`eval_script`] returning [`LangError`] so callers can distinguish
/// strict invariant violations without substring sniffing.
pub fn eval_script_typed(
    scene: &mut Scene,
    dialect: Dialect,
    src: &str,
) -> Result<Observation, LangError> {
    eval_script_with_unit_typed(scene, dialect, src, None)
}

/// Apply an optional starting unit inside the same undo/rollback boundary as the script.
pub fn eval_script_with_unit(
    scene: &mut Scene,
    dialect: Dialect,
    src: &str,
    unit: Option<sculta_core::Unit>,
) -> Result<Observation, String> {
    eval_script_with_unit_typed(scene, dialect, src, unit).map_err(|e| e.to_string())
}

/// Typed variant of [`eval_script_with_unit`] using `Scene::with_transaction`.
///
/// When a Sculta-Pipe script fails, the error gains a verified `; fix: <corrected line>`
/// (see `repair`). Scripts that evaluate today are unaffected: repair runs only on failure.
pub fn eval_script_with_unit_typed(
    scene: &mut Scene,
    dialect: Dialect,
    src: &str,
    unit: Option<sculta_core::Unit>,
) -> Result<Observation, LangError> {
    // Ignore a single UTF-8 BOM at the start of either dialect.
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    match eval_script_core(scene, dialect, src, unit) {
        Err(LangError::Message(msg)) if dialect == Dialect::Pipe => {
            // The failed transaction already rolled `scene` back to its pre-eval state.
            // Disable filesystem imports on the scratch copy so speculative hint verification
            // can never read local files that the failing script never reached (#902).
            let mut base = scene.clone();
            base.allow_fs_import = false;
            #[cfg(not(target_arch = "wasm32"))]
            let started = Instant::now();
            Err(LangError::Message(repair::annotate(src, msg, |patched| {
                // Verification re-runs the script; heavy scripts keep the plain error.
                #[cfg(not(target_arch = "wasm32"))]
                if started.elapsed() > REPAIR_TIME_BUDGET {
                    return Err("repair budget spent".to_string());
                }
                let mut scratch = base.clone();
                eval_script_core(&mut scratch, dialect, patched, unit)
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            })))
        }
        other => other,
    }
}

/// Wall-clock cap on verifying fixes for one failed eval.
#[cfg(not(target_arch = "wasm32"))]
const REPAIR_TIME_BUDGET: std::time::Duration = std::time::Duration::from_millis(400);

fn eval_script_core(
    scene: &mut Scene,
    dialect: Dialect,
    src: &str,
    unit: Option<sculta_core::Unit>,
) -> Result<Observation, LangError> {
    #[cfg(not(target_arch = "wasm32"))]
    let t0 = Instant::now();
    let prev = scene.invariants_map();
    scene.with_transaction(|sc| {
        if let Some(unit) = unit {
            sc.unit = unit;
        }
        sc.require_unperturbed_session()
            .map_err(|e| LangError::from_scene("eval", e))?;
        sc.take_notes();
        sc.take_warnings();
        sc.subsurf_seam_warnings.clear();
        let (_, events) = sculta_core::boolean::with_tool_nudge_report(|| match dialect {
            Dialect::Pipe => pipeline::eval_pipe_inner(sc, src),
            Dialect::Compact => compact::eval_compact_inner(sc, src).map_err(|e| {
                if is_invariant_violation_err(&e) {
                    LangError::InvariantViolation {
                        context: String::new(),
                        part: String::new(),
                        reason: e,
                    }
                } else {
                    LangError::Message(e)
                }
            }),
        })?;
        sc.accept_boolean_nudges("eval: nested Boolean", "scene", &events)
            .map_err(|e| LangError::from_scene("eval", e))?;
        Ok::<(), LangError>(())
    })?;
    #[cfg(not(target_arch = "wasm32"))]
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    #[cfg(target_arch = "wasm32")]
    let ms = 0.0;
    let obs = scene.observe(ms, Some(&prev));
    scene.take_notes();
    scene.take_warnings();
    Ok(obs)
}

/// Returns true when an `eval_script` error string originated from a strict manifold/invariant
/// violation (`SceneError::InvariantViolation`), so CLIs can exit with the documented code `3`.
pub fn is_invariant_violation_err(err: &str) -> bool {
    err.contains("invariant violation on '")
}

/// Formal GBNF grammar for zero-syntax-error constrained decoding (llama.cpp / XGrammar / vLLM).
pub const SPEC_PIPE_GBNF: &str = include_str!("../../../grammar/sculta_pipe.gbnf");

/// Concise reference for Sculta-Pipe (~485 o200k tokens).
/// Keeps core MCP tool schemas strictly under 800 tokens; advanced topics load on demand via `spec_topic`.
pub const SPEC_PIPE: &str = r#"Sculta-Pipe (Z-up, watertight, default m; scalars persist; # comment, // floor-div):
name = expr | op (multi-line |; _tmp local; del("name"); def f(a=1)=expr; [e for i in range(n)], [e for i in xs], [e for (x,z) in pairs]; mesh lists union; [..]+[..]; add/cut/union([..]); len/sum; math +-*/ // % sqrt sin cos tan asin acos atan atan2 abs pi; "+" joins str+num; last exports, pass --scene/scene=true for all).
Prims (at=(x,y,z)|[...], z0=Z, rot=(rx,ry,rz)):
box(sx,sy,sz) cyl(r,h,segs=32,axis=z) [6:k*60deg] cone(r0,r1,h,segs=32) sphere(r,segs=32,rings=) icosphere(r,subdiv=1) torus(R,r,segs=32,rings=) pipe(ro,ri,h)
revolve([(r,z),...],segs=32) extrude2d([(x,y),...],z0,z1,holes=) loft([(z,[(x,y),...]),...],t=0) sheet([[(x,y,z),...],...],t=0.02,closed=false) gear(z,m=,h=,bore=)
arc_tube(center=,rx=,rz=,start=-90,end=90,r=) tube([(x,y,z),...],r=) thread(r0,r1,pitch,turns) text3d("T",height=,depth=)
Ops (| or op(m,...); add/cut take at=):
add(b,at=) cut(b,at=) intersect(b) mirror(x|y|z) array(n,step) radial(n,r=,axis=z) shell(t,open_top=true) subsurf(levels=1,crease=false)
bevel(edges,w,segs=1) [vertical|top_rim|bottom_rim|outer_rim|sharp|seam|between(a,b)|all] extrude(faces,d) inset(faces,amt,depth=0) [top|bottom|sides|all]
move(x,y,z) rot(rx,ry,rz) scale(sx,sy,sz) align(x|y|z,min|center|max,val) on(base) align_z0(z)
mat(name,color=(r,g,b[,a]),metallic=0,roughness=0.5,alpha=1,emissive=(r,g,b),transmission=0,double_sided=false) color(r,g,b[,a]) smooth(angle=35) flat() group(path) inst(p,at=,rot=,group=) units("mm") [m|cm|mm|um|in|ft] clearance(a,b) section(part,z) features(part)
People: character("girl|boy|woman|man",[hair("bob"),eyes(),wear("hoodie")],pose=) -> rigged .vrm; use topic anime first. Soft shapes (topic organic): quadruped("dog|cat|horse|bear") bird("songbird|duck|eagle",wings=0) fish("trout|tropical|shark") sculpt(_clay+[blob(),limb()],sym="x")
Limits: 4096 stmts, 200k faces/part, 512 range/at/batch, 8192 comp, 16/2048 macro, 256 array (64 overlap); inst() for copies.
Topics: deform(solidify,deform,smooth_add/cut) curves(bezier,nurbs,sweep,rect2d/fillet2d/cut2d) uv(unwrap,tangents,decimate,vcolor) remesh(remesh,repair,bisect,load) scene(group,inst,assert,swing_clear) anime organic stdlib(cbore,heatset,snap,gusset,hinge,d_shaft,oring) limits"#;

/// Compact 1-line usage signature for progressive-topic ops, attached inline on errors to save an `inspect(topic=...)` turn.
pub fn op_usage_hint(name: &str) -> Option<&'static str> {
    match name {
        "character" => Some("character(\"girl|boy|woman|man\", [body(), head(), eyes(), hair(), bangs(), wear(\"hoodie\"), prop(\"hand_r\", mesh)], pose=, face=, show=)"),
        "solidify" => Some("solidify(t, offset=-1.0, open_top=false)"),
        "deform" => Some("deform(\"bend\"|\"twist\"|\"taper\", axis=x|y|z, angle=45, factor=0.5, subdivs=0) | deform(\"curve\", path=[(x,y,z),...], axis=x|y|z) | deform(\"lattice\", corners=[8 pts]) | deform(\"noise\", amount=0.2, scale=1.0, octaves=4, seed=0)"),
        "bezier" => Some("bezier([(x,y,z),...], segs=24)"),
        "nurbs" | "bspline" => Some("nurbs([(x,y,z),...], degree=3, segs=32, weights=)"),
        "sweep" => Some("sweep(profile2d, path3d, scale_end=1.0, scales=, cap=\"flat\"|\"round\"|\"round_tip\", twist=0.0, closed=false, up=)"),
        "unwrap" | "uv" => Some("unwrap(angle=45, margin=0.01)"),
        "tangents" => Some("tangents(mode=\"mikk\"|\"radial\", origin=(x,y,z), axis=z)"),
        "decal_anchor" | "anchor" => Some("decal_anchor(name, size=(w,h[,d]), at=(x,y,z), normal=(0,0,1), up=(0,1,0), mode=)"),
        "vcolor" | "bake_color" => Some("vcolor(color=(r,g,b), low=, high=, ramp=[(pos,(r,g,b)),...], axis=z, sun=(x,y,z), shadow=, ambient=0.35, steps=0, ao=0, faces=, multiply=false)"),
        "decimate" | "lod" => Some("decimate(ratio=0.5, faces=)"),
        "remesh" => Some("remesh(voxel_size=0.0)"),
        "repair" => Some("repair(weld_tol=0.0, fill_holes=true, fix_winding=true)"),
        "smooth_add" | "sadd" => Some("smooth_add(other, r, voxel_size=0.0, at=)"),
        "smooth_cut" | "scut" => Some("smooth_cut(other, r, voxel_size=0.0, at=)"),
        "smooth_intersect" | "sintersect" => Some("smooth_intersect(other, r, voxel_size=0.0, at=)"),
        "blob" => Some("blob(rx, ry=rx, rz=ry, at=, rot=, k=, color=, tag=)"),
        "limb" => Some("limb([(x,y,z,r),...], flat=(1,1,1), curved=true, k=, k_tip=, color=, tag=)"),
        "block" => Some("block(sx, sy, sz, round=, at=, rot=, k=, color=, tag=)"),
        "carve" => Some("carve(blob|limb|block, k=)"),
        "paint" => Some("paint(blob|limb|block, color=(r,g,b), soft=0, grow=0, on=\"tag\"|[\"a\",\"b\"])"),
        "place" => Some("place(clay, at=(x,y,z), rot=(rx,ry,rz), scale=1)"),
        "sculpt" => Some("sculpt([clay,...], sym=\"none\"|\"x\", k=, detail=1, color=(r,g,b))"),
        "human" => Some("human(height=1.75, heads=7.5, build=0.5, muscle=0.4, figure=0.4, pose=\"stand\", arm_l=(swing,out,bend[,twist]), leg_l=(swing,out,bend), head=(turn,nod,tilt), hair=, outfit=, skin=, top=, bottom=)"),
        "quadruped" => Some("quadruped(\"dog\"|\"cat\"|\"horse\"|\"bear\", height=, pose=\"stand\"|\"walk\"|\"run\"|\"sit\", build=0.5, body=1, leg=1, neck=1, head=1, snout=1, ear=1, tail=1, floppy=, markings=, color=, color2=)"),
        "bird" => Some("bird(\"songbird\"|\"duck\"|\"eagle\", height=, wings=0, build=0.5, neck=1, head=1, beak=1, leg=1, tail=1, color=, color2=, hood=, horn=)"),
        "fish" => Some("fish(\"trout\"|\"tropical\"|\"shark\", length=, build=0.5, fins=1, tail=1, bend=0, color=, color2=, fin_color=)"),
        "rect2d" => Some("rect2d(w, h, at=(0,0), r=0, segs=8)"),
        "circle2d" => Some("circle2d(r, at=(0,0), segs=32)"),
        "ellipse2d" => Some("ellipse2d(rx, ry, at=(0,0), segs=32)"),
        "slot2d" => Some("slot2d(length, width, at=(0,0), segs=16)"),
        "regpoly2d" => Some("regpoly2d(n, r, at=(0,0), rot=0)"),
        "fillet2d" => Some("fillet2d(r, segs=6)"),
        "chamfer2d" => Some("chamfer2d(d)"),
        "offset2d" => Some("offset2d(d, join=\"miter\"|\"round\", segs=6)"),
        "union2d" | "cut2d" | "intersect2d" => Some("cut2d(other_2d_profile)"),
        "swing_clear" => Some("swing_clear(moving, obstacle, origin=(0,0,0), axis=z, deg=90, steps=24, tol=0)"),
        "slide_clear" => Some("slide_clear(moving, obstacle, dir=x, dist=1.0, steps=24, tol=0)"),
        "grounded" => Some("grounded(part, z=0, tol=1e-4)"),
        "connected" => Some("connected([part], tol=1e-4)"),
        "bisect" => Some("bisect(normal=(0,0,1), offset=0.0, clear_inner=false)"),
        "load_scene" => Some("load_scene(\"path.glb\", yup=, frames=)"),
        "load_solid" => Some("load_solid(\"path.glb\", yup=)"),
        "load" | "import" => Some("load(\"path.glb|obj|stl\", yup=, union=false)"),
        "intent" => Some("intent(\"seated\"|\"reveal\"|\"display\"|\"sheet\")"),
        "noise" => Some("noise(x, y=0, z=0, seed=0)"),
        "scatter" => Some("scatter(part, count, seed=0, faces=)"),
        "group" => Some("group(\"parent/child\") or group(\"parent/child\", [\"a\", \"b\"])"),
        "inst" | "instance" => Some("inst(proto, at=[(x,y,z),...], rot=[(rx,ry,rz),...], scale=, group=, name=)"),
        _ => None,
    }
}

/// How to design an anime character with `character()`.
const ANIME_TOPIC: &str = r##"Sculta-Pipe // Anime characters, built from parts: rigged quad-mesh people with painted eyes, hair locks, clothes and ink lines:
`hero = character("girl|boy|woman|man", [parts], pose=, face=, show=)` as ONE public name. The base already has professional proportions and a full look: name only what makes this character different, but give every person a face of their own: a head("..."), a shape and a colour of eyes, brows, and two or three small changes in head(), nose() and mouth(). Each part is its own call with its own measures; parts apply in order and a later one changes only the keys it names. A finished character can stand in place of the base, also in a later eval, so an adjustment is one short line and everything else stays as it was:
mio = character("girl", [hair("ponytail", color="#3d6b5c"), wear("sailor", trim="#2f6b57")])
mio = character(mio, [eyes(gap=1.03)], pose="walk")
PARTS (numbers are factors, 1 = usual, unless a range is given; colours "#rrggbb" or (r,g,b)):
- `body("slim|athletic|muscular|curvy|stout|petite", height=metres, heads=6.6, legs=, shoulders=, chest=ribcage, bust=0..3 (1.8 usual for "woman") and glutes=0..3 (1 usual; both above 0.7 for grown women only), muscle=0..2 (1 usual for "man"; chest, shoulders, arms, from 1.2 belly and back), waist=, hips=, arms=, arm_width=, leg_width=, neck=, hands=, feet=, sway=0..1.5, male=0..1, skin=, nails=varnish)`; the word is a whole build and keys after it change single measures ("curvy" for "woman" only); heads: 6.6 teen, 7-7.3 adult; the bust of a grown woman hangs on bones of its own that swing a little in viewers, sway=0 leaves them out
- `head("soft|plain|sharp|lively|doll|little|keen|mature|elegant|feline|merry|gentle" or an everyday person "quiet|kind|strong|broad|serious|simple|sunny|poised|round|fine", much=0..1.2 of it, width=, depth=, crown=, cheeks=, jaw=, chin=length, point=0 round..1 sharp jaw, tip=0 pointed..1 blunt tip of the chin (0.5), ears=, elf=0..1.5 pointed ears, blush=0..1, hatch=0..1 strokes on the blush)`: the word is the FACE of a finished head, for women and men, with lashes and brows that later eyes(), lashes() and brows() replace; "little" is a child's, for "girl" and "boy" only; an everyday person brings eyes, brows, nose and mouth too: say it before them
- EYES are layers that never touch each other. `eyes("round|almond|doe|bright|child|gentle|droopy|sleepy|hooded|cat|upturned|fox|sharp|stern|hero|narrow|elegant|flat|smiling|siren|phoenix|vixen|languid|regal|doll|fluffy|bambi|idol|block|blade|serpent|lady|owl|simple|glam|diva|magical|puppet|sly|button|smoky", width=, height=, gap=, y=-6..6, tilt=degrees, lid=0..0.7 lowered, peak=-1 nose..1 temple, top=-1 pointed..1 straight, bottom=-1 drawn up..1 deep, inner=/outer=-0.6..0.6 corners, iris=size, pupil=, shine=, lash=size, flick=, lash_color=, fold=0..2, shadow="none"|colour on the lid)` is the SHAPE with its lashes
- `lashes("natural|wedge|wing|swoop|liner|line|thorns|cloud|hairs|burst|bar|fang|feather|hook|glam|smoky|crown|heavy|split", color=, size=, flick=-0.6..0.8 up, band=thickness, wing=, long=spikes, lower=0..2 below)` other lashes on any shape; band, wing, long, lower are for the drawn ones, not "natural"
- `iris("sky|sapphire|navy|ice|aqua|teal|mint|emerald|jade|lime|olive|gold|amber|honey|hazel|brown|coffee|black|ruby|crimson|coral|rose|sakura|violet|amethyst|lavender|silver|sunset|ocean|aurora|galaxy|candy|flame|forest|orange|copper|wine|magenta|neon|white", color=, second=light below, night=dark above, left=colour or name for one odd eye, style="glow|soft|rays|ring|crescent|gem|stars|deep|flat|rings|half|ink", pupil="tall|round|slit|wide|dot|star|heart|none", light="oval|double|triple|window|sparkle|none")` is the COLOUR; `eyes(color=)` still sets a plain one
- `brows("natural|soft|straight|flat|arched|high|angled|round|thin|thick|bushy|sharp|fierce|stern|gentle|worried|long|short|tapered|ribbon|leaf|bow|comma|dot|bean|slash|corner|wistful|slit", color=, size=, y=, tilt=, arch=-1..2, peak=0.15..0.9, corner=0 round..1, length=0.2..1.4, inner=/outer=0..2 thickness at the ends, slit=0..0.9 shaved line)` `nose(size=, y=)` `mouth(width=, y=, lips=colour|"none", full=0.4..2 of painted lips)`
- `mark("mole|freckles|scar|stitches|star|heart|moon|drop|diamond|clover|bandage|whiskers|stripes|lines|stubble|moustache|goatee|beard", x=, y=, size=, turn=degrees, color=, both=true on both sides)` lies on the skin of the face, in its usual place unless told; x to the character's left, y over the chin, in head heights (eye 0.186,0.38, nose 0.24, mouth 0.135); repeat it for more, `mark("none")` wipes all. `mark(points=[(x,y),...], color=)` fills any outline
- A FACE FROM A PICTURE: the skill's `picture.py face` writes body skin, head, eyes, lashes, iris, brows, nose, mouth and marks
- `hair("bob|short|long|hime|wavy|spiky|messy|twin_tails|low_twin|ponytail|buns|braid|twin_braids|half_up|wolf|curly|undercut|slick", color=, tips=second hue, volume=0..2, spiky=0..1, layers=0 one length..1 cut in steps, blunt=0 points..1 cut straight, part=-30..60 degrees the parting moves to the left, wave=0..1.5, curls=0..1 ringlets, curl=-2 out..2 in, shine=0..1, ahoge=true, fillet=true metal band, pearls=true, metal=colour, seed=, own=false hides the style's own locks)` sets a whole style, "bare" leaves only the cap for hair made by hand; medieval ones: "crown_braid|maiden|temple_braids|ram_horns|long_braids|crespine|coazzone|valkyrie|shieldmaiden|braided_bun|loop_braids|princess|florentine|tonsure|page|bowl|norman|viking|suebian|squire"; then `bangs("straight|swept|parted|spiky|none", length=, width=, sweep=degrees)` `sidelocks(length=, width=)` `hairback(length=, width=)` `tails("none|twin|low_twin|pony|low|half_up|buns|front|side|bun|horns|nets|temples|loops|crown", length=, width=, y=, braided=true, wrapped=true ribbon, knotted=true, back=0..1 a side tail further behind, mirror=true on the left, tie=colour of the band)` `braids("none|band|thin|rows|crown", width=)` over any style. sidelocks/hairback/tails lengths are head heights below mid-head: 0.45 nape, 0.7 chin, 1.2 shoulders, 2.5 waist
- HAIR FROM A PICTURE: the skill's `picture.py hair` writes it. `hair("drawn", color=, tips=, turn=degrees the head is turned to the viewer's right, mass=[(y,left,right),...] outline without points, spiky=, wave=, curls=)`, `hairback(length=)` for what the picture hides, and `strand(points=[(x,y) or (x,y,half width),...] from root to tip as seen in the picture, layer=0 under..2 on top, lift=, width=, mirror=true for the hidden side too, behind=true behind ear and jaw)` for every lock, `strand("tail", points=, depth=-0.4)` for a tied one; head heights from the chin, x to the viewer's right
- `dye(y=, color=)`, repeated, gives hair of any style several colours one under the other: it has `color=` down to the first one and fades from each to the next; y over the chin in head heights (0.8 forehead, 0.6 middle, 0 chin, -0.4 shoulder), `dye("none")` takes them out
- `lock(angle=0 front 90 left 180 back, length=, width=0.05, sweep=degrees, lift=, curl=)` adds one lock by hand; repeat it for more
- HAIR BY HAND, over any style or over "bare": `strand("free", points="x,y,z,half width x,y,z ..." from root to tip in head heights from the chin (x to the character's left, z to the front; skull 0..1.0 high, 0.37 to the side, front 0.11, back -0.78), width=0.05, thick=0.34, section="leaf|round|diamond|triangle|square|flat", twist=degrees, root=0.45, taper=0.45 where it narrows, end=0 width of the tip, wave=, curls=, fine= detail, layer=0..2, color=, tips=, mirror=true, zone="fringe|sides|back|tails|spikes|strays|still", follow=true swings with the lock before it)` is one lock; `strands("fringe|side|back|crown", from=degrees, to=, count=, start=0..1.6 from the crown, length=, uneven=0..1, sweep=, spread=, lift=, full=, curl=, seed=, mirror=, and the form of a strand)` grows a group from a few measures. Up to 8 colours of their own. `swing("all|fringe|sides|back|tails|spikes|strays|still", stiff=1, drag=0..1, gravity=0..2, limit=degrees, bones=1..16, fixed=0..0.95 share that keeps still, room=1)` is how a zone moves
- CLOTHES, one call each, a top first and what is sewn or worn on it after: `wear("sailor|shirt|tshirt|sweater|hoodie|blazer", color=, trim=, sleeves="short|long|puff"|0.2..1, puff=0..1.6 full sleeves, fit=, hem=0.58..0.74, pattern=, ink=)` `wear("top", neckline="crew|scoop|v|boat|square|sweetheart|straps"|[(share of the way to the shoulder, height),...])` has no collar; `wear("dress", neckline=, hem=0.04..0.51, flare=, pleats=true)` is top and skirt in one; sleeves="none" on top, dress, shirt, tshirt. `wear("skirt|pants|shorts", color=, pattern=, ink=, hem=0.04..0.51 (knee 0.37), flare=)`, `wear("skirt", pleats=false)` is smooth. pattern="plain|stripes|dots|flowers|gingham|plaid|argyle|stars|hearts|hawaiian|palms|leaves|waves|fruits|tie_dye|strawberries|lemons|daisies|sakura|scales|leopard|bandana|sunset|rainbow|seeds" (skirts and shorts also "hem") in the colour ink=. `wear("socks", height="none|ankle|knee|thigh|tights", color=)` `wear("loafers|sneakers|boots|sandals|barefoot", color=)` `wear("bow|tie|scarf|no_neckwear", color=, size=)`. A top brings its own colours and neckwear, so put neckwear after it; a shirt is tucked in unless it has hem=. fabric="cotton|jersey|sweat|linen|denim|twill|wool|tweed|knit|corduroy|fleece|silk|satin|velvet|leather|suede|lycra|neoprene|terry|crochet" on any garment gives it the threads of a scan, the shine, the weight and the fall of that cloth; without it each garment has its usual one. The skill's `picture.py cloth` names the fabric of a picture
- CLOTH FALLS by itself in every picture of a dressed character: it hangs, folds and lies on the body in the pose. `drape("usual|fine|quick|none", wind=(to its left, to its back, up) 9.8 as strong as weight, folds=0..2.5, weight=0.2..4)`: fine is for close looks, none for a fast draft. fit= below 1 is worn tight. `photo(look="tension")` paints how tightly clothes are held, blue slack to red tight, and the line about the character then says where each is tight, in newtons to a metre
- `wear("kimono", color=, trim=collar and sash, puff=0.2 short..1.6 long hanging sleeves, pattern=, ink=, hem=)` brings its wrap, white socks and sandals; `wear("skirt", color="#c8283a", hem=0.09)` after it makes a shrine maiden. TRAVELLER: `wear("tabard", color=, trim=, hem=)` `wear("coat", color=, trim=, hem=0.12..0.5, flare=, fit=, pattern="plain|flap")` (long, hooded, open, over any top) `wear("no_coat")` `wear("belt", color=)` `wear("boots", height="knee", trim=straps)`. MEDIEVAL: `wear("tunic|gown", color=, trim=embroidery, sleeves=, fit=, hem=0.03 floor..0.55)` brings linen, belt, hose and pointed shoes along; `wear("hose", color=)` `wear("turnshoes|riding_boots", color=)`
- OVER THE TOP: `wear("jacket", kind="bomber|varsity|denim", color=, trim=, sleeves=, fit=, hem=)` `wear("cardigan|vest", color=, trim=)` `wear("cape", color=, trim=inside, hem=0.05..0.62, flare=)` `wear("apron", color=, trim=, hem=)` `wear("no_layers")`
- SEWN ON, color= and size=0.4..2 for each: `wear("ruffles", at="hem|tiers (all over a skirt)|neck|cuffs|front")` `wear("buttons", at="front|double")` `wear("pockets", at="hips|chest")` `wear("ribbon", at="chest|waist|back|hem")` `wear("sash", at="back|side|front|plain")` with its bow; repeat a word with another at= for more; `wear("no_trims")`
- WORN BESIDE THEM, color=, trim=, size=0.5..1.6 for each: `wear("hat", kind="cap|witch|beret|beanie|straw|top|crown|santa|sun|bucket|panama|visor|bandana|swim_cap|swim_hood")` `wear("headband", kind="plain|maid|flowers|bow")` `wear("ears", kind="fox|cat|bunny|bear")` `wear("horns", kind="demon|oni|ram|dragon|unicorn")` `wear("halo")` `wear("headphones", kind="plain|cat")` `wear("flower|hairpins|eyepatch", at="left|right")` `wear("earrings", kind="drops|hoops|studs")` `wear("choker", kind="plain|bell|bow|wide")` `wear("necklace", kind="pendant|pearls|lei|shells")` `wear("gloves", height="wrist|elbow|long")` `wear("wings", kind="angel|bat|fairy")` `wear("tail", kind="cat|fox|devil|dragon")` `wear("glasses|hair_bow", color=)` `wear("cat_ears")` `wear("sunglasses", kind="classic|round|heart|cat", at="eyes|head")` `wear("goggles|snorkel", at="eyes|head")` `wear("bracelets|anklet|beach_bag|towel|waist_bag")` `wear("no_extras")`. Any of them but gloves takes move=(x,y,z) metres (x its left, -y in front, z up), turn=(x,y,z) degrees and bone="leftHand" or any other to put it elsewhere: glasses pushed up into the hair are move=(0,-0.012,0.098), turn=(-24,0,0). Hats press the hair down; ears and furry tails take the colour of the hair; wings and tails swing
- "woman" and "man" have a whole body under their clothes: `wear("no_top")` `wear("no_bottom")` take these off, down to a plain body smooth as a doll's; teenagers stay dressed. For these two also `wear("swimsuit", color=, trim=seam colour, pattern="plain|window", neck=0 high..1 deep, back=0..1, straps=0.6..1.6, legs=0 low..1 high, window_width=/window_height=0.4..1.15, window_drop=0..1, seam=0.5..2.5)` in place of top and bottom, `wear("no_swimsuit")`: it always covers bust, seat and crotch; and `tan_lines("bikini|none", color=light skin)`, where a bikini top and shorts kept the sun off. For all `wear("rubber_boots", color=, trim=sole)`
- BEACH, for everybody, each with color=, trim=, pattern=, ink=, fabric=: `wear("camp_shirt", kind="open|closed")` over a T-shirt, `wear("beach_shirt|tank|kaftan|beach_robe|towel_poncho|maxi_dress|life_vest")` `wear("trunks", kind="swim|board|retro")` `wear("pareo", hem=)` `wear("shorts", kind="cutoff")` `wear("pants", kind="linen")` `wear("flip_flops|slides|strap_sandals|huaraches|espadrilles|water_shoes")`. Only for "woman" and "man": `wear("swimsuit", kind="sport|halter|strapless|one_shoulder|skirted")` `wear("rash_guard", kind="long|short")` `wear("wetsuit", kind="long|short")` `wear("burkini")` `wear("crochet_dress")` `wear("pareo", kind="dress")`; for "man" `wear("trunks", kind="brief|boxer|jammer")`; for "woman" `wear("bikini_top", kind="triangle|string|wrap|bandeau|sport|flounce|tankini|high_neck|one_shoulder|cup|tie|cross_back|square|short_sleeve|long_sleeve|zip|off_shoulder|frill_straps|two_tier|peplum|gathered|big_bow|ring|fringe|sailor|buttons|one_frill|crochet")` `wear("bikini_bottom", kind="classic|string|high|shorty|side_tie|skirt|bike|frill|wrap|rings|belted|ruched|drawstring|bow|fringe|tiers|pleated|sarong|runner")`. Suits are pulled over the body like elastic cloth and always cover bust, seat and crotch
- `print("top|sleeves|bottom", points=[(x,y),...], color=)` draws a shape on top, dress, trousers or smooth skirt, later ones over earlier: x = degrees round the body as seen from the front (0 middle, 90 side, 180 back), y = height, 1 the chin (chest 0.84, waist 0.72, knee 0.37); on sleeves x = 0 shoulder..1 wrist, y = degrees round the arm. Stripe: `print("top", points=[(-181,0.84),(181,0.84),(181,0.81),(-181,0.81)], color="#c03040")`. The skill's `picture.py clothes` writes garments and prints after a picture
- PAINTING ON A PIECE: `layer("top|sleeves|skirt|face|body|hair|iris|..." piece as the file names it, name=, blend="normal|multiply|screen|overlay|add|subtract|darken|lighten|soft|hard|dodge|burn|hue|saturation|color|light|cut" (cut makes holes; clothes only of grown-ups), opacity=, locked=true only over what is painted, hidden=)`, then what goes on it in order: `brush(near=[(x,y,z),...] or points="u,v u,v,pressure ...", size=metres on the cloth, color=, soft=0..1, opacity=, mirror=, flat=true size as a share of the picture)` `erase(...)` `blur(...)` `bucket(near=(x,y,z), at=(u,v) or nothing for all, color=, reach=0..1, opacity=)` `sticker("star|sparkle|heart|broken_heart|flower|daisy|sakura|circle|ring|square|diamond|triangle|cross|moon|sun|cloud|bolt|drop|leaf|snow|note|paw|cat|bunny|skull|bow|crown|cherry|butterfly|fish|smile|bandage|scratch|stripes", near=(x,y,z) or at=(u,v), size=0.06, turn=, color=, second=, opacity=, flip=, mirror=, flat=)` or `sticker(image="logo.png", near=, size=)`. WHERE: near= is a point in metres beside the figure at rest, arms straight out (x to its left, -y in front, z up), and paint is thrown from there straight on the piece. For somebody 1.6 m tall: over the heart (0.06,-0.4,1.2), the back (0,0.4,1.2), the front of a skirt (0,-0.4,0.82), its left side (0.5,0,0.82), the left sleeve from above (0.35,0,1.7). at= and points= are places in the picture of the piece, u to the right and v up, 0..1: on tops the chest is (0.5,0.79), the back (0,0.79), the left sleeve (0.84,0.25); a stripe round a top is "0,0.62 0.25,0.62 0.5,0.62 0.75,0.62 1,0.62", as a stroke goes the shortest way; the left cheek of "face" is (0.69,0.25); on a pleated skirt use near=. `layer("none")` takes all off
- WHOLE COLOURS AND DRAWING: `tone("all|skin|hair|eyes|lashes|brows|mouth|clothes" or a piece, hue=-180..180, sat=, light=-1..1, contrast=, color= everything towards it, mix=0..1)`; `toon(the same names, line= width of the ink 1 usual, ink=, shade=colour, dark=strength, shift=-1..1 where shade begins, soft=0..1, rim=0..3 light along the edge, rim_color=, rim_width=0..1, glow=, glow_color=)`; "none" takes them off
- FACES OF ONE'S OWN: `expression("happy" or any there is, or a new name, eyes=1 open..0, joy=0..1 shut and smiling, squint=, wink=1 its left eye shut, -1 the right, iris=, brow=, slant=, mouth=0..1.3 open, round=, smile=-1.6..1.8, wide=, narrow=, aside=, wave=, teeth=, tongue=, cheek=, puff=, sneer=)` changes it or makes it, also in the file; face="happy:0.5 aa:0.3" mixes
- POSING BY HAND, over any pose=: `joint("head|neck|spine|chest|hips|leftUpperArm|leftLowerArm|leftHand|leftUpperLeg|leftLowerLeg|leftFoot" or any other VRM bone, x=, y=, z=degrees)`; `reach("hand_l|hand_r|elbow_l|elbow_r|foot_l|foot_r|knee_l|knee_r|head|chest|hips", at=(x,y,z) metres, x to its left, -y in front, z up)` takes it there, elbows and knees follow. "none" takes joints off
- `photo(light="studio|soft|sun|sunset|window|night|stage|noir" with a wall of its own, or (degrees to the right, up), background="clear"|colour|"#top #bottom", shadow=0..1.5, soft=0.2..4 edges of shadows, skin=0..3 how far light goes into skin, shine=, rim=, occlusion=0..1.5 dark in narrow places, relief=0..3 threads and seams, light_color=, strength=, fill=light in the shade, bloom=, bloom_from=0..1, bloom_color=, floor=false without the shadow under the feet, lens=degrees 0 flat, look="flat" two plain tones as in a VRM viewer, or "tension")` is for pictures only
- `file(version="1.0|0.0", title=, author="a; b", edition=, contact=, reference=, rights=, license=url, avatar="me|licensed|everyone", trade="personal|profit|company", change="no|yes|share", credit=, share=, violence=, politics=, thumbnail=true, and to make it lighter hair=0.2..1 or polygons= the same, bones=0..184 of hair, hidden=true leaves out covered skin, atlas=1024|2048|4096 or materials=true one picture for all, texture=longest side, track=false without face tracking, maps=false without the normal, height and occlusion maps of the clothes, swing=false without bones in skirts, capes, aprons and wide sleeves)`
MEASURES STAY GOOD-LOOKING: each is kept within what finished characters have, several extreme ones at once are eased, and what lies around a changed place moves with it. Ask for a direction, not for an exact number
- `prop("head|face|chest|back|hips|hand_l|hand_r" or a bone, mesh, at=, turn=, size=)` fixes any Sculta mesh or load("hat.glb"), modelled around its own origin with its own mat() colours, in metres; the hand closes round it. In a hand -Y points forward and X runs along the arm. Keep helpers private (_sword)
pose="relaxed|stand|casual|strong|t|wave|hips|hip (one hand)|peace|walk", or bones turned after it: "t; leftUpperArm 0 0 -70; head 0 10 0" (degrees about X, Y, Z; Z lowers the left arm when negative, the right one when positive) face="calm|smile|happy|laugh|grin|wink|smug|relaxed|angry|sad|surprised|blink|shy|wince|startled|shock|pout|aa|ih|ou|ee|oh" look="ahead|left|right|up|down"|(left,up) -1..1 hands="relaxed|open|fist|point|peace|thumbs_up|ok|rock|grab"|(left,right) at=(x,y,z) rot=degrees. Faces -Y, stands on z=0.
LOOK AT ONE PART: show="body" (grey mannequin for proportions) "bald" (face without hair) "head" "clothes" "all".
FILES: `out=["hero.png","hero.vrm","pose.vrma"]` (.vrma is the pose alone, for any VRM figure). .vrm and .glb hold a full animation skeleton: every finger with three joints, every toe, a forearm that twists with the hand, eyes (apps can make it look at someone), all the faces above with the five vowels for speech, the 52 movements of ARKit face tracking ("perfect sync", BrowDownLeft to TongueOut), toon materials, clothes with normal, occlusion and displacement maps, skirts, capes and wide sleeves that swing and keep out of the legs, and hair that swings, fringe included, and slides off the body, always in T-pose; pose, face and show only affect pictures and other formats. Never `character(...) | move` or `| mat`: that leaves a plain mesh without rig.
PICTURES: view="quad" is a model sheet (front, 3/4, back, two close-ups), size=700; "front|back|left|right|iso" one side; "front@x,y,z,size" close-up around the head/hand points in the reply. Several characters and props: scene=true.
WORK PART BY PART, one render each: 1 body with show="body"; 2 face with show="bald"; 3 hair with show="head", also from behind; 4 clothes and three colours (a main one, a quiet second, one accent repeated in 2-3 small places; hair must stand out from the top); 5 pose, face, props. Fix a part before the next and never retune what already works. A WARN about proportions names the key to change.
EXAMPLES:
aoi = character("girl", [eyes("idol"), iris("aqua", light="double"), brows("ribbon"), hair("twin_tails", color="#eec05a", tips="#f29a86", ahoge=true), wear("sweater"), wear("skirt", color="#7a3b4a", pattern="plaid"), wear("socks", height="tights", color="#ffffff"), wear("hair_bow")], pose="peace", face="happy")
_blade = box(0.036,0.008,0.74, z0=0.11) | mat("steel", color=(0.86,0.90,0.96))
_grip = union([box(0.15,0.026,0.022, at=(0,0,0.10)), cyl(0.012,0.20, z0=-0.10)]) | mat("grip", color=(0.24,0.16,0.18))
ryu = character("boy", [eyes("blade"), iris("crimson", pupil="slit"), brows("slash"), hair("spiky", color="#d9d6e4", tips="#9fb0ee"), wear("hoodie", color="#343a52", trim="#c8423a"), wear("pants", color="#23252f"), wear("scarf", color="#c23546"), wear("boots"), prop("hand_r", rot(union([_blade,_grip]), 90, 0, 0))], pose="stand", face="angry")"##;

/// How to model animals, statues and other soft shapes.
const ORGANIC_TOPIC: &str = r#"Sculta-Pipe // Organic: animals, statues, soft shapes as ONE watertight mesh (for anime or game people use topic anime instead):
Figures face -Y, left is +X, stand on z=0, sizes in scene units (metres unless units() says otherwise). Soft volumes ("clay") stay soft in lists and _names; a public name or sculpt() fuses them once. Never chain smooth_add for a figure: it erodes thin limbs.
READY-MADE, return clay, add your own pieces with +:
- `human(height=1.75, heads=7.5 (child 5.5, cartoon 3.5), build=0.5 (0 thin..1 heavy), muscle=0.4, figure=0.4 (0 broad shoulders..1 wide hips), pose="stand|apose|tpose|walk|run|sit|wave", arm_l=/arm_r=(swing forward, out, bend[, twist 80=forearm up]), leg_l=/leg_r=(swing, out, bend), head=(turn, nod, tilt), lean=0, hair="short|bob|long|ponytail|bun|none", outfit="casual|sport|bodysuit", skin=, hair_color=, eyes=, top=, bottom=, shoes=)`
- `quadruped("dog|cat|horse|bear", height=withers, pose="stand|walk|run|sit", build=0.5, body= leg= neck= head= snout= ear= tail= (length factors, 1 = usual, 0.4..2.5), floppy=true, markings="plain|belly|stripes|patches|socks", color=, color2=, dark=, eyes=)`. Other species: start from the nearest one and change the factors (fox: dog, tail=1.3; donkey: horse, ear=2, leg=0.85).
- `bird("songbird|duck|eagle", height=, wings=0 folded..1 spread, build= neck= head= beak= leg= tail=, color=, color2=belly, hood=head, horn=beak+legs)`; `fish("trout|tropical|shark", length=, build= fins= tail=, bend=degrees, color=, color2=, fin_color=)`
The reply lists `points:` (head, face, hand_l, nose, back...): use them to place additions and close-ups.
PIECES (all take at=, rot=, color=, tag=, k= softness of the joint as a length):
- `blob(rx,ry,rz)` mass; `limb([(x,y,z,r),...], flat=(1.4,0.8,1), k_tip=)` smooth tapered tube with r at every point, root first (k applies at the root, k_tip at the tip); `block(sx,sy,sz, round=)`.
- `carve(piece, k=)` removes; `paint(piece, color=, soft=edge width, grow=raise(+)/sink(-), on="tag")` colours what it covers (clothes, spots, lips). Order matters: carve and paint act on what comes before them.
- `place(clay, at=, rot=, scale=)` moves finished clay; mesh ops (move, cut, mat) come after sculpt.
FUSE: `part = sculpt(_clay + [...], sym="x", detail=1, k=, color=)`. sym="x" copies off-centre pieces to the other side. Cells shrink by themselves on fingers and eyes; detail=0.5 for quick drafts, 2 for finals.
STAGES (render and look after each): 1 big masses and proportions at detail=0.5, view="quad"; 2 limbs and pose; 3 face, hands, feet with close-ups `view="front@x,y,z,size"` around the listed points; 4 colour and accessories at detail=1. Fix proportions before details.
MATERIAL: colours are per vertex and travel in .glb and .ply; .stl, .3mf and .obj keep only the shape. `part | mat("skin", color=(1,1,1), roughness=0.7)` keeps them (another color tints everything); `mat("eyes", color=(1,1,1), roughness=0.1, faces="eyes")` by tag: head hair eyes lips arms hands legs torso top bottom shoes / body legs feet ears nose tail mane wings beak fins.
EXAMPLES:
_p = human(pose="walk", hair="ponytail", top=(0.8,0.3,0.3))
hiker = sculpt(_p + [block(0.28,0.16,0.42, at=(0,0.12,1.28), round=0.05, k=0.01, color=(0.3,0.4,0.2), tag="pack")])
snowman = sculpt([blob(0.5, at=(0,0,0.45)), blob(0.36, at=(0,0,1.15)), blob(0.25, at=(0,0,1.65)), limb([(0,-0.22,1.65,0.04),(0,-0.45,1.63,0.008)], k=0, color=(0.95,0.5,0.1)), blob(0.03, at=(0.09,-0.225,1.73), k=0, color=(0.05,0.05,0.05)), limb([(0.3,0,1.2,0.02),(0.75,0,1.45,0.012)], k=0.01, color=(0.35,0.22,0.12))], sym="x", k=0.04, color=(0.95,0.97,1))"#;

/// Progressive on-demand domain specs (loaded only when requested).
pub fn spec_topic(topic: &str) -> Result<&'static str, String> {
    match topic.trim().to_lowercase().as_str() {
        "deform" => Ok(
            "Sculta-Pipe // Deform, Solidify & Smooth SDF Blending:\n\
             - `solidify(t, offset=-1.0, open_top=false)` — true vertex-normal offset shell (safe on concave/curved shapes)\n\
             - `deform(\"bend\"|\"twist\"|\"taper\", axis=x|y|z, angle=45, factor=0.5, subdivs=0)` — auto-subdivides & deforms\n\
             - `deform(\"curve\", path=[(x,y,z),...], axis=x|y|z)` — parallel-transport curve warp (accepts `bezier()`/`nurbs()`)\n\
             - `deform(\"lattice\", corners=[8 Vec3 points in (x,y,z) bit order: 000,100,010,110,001,101,011,111])` — trilinear 3D FFD cage\n\
             - `deform(\"noise\", amount=0.2, scale=1.0, octaves=4, seed=0)` — deterministic fBM normal displacement (accepts `amp=` alias); pair with `noise(x, y=0, z=0, seed=0)` in expressions and `scatter(part, count, seed=0, faces=)` for terrain/rock scatter\n\
             - `smooth_add(other, r, voxel_size=0)` (`sadd`), `smooth_cut(other, r, voxel_size=0)` (`scut`), `smooth_intersect(other, r, voxel_size=0)` (`sintersect`) — C¹ polynomial SDF smooth-filleted booleans (guaranteed WT=ok NM=0 B=0; preserves materials)"
        ),
        "curves" => Ok(
            "Sculta-Pipe // 2D Sketching, 2D Booleans & Curves:\n\
             - 2D primitives (return CCW loop): `rect2d(w, h, at=(0,0), r=0, segs=8)`, `circle2d(r, at=(0,0), segs=32)`, `ellipse2d(rx, ry, at=(0,0), segs=32)`, `slot2d(length, width, at=(0,0), segs=16)`, `regpoly2d(n, r, at=(0,0), rot=0)`\n\
             - 2D ops (pipeable or functional): `fillet2d(r, segs=6)`, `chamfer2d(d)`, `offset2d(d, join=\"miter\"|\"round\", segs=6)`, `union2d(b)`, `cut2d(b)`, `intersect2d(b)` — e.g. `rect2d(60, 40) | fillet2d(6) | cut2d(slot2d(20, 8)) | extrude2d(0, 5)`\n\
             - `bezier([(x,y,z),...], segs=24)` -> returns 3D path list for `tube()`, `sweep()`, `deform(\"curve\")`\n\
             - `nurbs([(x,y,z),...], degree=3, segs=32, weights=)` -> clamped Cox-de Boor NURBS 3D path\n\
             - `extrude2d(profile_or_region, z0, z1, holes=[[(x,y),...], ...])` -> watertight extrusion with automatic multi-loop hole/island nesting\n\
             - `sweep(profile2d, path3d, scale_end=1.0, scales=, cap=\"flat\"|\"round\"|\"round_tip\", twist=0.0, closed=false, up=)` -> tapered/twisted 3D rail sweep (`scale_end=0` or PCHIP `scales=[...]` forms watertight apex; `up=(0,0,1)` keeps upright)"
        ),
        "uv" | "normals" => Ok(
            "Sculta-Pipe // Smooth Normals, Tangents & LSCM UVs:\n\
             - `smooth(angle=35, weighted=true)` / `flat()` — auto-smooth & area/angle-weighted normals in GLB\n\
             - Bare `smooth(50)` or bare `flat()` (no part) changes the default for every part that never calls `smooth()`/`flat()`\n\
             - `unwrap(angle=45, margin=0.01)` — pure-Rust LSCM conformal UV unwrap + MaxRects atlas pack into [0,1]^2 (auto-emits MikkTSpace glTF `TANGENT`)\n\
             - `tangents(mode=\"mikk\"|\"radial\", origin=, axis=)` — emit glTF `TANGENT` (`VEC4`); `\"radial\"` infers revolution axis for spun-metal anisotropy\n\
             - `vcolor(color=, low=, high=, ramp=[(pos, color), ...], axis=z, sun=, shadow=, ambient=0.35, steps=0, ao=0, faces=, multiply=false)` — bake per-corner vertex colors (model-unit height ramps, gradients, directional/toon ramps, base/underside AO) exported as glTF 2.0 `COLOR_0`\n\
             - `decimate(ratio=0.5, faces=)` — Link-Condition QEM LOD reduction keeping WT=ok NM=0"
        ),
        "remesh" => Ok(
            "Sculta-Pipe // Remesh, Repair, Bisect & Import:\n\
             - `repair(weld_tol=0.0, fill_holes=true, fix_winding=true)` — topology-preserving mesh healing (welds vertices, removes degenerate/duplicate faces, splits boundary T-junctions, prunes non-manifold fins, fixes winding, caps holes while keeping original sharp CAD edges)\n\
             - `remesh(voxel_size=0.0)` — Surface Nets voxel remesh (0 = auto diag/28; heals dirty/multi-shell meshes to watertight)\n\
             - `bisect(normal=(0,0,1), offset=0.0, clear_inner=false)` — plane cut with a planar cap unless an existing opening survives\n\
             - `load(\"path.glb|obj|stl\", union=false)` — import external 3D asset (pass `union=true` to union multi-shell imports into one solid)\n\
             - `features(part)` — compile & cache compact CAD facts (planes, bores/bosses, symmetry, wall thickness)"
        ),
        "scene" => Ok(
            "Sculta-Pipe // Multi-Object Scene Graph, Contracts & Instancing:\n\
             - `assert <expr> [, \"msg\"]` — declarative spatial & kinematic contract (supports `== != < <= > >=`; fails with invariant violation + rollback): `grounded(part, z=0, tol=1e-4)`, `connected([part], tol=1e-4)`, `clearance(a, b)`, `swing_clear(moving, obstacle, origin=, axis=, deg=, steps=24, tol=0)`, `slide_clear(moving, obstacle, dir=, dist=, steps=24, tol=0)`, `section_loops(part, z)`, `section_area(part, z)`, `volume(part)`, `size_x/y/z(part)`.\n\
             - `part = expr | group(\"pavilion/drum\")` or `group(\"pavilion/drum\", [\"a\", \"b\"])` — build nested glTF parents. Both forms accept pivot=\"origin\" (default), \"base\", \"center\" or (x,y,z) in world units. Bounds include all descendants.\n\
             - `inst(proto, at=[(x,y,z),...], rot=[(rx,ry,rz),...], scale=..., group=\"pavilion/grille\", name=\"bar\")` — spawn lightweight instances sharing 1 `Arc<PolyMesh>` prototype (O(1) RAM, 1-line observe summary, shared glTF mesh).\n\
             - `part | decal_anchor(\"label\", size=(w,h[,d]), at=(x,y,z), normal=(0,0,1), up=(0,1,0), mode=\"foil_sticker\")` — attach an OBB decal projection frame (auto-transforms with part & exports in glTF `extras` / `asset.extras.sculta_decals`).\n\
             - For three instances, use `scale=[(sx,sy,sz)]` for a shared scale or `scale=[(s,s,s), ...]` for individual sizes. A flat triple of unequal numbers is ambiguous.\n\
             - Automatic O(V) GLB deduplication also collapses identical/translated/rotated/scaled parts into 1 shared glTF mesh automatically.\n\
             - Engine-ready GLB nodes: bare `pivot(\"base\"|\"center\"|\"origin\")` sets every part's origin (geometry is stored relative to it; world placement unchanged); per part `| pivot(\"base\")` or a hinge point `| pivot((x,y,z))` (set last). A scene that uses part pivots keeps one mesh per part (no deduplication).\n\
             - Pass `scene: true` to MCP `export` (or `--scene` in `sculta eval` / `sculta render` / `sculta draw`) to export ALL named parts & instances together (`.glb`/`.blend` hierarchy, `.obj` `o <name>` groups, multi-`<object>` `.3mf`, multi-solid `.step`, combined `.stl`, and full-scene `.png`/`.svg` previews). Without `--scene`, only the last-modified part exports.\n\
             - `part | intent(\"seated\"|\"reveal\"|\"display\"|\"sheet\")` — declare intentional assembly contacts/reveals/thin backdrops so `lint` logs matching findings as `Info` while keeping `clean: true`.\n\
             - Prefix temporary/helper meshes with `_` (e.g. `_bar = ...`) so they stay local and do not appear in `scene.parts` or `scene: true` exports; remove an existing named part or instance set with `del(\"name\")`."
        ),
        "anime" | "character" | "characters" | "people" | "vrm" | "manga" => Ok(ANIME_TOPIC),
        "organic" | "human" | "animal" | "animals" | "creature" | "sculpt" => Ok(ORGANIC_TOPIC),
        "stdlib" | "lib" | "library" | "hardware" | "macros" | "idioms" => Ok(
            "Sculta-Pipe // Lazy Industrial-Design Standard Library (copy-paste `def` macros; all strict-watertight):\n\
             # 1. Counterbored fastener cutter (extends +/-eps to avoid coplanar caps):\n\
             def cbore_hole(r_thru, r_head, depth_head, h_total, eps=0.5) = cyl(r_thru, h_total + 2*eps, z0=-eps) | add(cyl(r_head, depth_head + 2*eps, z0=h_total - depth_head))\n\
             # 2. Heat-set threaded insert boss (e.g. M3: r_od=4.0, r_insert=2.0, h=8, depth_insert=5.5):\n\
             def heatset_boss(r_od, r_insert, h, depth_insert) = cyl(r_od, h, z0=0) | cut(cyl(r_insert, depth_insert + 1, z0=h - depth_insert))\n\
             # 3. Cantilever snap-fit latch (beam along +X, width w along Y, thickness+barb along +Z):\n\
             def snap_hook(len, w, t, barb, lip=1.5) = extrude2d([(0, 0), (len + lip, 0), (len + lip, t), (len, t + barb), (len, t), (0, t)], -w/2, w/2) | rot(90, 0, 0)\n\
             # 4. Right-triangular structural gusset rib (X=0..len, Z=0..h, thickness t on Y):\n\
             def gusset(len, h, t) = extrude2d([(0, 0), (len, 0), (0, h)], -t/2, t/2) | rot(90, 0, 0)\n\
             # 5. Print-in-place hinge knuckle + leaf (hinge axis along X, radial clearance `gap`):\n\
             def pip_hinge_leaf(r_pin, gap, wall, w_knuckle, l_leaf, t_leaf) = circle2d(r_pin + gap + wall) | union2d(rect2d(l_leaf, t_leaf, at=(r_pin + gap + wall*0.5 + l_leaf/2, 0))) | cut2d(circle2d(r_pin + gap)) | extrude2d(-w_knuckle/2, w_knuckle/2) | rot(0, 90, 0)\n\
             # 6. Living-hinge staggered kerf relief cut array (pass directly to `panel | cut(...)`):\n\
             def living_hinge_cuts(n_cols, pitch, slot_l, slot_w, h) = [box(slot_w, slot_l, h + 2, at=((i - (n_cols - 1)/2) * pitch, ((i % 2) - 0.5) * slot_l * 0.5, h/2)) for i in range(n_cols)]\n\
             # 7. Anti-rotation D-shaft (or D-bore cutter; flat of `flat_depth` cut off +X):\n\
             def d_shaft(r, flat_depth, h) = circle2d(r) | cut2d(rect2d(2*r, 2*r, at=(2*r - flat_depth, 0))) | extrude2d(0, h)\n\
             # 8. O-ring face/radial gland groove cutter (`z0=h - depth` with `depth + eps` for face gland):\n\
             def oring_groove(r_id, width, depth, z0=0) = pipe(r_id + width, r_id, depth, z0=z0)"
        ),
        "limits" => Ok(
            "Sculta-Pipe // Script, Geometry & Import Limits:\n\
             - Statements per eval: 4,096 default (1,024 in sculta-server); split across eval calls or use comprehensions/at=[]/inst()\n\
             - Faces per part / prototype: 200,000 max (`subsurf` levels capped at 4; `icosphere` subdiv 0..5 = 20..20,480 faces)\n\
             - Lists, `range()`, `at=[...]`, and boolean batches: 512 items max per call (multi-tool boolean: `tools * placements <= 512`); 8,192 total comprehension steps/eval\n\
             - Patterns: `array()` / `radial()` max 256 copies (64 overlapping CSG unions); use `inst(proto, at=[...])` for larger counts\n\
             - Macros & nesting: 16 call depth, 2,048 macro calls/eval, 128 parser levels (~63 nested parens/brackets), 16 MiB string joins/eval\n\
             - Segment ranges: `bevel` segs 1..8; `revolve`/`pipe` segs 3..128; `loft` segs 8..128; `torus` segs 3..96, rings 3..48; `sphere` rings 3..48\n\
             - Imports (`load`/`load_scene`): 32 MB file size, 200,000 faces, 4,096 instances, 16,384 node visits; MCP frame limit 16 MiB"
        ),
        other => Err(format!("unknown spec topic '{other}' (valid: deform, curves, uv, remesh, scene, anime, organic, stdlib, limits)")),
    }
}

/// Concise reference and EBNF for Sculta-DSL (compact positional notation).
pub const SPEC_COMPACT: &str = r#"Sculta-DSL (Z-up, default meters, watertight 3D line DSL; last modified part exports):
# starts a comment.
EBNF:
  stmt := 'new' ID prim | ('add'|'sub'|'int') ID (ID|prim) ['@' x y z (',' x y z)*] | mod | tx
  prim := 'box' sx sy sz [opts] | 'cyl' r h [segs] [ax] [opts] | 'cone' r0 r1 h [segs] [ax] [opts]
        | 'sph' r [opts] | 'ico' r [subdiv] [opts] | 'tor' R r [opts] | 'rev' segs r0,z0 r1,z1 ...
        | 'arc' cx cy cz rx rz a0 a1 r [segs] | 'tube' r x0,y0,z0 ... | 'ext2' z0 z1 x0,y0 ...
  opts := ('@' x y z | 'z0' z | 'ax' x|y|z | 'rot' rx ry rz)*
  mod  := 'bev' ID vertical|top_rim|bottom_rim|outer_rim|sharp|all w [segs]
        | 'shl' ID t [open|closed] | 'ext' ID top|bottom|sides d | 'ins' ID top|bottom a [d]
        | 'subdiv' ID n | 'mov'|'rot'|'scl' ID a b c | 'z0' ID z | 'mir' ID x|y|z
  tx   := 'ckpt' ID | 'rb' ID | 'undo' | 'units' m|cm|mm|um|in|ft
Notes: centered unless `@ x y z` or `z0 z`. `cyl` 6 segs vertices at k*60deg. Open `rev` profiles close to r=0. Repeat the first r,z pair for a ring. `arc` is XZ ellipse (deg)."#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unknown_kwargs_and_clamp_warnings() {
        let mut s = Scene::new();
        s.strict_manifold = true;
        // Unknown kwarg rejected
        let err = eval_script(&mut s, Dialect::Pipe, "p = box(1, 1, 1, foo=3)").unwrap_err();
        assert!(err.contains("unknown keyword argument 'foo'"), "err={err}");

        // Typo triggers "did you mean" suggestion
        let err2 = eval_script(&mut s, Dialect::Pipe, "p = box(1, 1, 1, widht=2)").unwrap_err();
        assert!(err2.contains("did you mean 'width'"), "err2={err2}");

        let err3 = eval_script(
            &mut s,
            Dialect::Pipe,
            "p = box(1, 1, 1) | bevel(vertical, 0.1, wdth=0.2)",
        )
        .unwrap_err();
        assert!(err3.contains("did you mean 'width'"), "err3={err3}");

        // Equal counts connect directly, so there is no resampling clamp.
        let obs = eval_script(
            &mut s,
            Dialect::Pipe,
            "p = loft([(0, [(-1,-1),(1,-1),(1,1),(-1,1)]), (2, [(-0.5,-0.5),(0.5,-0.5),(0.5,0.5),(-0.5,0.5)])], segs=200)",
        )
        .unwrap();
        assert!(obs.ok);
        assert!(obs.warnings.is_empty(), "{:?}", obs.warnings);

        // Mixed counts require resampling and must warn about the clamp.
        let obs = eval_script(
            &mut s,
            Dialect::Pipe,
            "p = loft([(0, [(-1,-1),(1,-1),(1,1),(-1,1)]), (2, [(-0.5,-0.5),(0.5,-0.5),(0,0.5)])], segs=200)",
        )
        .unwrap();
        assert!(obs.ok);
        assert!(
            obs.warnings
                .iter()
                .any(|w| w.contains("loft: segs=200 clamped to 128")),
            "expected clamp warning, got {:?}",
            obs.warnings
        );
        assert!(obs.text.contains("WARN:"));
    }

    #[test]
    fn test_units_statement_sets_scene_unit_and_exports() {
        for (dialect, script) in [
            (Dialect::Pipe, "units(\"mm\")\ncase = box(100, 50, 20)"),
            (Dialect::Pipe, "case = box(100, 50, 20)\nunits(unit=\"MM\")"),
            (Dialect::Compact, "units mm\nnew case box 100 50 20"),
        ] {
            let mut s = Scene::new();
            s.strict_manifold = true;
            let obs = eval_script(&mut s, dialect, script).unwrap();
            assert_eq!(s.unit, sculta_core::Unit::Millimeter, "script: {script}");
            assert!(obs.text.contains("unit=mm"), "obs={}", obs.text);
            let mesh = s.merged_mesh(None).unwrap();
            let step = String::from_utf8(s.export_mesh_bytes(&mesh, "step").unwrap()).unwrap();
            assert!(step.contains("SI_UNIT(.MILLI.,.METRE.)"));
            let zip = s.export_mesh_bytes(&mesh, "3mf").unwrap();
            assert!(String::from_utf8_lossy(&zip).contains("<model unit=\"millimeter\""));
        }
    }

    #[test]
    fn test_units_default_and_errors_roll_back() {
        let mut s = Scene::new();
        let obs = eval_script(&mut s, Dialect::Pipe, "p = box(1, 1, 1)").unwrap();
        assert_eq!(s.unit, sculta_core::Unit::Meter);
        assert!(
            !obs.text.contains("unit="),
            "default metre scenes omit the unit= suffix"
        );

        let err = eval_script(&mut s, Dialect::Pipe, "units(\"parsec\")").unwrap_err();
        assert!(err.contains("unknown unit 'parsec'"), "err={err}");
        assert!(eval_script(&mut s, Dialect::Pipe, "units()").is_err());
        assert!(eval_script(&mut s, Dialect::Compact, "units").is_err());

        // A later failure in the same script undoes the unit change too.
        assert!(eval_script(
            &mut s,
            Dialect::Pipe,
            "units(\"in\")\nq = box(1, 1, nope=2)"
        )
        .is_err());
        assert_eq!(s.unit, sculta_core::Unit::Meter);
    }

    #[test]
    fn test_multi_segment_general_and_seam_bevel() {
        let mut s = Scene::new();
        s.strict_manifold = true;
        let obs1 = eval_script(
            &mut s,
            Dialect::Pipe,
            "a = box(2, 2, 2) | bevel(all, 0.3, segs=1)",
        )
        .unwrap();
        assert!(obs1.ok);
        let f1 = s.get_part("a").unwrap().faces.len();

        let obs4 = eval_script(
            &mut s,
            Dialect::Pipe,
            "b = box(2, 2, 2) | bevel(all, 0.3, segs=4)\n\
             d = box(3, 3, 2) | bevel(between(top, sides), 0.2, segs=3)",
        )
        .unwrap();
        assert!(obs4.ok, "{}", obs4.text);
        assert!(
            obs4.warnings.is_empty(),
            "unexpected warnings: {:?}",
            obs4.warnings
        );
        assert!(s.get_part("b").unwrap().faces.len() > f1 * 4);

        let obs_seam = eval_script(
            &mut s,
            Dialect::Pipe,
            "c = box(4, 4, 1) | cut(cyl(0.8, 3)) | bevel(seam, 0.12, segs=3)",
        )
        .unwrap();
        assert!(obs_seam.ok, "{}", obs_seam.text);
        assert!(
            !obs_seam
                .warnings
                .iter()
                .any(|w| w.contains("fell back to 1-segment")),
            "seam bevel should emit multi-segment fillet, got {:?}",
            obs_seam.warnings
        );

        // segs > 8 still emits clamp warning cleanly
        let obs_clamp = eval_script(
            &mut s,
            Dialect::Pipe,
            "e = box(2, 2, 2) | bevel(all, 0.3, segs=12)",
        )
        .unwrap();
        assert!(
            obs_clamp
                .warnings
                .iter()
                .any(|w| w.contains("clamped to 8")),
            "expected segs clamp warning, got {:?}",
            obs_clamp.warnings
        );
    }

    #[test]
    fn test_deform_curve_positional_axis() {
        let mut s = Scene::new();
        s.strict_manifold = true;
        let obs = eval_script(
            &mut s,
            Dialect::Pipe,
            "p = box(2, 0.4, 0.4) | deform(\"curve\", [(0,0,0), (1,0.3,0), (2,0,0)], \"x\")",
        )
        .unwrap();
        assert!(obs.ok, "{}", obs.text);
        let p = s.get_part("p").unwrap();
        let bb = p.aabb();
        assert!(
            bb.max.y > 0.35,
            "expected X-axis curve warp to displace in Y, got bbox={bb:?}"
        );
    }

    #[test]
    fn test_features_query_in_pipe() {
        let mut s = Scene::new();
        s.strict_manifold = true;
        let obs = eval_script(
            &mut s,
            Dialect::Pipe,
            "units(\"mm\")\n\
             plate = box(40, 20, 4) | cut(cyl(5, 10))\n\
             n = features(plate)\n",
        )
        .unwrap();
        assert!(obs.ok, "{}", obs.text);
        assert!(obs.text.contains("features(plate):"), "{}", obs.text);
        assert!(obs.text.contains("planes(6):"), "{}", obs.text);
        assert!(obs.text.contains("cylinders(1):"), "{}", obs.text);
        assert!(obs.text.contains("bore axis=+z r=5.000"), "{}", obs.text);
        assert!(obs.text.contains("unit=mm"), "{}", obs.text);
        assert_eq!(s.get_scalar("n"), Some(7.0));
    }

    #[test]
    fn test_topic_usage_hints_on_error_and_spec_discovery() {
        for op in [
            "solidify", "deform", "bezier", "nurbs", "sweep", "unwrap", "decimate", "remesh",
            "bisect", "load",
        ] {
            assert!(
                SPEC_PIPE.contains(op),
                "SPEC_PIPE should advertise topic op '{op}'"
            );
        }
        let mut s = Scene::new();
        s.strict_manifold = true;

        let e_solidify =
            eval_script(&mut s, Dialect::Pipe, "a = box(1,1,1) | solidify()").unwrap_err();
        assert!(
            e_solidify.contains("(usage: solidify(t, offset=-1.0, open_top=false))"),
            "{e_solidify}"
        );

        let e_deform = eval_script(&mut s, Dialect::Pipe, "a = box(1,1,1) | deform()").unwrap_err();
        assert!(e_deform.contains("(usage: deform("), "{e_deform}");

        let e_sweep = eval_script(&mut s, Dialect::Pipe, "a = sweep()").unwrap_err();
        assert!(
            e_sweep.contains("(usage: sweep(profile2d, path3d"),
            "{e_sweep}"
        );

        let e_bisect =
            eval_script(&mut s, Dialect::Pipe, "a = box(1,1,1) | bisect(normal=123)").unwrap_err();
        assert!(
            e_bisect.contains("(usage: bisect(normal=(0,0,1), offset=0.0, clear_inner=false))"),
            "{e_bisect}"
        );

        let e_load = eval_script(&mut s, Dialect::Pipe, "a = load()").unwrap_err();
        assert!(
            e_load.contains("(usage: load(\"path.glb|obj|stl\", yup=))"),
            "{e_load}"
        );
    }

    #[test]
    fn test_documented_limits_and_actionable_limit_errors() {
        assert!(SPEC_PIPE.contains("Limits:"), "{SPEC_PIPE}");
        let lim = spec_topic("limits").expect("limits topic");
        assert!(lim.contains("4,096") && lim.contains("200,000") && lim.contains("512"), "{lim}");

        let mut s = Scene::new();
        s.max_statements = 2;
        let e_stmt = eval_script(&mut s, Dialect::Pipe, "a=1\nb=2\nc=3").unwrap_err();
        assert!(
            e_stmt.contains("maximum statement limit (2)") && e_stmt.contains("split across multiple eval calls"),
            "{e_stmt}"
        );

        let mut s2 = Scene::new();
        let e_arr = eval_script(&mut s2, Dialect::Pipe, "p = box(1,1,1) | array(257, step=(2,0,0))").unwrap_err();
        assert!(
            e_arr.contains("exceeds limit (256)") && e_arr.contains("inst(proto, at=[...])"),
            "{e_arr}"
        );

        let e_rad = eval_script(&mut s2, Dialect::Pipe, "p = box(1,1,1) | radial(257, r=5)").unwrap_err();
        assert!(
            e_rad.contains("exceeds limit (256)") && e_rad.contains("inst(proto, at=[...], rot=[...])"),
            "{e_rad}"
        );

        s2.max_faces_per_part = 500;
        let e_sub = eval_script(&mut s2, Dialect::Pipe, "p = sphere(1, segs=16, rings=12) | subsurf(2)")
            .unwrap_err();
        assert!(
            e_sub.contains("max_faces_per_part") && e_sub.contains("Lower levels"),
            "{e_sub}"
        );
    }
}
