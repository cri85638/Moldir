# Character editor

One HTML file that runs Sculta's engine in the browser: a tab per part, sliders that act at once, moves such as turning, jumping or wind to see the hair swing, a `.vrm` download and a button that copies the recipe as a `character(...)` call. The page is in Spanish. It needs no server or network once built.

```bash
npm run build:wasm
mkdir -p /tmp/editor-deps && npm --prefix /tmp/editor-deps i three@0.170 @pixiv/three-vrm@3 esbuild
EDITOR_DEPS=/tmp/editor-deps node extras/anime-editor/build.mjs editor.html
```

`cast.json` holds the examples. The starting values of every slider come from the engine itself (`cargo run -p sculta-anime --example measures`).
