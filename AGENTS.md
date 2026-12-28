# Using Sculta with AI Agents

Sculta is a ~1.7 MB native (~0.8 MB WASM) pure-Rust headless 3D polyhedral modeling engine built so any LLM or coding agent can create, inspect, and export watertight 3D models in milliseconds with minimal token overhead.

---

## 1. Connect via MCP (`sculta-mcp`) — Recommended

`sculta-mcp` is a stateful stdio JSON-RPC 2.0 server with **4 tools** totaling **~1,000 `o200k` tokens** (including the compact `Sculta-Pipe` syntax spec and advertised topic ops), with full Native ↔ WASM parity, automatic zero-token-when-clean lint on `eval`, and optional `--log <path>` / `SCULTA_MCP_LOG` JSONL session journaling.

Build the binary once:
```bash
cargo build --release
```

Add to your MCP client config (Claude Code, Cursor, Codex, Antigravity, etc.) — either zero-install via npm (`sculta-3d`) or pointing directly at the compiled native binary:
```json
{
  "mcpServers": {
    "sculta": {
      "command": "npx",
      "args": ["-y", "-p", "sculta-3d", "sculta-mcp", "--root", "/path/to/project"]
    }
  }
}
```

> Also see [`docs/agent-setup.md`](docs/agent-setup.md) for an agent-driven interactive setup runbook and [`skills/sculta/SKILL.md`](skills/sculta/SKILL.md) for a compact, drop-in Agent Skill file ready for LLM skill loaders.

### Exposed Tools
| Tool | Purpose |
|---|---|
| `eval` | Execute transactional `Sculta-Pipe` code (`strict: true` auto-rolls back any non-manifold result); scalar variables persist across `eval` calls; delta-first `observe()` collapses unchanged healthy parts on >2-part incremental edits and emits `sync:` only when prior renders/exports go stale. Pass `out: ["preview.png", "part.glb", ...]` (with optional `scene`, `size`, `view`) to build, render, and export in **1 turn**. |
| `inspect` | Inspect scene invariants without mutating state, drill into one part with compiled CAD facts (`part: "name"` — invariants, sync status, planes, cylindrical bores/bosses, symmetry, `min`/`p01`/`med` wall thickness), run deterministic Layer A craftsmanship lint + pairwise assembly contact graph (`lint: true`), or load a progressive spec (`topic`: `deform`, `curves`, `uv`, `remesh`, `scene`, `organic`). |
| `tx` | O(1) copy-on-write state control: `checkpoint`, `rollback`, `undo`, `reset` (rolls back both geometry and scalar variables). |
| `export` | Export to `.glb` (glTF 2.0 Y-up, PBR + UVs via `unwrap()`), analytic B-Rep `.step` (AP214), `.3mf`, `.stl`, `.obj`, `.svg` blueprint, `.blend` (via Blender bridge), or render a zero-GPU studio `.png` preview (`~20–75 KB` in ~2.8 ms). Supports `paths: [...]` batching, `scene: true` multi-part export/render, and `view: "quad\|front\|back\|right\|left\|top\|iso"`, or a close-up such as `view: "front@x,y,z,size"`. |

---

## 2. Use via Shell / Unix CLI (`sculta`)

If your agent already has a shell tool, you don't even need MCP—pipe scripts directly into `sculta`:

```bash
# 1. Read the compact zero-shot language spec (~485 o200k tokens) and optional topics
sculta spec
sculta spec --topic deform   # also: curves, uv, remesh, scene, anime, organic, stdlib

# 2. Build, verify watertightness + zero-overhead critique, export CAD/mesh, and render a 4-view preview in ~15 ms
#    (Add --scene for multi-part scripts so ALL named parts export/render together!)
sculta eval --strict --critique --scene --out part.glb --render preview.png --draw blueprint.svg <<'EOF'
flange = box(4, 2, 0.4)
  | mat("steel", color=(0.55, 0.68, 0.85), metallic=0.9, roughness=0.25)
  | cut(cyl(0.5, 1))
  | cut(cyl(0.25, 1), at=[(-1.4,-0.5,0), (-1.4,0.5,0), (1.4,-0.5,0), (1.4,0.5,0)])
section(flange, 0.0)
EOF

# 3. Standalone deterministic geometric lint + pairwise assembly contact graph
sculta lint --json script.sculta
```

