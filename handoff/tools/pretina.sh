#!/usr/bin/env bash
# pretina.sh salida: camisa por dentro con faldas y pantalones, caminando; y el lazo del kimono
S=__S__; cd $S/lab; F=./target/release/examples/foto
nice -n 5 $F ../$1.png 760 full:15,full:90,full:180 "girl pose=walk | wear shirt | wear skirt pleats=false hem=0.36 color=#3a4a7a" "woman pose=walk | wear shirt | wear pants" "man pose=walk | wear shirt | wear pants" "girl pose=walk | wear tshirt | wear skirt" "man pose=walk | wear blazer | wear pants | wear coat" "woman pose=relaxed | wear kimono color=#a8344a" 2>&1 | grep panicked
