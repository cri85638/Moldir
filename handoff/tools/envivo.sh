#!/usr/bin/env bash
# envivo.sh SALIDA vistas "figura | partes" … : como foto, con la tela en vivo del editor
S=__S__; cd $S/lab; e=$(cargo build --release --example vivofoto 2>&1 | grep -E "^error" -A6); [ -z "$e" ] || { echo "$e"; exit 1; }
o=$1; w=$2; shift 2; rm -f $o; timeout 120 ./target/release/examples/vivofoto $o ${ANCHO:-300} "$w" "$@" 2>&1 | grep -A3 "panick\|CUBRE"; ls $o
