#!/usr/bin/env bash
# sisa.sh SALIDA "wear …" … : la sisa de cada prenda en reposo, con el brazo a un lado, al frente y abajo
S=__S__; cd $S/lab; e=$(cargo build --release --example foto 2>&1 | grep -E "^error" -A6); [ -z "$e" ] || { echo "$e"; exit 1; }
o=$1; shift; a=(); for t in "$@"; do for p in "" "| reach hand_l at=0.70,-0.05,1.30" "| reach hand_l at=0.42,-0.30,1.0"; do a+=("${QUIEN:-woman} pose=relaxed tela=${TELA:-no} | $t $p"); done; done; rm -f $o
timeout 100 ./target/release/examples/foto $o 330 "arm:35^10,arm:80^5" "${a[@]}" 2>&1 | grep -A3 "panick\|CUBRE"; ls $o
