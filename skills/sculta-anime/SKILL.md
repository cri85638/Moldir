---
name: sculta-anime
description: Design anime, manga or game-style human characters with Sculta as rigged, toon-shaded models (.vrm and .glb), built and adjusted part by part (body, head, eyes, hair, clothes, props). Use for avatars, VTuber or VRChat-style models, game heroes, story characters, school uniforms, or any stylised person. For animals, statues and soft shapes use `sculta-organic`; for mechanical parts use `sculta`.
---

# Sculta: anime characters, part by part

A character is a base (`"girl"`, `"boy"`, `"woman"`, `"man"`) and a list of parts. The base already has professional proportions, so you only say what makes this person different. Read every part and key first: MCP `inspect({ topic: "anime" })`, CLI `sculta spec --topic anime`.

```sculta
_mio = [
  head(jaw=1.05, chin=0.96), brows(size=1.5, tilt=2), eyes("gentle", color="#c98a35"),
  hair("ponytail", color="#3d6b5c", tips="#78b89c"), bangs("swept"),
  wear("sailor", trim="#2f6b57"), wear("skirt", color="#2f6b57", pattern="hem"), wear("bow", color="#d8a838"),
]
mio = character("girl", _mio, pose="walk")
```

Parts apply in order and a later one changes only the keys it names. A finished character can stand in place of the base, also in a later `eval`, so an adjustment is one short line and everything else stays exactly as it was:

```sculta
mio = character(mio, [eyes(gap=1.03), bangs(length=0.8)])
```

## Work in this order, one picture each

Never build everything and then look. Each step has its own view (`show=`) and its own questions; go on only when it is right, and leave what works alone.

1. **Who is it?** One sentence, and one thing to recognise them by as a black shadow: hair, scarf, prop, cat ears.
2. **Body**, `show="body"`: a grey mannequin with bare feet, drawn collar bones, knees and (with `muscle=`) muscles. Are the legs at least half the height? Does the head suit the age? Usually the base is right and this step needs no keys.
3. **Face**, `show="bald"`, also turned with `view="iso"`: do the eyes look calm rather than startled (wider than tall, the lid over the top of the iris)? Does the jaw run in one clean line from the chin to the ear? Does the chin suit the character? Change one feature at a time in steps of 0.03 to 0.08.
4. **Hair**, `show="head"`: silhouette from the front and the back first, then the fringe, then colour. Give `tips=` a neighbouring hue.
5. **Clothes and colour**, everything: three colours, a main one on the large clothes, a quiet second, one accent repeated in two or three small places. Hair must stand out from the top.
6. **Pose, face, props**, then close-ups with `view="front@x,y,z,size"` around the points in the reply.
7. **Export** `out=["mio.vrm"]` and a posed picture. The file is always in T-pose, which is what animation needs.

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
| Older, cooler | base `"woman"` or `"man"`, `eyes("sharp")` |
| Gentle | `eyes("gentle")`, `brows(tilt=-4)` |
| Energetic | `hair("twin_tails", ahoge=true)` or `hair("spiky")`, warm accent, `pose="wave"` |
| Taller look | `body(legs=1.05, heads=7.1)` |
| Fringe covers the eyes | `bangs(length=0.8)` |
| Flat or thin hair | `hair(volume=0.6)`, `hairback(width=1.15)` |
| Hair looks combed or like a helmet | `hair(layers=0.8)`, `hair(spiky=0.3)`, another `part=`, one or two `lock()` that break the outline |
| Straight-cut fringe and ends | `hair(blunt=1)` |
| Fuller or slighter woman | `"woman"` with `body(bust=2, glutes=2, waist=0.95)`, up to 3; `"girl"` is a teenager and stays slight |
| Strong man | `"man"` with `body(muscle=1.5)`, up to 2, `wear("tshirt")`, `pose="strong"` or `"casual"` |
| Bare feet | `wear("barefoot")`; `wear("socks")` after it for socks alone |
| Shirt worn loose | `wear("shirt", hem=0.70)` |
| A strand of its own | `lock(angle=35, length=0.8, width=0.03, sweep=8, lift=0.03)` |
| Looser clothes | `wear("hoodie", fit=1.3)` |
| Same style, another person | `hair(seed=)`, `head(...)`, `eyes(gap=, tilt=)` |

## Props

Model them around their own origin with ordinary parts and `mat()` colours, keep them private with a leading `_`, and add `prop("hand_r", _sword)`. Places: `head` (crown), `face` (between the eyes), `chest`, `back`, `hips`, `hand_l`, `hand_r`. In a hand `-Y` points forward out of the fist and `X` runs along the arm; the fingers close by themselves in pictures. For a 1.6 m person: head about 0.24 high, palm 0.06, sword 0.85, backpack 0.26 x 0.13 x 0.36.

## Mistakes to avoid

- `character(...) | move(...)`, `| mat(...)` or a boolean leaves a plain mesh without rig. Use `at=`, `rot=` and the parts.
- Do not judge a character by `WT` or lint: it is skin and cloth, not a solid. Judge the picture.
- Two characters with the same base and only other colours are the same person. Change the head, brows, nose and mouth a little too: `head(width=0.97, chin=1.1, point=0.8)`, `brows(tilt=-3, size=0.8)`, `mouth(width=0.85)`.
- Look at the head at 45 degrees and from behind, not only from the front.
- Do not name every key. Values you did not choose on purpose make characters look random.
- It draws stylised people in the garments listed. Armour, dresses and robots need props or are outside what it does.

A person who wants to adjust a character by hand can use the page in [`extras/anime-editor`](../../extras/anime-editor/README.md): sliders per part, live, and a button that copies the recipe.
