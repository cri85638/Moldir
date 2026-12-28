#!/bin/bash
# capa.sh salida: capas con forro que contrasta, por detras y de lado
S=__S__; cd $S/lab; cargo build --release --example foto 2>&1 | grep -E "^error" -A9 && exit 1
./target/release/examples/foto ../$1.png ${2:-620} ${3:-full:180,full:0} "girl pose=stand | wear tunic hem=0.36 | wear hose | wear cape color=#4a78a8 trim=#e8d070 hem=0.21" "woman pose=relaxed | wear dress hem=0.3 | wear cape color=#a84a58 trim=#e8d070 hem=0.10" "man pose=hips | wear shirt | wear pants | wear cape color=#5a5a78 trim=#e8d070 hem=0.30" "girl pose=walk | wear sailor | wear skirt | wear cape color=#a8784a trim=#4060a8 hem=0.45" 2>&1 | grep panicked
