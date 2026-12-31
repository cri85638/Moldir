<p align="center">
  <img src="assets/moldir/cover.webp" alt="Moldir. Ten 3D anime characters standing in order of height in front of lines at 50, 100, 150 and 200 centimetres" width="100%" />
</p>

# Moldir

Moldir makes 3D anime characters out of parts. You choose the body, eyes, hair, clothes, pose and expression, and get a finished figure with a skeleton, facial expressions and anime shading, as a `.vrm` or `.glb` file.

There are three ways to use it: a web editor, a short text recipe, or an AI that writes the recipe for you.

> [!NOTE]
> Moldir is a work in progress. The pictures on this page are placeholders: apart from the reference drawing, they are real renders from today's engine and will be replaced as it improves.

## What you can do

| You want to | Use |
| --- | --- |
| Make a character by hand | [The web editor](#the-editor), with a mouse, your fingers or a pen |
| Describe one in words | [A recipe](#from-recipe-to-character): a list of parts with their sizes and colours |
| Start from a photo or a drawing | The tools that measure the face, hair and clothes in a picture: [guide](skills/sculta-anime/references/from-picture.md) |
| Be surprised | [Random characters](#random-characters), with 16 themes to choose from |
| Ask an AI | The [character skill](skills/sculta-anime/SKILL.md), or the MCP server described in [`AGENTS.md`](AGENTS.md) |

## From recipe to character

Each word with brackets is a part, and its sizes and colours go inside. Anything you leave out keeps the proportions of the base (`"girl"`, `"boy"`, `"woman"` or `"man"`).

```python
_aoi = [
  body("petite"), head(width=1.03, chin=0.88, point=0.3, cheeks=1.05, blush=0.5), nose(size=0.8), mouth(width=1.25, y=0.3),
  eyes("idol"), iris("aqua", light="double"),
  hair("twin_tails", color="#eec05a", tips="#f29a86", ahoge=true), brows("ribbon", tilt=4, y=0.8),
  wear("sweater"), wear("skirt", color="#7a3b4a", pattern="plaid"),
  wear("socks", height="tights", color="#ffffff"), wear("hair_bow"),
]
aoi = character("girl", _aoi, pose="peace", face="happy")
```

<p align="center">
  <img src="assets/moldir/sheet.webp" alt="Aoi, the character from the recipe, seen from the front, at three quarters, from the side and from the back" width="100%" />
</p>

This one is in [`examples/anime/aoi.sculta`](examples/anime/aoi.sculta), next to [the other examples](examples/anime/README.md). Every part is explained in [`parts.md`](skills/sculta-anime/references/parts.md).

## From a drawing to a 3D model

This is not a one-click conversion. The [picture tools](skills/sculta-anime/references/from-picture.md) measure the face, hair and clothes in a photo or a drawing and write them as parts of a recipe. You, or an AI, then compare the model with the picture and correct it. What the picture does not show is made up.

The diver in [`caro.sculta`](examples/anime/caro.sculta) was made after this drawing:

<p align="center">
  <img src="assets/moldir/reference-sheet.webp" alt="The reference drawing: a diver with a red ponytail, 160 cm tall, seen from five sides, with two facial expressions and the mask and snorkel" width="100%" />
</p>

This is the model:

<p align="center">
  <img src="assets/moldir/swimwear.webp" alt="A character with a red ponytail in a blue swimsuit, yellow boots and a snorkel mask: front, three quarters, back and two close ups of the face" width="100%" />
</p>

## The editor

<p align="center">
  <img src="assets/moldir/editor-screen.webp" alt="The editor on a phone: a character with blond twin tails above the nine area tabs and the face settings" width="360" />
</p>

<p align="center">
  <img src="assets/moldir/editor.webp" alt="Three views of the editor: a lock of hair with the points that bend it, a hoodie being painted, and a figure with handles on its hands, elbows, knees and feet" width="100%" />
</p>

From left to right: bending a lock of hair, painting a hoodie, and pulling a pose into place.

The editor is a single page that works without a server or an internet connection. It has nine areas: face, hair, body, clothes, accessories, look, textures, photos and files. You can draw locks of hair by hand, paint on clothes in layers, move every bone and set up the light for a photo. Everything can be undone, and everything ends up in the recipe.

Its menus are in Spanish for now. [The editor guide](extras/anime-editor/README.md) explains each area in English.

## Clothes

<p align="center">
  <img src="assets/moldir/clothes.webp" alt="The same dress in silk, cotton, wool, denim and leather, each falling its own way, and beside them a figure painted from green, where the cloth sits easily, to red, where it is too tight" width="100%" />
</p>

Clothes really fall on the body, in whatever pose it takes. There is everyday, period and beach wear, from T-shirts and pleated skirts to kimonos and swimsuits. There are 20 fabrics, each with its own weight, stiffness and weave, made from free scans by [Poly Haven](https://polyhaven.com/textures/fabric): silk hangs in many small waves, leather hardly folds. What is worn on top rests on what is under it, and a map of colours shows where a garment is loose and where it is tight.

## Faces and expressions

<p align="center">
  <img src="assets/moldir/expressions.webp" alt="Eight faces with different eyes, hair and skin tones: a smile, a laugh, anger, a wink, joy, surprise, a grin and shyness" width="100%" />
</p>

There are 22 faces to start from: twelve made from finished heads and ten of everyday people, each with eyes, brows, nose and mouth of its own. Every one can be adjusted further.

Every character carries 23 expressions, including the five vowels for speech, and the 52 movements that face-tracking programs use. You can also make expressions of your own.

## Random characters

```bash
node skills/sculta-anime/scripts/anime.mjs random --count 6 --seed comet --out cast
```

<p align="center">
  <img src="assets/moldir/random.webp" alt="Six random characters, full length and close up: a woman with pink hair, cat ears and a tail, a girl in a laced gown with braids, a girl with blue curls in a sailor top, an elf in a green tunic with a sword, a girl with a turquoise beanie and a black jacket, and a woman with fox ears in a white top and a long blue skirt" width="100%" />
</p>

This is what that command draws. The same seed always gives the same group; without `--seed` you get a new one each time. Pick a theme with `--theme`: `medieval`, `kimono`, `witch`, `angel`, `street`…

## Getting started

You need Rust 1.82 or newer. The editor and the random characters also need Node 18 or newer.

```bash
git clone https://github.com/lucasliconaguilar-hash/Moldir.git
cd Moldir
cargo build --release
```

**Make a character.** This writes the picture and the rigged model.

```bash
./target/release/sculta eval --strict --size 700 --render aoi.png --out aoi.vrm examples/anime/aoi.sculta
```

**Build the editor.** This writes `editor.html`, which opens with a double click.

```bash
rustup target add wasm32-unknown-unknown
npm install --prefix /tmp/editor-deps three@0.170 @pixiv/three-vrm@3 esbuild
EDITOR_DEPS=/tmp/editor-deps node extras/anime-editor/build.mjs editor.html
```

**Run the character tests.**

```bash
cargo test -p sculta-anime --config 'profile.test.opt-level=1'
npm test
```

## Files you get

| File | What it is for |
| --- | --- |
| `.vrm` 1.0 and 0.0 | The whole character: skeleton with fingers, expressions, anime shading, and hair that swings |
| `.glb` | The same figure for any glTF viewer, without the anime shading |
| `.vrma` | A pose or a movement, to use on another VRM figure |
| `.png` | Pictures, with a transparent background if you like |

## What is in this repository

| Folder | Contents |
| --- | --- |
| [`crates/sculta-anime`](crates/sculta-anime) | The character generator |
| [`extras/anime-editor`](extras/anime-editor) | The web editor |
| [`skills/sculta-anime`](skills/sculta-anime) | The skill for AIs, with the random characters and the picture reader |
| [`examples/anime`](examples/anime) | Example characters |
| [`docs`](docs/README.md) | Technical documentation of the engine |
| [`handoff`](handoff/HANDOFF.md) | Working notes and decisions, in Spanish |

Underneath it all is **Sculta**, the 3D modelling engine, which is why the commands and packages are called `sculta`. It also models [animals and other soft shapes](examples/organic/README.md) and [mechanical parts](docs/tutorials/first-part.md). Its full introduction is in [`docs/sculta-engine.md`](docs/sculta-engine.md).

## Status

- **Approved:** bodies, heads, eyes, base hair and skeleton.
- **Under review:** cloth that falls and folds, clothes, studio light, skin, the latest hair, and the new editor.
- **Tested:** the editor in Chromium, at desktop and phone sizes; `.vrm` files with `three-vrm`.
- **Not tested yet:** real phones and tablets, Safari, Firefox, Unity, Blender, VRoid Hub and VRChat.

## Credits and licence

Licensed under the [GPL-3.0 or later](LICENSE). Moldir is built on [Sculta](https://github.com/wrong-nebula/sculta) by wrong-nebula, under the same licence. The base heads and bodies come from VRoid Studio sample models by pixiv, released as CC0 ([details](crates/sculta-anime/data/README.md)). The editor's typeface is M PLUS 1, under the SIL Open Font License.
