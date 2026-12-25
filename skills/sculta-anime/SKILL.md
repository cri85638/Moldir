---
name: sculta-anime
description: Design anime, manga or game-style human characters with Sculta as rigged, toon-shaded models (.vrm and .glb), built and adjusted part by part (body, head, eyes, hair, clothes, props). Use for avatars, VTuber or VRChat-style models, game heroes, story characters, school uniforms, or any stylised person. For animals, statues and soft shapes use `sculta-organic`; for mechanical parts use `sculta`.
---

# Sculta: anime characters, part by part

A character is a base (`"girl"`, `"boy"`, `"woman"`, `"man"`) and a list of parts. The base already has professional proportions, so you only say what makes this person different. Read every part and key first: MCP `inspect({ topic: "anime" })`, CLI `sculta spec --topic anime`.

```sculta
_mio = [
  head(jaw=1.05, chin=0.96), eyes("doll"), iris("honey", light="triple"), brows("comma"),
  hair("ponytail", color="#3d6b5c", tips="#78b89c"), bangs("swept"),
  wear("sailor", trim="#2f6b57"), wear("skirt", color="#2f6b57", pattern="hem"), wear("bow", color="#d8a838"),
]
mio = character("girl", _mio, pose="walk")
```

Parts apply in order and a later one changes only the keys it names. A finished character can stand in place of the base, also in a later `eval`, so an adjustment is one short line and everything else stays exactly as it was:

```sculta
mio = character(mio, [eyes(gap=1.03), bangs(length=0.8)])
```

## Body: always a base, never from scratch

Pick the base nearest to the character in sex, age and build, then adapt it with `body(...)`. Never model, trace or rebuild a body. The approved bases come from `crates/sculta-anime/data/bodies.bin` (see the fixed rules in [`AGENTS.md`](../../AGENTS.md)).

| In the reference | Do |
| --- | --- |
| Sex and age | choose the base; do not turn one into another with many keys |
| Head against the whole figure | count the heads, `body(heads=)` |
| Shoulders, arms, legs | compare with the base, change only what clearly differs, by 0.03 to 0.08 |
| Everything else | leave as the base has it |

Hair works the other way round: when no style is exactly the hair of the reference, it is made from scratch after the picture:

1. Write a plan: where the chin is, pixels from chin to crown, four colours, and the outline of every mass of hair. [`examples/anime/rudeus.hair.json`](../../examples/anime/rudeus.hair.json) is one.
2. `python3 scripts/trace_hair.py picture.png plan.json > hair.sculta` takes ink lines, shadows and lights from the picture and writes `_hair`: `hair("traced")`, `panel()` for masses and `mark()` for what is drawn on them.
3. Put `_hair` first in the list of parts, render `front@x,y,z,size` of the head and lay it beside the picture at the same scale. Correct the plan, not the recipe.
## Eyes: shape, colour and brows are separate layers

Choose each on its own; changing one never touches the others.

| Layer | Part | Families |
| --- | --- | --- |
| Type of face | `head("soft")`, `head("sleek")`, `head(sleek=0.5)` | soft: round cheeks and chin; sleek: straight jaw, small chin set back, short upturned nose, long eyes, as in recent 3D anime games. Its chin takes `point=` too, `maxilla=0` sets lips and chin back, and `forward=0.5` or `1` then brings the chin alone forward |
| Shape of the lids, with lashes that suit it | `eyes("...")`, 41 | cute: `round doe child doll bambi idol magical fluffy`; soft: `gentle droopy sleepy smiling simple owl`; cool: `sharp stern blade regal block narrow sly`; feline: `cat fox upturned vixen serpent`; grown-up: `elegant siren phoenix languid lady glam diva smoky`; heroes: `hero hooded flat` |
| Other lashes on any shape | `lashes("...")`, 18 | thick `wedge heavy smoky bar`, winged `wing liner fang burst`, single `hairs glam feather split`, playful `cloud thorns crown`, least `line` |
| Colour | `iris("...")`, 40 | one tone `sky emerald amber ruby`, two tones `sunset ocean candy aurora forest`, special `galaxy flame white neon`; then `style=`, `pupil=`, `light=`, and `left="ruby"` for one odd eye |
| Hairstyle | `hair("...")`, 38 | loose `bob long hime wavy curly wolf`, short `short messy spiky undercut slick`, tied `ponytail twin_tails low_twin half_up buns braid twin_braids`; any tail plaited with `tails(braided=true)` |
| Medieval hair | `hair("...")`, 20 more | court `maiden princess florentine coazzone crespine`, braids `crown_braid long_braids temple_braids loop_braids ram_horns braided_bun`, north `valkyrie shieldmaiden viking suebian`, men `page bowl norman squire tonsure`; add `fillet=true` (metal band), `pearls=true`, or `braids("band")` over any style |
| Brows | `brows("...")`, 29 | with hairs `natural thick bushy fierce worried`; clean strokes `ribbon leaf bow comma bean slash corner slit` |

