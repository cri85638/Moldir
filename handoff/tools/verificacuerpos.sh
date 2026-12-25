#!/bin/bash
# verificacuerpos.sh nombre,nombre...   rehace esos cuerpos (lab/cuerpos.txt) y sus mallas
S=__S__; cd $S/lab && cargo build --release 2>&1 | grep -E "^(error|warning: unused)" -A6
MAN=1 MANVRM=1 ONLY=$1 ./target/release/lab cuerpos.txt ../cu; cd $S
tr ',' '\n' <<<"$1" | xargs -P4 -I{} node tools/mallavarias.mjs cu/{}_man.vrm cu/{} 62 "0,45,90,180"
