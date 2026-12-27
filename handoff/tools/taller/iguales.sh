#!/usr/bin/env bash
# iguales.sh vrm|png COMMIT  -> dibuja 25 personajes vestidos con el motor de ahora y con el de otro commit, y dice cuáles cambian.
S=__S__; R=__REPO__; k=${1:-vrm}; base=${2:?falta el commit con el que comparar}; O=$S/e/iguales; mkdir -p "$O/$base" "$O/ahora"
cd "$R" && cargo build -q --profile ci -p sculta-cli || exit 1
if [ ! -x "$O/$base/sculta" ]; then
  rm -rf "$O/copia"; git worktree add -q --detach "$O/copia" "$base" && (cd "$O/copia" && cargo build -q --profile ci -p sculta-cli --target-dir "$O/meta") && cp "$O/meta/ci/sculta" "$O/$base/sculta"; git worktree remove --force "$O/copia"
fi
draw() { ls "$R"/examples/anime/*.sculta "$S"/tools/taller/ref/*.sculta | xargs -P4 -I{} sh -c 'n=$(basename $(dirname {}))-$(basename {} .sculta); "$1" eval --strict --out "$2/$n.$3" {} >/dev/null 2>"$2/$n.err"; echo "$n $(sha256sum "$2/$n.$3" 2>/dev/null | cut -c1-16)"' _ "$1" "$2" "$k" | sort; }
[ -s "$O/$base/$k.txt" ] || draw "$O/$base/sculta" "$O/$base" > "$O/$base/$k.txt"
draw "$R/target/ci/sculta" "$O/ahora" > "$O/ahora/$k.txt"
if diff "$O/$base/$k.txt" "$O/ahora/$k.txt" > "$O/dif.txt"; then echo "IGUALES: $(wc -l < "$O/ahora/$k.txt") .$k"; else echo "DISTINTOS:"; cat "$O/dif.txt"; exit 1; fi
