#!/bin/bash
# go.sh outdir cell "names" kind "angles"  [ kind "angles" ...]
S=__S__; cd $S/lab
cargo build --release 2>&1 | grep -E "^(warning|error)|-->" -A6 | head -40
[ ${PIPESTATUS[0]} -eq 0 ] || exit 1
out=$1; cell=$2; names=$3; shift 3; args=(); spec=()
[ $(($# % 2)) -eq 0 ] || { echo "kind y angulos van en pares"; exit 1; }
while [ $# -gt 0 ]; do args+=("$1:$2"); spec+=("$1 $2"); shift 2; done
ONLY=${names// /,} ./target/release/lab ${CAST:-cast.txt} ../$out "${args[@]}" || exit 1
cmd=(); for n in $names; do for sp in "${spec[@]}"; do k=${sp%% *}; for a in $(echo ${sp#* } | tr , ' '); do b=${a%%^*}; u=0; [[ $a == *^* ]] && u=${a#*^}; cmd+=("$n $b:../$out/${n}_${k}_${b}_${u}.png"); done; done; cmd+=(/); done
python3 -I ../tools/grid.py ../$out/g.png $cell "${cmd[@]}"