Every word is only a starting point: `eyes("siren", tilt=4, peak=0.3)`, `lashes(wing=1.4, lower=0)`, `brows("leaf", arch=0.8)`. Drawn shapes such as `siren` or `idol` carry a fold and lashes below the eye; the first nineteen keep the painted lashes of the head. Judge eyes with `show="bald"` and at 45 degrees, where their depth shows.

## Work in this order, one picture each

Never build everything and then look. Each step has its own view (`show=`) and its own questions; go on only when it is right, and leave what works alone.

1. **Who is it?** One sentence, and one thing to recognise them by as a black shadow: hair, scarf, prop, cat ears.
2. **Body**: numbers and a dressed figure, never `show="body"` in the chat unless the owner asks. Are the legs at least half the height? Does the head suit the age? Usually the base is right and this step needs no keys.
3. **Face**, `show="bald"`, also turned with `view="iso"`: do the eyes look calm rather than startled (wider than tall, the lid over the top of the iris)? Does the jaw run in one clean line from the chin to the ear? Does the chin suit the character? Change one feature at a time in steps of 0.03 to 0.08.
4. **Hair**, `show="head"`: silhouette from the front and the back first, then the fringe, then colour. Give `tips=` a neighbouring hue.
5. **Clothes and colour**, everything: three colours, a main one on the large clothes, a quiet second, one accent repeated in two or three small places. Hair must stand out from the top.
6. **Pose, face, props**, then close-ups with `view="front@x,y,z,size"` around the points in the reply.
7. **Export** `out=["mio.vrm"]` and a posed picture. The file is always in T-pose, which is what animation needs. All loose hair, the fringe too, hangs on spring bones that keep the curve of each lock and slide off head, trunk and arms; VRM apps move it by themselves, pictures show it at rest.

Use `eval(code=..., out=["mio.png"], size=700)`. The default view is a sheet with front, three-quarter, back and two close-ups.

## What professional anime figures share

Measured on finished avatars; the bases follow it. A `WARN` in the reply names the key when a design leaves these ranges.

| Measure | Usual |
| --- | --- |
| Height in heads | 6.5 to 7.3 |
| Hip joint, knee, ankle | 0.53, 0.29, 0.05 of the height: thigh and shin equally long |
| Shoulder, elbow, wrist, fingertip | the upper arm a sixth longer than the forearm; hanging fingertips reach the middle of the thigh |
| Head depth to head height | 0.9 |
| Eye opening | about 0.15 of the head height wide and 0.06 to 0.10 high, a fifth of the face each; centre a little below the middle of the head |
| Gap between the eyes | a little more than one eye width |
| Jaw | nearly level behind the chin, meets the neck 0.05 to 0.07 of the head above it, rises to the ear lobe |
| Waist to hips | about 0.65 for women, 0.85 for men |
| Shoulders | wider than the hips: a little on women, a quarter on men |
| Side view | ear over shoulder, neck leaning 6 to 20 degrees forward out of a rounded upper back |
| Nose and mouth | small and close to the skin colour |

## Which key for which wish

