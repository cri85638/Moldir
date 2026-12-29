#!/usr/bin/env bash
# acc.sh SALIDA VISTAS "accesorio…"... : cada accesorio sobre la chica con vestido ligero
S=__S__; o=$1; v=$2; shift 2; a=(); for k in "$@"; do a+=("wear tshirt | $k"); done; $S/pl.sh $o $v ${QUIEN:-girl} "${a[@]}"
