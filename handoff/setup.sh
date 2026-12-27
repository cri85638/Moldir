#!/bin/bash
# bash handoff/setup.sh CARPETA_TEMPORAL   Reinstala el banco de renders y medidas fuera del repo.
set -e
[ -n "$1" ] || { echo "uso: bash handoff/setup.sh CARPETA_TEMPORAL"; exit 1; }
here=$(cd "$(dirname "$0")" && pwd); repo=$(dirname "$here")
mkdir -p "$1/dump" "$1/deps" "$1/e"; S=$(cd "$1" && pwd)
cp -r "$here/tools" "$here/lab" "$here/fino3" "$here/lineup.sculta" "$S/"
cp "$here"/data/* "$S/"
grep -rlE "__S__|__REPO__" "$S/tools" "$S/lab" "$S/fino3" --include=* | grep -v /target/ | xargs sed -i "s#__S__#$S#g; s#__REPO__#$repo#g"
chmod +x "$S"/tools/*.sh "$S"/tools/taller/*.sh "$S"/fino3/*.sh
cd "$S/deps"; [ -f package.json ] || npm init -y >/dev/null
npm install --silent three@0.170 @pixiv/three-vrm@3.7 esbuild@0.28 binaryen@134 three-mesh-bvh@0.9
NODE_PATH="$S/deps/node_modules" ./node_modules/.bin/esbuild "$S/tools/stage.js" --bundle --format=iife --log-level=error --outfile="$S/tools/stage.bundle.js"
echo "listo: $S/tools/go.sh prueba 300 \"kai rei\" full \"0,45,90\"  ->  $S/prueba/g.png"
