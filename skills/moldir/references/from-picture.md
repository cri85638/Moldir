# A character from a picture

The aim is a model a friend of the character would recognise at once: same outline, same face, same colours. Measure, do not guess; compare, do not remember.

Contents: [1 read](#1-read-the-picture) · [2 measure](#2-measure) · [3 face](#3-face) · [4 hair](#4-hair) · [5 clothes](#5-clothes) · [6 compare](#6-join-compare-and-correct) · [7 limits](#7-what-cannot-be-matched)

## 1 Read the picture

Open it and write down, in the chat or for yourself: sex and age it reads as; how far the head is turned; the three things one knows this character by; hair as masses (fringe, sides, back, tied parts); clothes from the inside out; small signs (mole, earring, ribbon). What the picture does not show, such as the back, you decide in the same spirit, and you say so.

## 2 Measure

`picture look photo.png` draws rulers in pixels of the picture. Crop closer (`x,y,w,h`) for the face. Note:

- the point between the eyes, and the tip of the chin: these two place the model over the picture
- top of the head without hair, soles, hems, knees, if they show
- both pupils one by one: with the chin they carry everything that follows, so read them off a close crop, to the pixel

`picture colors photo.png x,y x,y` gives exact colours. Take them in the flat lit part, not in shadow, on lines or on lights. The head should be 100 pixels high or more; ask for a larger picture if it is smaller.

## 3 Face

```bash
picture face photo.png --who woman --eyes 389,318 518,318 --chin 455,462 --hair 430,140 600,250 --out face.sculta --show face.png
```

`--who` is the base nearest in sex and age: `girl` and `boy` are teenagers, `woman` and `man` grown-ups. It reads the shape and size of the eyes, irises with their colours, lashes, brows, nose, mouth and jaw, skin, painted lips, and marks such as moles, freckles, scars, a star on the cheek or a beard, and writes them as our own parts, within what makes a good face. It also prints how far the head is turned and which `face=` the picture shows.

**Open `face.png`.** Left the picture, right over it what was found: lids in red, irises in violet, lashes in blue, brows in orange, jaw and mouth in green. Correct and run again:

| In `face.png` | Do |
| --- | --- |
| Everything lies a little off | the pupils in `--eyes` and the tip in `--chin` once more, from a closer crop |
| A brow is missing or lies on hair | `--brow` with three places along it, from the nose outwards |
| The mouth is missing or wrong | `--mouth` with both corners |
| One eye is shut or hidden by hair | `--closed left`, `right` or `both`, as the viewer sees them |
| Hair, a hat or glasses count as part of the face | `--not x,y,w,h` round them, or one more `--hair` place |
| A line of the drawing became a mark | delete that `mark(...)` in the file, or `--marks none` |
| The head seems turned too far | `--turn` in degrees, positive to the viewer's right |

The file can be edited like any recipe: another word in `eyes("...")` keeps the measures after it. Judge it with the hair on, not bald.

## 4 Hair

Do not look for a similar style: make the hair of the picture. `picture hair` finds it, reads which way it runs and writes every lock as a round 3D strand on the head, with bones that swing. The head may be turned up to about 40 degrees.

```bash
picture hair photo.png --eyes 389,318 518,318 --chin 455,462 --face face.sculta \
  --hair 430,140 600,250 380,430 400,185 --out hair.sculta --show hair.png
```

1. `--face` takes the turn of the head and the height of the eyes from the face. `--hair` are places on the hair, one in every tone it has: in the light, in shadow, on a highlight, on the far side, on a piece that hangs apart. Check them with `picture colors`; one that lies on skin spoils the result, and the tool warns of it.
2. **Open `hair.png`.** The red outline has to hold all of the hair and nothing else, with lines that run as the hair does. Until it does, correct and run again:

| In `hair.png` | Do |
| --- | --- |
| Someone else stands beside the character | `--box x,y,w,h` round this one |
| Clothes, a hat, a clip or skin inside the outline | `--not x,y` right on them, once for every tone |
| A brow or a beard of the same colour | `--erase x,y,w,h` round it |
| Hair is missing | one more `--hair` place on it |
| Tied tails, pigtails | `--tail tie way tip` for each, on its middle; three to five places |
| All lines meet in the wrong place | `--part x,y` where the hair parts |
| Wavy or curly hair | `--wave 0.5` to `1`, `--curls 0.5` to `1` |
| Long hair ends too high or too low on the body | `--shoulders x,y x,y`, the joints where the arms begin |
| The back is longer or shorter than what shows | `--back`: 0.45 short, 0.75 bob, 1.6 shoulder blades, 2.5 waist |

3. Hair that fades from one colour to the next comes with `dye(...)` rows by itself, if there is a `--hair` place in every colour. The command prints how far the head is turned: use that number for `picture compare --turn`.
4. Look at the model from the front, the side and behind. The back and the hidden side are made up in the same spirit; say so. A single lock is changed in `hair.sculta`: `strand(points=[(x,y,half width),...])` runs from the root to the tip.

Braids, buns and shorn sides are styles, not strands: take `tails()`, `braids()` or the style word, and use `strand()` only for the fringe. [`examples/rudeus.sculta`](../examples/rudeus.sculta) has hair made this way.

## 5 Clothes

`picture clothes` measures cut and lengths, takes the exact colours, and copies what is drawn on the cloth: stripes, braces, a shape on the chest, a pattern all over. It writes `_clothes = [ ... ]`.

```bash
picture clothes photo.png --who woman --chin 638,266 --shoulders 504,347 782,347 --belt 660,704 \
  --crotch 652,817 --sole 652,1842 --top top --bottom pants \
  --arm 504,356 509,651 486,973 --leg 700,834 735,1250 712,1740 --feet 599,1798 --shoes loafers
```

1. Read the places off `picture look` with close crops. They are joints and landmarks of the **body**: `--shoulders` where the arms begin, `--belt` the middle of the upper edge of trousers or skirt (of a dress, the waist), `--crotch`, `--knee`, `--sole` as far as the picture shows them. The better they sit, the better everything fits.
2. `--top`: `top` (no collar, any neckline), `dress`, `shirt`, `tshirt`, `sweater`, `hoodie`, `blazer`, `sailor`. `--bottom`: `pants`, `shorts`, `skirt` (smooth), `pleated`; none with a dress.
3. Give what shows: `--arm` shoulder, elbow, wrist for the length of the sleeves (or `--sleeves none`, `0.32`, `long`); `--hem` both ends of the hem of a skirt or dress; `--leg` hip, knee, ankle down the middle of one leg, for socks and the width of trousers; `--feet` and `--shoes`; `--trim` a place on the collar; `--neckwear bow x,y`.
4. **Open `clothes.png`.** Left the picture with the lines that were read: neckline in red, trunk in green, landmarks in blue. Right the cloth laid flat with everything it will carry. Correct until both are right:

| In `clothes.png` | Do |
| --- | --- |
| Skin, hands or a bag copied onto the cloth | `--skip x,y,w,h` round them, `--skin x,y` on a tone of skin that was missed |
| Hair copied onto the cloth | `--hair x,y` on it |
| Part of the cloth is missing, or taken for skin | `--cloth x,y` on it |
| Folds or shade copied as a pattern | `--colors 2`, or `--plain top`, `bottom` or `all` |
| The neckline is wrong | change `neckline=` in the file: a word, or places `(share of the way to the shoulder, height)` |
| Someone else stands beside the character | `--box x,y,w,h` round this one |

5. The file can be edited like any recipe; `anime parts` lists the keys. The back is made up: a pattern all over goes on behind, a picture on the chest does not.

The tool measures the garment underneath. **What is worn over it, sewn on it or beside it you see yourself and add by name**, with colours from `picture colors`:

| You see | Write |
| --- | --- |
| What it is made of, when the picture is a photo or shows the weave | `picture cloth PICTURE x,y --wear skirt` on a flat, evenly lit spot, then `fabric=` with what it names; below 45 % trust your eyes: shine, folds and how it hangs |
| Puffed or full sleeves | the same garment again with `sleeves="puff"` or `puff=0.4` to `1.6` |
| A ruffle at the hem, a tiered skirt, frills at neck, cuffs or down the front | `wear("ruffles", at="hem|tiers|neck|cuffs|front", color=, size=)`; it hangs below the hem, so shorten the skirt by as much |
| A sash or a wide belt with a bow, a bow on the chest or the skirt | `wear("sash", at="back|side|front|plain")`, `wear("ribbon", at="chest|waist|back|hem")` |
| Rows of buttons, pockets | `wear("buttons", at="front|double")`, `wear("pockets", at="hips|chest")` |
| Flowers, dots, checks, stripes all over | `pattern="flowers|dots|gingham|plaid|stripes|argyle|stars|hearts", ink=` on the garment, with `--plain all` |
| An open jacket, a cardigan, a waistcoat, a cape, an apron | `wear("jacket", kind="bomber|varsity|denim")`, `wear("cardigan|vest|cape|apron")` |
| Kimono, yukata, shrine maiden | `wear("kimono", trim=, puff=)`, then `wear("skirt", hem=0.09)` for the wide red skirt; leave `picture clothes` out |
| Hat, headband, headphones, hair flower, hairpins | `wear("hat", kind=)`, `wear("headband", kind=)`, `wear("headphones|flower|hairpins")` |
| Pointed ears of an elf | `head(elf=1)` |
| Animal ears, horns, halo, wings, tail | `wear("ears|horns|wings|tail", kind=)`, `wear("halo")` |
| Gloves, choker, necklace, earrings, glasses, eyepatch | the same words |

Only what is none of these, such as armour or a bag, is a `prop()` from simple solids.

## 6 Join, compare and correct

```bash
cat hair.sculta face.sculta clothes.sculta > hero.sculta
echo 'hero = character("woman", _hair + _face + _clothes + [wear("sash", color="#f2c676")], pose="stand", face="smile")' >> hero.sculta
```

Hair before face: `hair()` gives brows and lashes its own colour. Use the `face=` that `picture face` named, and `pose="stand"`, while you compare.

```bash
picture compare photo.png hero.sculta --eyes 452,318 --chin 455,462 --turn -20 --crop 200,40,480,560
```

Picture, model, and both mixed, at the same scale. In the mixed picture everything that is right falls together; what shows twice is wrong. Correct in this order, one or two things a round:

1. outline of the hair and height of its top (`volume=`), 2. eyes, then brows, mouth and jaw, 3. length of neck, body and legs (`body(neck=, legs=, heads=)`), 4. clothes: hems, collar, width, colours, 5. ribbons, hats and other signs.

A step of 0.05 to 0.10 shows. Stop when a round no longer changes what one sees; three to five are usual. Finish with `anime make hero.sculta` and look at the sides and the back as well, which the picture did not check.

## 7 What cannot be matched

Garments the engine does not have, such as armour, are built as `prop()` from simple solids, or left out. Say which. Fine lace, writing and small logos come out as simple patches of colour. Eyes and mouths larger or odder than any of a finished character take the nearest good measure. Of a real person the result is a stylised character in their colours and clothes, not a likeness; keep it kind.
