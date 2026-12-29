#!/usr/bin/env bash
# kim.sh SALIDA : kimono caminando y quieto, faldas de cerca y de lejos
S=__S__; cd $S/lab; e=$(cargo build --release --example foto 2>&1 | grep -E "^error" -A6); [ -z "$e" ] || { echo "$e"; exit 1; }
rm -f $1; ./target/release/examples/foto $1 640 "full:20,full:110,falda:20,knee:20" "girl pose=walk | wear kimono color=#5a4a8a" "woman pose=relaxed | wear kimono" "woman pose=walk | wear kimono color=#2f6f8a pattern=flowers" 2>&1 | grep -A2 panic | head; ls $1
