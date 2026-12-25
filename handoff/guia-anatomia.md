# Construction guide (long form)

Frame, labels and models: see the head of notes_raw.md. [M] measured on professional VRoid/VRM models, [S] web source (read through search extracts), [E] my estimate.

## A. Jaw

Diagnosis [M]. In front view old jaw and professional jaws have the same outline (half width .18-.195 at y=.10). The difference is WHERE in depth that width sits.
| y | widest at z, pro | widest at z, old | half width at z=-.14, pro female / male | old |
|---|---|---|---|---|
| .07 | -.08..-.12 | -.02 | .130-.139 / .116-.132 | .045 |
| .10 | -.10..-.17 | -.04 | .185-.193 / .153-.175 | .088 |
| .14 | -.15..-.21 | -.10 | .231-.241 / .195-.216 | .162 |
The old head pulled the front outline out at the front and left nothing behind it. Arc System Works names this very mistake: cheek contour, front outline and jaw line are three different lines; the front outline lies in front of the jaw line, the cheek has an edge loop of its own [S].

Jaw ridge (x, y, z), measured:
| female base | male base | male, sharp (sample C) |
|---|---|---|
| .000 .004 .035 | .000 .003 .024 | .000 .004 .017 |
| .049 .025 .022 | .047 .020 .015 | .042 .022 -.003 |
| .092 .044 -.001 | .078 .034 -.025 | .075 .044 -.029 |
| .119 .057 -.019 | .097 .046 -.044 | .090 .052 -.053 |
| .138 .065 -.044 | .104 .048 -.073 | .088 .048 -.086 |
| .158 .075 -.069 | .120 .059 -.091 | .103 .059 -.101 |
| .165 .079 -.100 | .124 .062 -.115 | .104 .060 -.122 |
| .175 .087 -.129 | .143 .075 -.135 | .111 .066 -.141 |
| .202 .108 -.160 | .165 .092 -.160 | .131 .082 -.160 |
| .215 .124 -.198 | .173 .102 -.191 | .141 .100 -.211 |
| .226 .144 -.242 | .183 .125 -.226 | .211 .157 -.240 |
| .267 .188 -.280 | ~.25 .19 -.28 | .241 .203 -.280 |
| ear: ~.255 .205 -.325 [E] | ~.30 .27 -.325 [E] | ~.31 .28 -.32 |

Rules
1. Seen from the side the slope must never flatten toward the ear. Female base: 19-22 deg to z=-.16, 24 deg to z=-.24, 36 deg to the lobe (sample A: 43). Male base: 23-27 deg to z=-.23, then 50-60 deg: that break is the gonion. Old head: 47 deg just behind the chin, falling to 5 deg at z=-.20. Working tree: 37 deg falling to 7.
2. Gonion: y .15-.17, that is at the height of the mouth (mouth line .134-.157 [M]; web tutorials also put the crossing at mouth height [S]); .28-.30 behind the chin tip; .06-.09 in front of the lobe. Male: a corner with a radius of about .04; female: a bend with a radius of .10-.12 [E].
3. Underside: from the chin tip (z .035) it runs back almost level: y .001 at z=0, .011 at -.04, .021 at -.08, .026 at -.10, throat corner at z -.15..-.18 (female base), -.22..-.24 (stable samples), y ~.045 [M]. So there is .19-.27 of floor behind the chin. In cross section the floor is a shallow boat: middle .05 lower than the ridge at z=-.10.
4. The skull must come down behind the ear to the neck: back z at y=0/.1/.2/.3/.4: female -.47/-.50/-.58/-.67/-.73; male -.48/-.48/-.50/-.59/-.66 [M]. No horizontal rim round the head.
5. Chin: tip z .03-.04 female, .017-.024 male. Male chin front is vertical from y=.01 to .06 and lies .06 behind the lower lip; female slopes evenly.
6. Cheek: fullest at y .21-.23, z at x=.18 is .048 (female). Eye level falls back to .034, brow comes out to .057. Old head: .039 / .034 / .039, almost flat.

