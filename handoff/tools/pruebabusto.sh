#!/bin/bash
# pruebabusto.sh   rehace las adultas vestidas y mide sus muelles
S=__S__; cd $S/lab && cargo build --release 2>&1 | grep -E "^error" -A6
for f in "cast sora,rei" "vestidas "; do set -- $f; ( [ -n "$2" ] && export ONLY=$2; SIZE=64 VRM=1 ./target/release/lab $1.txt ../cu full:0 ) & done; wait; cd $S
timeout 100 node tools/muelle.mjs $S/cu sora,rei,v_curvas,v_robusta,v_delgada | sed 's/, piel fuera 0 (peor 0.0 mm)//; s/"partes.*//'
