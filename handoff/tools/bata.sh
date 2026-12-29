#!/usr/bin/env bash
# bata.sh SALIDA : caftán, bata y poncho de cerca, en la cintura y el canto
S=__S__; cd $S/lab; e=$(cargo build --release --example foto 2>&1 | grep -E "^error" -A6); [ -z "$e" ] || { echo "$e"; exit 1; }
rm -f $1; ./target/release/examples/foto $1 720 "bust:15,hip:15,bust:150" "woman pose=relaxed | wear kaftan" "woman pose=relaxed | wear swimsuit kind=deep | wear beach_robe" "man pose=relaxed | wear trunks | wear towel_poncho" "woman pose=relaxed | wear camp_shirt | wear shorts" 2>&1 | grep -A2 panic; ls $1
