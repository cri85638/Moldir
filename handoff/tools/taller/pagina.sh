#!/usr/bin/env bash
# pagina.sh  -> compila el motor para el navegador deprisa (perfil ci) y monta la página de prueba en __S__/e/editor.html
# pagina.sh solo  -> monta la página con el motor que ya está en __S__/e/engine.wasm
S=__S__; R=__REPO__; cd "$R" && mkdir -p "$S/e" && set -e
if [ "$1" != solo ]; then
  RUSTFLAGS="-C target-feature=+simd128" cargo build --profile ci --target wasm32-unknown-unknown -p sculta-wasm 2>&1 | grep -E "^(error|warning)" -A9 || true
  cp target/wasm32-unknown-unknown/ci/sculta_wasm.wasm "$S/e/engine.wasm"
  cargo run -q --profile ci -p sculta-anime --example measures > "$S/e/measures.json"
fi
MEASURES="$S/e/measures.json" EDITOR_DEPS="$S/deps" node extras/anime-editor/build.mjs "$S/e/editor.html" "$S/e/engine.wasm"
