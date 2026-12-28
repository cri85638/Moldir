#!/bin/bash
# f.sh salida ancho vistas figura... : compila, borra la imagen anterior y dibuja; se detiene si algo falla
set -e; cd __S__/lab; rm -f ../$1.png
cargo build --release --example foto 2>&1 | grep -E "^error" -A9 && exit 1
out=../$1.png; shift; ./target/release/examples/foto $out "$@" 2>&1 | grep -vE "RUST_BACKTRACE|vistas" ; [ -f $out ] || { echo "SIN IMAGEN"; exit 1; }
