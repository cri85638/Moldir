#!/bin/bash
# guardar.sh   copia a handoff/ las herramientas nuevas o cambiadas de la carpeta temporal, con las rutas cambiadas por sus marcas. Correrlo antes de cada commit.
S=__S__; R=__REPO__; u=__; s="${u}S${u}"; r="${u}REPO${u}"   # partidas, para que setup.sh no las cambie
put(){ mkdir -p "$(dirname "$2")"; sed "s#$S#$s#g; s#$R#$r#g" "$1" > "$2"; }
for f in $S/tools/*; do b=$(basename $f); case $b in *.bundle.js|__pycache__|guardar.sh|_*) continue;; esac; [ -f "$f" ] && put "$f" "$R/handoff/tools/$b"; done
for f in $S/tools/taller/* $S/tools/taller/ref/*; do [ -f "$f" ] && put "$f" "$R/handoff/tools/${f#$S/tools/}"; done
for f in $S/lab/*.txt $S/lab/*.lab $S/lab/Cargo.toml $S/lab/src/*.rs $S/lab/examples/*.rs; do [ -f "$f" ] || continue; b=${f#$S/lab/}; case $b in _*) continue;; esac; put "$f" "$R/handoff/lab/$b"; done
cd $R && git status --short handoff | head -40