Example compact diagnostic returned to the agent (~85 tokens):
```text
OK [6.92ms] parts=1
- flange: V=265 F=546 WT=ok NM=0 B=0 g=5 vol=2.576 bbox=[-2.00,-1.00,-0.20]..[2.00,1.00,0.20] size=[4.00,2.00,0.40]
  tags: back(2) bottom(196) front(2) left(2) right(2) side(146) top(196)
diff: +flange (vol=2.576)
query: section(part, z=0.000): loops=6 area=6.4393 perim=21.4096 xy=[-2.000,-1.000]..[2.000,1.000] size=[4.000,2.000]
```

### Export two named parts in one GLB

The pin sits on the base. Use `--scene` to export both parts together.

```bash
sculta eval --strict --scene --out assembly.glb <<'EOF'
units("mm")
base = box(40, 30, 5, z0=0)
pin = cyl(2, 10, z0=5)
EOF
```

For the same export over MCP, pass these arguments to `eval` in a fresh session.

```json
{
  "code": "units(\"mm\")\nbase = box(40, 30, 5, z0=0)\npin = cyl(2, 10, z0=5)",
  "strict": true,
  "scene": true,
  "out": ["assembly.glb"]
}
```

Open `assembly.glb` in a glTF viewer. The scene tree should contain two independently selectable mesh nodes, `base` and `pin`. Exporting one merged mesh is a separate workflow ([#68](https://github.com/wrong-nebula/sculta/issues/68)).

---

## 3. Token-Efficient Agent Loop

1. **Batch Into 1 Turn With Fused `eval(out=[...])`**: Write the complete part or assembly parametrically and pass `out: ["preview.png", "assembly.glb", "blueprint.svg"]` (with `scene: true`, `view: "iso"|"quad"`) directly to `eval` to build, render, and export in a single tool call (`6.0 -> 1.0` median turns). Use persistent scalars, `def name(p1, p2=default) = expr` macros, `[expr for i in range(n)]` list comprehensions, `gear(...)`, `tan`/`atan`/`atan2`, and `%`/`floor`/`min`/`max`/`clamp`/`pow`/`rand(i, seed)` for grids and repeatable scatters. Prefix temporary helpers with `_` (`_tmp = ...`); use `del("name")` to remove stale parts.
2. **Verify Invariants, Contacts & Critique**: Check `WT=ok NM=0 B=0`, `size=[x,y,z]`, `vol`, and Euler genus `g` in the delta-first diff (on >2-part edits, unchanged healthy parts collapse to one line). Use `inspect({ part: "name" })` to drill into one part (-82% tokens) or `inspect({ lint: true })` / CLI `--critique` to detect floating shells, paper-thin walls, grazing gaps, and volumetric part interpenetration (0 extra tokens on clean builds).
3. **Skip Routine Checkpoints & Watch `sync:` Staleness**: `eval(strict=true)` auto-rolls back on any error or non-manifold result. Only call `tx(action="checkpoint", tag="v1")` before genuinely exploratory edits. If `sync: rev=rN render=rM(stale) export=rM(stale)` appears after an edit, re-export before finishing.
4. **Preview Multi-Part Assemblies Cleanly**: Render a `quad` (`Front / Right / Top / Iso`) or single (`iso`/`front`/`top`) studio preview via `eval(out=["preview.png"], scene=true, view="iso")` or `export(paths=["preview.png", "scene.glb"], scene=true)` in ~2.8 ms with zero GPU. `scene: true` renders all named scene parts together with their materials — do not boolean-merge a dummy assembly just to preview.

---

### Anime characters

**Fixed rules of the owner, for every character:**

1. **Never make a body from scratch.** Take the base body nearest to the character in sex, age and build (`"girl"`, `"boy"`, `"woman"`, `"man"`) and adapt it with `body(...)`: height, heads, shoulders, build. Do not model, trace or rebuild body geometry. In the owner's words: "you take one of the base bodies and adapt it to the character I ask for" (translated from Spanish).
2. **Use the approved bodies.** They are the ones read from `crates/sculta-anime/data/bodies.bin`. If that file is missing, the branch still has the old bodies: bring the approved ones in from the branch that has the file before making a character. What the owner approved, and what he said, is in `handoff/HANDOFF.md`: read it first.
3. **Hair is the opposite.** When no style is exactly the hair of the reference, make it from scratch after the picture (`skills/sculta-anime/scripts/picture.py hair`, see the skill) instead of settling for a similar style. The same goes for the clothes (`picture.py clothes`).
4. **No pictures of a body without clothes in the chat**, the mesh and the grey mannequin included, unless the owner asks for one. Check bodies with numbers and dressed characters.

`character(base, [parts])` builds a rigged, toon-shaded person and exports `.vrm`. Read `inspect({ topic: "anime" })` and work part by part: body (`show="body"`), face (`show="bald"`), hair (`show="head"`), then clothes, pose and props, with a picture at `size=700` after each. [`skills/sculta-anime/SKILL.md`](skills/sculta-anime/SKILL.md) has the method.

```sculta
_aoi = [eyes("cat", color="#2fa3a8"), hair("twin_tails", color="#eec05a", tips="#f29a86"), wear("sweater"), wear("skirt", color="#7a3b4a", pattern="plaid")]
aoi = character("girl", _aoi, pose="peace", face="happy")
```

### Animals and other soft shapes

`human()`, `quadruped()`, `bird()` and `fish()` give a posed, coloured body with adjustable proportions; `sculpt()` fuses it with your own pieces into one watertight mesh. Read `inspect({ topic: "organic" })` first and work in stages (proportions, pose, face and hands, colour), looking at a render after each. [`skills/sculta-organic/SKILL.md`](skills/sculta-organic/SKILL.md) has the whole method.

```sculta
_p = human(pose="walk", hair="ponytail", top=(0.8,0.3,0.3))
hiker = sculpt(_p + [block(0.28,0.16,0.42, at=(0,0.12,1.28), round=0.05, k=0.01, color=(0.3,0.4,0.2))])
```

---

## 4. Zero-Syntax-Error Constrained Decoding (GBNF)

For local or self-hosted inference engines (`llama.cpp`, `vLLM`, `XGrammar`), export the formal GBNF grammar directly from the CLI or repo:

```bash
sculta spec --gbnf > sculta_pipe.gbnf
# or use grammar/sculta_pipe.gbnf directly
```

---

## 5. Common Pitfalls & Best Practices

- **Cutting through-holes cleanly:** Make cutting cylinders slightly taller than the target plate (e.g., `cyl(0.5, 1.0)` for a `0.4` thick plate) to avoid grazing coplanar caps.
- **Multi-hole patterns:** Pass `at=[(x1,y1,z1), ...]` or a list comprehension `at=[(r*cos(2*pi*i/n), r*sin(2*pi*i/n), 0) for i in range(n)]` in a single `| cut(...)` or `| add(...)` call—Sculta automatically batches pairwise-disjoint booleans in one pass.
- **Meshing spur gears.** The first tooth of `gear(z, module=m, h=h, bore=...)` points along `+X`. Place the other gear at center distance `m * (z1 + z2) / 2`. Rotate it around Z by `180 / z2` degrees for even `z2` or zero for odd `z2`. The 32-sided bore rotates too. For a flush fit, turn `cyl(bore, h)` with the gear. Otherwise allow clearance.
- **Sharp revolved/mechanical subsurf:** Use `subsurf(1, crease=true)` if you want smooth curvature without shrinking sharp rims.
- **Multi-part scenes & translucency:** Always pass `--scene` (CLI) or `scene: true` (MCP) when exporting/rendering scripts with multiple named parts — never boolean-merge separate objects just to export them together (`--scene` supports `.glb`, `.blend`, `.obj`, `.3mf`, `.stl`, `.step`, `.png`, `.svg`). For steam, glass, water, or lamps, use `mat(..., color=(r,g,b[,a]), alpha=, transmission=, ior=, emissive=(r,g,b), emissive_strength=, double_sided=)` (colors are display sRGB and automatically converted to linear RGB in `.glb`).
- **Exporting for downstream tools:** Use `.glb` for web/Blender/Three.js (glTF 2.0 Y-up, sRGB→linear PBR materials + `alphaMode: "BLEND"` + `KHR_materials_transmission`/`emissive_strength` + LSCM UVs via `unwrap()`; pass `--scene` / `scene: true` for multi-part scenes), analytic B-Rep `.step` (watertight ISO 10303-21 AP214 solid lifting planes, cylinders, cones, spheres, and tori with exact intersection curves; supports multi-solid `--scene`), `.3mf`/`.stl` for 3D printing (model in mm? start the script with `units("mm")` so `.3mf`/`.step` declare millimetres; `.3mf` supports multi-object `--scene`; `.stl`/`.obj` have no unit field and keep model units; `.obj` supports multi-object `o <name>` `--scene`), `.svg` for dimensioned blueprints (supports `--scene` / `scene: true`), and `.blend` via Blender bridge.
