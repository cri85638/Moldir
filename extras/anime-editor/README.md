# Character editor

One HTML file that runs Sculta's engine in the browser: a tab per part, sliders that act at once and end where a character stops looking good, clothes of grown-ups that come off and on over a whole body, moves such as turning, running or wind to see the springs at work, shaking the figure by hand, the whole skeleton drawn over the figure with every bone, finger and toe to pick and turn (`bones.js`), ready poses and shapes of the hands, a `.vrm` download and a button that copies the recipe as a `character(...)` call. The page is in Spanish. It needs no server or network once built.

```bash
npm run build:wasm
mkdir -p /tmp/editor-deps && npm --prefix /tmp/editor-deps i three@0.170 @pixiv/three-vrm@3 esbuild
EDITOR_DEPS=/tmp/editor-deps node extras/anime-editor/build.mjs editor.html
```

`cast.json` holds the examples. The starting values and the ends of every slider come from the engine itself (`cargo run -p sculta-anime --example measures`).

`solid.js` keeps hands, fingers, arms, legs and trunk out of each other in every pose and move. It measures the figure as it is dressed when it is loaded and works on the page only: a `.vrm` does not carry it. `cloth.js` moves the clothes: every garment is a net of points that the body carries along but does not hold, so it lags, swings and lies on raised legs; lapels, flaps and buttons ride on it. Clothes also give way to hands and forearms, sleeves lie on the trunk, limbs that fold or cross flatten the cloth between them, and hair keeps off face, neck and trunk as they were measured. When a machine is too slow for it the clothes go with the body again. `shy.js` is the move «Vergüenza», whose parts all follow their goals like weights on springs, with what is drawn on the face while it lasts (blood in the cheeks, steam, strokes of fright, brows over the fringe), `dance.js` the recorded dance.
