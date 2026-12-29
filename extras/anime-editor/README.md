# Character editor

One HTML file that makes anime characters by hand, with Sculta's engine inside it as WebAssembly. It has the tools people know from VRoid Studio, over bodies, hair, clothes and drawings of its own. The page is in Spanish, works with mouse, pen and fingers, and needs no server or network once built.

```bash
rustup target add wasm32-unknown-unknown
mkdir -p /tmp/editor-deps && npm --prefix /tmp/editor-deps i three@0.170 @pixiv/three-vrm@3 esbuild
EDITOR_DEPS=/tmp/editor-deps node extras/anime-editor/build.mjs editor.html
```

## The nine areas

| Area | What one does there |
| --- | --- |
| Cara | head, eyes, iris, lashes, brows, marks, and an editor for every expression and for new ones |
| Pelo | styles and their measures; locks drawn on the head, reshaped, moved by their points; groups that grow from a few measures; a whole style taken apart into locks; dye; how each zone swings |
| Cuerpo | build and measures, varnished nails, tan lines for grown-ups, and every bone |
| Ropa | garments, twenty fabrics from scans, twenty-five patterns, what goes over them, a page for the beach with ready outfits and thirty bikinis put together, ruffles, buttons, ribbons, and how everything fits: a map of the tension in the cloth, live |
| Accesorios | hats, ears, wings and the rest, put anywhere and on any bone, and `.glb` objects of one's own |
| Look | ink line, shade, light along the edge and glow, and the colours of a whole piece at once |
| Texturas | layers with sixteen ways to blend, brush, eraser, bucket, blur, stickers and pictures, on the figure or on the flat piece |
| Fotos | hands and feet that are pulled into place, faces mixed, light, shadows, how deep light goes into skin, background, wind, glow, pictures, video, movements as `.vrma`, and a final picture by the engine: cloth that falls on the figure in its pose, and the light of a studio |
| Archivo | `.vrm` 1.0 and 0.0 or `.glb`, lighter files, terms of use, projects, a closet, and the recipe |

Everything can be undone, is kept in the browser and ends up in the recipe, a `character(...)` call that gives the same figure on the command line or to an AI. Measures end where a character stops looking good, and those that do nothing for what is worn are not offered. Teenagers are never undressed, swimsuits and whatever else is worn on the skin are offered to grown-ups only, and cutting holes into cloth is for grown-ups only.

It does not open or write `.vroid` or XWear files, whose formats are closed, and it does not follow a camera; the `.vrm` holds the 52 movements that programs need for that.

## How it works

The page never computes a figure. It asks the engine's desk (`crates/sculta-anime/src/studio.rs`) in JSON, and gets JSON and bytes: a new file, only the pictures that changed, the locks, or the piece of a picture that a brush went over. The same code paints while the hand moves and when the recipe is made, so both are the same to the last pixel.

| File | Holds |
| --- | --- |
| `app.js` | the document, undo, areas and pages, pointers and keys |
| `catalog.js`, `recipe.js` | what can be chosen and what it is called; what was chosen, as parts for the engine and as text |
| `engine.js`, `worker.js` | the engine in a worker of its own |
| `stage.js`, `live.js` | the figure, its pictures, camera and light; what moves by itself |
| `light.js` | shadows the figure throws on itself, maps of threads and seams, skin that light goes into; also used by the page of the skill |
| `darkroom.js` | a second engine for what takes seconds: folds of the clothes for their maps, and final pictures |
| `hair.js`, `paint.js`, `photo.js`, `extra.js`, `files.js` | the tools of each area |
| `ui.js`, `page.html`, `store.js` | controls, look of the page, what the browser keeps |
| `bones.js`, `moves.js`, `dance.js`, `shy.js` | the skeleton and the moves |
| `solid.js` | hands, limbs and trunk that keep out of each other; on the page only |
| `cloth.js` | clothes in motion: tells the engine where the bones are and lays its answer on the skeleton (`sim/live.rs` does the work); a `.vrm` has bones for skirts, capes and wide sleeves instead |
| `groom.js`, `fine.js` | hair as fine strands, on the page only |
| `cast.json` | the examples |

Starting values, ends and lists of words come from the engine itself (`cargo run -p sculta-anime --example measures`). The typeface is M PLUS 1, under the SIL Open Font License (`mplus1.OFL.txt`).
