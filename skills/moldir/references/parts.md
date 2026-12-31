# Parts: what to reach for

`anime parts` prints every part, word and key straight from the engine. This page says which one to choose.

Contents: [eyes](#eyes-shape-colour-and-brows-are-separate-layers) · [clothes](#clothes-in-layers) · [by hand](#by-hand-what-no-word-covers) · [measures](#what-professional-anime-figures-share) · [wishes](#which-key-for-which-wish) · [props](#props) · [mistakes](#mistakes-to-avoid)

Parts apply in order and a later one changes only the keys it names. A finished character can stand in place of the base, so an adjustment is one short line and everything else stays exactly as it was: `mio = character(mio, [eyes(gap=1.03), bangs(length=0.8)])`.

## Eyes: shape, colour and brows are separate layers

Choose each on its own; changing one never touches the others.

| Layer | Part | Families |
| --- | --- | --- |
| Face | `head("...")`, 12, on any base | finished heads: `soft` (if none is named) `plain sharp lively doll keen`, `little` (a child's, only for `"girl"` and `"boy"`); made of what sets those apart: `mature elegant feline merry gentle`. Each brings lashes and brows of its own; `eyes("...")`, `lashes("...")` and `brows("...")` replace them. `much=0..1.2` is how much of it |
| Everyday people | `head("...")`, 10, on any base | whole faces for ordinary people, with eyes, brows, nose and mouth of their own; say them first, what comes later has the last word: `quiet` (calm, small eyes), `kind` (soft, large eyes), `strong` (firm jaw), `broad` (wide, thick brows), `serious` (thin, heavy lids), `simple` (plain, almond eyes), `sunny` (goes with `mark("freckles")`), `poised` (grown-up; painted lips on a woman), `round` (full cheeks), `fine` (slanted eyes, small mouth) |
| Form of the face | `head("keen", chin=1.1, point=0.6, width=0.97, cheeks=1.05, jaw=1.1)` | small steps on top of any face. A grown man gets a longer chin and a stronger jaw. `tip=0..1` rounds off the tip of the chin alone (0.5 unless told; 0 is pointed), `point=` changes the whole line of the jaw |
| Shape of the lids, with lashes that suit it | `eyes("...")`, 41 | cute: `round doe child doll bambi idol magical fluffy`; soft: `gentle droopy sleepy smiling simple owl`; cool: `sharp stern blade regal block narrow sly`; feline: `cat fox upturned vixen serpent`; grown-up: `elegant siren phoenix languid lady glam diva smoky`; heroes: `hero hooded flat` |
| Other lashes on any shape | `lashes("...")`, 18 | thick `wedge heavy smoky bar`, winged `wing liner fang burst`, single `hairs glam feather split`, playful `cloud thorns crown`, least `line` |
| Colour | `iris("...")`, 40 | one tone `sky emerald amber ruby`, two tones `sunset ocean candy aurora forest`, special `galaxy flame white neon`; then `style=`, `pupil=`, `light=`, and `left="ruby"` for one odd eye |
| Hairstyle | `hair("...")`, 38 | loose `bob long hime wavy curly wolf`, short `short messy spiky undercut slick`, tied `ponytail twin_tails low_twin half_up buns braid twin_braids`; any tail plaited with `tails(braided=true)` |
| Medieval hair | `hair("...")`, 20 more | court `maiden princess florentine coazzone crespine`, braids `crown_braid long_braids temple_braids loop_braids ram_horns braided_bun`, north `valkyrie shieldmaiden viking suebian`, men `page bowl norman squire tonsure`; add `fillet=true` (metal band), `pearls=true`, or `braids("band")` over any style |
| Brows | `brows("...")`, 29 | with hairs `natural thick bushy fierce worried`; clean strokes `ribbon leaf bow comma bean slash corner slit` |

Every word is only a starting point: `eyes("siren", tilt=4, peak=0.3)`, `lashes(wing=1.4, lower=0)`, `brows("leaf", arch=0.8)`. Drawn shapes such as `siren` or `idol` carry a fold and lashes below the eye; the first nineteen keep the painted lashes of the head. Judge eyes with `--view face_side`, where their depth shows.

## Clothes in layers

Write them from the inside out; each line needs the one above it.

| Layer | Parts |
| --- | --- |
| 1 Garment | tops `shirt tshirt sweater hoodie blazer sailor`, `top` (no collar, `neckline=`), `dress`, `kimono`, medieval `tunic gown tabard`; below `skirt pants shorts`; `socks`, shoes `loafers sneakers boots sandals riding_boots`; for the beach see [its own table](#at-the-beach) |
| 2 Cloth | `pattern="stripes|dots|flowers|gingham|plaid|argyle|stars|hearts|hawaiian|palms|leaves|waves|fruits|tie_dye|strawberries|lemons|daisies|sakura|scales|leopard|bandana|sunset|rainbow|seeds"` in the colour `ink=`; own shapes with `print(...)`; `fabric="cotton|jersey|sweat|linen|denim|twill|wool|tweed|knit|corduroy|fleece|silk|satin|velvet|leather|suede|lycra|neoprene|terry|crochet"` for its threads, its shine, its weight and how it falls; without it a T-shirt is of jersey, a hoodie of sweat, a sweater knitted |
| 3 Sleeves | `sleeves="short|long|puff"`, `puff=0.4` to `1.6` for full ones |
| 4 Sewn on | `ruffles` (`at="hem|tiers|neck|cuffs|front"`), `sash`, `ribbon`, `buttons`, `pockets`; as many as you like, each with `color=`, `size=` |
| 5 Over it | `jacket` (`kind="bomber|varsity|denim"`), `cardigan`, `vest`, `apron`, `cape`, `coat` |
| 6 Neck | `bow tie scarf`, `choker` (`kind="plain|bell|bow|wide"`), `necklace` (`kind="pendant|pearls|lei|shells"`) |
| 7 Head | `hat` (`kind="cap|witch|beret|beanie|straw|top|crown|santa|sun|bucket|panama|visor|bandana|swim_cap|swim_hood"`), `headband` (`kind="plain|maid|flowers|bow"`), `headphones`, `flower`, `hairpins`, `hair_bow`, `glasses`, `eyepatch`, `earrings` |
| 8 Not of this world | `ears` (`kind="fox|cat|bunny|bear"`), `horns` (`kind="demon|oni|ram|dragon|unicorn"`), `halo`, `wings` (`kind="angel|bat|fairy"`), `tail` (`kind="cat|fox|devil|dragon"`), `gloves` (`height="wrist|elbow|long"`) |

### At the beach

Suits are cut from the skin of the figure and pulled over it like elastic cloth: they lie on what stands out and go straight across the rest. Each of these takes `color=`, `trim=`, `pattern=`, `ink=` and `fabric=`.

| For | Parts |
| --- | --- |
| Everybody | `camp_shirt` (`kind="open|closed"`, over a T-shirt), `beach_shirt` of linen, `tank`, `maxi_dress`, `kaftan`, `beach_robe`, `towel_poncho`, `pareo`, `trunks` (`kind="swim|board|retro"`), `shorts` (`kind="cutoff"`), `pants` (`kind="linen"`), `life_vest` over anything |
| Shoes | `flip_flops slides strap_sandals huaraches espadrilles water_shoes` |
| On the head and beside it | `hat` (`kind="sun|bucket|panama|visor|bandana|swim_cap|swim_hood"`), `sunglasses` (`kind="classic|round|heart|cat"`), `goggles`, `snorkel`, these three also `at="head"`; `necklace` (`kind="lei|shells"`), `bracelets`, `anklet`, `beach_bag`, `towel`, `waist_bag` |
| `"woman"` and `"man"` | `swimsuit` (`kind="deep|sport|halter|strapless|one_shoulder|skirted"`), `rash_guard` and `wetsuit` (`kind="long|short"`), `burkini`, `crochet_dress`, `pareo` with `kind="dress"` |
| `"man"` | `trunks` with `kind="brief|boxer|jammer"` |
| `"woman"`, above | `bikini_top` with `kind="triangle|string|wrap|bandeau|sport|flounce|tankini|high_neck|one_shoulder|cup|tie|cross_back|square|short_sleeve|long_sleeve|zip|off_shoulder|frill_straps|two_tier|peplum|gathered|big_bow|ring|fringe|sailor|buttons|one_frill|crochet"` |
| `"woman"`, below | `bikini_bottom` with `kind="classic|string|high|shorty|side_tie|skirt|bike|frill|wrap|rings|belted|ruched|drawstring|bow|fringe|tiers|pleated|sarong|runner"` |

```sculta
_sea = [wear("bikini_top", kind="ring", color="#23a8a2", trim="#ffca52", pattern="scales"), wear("bikini_bottom", kind="sarong", color="#23a8a2", trim="#ffca52", pattern="scales"), wear("slides"), wear("sunglasses", at="head")]
sea = character("woman", _sea, pose="hips", face="smile")
```

One or two pieces from the lower rows say more than five. Hats press the hair down, so tall styles such as `buns` or `ponytail` lose what makes them special: take loose or short hair. A small crown is `wear("hat", kind="crown", size=0.6)`.

Looks that work: maid `dress` (`sleeves="puff"`) + `ruffles` + `apron` + `headband` maid; witch `dress` (`puff=0.8`) + `cape` + `hat` witch; shrine maiden `kimono` in white + `skirt` in red with `hem=0.09`; idol `dress` + `ruffles` tiers + `sash` + small crown; street `tshirt` + `jacket` + `shorts` + `headphones`; butler `shirt` + `tie` + `vest` + `pants` + `gloves`; knight errant `tunic` + `cape` + `riding_boots` + a sword.

## How it falls and how it fits

Cloth falls in every picture as its fabric does: silk lays itself in many small waves, denim in few hard ones, leather hardly at all. Skirts hang straight down from the hips; `flare=` makes them wider, and what is wider lies in waves. `fit=` below 1 is worn tight.

`photo(look="tension")` paints blue what is slack, green what fits and red what is tight, and the line about the character says it in words: `top=cotton 130g/m2 tight at the elbow (40N/m, drawn 8% round 6% along) 8mm off the skin`. Use it when a pose or a tight cut looks wrong, then take `fit=`, `hem=` or the fabric back.

What a garment in a picture is made of: `picture cloth PICTURE x,y --wear skirt` names the three likeliest fabrics and how sure it is. From close by it is right about denim, leather and knitwear most of the time and about fine plain cloth seldom; in drawings no threads show, so it goes by the garment.

## By hand: what no word covers

A word first, then these for what makes the character unlike any other. `examples/nova.sculta` uses most of them.

| Wish | Parts |
| --- | --- |
| Locks of one's own, in another colour | `strands("side", from=52, to=74, count=2, length=1.15, start=0.3, lift=0.085, layer=2, color="#4fd8c4", mirror=true)`; zones `fringe side back crown`. A bigger `lift` keeps them over the style, `layer=2` on top |
| Hair made from nothing | `hair("bare")`, then groups for back, sides, fringe and crown, in this order. Two or three groups for each zone with other `length`, `seed` and `uneven` look better than one with many locks |
| One lock where it should be | `strand("free", points="x,y,z,half width ...")` from root to tip, in head heights from the chin; `section=`, `twist=`, `end=` for its form |
| Hair that moves more or less | `swing("tails", stiff=0.6, gravity=0.4)`; `zone="still"` in a strand fixes it to the head |
| A logo, stripes, stains on cloth | `layer("top", name="badge")`, then `sticker("bolt", near=(0.06,-0.4,1.2), size=0.07)`: a point in metres beside the figure with its arms out, from where it is thrown straight on the cloth. For 1.6 m: over the heart as here, back (0,0.4,1.2), front of a skirt (0,-0.4,0.82), left sleeve from above (0.35,0,1.7). A line: `brush(near=[(-0.2,-0.4,0.8),(0.2,-0.4,0.8)], size=0.015, color="#f2c14e")`. A stripe round a top: `brush(points="0,0.62 0.25,0.62 0.5,0.62 0.75,0.62 1,0.62", size=0.02)` |
| The person's own picture on it | `sticker(image="logo.png", near=, size=)`, a PNG beside the recipe |
| A piece in other colours, all of it | `tone("hair", hue=40)`, `tone("clothes", sat=0.7)`, `tone("skirt", color="#305080", mix=0.6)` |
| Softer, darker or no line, light along the edge | `toon("all", line=0.6)`, `toon("skin", soft=0.4)`, `toon("hair", rim=0.4, rim_color="#7fd9ff")`, `toon("iris", glow=0.5)` |
| A face no word has | `expression("nova", joy=0.2, smile=1.2, mouth=0.35, wink=1)`, then `face="nova"`; mixed ones are `face="happy:0.5 aa:0.3"` |
| Another pose | the nearest `pose=`, then `joint("head", z=8)` or `reach("hand_l", at=(0.2,-0.25,1.3))`, metres, `-y` in front |
| An accessory elsewhere | `wear("glasses", move=(0,-0.012,0.098), turn=(-24,0,0))` is up in the hair; `bone="leftHand"` fixes it to another bone |
| Light and background of the picture | `photo(light="sunset")`: `studio soft sun sunset window night stage noir`, each with a wall of its own; by hand `photo(background="#dff5f2 #8fb4e8", light=(35,30), bloom=0.3)`; `shadow=`, `skin=`, `shine=`, `rim=`, `relief=` make shadows, light in the skin, gloss, light along the edge and threads stronger or weaker; `look="flat"` is two plain tones |
| Cloth in the wind, more or fewer folds | `drape(wind=(6,2,1))`, `drape(folds=1.6)`, `drape("fine")` for a close look; clothes fall, fold and lie on the body by themselves |
| A program that takes only old or light files | `file(version="0.0", atlas=2048, hair=0.5, bones=40)`; `maps=false` leaves out the normal, height and occlusion maps of the clothes, `swing=false` the bones of short skirts and capes; `file(title=, author=, trade="personal", credit=true)` for the terms |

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
| Younger, cuter | `body(heads=6.2)`, `head("doll", blush=0.55)`, `eyes("round")` |
| Older, cooler | base `"woman"` or `"man"`, `head("mature")` or `head("elegant")`, `eyes("sharp")`, `eyes("siren")` or `eyes("blade")` |
| Dreamy or magical eyes | `iris("galaxy", light="sparkle")`, `eyes("magical")` |
| Cat or monster eyes | `iris("amber", pupil="slit")`, `eyes("vixen")` or `eyes("serpent")` |
| Make-up | `eyes("diva", shadow="#b0708a")`, `lashes("glam")`, `mouth(lips="#c8505a")` |
| An elf | `head(elf=1)`, up to 1.5 for long ears that show through loose hair |
| Moles, freckles, scars, a beard, face paint | `mark("mole")`, `mark("freckles")`, `mark("scar")`, `mark("beard")`, `mark("star", color="#f0c550")`; `x=`, `y=`, `size=`, `both=true` |
| Hair in several colours | `hair(tips=)` for a soft second one, `dye(y=0.2, color="#4fc6d8")` for a clear change from that height down |
| Another expression | `face=` (one of its own: `expression`, [by hand](#by-hand-what-no-word-covers)): `calm smile happy laugh grin wink smug relaxed angry sad surprised shy pout ...`; the `.vrm` holds all of them, the five vowels and 52 movements for face tracking |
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
| Swimsuit with a window, diver | `wear("swimsuit", color=, pattern="window")` for `"woman"` and `"man"`, with `tan_lines("bikini", color="#f9dab5")` for the skin that saw no sun, `wear("choker", kind="wide")`, `wear("rubber_boots")` |
| Another cut of the swimsuit | `wear("swimsuit", neck=0.4, back=0.5, straps=1.3, legs=0.3, window_width=0.8, window_height=0.7, window_drop=0.5, seam=1.5, trim="#ffffff")`; every measure ends where the suit would stop covering. With a page: [`extras/swimsuit-editor`](../../../extras/swimsuit-editor/README.md) |
| A pose of its own | `pose="t; leftUpperArm 0 0 -70; leftLowerArm 0 -20 0"`: a ready pose, then bones with degrees about X, Y and Z |
| A measure seems to stop | It does: every one is kept within what finished characters have, and several extreme ones at once are eased, so no face or body comes out odd |
| Top without a collar, tank top | `wear("top", neckline="scoop|v|boat|square|sweetheart|straps|crew")`, `sleeves="none"`, `"short"`, `"long"` or a share of the arm |
| Dress | `wear("dress", neckline="v", sleeves="none", hem=0.36, flare=1.2)`, `pleats=true` for a pleated one; smooth skirt alone: `wear("skirt", pleats=false)` |
| Stripe, braces, a sign on the chest | `print("top", points=[(degrees round, height), ...], color=)`, also `"sleeves"` and `"bottom"`; heights: chest 0.84, waist 0.72, knee 0.37 |
| Shirt worn loose | `wear("shirt", hem=0.70)` |
| A strand of its own | `lock(angle=35, length=0.8, width=0.03, sweep=8, lift=0.03)` |
| Looser clothes | `wear("hoodie", fit=1.3)` |
| Long coat, traveller, mage | `wear("tunic")`, `wear("coat", pattern="flap")`, `wear("belt")`, `wear("boots", height="knee")` |
| Same style, another person | another `head("...")`, `hair(seed=)`, `eyes(gap=, tilt=)` |

## Props

Model them around their own origin with ordinary parts and `mat()` colours, keep them private with a leading `_`, and add `prop("hand_r", _sword)`. Places: `head` (crown), `face` (between the eyes), `chest`, `back`, `hips`, `hand_l`, `hand_r`. In a hand `-Y` points forward out of the fist and `X` runs along the arm; the fingers close by themselves in pictures. For a 1.6 m person: head about 0.24 high, palm 0.06, sword 0.85, backpack 0.26 x 0.13 x 0.36.

## Mistakes to avoid

- `character(...) | move(...)`, `| mat(...)` or a boolean leaves a plain mesh without rig. Use `at=`, `rot=` and the parts.
- Do not judge a character by `WT` or lint: it is skin and cloth, not a solid. Judge the picture.
- Two characters with the same base and only other colours are the same person. Give them another face, and change brows, nose and mouth a little too: `head("sharp", width=0.97, chin=1.1)`, `eyes("regal")`, `brows("wistful")`, `mouth(width=0.85)`.
- Look at the head at 45 degrees and from behind, not only from the front.
- Do not name every key. Values you did not choose on purpose make characters look random.
- It draws stylised people in the garments listed. Armour and robots need props or are outside what it does.