Far contour at 45 deg (distance outside the chin tip) [M]
| y | female pro | male pro | old girl | old man |
|---|---|---|---|---|
| .04 | .04-.05 | .044 | .074 | .076 |
| .08 | .067-.085 | .068 | .100 | .105 |
| .14 | .107-.128 | .109 | .132 | .135 |
| .20 | .136-.156 | .145 | .158 | .158 |
| .28 (cheek) | .149-.165 | .163-.167 | .175 | .172 |
| .33-.36 (dip) | .144-.168 | .166-.174 | .178 | .175 |
| .60 (brow, forehead) | .182-.195 | .190-.197 | .195 | .191 |
The lower part must taper more: chin to mouth corner straight or slightly hollow, then cheek, then a plateau or a dip of .003-.005 at eye height, then .025-.035 out to the brow.

Near side at 45 deg: height of the jaw edge at screen distance d behind the chin tip [M]
| d | .10 | .18 | .22 | .26 | .30 | .34 | .38 | .42 |
|---|---|---|---|---|---|---|---|---|
| pro female | .025 | .055 | .073 | .094 | .115 | .139 | .167 | .200 |
| pro male | .027 | .061 | .082 | .102 | .130 | .168 | .223 | .265 |
| old girl | .042 | .091 | .126 | .127 | .127 | .129 | .157 | .167 |
A test can assert this table within +-.015.

Working tree check. head.rs as I read it (uncommitted edits): loops 4 and FALL_JAW already bring the RMS distance to the female base from the front half to .016 (sample A .008). What is left: ridge z=-.10 y .106 (pro .079), z=-.143 y .133 (pro .098), z=-.207 y .158 (pro .128), z=-.325 y .172 (pro ~.205). It still climbs early and flattens at the ear. A least-squares fit in the same table format gave, for the two female and two male models:
- loop 4 climb 1.55-2.2 instead of 1.42 (more is better for the look; ys .20 female, .25 male instead of .172 [E]);
- FALL_JAW 0, .14:.04, .28:.115, .42:.185, .56:.25, .70:.34, .82:.51, .91:.69, .97:.89, 1:1;
- loop 5 climb 2.5-3.3, loop 6 climb 3-5, w +.01..+.025 on loops 5-6 (fuller cheek behind the mouth).
A power law in s cannot bend the right way close to the ear; a table for y along the jaw loop (as FALL_JAW is for z) can: share of side height at s 0/.19/.36/.54/.65/.69/.79/.84/.89/1 = 0/.10/.20/.30/.37/.41/.52/.60/.70/1 [E from the female ridge].
RAW fits crease at loops 8-9 (img/fit_wip_female_male.png), so blend by hand.

## B. Eyes [M]
| model | opening w x h | iris w | inner gap | centre x | centre y | face width at eye | w / face width |
|---|---|---|---|---|---|---|---|
| female base | .153 x .106 | .097 | .222 | .188 | .376 | .69 | .22 |
| sample A (girl) | .144 x .102 | .096 | .205 | .175 | .380 | .66 | .22 |
| sample B (girl) | .156 x .101 | .100 | .202 | .179 | .373 | .66 | .24 |
| Shino (teen) | .152 x .109 | .103 | .220 | .186 | .381 | .69 | .22 |
| Vivi (childlike) | .160 x .144 | .118 | .227 | .193 | .362 | .69 | .23 |
| male base | .146 x .083 | .086 | .213 | .180 | .408 | .65 | .22 |
| sample C (man) | .159 x .063 | .091 | .204 | .180 | .410 | .65 | .24 |
| Sakurada (boy) | .146 x .089 | .100 | .214 | .180 | .414 | - | - |
| old girl | .173 x .123 | .107 | .182 | .177 | .386 | .67 | .26 |
| old woman / man | .169 x .107 / .162 x .090 | .104 / .100 | .183 / .187 | .176 / .175 | .390 / .396 | | |
Old girl: 1.4x the area of the normal girls and the gap is only one eye width; pros keep 1.3-1.45 eye widths between the eyes. The drawn lashes add .02-.06 at the outer side and .03-.04 on top in every model, so the lash block counts toward "big eyes".
Web: gap of one eye width is the common rule [S]; claimed widths range from 1/5 to 1/3 of the head, no source had a number for restrained styles.

