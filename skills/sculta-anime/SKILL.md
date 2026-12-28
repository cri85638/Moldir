---
name: sculta-anime
description: Creates finished 3D anime characters as rigged, toon-shaded models (.vrm, with pictures and a page to turn them round), in three ways - random characters with varied, planned designs; a 3D model of a character from a photo, drawing or reference image; or a character from a written idea. Brings its own engine, so it works in any chat with Node and needs no install, network or keys. Use when someone asks for an anime, manga, VTuber, VRChat or game-style character, avatar or OC, for random characters, or to turn a picture of a character into 3D. In Spanish - personaje anime, personajes aleatorios o al azar, avatar, modelo 3D de una foto o imagen, "hazme este personaje en 3D".
license: GPL-3.0-or-later
compatibility: Needs Node 18 or newer. Working from a picture also needs Python 3 with pillow, numpy and scikit-image.
allowed-tools: Bash(node "${CLAUDE_SKILL_DIR}/scripts/anime.mjs" *) Bash(python3 "${CLAUDE_SKILL_DIR}/scripts/picture.py" *)
---

# Anime characters

The engine lies in this folder; nothing has to be installed. In this page

- `anime` stands for `node "${CLAUDE_SKILL_DIR}/scripts/anime.mjs"`
- `picture` stands for `python3 "${CLAUDE_SKILL_DIR}/scripts/picture.py"`

(`scripts/` beside this file). Work in the person's folder and answer in their language.

| They want | Do |
| --- | --- |
| Random characters, "surprise me", a cast | [Random](#random) |
| This character, from a photo, drawing or screenshot | [From a picture](#from-a-picture) |
| Someone they describe | [From an idea](#from-an-idea) |

## Fixed rules

1. **Never build a body.** Take the approved base nearest in sex, age and build (`"girl"`, `"boy"`, `"woman"`, `"man"`) and adapt it with `body(...)`. Heads, eyes and bodies are finished work: choose and adjust, do not redo.
2. **With a picture, measure instead of choosing.** `picture face`, `picture hair` and `picture clothes` read the face, the hair and the cut and colours of the clothes; do not settle for a similar style or garment.
3. **Characters are always dressed**, and no picture without clothes goes into the chat: not `show="body"`, not a mannequin.
4. **Look at every picture before you hand it over.** A character with a visible defect is not finished: fix it or draw another.

## Random

```bash
anime random --count 6 --out cast          # a new seed each time; prints it
anime random --count 1 --theme medieval --who woman
```

Themes: everyday `school casual street smart`, old times `medieval traveller kimono shrine`, dressed up `fancy gothic maid`, magic `witch angel demon fairy beast` (animal ears and tail). Moods `cheerful gentle cool fierce shy dreamy playful`, who `girl boy woman man`. Leave them out unless the person asked: a batch runs through the themes by itself. Up to 3 characters also get their `.vrm`; for more add `--files`. `cast/sheet.png` shows each figure with its face below, all at the same scale; `cast/NAME.sculta` is the recipe.

1. Look at the sheet. For each: does the hair stand out from the clothes and the skin? Does anything cut through or float? Would you know them by their outline?
2. Better one with an edit of the recipe, then `anime make cast/NAME.sculta`. Usually one change is enough: another `iris`, a fringe, one accent.
3. To make a character special, give it one thing of its own: a prop, one odd eye (`iris("sky", left="amber")`), a scar or a mole (`mark(...)`), a strand of another colour (`strands(...)`), a sign on the cloth (`sticker(...)`), hair in two colours (`dye(...)`), a hat, a brow with a slit.
4. Show the sheet, say who each one is in a line, and [deliver](#deliver).

## From a picture

Read [references/from-picture.md](references/from-picture.md) first; it holds the whole method. In short:

```bash
picture look photo.png                      # rulers in pixels: read off eyes, chin, hems
picture look photo.png 180,30,520,520       # a closer crop
picture colors photo.png 470,130 395,310    # exact colours, never guessed ones
picture face photo.png --who woman --eyes 389,318 518,318 --chin 455,462 --hair 430,140 600,250 --out face.sculta
picture hair photo.png --eyes 389,318 518,318 --chin 455,462 --hair 430,140 600,250 --face face.sculta
picture clothes photo.png --who woman --chin 455,462 --shoulders 380,540 530,540 --belt 455,900 --top top --bottom pants
picture compare photo.png hero.sculta --eyes 452,318 --chin 455,462 --turn -20
```

They write `_face`, `_hair` and `_clothes`; the recipe is the three files and `hero = character("woman", _hair + _face + _clothes + [ ... ])`, in this order, because hair sets the colour of brows and lashes. What they do not read you see and name yourself: a jacket, a cape, ruffles, a kimono, hats, ears, wings (`anime parts`). Name it differently from the photo: `make hero.sculta` writes `hero.png`. Write the recipe, compare, correct what the mixed picture shows, compare again. Expect three to five rounds. Say honestly what differs at the end.

## From an idea

1. Say who it is in one sentence, and one thing to know them by as a black shadow.
2. Write a recipe. Start from the base, choose a face (`head("doll")`, `"keen"`, `"elegant"` and nine more), name only what makes this person different; [references/parts.md](references/parts.md) says which part does what, `anime parts` lists every word and key.

```sculta
mio = character("girl", [
  head("gentle", chin=0.96), eyes("doll"), iris("honey", light="triple"), brows("comma"),
  hair("ponytail", color="#3d6b5c", tips="#78b89c"), bangs("swept"),
  wear("sailor", trim="#2f6b57"), wear("skirt", color="#2f6b57", pattern="hem"), wear("bow", color="#d8a838"),
], pose="walk", face="relaxed")
```

   What no word covers is made by hand: locks of one's own, painted layers and stickers, other lines and light, new expressions, poses ([by hand](references/parts.md#by-hand-what-no-word-covers)).
3. `anime make mio.sculta` writes `mio.png` (front, three-quarter, back and two close-ups) and `mio.vrm`. Other views: `--view face`, `face_side`, `portrait`, `front`, `back`, `iso`.
4. Judge in this order and change one thing at a time: face, outline of the hair, colours (a main one, a quiet second, one accent in two or three small places), pose.

## Deliver

- Show the picture and give the `.vrm`. It holds skeleton, expressions, toon materials, clothes with normal, occlusion and displacement maps, and hair, short skirts and capes that swing, always in T-pose, for VRM apps, Unity, Blender and VRChat tools.
- `anime page hero.vrm` writes `hero.html`: one file that opens on a phone or computer without internet, to turn the character round, make it walk and change its face. Offer it whenever the person has no 3D program.
- Keep the recipe with them: "longer hair" or "blue eyes" is then one line, and everything else stays as it was.

## If something fails

| Message | Do |
| --- | --- |
| `is not one of ...`, `unknown keyword` | the message lists what is valid; correct the recipe |
| `the engine is missing` | the folder was copied without `engine/`; use the packed zip |
| `this needs pillow` | `pip install pillow` (and `numpy scikit-image` for `picture hair` and `picture clothes`) |
| `WARN` about proportions | it names the key to change |
