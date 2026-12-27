# Swimsuit editor

One HTML file that shows [`caro.sculta`](../../examples/anime/caro.sculta) and changes the parts of her swimsuit: neckline, back, straps, window, leg openings, seam and colours. A change takes a few seconds; the result can be downloaded as `.vrm` or copied as a line for the end of the recipe. The page is in Spanish and needs no server or network once built.

```bash
npm run build:wasm
mkdir -p /tmp/editor-deps && npm --prefix /tmp/editor-deps i three@0.170 @pixiv/three-vrm@3 esbuild
EDITOR_DEPS=/tmp/editor-deps node extras/swimsuit-editor/build.mjs editor.html
```

The ends of the sliders are those of the engine (`SwimCut::ENDS` in `crates/sculta-anime/src/cloth/swim.rs`): the suit covers bust, seat and crotch at every setting. `poses.json` holds the two poses of the page in degrees about X, Y and Z.