Targets [E]: girl .148 x .094, woman .142 x .082, boy .142 x .078, man .138 x .062, child .155 x .125. Iris width .090/.086/.084/.080, upper lid cuts 10-20 % of the iris, lower lid touches it. Gap .205-.215, so centre x about .178 (working tree: .169, gap .186). Centre y .378/.388/.398/.405. Lash block at most 1.35 x opening width, 1.35 x opening height.
Depth: inner corner z .017-.041, outer corner .052-.066 behind it (.35-.42 of the opening width). Old: .081 (.46), which starves the far eye. Far/near width at 45 deg: pro .39-.48, old .37. Eye plane .013-.018 behind the cheek (x=.18, y=.22) and .020-.024 behind the brow (y=.52). Only the outer corner goes back, not the whole eye; step between inner corner and glabella decides how deep-set it looks [S, Arc System Works].

## C. Bodies (share of height to the crown)
Measured bases
| | female base | male base | old woman | old man |
|---|---|---|---|---|
| shoulders over the arms | .179 | .215 | .156 | .191 |
| ribcage width at .75 | .149 | .173 | .130 | .163 |
| waist width (height) | .112 (.6625) | .129 (.6625) | .111 (.675) | .144 (.675) |
| hip width (height) | .194 (.50) | .178 (.48) | .174 (.52) | .175 (.46) |
| hip / waist | 1.73 | 1.38 | 1.57 | 1.22 |
| depth at chest | .119 (.735) | .104 (.7375) | .085 | .100 |
| depth at waist | .087 | .094 | .076 | .087 |
| front, apex / centre / underbust | .080 / .068 / .071 | flat .057 | .058 | .060 |
| back: shoulder blade / small of back / seat | -.047 / -.016 / -.057 | -.052 / -.032 / -.053 | -.038 / -.017 / -.053 | |
| neck width | .042 | .053 | .044 | .055 |
| upper arm / forearm / wrist | .041 / .037 / .029 | .045 / .043 / .030 | .036 / .032 / .024 | .044 / .039 / .030 |
| mid thigh / calf / ankle (w x d) | .073x.085 / .053x.066 / .031x.042 | .072x.085 / .064x.072 / .033x.044 | .074x.079 / .047x.058 / .032x.043 | |
| hand / foot length | .096 / .130 | .096 / .145 | .105 / - | .118 / - |
Neck leans forward 7-9 deg (neck bone to head bone) in four models; old 2 deg [M].
Bust: apex height .7275-.735, x .035-.039 from the middle, i.e. about .75 hh below the chin [M]. Under clothes: Shino's knitted vest apex .080, waist .066; adult blouse (Victoria) apex .087, underbust .073 [M].
Same knitted vest on a girl and a boy [M]: front at x=.035 .080 vs .058; width at bust .151 vs .137; at hem .19 vs .163. That alone separates the sexes.

Targets [E, from the bases]
| | girl (modest) | woman | boy | man |
|---|---|---|---|---|
| shoulders | .174 | .178 | .198 | .222 |
| ribcage | .143 | .147 | .158 | .178 |
| waist / height | .114 / .665 | .110 / .665 | .128 / .655 | .134 / .65 |
| hips / height | .184 / .50 | .196 / .50 | .170 / .48 | .174 / .48 |
| apex over underbust | .007-.009 | .014-.016 | 0 | pectoral .003 |
| apex over breastbone | .008 | .014 | 0 | 0 |
| chest depth | .108 | .118 | .098 | .108 |
Build the bust as two shallow, wide mounds (half width .032, rising from .775, apex .73, ending .695, upper slope 2.5 x longer than the lower), merged in the middle under any cloth.

