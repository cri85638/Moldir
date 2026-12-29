#!/usr/bin/env bash
# hombro.sh SALIDA : la mano izquierda llevada a varios sitios (mujer con top deportivo), de cerca al hombro, con el motor
S=__S__; cd $S/lab; e=$(cargo build --release --example foto 2>&1 | grep -E "^error" -A6); [ -z "$e" ] || { echo "$e"; exit 1; }
b="${QUIEN:-woman} pose=relaxed tela=no | wear ${TOP:-bikini_top sport_top} | wear ${BAJO:-bikini_bottom shorty}"; a=(); for p in 0.42,-0.30,1.0 0.22,-0.45,1.25 0.40,-0.10,1.65 0.05,-0.36,1.15 0.35,0.28,0.95 0.70,-0.05,1.30; do a+=("$b | reach hand_l at=$p"); done
rm -f $1; timeout 100 ./target/release/examples/foto $1 330 "arm:0^35,arm:35^10,arm:160^10" "${a[@]}" 2>&1 | grep -A3 "panick\|CUBRE"; ls -la $1
