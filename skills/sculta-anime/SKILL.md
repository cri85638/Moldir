---
name: sculta-anime
description: Design anime, manga, chibi or game-style human characters with Sculta as rigged, toon-shaded models (.vrm and .glb) from one character() call, with hair, face, clothes, poses, expressions and props. Use for avatars, VTuber or VRChat-style models, game heroes, story characters, school uniforms, chibis, or any stylised person. For animals, statues and soft shapes use `sculta-organic`; for mechanical parts use `sculta`.
---

# Sculta: anime characters

`character()` builds the whole person the way character artists do: a clean quad mesh with loops around eyes, elbows and knees, eyes in painted layers, hair from tapered locks, every garment its own mesh, a humanoid skeleton with fingers, nine expressions and tails that swing. Your work is the design. Read every option first: MCP `inspect({ topic: "anime" })`, CLI `sculta spec --topic anime`.

## Work in this order

1. **Decide who it is.** One sentence, and one thing to recognise them by as a black shadow: the hair, a prop, a scarf, cat ears.
2. **Pick three colours.** A main one on the large clothes, a quiet second, one accent repeated in two or three small places (neck, trim, eyes, bow). The hair must stand out from the top. Give `tips=` a neighbouring hue so long hair does not look flat.
3. **Write one call with only the keys that matter.** The base and each `hair=` and `top=` already bring matching values.
4. **Look at the model sheet.** `eval(code=..., out=["hero.png"], size=700)`. The default view shows front, three-quarter, back and two close-ups of the face.
5. **Judge it honestly, in this order:** silhouette from the front and the back, proportions, face, colours, then details. Name the weakest point, change one to three keys for it, render again. Two or three rounds are usually enough.
6. **Check what you added yourself** with a close-up, `view="front@x,y,z,size"`, around the `hand_l`, `hand_r` or `head` point in the reply.
7. **Export** `out=["hero.vrm"]`, plus a posed picture. The file is always in T-pose, which is what animation needs.

## Which key for which wish

| Wish | Keys |
| --- | --- |
| Younger, cuter | `heads=5.2`, `eye_size=1.1`, `eye_shape="round"`, `blush=0.6` |
| Older, cooler | base `"woman"` or `"man"`, `eye_shape="sharp"`, `heads=7`, `blush=0` |
| Energetic | `hair="twin_tails"` or `"spiky"`, `ahoge=true`, warm accent, `pose="wave"` or `"peace"`, `face="happy"` |
| Quiet, elegant | `hair="hime"` or `"long"`, cool dark colours, `eye_shape="sleepy"`, `top="blazer"` |
| Rebel | `hair="messy"` or `"spiky"`, `top="hoodie"`, `neck="scarf"`, `shoes="boots"`, `face="angry"` |
| Mascot | base `"chibi"`, big simple hair, two colours, `cat_ears=true` |
| Different from the last one with the same style | `seed=`, `bangs=`, `volume=`, `curl=` |

## Props

Model them around their own origin with ordinary Sculta parts and `mat()` colours, keep them private with a leading `_`, and fix them with `wear=[("hand_r", _sword)]`. Anchors: `head` (crown), `face` (between the eyes), `chest`, `back`, `hips`, `hand_l`, `hand_r`. In a hand, `-Y` points forward out of the fist and `X` runs along the arm; the fingers close by themselves. Typical sizes for a 1.6 m person: head about 0.27 high and 0.21 wide, palm 0.06, sword 0.9, backpack 0.28 x 0.14 x 0.38.

## Mistakes to avoid

- `hero = character(...) | move(...)`, `| mat(...)` or a boolean turns the character into a plain mesh without rig. Use `at=`, `rot=` and colour keys.
- Do not judge a character by `WT` or lint: it is skin and cloth, not a solid. Judge the picture.
- Do not list every key. Values you did not choose on purpose make characters look random.
- Dark hair on a dark top, or skin-coloured tops, lose the silhouette.
- It draws stylised people. Realistic humans, robots and armour are outside what it does; add armour pieces as props.