Cloth [M where numbers are given, else E]
- Cloth bridges between the two sides: at the apex height the middle is only .002-.003 behind the apexes (Shino .077 vs .080; in sample A's cardigan the middle is even .004 in front). Never let cloth follow the valley.
- Below the apex cloth hangs. Loose T-shirt: loses .007 over the next .14 (3 deg). Vest with ribbed hem: loses .014 to the waist, then comes out again over the hem (.066 -> .074).
- Sides: garment width at the waist stays 1.15-1.35 x the body's waist (vest .137 vs body .114-.119 at that height).
- Hem: vest .19 for the girl, wider than the bust; for the boy .163.
- Shadow: one soft crescent under the bust, at most .10 wide per side and .012 high, or a single tone from underbust to waist; two or three short tension folds from armpit to apex. No outline of the breast, no shine, no seam through the apex.
- Shirt: button line stays straight and pulls a little. Blazer: lapels bow outward .004-.006, closes at .66. Sailor: collar lies on top and hides the apex; scarf knot at .74. Hoodie: smallest signal, only fuller front and higher hem in front (+.006).
- Web advice: under soft cloth the bust looks more natural if it is not conspicuous; use a simpler shape than the body [S, signyamo.blog]; tension folds run between two points under tension [S].

## D. Hair
Measured on ten professional heads vs old heads
| | pro | old |
|---|---|---|
| where locks start on top: spread (sd) x / z | .04-.12 / .05-.15 | .011 / .010 |
| 10th to 90th percentile of lock width | .06-.35 (ratio 3.5-6 in the lively ones, 1.8 in the calm bob) | .05-.20 |
| above the skull at the crown | .036-.057 calm, .08-.17 lively | .033 girl, .064 man |
| side at y=.75 | .02-.06 calm, .09-.15 lively | .055 |
| angle of fringe tips, sd | 11-13 calm, 17-29 deg lively | 8-12; "messy" 9.7 |
| angle between neighbours, max | 33-97 deg | 19-38 |
Every old lock starts from the same point, like the segments of a pumpkin. That is why it reads as a cap.

General rules
1. Silhouette, then 3-5 big masses, then medium, then a few small ones [S: big to small, 3-5 clumps].
2. Sizes [E]: large .22-.35, medium .10-.17, small .03-.06 wide at the widest place; count 20/50/30 %; visible area 60/30/10 %. No two neighbours closer than 1 : 1.4 in width.
3. Fringe: at least 3 parts, 5 with small locks [S, VRoid tutorial]; 2-3 open triangles of forehead [S]. Place the largest gap off centre at x = +-.06-.10. Tip heights over a range of .12-.18.
4. Roots: whorl at z -.36 to -.42, x +-.03 for calm hair; for lively hair a parting line or a patch .15 x .25; seat every lock on it at its own place. Never one point.
5. Each lock: leaves the skull upward for .03-.05, rounds, falls; S-curve with two different radii; widest at 35-55 % of its length; tip closes over the last 25-35 %, turned 10-25 deg off its own axis.
6. Overlap neighbours 25-40 %; lift differs .008-.03; every 3rd-4th lock crosses the one beside it at 15-35 deg.
7. Rest and detail: leave the crown and one side quiet (no lines); put detail in fringe, temples and ends.
8. Inner layer: darker (x.6-.7), .02-.03 inside, 5-8 % shorter, visible between the tips and at the neck.
9. Flyaways: 3-6 thin (.012-.02) ones: one from the crown, two at the ears, one or two at the nape. Not evenly placed.
10. Highlight: broken band centred on y .80-.86, .08-.10 high, on fringe and one side only, ragged lower edge, interrupted at 2-3 locks [M: sample A .80-.88, B .72-.84]. Tint, not white: sample A base #291314, band #dfc5c2.
11. Gradient: base to y .7, then lighter and warmer toward the tip: sample A #291314 -> #3a2122 (.55) -> #6a4945 (.4) -> #8b6b67 (tip) [M].
12. Ink: hair line half of the body line or none. Sample A has no ink on hair, sample C .64 mm against 1.2 mm on body [M]. Line only where a lock really overlaps another, and at the silhouette.

Recipes [E, calibrated on the models named]
- Bob (sample A, Vivi): smooth dome, crown +.04; ends at y -.05, curve in 15-25 deg; outline widest (.47-.49) at y .10-.25, a bell, not a cylinder. 5 large side/back panels, fringe of 5 masses, tips .38-.49, leaning one way 12 deg. One temple lock tucked behind the ear, the other .10 longer and in front. Two hairs flick out at the hem.
- Short, male (sample C): crown +.06, front lifted .12; fringe 5-6 locks .10-.16 with 2 deep gaps to y .62, one lock crossing the nose bridge to y .33; ear half open; nape in thin (.03-.05) tips to y -.02; one long thin lock arcing over the crown.
- Long (twist): off-centre parting at x -.07; one great sweep .30-.65 wide to the other temple, 2 thin locks in the parting; back as ONE sheet of 6-8 panels with tone, not lines; opens from .38 at the ears to .50-.60 at the end; ends in 4-5 groups with lengths differing .15-.25; side locks in front of the shoulder.
- Hime (Shino): straight blunt fringe at y .49-.51, steps of .01-.02, one slit; a second blunt block at the cheek, y .28-.35, .07-.10 wide each side; behind it straight side locks to the chin or chest; back straight, blunt end within .04; almost no taper: cut ends. Source: fringe and sides cut level, sides at cheek to chin; do not split into many locks [S].
- Wavy: 7-9 large ropes, wavelength .35-.50, amplitude 0 at the ear growing to .05-.07; neighbours out of phase by 90-150 deg; twist so that light and dark sides alternate; width .60-.65 at y -.4; ends curl once, inward and outward in turn; airy side fringe.
- Spiky hero (Sakurada): crown +.17, front +.20 with one lock bending back over the parting; roots spread x .12 z .15; 10-12 large wedges .15-.27 at 4-5 levels, pointing out and back 20-60 deg, tips straight and sharp, back wedge reaches z -1.05; nape short and tight as contrast; fringe 7-9 wedges, one long between the eyes (y .33).
- Messy (Vita, male hair sample): crown +.12-.16, rounded, ball-like outline .57 wide at y .5; 25+ locks, tip angles sd 25 deg or more, a third of the tips turned up or outward; two locks crossing over the parting; long curved fringe over one brow; no wedge longer than .35.
- Ponytail: hair combed TO the tie: flow lines from hairline, temple and nape converge there, hugging the skull (+.02-.03), swelling .05 just in front of the tie. Tie at y .80-.88, z -.70 (lively) or y .55 (calm). Tail rises .06-.10 first, then falls in an S; .10 wide at the tie, .28-.34 at 40 %, thin at the end; 3 large + 3 small locks. Free: temple locks to y .10 of unequal length, 3-4 nape hairs, light side fringe.
- Twin tails (sample B): parting line down the back of the head, visible; tie at y .80-.86, x .36-.40; each tail springs out .15-.25 first and falls away from the body, belly .24-.30 wide at 45 %, end sweeping outward; left and right differ: 8-10 deg, 5 % in length. Fringe blunt or split, long temple locks to the chin.
- Low twin tails: tie at y .10-.18, behind the ear, z -.45; soft: hair sags .03 over the tie, covers half the ear; tails lie on the front of the shoulders, .18-.22 wide, loosely tapered; fringe parted 6:4; gentle.
- Buns (Vivi): balls of 3-4 wound locks, not smooth spheres: .17-.20 across, axis tilted 20-30 deg, sunk 15 % into the head, at y .92, x .28, z -.35; one end sticks out of each; two thin curved locks hang in front of the ears; nape combed up with visible flow.

## E. Lines and shading
- Neck darker than face, painted, right under the jaw, independent of light [M]: Shino chin #f7e2d1 -> neck #e8aa91, fading to #edc2b0 at y -.2; Vivi #f8e0cf -> #e7a990; sample B #cea794 -> #653730; sample A whole neck #fad2b2 against face #fef7e6. Old: neck and chin the same #ffeee3. This is the cheapest and strongest cue.
  Shape: follows the jaw edge, lower border at y -.10 to -.14 in front, rising toward the ear, slightly pointed in the middle [E].
- Face lit flat: sample A shade shift -1 on the skin (never in shade) [M]. Arc System Works turns the face normals forward and cleans shadows [S]; Genshin-style shaders use a painted threshold map for the face shadow [S, community breakdowns, not miHoYo].
- Jaw underside: always in shadow tone, normals of the floor pointing down, hard edge at the ridge (split normals) [E].
- Ink: body and face .75-1.2 mm (.003-.005 hh), dark red-brown (.27,.09,.13), not black; the face has its own width map [M]. Arc System Works varies the width by vertex colour and removes unwanted lines [S].
- Jaw line: full width from the ear to 60 % of the way to the chin, thinning to about half at the chin tip; none on the lips' middle; short line on the nose only [E].
- Far cheek: outline continuous from forehead to chin; no line inside.

## Sources
Arc System Works modelling tips: https://www.docswell.com/s/ASW_Academy/5D2VY6-GG-Modeling , https://www.slideshare.net/slideshow/guilty-gear-xrdtips-124324946/124324946 , English https://www.scribd.com/document/743898396/GGXrd-AnimeStyleModelTips-pptx
Articles about it: https://gamemakers.jp/article/2025_05_15_102922/ , https://gamemakers.jp/article/2025_05_22_103962/ , https://gamemakers.jp/article/2025_06_06_105722/
Toon lines: https://www.docswell.com/s/ASW_Academy/5LVY67-GG-Toonline-Eng ; GDC slides https://www.ggxrd.com/Motomura_Junya_GuiltyGearXrd.pdf
Topology: https://animecglab.com/en/4-categories-of-face-topology-in-anime-3d-model/
Sunken cheek from three-view drawings: https://note.com/shiranui_rinka/n/ne2a681707f8e
Jaw line crosses at mouth height: https://tutusia.com/how-to-draw-oblique-face , https://sanaimiyuki.com/kao-kaku2-naname-2927.html ; far contour dent and cheek: https://sunamerimeri.info/how-to-draw-face-angle/792 , https://atam-academy.com/blog/43364/ (the search extract did not tie each sentence to one page for certain)
Faces: https://www.clipstudio.net/oekaki/archives/176083 , https://ichi-up.net/2024_baesakuga_01 ; eyes https://www.clipstudio.net/oekaki/archives/151502
Bodies: https://www.clipstudio.net/oekaki/archives/152121 , https://www.clipstudio.net/oekaki/archives/152504 , https://online.xknowledge.co.jp/19426/ , https://zenn.dev/szgk/articles/b0d55c366236a8 , https://atam-academy.com/blog/30221/
Clothes: https://signyamo.blog/3d_costume/ , https://esinote.com/guide/body/wrinkles-of-clothes-2
Hair: https://shinrinmusic.com/vroid-hair-procedural/ , https://www.animeoutline.com/how-to-draw-messy-anime-hair/ , https://ichi-up.net/2024/38 , https://dic.pixiv.net/a/%E5%A7%AB%E3%82%AB%E3%83%83%E3%83%88 , https://www.clipstudio.net/oekaki/archives/152318 , https://jerwoodvisualarts.org/blog/how-to-draw-anime-male-hair/
Shading: https://github.com/NoiRC256/URPSimpleGenshinShaders , https://www.artstation.com/artwork/wJZ4Gg , https://scrapbox.io/p-hone/%E9%A0%AD%E9%83%A8%E3%81%AE%E8%90%BD%E3%81%A1%E5%BD%B1
Models: https://github.com/madjin/vrm-samples , https://github.com/vrm-c/vrm-specification/tree/master/samples , https://github.com/pixiv/three-vrm

## Not found
Official VRoid slider numbers; any published gonion coordinates for anime heads; numbers for "restrained" eye size; HoYoverse's own talk text; measured data for ponytail, low twin tails and wavy hair (no such model in the set); a primary source for bust projection in anime bodies; AIST tables could not be read by sex.
