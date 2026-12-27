#!/usr/bin/env bash
# una.sh crate archivo_de_pruebas nombre…  -> compila un archivo de pruebas y corre a la vez las que se nombran (archivo «lib» para las internas)
S=__S__; R=__REPO__; cd "$R"; crate=$1; file=$2; shift 2; mkdir -p "$S/e"; log=$S/e/una.txt
exe=$(cargo test --profile ci -p "$crate" $([ "$file" = lib ] && echo --lib || echo "--test $file") --no-run 2>&1 | tee "$log" | sed -n 's/.*Executable.*(\(.*\))$/\1/p')
[ -n "$exe" ] || { grep -E "^(error|warning)" -A12 "$log" | head -60; exit 1; }
cd "crates/$crate"
printf '%s\n' "$@" | xargs -P 4 -I{} bash -c '"../../$0" "$1" --test-threads 2 2>&1 | grep -vE "^$|^running|note:|^failures:|^    [a-z_]*$"' "$exe" {}
