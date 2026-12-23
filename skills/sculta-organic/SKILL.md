---
name: sculta-organic
description: Model animals, creatures, statues and other soft or rounded shapes with Sculta as watertight meshes, coloured in .glb and .ply, shape only in .stl, .3mf and .obj. Use for figurines, pets, wildlife, mascots, statues, toys, or any body with limbs, a face, fur markings, hair or clothes. For anime, manga or game people use `sculta-anime`. For brackets, enclosures, gears and other mechanical parts use the `sculta` skill instead.
---

# Sculta: people, animals and soft shapes

One figure is one `sculpt()`: soft volumes fused in a single pass into one closed mesh, with finer cells where it is thin. The full reference is one call away and always current: MCP `inspect({ topic: "organic" })`, CLI `sculta spec --topic organic`. Read it before the first script.

## Start from the nearest body

| Wanted | Start with |
| --- | --- |
| Person of any age or build, in a pose | `human(height=, heads=, build=, figure=, pose=, hair=, outfit=, ...)` |
| Dog, cat, horse, bear, or a relative | `quadruped("dog", ...)` with length factors: fox = dog with `ear=1.3` and a thick tail of your own, donkey = horse with `ear=2, leg=0.85`, lion = cat with `build=0.7, ear=0.6` and a mane (a wide `limb` around the neck) |
| Bird, perched or flying | `bird("songbird"|"duck"|"eagle", wings=0..1)` |
| Fish or shark | `fish("trout"|"tropical"|"shark", bend=)` |
| Anything else (octopus, dragon, plant, cartoon) | `blob`, `limb` and `block` in a list |

The figures return soft volumes, not a finished part. Keep them under a `_name` and add your own pieces before fusing. Things worn on the body (collars, belts, sleeves) are easiest as `paint` with `grow`, which follows the surface by itself:

```sculta
_cat = quadruped("cat", pose="sit", color=(0.9,0.55,0.2), color2=(0.6,0.3,0.1))
ginger = sculpt(_cat + [paint(block(0.2,0.2,0.014, at=(0,-0.10,0.272), rot=(-20,0,0)), color=(0.8,0.1,0.15), grow=0.004, on="body")])
```

## Work in stages and look at each one

1. **Proportions.** Only the big masses, `detail=0.5`, `view="quad"`. Compare with the real thing: how many heads tall, how long the legs are against the trunk, where the weight sits. Fix this first; no amount of detail hides wrong proportions.
2. **Limbs and pose.** Check from the side and from the front that feet touch the floor and that hands do not run into the body.
3. **Face, hands, feet.** Take close-ups. Every figure reports `points:` such as `face=(0.000,-0.077,1.606)`; ask for `view="front@0,-0.08,1.61,0.35"` (centre, then how much to show).
4. **Colour and extras**, then export at `detail=1` (or `2` for a print).

Say what is wrong in the picture before changing numbers, change one thing at a time, and render the same view again. Two or three rounds per stage are normal; stop when the next change would not be noticed.

## What goes wrong, and the fix

- **Limbs look eaten away or melted.** `smooth_add` was chained. Put every piece in one `sculpt([...])`.
- **`N separate pieces` warning.** A piece floats. The warning gives its position: push it in until it overlaps. A pose moves the body, so read the reported points instead of guessing.
- **Fingers, legs or ears fuse together.** The joint softness `k` is larger than the gap. Lower `k`, or `k_tip` for the far end of a limb.
- **A joint shows a hard crease.** Raise `k` to about half the thinner piece's radius.
- **Everything has a tint.** `mat(..., color=)` multiplies the painted colours: pass `color=(1,1,1)`.
- **The colours are gone.** They travel in `.glb` and `.ply`. `.stl`, `.3mf` and `.obj` keep only the shape; say so when the figure is meant for a multicolour print.
- **Only one side has the detail.** `sym="x"` mirrors pieces that are off centre. Pieces from the ready-made figures already have both sides.
- **Flat, lifeless shape.** Real bodies taper: give `limb` a different radius at every point, and use `flat=` for chests, tails and fins.

## Limits

Stylised figures with believable anatomy, not photographs: no pores, no separate strands of hair, no skeleton for animation. People always come dressed. Do not model a real, identifiable person.
