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
| Face | There is one type of face; bring it to the picture with `head(chin=, point=, width=, cheeks=, jaw=)` |
| Shape of the eyes | the word nearest in outline, then `height=`, `width=`, `gap=`, `tilt=`. Tall drawn eyes: `eyes("block|doll|round", height=1.2)` |
| Iris | the palette nearest, then `color=`, `second=`, `light=` |
| Brows, mouth | `brows("word", tilt=, y=, color=)`, `mouth(width=)`, and the expression with `face=` |
| Clothes | the nearest garment with its exact colours; the rest as props |

Keep `pose="stand"` and `face="calm"` while you compare, unless the picture smiles or shuts its eyes.

## 4 Hair

Do not look for a similar style: make the hair of the picture. `picture hair` finds it, reads which way it runs and writes every lock as a round 3D strand on the head, with bones that swing. The head may be turned up to about 40 degrees.

```bash
picture hair photo.png --eyes 389,318 518,318 --chin 455,462 \
  --hair 430,140 600,250 380,430 400,185 --out hair.sculta --show hair.png
```

1. `--eyes` are the two pupils, `--chin` the tip of the chin. `--hair` are places on the hair, one in every tone it has: in the light, in shadow, on a highlight, on the far side, on a piece that hangs apart. Check them with `picture colors`; one that lies on skin spoils the result, and the tool warns of it.
2. **Open `hair.png`.** The red outline has to hold all of the hair and nothing else, with lines that run as the hair does. Until it does, correct and run again:

| In `hair.png` | Do |
| --- | --- |
| Clothes, a hat or skin inside the outline | `--not x,y` on them, once for every tone |
| A brow or a beard of the same colour | `--erase x,y,w,h` round it |
| Hair is missing | one more `--hair` place on it |
| Tied tails, pigtails | `--tail tie way tip` for each, on its middle; three to five places |
| All lines meet in the wrong place | `--part x,y` where the hair parts |
| Wavy or curly hair | `--wave 0.5` to `1`, `--curls 0.5` to `1` |
| The back is longer or shorter than what shows | `--back`: 0.45 short, 0.75 bob, 1.6 shoulder blades, 2.5 waist |

3. Put the list first: `hero = character("girl", _hair + [ ... ])`. The command prints how far the head is turned: use that number for `picture compare --turn`.
4. Look at the model from the front, the side and behind. The back and the hidden side are made up in the same spirit; say so. A single lock is changed in `hair.sculta`: `strand(points=[(x,y,half width),...])` runs from the root to the tip.

Braids, buns and shorn sides are styles, not strands: take `tails()`, `braids()` or the style word, and use `strand()` only for the fringe. [`examples/rudeus.sculta`](../examples/rudeus.sculta) has hair made this way.

## 5 Compare and correct

```bash
picture compare photo.png hero.sculta --eyes 452,318 --chin 455,462 --turn -20 --crop 200,40,480,560
```

Picture, model, and both mixed, at the same scale. In the mixed picture everything that is right falls together; what shows twice is wrong. Correct in this order, one or two things a round:

1. outline of the hair and height of its top (`volume=`), 2. eyes: height, width, gap, then their colour, 3. jaw and chin, 4. brows and mouth, 5. clothes: hems, collar, colours, 6. signs such as moles or ribbons.

A step of 0.05 to 0.10 shows. Stop when a round no longer changes what one sees; three to five are usual. Finish with `anime make hero.sculta` and look at the sides and the back as well, which the picture did not check.

## 6 What cannot be matched

Garments the engine does not have (armour, kimono, wings) are built as `prop()` from simple solids, or left out. Say which. Prints and logos are not copied from the picture. Of a real person the result is a stylised character in their colours and clothes, not a likeness; keep it kind.
