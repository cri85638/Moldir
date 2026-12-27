#!/usr/bin/env bash
# z.sh hoja columnas "personaje vista"… : primeros planos
S=__S__; R=__REPO__; o=$1; c=$2; shift 2; i=0; l=(); cd $S/e/cal; mkdir -p z
for v in "$@"; do set -- $v; i=$((i+1)); f=$R/examples/anime/$1.sculta; [ -f $f ] || f=$S/tools/taller/ref/$1.sculta; [ -f $f ] || f=$S/e/cal/$1.sculta; $R/target/ci/sculta eval --strict --size ${SIZE:-900} --view "$2" --render z/$o-$i.png $f >/dev/null & l+=(z/$o-$i.png); [ $((i%4)) = 0 ] && wait; done; wait
$S/venv/bin/python $S/tools/taller/hoja.py $o.png $c "${l[@]}"
