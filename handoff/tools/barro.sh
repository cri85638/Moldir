#!/bin/bash
# barro.sh salida "nombres"   maniquies en barro con el brazo abajo, a 45, en cruz y en alto
S=__S__; cd $S/lab; cargo build --release 2>&1 | grep -E "^error" -A8
MAN=1 MANVRM=1 ONLY=${2// /,} ./target/release/lab ${CAST:-bodies.txt} ../$1 || exit 1
cd $S
for n in $2; do (node tools/pose_ref.mjs $1/${n}_man.vrm $1/$n . >/dev/null; c=(); for p in abajo medio cruz alto; do for a in 0_0 45_0 45_-30 90_0 135_0 180_0; do c+=("$n $p $a:$1/$n/${p}_$a.png"); done; c+=(/); done; python3 -I tools/grid.py $1/$n.png 300 "${c[@]}") & done; wait