| Wish | Change |
| --- | --- |
| Younger, cuter | `body(heads=6.2)`, `eyes("round")`, `head(blush=0.55, chin=0.92)` |
| Older, cooler | base `"woman"` or `"man"`, `eyes("sharp")`, `eyes("siren")` or `eyes("blade")` |
| Dreamy or magical eyes | `iris("galaxy", light="sparkle")`, `eyes("magical")` |
| Cat or monster eyes | `iris("amber", pupil="slit")`, `eyes("vixen")` or `eyes("serpent")` |
| Make-up | `eyes("diva", shadow="#b0708a")`, `lashes("glam")` |
| Gentle | `eyes("gentle")`, `brows("wistful")` |
| Energetic | `hair("twin_tails", ahoge=true)` or `hair("spiky")`, warm accent, `pose="wave"` |
| Taller look | `body(legs=1.05, heads=7.1)` |
| Fringe covers the eyes | `bangs(length=0.8)` |
| Flat or thin hair | `hair(volume=0.7)` (fuller over the back), `hair(layers=0.8)` (three clear steps), `hairback(width=1.15)` |
| Tips turned in or out | `hair(curl=1.5)`, `hair(curl=-1)` |
| Hair looks combed or like a helmet | `hair(layers=0.8)`, `hair(spiky=0.3)`, another `part=`, one or two `lock()` that break the outline |
| Ringlets on any style | `hair(curls=0.6)` |
| Straight-cut fringe and ends | `hair(blunt=1)` |
| Another build | `body("slim")`, `"athletic"`, `"muscular"`, `"stout"`, `"petite"`, and `"curvy"` for `"woman"`; single measures go in the same call, `body("stout", height=1.72)` |
| Bust moves too much or not at all | `body(sway=0.5)`, `body(sway=0)`; only grown women have these bones |
| Fuller or slighter woman | `"woman"` with `body(bust=2.5, glutes=2, waist=0.95)`, up to 3; `"girl"` is a teenager and stays slight |
| Strong man | `"man"` with `body(muscle=1.5)`, up to 2, `wear("tshirt")`, `pose="strong"` or `"casual"` |
| Bare feet | `wear("barefoot")`; `wear("socks")` after it for socks alone |
| Hands | `character(..., hands="fist")` or `hands=("open", "point")` for left and right: `relaxed open fist point peace thumbs_up ok rock grab`; a prop in a hand closes it |
| Skeleton | `.vrm` holds every bone an animator needs: three joints per finger, one per toe, eyes, a forearm that twists with the hand |
| Medieval clothes | `wear("tunic")`, `wear("gown")` with `color=`, `trim=` (embroidery), `hem=`; they bring linen, belt, `hose` and `turnshoes`; `riding_boots` for travellers. They go with the medieval hair styles |
| Traveller or mage | `wear("tabard")`, `wear("coat", pattern="flap")`, `wear("belt")`, `wear("boots", height="knee")`, `pose="hip"` |
| Clothes that come off | `"woman"` and `"man"` have a whole body under them, smooth as a doll and of one plain colour: `wear("no_top")`, `wear("no_bottom")`. Teenagers stay dressed |
| A measure seems to stop | It does: every one is kept within what finished characters have, and several extreme ones at once are eased, so no face or body comes out odd |
| Shirt worn loose | `wear("shirt", hem=0.70)` |
| A strand of its own | `lock(angle=35, length=0.8, width=0.03, sweep=8, lift=0.03)` |
| Looser clothes | `wear("hoodie", fit=1.3)` |
| Long coat, traveller, mage | `wear("tunic")`, `wear("coat", pattern="flap")`, `wear("belt")`, `wear("boots", height="knee")` |
| Same style, another person | `hair(seed=)`, `head(...)`, `eyes(gap=, tilt=)` |

## Props

Model them around their own origin with ordinary parts and `mat()` colours, keep them private with a leading `_`, and add `prop("hand_r", _sword)`. Places: `head` (crown), `face` (between the eyes), `chest`, `back`, `hips`, `hand_l`, `hand_r`. In a hand `-Y` points forward out of the fist and `X` runs along the arm; the fingers close by themselves in pictures. For a 1.6 m person: head about 0.24 high, palm 0.06, sword 0.85, backpack 0.26 x 0.13 x 0.36.

## Mistakes to avoid

- `character(...) | move(...)`, `| mat(...)` or a boolean leaves a plain mesh without rig. Use `at=`, `rot=` and the parts.
- Do not judge a character by `WT` or lint: it is skin and cloth, not a solid. Judge the picture.
- Two characters with the same base and only other colours are the same person. Change the head, brows, nose and mouth a little too: `head(width=0.97, chin=1.1, point=0.8)`, `eyes("regal")`, `brows("wistful")`, `mouth(width=0.85)`.
- Look at the head at 45 degrees and from behind, not only from the front.
- Do not name every key. Values you did not choose on purpose make characters look random.
- It draws stylised people in the garments listed. Armour, dresses and robots need props or are outside what it does.

A person who wants to adjust a character by hand can use the page in [`extras/anime-editor`](../../extras/anime-editor/README.md): sliders per part, live, and a button that copies the recipe.
