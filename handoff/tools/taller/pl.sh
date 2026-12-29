#!/usr/bin/env bash
# pl.sh SALIDA VISTAS "mujer|hombre" "partes"... : hoja de trajes en pose de catalogo
S=__S__; cd $S/lab; out=$1; views=$2; who=$3; shift 3
args=(); for p in "$@"; do args+=("$who pose=relaxed tela=${TELA:-no} | $p"); done
rm -f $out; timeout 280 ./target/release/examples/foto $out ${ANCHO:-900} "$views" "${args[@]}" 2>&1 | grep -E "panicked|:[0-9]+:|Error|takes|valid" | head
