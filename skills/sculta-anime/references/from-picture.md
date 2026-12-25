# A character from a picture

The aim is a model a friend of the character would recognise at once: same outline, same face, same colours. Measure, do not guess; compare, do not remember.

Contents: [1 read](#1-read-the-picture) · [2 measure](#2-measure) · [3 recipe](#3-first-recipe) · [4 hair](#4-hair) · [5 compare](#5-compare-and-correct) · [6 limits](#6-what-cannot-be-matched)

## 1 Read the picture

Open it and write down, in the chat or for yourself: sex and age it reads as; how far the head is turned; the three things one knows this character by; hair as masses (fringe, sides, back, tied parts); clothes from the inside out; small signs (mole, earring, ribbon). What the picture does not show, such as the back, you decide in the same spirit, and you say so.

## 2 Measure

`picture look photo.png` draws rulers in pixels of the picture. Crop closer (`x,y,w,h`) for the face. Note:

- the point between the eyes, and the tip of the chin: these two place the model over the picture
- top of the head without hair, soles, hems, knees, if they show
- the turn: 0 from the front, about 20 when one side of the face is clearly narrower, 35 to 40 in a three-quarter view; positive when the character looks to the viewer's right, negative to the left

`picture colors photo.png x,y x,y` gives exact colours. Take them in the flat lit part, not in shadow, on lines or on lights: skin on the cheek, hair base, hair in shadow (`tips=`, or `inside` when traced), iris in the middle and near its lower rim (`second=`), each garment.

## 3 First recipe

| In the picture | Part |
| --- | --- |
| Sex and age | the base; count heads if the figure is whole: `body(heads=)`, `height=` |
| Build | `body("slim|athletic|muscular|curvy|stout|petite")` |
| Face | `head("soft")` for round, drawn faces, `head("sleek")` for recent 3D game faces; `chin=`, `point=`, `width=`, `cheeks=` |
| Shape of the eyes | the word nearest in outline, then `height=`, `width=`, `gap=`, `tilt=`. Tall drawn eyes: `eyes("block|doll|round", height=1.2)` |
| Iris | the palette nearest, then `color=`, `second=`, `light=` |
| Brows, mouth | `brows("word", tilt=, y=, color=)`, `mouth(width=)`, and the expression with `face=` |
| Clothes | the nearest garment with its exact colours; the rest as props |

Keep `pose="stand"` and `face="calm"` while you compare, unless the picture smiles or shuts its eyes.

## 4 Hair

Choose a style word and set `bangs()`, `sidelocks()`, `hairback()`, `tails()`, `lock()`. If after two rounds the outline is still not the one in the picture, trace it. Tracing copies the hair as it lies in the picture, so the head has to be seen from the front: turned by more than about 10 degrees, the traced hair sits askew on the model. In that case ask for a front view, or stay with the nearest style, `bangs("none")` for a bare forehead and a few `lock()`, and say that the hair is close, not exact.

To trace:

1. Write `hair.json`: `chin` and `unit` (pixels from the chin to the crown of the skull, without hair), `colors` (`base`, `light`, `inside`, `ink`), `mass` (rows `[y, left, right]` of the hair without stray tips, from the top down) and `panels`: the outline of every mass of hair as points, `"side"` `front`, `back` or `free`. [`examples/rudeus.hair.json`](../examples/rudeus.hair.json) is a finished one, [`examples/rudeus.sculta`](../examples/rudeus.sculta) the character made with it.
2. `python3 "${CLAUDE_SKILL_DIR}/scripts/trace_hair.py" photo.png hair.json > hair.sculta` takes the lines, shadows and lights from the picture and writes `_hair = [...]`.
3. Put that list first: `hero = character("boy", _hair + [ ... ])`. Correct the plan, not the traced recipe.

Traced hair is stiff: it does not swing. Say so if the model is meant to move.

## 5 Compare and correct

```bash
picture compare photo.png hero.sculta --eyes 452,318 --chin 455,462 --turn -20 --crop 200,40,480,560
```

Picture, model, and both mixed, at the same scale. In the mixed picture everything that is right falls together; what shows twice is wrong. Correct in this order, one or two things a round:

1. outline of the hair and height of its top (`volume=`), 2. eyes: height, width, gap, then their colour, 3. jaw and chin, 4. brows and mouth, 5. clothes: hems, collar, colours, 6. signs such as moles or ribbons.

A step of 0.05 to 0.10 shows. Stop when a round no longer changes what one sees; three to five are usual. Finish with `anime make hero.sculta` and look at the sides and the back as well, which the picture did not check.

## 6 What cannot be matched

Garments the engine does not have (armour, kimono, wings) are built as `prop()` from simple solids, or left out. Say which. Prints and logos are not copied from the picture. Of a real person the result is a stylised character in their colours and clothes, not a likeness; keep it kind.
