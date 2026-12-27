#!/usr/bin/env bash
# pelo.sh nombre personajes… : pelo de frente, de lado y por detrás, en una hoja
S=__S__; R=__REPO__; t=$1; shift; D=$S/e/cal/$t; mkdir -p $D
printf '%s\n' "$@" | xargs -P4 -I{} sh -c 'f='$R'/examples/anime/{}.sculta; [ -f $f ] || f='$S'/tools/taller/ref/{}.sculta; [ -f $f ] || f='$S'/e/cal/{}.sculta; for v in "a front@0,0,1.42,0.44" "b left@0,0.04,1.38,0.52" "c back@0,0,1.36,0.56"; do set -- $v; '$R'/target/ci/sculta eval --strict --size 760 --view "$2" --render '$D'/{}-$1.png $f >/dev/null 2>'$D'/{}.err || head -3 '$D'/{}.err; done'
l=(); for n in "$@"; do l+=($D/$n-a.png $D/$n-b.png $D/$n-c.png); done; $S/venv/bin/python $S/tools/taller/hoja.py $S/e/cal/$t.png 6 "${l[@]}"
