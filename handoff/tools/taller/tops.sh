#!/usr/bin/env bash
# tops.sh SALIDA VISTAS cortes de arriba... (con una parte de abajo sencilla)
S=__S__; o=$1; v=$2; shift 2; a=(); for k in "$@"; do a+=("wear bikini_bottom kind=${ABAJO:-classic} | wear bikini_top kind=$k ${EXTRA:-} | wear barefoot"); done; $S/pl.sh $o $v woman "${a[@]}"
